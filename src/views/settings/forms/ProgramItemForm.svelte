<script lang="ts">
  import { open as openDialog } from '@tauri-apps/plugin-dialog';
  import { FolderOpen } from '@lucide/svelte';
  import type { AppConfig, Group, LauncherItem } from '../../../types';
  import { m } from '../../../paraglide/messages';
  import { locale } from '../../../lib/i18n';
  import { getIconDataUrl } from '../../../lib/api';
  import { useItemDialog } from '../../../lib/itemDialog.svelte';
  import Icon from '../../../components/Icon.svelte';
  import ItemFormShell from '../ItemFormShell.svelte';

  /**
   * Program (.exe) launcher item inline form.
   *
   * Name and icon are derived from the executable via `get_icon_data_url`
   * (icon) and the file stem (name). The "Run as administrator" toggle
   * persists per-item and is honored at launch time.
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

  let extracting = $state(false);
  let extractToken = 0;

  const dialog = useItemDialog({
    getOpen: () => true,
    getItem: () => editingItem,
    getGroup: () => group,
    onOpenChange: (next) => { if (!next) onDismiss(); },
    onSaved: (updated) => onSaved(updated),
    createEmpty: empty,
    onReset: () => {
      extracting = false;
    },
    isValid: (form) => !!form.path.trim() && !!form.name.trim(),
    buildPayload: (form) => ({
      ...form,
      args: form.args?.trim() || undefined,
      icon: form.icon?.trim() || undefined,
      description: form.description?.trim() || undefined,
      elevated: form.elevated ? true : undefined,
    }),
  });

  function stem(p: string): string {
    const file = p.split(/[\\/]/).pop() ?? '';
    const dot = file.lastIndexOf('.');
    return dot > 0 ? file.slice(0, dot) : file;
  }

  async function refreshDerivedFields(path: string) {
    const trimmed = path.trim();
    if (!trimmed) {
      dialog.form.name = '';
      dialog.form.icon = undefined;
      return;
    }
    dialog.form.name = stem(trimmed);

    const myToken = ++extractToken;
    extracting = true;
    try {
      const dataUrl = await getIconDataUrl(trimmed);
      if (myToken === extractToken) {
        dialog.form.icon = dataUrl;
      }
    } catch (err) {
      if (myToken === extractToken) {
        dialog.form.icon = undefined;
      }
      console.warn('Icon extraction failed:', err);
    } finally {
      if (myToken === extractToken) {
        extracting = false;
      }
    }
  }

  async function browsePath() {
    const selected = await openDialog({
      multiple: false,
      filters: [{ name: 'Executables', extensions: ['exe', 'com', 'bat'] }],
    });
    if (selected) {
      dialog.form.path = selected as string;
      await refreshDerivedFields(dialog.form.path);
    }
  }

  async function onPathBlur() {
    await refreshDerivedFields(dialog.form.path);
  }
</script>

<ItemFormShell
  canSave={dialog.canSave}
  saving={dialog.saving}
  errorMessage={dialog.errorMessage}
  onCancel={onDismiss}
  onSave={() => dialog.save()}
>
  <div>
    <label class="mb-1 block text-[12px] font-medium text-fg" for="prog-path">
      {m.field_program_path()}
    </label>
    <div class="flex items-center gap-1">
      <input
        id="prog-path"
        type="text"
        bind:value={dialog.form.path}
        onblur={onPathBlur}
        placeholder={m.placeholder_program_path()}
        class="flex-1 rounded-md border border-input-border bg-input-bg px-2.5 py-1.5
               text-[13px] text-fg outline-none transition-colors duration-150 focus:border-accent"
      />
      <button
        type="button"
        onclick={browsePath}
        title={m.tooltip_browse()}
        class="inline-flex h-[34px] w-[34px] items-center justify-center rounded-md
               border border-input-border bg-input-bg text-fg-muted transition-colors duration-150
               hover:border-accent hover:text-fg"
      >
        <FolderOpen size={14} />
      </button>
    </div>
  </div>

  <div class="flex items-center gap-3 rounded-md border border-border bg-input-bg/40 px-3 py-2">
    <span class="inline-flex h-9 w-9 shrink-0 items-center justify-center rounded-md
                 border border-border bg-[color:var(--bg-color)] text-fg-muted">
      <Icon icon={dialog.form.icon ?? 'app-window'} size={22} />
    </span>
    <div class="min-w-0 flex-1">
      <div class="truncate text-[13px] font-medium text-fg">
        {dialog.form.name || m.field_auto_detected_preview()}
      </div>
      <div class="text-[10px] text-fg-muted">
        {extracting ? m.fetch_url_meta_loading() : m.field_name_auto_help()}
      </div>
    </div>
  </div>

  <div>
    <label class="mb-1 block text-[12px] font-medium text-fg" for="prog-args">
      {m.field_args_optional()}
    </label>
    <input
      id="prog-args"
      type="text"
      bind:value={dialog.form.args}
      placeholder={m.placeholder_args()}
      class="w-full rounded-md border border-input-border bg-input-bg px-2.5 py-1.5
             text-[13px] text-fg outline-none transition-colors duration-150 focus:border-accent"
    />
  </div>

  <div>
    <label class="mb-1 block text-[12px] font-medium text-fg" for="prog-desc">
      {m.field_description()}
    </label>
    <textarea
      id="prog-desc"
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
