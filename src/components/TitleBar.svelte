<script lang="ts">
  import { EyeOff, X } from '@lucide/svelte';
  import { m } from '../paraglide/messages';
  import { locale } from '../lib/i18n';

  interface Props {
    autoHide: boolean;
    onToggleAutoHide: () => void;
    onClose: () => void;
  }

  let {
    autoHide,
    onToggleAutoHide,
    onClose,
  }: Props = $props();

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
      title={autoHide ? m.tooltip_disable_auto_hide() : m.tooltip_enable_auto_hide()}
    >
      <EyeOff size={14} />
    </button>
    <button class="titlebar-btn close-btn" onclick={onClose} title={m.tooltip_close()}>
      <X size={14} />
    </button>
  </div>
</div>

<style>
  /* Tailwind v4 requires `@reference` so `@apply` inside scoped Svelte
     styles can resolve utilities from the project's design system. */
  @reference '../assets/global.css';

  /* `@apply` keeps the markup readable while letting hover-state classes
     (`hover:bg-hover`, `hover:text-fg`) coexist with the variant-specific
     overrides below (`.active` and `.close-btn:hover`) without forcing the
     template to repeat the same long utility string twice. */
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
