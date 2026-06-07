<script lang="ts">
  import { Dialog } from 'bits-ui';
  import { invoke } from '@tauri-apps/api/core';
  import { open as openDialog } from '@tauri-apps/plugin-dialog';
  import { Check, X, FolderOpen } from '@lucide/svelte';
  import type { AppConfig, LauncherItem, Group } from '../../../types';
  import { m } from '../../../paraglide/messages';
  import { locale } from '../../../lib/i18n';
  import Icon from '../../../components/Icon.svelte';

  /**
   * Program (.exe) launcher item dialog.
   *
   * Unlike the legacy unified dialog, Program items never ask the user to
   * type a name or pick an icon — both are derived from the executable
   * itself via `get_icon_data_url` (icon) and the file stem (name).
   * The "Run as administrator" toggle persists per-item and is honored at
   * launch time by `run_program`'s elevated branch.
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
  let extracting = $state(false);
  let errorMessage = $state('');

  // Debounce token for the path-change → icon-extract flow. Each new edit
  // bumps the token; only the latest async result is committed back to the
  // form so an in-flight extract for an old path can't clobber a newer one.
  let extractToken = 0;

  $effect(() => {
    if (open) {
      form = item ? { ...item } : empty();
      saving = false;
      extracting = false;
      errorMessage = '';
    }
  });

  const isNew = $derived(item === null);

  const canSave = $derived.by(() => {
    if (saving) return false;
    if (!form.path.trim()) return false;
    if (!form.name.trim()) return false;
    return true;
  });

  /** Strip directory + extension, leaving just the file stem. Works for the
   *  Windows paths the user picks via the Browse dialog and for hand-typed
   *  forward-slash paths alike. */
  function stem(p: string): string {
    const file = p.split(/[\\/]/).pop() ?? '';
    const dot = file.lastIndexOf('.');
    return dot > 0 ? file.slice(0, dot) : file;
  }

  /** Re-derive name + icon from the current path. Safe to call repeatedly. */
  async function refreshDerivedFields(path: string) {
    const trimmed = path.trim();
    if (!trimmed) {
      form.name = '';
      form.icon = undefined;
      return;
    }
    // Fill the name eagerly so the preview pill updates on the very first
    // keystroke, even before the icon round-trip resolves.
    form.name = stem(trimmed);

    const myToken = ++extractToken;
    extracting = true;
    try {
      const dataUrl = await invoke<string>('get_icon_data_url', { source: trimmed });
      if (myToken === extractToken) {
        form.icon = dataUrl;
      }
    } catch (err) {
      if (myToken === extractToken) {
        // Leave form.icon undefined → main window falls back to `app-window`.
        form.icon = undefined;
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
      form.path = selected as string;
      await refreshDerivedFields(form.path);
    }
  }

  async function onPathBlur() {
    await refreshDerivedFields(form.path);
  }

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
      // Omit when false so the JSON stays minimal for legacy-compatible
      // diffing and reviewers can spot the elevated items at a glance.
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
        {m.modal_item_subtitle({ type: m.item_type_program(), group: group.name })}
      </Dialog.Description>

      <div class="mt-4 flex flex-col gap-3">
        <!-- Path with browse button -->
        <div>
          <label class="mb-1 block text-[12px] font-medium text-fg" for="prog-path">
            {m.field_program_path()}
          </label>
          <div class="flex items-center gap-1">
            <input
              id="prog-path"
              type="text"
              bind:value={form.path}
              onblur={onPathBlur}
              placeholder={m.placeholder_program_path()}
              class="flex-1 rounded-md border border-input-border bg-input-bg px-2.5 py-1.5
                     text-[13px] text-fg outline-none transition-colors duration-150
                     focus:border-accent"
            />
            <button
              type="button"
              onclick={browsePath}
              title={m.tooltip_browse()}
              class="inline-flex h-[34px] w-[34px] items-center justify-center rounded-md
                     border border-input-border bg-input-bg text-fg-muted
                     transition-colors duration-150 hover:border-accent hover:text-fg"
            >
              <FolderOpen size={14} />
            </button>
          </div>
        </div>

        <!-- Auto-derived preview pill (name + icon). Read-only by design —
             editing the path is the only way to change either. -->
        <div
          class="flex items-center gap-3 rounded-md border border-border bg-input-bg/40 px-3 py-2"
        >
          <span class="inline-flex h-9 w-9 shrink-0 items-center justify-center rounded-md
                       border border-border bg-[color:var(--bg-color)] text-fg-muted">
            <Icon icon={form.icon ?? 'app-window'} size={22} />
          </span>
          <div class="min-w-0 flex-1">
            <div class="truncate text-[13px] font-medium text-fg">
              {form.name || m.field_auto_detected_preview()}
            </div>
            <div class="text-[10px] text-fg-muted">
              {extracting ? m.fetch_url_meta_loading() : m.field_name_auto_help()}
            </div>
          </div>
        </div>

        <!-- Args (optional) -->
        <div>
          <label class="mb-1 block text-[12px] font-medium text-fg" for="prog-args">
            {m.field_args_optional()}
          </label>
          <input
            id="prog-args"
            type="text"
            bind:value={form.args}
            placeholder={m.placeholder_args()}
            class="w-full rounded-md border border-input-border bg-input-bg px-2.5 py-1.5
                   text-[13px] text-fg outline-none transition-colors duration-150
                   focus:border-accent"
          />
        </div>

        <!-- Description (optional, shown as tooltip on the main-window tile) -->
        <div>
          <label class="mb-1 block text-[12px] font-medium text-fg" for="prog-desc">
            {m.field_description()}
          </label>
          <textarea
            id="prog-desc"
            bind:value={form.description}
            placeholder={m.placeholder_description()}
            rows="2"
            class="w-full resize-none rounded-md border border-input-border bg-input-bg px-2.5
                   py-1.5 text-[13px] text-fg outline-none transition-colors duration-150
                   focus:border-accent"
          ></textarea>
        </div>

        <!-- Elevated toggle -->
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
