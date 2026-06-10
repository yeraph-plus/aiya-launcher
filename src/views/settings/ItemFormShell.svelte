<script lang="ts">
  import type { Snippet } from 'svelte';
  import { Check, X } from '@lucide/svelte';
  import { m } from '../../paraglide/messages';

  /**
   * Reusable inline form shell — extracted from the former ItemDialogFrame.
   *
   * Renders a children slot for form fields, an error alert, and cancel / save
   * buttons. Unlike ItemDialogFrame, this component is NOT wrapped in a
   * bits-ui Dialog — it renders inline wherever placed.
   */
  interface Props {
    canSave: boolean;
    saving: boolean;
    errorMessage: string;
    onCancel: () => void;
    onSave: () => void;
    children?: Snippet;
  }

  let {
    canSave,
    saving,
    errorMessage,
    onCancel,
    onSave,
    children,
  }: Props = $props();
</script>

<div class="rounded-xl border border-border bg-[color:var(--bg-color)] p-5">
  <div class="flex flex-col gap-3">
    {@render children?.()}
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
    <button
      type="button"
      onclick={onCancel}
      class="inline-flex items-center gap-1.5 rounded-md border border-input-border
             bg-transparent px-3 py-1.5 text-[12px] text-fg transition-colors duration-150
             hover:bg-hover"
    >
      <X size={14} />
      {m.btn_cancel()}
    </button>
    <button
      type="button"
      onclick={onSave}
      disabled={!canSave || saving}
      class="inline-flex items-center gap-1.5 rounded-md border-0 bg-accent px-3 py-1.5
             text-[12px] font-medium text-white transition-colors duration-150
             hover:bg-accent-hover disabled:cursor-not-allowed disabled:opacity-50"
    >
      <Check size={14} />
      {m.btn_save()}
    </button>
  </div>
</div>
