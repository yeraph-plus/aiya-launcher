<script lang="ts">
  import { Plus, Pencil, Trash2 } from '@lucide/svelte';
  import type { Group, LauncherItem, ItemType } from '../../types';
  import Icon from '../../components/Icon.svelte';
  import { m } from '../../paraglide/messages';
  import { locale } from '../../lib/i18n';

  /**
   * Right pane for the "viewing a group" context.
   *
   * Top bar surfaces the group's identity (icon + name + type badge) and
   * exposes Edit / Delete affordances that the parent hooks back to the
   * shared GroupEditDialog and delete flow.
   *
   * Below the bar: items list with per-row edit/delete + an "Add Item" CTA.
   */
  interface Props {
    group: Group;
    onEditGroup: (group: Group) => void;
    onDeleteGroup: (group: Group) => void;
    onAddItem: () => void;
    onEditItem: (item: LauncherItem) => void;
    onDeleteItem: (item: LauncherItem) => void;
  }

  let {
    group,
    onEditGroup,
    onDeleteGroup,
    onAddItem,
    onEditItem,
    onDeleteItem,
  }: Props = $props();

  $effect(() => {
    void $locale;
  });

  function itemTypeLabel(t: ItemType): string {
    switch (t) {
      case 'Program': return m.item_type_program();
      case 'Url': return m.item_type_url();
      case 'SystemApp': return m.item_type_system_app();
      case 'Shell': return m.item_type_shell();
      case 'Webview': return m.item_type_webview();
    }
  }

  // Badge colors keyed by itemType. Inline so dark-mode mapping piggybacks
  // on Tailwind's `dark:` variant; if more themes are added, lift to a
  // helper in `lib/badge.ts`.
  function badgeClasses(t: ItemType): string {
    switch (t) {
      case 'Program':
        return 'bg-emerald-100 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-300';
      case 'Url':
        return 'bg-indigo-100 text-indigo-700 dark:bg-indigo-900/40 dark:text-indigo-300';
      case 'SystemApp':
        return 'bg-amber-100 text-amber-700 dark:bg-amber-900/40 dark:text-amber-300';
      case 'Shell':
        return 'bg-cyan-100 text-cyan-700 dark:bg-cyan-900/40 dark:text-cyan-300';
      case 'Webview':
        return 'bg-violet-100 text-violet-700 dark:bg-violet-900/40 dark:text-violet-300';
    }
  }
</script>

<div class="flex h-full flex-col">
  <!-- Group properties bar -->
  <header class="flex items-center justify-between gap-3 border-b border-border px-5 py-3">
    <div class="flex min-w-0 items-center gap-3">
      <span
        class="inline-flex h-9 w-9 shrink-0 items-center justify-center rounded-md
               border border-border bg-input-bg text-fg-muted"
      >
        <Icon icon={group.icon} size={20} />
      </span>
      <div class="min-w-0">
        <div class="flex items-center gap-2">
          <h2 class="truncate text-[15px] font-semibold text-fg">{group.name}</h2>
          <span
            class="shrink-0 rounded px-1.5 py-0.5 text-[10px] font-semibold uppercase tracking-wide
                   {badgeClasses(group.itemType)}"
          >
            {itemTypeLabel(group.itemType)}
          </span>
          {#if !group.enabled}
            <span
              class="shrink-0 rounded px-1.5 py-0.5 text-[10px] font-semibold uppercase tracking-wide
                     bg-zinc-200 text-zinc-600 dark:bg-zinc-700 dark:text-zinc-300"
            >
              {m.group_badge_disabled()}
            </span>
          {/if}
        </div>
        <span class="mt-0.5 block text-[11px] text-fg-muted">
          {m.group_count_items({ count: group.items.length })}
        </span>
      </div>
    </div>
    <div class="flex shrink-0 items-center gap-1">
      <button
        type="button"
        onclick={() => onEditGroup(group)}
        title={m.btn_edit_group()}
        class="inline-flex h-8 w-8 items-center justify-center rounded-md text-fg-muted
               transition-colors duration-150 hover:bg-hover hover:text-fg"
      >
        <Pencil size={14} />
      </button>
      <button
        type="button"
        onclick={() => onDeleteGroup(group)}
        title={m.btn_delete_group()}
        class="inline-flex h-8 w-8 items-center justify-center rounded-md text-fg-muted
               transition-colors duration-150 hover:bg-[color:rgba(231,76,60,0.15)] hover:text-danger"
      >
        <Trash2 size={14} />
      </button>
    </div>
  </header>

  <!-- Items list -->
  <section class="flex min-h-0 flex-1 flex-col px-5 py-4">
    <div class="mb-3 flex items-center justify-between">
      <h3 class="text-[13px] font-semibold text-fg">{m.settings_group_items()}</h3>
      <button
        type="button"
        onclick={onAddItem}
        class="inline-flex items-center gap-1.5 rounded-md bg-accent px-3 py-1.5 text-[12px]
               font-medium text-white transition-colors duration-150 hover:bg-accent-hover"
      >
        <Plus size={14} />
        {m.btn_add_item()}
      </button>
    </div>

    {#if group.items.length === 0}
      <p class="rounded-md border border-dashed border-border p-6 text-center text-[12px] text-fg-muted">
        {m.empty_no_items_in_group()}
      </p>
    {:else}
      <div class="flex flex-col gap-0.5">
        {#each group.items as item (item.id)}
          <div
            class="flex items-center justify-between rounded-md px-3 py-2
                   transition-colors duration-150 hover:bg-hover"
          >
            <div class="flex min-w-0 items-center gap-3">
              <span class="inline-flex h-6 w-6 shrink-0 items-center justify-center text-fg-muted">
                <Icon icon={item.icon} size={16} />
              </span>
              <div class="min-w-0">
                <div class="truncate text-[13px] text-fg">{item.name}</div>
                <div class="truncate text-[11px] text-fg-muted">{item.path}</div>
                {#if item.description?.trim()}
                  <div class="truncate text-[11px] italic text-fg-muted/80">{item.description}</div>
                {/if}
              </div>
            </div>
            <div class="flex shrink-0 items-center gap-1">
              <button
                type="button"
                onclick={() => onEditItem(item)}
                title={m.btn_edit()}
                class="inline-flex h-7 w-7 items-center justify-center rounded-md text-fg-muted
                       transition-colors duration-150 hover:bg-hover hover:text-fg"
              >
                <Pencil size={13} />
              </button>
              <button
                type="button"
                onclick={() => onDeleteItem(item)}
                title={m.btn_delete()}
                class="inline-flex h-7 w-7 items-center justify-center rounded-md text-fg-muted
                       transition-colors duration-150 hover:bg-[color:rgba(231,76,60,0.15)] hover:text-danger"
              >
                <Trash2 size={13} />
              </button>
            </div>
          </div>
        {/each}
      </div>
    {/if}
  </section>
</div>
