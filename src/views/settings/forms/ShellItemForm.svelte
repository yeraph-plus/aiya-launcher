<script lang="ts">
  import type { AppConfig, Group, LauncherItem } from '../../../types';
  import { m } from '../../../paraglide/messages';
  import { locale } from '../../../lib/i18n';
  import { useItemDialog } from '../../../lib/itemDialog.svelte';
  import IconPicker from '../controls/IconPicker.svelte';
  import ItemFormShell from '../ItemFormShell.svelte';

  /**
   * Shell launcher item inline form.
   *
   * Shell items keep the full manual form: the user types the displayed
   * name, picks an icon from the Lucide palette, sets the working directory
   * and the command line. Includes the description field and the
   * "Run as administrator" toggle.
   */
  interface Props {
    editingItem: LauncherItem | null;
    group: Group;
    onSaved: (config: AppConfig) => void;
    onDismiss: () => void;
  }

  let { editingItem, group, onSaved, onDismiss }: Props = $props();

  $effect(() => {
    void $locale;
  });

  function empty(): LauncherItem {
    return { id: '', name: '', path: '', args: undefined };
  }

  const dialog = useItemDialog({
    getOpen: () => true,
    getItem: () => editingItem,
    getGroup: () => group,
    onOpenChange: (next) => { if (!next) onDismiss(); },
    onSaved: (updated) => onSaved(updated),
    createEmpty: empty,
    isValid: (form) => !!form.name.trim() && !!form.path.trim() && !!form.args?.trim(),
    buildPayload: (form) => ({
      ...form,
      args: form.args?.trim() || undefined,
      icon: form.icon?.trim() || undefined,
      description: form.description?.trim() || undefined,
      elevated: form.elevated ? true : undefined,
    }),
  });
</script>

<ItemFormShell
  canSave={dialog.canSave}
  saving={dialog.saving}
  errorMessage={dialog.errorMessage}
  onCancel={onDismiss}
  onSave={() => dialog.save()}
>
  <div>
    <label class="mb-1 block text-[12px] font-medium text-fg" for="shell-name">
      {m.field_name()}
    </label>
    <input
      id="shell-name"
      type="text"
      bind:value={dialog.form.name}
      placeholder={m.placeholder_app_name()}
      class="w-full rounded-md border border-input-border bg-input-bg px-2.5 py-1.5
             text-[13px] text-fg outline-none transition-colors duration-150 focus:border-accent"
    />
  </div>

  <div>
    <label class="mb-1 block text-[12px] font-medium text-fg" for="shell-dir">
      {m.field_startup_directory()}
    </label>
    <input
      id="shell-dir"
      type="text"
      bind:value={dialog.form.path}
      placeholder={m.placeholder_startup_directory()}
      class="w-full rounded-md border border-input-border bg-input-bg px-2.5 py-1.5
             text-[13px] text-fg outline-none transition-colors duration-150 focus:border-accent"
    />
  </div>

  <div>
    <label class="mb-1 block text-[12px] font-medium text-fg" for="shell-cmd">
      {m.field_command_line()}
    </label>
    <input
      id="shell-cmd"
      type="text"
      bind:value={dialog.form.args}
      placeholder={m.placeholder_command_line()}
      class="w-full rounded-md border border-input-border bg-input-bg px-2.5 py-1.5
             text-[13px] text-fg outline-none transition-colors duration-150 focus:border-accent"
    />
  </div>

  <div>
    <span class="mb-1 block text-[12px] font-medium text-fg">{m.field_icon()}</span>
    <IconPicker value={dialog.form.icon} onChange={(next) => (dialog.form.icon = next)} />
  </div>

  <div>
    <label class="mb-1 block text-[12px] font-medium text-fg" for="shell-desc">
      {m.field_description()}
    </label>
    <textarea
      id="shell-desc"
      bind:value={dialog.form.description}
      placeholder={m.placeholder_description()}
      rows="2"
      class="w-full resize-none rounded-md border border-input-border bg-input-bg px-2.5
             py-1.5 text-[13px] text-fg outline-none transition-colors duration-150 focus:border-accent"
    ></textarea>
  </div>

  <div>
    <label class="flex items-center gap-2 text-[12px] font-medium text-fg">
      <input
        type="checkbox"
        bind:checked={dialog.form.elevated}
        class="h-4 w-4 rounded border-input-border text-accent focus:ring-accent"
      />
      {m.field_elevated()}
    </label>
    <span class="mt-1 block text-[11px] text-fg-muted">{m.field_elevated_desc()}</span>
  </div>
</ItemFormShell>
