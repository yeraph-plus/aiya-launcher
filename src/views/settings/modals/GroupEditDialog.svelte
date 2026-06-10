<script lang="ts">
  import { Dialog } from 'bits-ui';
  import { addGroup, getConfig, updateGroup } from '../../../lib/api';
  import { Check, X } from '@lucide/svelte';
  import type { AppConfig, Group, ItemType } from '../../../types';
  import { m } from '../../../paraglide/messages';
  import { locale } from '../../../lib/i18n';
  import IconPicker from '../controls/IconPicker.svelte';

  /**
   * Add / edit dialog for a launcher group.
   *
   * `group=null` switches to "add" mode; passing an existing group switches
   * to "edit" mode and pre-populates the form. The dialog manages its own
   * form state (separate from the prop) so cancelling discards edits cleanly.
   *
   * On save, the dialog calls the backend, fetches a fresh config, and
   * hands it back via `onSaved` (which the parent uses to refresh and, in
   * the add case, to focus the new group).
   */
  interface Props {
    open: boolean;
    /** null = new group; non-null = edit existing group. */
    group: Group | null;
    onOpenChange: (open: boolean) => void;
    /** Called with refreshed config after a successful save. */
    onSaved: (config: AppConfig, savedGroup: Group) => void;
  }

  let { open, group, onOpenChange, onSaved }: Props = $props();

  $effect(() => {
    void $locale;
  });

  function emptyGroup(): Group {
    return { id: '', name: '', icon: undefined, itemType: 'Program', enabled: true, items: [] };
  }

  let form = $state<Group>(emptyGroup());
  let saving = $state(false);

  // Whenever the dialog opens with a different group, reset the form.
  $effect(() => {
    if (open) {
      form = group
        ? { ...group, items: [...group.items] }
        : emptyGroup();
      saving = false;
    }
  });

  const isNew = $derived(group === null);
  const canSave = $derived(form.name.trim().length > 0 && !saving);

  async function save() {
    if (!canSave) return;
    saving = true;
    const payload: Group = {
      ...form,
      id: form.id || crypto.randomUUID(),
      icon: form.icon?.trim() || undefined,
      // For new groups, items always starts empty. For edit, preserve the
      // existing item list — the dialog never touches items.
      items: group ? group.items : [],
    };
    try {
      if (isNew) {
        await addGroup(payload);
      } else {
        await updateGroup(payload);
      }
      const updated = await getConfig();
      onSaved(updated, payload);
      onOpenChange(false);
    } catch (err) {
      console.error('Failed to save group:', err);
    } finally {
      saving = false;
    }
  }
</script>

<Dialog.Root {open} {onOpenChange}>
  <Dialog.Portal>
    <Dialog.Overlay
      class="fixed inset-0 z-50 bg-black/40 data-[state=open]:animate-in
             data-[state=closed]:animate-out data-[state=closed]:fade-out-0
             data-[state=open]:fade-in-0"
    />
    <Dialog.Content
      class="fixed left-1/2 top-1/2 z-50 w-[400px] max-h-[80vh] -translate-x-1/2 -translate-y-1/2
             overflow-y-auto rounded-xl border border-border bg-[color:var(--bg-color)]
             p-5 shadow-2xl"
    >
      <Dialog.Title class="text-[15px] font-semibold text-fg">
        {isNew ? m.modal_add_group() : m.modal_edit_group()}
      </Dialog.Title>
      <Dialog.Description class="sr-only">
        {isNew ? m.modal_add_group() : m.modal_edit_group()}
      </Dialog.Description>

      <div class="mt-4 flex flex-col gap-3">
        <div>
          <label class="mb-1 block text-[12px] font-medium text-fg" for="group-name">
            {m.field_group_name()}
          </label>
          <input
            id="group-name"
            type="text"
            bind:value={form.name}
            placeholder={m.placeholder_group_name()}
            class="w-full rounded-md border border-input-border bg-input-bg px-2.5 py-1.5
                   text-[13px] text-fg outline-none transition-colors duration-150
                   focus:border-accent"
          />
        </div>

        <div>
          <label class="mb-1 block text-[12px] font-medium text-fg" for="group-type">
            {m.field_launch_type()}
          </label>
          <select
            id="group-type"
            value={form.itemType}
            onchange={(e) => (form.itemType = (e.target as HTMLSelectElement).value as ItemType)}
            disabled={!isNew}
            class="w-full rounded-md border border-input-border bg-input-bg px-2.5 py-1.5
                   text-[13px] text-fg outline-none transition-colors duration-150
                   focus:border-accent disabled:cursor-not-allowed disabled:opacity-60"
          >
            <option value="Program">{m.launch_type_program()}</option>
            <option value="Url">{m.launch_type_url()}</option>
            <option value="SystemApp">{m.launch_type_system_app()}</option>
            <option value="Shell">{m.launch_type_shell()}</option>
            <option value="Webview">{m.launch_type_webview()}</option>
            <option value="Explore">{m.launch_type_explore()}</option>
          </select>
          <span class="mt-1 block text-[11px] text-fg-muted">
            {isNew ? m.launch_type_help() : m.launch_type_locked_help()}
          </span>
        </div>

        <div>
          <span class="mb-1 block text-[12px] font-medium text-fg">
            {m.field_group_icon()}
          </span>
          <IconPicker value={form.icon} onChange={(next) => (form.icon = next)} />
        </div>

        <div>
          <label class="flex items-center gap-2 text-[12px] font-medium text-fg">
            <input
              type="checkbox"
              bind:checked={form.enabled}
              class="h-4 w-4 rounded border-input-border text-accent focus:ring-accent"
            />
            {m.field_group_enabled()}
          </label>
          <span class="mt-1 block text-[11px] text-fg-muted">{m.field_group_enabled_desc()}</span>
        </div>
      </div>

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
