<script lang="ts">
  import { EyeOff, Eye, X } from "@lucide/svelte";
  import { m } from "../../paraglide/messages";
  import { locale } from "../../lib/i18n";

  interface Props {
    autoHide: boolean;
    onToggleAutoHide: () => void;
    onClose: () => void;
  }

  let { autoHide, onToggleAutoHide, onClose }: Props = $props();

  // Subscribe so message functions re-evaluate when the locale changes.
  $effect(() => {
    void $locale;
  });
</script>

<div
  class="flex items-center justify-between h-8 px-[10px] bg-transparent select-none shrink-0"
  data-tauri-drag-region
>
  <span class="text-xs font-semibold text-fg-muted">{m.app_title()}</span>
  <div class="flex gap-[2px]">
    <button
      class="titlebar-btn"
      class:active={autoHide}
      onclick={onToggleAutoHide}
      title={autoHide
        ? m.tooltip_disable_auto_hide()
        : m.tooltip_enable_auto_hide()}
    >
      {#if autoHide}
        <Eye size={14} />
      {:else}
        <EyeOff size={14} />
      {/if}
    </button>
    <button
      class="titlebar-btn close-btn"
      onclick={onClose}
      title={m.tooltip_close()}
    >
      <X size={14} />
    </button>
  </div>
</div>

<style>
  @reference '../../assets/global.css';

  .titlebar-btn {
    @apply inline-flex items-center justify-center w-7 h-7 border-0 rounded-md
           bg-transparent text-fg-muted cursor-pointer transition-colors duration-150
           hover:bg-hover hover:text-fg;
  }

  .titlebar-btn.active {
    @apply text-accent;
  }

  .close-btn:hover {
    @apply bg-danger text-white;
  }
</style>
