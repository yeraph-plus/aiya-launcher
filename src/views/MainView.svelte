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

  let activeGroupId = $state(config.groups[0]?.id || '');

  let activeGroup = $derived(config.groups.find(g => g.id === activeGroupId));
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

  // Reset active group if it no longer exists after config change
  $effect(() => {
    if (activeGroupId && !config.groups.find(g => g.id === activeGroupId)) {
      activeGroupId = config.groups[0]?.id || '';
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

<div class="main-view">
  <TitleBar
    autoHide={config.settings.autoHide}
    onToggleAutoHide={toggleAutoHide}
    onClose={closeWindow}
  />

  <LauncherGrid items={filteredItems} groupType={activeGroup?.itemType || 'Program'} />

  <TabBar
    groups={config.groups}
    {activeGroupId}
    onSelectGroup={selectGroup}
  />
</div>

<style>
  .main-view {
    display: flex;
    flex-direction: column;
    height: 100%;
    width: 100%;
    overflow: hidden;
  }
</style>
