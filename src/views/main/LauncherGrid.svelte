<script lang="ts">
  import {
    getIconDataUrl,
    runBrowser,
    runExplore,
    runProgram,
    runShell,
    runSystemApp,
    runWebview,
  } from "../../lib/api";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { ScrollArea } from "bits-ui";
  import type { LauncherItem, ItemType } from "../../types";
  import Icon from "../../components/Icon.svelte";
  import { m } from "../../paraglide/messages";
  import { locale } from "../../lib/i18n";

  interface Props {
    items: LauncherItem[];
    groupType: ItemType;
  }

  let { items, groupType }: Props = $props();

  $effect(() => {
    void $locale;
  });

  // Lazy-resolved icons for legacy Program items written before automatic
  // extraction landed (i.e. items with no stored `icon`). The Rust side
  // caches the data URL aggressively, so the cost is one round-trip per
  // unique path per session — and the user gets a real icon instead of the
  // `app-window` fallback without having to re-edit every item.
  const lazyIcons = $state<Record<string, string>>({});
  const lazyAttempted = new Set<string>();

  $effect(() => {
    if (groupType !== "Program") return;
    for (const it of items) {
      if (it.icon || !it.path.trim()) continue;
      if (lazyAttempted.has(it.id)) continue;
      lazyAttempted.add(it.id);
      getIconDataUrl(it.path)
        .then((url) => {
          lazyIcons[it.id] = url;
        })
        .catch(() => {
          // Stays in lazyAttempted so we don't retry forever; tile shows the
          // Lucide `app-window` fallback for the rest of the session.
        });
    }
  });

  async function launchItem(item: LauncherItem) {
    try {
      switch (groupType) {
        case "Program":
          await runProgram(
            item.path,
            item.args || null,
            item.elevated ?? false,
          );
          break;
        case "Url":
          await runBrowser(item.path);
          break;
        case "SystemApp":
          await runSystemApp(item.path);
          break;
        case "Shell":
          await runShell(item.path, item.args || "", item.elevated ?? false);
          break;
        case "Webview":
          await runWebview(item.id, item.path, item.name);
          break;
        case "Explore":
          await runExplore(item.path);
          break;
      }
      await getCurrentWindow().hide();
    } catch (err) {
      console.error("Launch failed:", err);
    }
  }

  /** Effective icon for an item: stored icon > lazily-fetched icon > none. */
  function effectiveIcon(item: LauncherItem): string | undefined {
    return item.icon || lazyIcons[item.id];
  }
</script>

<div class="flex-1 min-h-0 min-w-0">
  <ScrollArea.Root
    class="launcher-scroll-area"
    type="auto"
    scrollHideDelay={300}
  >
    <ScrollArea.Viewport class="launcher-scroll-viewport">
      <div class="launcher-grid">
        {#each items as item (item.id)}
          <button
            class="item-card"
            onclick={() => launchItem(item)}
            title={item.description?.trim() || item.name}
          >
            <div class="item-icon">
              {#if effectiveIcon(item)}
                <Icon icon={effectiveIcon(item)} size={36} />
              {:else if groupType === "Program"}
                <Icon icon="app-window" size={36} />
              {:else if groupType === "Url"}
                <Icon icon="globe" size={36} />
              {:else if groupType === "Webview"}
                <Icon icon="app-window" size={36} />
              {:else if groupType === "Explore"}
                <Icon icon="folder-open" size={36} />
              {:else}
                <div class="placeholder-icon">
                  {item.name.charAt(0).toUpperCase()}
                </div>
              {/if}
            </div>
            <span class="item-name">{item.name}</span>
          </button>
        {/each}

        {#if items.length === 0}
          <div class="empty-hint">
            <p>{m.launcher_empty_no_items()}</p>
            <p>{m.launcher_empty_open_settings()}</p>
          </div>
        {/if}
      </div>
    </ScrollArea.Viewport>

    <ScrollArea.Scrollbar orientation="vertical" class="scrollbar">
      <ScrollArea.Thumb class="scrollbar-thumb" />
    </ScrollArea.Scrollbar>
  </ScrollArea.Root>
</div>

<style>
  :global(.launcher-scroll-area) {
    flex: 1;
    min-width: 0;
    min-height: 0;
    overflow: hidden;
  }

  :global(.launcher-scroll-viewport) {
    width: 100%;
    height: 100%;
    overflow-x: hidden !important;
  }

  .launcher-grid {
    --tile-width: 72px;
    display: flex;
    flex-wrap: wrap;
    align-content: flex-start;
    justify-content: flex-start;
    gap: 8px 6px;
    padding: 10px 12px;
    width: 100%;
    min-width: 0;
    overflow-x: hidden;
  }

  .item-card {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    width: var(--tile-width);
    flex: 0 0 var(--tile-width);
    padding: 8px 4px;
    border: none;
    background: transparent;
    border-radius: 12px;
    cursor: pointer;
    transition:
      background 0.15s,
      transform 0.15s;
    text-align: center;
    color: var(--text-color);
  }

  .item-card:hover {
    background: var(--card-hover-bg);
  }

  .item-card:active {
    background: var(--hover-bg);
    transform: scale(0.96);
  }

  .item-icon {
    width: 44px;
    height: 44px;
    flex: 0 0 44px;
    display: flex;
    align-items: center;
    justify-content: center;
    border-radius: 12px;
    overflow: hidden;
    color: var(--text-color);
  }

  .item-icon :global(img) {
    max-width: 100%;
    max-height: 100%;
    object-fit: contain;
  }

  .placeholder-icon {
    width: 100%;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--accent-color);
    color: #ffffff;
    font-size: 20px;
    font-weight: 700;
    border-radius: 12px;
  }

  .item-name {
    width: 100%;
    font-size: 11px;
    line-height: 1.25;
    color: inherit;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
    overflow-wrap: anywhere;
    word-break: break-word;
    text-align: center;
  }

  :global(.scrollbar) {
    display: flex;
    touch-action: none;
    user-select: none;
    padding: 2px;
    background: transparent;
  }

  :global(.scrollbar[data-orientation="vertical"]) {
    width: 10px;
  }

  :global(.scrollbar-thumb) {
    flex: 1;
    border-radius: 999px;
    background: var(--scrollbar-thumb-bg);
  }

  :global(.scrollbar-thumb:hover) {
    background: var(--scrollbar-thumb-hover-bg);
  }

  /* Empty state spans the full row regardless of the flex layout. */
  .empty-hint {
    flex: 1 1 100%;
    text-align: center;
    padding: 40px 20px;
    color: var(--text-secondary);
  }

  .empty-hint p {
    margin: 4px 0;
    font-size: 12px;
  }
</style>
