<script lang="ts">
  import { open as openDialog } from '@tauri-apps/plugin-dialog';
  import { File, FolderOpen } from '@lucide/svelte';
  import type { AppConfig, Group, LauncherItem } from '../../../types';
  import { m } from '../../../paraglide/messages';
  import { locale } from '../../../lib/i18n';
  import { getIconDataUrl } from '../../../lib/api';
  import { useItemDialog } from '../../../lib/itemDialog.svelte';
  import Icon from '../../../components/Icon.svelte';
  import ItemFormShell from '../ItemFormShell.svelte';

  /**
   * Explore (File / Folder) launcher item inline form.
   *
   * Lets the user pick any file or folder path. The name auto-fills from the
   * path stem on browse/blur, and the icon is auto-extracted via
   * `get_icon_data_url`. No args, no elevated 鈥?Explore is path-only.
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
      icon: form.icon?.trim() || undefined,
      description: form.description?.trim() || undefined,
      args: undefined,
      elevated: undefined,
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

  async function applySelectedPath(selected: string | null) {
    if (selected) {
      dialog.form.path = selected;
      await refreshDerivedFields(dialog.form.path);
    }
  }

  async function browseFilePath() {
    const selected = await openDialog({
      multiple: false,
      filters: [{ name: 'All Files', extensions: ['*'] }],
    });
    await applySelectedPath(selected as string | null);
  }

  async function browseFolderPath() {
    const selected = await openDialog({
      multiple: false,
      directory: true,
    });
    await applySelectedPath(selected as string | null);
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
    <label class="mb-1 block text-[12px] font-medium text-fg" for="explore-path">
      {m.field_explore_path()}
    </label>
    <div class="flex items-center gap-1">
      <input
        id="explore-path"
        type="text"
        bind:value={dialog.form.path}
        onblur={onPathBlur}
        placeholder={m.placeholder_explore_path()}
        class="flex-1 rounded-md border border-input-border bg-input-bg px-2.5 py-1.5
               text-[13px] text-fg outline-none transition-colors duration-150 focus:border-accent"
      />
      <div class="flex items-center gap-1">
        <button
          type="button"
          onclick={browseFilePath}
          title={m.tooltip_browse()}
          class="inline-flex h-[34px] w-[34px] items-center justify-center rounded-md
                 border border-input-border bg-input-bg text-fg-muted transition-colors duration-150
                 hover:border-accent hover:text-fg"
        >
          <File size={14} />
        </button>
        <button
          type="button"
          onclick={browseFolderPath}
          title={m.tooltip_browse()}
          class="inline-flex h-[34px] w-[34px] items-center justify-center rounded-md
                 border border-input-border bg-input-bg text-fg-muted transition-colors duration-150
                 hover:border-accent hover:text-fg"
        >
          <FolderOpen size={14} />
        </button>
      </div>
    </div>
  </div>

  <div class="flex items-center gap-3 rounded-md border border-border bg-input-bg/40 px-3 py-2">
    <span class="inline-flex h-9 w-9 shrink-0 items-center justify-center rounded-md
                 border border-border bg-[color:var(--bg-color)] text-fg-muted">
      <Icon icon={dialog.form.icon ?? 'folder-open'} size={22} />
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
    <label class="mb-1 block text-[12px] font-medium text-fg" for="explore-name">
      {m.field_name()}
    </label>
    <input
      id="explore-name"
      type="text"
      bind:value={dialog.form.name}
      placeholder={m.placeholder_app_name()}
      class="w-full rounded-md border border-input-border bg-input-bg px-2.5 py-1.5
             text-[13px] text-fg outline-none transition-colors duration-150 focus:border-accent"
    />
  </div>

  <div>
    <label class="mb-1 block text-[12px] font-medium text-fg" for="explore-desc">
      {m.field_description()}
    </label>
    <textarea
      id="explore-desc"
      bind:value={dialog.form.description}
      placeholder={m.placeholder_description()}
      rows="2"
      class="w-full resize-none rounded-md border border-input-border bg-input-bg px-2.5
             py-1.5 text-[13px] text-fg outline-none transition-colors duration-150 focus:border-accent"
    ></textarea>
  </div>
</ItemFormShell>
