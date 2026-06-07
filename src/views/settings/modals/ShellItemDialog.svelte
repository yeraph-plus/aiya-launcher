<script lang="ts">
  import { Dialog } from 'bits-ui';
  import { invoke } from '@tauri-apps/api/core';
  import { Check, X } from '@lucide/svelte';
  import type { AppConfig, LauncherItem, Group } from '../../../types';
  import { m } from '../../../paraglide/messages';
  import { locale } from '../../../lib/i18n';
  import IconPicker from '../controls/IconPicker.svelte';

  /**
   * Shell launcher item dialog.
   *
   * Shell items keep the full manual form: the user types the displayed
   * name, picks an icon from the Lucide palette, sets the working directory
   * and the command line. Adds the new description field and the
   * "Run as administrator" toggle (which spawns cmd.exe via UAC).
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

  const canSave = $derived.by(() => {
    if (saving) return false;
    if (!form.name.trim() || !form.path.trim()) return false;
    if (!form.args?.trim()) return false;
    return true;
  });

  async function save() {
    if (!canSave) return;
    errorMessage = '';
    saving = true;
    const payload: LauncherItem = {
      ...form,
      id: form.id || crypto.randomUUID(),
      args: form.args?.trim() || undefined,
      icon: form.icon?.trim() || undefined,
      description: form.description?.trim() || undefined,
      elevated: form.elevated ? true : undefined,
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
      class="fixed left-1/2 top-1/2 z-50 w-[440px] max-h-[85vh] -translate-x-1/2 -translate-y-1/2
             overflow-y-auto rounded-xl border border-border bg-[color:var(--bg-color)]
             p-5 shadow-2xl"
    >
      <Dialog.Title class="text-[15px] font-semibold text-fg">
        {isNew ? m.modal_add_item() : m.modal_edit_item()}
      </Dialog.Title>
      <Dialog.Description class="mt-1 text-[12px] text-fg-muted">
        {m.modal_item_subtitle({ type: m.item_type_shell(), group: group.name })}
      </Dialog.Description>

      <div class="mt-4 flex flex-col gap-3">
        <div>
          <label class="mb-1 block text-[12px] font-medium text-fg" for="shell-name">
            {m.field_name()}
          </label>
          <input
            id="shell-name"
            type="text"
            bind:value={form.name}
            placeholder={m.placeholder_app_name()}
            class="w-full rounded-md border border-input-border bg-input-bg px-2.5 py-1.5
                   text-[13px] text-fg outline-none transition-colors duration-150
                   focus:border-accent"
          />
        </div>

        <div>
          <label class="mb-1 block text-[12px] font-medium text-fg" for="shell-dir">
            {m.field_startup_directory()}
          </label>
          <input
            id="shell-dir"
            type="text"
            bind:value={form.path}
            placeholder={m.placeholder_startup_directory()}
            class="w-full rounded-md border border-input-border bg-input-bg px-2.5 py-1.5
                   text-[13px] text-fg outline-none transition-colors duration-150
                   focus:border-accent"
          />
        </div>

        <div>
          <label class="mb-1 block text-[12px] font-medium text-fg" for="shell-cmd">
            {m.field_command_line()}
          </label>
          <input
            id="shell-cmd"
            type="text"
            bind:value={form.args}
            placeholder={m.placeholder_command_line()}
            class="w-full rounded-md border border-input-border bg-input-bg px-2.5 py-1.5
                   text-[13px] text-fg outline-none transition-colors duration-150
                   focus:border-accent"
          />
        </div>

        <div>
          <span class="mb-1 block text-[12px] font-medium text-fg">{m.field_icon()}</span>
          <IconPicker value={form.icon} onChange={(next) => (form.icon = next)} />
        </div>

        <div>
          <label class="mb-1 block text-[12px] font-medium text-fg" for="shell-desc">
            {m.field_description()}
          </label>
          <textarea
            id="shell-desc"
            bind:value={form.description}
            placeholder={m.placeholder_description()}
            rows="2"
            class="w-full resize-none rounded-md border border-input-border bg-input-bg px-2.5
                   py-1.5 text-[13px] text-fg outline-none transition-colors duration-150
                   focus:border-accent"
          ></textarea>
        </div>

        <div>
          <label class="flex items-center gap-2 text-[12px] font-medium text-fg">
            <input
              type="checkbox"
              bind:checked={form.elevated}
              class="h-4 w-4 rounded border-input-border text-accent focus:ring-accent"
            />
            {m.field_elevated()}
          </label>
          <span class="mt-1 block text-[11px] text-fg-muted">{m.field_elevated_desc()}</span>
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
