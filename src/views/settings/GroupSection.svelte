<script lang="ts">
  import { Pencil, Trash2 } from "@lucide/svelte";
  import type { AppConfig, Group, ItemType, LauncherItem } from "../../types";
  import Icon from "../../components/Icon.svelte";
  import ItemInlineEditor from "./ItemInlineEditor.svelte";
  import DeleteGroupDialog from "./modals/DeleteGroupDialog.svelte";
  import { m } from "../../paraglide/messages";
  import { locale } from "../../lib/i18n";

  /**
   * Right pane for the "viewing a group" context.
   *
   * Top bar surfaces the group's identity (icon + name + type badge) and
   * exposes Edit / Delete affordances that the parent hooks back to the
   * shared GroupEditDialog and delete flow.
   *
   * Below the bar: an always-visible inline "add item" form plus the existing
   * items list. Choosing Edit temporarily swaps the add form into edit mode;
   * save/cancel returns to a fresh add form.
   */
  interface Props {
    group: Group;
    onEditGroup: (group: Group) => void;
    onDeleteGroup: (group: Group) => void;
    onDeleteItem: (item: LauncherItem) => void;
    onConfigChanged: (config: AppConfig) => void;
  }

  let {
    group,
    onEditGroup,
    onDeleteGroup,
    onDeleteItem,
    onConfigChanged,
  }: Props = $props();

  let editingItem = $state<LauncherItem | null>(null);
  let addFormVersion = $state(0);
  let deleteDialogOpen = $state(false);

  $effect(() => {
    void $locale;
  });

  function itemTypeLabel(itemType: ItemType): string {
    switch (itemType) {
      case "Program":
        return m.item_type_program();
      case "Url":
        return m.item_type_url();
      case "SystemApp":
        return m.item_type_system_app();
      case "Shell":
        return m.item_type_shell();
      case "Webview":
        return m.item_type_webview();
      case "Explore":
        return m.item_type_explore();
    }
  }

  const itemFormTitle = $derived(
    editingItem ? m.modal_edit_item() : m.modal_add_item(),
  );
  const itemFormDescription = $derived(
    m.modal_item_subtitle({
      type: itemTypeLabel(group.itemType),
      group: group.name,
    }),
  );
</script>

<div class="flex h-full flex-col">
  <!-- Group properties bar -->
  <header
    class="flex items-center justify-between gap-3 border-b border-border px-5 py-3"
  >
    <div class="flex min-w-0 items-center gap-3">
      <span
        class="inline-flex h-9 w-9 shrink-0 items-center justify-center rounded-md
               border border-border bg-input-bg text-fg-muted"
      >
        <Icon icon={group.icon} size={20} />
      </span>
      <div class="min-w-0 flex-1">
        <div class="flex min-w-0 items-center gap-2">
          <h2 class="truncate text-[15px] font-semibold text-fg my-1">
            {group.name} - 
            {editingItem ? m.modal_edit_item() : m.modal_add_item()}
          </h2>
        </div>
        {#if !group.enabled}
          <span
            class="shrink-0 rounded px-1.5 py-0.5 text-[10px] font-semibold uppercase tracking-wide
                     bg-zinc-200 text-zinc-600 dark:bg-zinc-700 dark:text-zinc-300"
          >
            {m.group_badge_disabled()}
          </span>
        {/if}
        <span
          class="shrink-0 rounded px-1.5 py-0.5 text-[10px] font-semibold uppercase tracking-wide
                   bg-input-bg text-fg-muted"
        >
          {itemTypeLabel(group.itemType)}
        </span>
        <span
          class="shrink-0 rounded px-1.5 py-0.5 text-[10px] font-semibold uppercase tracking-wide
                   bg-input-bg text-fg-muted"
        >
          {m.group_count_items({ count: group.items.length })}
        </span>
      </div>
    </div>
    <div class="flex shrink-0 items-center gap-1">
      <button
        type="button"
        onclick={() => onEditGroup(group)}
        title={m.btn_edit_group()}
        class="properties-bar-button"
      >
        <Pencil size={14} />
        <span>{m.btn_edit_group()}</span>
      </button>
      <button
        type="button"
        onclick={() => (deleteDialogOpen = true)}
        title={m.btn_delete_group()}
        class="properties-bar-button properties-bar-button-danger"
      >
        <Trash2 size={14} />
        <span>{m.btn_delete_group()}</span>
      </button>
    </div>
  </header>

  <!-- Inline add/edit form + items list -->
  <section class="flex min-h-0 flex-1 flex-col px-5 py-4">
    {#key editingItem?.id ?? `new-${addFormVersion}`}
      <ItemInlineEditor
        itemType={group.itemType}
        {editingItem}
        {group}
        onSaved={(config) => {
          editingItem = null;
          addFormVersion += 1;
          onConfigChanged(config);
        }}
        onDismiss={() => {
          if (editingItem !== null) {
            editingItem = null;
            return;
          }
          addFormVersion += 1;
        }}
      />
    {/key}

    <div class="mt-5">
      <div class="mb-3 flex items-center justify-between">
        <h3 class="text-[13px] font-semibold text-fg">
          {m.settings_group_items()}
        </h3>
      </div>

      {#if group.items.length === 0}
        <p
          class="rounded-md border border-dashed border-border p-6 text-center text-[12px] text-fg-muted"
        >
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
                <span
                  class="inline-flex h-6 w-6 shrink-0 items-center justify-center text-fg-muted"
                >
                  <Icon icon={item.icon} size={16} />
                </span>
                <div class="min-w-0">
                  <div class="truncate text-[13px] text-fg">{item.name}</div>
                  <div class="truncate text-[11px] text-fg-muted">
                    {item.path}
                  </div>
                  {#if item.description?.trim()}
                    <div class="truncate text-[11px] italic text-fg-muted/80">
                      {item.description}
                    </div>
                  {/if}
                </div>
              </div>
              <div class="flex shrink-0 items-center gap-1">
                <button
                  type="button"
                  onclick={() => (editingItem = item)}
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
    </div>
  </section>
</div>

<DeleteGroupDialog
  open={deleteDialogOpen}
  {group}
  onOpenChange={(open) => (deleteDialogOpen = open)}
  onConfirm={onDeleteGroup}
/>

<style>
  @reference '../../assets/global.css';

  .properties-bar-button {
    @apply inline-flex w-full items-center gap-2 rounded-lg border border-transparent
           px-1.5 py-1 text-left text-[12.5px] text-fg transition-colors duration-150;
    background: transparent;
  }

  .properties-bar-button:hover {
    background: var(--hover-bg);
    color: var(--text-color);
  }

  .properties-bar-button-danger:hover {
    color: var(--danger-color);
    background: rgba(231, 76, 60, 0.15);
  }
</style>
