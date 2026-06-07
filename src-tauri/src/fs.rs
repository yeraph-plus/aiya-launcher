//! Low-level filesystem / encoding helpers shared by the `icons` command
//! module. Kept Tauri-command-free so the logic can be exercised without
//! plumbing an `AppHandle` through every call site.

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine as _;
use sha2::{Digest, Sha256};
use std::path::Path;

use tauri_plugin_fs_pro::IconOptions;

/// 64px is sharp enough for our 36px launcher tile on HiDPI without paying
/// the cost of a 256px extraction. fs-pro caches PNGs on disk per (path,
/// size) tuple, so picking a single size up-front maximises cache reuse
/// across calls.
const ICON_SIZE: u16 = 64;

/// SHA-256 hex of `s`, truncated to 32 chars. Used as the cache key for
/// either a filesystem path or a URL — keeping the same hash function for
/// both means the cache layer doesn't need to know which is which.
pub fn hash_source(s: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(s.as_bytes());
    let digest = hasher.finalize();
    let mut out = String::with_capacity(32);
    for byte in &digest[..16] {
        out.push_str(&format!("{:02x}", byte));
    }
    out
}

/// Wrap raw image bytes in an RFC 2397 data URL. The frontend feeds the
/// returned string straight into `<img src=...>` so it bypasses the asset
/// protocol and stays cache-friendly across windows.
pub fn bytes_to_data_url(mime: &str, bytes: &[u8]) -> String {
    let b64 = BASE64.encode(bytes);
    format!("data:{};base64,{}", mime, b64)
}

/// Extract the native Windows icon for `path` and return it as a base64 PNG
/// data URL. Delegates to `tauri-plugin-fs-pro::icon`, which already caches
/// the produced PNG on disk under `app_data_dir/tauri-plugin-fs-pro/icons/`,
/// so repeated calls for the same path skip the system-icon extraction.
///
/// Errors propagate from fs-pro verbatim — typical failures are "file does
/// not exist" or "icon resource missing". Callers are expected to treat any
/// error as "use the Lucide fallback" rather than surfacing it to the user.
pub async fn extract_file_icon_data_url<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    path: &Path,
) -> Result<String, String> {
    let opts = IconOptions {
        size: Some(ICON_SIZE),
        save_path: None,
    };
    let png_path =
        tauri_plugin_fs_pro::icon(app.clone(), path.to_path_buf(), Some(opts)).await?;
    let bytes = tokio::fs::read(&png_path)
        .await
        .map_err(|e| format!("Failed to read extracted icon at {:?}: {}", png_path, e))?;
    Ok(bytes_to_data_url("image/png", &bytes))
}
