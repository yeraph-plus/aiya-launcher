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

<div
  class="flex items-center gap-1 pt-1.5 px-2 pb-2 bg-transparent shrink-0 min-w-0 overflow-hidden"
>
  <div class="tabs flex gap-1 flex-1 min-w-0 overflow-x-auto overflow-y-hidden">
    {#each groups as group}
      <button
        class="tab"
        class:active={group.id === activeGroupId}
        onclick={() => onSelectGroup(group.id)}
      >
        <Icon icon={group.icon} size={14} />
        <span class="text-xs">{group.name}</span>
      </button>
    {/each}
  </div>
</div>

<style>
  /* Tailwind v4 requires `@reference` so `@apply` inside scoped Svelte
     styles can resolve utilities from the project's design system. */
  @reference '../assets/global.css';

  /* Hide the horizontal scrollbar on the tab row. Firefox uses
     `scrollbar-width`; WebKit needs the pseudo-element. Tailwind v4 doesn't
     ship utilities for either, so a tiny rule stays here. */
  .tabs {
    scrollbar-width: none;
  }

  .tabs::-webkit-scrollbar {
    display: none;
  }

  /* `@apply` collapses the base + hover state into one selector, then
     `.tab.active` overrides for the selected group. Keeping it here avoids
     repeating ~10 utility classes across the base/hover/active variants. */
  .tab {
    @apply flex items-center gap-1 py-[5px] px-[14px] border-0 rounded-md
           bg-transparent text-fg-muted cursor-pointer text-xs whitespace-nowrap
           shrink-0 transition-colors duration-150
           hover:bg-hover hover:text-fg;
  }

  .tab.active {
    @apply bg-tab-active text-tab-active-fg;
  }
</style>
