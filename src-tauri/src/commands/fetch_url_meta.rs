//! Frontend-facing commands for icon resolution + URL metadata scraping.
//!
//! Filename mirrors the more user-visible of the two commands
//! (`fetch_url_meta`), but the module also owns `get_icon_data_url`, which
//! covers the file-path branch (delegates to `crate::fs`) in addition to
//! the URL/favicon branch — the two share the cache wrapper below.
//!
//! Two commands are exposed:
//!
//! * `get_icon_data_url(source)` — turns any file path *or* URL into a
//!   `data:image/...;base64,...` string. Cached via tauri-plugin-cache so
//!   subsequent calls (across windows or app restarts) skip the work.
//! * `fetch_url_meta(url)` — scrapes `<title>` and a favicon for the URL
//!   creation flow in `UrlItemDialog`. Returns `name` and `icon` (data URL)
//!   independently so a missing favicon doesn't poison the page title.

use std::time::Duration;

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine as _;
use reqwest::Url;
use scraper::{Html, Selector};
use serde::Serialize;
use serde_json::Value as JsonValue;
use tauri_plugin_cache::{CacheExt, SetItemOptions};

use crate::fs;

/// 30 days. Long enough that the cost amortizes against the user's edit
/// frequency; short enough that a system theme / app upgrade eventually
/// refreshes stale icons.
const CACHE_TTL_SECS: u64 = 30 * 24 * 60 * 60;

/// Cache key prefix so a future caller storing something else under
/// tauri-plugin-cache can't accidentally collide with our SHA digests.
const CACHE_KEY_PREFIX: &str = "icon:";

/// Total budget for the `fetch_url_meta` round trip (HTML GET + favicon GET).
/// Per-request, not cumulative — set short enough that a slow site doesn't
/// block the dialog button forever.
const FETCH_TIMEOUT_SECS: u64 = 5;

const USER_AGENT: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) aiya-launcher/0.1 (+icon-fetch)";

#[derive(Debug, Serialize)]
pub struct UrlMeta {
    pub name: Option<String>,
    /// `data:image/...;base64,...` or `None` when the site has no resolvable
    /// favicon. Frontend renders Lucide `globe` when this is None.
    pub icon: Option<String>,
}

/// Cache wrapper: lookup → miss → produce → store. Pulled out so both
/// branches of `get_icon_data_url` (file vs URL) share the same caching
/// shape and don't accidentally diverge.
async fn cached_data_url<F, Fut>(
    app: &tauri::AppHandle,
    source: &str,
    produce: F,
) -> Result<String, String>
where
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = Result<String, String>>,
{
    let key = format!("{}{}", CACHE_KEY_PREFIX, fs::hash_source(source));
    let cache = app.cache();

    if let Ok(Some(JsonValue::String(hit))) = cache.get(&key) {
        return Ok(hit);
    }

    let data_url = produce().await?;

    // Best-effort write — a cache failure should never sink a successful
    // extraction; the worst case is "we redo the work next time".
    let _ = cache.set(
        key,
        JsonValue::String(data_url.clone()),
        Some(SetItemOptions {
            ttl: Some(CACHE_TTL_SECS),
            compress: None,
            compression_method: None,
        }),
    );

    Ok(data_url)
}

#[tauri::command]
pub async fn get_icon_data_url(
    app: tauri::AppHandle,
    source: String,
) -> Result<String, String> {
    let trimmed = source.trim().to_string();
    if trimmed.is_empty() {
        return Err("Icon source is required".to_string());
    }

    let is_url = trimmed.starts_with("http://") || trimmed.starts_with("https://");

    cached_data_url(&app, &trimmed, || async {
        if is_url {
            // For URL sources, the "icon" is the site favicon. We only ask
            // for the icon — title scraping is the dialog's job.
            let parsed = Url::parse(&trimmed)
                .map_err(|e| format!("Invalid URL '{}': {}", trimmed, e))?;
            let client = build_http_client()?;
            let html_resp = client
                .get(parsed.clone())
                .send()
                .await
                .map_err(|e| format!("Failed to fetch '{}': {}", trimmed, e))?;
            let final_url = html_resp.url().clone();
            let html_text = html_resp
                .text()
                .await
                .map_err(|e| format!("Failed to read body of '{}': {}", trimmed, e))?;
            // Parse + extract candidate hrefs synchronously, then drop the
            // Html. scraper::Html is !Send, so it cannot live across .await.
            let hrefs = collect_favicon_hrefs(&html_text);
            fetch_favicon_from_hrefs(&client, &final_url, &hrefs)
                .await
                .ok_or_else(|| format!("No favicon found for '{}'", trimmed))
        } else {
            fs::extract_file_icon_data_url(&app, std::path::Path::new(&trimmed)).await
        }
    })
    .await
}

#[tauri::command]
pub async fn fetch_url_meta(url: String) -> Result<UrlMeta, String> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return Err("URL is required".to_string());
    }
    let parsed = Url::parse(trimmed).map_err(|e| format!("Invalid URL: {}", e))?;

    let client = build_http_client()?;
    let resp = client
        .get(parsed.clone())
        .send()
        .await
        .map_err(|e| format!("Failed to fetch URL: {}", e))?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {} from {}", resp.status(), trimmed));
    }
    let final_url = resp.url().clone();
    let body = resp
        .text()
        .await
        .map_err(|e| format!("Failed to read body: {}", e))?;

    // Parse + extract everything we need synchronously, then drop the Html
    // before any further .await (Html is !Send and would poison the Future).
    let (name, hrefs) = {
        let html = Html::parse_document(&body);
        (extract_title(&html), collect_favicon_hrefs_from(&html))
    };

    // A missing / unreachable favicon is a soft failure — we still return the
    // title we managed to scrape so the dialog can autofill the name.
    let icon = fetch_favicon_from_hrefs(&client, &final_url, &hrefs).await;

    Ok(UrlMeta { name, icon })
}

fn build_http_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(FETCH_TIMEOUT_SECS))
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| format!("Failed to build HTTP client: {}", e))
}

fn extract_title(html: &Html) -> Option<String> {
    let selector = Selector::parse("title").ok()?;
    let raw = html
        .select(&selector)
        .next()
        .map(|el| el.text().collect::<String>())?;
    // Collapse all internal whitespace runs to single spaces — pages often
    // pad titles with newlines / leading indentation we don't want surfaced.
    let collapsed: String = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() {
        None
    } else {
        Some(collapsed)
    }
}

/// Parse `html_text` and return all candidate favicon href strings declared
/// in `<link rel="icon">` / `<link rel="shortcut icon">` /
/// `<link rel="apple-touch-icon">`, in priority order. If nothing was
/// declared, returns `["/favicon.ico"]` as the conventional fallback.
///
/// String-only return type is intentional: scraper::Html is !Send, so we
/// can't hand the caller anything that borrows from it across .await.
fn collect_favicon_hrefs(html_text: &str) -> Vec<String> {
    let html = Html::parse_document(html_text);
    collect_favicon_hrefs_from(&html)
}

fn collect_favicon_hrefs_from(html: &Html) -> Vec<String> {
    let selectors = [
        "link[rel='icon']",
        "link[rel='shortcut icon']",
        "link[rel='apple-touch-icon']",
    ];
    let mut hrefs: Vec<String> = Vec::new();
    for sel_str in selectors {
        if let Ok(sel) = Selector::parse(sel_str) {
            for el in html.select(&sel) {
                if let Some(href) = el.value().attr("href") {
                    let trimmed = href.trim();
                    if !trimmed.is_empty() {
                        hrefs.push(trimmed.to_string());
                    }
                }
            }
        }
    }
    if hrefs.is_empty() {
        hrefs.push("/favicon.ico".to_string());
    }
    hrefs
}

/// Try each href in order, resolving against `base`, until one returns an
/// image. Returns `None` if every attempt fails — the caller falls back to
/// the Lucide `globe` icon.
async fn fetch_favicon_from_hrefs(
    client: &reqwest::Client,
    base: &Url,
    hrefs: &[String],
) -> Option<String> {
    for href in hrefs {
        if let Ok(abs) = base.join(href) {
            if let Some(data_url) = try_fetch_image_data_url(client, abs).await {
                return Some(data_url);
            }
        }
    }
    None
}

async fn try_fetch_image_data_url(client: &reqwest::Client, url: Url) -> Option<String> {
    let resp = client.get(url).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let mime = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.split(';').next().unwrap_or(s).trim().to_string())
        .filter(|s| s.starts_with("image/"))
        .unwrap_or_else(|| "image/x-icon".to_string());
    let bytes = resp.bytes().await.ok()?;
    if bytes.is_empty() {
        return None;
    }
    let b64 = BASE64.encode(&bytes);
    Some(format!("data:{};base64,{}", mime, b64))
}
