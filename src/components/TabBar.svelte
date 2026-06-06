<script lang="ts">
  import type { Group } from '../types';
  import Icon from './Icon.svelte';

  interface Props {
    groups: Group[];
    activeGroupId: string;
    onSelectGroup: (id: string) => void;
  }

  let { groups, activeGroupId, onSelectGroup }: Props = $props();
</script>

<div class="tab-bar">
  <div class="tabs">
    {#each groups as group}
      <button
        class="tab"
        class:active={group.id === activeGroupId}
        onclick={() => onSelectGroup(group.id)}
      >
        <Icon icon={group.icon} size={14} />
        <span class="tab-label">{group.name}</span>
      </button>
    {/each}
  </div>
</div>

<style>
  .tab-bar {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 6px 8px;
    border-top: 1px solid var(--border-color);
    background: var(--bg-color);
    flex-shrink: 0;
    overflow-x: auto;
  }

  .tabs {
    display: flex;
    gap: 4px;
    flex: 1;
    overflow-x: auto;
  }

  .tab {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 5px 14px;
    border: none;
    border-radius: 6px;
    background: transparent;
    color: var(--text-secondary);
    cursor: pointer;
    font-size: 12px;
    white-space: nowrap;
    transition: background 0.15s, color 0.15s;
    flex-shrink: 0;
  }

  .tab:hover {
    background: var(--hover-bg);
    color: var(--text-color);
  }

  .tab.active {
    background: var(--tab-active-bg);
    color: var(--tab-active-text);
  }

  .tab-label {
    font-size: 12px;
  }
</style>
