<script lang="ts">
  import { Dialog } from 'bits-ui';
  import { Trash2, X } from '@lucide/svelte';
  import type { Group } from '../../../types';
  import { m } from '../../../paraglide/messages';
  import { locale } from '../../../lib/i18n';

  interface Props {
    open: boolean;
    group: Group | null;
    onOpenChange: (open: boolean) => void;
    onConfirm: (group: Group) => void | Promise<void>;
  }

  let { open, group, onOpenChange, onConfirm }: Props = $props();
  let deleting = $state(false);

  $effect(() => {
    void $locale;
  });

  $effect(() => {
    if (open) {
      deleting = false;
    }
  });

  async function confirmDelete() {
    if (!group || deleting) return;
    deleting = true;
    try {
      await onConfirm(group);
      onOpenChange(false);
    } finally {
      deleting = false;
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
      class="fixed left-1/2 top-1/2 z-50 w-[400px] max-w-[calc(100vw-32px)] -translate-x-1/2 -translate-y-1/2
             rounded-xl border border-border bg-[color:var(--bg-color)] p-5 shadow-2xl"
    >
      <Dialog.Title class="text-[15px] font-semibold text-fg">
        {m.btn_delete_group()}
      </Dialog.Title>
      <Dialog.Description class="mt-2 text-[12px] leading-5 text-fg-muted">
        {#if group}
          {m.confirm_delete_group({ name: group.name })}
        {/if}
      </Dialog.Description>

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
          onclick={confirmDelete}
          disabled={!group || deleting}
          class="inline-flex items-center gap-1.5 rounded-md border-0 bg-danger px-3 py-1.5
                 text-[12px] font-medium text-white transition-colors duration-150
                 hover:bg-[color:var(--danger-hover)] disabled:cursor-not-allowed disabled:opacity-50"
        >
          <Trash2 size={14} />
          {m.btn_delete()}
        </button>
      </div>
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>
