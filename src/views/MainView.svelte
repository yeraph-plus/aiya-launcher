<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { listen } from '@tauri-apps/api/event';
  import { onMount } from 'svelte';
  import type { AppConfig } from '../types';
  import TitleBar from '../components/TitleBar.svelte';
  import LauncherGrid from '../components/LauncherGrid.svelte';
  import TabBar from '../components/TabBar.svelte';

  interface Props {
    config: AppConfig;
    onNavigate: (view: 'main' | 'settings') => void;
    onConfigChanged: (config: AppConfig) => void;
  }

  let { config, onNavigate, onConfigChanged }: Props = $props();

  // Disabled groups are filtered out of the main window — the user toggles
  // a group's `enabled` flag from the settings dialog to temporarily remove
  // it from the launcher without losing its items. Settings sees the full
  // list; here we only show enabled ones.
  let visibleGroups = $derived(config.groups.filter(g => g.enabled));
  let activeGroupId = $state(visibleGroups[0]?.id || '');

  let activeGroup = $derived(visibleGroups.find(g => g.id === activeGroupId));
  let filteredItems = $derived(activeGroup?.items ?? []);

  // Listen for config changes from Settings window and refresh
  onMount(() => {
    const unlisten = listen('config-changed', async () => {
      try {
        const updated = await invoke<AppConfig>('get_config');
        onConfigChanged(updated);
      } catch (err) {
        console.error('Failed to refresh config on change:', err);
      }
    });

    return () => {
      unlisten.then(fn => fn());
    };
  });

  // Re-anchor `activeGroupId` when the active group leaves the visible set —
  // covers three cases: group deleted, group disabled, and the empty
  // initial-load case where no enabled groups existed at mount time.
  $effect(() => {
    if (!visibleGroups.find(g => g.id === activeGroupId)) {
      activeGroupId = visibleGroups[0]?.id || '';
    }
  });

  async function toggleAutoHide() {
    config.settings.autoHide = !config.settings.autoHide;
    try {
      await invoke('update_settings', { settings: config.settings });
      const updated = await invoke<AppConfig>('get_config');
      onConfigChanged(updated);
    } catch (err) {
      console.error('Failed to update settings:', err);
    }
  }

  async function closeWindow() {
    await getCurrentWindow().hide();
  }

  function selectGroup(id: string) {
    activeGroupId = id;
  }
</script>

<!--
  Inline utilities cover layout + text color. The frosted-glass background
  (color-mix tint + backdrop-filter blur) and the inset/drop shadow stay in
  `<style>` via `@apply` because:
   - `color-mix(...)` references runtime CSS variables and reads cleaner as
     a named layer rule than a long `[background-color:color-mix(...)]`
     utility,
   - `backdrop-filter` needs both the standard and `-webkit-` prefix and the
     `@supports not` fallback, which utilities can't express.
-->
<div class="main-view flex flex-col h-full w-full min-w-0 min-h-0 overflow-hidden text-fg overscroll-none">
  <TitleBar
    autoHide={config.settings.autoHide}
    onToggleAutoHide={toggleAutoHide}
    onClose={closeWindow}
  />

  <LauncherGrid items={filteredItems} groupType={activeGroup?.itemType || 'Program'} />

  <TabBar
    groups={visibleGroups}
    {activeGroupId}
    onSelectGroup={selectGroup}
  />
</div>

<style>
  :global(body:has(.main-view)) {
    background: transparent;
  }

  /* Frosted-glass background. The blur is constant; only the tint's alpha
     follows the user-configurable `--window-opacity` (0.3–1) so dragging
     the opacity slider changes see-through-ness without dimming the UI
     text/icons in front of it. */
  .main-view {
    background-color: color-mix(
      in srgb,
      var(--bg-color) calc(var(--window-opacity, 1) * 100%),
      transparent
    );
    backdrop-filter: blur(var(--window-glass-blur, 22px)) saturate(var(--window-glass-saturate, 1.35));
    -webkit-backdrop-filter: blur(var(--window-glass-blur, 22px)) saturate(var(--window-glass-saturate, 1.35));
    box-shadow: inset 0 1px 0 var(--window-glass-highlight), var(--window-shadow);
  }

  /* Browsers / WebViews without `backdrop-filter` fall back to the opaque
     glass color so the launcher never reads as a floating widget over the
     desktop. The opacity slider still controls the alpha. */
  @supports not ((backdrop-filter: blur(1px)) or (-webkit-backdrop-filter: blur(1px))) {
    .main-view {
      background-color: color-mix(
        in srgb,
        var(--window-glass-fallback-bg) calc(var(--window-opacity, 1) * 100%),
        transparent
      );
    }
  }
</style>
