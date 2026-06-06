<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import type { LauncherItem, ItemType } from '../types';
  import Icon from './Icon.svelte';
  import { m } from '../paraglide/messages';
  import { locale } from '../lib/i18n';

  interface Props {
    items: LauncherItem[];
    groupType: ItemType;
  }

  let { items, groupType }: Props = $props();

  $effect(() => {
    void $locale;
  });

  async function launchItem(item: LauncherItem) {
    try {
      switch (groupType) {
        case 'Program':
          await invoke('run_program', { path: item.path, args: item.args || null });
          break;
        case 'Url':
          await invoke('run_browser', { url: item.path });
          break;
        case 'SystemApp':
          await invoke('run_system_app', { appKey: item.path });
          break;
        case 'Shell':
          await invoke('run_shell', { startupDir: item.path, commandLine: item.args || '' });
          break;
      }
      await getCurrentWindow().hide();
    } catch (err) {
      console.error('Launch failed:', err);
    }
  }
</script>

<div class="grid">
  {#each items as item (item.id)}
    <button class="item-card" onclick={() => launchItem(item)} title={item.name}>
      <div class="item-icon">
        {#if item.icon}
          <Icon icon={item.icon} size={28} />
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

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 8px;
    padding: 12px;
    overflow-y: auto;
    flex: 1;
    align-content: start;
  }

  .item-card {
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 12px 4px 8px;
    border: none;
    background: transparent;
    border-radius: 10px;
    cursor: pointer;
    transition: background 0.15s;
    min-height: 0;
  }

  .item-card:hover {
    background: var(--card-hover-bg);
  }

  .item-card:active {
    background: var(--hover-bg);
  }

  .item-icon {
    width: 44px;
    height: 44px;
    display: flex;
    align-items: center;
    justify-content: center;
    margin-bottom: 6px;
    border-radius: 10px;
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
    font-size: 18px;
    font-weight: 700;
    border-radius: 10px;
  }

  .item-name {
    font-size: 11px;
    text-align: center;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 100%;
    line-height: 1.3;
  }

  .empty-hint {
    grid-column: 1 / -1;
    text-align: center;
    padding: 40px 20px;
    color: var(--text-secondary);
  }

  .empty-hint p {
    margin: 4px 0;
    font-size: 12px;
  }
</style>
