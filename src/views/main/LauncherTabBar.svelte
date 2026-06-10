<script lang="ts">
  import type { Group } from "../../types";
  import Icon from "../../components/Icon.svelte";

  interface Props {
    groups: Group[];
    activeGroupId: string;
    onSelectGroup: (id: string) => void;
  }

  let { groups, activeGroupId, onSelectGroup }: Props = $props();
</script>

<div
  class="flex items-start gap-1 pt-1.5 px-2 pb-2 bg-transparent shrink-0 min-w-0 overflow-hidden"
>
  <div class="tabs flex gap-1 flex-1 min-w-0">
    {#each groups as group}
      <button
        class="tab"
        class:active={group.id === activeGroupId}
        onclick={() => onSelectGroup(group.id)}
      >
        <Icon icon={group.icon} size={14} />
        <span class="tab-label text-xs">{group.name}</span>
      </button>
    {/each}
  </div>
</div>

<style>
  @reference '../../assets/global.css';

  .tabs {
    flex-wrap: wrap;
    align-content: flex-start;
    overflow: visible;
  }

  .tab {
    @apply flex items-center gap-1 py-[5px] px-[14px] border-0 rounded-md
           bg-transparent text-fg-muted cursor-pointer text-xs whitespace-nowrap
           shrink-0 transition-colors duration-150
           hover:bg-hover hover:text-fg;
    max-width: 100%;
  }

  .tab-label {
    @apply whitespace-nowrap;
  }

  .tab.active {
    @apply bg-tab-active text-tab-active-fg;
  }
</style>
