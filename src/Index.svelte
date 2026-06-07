<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import type { AppConfig } from './types';
  import MainView from './views/MainView.svelte';
  import Settings from './views/Settings.svelte';
  import { applyLocale } from './lib/i18n';
  import { applyTheme, applyAccentColor, applyWindowOpacity } from './lib/theme';
  import { m } from './paraglide/messages';

  let config: AppConfig | null = $state(null);
  let currentView: 'main' | 'settings' = $state('main');

  onMount(async () => {
    const hash = window.location.hash;
    if (hash === '#/settings') {
      currentView = 'settings';
    }

    try {
      const loaded = await invoke<AppConfig>('get_config');
      // Apply persisted locale and theme BEFORE first child mount so there's
      // no English flash and no light-mode flash. Same goes for accent color
      // and window opacity — apply them up-front to avoid a visible repaint.
      applyLocale(loaded.settings.locale);
      applyTheme(loaded.settings.theme);
      applyAccentColor(loaded.settings.accentColor);
      applyWindowOpacity(loaded.settings.windowOpacity);
      config = loaded;
    } catch (err) {
      console.error('Failed to load config:', err);
    }
  });

  function onNavigate(view: 'main' | 'settings') {
    currentView = view;
    window.location.hash = view === 'settings' ? '#/settings' : '#/';
  }

  function onConfigChanged(newConfig: AppConfig) {
    // Keep the locale store in sync if the user changed it elsewhere.
    if (newConfig.settings.locale !== config?.settings.locale) {
      applyLocale(newConfig.settings.locale);
    }
    // Same for theme — re-apply if it changed out-of-band.
    if (newConfig.settings.theme !== config?.settings.theme) {
      applyTheme(newConfig.settings.theme);
    }
    if (newConfig.settings.accentColor !== config?.settings.accentColor) {
      applyAccentColor(newConfig.settings.accentColor);
    }
    if (newConfig.settings.windowOpacity !== config?.settings.windowOpacity) {
      applyWindowOpacity(newConfig.settings.windowOpacity);
    }
    config = newConfig;
  }
</script>

{#if config}
  {#if currentView === 'settings'}
    <Settings config={config} onNavigate={onNavigate} onConfigChanged={onConfigChanged} />
  {:else}
    <MainView config={config} onNavigate={onNavigate} onConfigChanged={onConfigChanged} />
  {/if}
{:else}
  <div class="loading">
    <p>{m.loading()}</p>
  </div>
{/if}

<style>
  .loading {
    display: flex;
    align-items: center;
    justify-content: center;
    height: 100%;
    color: var(--text-secondary);
  }
</style>
