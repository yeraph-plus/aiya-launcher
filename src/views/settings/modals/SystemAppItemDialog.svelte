<script lang="ts">
  import { Dialog } from 'bits-ui';
  import { invoke } from '@tauri-apps/api/core';
  import { Check, X } from '@lucide/svelte';
  import type { AppConfig, LauncherItem, Group } from '../../../types';
  import { m } from '../../../paraglide/messages';
  import { locale } from '../../../lib/i18n';
  import Icon from '../../../components/Icon.svelte';
  import { SYSTEM_APP_META, SYSTEM_APP_KEYS } from '../../../lib/systemApps';

  /**
   * SystemApp launcher item dialog.
   *
   * Single source of truth: the user picks one key from the dropdown; name
   * and icon are filled in from `SYSTEM_APP_META` at save time. No icon
   * picker, no name field, no path field — the SystemApp set is fixed and
   * exhaustively mapped.
   */
  interface Props {
    open: boolean;
    item: LauncherItem | null;
    group: Group;
    onOpenChange: (open: boolean) => void;
    onSaved: (config: AppConfig) => void;
  }

  let { open, item, group, onOpenChange, onSaved }: Props = $props();

  $effect(() => {
    void $locale;
  });

  function empty(): LauncherItem {
    return { id: '', name: '', path: '', args: undefined };
  }

  let form = $state<LauncherItem>(empty());
  let saving = $state(false);
  let errorMessage = $state('');

  $effect(() => {
    if (open) {
      form = item ? { ...item } : empty();
      saving = false;
      errorMessage = '';
    }
  });

  const isNew = $derived(item === null);

  // Re-derive the dropdown options on locale switch so the displayed names
  // follow the current language without forcing the user to re-save items.
  const options = $derived.by(() => {
    void $locale;
    return SYSTEM_APP_KEYS.map((key) => ({ key, label: SYSTEM_APP_META[key].label() }));
  });

  const selectedMeta = $derived.by(() => SYSTEM_APP_META[form.path]);

  const canSave = $derived(!saving && form.path in SYSTEM_APP_META);

  async function save() {
    if (!canSave) return;
    errorMessage = '';
    saving = true;
    const meta = SYSTEM_APP_META[form.path];
    const payload: LauncherItem = {
      id: form.id || crypto.randomUUID(),
      // Derive both fields from the meta table — the user never edits them.
      path: form.path,
      name: meta.label(),
      icon: meta.icon,
      description: form.description?.trim() || undefined,
      // SystemApp doesn't carry args/elevated — sweep stale values just in
      // case the dialog was opened on a freshly-cloned item from another type.
      args: undefined,
      elevated: undefined,
    };
    try {
      if (isNew) {
        await invoke('add_item', { groupId: group.id, item: payload });
      } else {
        await invoke('update_item', { groupId: group.id, item: payload });
      }
      const updated = await invoke<AppConfig>('get_config');
      onSaved(updated);
      onOpenChange(false);
    } catch (err) {
      errorMessage = String(err);
    } finally {
      saving = false;
    }
  }
</script>

<Dialog.Root {open} {onOpenChange}>
  <Dialog.Portal>
    <Dialog.Overlay class="fixed inset-0 z-50 bg-black/40" />
    <Dialog.Content
      class="fixed left-1/2 top-1/2 z-50 w-[420px] max-h-[85vh] -translate-x-1/2 -translate-y-1/2
             overflow-y-auto rounded-xl border border-border bg-[color:var(--bg-color)]
             p-5 shadow-2xl"
    >
      <Dialog.Title class="text-[15px] font-semibold text-fg">
        {isNew ? m.modal_add_item() : m.modal_edit_item()}
      </Dialog.Title>
      <Dialog.Description class="mt-1 text-[12px] text-fg-muted">
        {m.modal_item_subtitle({ type: m.item_type_system_app(), group: group.name })}
      </Dialog.Description>

      <div class="mt-4 flex flex-col gap-3">
        <div>
          <label class="mb-1 block text-[12px] font-medium text-fg" for="sysapp-key">
            {m.field_system_app()}
          </label>
          <select
            id="sysapp-key"
            value={form.path}
            onchange={(e) => (form.path = (e.target as HTMLSelectElement).value)}
            class="w-full rounded-md border border-input-border bg-input-bg px-2.5 py-1.5
                   text-[13px] text-fg outline-none transition-colors duration-150
                   focus:border-accent"
          >
            <option value="">{m.placeholder_select()}</option>
            {#each options as opt (opt.key)}
              <option value={opt.key}>{opt.label}</option>
            {/each}
          </select>
        </div>

        <!-- Preview of the resolved icon + label — confirms the selection
             without requiring the user to commit to see what it looks like. -->
        {#if selectedMeta}
          <div
            class="flex items-center gap-3 rounded-md border border-border bg-input-bg/40 px-3 py-2"
          >
            <span class="inline-flex h-9 w-9 shrink-0 items-center justify-center rounded-md
                         border border-border bg-[color:var(--bg-color)] text-fg-muted">
              <Icon icon={selectedMeta.icon} size={22} />
            </span>
            <div class="min-w-0">
              <div class="truncate text-[13px] font-medium text-fg">{selectedMeta.label()}</div>
              <div class="text-[10px] text-fg-muted">{m.icon_auto_extracted_help()}</div>
            </div>
          </div>
        {/if}

        <!-- Description -->
        <div>
          <label class="mb-1 block text-[12px] font-medium text-fg" for="sysapp-desc">
            {m.field_description()}
          </label>
          <textarea
            id="sysapp-desc"
            bind:value={form.description}
            placeholder={m.placeholder_description()}
            rows="2"
            class="w-full resize-none rounded-md border border-input-border bg-input-bg px-2.5
                   py-1.5 text-[13px] text-fg outline-none transition-colors duration-150
                   focus:border-accent"
          ></textarea>
        </div>
      </div>

      {#if errorMessage}
        <div
          role="alert"
          class="mt-4 rounded-md border border-danger/40 bg-[color:rgba(231,76,60,0.1)]
                 px-3 py-2 text-[12px] text-danger"
        >
          <span class="font-semibold">{m.item_save_error_title()}: </span>{errorMessage}
        </div>
      {/if}

      <div class="mt-5 flex justify-end gap-2">
        <Dialog.Close
          class="inline-flex items-center gap-1.5 rounded-md border border-input-border
                 bg-transparent px-3 py-1.5 text-[12px] text-fg transition-colors duration-150
                 hover:bg-hover"
        >
          <X size={14} />
          {m.btn_cancel()}
        </Dialog.Close>
        <button
          type="button"
          onclick={save}
          disabled={!canSave}
          class="inline-flex items-center gap-1.5 rounded-md border-0 bg-accent px-3 py-1.5
                 text-[12px] font-medium text-white transition-colors duration-150
                 hover:bg-accent-hover disabled:cursor-not-allowed disabled:opacity-50"
        >
          <Check size={14} />
          {m.btn_save()}
        </button>
      </div>
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>
