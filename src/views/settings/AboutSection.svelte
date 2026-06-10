<script lang="ts">
  import { onMount } from "svelte";
  import { getVersion, getName } from "@tauri-apps/api/app";
  import { ExternalLink } from "@lucide/svelte";
  import { runBrowser } from "../../lib/api";
  import { m } from "../../paraglide/messages";
  import { locale } from "../../lib/i18n";
  import afdianQr from "../../assets/afdian.png";
  import appIcon from "../../assets/app-icon.png";

  $effect(() => {
    void $locale;
  });

  const APP_NAME = "AIYA Launcher";
  const AUTHOR = "夜华子酱";
  const REPO_URL = "https://github.com/yeraph-plus/aiya-launcher";
  const AFDIAN_URL = "https://afdian.com/a/NyaaACG";

  let version = $state<string | null>(null);

  onMount(async () => {
    try {
      version = await getVersion();
    } catch {
      version = null;
    }
  });

  async function openExternalLink(event: MouseEvent, url: string) {
    event.preventDefault();
    try {
      await runBrowser(url);
    } catch (err) {
      console.error("Failed to open external link via Tauri:", err);
      window.open(url, "_blank", "noopener,noreferrer");
    }
  }
</script>

<div class="mx-auto max-w-2xl px-6 py-8">
  <header class="flex items-center gap-4 border-b border-border pb-6">
    <img src={appIcon} alt="App Icon" class="h-16 w-16 shrink-0 object-contain" />
    <div>
      <h2 class="text-[20px] font-bold text-fg mb-2">{APP_NAME}</h2>
      <p class="mt-1 text-[12px] text-fg-muted">
        {#if version}
          {m.about_version({ version })}
        {:else}
          {m.about_version({ version: m.about_unknown() })}
        {/if}
      </p>
    </div>
  </header>

  <dl
    class="mt-6 flex flex-col divide-y divide-border rounded-lg border border-border px-4"
  >
    <div class="flex items-center justify-between py-3">
      <dt class="text-[12px] font-medium text-fg">{m.about_author()}</dt>
      <dd class="text-[12px] text-fg-muted">
        {AUTHOR || ""}
      </dd>
    </div>
    <div class="flex items-center justify-between py-3">
      <dt class="text-[12px] font-medium text-fg">{m.about_repository()}</dt>
      <dd class="text-[12px]">
        <a
          href={REPO_URL || "#"}
          target="_blank"
          rel="noreferrer"
          onclick={(event) => openExternalLink(event, REPO_URL)}
          class="inline-flex items-center gap-1.5 text-accent hover:underline"
        >
          <ExternalLink size={13} />
          <span class="font-mono">{REPO_URL || "#"}</span>
        </a>
      </dd>
    </div>
    <div class="flex items-center justify-between py-3">
      <dt class="text-[12px] font-medium text-fg">
        {m.about_sponsor_support()}
      </dt>
      <dd class="text-[12px]">
        <a
          href={AFDIAN_URL || "#"}
          target="_blank"
          rel="noreferrer"
          onclick={(event) => openExternalLink(event, AFDIAN_URL)}
          class="inline-flex items-center gap-1.5 text-accent hover:underline"
        >
          <ExternalLink size={13} />
          <span class="font-mono">{AFDIAN_URL || "#"}</span>
        </a>
      </dd>
    </div>
  </dl>

  <section class="mt-6 rounded-lg border border-border px-6 py-5 text-center">
    <img
      src={afdianQr}
      alt="QR Code"
      class="mx-auto mt-4 w-full max-w-[220px] rounded-lg border border-border bg-white p-2 shadow-sm"
    />
    <p class="mt-2 text-[12px] text-fg-muted">
      {m.about_sponsor_scan_qr()}
    </p>
  </section>
</div>
