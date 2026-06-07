<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { Keyboard } from '@lucide/svelte';
  import { m } from '../../../paraglide/messages';
  import { locale } from '../../../lib/i18n';
  import { onDestroy } from 'svelte';
  import ToggleSwitch from './ToggleSwitch.svelte';

  /**
   * Click-to-record global hotkey input.
   *
   * Behavior:
   *  - Click the trigger to enter recording mode.
   *  - Press a combination (one or more modifiers + a main key) → captured,
   *    normalized to the backend's accepted format (e.g. "Ctrl+Shift+K"),
   *    and committed via `onCommit`. A debounced availability probe runs
   *    against the Tauri command `is_hotkey_occupied` to color the status.
   *  - Press Esc → cancel and revert.
   *  - Press only a modifier → keep waiting; we never commit a half binding.
   *  - Press a bare letter (no modifier) → invalid; surface a message.
   *
   * Status states drive the inline pill and gate commit. Saved-but-invalid
   * states never reach the backend's `update_settings` because the parent
   * checks status before calling `onCommit`.
   *
   * Uses `e.code` (not `e.key`) so shift-modified keys stay unambiguous
   * (`Shift+/` is `Slash`, not `?`).
   */
  type HotkeyStatus = 'idle' | 'checking' | 'available' | 'occupied' | 'invalid';

  interface Props {
    /** Current persisted value (e.g. "Alt+Space"). Preserved across enable
     *  toggles so the user can flip the switch back on without re-recording. */
    value: string;
    /** Whether the global hotkey is currently registered with the OS. */
    enabled: boolean;
    /**
     * Called with the new combination string after a successful capture.
     * The parent decides whether to persist it (e.g. only when status is
     * `available`). The probe runs internally and reports back via
     * `onStatusChange` if the parent wants to gate save on status.
     */
    onCommit: (next: string) => void;
    /** Called with the new enabled flag when the user flips the switch. */
    onEnabledChange: (next: boolean) => void;
    /** Optional callback fired whenever the internal status changes. */
    onStatusChange?: (status: HotkeyStatus) => void;
  }

  let { value, enabled, onCommit, onEnabledChange, onStatusChange }: Props = $props();

  $effect(() => {
    void $locale;
  });

  let recording = $state(false);
  let display = $state('');
  let status = $state<HotkeyStatus>('idle');
  let invalidMessage = $state('');

  // Sync display when the parent value changes (e.g. config reload). Also
  // seeds the initial value — `$state(value)` would trigger Svelte's
  // state-referenced-locally warning.
  $effect(() => {
    if (!recording) display = value;
  });

  // Pending modifier set while recording — shown live so users know we're
  // listening even before they press the main key.
  let pendingModifiers = $state<string[]>([]);

  // Debounced availability probe. Mirrors the pre-existing logic from the
  // old Settings.svelte (lines 67–100) so behavior is identical: 400 ms
  // debounce, monotonic sequence token to discard stale responses, error
  // strings surfaced verbatim as `invalidMessage`.
  let probeTimer: ReturnType<typeof setTimeout> | null = null;
  let probeSeq = 0;

  function setStatus(next: HotkeyStatus, msg = '') {
    status = next;
    invalidMessage = msg;
    onStatusChange?.(next);
  }

  function probe(hotkey: string) {
    if (probeTimer) {
      clearTimeout(probeTimer);
      probeTimer = null;
    }
    if (!hotkey) {
      setStatus('idle');
      return;
    }
    // If the user re-entered the currently-saved value, skip the round-trip:
    // the OS would refuse to "re-register" it anyway.
    if (hotkey === value) {
      setStatus('available');
      return;
    }
    setStatus('checking');
    const seq = ++probeSeq;
    probeTimer = setTimeout(async () => {
      try {
        const occupied = await invoke<boolean>('is_hotkey_occupied', { hotkey });
        if (seq !== probeSeq) return;
        setStatus(occupied ? 'occupied' : 'available');
      } catch (err) {
        if (seq !== probeSeq) return;
        setStatus('invalid', typeof err === 'string' ? err : String(err));
      }
    }, 400);
  }

  // Codes for the four bare modifier keys — used to distinguish "user is
  // still holding modifiers, waiting for a main key" from "main key arrived".
  const MODIFIER_CODES = new Set([
    'ControlLeft', 'ControlRight',
    'ShiftLeft', 'ShiftRight',
    'AltLeft', 'AltRight',
    'MetaLeft', 'MetaRight',
  ]);

  function modifierLabelsFromEvent(e: KeyboardEvent): string[] {
    const mods: string[] = [];
    if (e.ctrlKey) mods.push('Ctrl');
    if (e.shiftKey) mods.push('Shift');
    if (e.altKey) mods.push('Alt');
    if (e.metaKey) mods.push('Super');
    return mods;
  }

  function mainKeyFromCode(code: string): string | null {
    if (code === 'Space') return 'Space';
    if (code === 'Tab') return 'Tab';
    if (code === 'Backspace') return 'Backspace';
    if (code === 'Enter') return 'Enter';
    if (code === 'Delete') return 'Delete';
    if (code === 'Insert') return 'Insert';
    if (code === 'Home') return 'Home';
    if (code === 'End') return 'End';
    if (code === 'PageUp') return 'PageUp';
    if (code === 'PageDown') return 'PageDown';
    if (code === 'ArrowUp') return 'ArrowUp';
    if (code === 'ArrowDown') return 'ArrowDown';
    if (code === 'ArrowLeft') return 'ArrowLeft';
    if (code === 'ArrowRight') return 'ArrowRight';
    if (/^F([1-9]|1[0-2])$/.test(code)) return code; // F1–F12
    if (/^Key[A-Z]$/.test(code)) return code.slice(3); // KeyA → A
    if (/^Digit[0-9]$/.test(code)) return code.slice(5); // Digit1 → 1
    return null;
  }

  function handleKeydown(e: KeyboardEvent) {
    if (!recording) return;
    // Swallow defaults early — without this, Tab moves focus, Space scrolls,
    // F-keys may trigger browser shortcuts, etc.
    e.preventDefault();
    e.stopPropagation();

    // IME composition: never capture mid-input.
    if (e.isComposing || e.keyCode === 229) return;

    if (e.code === 'Escape') {
      // Cancel: leave display + status untouched.
      stopRecording();
      return;
    }

    if (MODIFIER_CODES.has(e.code)) {
      // Just track what's held so the trigger label shows feedback. Wait for
      // a main key before committing.
      pendingModifiers = modifierLabelsFromEvent(e);
      return;
    }

    const main = mainKeyFromCode(e.code);
    if (!main) return; // ignore unmapped keys (e.g. dead keys, OS keys)

    const mods = modifierLabelsFromEvent(e);
    if (mods.length === 0) {
      // Bare key — backend would reject. Surface immediately and bail.
      setStatus('invalid', m.hotkey_need_modifier());
      pendingModifiers = [];
      // Stay in recording mode so the user can simply try a different combo.
      return;
    }

    // Canonical order matches backend parser and reads naturally.
    const order = ['Ctrl', 'Shift', 'Alt', 'Super'];
    const ordered = order.filter(o => mods.includes(o));
    const combo = [...ordered, main].join('+');

    display = combo;
    pendingModifiers = [];
    stopRecording();
    onCommit(combo);
    probe(combo);
  }

  function handleBlur() {
    if (recording) {
      // Click-away or focus loss cancels without committing.
      stopRecording();
    }
  }

  function startRecording() {
    if (recording) return;
    recording = true;
    pendingModifiers = [];
    // Recording-time defaults: don't preserve `invalid` from a previous
    // attempt — the new attempt deserves a clean slate.
    if (status === 'invalid') setStatus('idle');
    window.addEventListener('keydown', handleKeydown, { capture: true });
  }

  function stopRecording() {
    if (!recording) return;
    recording = false;
    window.removeEventListener('keydown', handleKeydown, { capture: true });
  }

  // Toggle "enable global hotkey" switch. The hotkey *string* is preserved
  // across enable/disable — only the OS registration is gated. When turning
  // on from an empty value, jump straight into recording so the user can
  // capture a combo without a second click.
  function handleEnabledChange(next: boolean) {
    onEnabledChange(next);
    if (next && !value) startRecording();
  }

  onDestroy(() => {
    if (probeTimer) clearTimeout(probeTimer);
    if (recording) {
      window.removeEventListener('keydown', handleKeydown, { capture: true });
    }
  });

  const recordingLabel = $derived(
    pendingModifiers.length > 0
      ? pendingModifiers.join('+') + '+…'
      : m.hotkey_press_combo()
  );
</script>

<div class="flex flex-col items-end gap-1">
  <div class="inline-flex items-center gap-1">
    <button
      type="button"
      onclick={startRecording}
      onblur={handleBlur}
      class="inline-flex h-8 min-w-[160px] items-center justify-center gap-2 rounded-md
             border border-input-border bg-input-bg px-3 text-[12px] text-fg
             transition-[colors,opacity] duration-150 hover:border-accent
             focus-visible:outline-none focus-visible:border-accent"
      class:recording={recording}
      class:invalid={status === 'invalid' || status === 'occupied'}
      class:opacity-60={!enabled && !recording}
    >
      <Keyboard size={14} class="opacity-60" />
      <span class="font-mono tabular-nums">
        {#if recording}
          {recordingLabel}
        {:else if display}
          {display}
        {:else}
          {m.hotkey_click_to_record()}
        {/if}
      </span>
    </button>
    {#if !recording}
      <ToggleSwitch
        checked={enabled}
        onChange={handleEnabledChange}
        ariaLabel={m.settings_hotkey_enabled_label()}
      />
    {/if}
  </div>
  {#if status === 'checking'}
    <span class="text-[11px] text-fg-muted">{m.hotkey_status_checking()}</span>
  {:else if status === 'available' && display}
    <span class="text-[11px] font-medium text-green-600 dark:text-green-400">{m.hotkey_status_available()}</span>
  {:else if status === 'occupied'}
    <span class="text-[11px] font-medium text-danger" title={invalidMessage}>{m.hotkey_status_occupied()}</span>
  {:else if status === 'invalid'}
    <span class="text-[11px] font-medium text-danger" title={invalidMessage}>
      {invalidMessage || m.hotkey_status_invalid()}
    </span>
  {/if}
</div>

<style>
  @reference '../../../assets/global.css';

  .recording {
    @apply border-accent;
    animation: pulse-border 1.4s ease-in-out infinite;
  }
  .invalid {
    @apply border-danger;
  }
  @keyframes pulse-border {
    0%, 100% { box-shadow: 0 0 0 0 color-mix(in srgb, var(--accent-color) 40%, transparent); }
    50% { box-shadow: 0 0 0 4px color-mix(in srgb, var(--accent-color) 0%, transparent); }
  }
</style>
