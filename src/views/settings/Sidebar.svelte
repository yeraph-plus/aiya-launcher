<script lang="ts">
  import { ScrollArea } from 'bits-ui';
  import { Plus, Settings as Cog, Info } from '@lucide/svelte';
  import type { Group } from '../../types';
  import Icon from '../../components/Icon.svelte';
  import { m } from '../../paraglide/messages';
  import { locale } from '../../lib/i18n';

  /**
   * Left navigation pane for the redesigned settings.
   *
   * Top half: launcher groups (ScrollArea for long lists) plus an
   * "Add Group" CTA. Bottom: two anchor entries — General Settings and
   * About — pinned to the foot of the column so they're always reachable
   * regardless of how many groups are configured.
   */
  type ActiveSection =
    | { type: 'group'; id: string }
    | { type: 'general' }
    | { type: 'about' };

  interface Props {
    groups: Group[];
    activeSection: ActiveSection;
    onSelectGroup: (id: string) => void;
    onSelectGeneral: () => void;
    onSelectAbout: () => void;
    onAddGroup: () => void;
  }

  let {
    groups,
    activeSection,
    onSelectGroup,
    onSelectGeneral,
    onSelectAbout,
    onAddGroup,
  }: Props = $props();

  $effect(() => {
    void $locale;
  });

  function isActiveGroup(id: string): boolean {
    return activeSection.type === 'group' && activeSection.id === id;
  }
</script>

<aside
  class="flex h-full w-56 shrink-0 flex-col border-r border-border bg-[color:var(--bg-color)]"
>
  <!-- Section header for the group list. -->
  <div class="flex items-center justify-between px-3 pt-3 pb-2">
    <span class="text-[11px] font-semibold uppercase tracking-wider text-fg-muted">
      {m.settings_section_groups()}
    </span>
    <button
      type="button"
      onclick={onAddGroup}
      title={m.btn_add_group()}
      class="inline-flex h-6 w-6 items-center justify-center rounded text-fg-muted
             transition-colors duration-150 hover:bg-hover hover:text-fg"
    >
      <Plus size={14} />
    </button>
  </div>

  <!-- Group list grows to fill the upper region; ScrollArea handles overflow. -->
  <ScrollArea.Root class="min-h-0 flex-1" type="auto" scrollHideDelay={400}>
    <ScrollArea.Viewport class="h-full w-full">
      <div class="flex flex-col gap-0.5 px-2 pb-2">
        {#each groups as group (group.id)}
          <button
            type="button"
            onclick={() => onSelectGroup(group.id)}
            class="group flex items-center gap-2 rounded-md px-2 py-1.5 text-left
                   text-[12.5px] text-fg transition-colors duration-150
                   hover:bg-hover"
            class:active={isActiveGroup(group.id)}
          >
            <span class="inline-flex h-5 w-5 shrink-0 items-center justify-center text-fg-muted">
              <Icon icon={group.icon} size={16} />
            </span>
            <span class="min-w-0 flex-1 truncate">{group.name}</span>
            <span class="shrink-0 text-[10px] text-fg-muted tabular-nums">
              {group.items.length}
            </span>
          </button>
        {/each}
        {#if groups.length === 0}
          <p class="px-2 py-3 text-[11px] text-fg-muted">{m.empty_no_groups()}</p>
        {/if}
      </div>
    </ScrollArea.Viewport>
    <ScrollArea.Scrollbar orientation="vertical" class="sidebar-scrollbar">
      <ScrollArea.Thumb class="sidebar-thumb" />
    </ScrollArea.Scrollbar>
  </ScrollArea.Root>

  <!-- Bottom nav: settings + about. -->
  <div class="flex flex-col gap-0.5 border-t border-border p-2">
    <button
      type="button"
      onclick={onSelectGeneral}
      class="flex items-center gap-2 rounded-md px-2 py-1.5 text-left text-[12.5px] text-fg
             transition-colors duration-150 hover:bg-hover"
      class:active={activeSection.type === 'general'}
    >
      <Cog size={15} class="opacity-70" />
      <span>{m.settings_nav_general()}</span>
    </button>
    <button
      type="button"
      onclick={onSelectAbout}
      class="flex items-center gap-2 rounded-md px-2 py-1.5 text-left text-[12.5px] text-fg
             transition-colors duration-150 hover:bg-hover"
      class:active={activeSection.type === 'about'}
    >
      <Info size={15} class="opacity-70" />
      <span>{m.settings_nav_about()}</span>
    </button>
  </div>
</aside>

<style>
  @reference '../../assets/global.css';

  .active {
    @apply bg-accent text-white;
  }
  .active :global(.text-fg-muted) {
    color: rgba(255, 255, 255, 0.8);
  }
  .active :global(svg) {
    color: #ffffff;
    opacity: 1;
  }

  :global(.sidebar-scrollbar) {
    display: flex;
    width: 8px;
    padding: 2px;
    touch-action: none;
    user-select: none;
    background: transparent;
  }

  :global(.sidebar-thumb) {
    flex: 1;
    border-radius: 999px;
    background: var(--scrollbar-thumb-bg);
  }

  :global(.sidebar-thumb:hover) {
    background: var(--scrollbar-thumb-hover-bg);
  }
</style>
