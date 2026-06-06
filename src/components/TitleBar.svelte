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

<div class="titlebar" data-tauri-drag-region>
  <span class="title">{m.app_title()}</span>
  <div class="titlebar-buttons">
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
  .titlebar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 32px;
    padding: 0 10px;
    background: var(--titlebar-bg);
    border-bottom: 1px solid var(--border-color);
    user-select: none;
    flex-shrink: 0;
  }

  .title {
    font-size: 12px;
    font-weight: 600;
    color: var(--text-secondary);
  }

  .titlebar-buttons {
    display: flex;
    gap: 2px;
  }

  .titlebar-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    border: none;
    border-radius: 6px;
    background: transparent;
    color: var(--text-secondary);
    cursor: pointer;
    transition: background 0.15s, color 0.15s;
  }

  .titlebar-btn:hover {
    background: var(--hover-bg);
    color: var(--text-color);
  }

  .titlebar-btn.active {
    color: var(--accent-color);
  }

  .close-btn:hover {
    background: var(--danger-color);
    color: #ffffff;
  }
</style>
