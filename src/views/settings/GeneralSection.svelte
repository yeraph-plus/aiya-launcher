<script lang="ts">
  import type { AppSettings } from '../../types';
  import { m } from '../../paraglide/messages';
  import { locale } from '../../lib/i18n';
  import SettingRow from './controls/SettingRow.svelte';
  import HotkeyRecorder from './controls/HotkeyRecorder.svelte';
  import ToggleSwitch from './controls/ToggleSwitch.svelte';
  import ThemeRadio from './controls/ThemeRadio.svelte';
  import LocaleSelect from './controls/LocaleSelect.svelte';
  import OpacitySlider from './controls/OpacitySlider.svelte';
  import AccentColorPopover from './controls/AccentColorPopover.svelte';

  /**
   * Right pane: general application settings.
   *
   * All controls fire their respective handlers (passed down from the
   * Settings shell). The shell owns the side-effect wrappers
   * (`setAutostart`, `setAlwaysOnTop`, etc.) so this component stays purely
   * presentational — no Tauri imports here, no direct backend calls.
   */
  type HotkeyStatus = 'idle' | 'checking' | 'available' | 'occupied' | 'invalid';

  interface Props {
    settings: AppSettings;
    onHotkeyCommit: (next: string, status: HotkeyStatus) => void;
    setHotkeyEnabled: (next: boolean) => void;
    setAutostart: (next: boolean) => void;
    setTheme: (next: string) => void;
    setAppLocale: (next: string) => void;
    setAlwaysOnTop: (next: boolean) => void;
    setAutoHide: (next: boolean) => void;
    setWindowOpacity: (next: number) => void;
    setAccentColor: (next: string) => void;
  }

  let {
    settings,
    onHotkeyCommit,
    setHotkeyEnabled,
    setAutostart,
    setTheme,
    setAppLocale,
    setAlwaysOnTop,
    setAutoHide,
    setWindowOpacity,
    setAccentColor,
  }: Props = $props();

  $effect(() => {
    void $locale;
  });

  // Capture the most recent hotkey-recorder status so we can pair it with
  // the next commit. The recorder commits when a valid combo is captured,
  // but the parent should only persist when the probe says "available".
  let pendingHotkey = $state<string | null>(null);
  let lastStatus = $state<HotkeyStatus>('idle');

  function handleHotkeyCommit(next: string) {
    pendingHotkey = next;
    // Status flows in via onStatusChange — if it's already known, hand off
    // immediately; otherwise the status callback will trigger persistence.
    onHotkeyCommit(next, lastStatus);
  }

  function handleHotkeyStatus(status: HotkeyStatus) {
    lastStatus = status;
    if (pendingHotkey !== null && (status === 'available' || status === 'idle')) {
      // The recorder has resolved to a usable state — let the parent decide
      // whether to persist (it gates on status === 'available').
      onHotkeyCommit(pendingHotkey, status);
      pendingHotkey = null;
    } else if (status === 'invalid' || status === 'occupied') {
      // Don't persist; clear the pending so the user has to record again.
      pendingHotkey = null;
    }
  }
</script>

<div class="mx-auto max-w-2xl px-6 py-6">
  <h2 class="mb-4 text-[16px] font-semibold text-fg">{m.settings_general()}</h2>

  <div class="flex flex-col divide-y divide-border rounded-lg border border-border bg-[color:var(--bg-color)] px-4">
    <SettingRow label={m.settings_hotkey_label()} description={m.settings_hotkey_desc()} divider={false}>
      {#snippet control()}
        <HotkeyRecorder
          value={settings.hotkey}
          enabled={settings.hotkeyEnabled}
          onCommit={handleHotkeyCommit}
          onStatusChange={handleHotkeyStatus}
          onEnabledChange={setHotkeyEnabled}
        />
      {/snippet}
    </SettingRow>

    <SettingRow label={m.settings_startup_label()} description={m.settings_startup_desc()} divider={false}>
      {#snippet control()}
        <ToggleSwitch
          checked={settings.autostart}
          onChange={setAutostart}
          ariaLabel={m.settings_startup_label()}
        />
      {/snippet}
    </SettingRow>

    <SettingRow label={m.settings_theme_label()} description={m.settings_theme_desc()} divider={false}>
      {#snippet control()}
        <ThemeRadio value={settings.theme} onChange={setTheme} />
      {/snippet}
    </SettingRow>

    <SettingRow label={m.settings_language_label()} description={m.settings_language_desc()} divider={false}>
      {#snippet control()}
        <LocaleSelect value={settings.locale} onChange={setAppLocale} />
      {/snippet}
    </SettingRow>

    <SettingRow label={m.settings_always_on_top_label()} description={m.settings_always_on_top_desc()} divider={false}>
      {#snippet control()}
        <ToggleSwitch
          checked={settings.alwaysOnTop}
          onChange={setAlwaysOnTop}
          ariaLabel={m.settings_always_on_top_label()}
        />
      {/snippet}
    </SettingRow>

    <SettingRow label={m.settings_auto_hide_label()} description={m.settings_auto_hide_desc()} divider={false}>
      {#snippet control()}
        <ToggleSwitch
          checked={settings.autoHide}
          onChange={setAutoHide}
          ariaLabel={m.settings_auto_hide_label()}
        />
      {/snippet}
    </SettingRow>

    <SettingRow label={m.settings_window_opacity_label()} description={m.settings_window_opacity_desc()} divider={false}>
      {#snippet control()}
        <OpacitySlider value={settings.windowOpacity} onChange={setWindowOpacity} />
      {/snippet}
    </SettingRow>

    <SettingRow label={m.settings_accent_color_label()} description={m.settings_accent_color_desc()} divider={false}>
      {#snippet control()}
        <AccentColorPopover value={settings.accentColor} onChange={setAccentColor} />
      {/snippet}
    </SettingRow>
  </div>
</div>
