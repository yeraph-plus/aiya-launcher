<script lang="ts">
  import { ScrollArea } from "bits-ui";
  import { Plus, Settings as Cog, Info, Terminal } from "@lucide/svelte";
  import type { Group, ItemType } from "../../types";
  import Icon from "../../components/Icon.svelte";
  import { m } from "../../paraglide/messages";
  import { locale } from "../../lib/i18n";

  /**
   * Left navigation pane for the redesigned settings.
   *
   */
  type ActiveSection =
    | { type: "group"; id: string }
    | { type: "general" }
    | { type: "about" };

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
    return activeSection.type === "group" && activeSection.id === id;
  }

  function itemTypeLabel(t: ItemType): string {
    switch (t) {
      case "Program": return m.item_type_program();
      case "Url": return m.item_type_url();
      case "SystemApp": return m.item_type_system_app();
      case "Shell": return m.item_type_shell();
      case "Webview": return m.item_type_webview();
      case "Explore": return m.item_type_explore();
    }
  }

  function badgeClasses(t: ItemType): string {
    switch (t) {
      case "Program":
        return "type-badge badge-program";
      case "Url":
        return "type-badge badge-url";
      case "SystemApp":
        return "type-badge badge-system-app";
      case "Shell":
        return "type-badge badge-shell";
      case "Webview":
        return "type-badge badge-webview";
      case "Explore":
        return "type-badge badge-explore";
    }
  }
</script>

<aside
  class="flex h-full w-60 shrink-0 flex-col border-r border-border/80 bg-[color:var(--bg-color)]"
>
  <!-- Section header for the group list. -->
  <!-- 边栏标题区域：包含图标和分组标题，采用横向布局 -->
  <div class="flex items-center gap-3 p-4">
    <span
      class="inline-flex h-9 w-9 shrink-0 items-center justify-center rounded-md border border-border bg-input-bg text-fg-muted"
    >
      <Terminal size={20} />
    </span>
    <span class="text-sm font-semibold uppercase tracking-wider text-fg-muted">
      {m.settings_section_groups()}
    </span>
  </div>

  <!-- Group list grows to fill the upper region; ScrollArea handles overflow. -->
  <ScrollArea.Root class="min-h-0 flex-1" type="auto" scrollHideDelay={400}>
    <ScrollArea.Viewport class="h-full w-full">
      <div class="flex flex-col gap-1 px-2 pb-3">
        {#each groups as group (group.id)}
          <button
            type="button"
            onclick={() => onSelectGroup(group.id)}
            class="sidebar-button group"
            class:active={isActiveGroup(group.id)}
          >
            <span
              class="inline-flex h-5 w-5 shrink-0 items-center justify-center text-fg-muted"
            >
              <Icon icon={group.icon} size={16} />
            </span>
            <span class="min-w-0 flex-1 truncate">{group.name}</span>
            <span
              class="shrink-0 rounded px-1.5 py-0.5 text-[10px] font-semibold uppercase tracking-wide
                     {badgeClasses(group.itemType)}"
            >
              {itemTypeLabel(group.itemType)}
            </span>
            <span
              class="shrink-0 rounded-sm bg-input-bg px-1.5 py-0.5 text-[10px] text-fg-muted tabular-nums"
            >
              {group.items.length}
            </span>
          </button>
        {/each}
        <button
          type="button"
          onclick={onAddGroup}
          title={m.btn_add_group()}
          class="sidebar-button add-group-button"
        >
          <span
            class="inline-flex h-5 w-5 shrink-0 items-center justify-center text-fg-muted"
          >
            <Plus size={16} />
          </span>
          <span class="min-w-0 flex-1 truncate">{m.btn_add_group()}</span>
        </button>
        {#if groups.length === 0}
          <p class="px-2 py-2 text-[11px] text-fg-muted">
            {m.empty_no_groups()}
          </p>
        {/if}
      </div>
    </ScrollArea.Viewport>
    <ScrollArea.Scrollbar orientation="vertical" class="sidebar-scrollbar">
      <ScrollArea.Thumb class="sidebar-thumb" />
    </ScrollArea.Scrollbar>
  </ScrollArea.Root>

  <!-- Bottom nav: settings + about. -->
  <div class="flex flex-col gap-1 border-t border-border/80 p-2">
    <button
      type="button"
      onclick={onSelectGeneral}
      class="sidebar-button"
      class:active={activeSection.type === "general"}
    >
      <Cog size={15} class="shrink-0 opacity-70" />
      <span>{m.settings_nav_general()}</span>
    </button>
    <button
      type="button"
      onclick={onSelectAbout}
      class="sidebar-button"
      class:active={activeSection.type === "about"}
    >
      <Info size={15} class="shrink-0 opacity-70" />
      <span>{m.settings_nav_about()}</span>
    </button>
  </div>
</aside>

<style>
  @reference '../../assets/global.css';

  .sidebar-button {
    @apply inline-flex w-full items-center gap-2 rounded-lg border border-transparent
           px-2.5 py-2 text-left text-[12.5px] text-fg transition-colors duration-150;
    background: transparent;
  }

  .sidebar-button:hover {
    background: var(--hover-bg);
  }

  .add-group-button {
    @apply border border-dashed border-border/80 text-fg-muted;
  }

  .add-group-button:hover {
    @apply border-accent/50 text-fg;
  }

  .active {
    @apply border-transparent bg-accent text-white;
  }

  .group:not(.active) {
    background: transparent;
  }

  .group:not(.active):hover {
    background: var(--hover-bg);
  }
  .active :global(.text-fg-muted) {
    color: rgba(255, 255, 255, 0.8);
  }
  .active :global(.bg-input-bg) {
    background: rgba(255, 255, 255, 0.14);
  }
  .active .type-badge {
    background: rgba(255, 255, 255, 0.14);
    color: rgba(255, 255, 255, 0.92);
  }
  .active :global(svg) {
    color: #ffffff;
    opacity: 1;
  }

  .type-badge {
    transition: background-color 150ms ease, color 150ms ease;
  }

  .badge-program {
    background: rgba(16, 185, 129, 0.14);
    color: #047857;
  }

  .badge-url {
    background: rgba(99, 102, 241, 0.14);
    color: #4338ca;
  }

  .badge-system-app {
    background: rgba(245, 158, 11, 0.16);
    color: #b45309;
  }

  .badge-shell {
    background: rgba(6, 182, 212, 0.15);
    color: #0f766e;
  }

  .badge-webview {
    background: rgba(139, 92, 246, 0.15);
    color: #6d28d9;
  }

  .badge-explore {
    background: rgba(244, 63, 94, 0.14);
    color: #be123c;
  }

  :global([data-theme='dark']) .badge-program {
    background: rgba(16, 185, 129, 0.24);
    color: #6ee7b7;
  }

  :global([data-theme='dark']) .badge-url {
    background: rgba(99, 102, 241, 0.24);
    color: #a5b4fc;
  }

  :global([data-theme='dark']) .badge-system-app {
    background: rgba(245, 158, 11, 0.24);
    color: #fcd34d;
  }

  :global([data-theme='dark']) .badge-shell {
    background: rgba(6, 182, 212, 0.24);
    color: #67e8f9;
  }

  :global([data-theme='dark']) .badge-webview {
    background: rgba(139, 92, 246, 0.24);
    color: #c4b5fd;
  }

  :global([data-theme='dark']) .badge-explore {
    background: rgba(244, 63, 94, 0.24);
    color: #fda4af;
  }

  @media (prefers-color-scheme: dark) {
    :global(:root:not([data-theme='light'])) .badge-program {
      background: rgba(16, 185, 129, 0.24);
      color: #6ee7b7;
    }

    :global(:root:not([data-theme='light'])) .badge-url {
      background: rgba(99, 102, 241, 0.24);
      color: #a5b4fc;
    }

    :global(:root:not([data-theme='light'])) .badge-system-app {
      background: rgba(245, 158, 11, 0.24);
      color: #fcd34d;
    }

    :global(:root:not([data-theme='light'])) .badge-shell {
      background: rgba(6, 182, 212, 0.24);
      color: #67e8f9;
    }

    :global(:root:not([data-theme='light'])) .badge-webview {
      background: rgba(139, 92, 246, 0.24);
      color: #c4b5fd;
    }

    :global(:root:not([data-theme='light'])) .badge-explore {
      background: rgba(244, 63, 94, 0.24);
      color: #fda4af;
    }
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
