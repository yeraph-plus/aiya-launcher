<script lang="ts">
  import { Download } from '@lucide/svelte';
  import type { AppConfig, Group, LauncherItem } from '../../../types';
  import { m } from '../../../paraglide/messages';
  import { locale } from '../../../lib/i18n';
  import { fetchUrlMeta } from '../../../lib/api';
  import { useItemDialog } from '../../../lib/itemDialog.svelte';
  import Icon from '../../../components/Icon.svelte';
  import ItemFormShell from '../ItemFormShell.svelte';

  /**
   * Webview launcher item inline form 鈥?opens the URL in an isolated Tauri
   * WebviewWindow (no system browser, no Tauri IPC, per-item persisted
   * storage).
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

  let fetching = $state(false);
  let fetchMessage = $state('');

  const dialog = useItemDialog({
    getOpen: () => true,
    getItem: () => editingItem,
    getGroup: () => group,
    onOpenChange: (next) => { if (!next) onDismiss(); },
    onSaved: (updated) => onSaved(updated),
    createEmpty: empty,
    onReset: () => {
      fetching = false;
      fetchMessage = '';
    },
    isValid: (form) => !!form.path.trim() && form.path.trim().includes('://') && !!form.name.trim(),
    buildPayload: (form) => ({
      ...form,
      name: form.name.trim(),
      path: form.path.trim(),
      icon: form.icon?.trim() || undefined,
      description: form.description?.trim() || undefined,
      args: undefined,
      elevated: undefined,
    }),
  });

  const canFetch = $derived(!fetching && dialog.form.path.trim().includes('://'));

  async function fetchMeta() {
    if (!canFetch) return;
    fetching = true;
    fetchMessage = '';
    try {
      const meta = await fetchUrlMeta(dialog.form.path.trim());
      if (meta.name) dialog.form.name = meta.name;
      if (meta.icon) dialog.form.icon = meta.icon;
      if (!meta.name && !meta.icon) {
        fetchMessage = m.fetch_url_meta_failed();
      }
    } catch (err) {
      console.warn('fetch_url_meta failed:', err);
      fetchMessage = m.fetch_url_meta_failed();
    } finally {
      fetching = false;
    }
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
    <label class="mb-1 block text-[12px] font-medium text-fg" for="webview-path">
      {m.field_url()}
    </label>
    <div class="flex items-center gap-1">
      <input
        id="webview-path"
        type="text"
        bind:value={dialog.form.path}
        placeholder={m.placeholder_webview_url()}
        class="flex-1 rounded-md border border-input-border bg-input-bg px-2.5 py-1.5
               text-[13px] text-fg outline-none transition-colors duration-150 focus:border-accent"
      />
      <button
        type="button"
        onclick={fetchMeta}
        disabled={!canFetch}
        title={m.btn_fetch_url_meta()}
        class="inline-flex h-[34px] items-center justify-center gap-1.5 rounded-md
               border border-input-border bg-input-bg px-3 text-[12px] text-fg-muted
               transition-colors duration-150 hover:border-accent hover:text-fg
               disabled:cursor-not-allowed disabled:opacity-50"
      >
        <Download size={14} />
        {fetching ? m.fetch_url_meta_loading() : m.btn_fetch_url_meta()}
      </button>
    </div>
    {#if fetchMessage}
      <span class="mt-1 block text-[11px] text-fg-muted">{fetchMessage}</span>
    {/if}
    <span class="mt-1 block text-[11px] text-fg-muted">{m.webview_isolation_help()}</span>
  </div>

  <div class="flex items-start gap-3">
    <span class="inline-flex h-9 w-9 shrink-0 items-center justify-center rounded-md
                 border border-border bg-input-bg/40 text-fg-muted">
      <Icon icon={dialog.form.icon ?? 'app-window'} size={22} />
    </span>
    <div class="min-w-0 flex-1">
      <label class="mb-1 block text-[12px] font-medium text-fg" for="webview-name">
        {m.field_name()}
      </label>
      <input
        id="webview-name"
        type="text"
        bind:value={dialog.form.name}
        placeholder={m.placeholder_app_name()}
        class="w-full rounded-md border border-input-border bg-input-bg px-2.5 py-1.5
               text-[13px] text-fg outline-none transition-colors duration-150 focus:border-accent"
      />
    </div>
  </div>

  <div>
    <label class="mb-1 block text-[12px] font-medium text-fg" for="webview-desc">
      {m.field_description()}
    </label>
    <textarea
      id="webview-desc"
      bind:value={dialog.form.description}
      placeholder={m.placeholder_description()}
      rows="2"
      class="w-full resize-none rounded-md border border-input-border bg-input-bg px-2.5
             py-1.5 text-[13px] text-fg outline-none transition-colors duration-150 focus:border-accent"
    ></textarea>
  </div>
</ItemFormShell>
