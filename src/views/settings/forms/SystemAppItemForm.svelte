<script lang="ts">
  import type { AppConfig, Group, LauncherItem } from '../../../types';
  import { m } from '../../../paraglide/messages';
  import { locale } from '../../../lib/i18n';
  import Icon from '../../../components/Icon.svelte';
  import { SYSTEM_APP_META, SYSTEM_APP_KEYS } from '../../../lib/systemApps';
  import { useItemDialog } from '../../../lib/itemDialog.svelte';
  import ItemFormShell from '../ItemFormShell.svelte';

  /**
   * SystemApp launcher item inline form.
   *
   * Single source of truth: the user picks one key from the dropdown; name
   * and icon are filled in from `SYSTEM_APP_META` at save time. No icon
   * picker, no name field, no path field 鈥?the SystemApp set is fixed and
   * exhaustively mapped.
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

  const options = $derived.by(() => {
    void $locale;
    return SYSTEM_APP_KEYS.map((key) => ({ key, label: SYSTEM_APP_META[key].label() }));
  });

  const dialog = useItemDialog({
    getOpen: () => true,
    getItem: () => editingItem,
    getGroup: () => group,
    onOpenChange: (next) => { if (!next) onDismiss(); },
    onSaved: (updated) => onSaved(updated),
    createEmpty: empty,
    isValid: (form) => form.path in SYSTEM_APP_META,
    buildPayload: (form) => {
      const meta = SYSTEM_APP_META[form.path];
      return {
        id: form.id,
        path: form.path,
        name: meta.label(),
        icon: meta.icon,
        description: form.description?.trim() || undefined,
        args: undefined,
        elevated: undefined,
      };
    },
  });

  const selectedMeta = $derived.by(() => SYSTEM_APP_META[dialog.form.path]);
</script>

<ItemFormShell
  canSave={dialog.canSave}
  saving={dialog.saving}
  errorMessage={dialog.errorMessage}
  onCancel={onDismiss}
  onSave={() => dialog.save()}
>
  <div>
    <label class="mb-1 block text-[12px] font-medium text-fg" for="sysapp-key">
      {m.field_system_app()}
    </label>
    <select
      id="sysapp-key"
      value={dialog.form.path}
      onchange={(e) => (dialog.form.path = (e.target as HTMLSelectElement).value)}
      class="w-full rounded-md border border-input-border bg-input-bg px-2.5 py-1.5
             text-[13px] text-fg outline-none transition-colors duration-150 focus:border-accent"
    >
      <option value="">{m.placeholder_select()}</option>
      {#each options as opt (opt.key)}
        <option value={opt.key}>{opt.label}</option>
      {/each}
    </select>
  </div>

  {#if selectedMeta}
    <div class="flex items-center gap-3 rounded-md border border-border bg-input-bg/40 px-3 py-2">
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

  <div>
    <label class="mb-1 block text-[12px] font-medium text-fg" for="sysapp-desc">
      {m.field_description()}
    </label>
    <textarea
      id="sysapp-desc"
      bind:value={dialog.form.description}
      placeholder={m.placeholder_description()}
      rows="2"
      class="w-full resize-none rounded-md border border-input-border bg-input-bg px-2.5
             py-1.5 text-[13px] text-fg outline-none transition-colors duration-150 focus:border-accent"
    ></textarea>
  </div>
</ItemFormShell>
