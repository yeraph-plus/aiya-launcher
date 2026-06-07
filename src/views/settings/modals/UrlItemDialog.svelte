<script lang="ts">
  import { Dialog } from 'bits-ui';
  import { invoke } from '@tauri-apps/api/core';
  import { Check, X, Download } from '@lucide/svelte';
  import type { AppConfig, LauncherItem, Group } from '../../../types';
  import { m } from '../../../paraglide/messages';
  import { locale } from '../../../lib/i18n';
  import Icon from '../../../components/Icon.svelte';

  /**
   * URL launcher item dialog.
   *
   * Distinct from Program in that the user types the URL first and then
   * clicks "Fetch site info" — the dialog hits `fetch_url_meta` which
   * scrapes <title> and favicon. Either field can be overridden after the
   * fetch. If the favicon is missing the main-window tile falls back to the
   * Lucide `globe` icon.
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

  interface UrlMeta {
    name: string | null;
    icon: string | null;
  }

  function empty(): LauncherItem {
    return { id: '', name: '', path: '', args: undefined };
  }

  let form = $state<LauncherItem>(empty());
  let saving = $state(false);
  let fetching = $state(false);
  let errorMessage = $state('');
  /** Non-fatal message shown next to the Fetch button when the scrape
   *  failed but the user can still save (e.g. unreachable URL). */
  let fetchMessage = $state('');

  $effect(() => {
    if (open) {
      form = item ? { ...item } : empty();
      saving = false;
      fetching = false;
      errorMessage = '';
      fetchMessage = '';
    }
  });

  const isNew = $derived(item === null);

  const canSave = $derived.by(() => {
    if (saving) return false;
    const url = form.path.trim();
    if (!url || !url.includes('://')) return false;
    if (!form.name.trim()) return false;
    return true;
  });

  const canFetch = $derived(!fetching && form.path.trim().includes('://'));

  async function fetchMeta() {
    if (!canFetch) return;
    fetching = true;
    fetchMessage = '';
    try {
      const meta = await invoke<UrlMeta>('fetch_url_meta', { url: form.path.trim() });
      if (meta.name) form.name = meta.name;
      if (meta.icon) form.icon = meta.icon;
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

  async function save() {
    if (!canSave) return;
    errorMessage = '';
    saving = true;
    const payload: LauncherItem = {
      ...form,
      id: form.id || crypto.randomUUID(),
      name: form.name.trim(),
      path: form.path.trim(),
      icon: form.icon?.trim() || undefined,
      description: form.description?.trim() || undefined,
      // URL items don't expose elevated/args — strip any stale values that
      // might be carried over from a previously edited item of another type.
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
      class="fixed left-1/2 top-1/2 z-50 w-[440px] max-h-[85vh] -translate-x-1/2 -translate-y-1/2
             overflow-y-auto rounded-xl border border-border bg-[color:var(--bg-color)]
             p-5 shadow-2xl"
    >
      <Dialog.Title class="text-[15px] font-semibold text-fg">
        {isNew ? m.modal_add_item() : m.modal_edit_item()}
      </Dialog.Title>
      <Dialog.Description class="mt-1 text-[12px] text-fg-muted">
        {m.modal_item_subtitle({ type: m.item_type_url(), group: group.name })}
      </Dialog.Description>

      <div class="mt-4 flex flex-col gap-3">
        <!-- URL + Fetch button -->
        <div>
          <label class="mb-1 block text-[12px] font-medium text-fg" for="url-path">
            {m.field_url()}
          </label>
          <div class="flex items-center gap-1">
            <input
              id="url-path"
              type="text"
              bind:value={form.path}
              placeholder={m.placeholder_url()}
              class="flex-1 rounded-md border border-input-border bg-input-bg px-2.5 py-1.5
                     text-[13px] text-fg outline-none transition-colors duration-150
                     focus:border-accent"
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
        </div>

        <!-- Auto-derived icon preview + editable name. Icon stays read-only
             (controlled by fetch) so users don't have to know about favicons
             to make a tile look right. -->
        <div class="flex items-start gap-3">
          <span class="inline-flex h-9 w-9 shrink-0 items-center justify-center rounded-md
                       border border-border bg-input-bg/40 text-fg-muted">
            <Icon icon={form.icon ?? 'globe'} size={22} />
          </span>
          <div class="min-w-0 flex-1">
            <label class="mb-1 block text-[12px] font-medium text-fg" for="url-name">
              {m.field_name()}
            </label>
            <input
              id="url-name"
              type="text"
              bind:value={form.name}
              placeholder={m.placeholder_app_name()}
              class="w-full rounded-md border border-input-border bg-input-bg px-2.5 py-1.5
                     text-[13px] text-fg outline-none transition-colors duration-150
                     focus:border-accent"
            />
          </div>
        </div>

        <!-- Description -->
        <div>
          <label class="mb-1 block text-[12px] font-medium text-fg" for="url-desc">
            {m.field_description()}
          </label>
          <textarea
            id="url-desc"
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
