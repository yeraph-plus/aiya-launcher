<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { open } from '@tauri-apps/plugin-dialog';
  import { Plus, Pencil, Trash2, Check, X } from '@lucide/svelte';
  import type { AppConfig, LauncherItem, AppSettings, ItemType, Group } from '../types';
  import Icon from '../components/Icon.svelte';
  import { ICON_LIST, isIconKey } from '../lib/icons';
  import { m } from '../paraglide/messages';
  import { applyLocale, locale, locales } from '../lib/i18n';
  import { applyTheme } from '../lib/theme';

  interface Props {
    config: AppConfig;
    onNavigate: (view: 'main' | 'settings') => void;
    onConfigChanged: (config: AppConfig) => void;
  }

  let { config, onNavigate, onConfigChanged }: Props = $props();

  // Subscribe so every m.*() call below re-evaluates on locale switch.
  $effect(() => {
    void $locale;
  });

  // ── Group editing state ──
  let editingGroup = $state<Group | null>(null);
  let isNewGroup = $state(false);
  let groupForm = $state<Group>(emptyGroup());
  let showGroupIconPicker = $state(false);

  // ── Item editing state ──
  let editingItem = $state<LauncherItem | null>(null);
  let isNewItem = $state(false);
  let itemForm = $state<LauncherItem>(emptyItem());
  let showItemIconPicker = $state(false);

  // ── Settings form ──
  let formHotkey = $state('');
  let newGroupName = $state('');

  // ── Selected group for item list ──
  let selectedGroupId = $state(config.groups[0]?.id || '');

  $effect(() => {
    formHotkey = config.settings.hotkey;
  });

  // Re-derive labels off the locale store so they translate on switch.
  // The `void $locale` reference re-runs the derivation when the locale changes.
  const SYSTEM_APPS = $derived.by(() => {
    void $locale;
    return [
      { key: 'calculator', label: m.system_app_calculator() },
      { key: 'notepad', label: m.system_app_notepad() },
      { key: 'screenshot', label: m.system_app_screenshot() },
      { key: 'cmd', label: m.system_app_cmd() },
      { key: 'explorer', label: m.system_app_explorer() },
      { key: 'taskmgr', label: m.system_app_taskmgr() },
      { key: 'powershell', label: m.system_app_powershell() },
      { key: 'control_panel', label: m.system_app_control_panel() },
      { key: 'paint', label: m.system_app_paint() },
    ];
  });

  const ITEM_TYPE_LABELS: () => Record<ItemType, string> = () => {
    void $locale;
    return {
      Program: m.item_type_program(),
      Url: m.item_type_url(),
      SystemApp: m.item_type_system_app(),
      Shell: m.item_type_shell(),
    };
  };

  function emptyGroup(): Group {
    return {
      id: '',
      name: '',
      icon: undefined,
      itemType: 'Program',
      items: [],
    };
  }

  function emptyItem(): LauncherItem {
    return {
      id: '',
      name: '',
      path: '',
      args: undefined,
    };
  }

  function selectedGroup(): Group | undefined {
    return config.groups.find(g => g.id === selectedGroupId);
  }

  // ── Group CRUD ──

  function startNewGroup() {
    isNewGroup = true;
    editingGroup = null;
    groupForm = emptyGroup();
  }

  function startEditGroup(group: Group) {
    isNewGroup = false;
    editingGroup = group;
    groupForm = { ...group, items: [...group.items] };
  }

  function cancelGroupEdit() {
    editingGroup = null;
    isNewGroup = false;
  }

  async function saveGroup() {
    if (!groupForm.name.trim()) return;

    const group: Group = {
      ...groupForm,
      id: groupForm.id || crypto.randomUUID(),
      icon: groupForm.icon?.trim() || undefined,
      items: editingGroup ? editingGroup.items : [],
    };

    try {
      if (isNewGroup) {
        await invoke('add_group', { group });
      } else {
        await invoke('update_group', { group });
      }
      const updated = await invoke<AppConfig>('get_config');
      onConfigChanged(updated);
      cancelGroupEdit();
    } catch (err) {
      console.error('Failed to save group:', err);
    }
  }

  async function deleteGroup(group: Group) {
    if (!confirm(m.confirm_delete_group({ name: group.name }))) return;
    try {
      await invoke('remove_group', { groupId: group.id });
      const updated = await invoke<AppConfig>('get_config');
      onConfigChanged(updated);
    } catch (err) {
      console.error('Failed to delete group:', err);
    }
  }

  // ── Item CRUD ──

  function startNewItem() {
    isNewItem = true;
    editingItem = null;
    itemForm = emptyItem();
  }

  function startEditItem(item: LauncherItem) {
    isNewItem = false;
    editingItem = item;
    itemForm = { ...item };
  }

  function cancelEdit() {
    editingItem = null;
    isNewItem = false;
  }

  async function saveItem() {
    if (!itemForm.name.trim() || !itemForm.path.trim()) return;
    if (selectedGroup()?.itemType === 'Shell' && !itemForm.args?.trim()) return;
    if (!selectedGroupId) return;

    const item: LauncherItem = {
      ...itemForm,
      id: itemForm.id || crypto.randomUUID(),
      args: itemForm.args?.trim() || undefined,
      icon: itemForm.icon?.trim() || undefined,
    };

    try {
      if (isNewItem) {
        await invoke('add_item', { groupId: selectedGroupId, item });
      } else {
        await invoke('update_item', { groupId: selectedGroupId, item });
      }
      const updated = await invoke<AppConfig>('get_config');
      onConfigChanged(updated);
      cancelEdit();
    } catch (err) {
      console.error('Failed to save item:', err);
    }
  }

  async function deleteItem(item: LauncherItem) {
    if (!confirm(m.confirm_delete_item({ name: item.name }))) return;
    if (!selectedGroupId) return;
    try {
      await invoke('delete_item', { groupId: selectedGroupId, itemId: item.id });
      const updated = await invoke<AppConfig>('get_config');
      onConfigChanged(updated);
    } catch (err) {
      console.error('Failed to delete item:', err);
    }
  }

  async function browsePath() {
    const selected = await open({
      multiple: false,
      filters: [{ name: 'Executables', extensions: ['exe', 'com', 'bat'] }],
    });
    if (selected) {
      itemForm.path = selected as string;
    }
  }

  // ── Settings ──

  async function saveSettings() {
    const settings: AppSettings = {
      ...config.settings,
      hotkey: formHotkey,
    };
    try {
      await invoke('update_settings', { settings });
      const updated = await invoke<AppConfig>('get_config');
      onConfigChanged(updated);
    } catch (err) {
      console.error('Failed to save settings:', err);
    }
  }

  async function toggleAutostart() {
    config.settings.autostart = !config.settings.autostart;
    try {
      const { enable, disable } = await import('@tauri-apps/plugin-autostart');
      if (config.settings.autostart) {
        await enable();
      } else {
        await disable();
      }
      await invoke('update_settings', { settings: config.settings });
      const updated = await invoke<AppConfig>('get_config');
      onConfigChanged(updated);
    } catch (err) {
      console.error('Failed to toggle autostart:', err);
    }
  }

  async function toggleAlwaysOnTop() {
    config.settings.alwaysOnTop = !config.settings.alwaysOnTop;
    try {
      // Apply to the main launcher window, not the settings window.
      const { WebviewWindow } = await import('@tauri-apps/api/webviewWindow');
      const mainWindow = await WebviewWindow.getByLabel('main');
      if (mainWindow) {
        await mainWindow.setAlwaysOnTop(config.settings.alwaysOnTop);
      }
      // Mirror to the settings window so it stays above the pinned main
      // window and remains operable. When pinning is turned off, drop the
      // settings window back to normal z-order too.
      const settingsWindow = await WebviewWindow.getByLabel('settings');
      if (settingsWindow) {
        await settingsWindow.setAlwaysOnTop(config.settings.alwaysOnTop);
      }
      await invoke('update_settings', { settings: config.settings });
      const updated = await invoke<AppConfig>('get_config');
      onConfigChanged(updated);
    } catch (err) {
      console.error('Failed to toggle always on top:', err);
    }
  }

  async function setTheme(theme: string) {
    config.settings.theme = theme;
    await applyTheme(theme);
    try {
      await invoke('update_settings', { settings: config.settings });
      const updated = await invoke<AppConfig>('get_config');
      onConfigChanged(updated);
    } catch (err) {
      console.error('Failed to set theme:', err);
    }
  }

  async function setAppLocale(next: string) {
    // Apply immediately so the UI re-renders without waiting on Tauri.
    applyLocale(next);
    config.settings.locale = next;
    try {
      await invoke('update_settings', { settings: config.settings });
      const updated = await invoke<AppConfig>('get_config');
      onConfigChanged(updated);
    } catch (err) {
      console.error('Failed to set locale:', err);
    }
  }

  $effect(() => {
    applyTheme(config.settings.theme);
  });

  // Keep selected group in sync when config changes
  $effect(() => {
    if (selectedGroupId && !config.groups.find(g => g.id === selectedGroupId)) {
      selectedGroupId = config.groups[0]?.id || '';
    }
  });
</script>

<div class="settings-view">
  <!-- Header -->
  <div class="settings-header">
    <h1>{m.settings_title()}</h1>
  </div>

  <div class="settings-content">
    <!-- General Settings Section -->
    <section class="section">
      <h2>{m.settings_general()}</h2>

      <div class="setting-row">
        <div class="setting-info">
          <label>{m.settings_hotkey_label()}</label>
          <span class="desc">{m.settings_hotkey_desc()}</span>
        </div>
        <div class="setting-control">
          <input
            type="text"
            bind:value={formHotkey}
            placeholder={m.settings_hotkey_placeholder()}
            onchange={saveSettings}
          />
        </div>
      </div>

      <div class="setting-row">
        <div class="setting-info">
          <label>{m.settings_startup_label()}</label>
          <span class="desc">{m.settings_startup_desc()}</span>
        </div>
        <div class="setting-control">
          <button
            class="toggle"
            class:active={config.settings.autostart}
            onclick={toggleAutostart}
          >
            {config.settings.autostart ? m.toggle_on() : m.toggle_off()}
          </button>
        </div>
      </div>

      <div class="setting-row">
        <div class="setting-info">
          <label>{m.settings_theme_label()}</label>
          <span class="desc">{m.settings_theme_desc()}</span>
        </div>
        <div class="setting-control">
          <select
            value={config.settings.theme}
            onchange={(e) => setTheme((e.target as HTMLSelectElement).value)}
          >
            <option value="system">{m.theme_system()}</option>
            <option value="light">{m.theme_light()}</option>
            <option value="dark">{m.theme_dark()}</option>
          </select>
        </div>
      </div>

      <div class="setting-row">
        <div class="setting-info">
          <label>{m.settings_language_label()}</label>
          <span class="desc">{m.settings_language_desc()}</span>
        </div>
        <div class="setting-control">
          <select
            value={config.settings.locale}
            onchange={(e) => setAppLocale((e.target as HTMLSelectElement).value)}
          >
            {#each locales as loc}
              <option value={loc}>
                {loc === 'en' ? m.lang_en() : loc === 'zh' ? m.lang_zh() : loc}
              </option>
            {/each}
          </select>
        </div>
      </div>

      <div class="setting-row">
        <div class="setting-info">
          <label>{m.settings_always_on_top_label()}</label>
          <span class="desc">{m.settings_always_on_top_desc()}</span>
        </div>
        <div class="setting-control">
          <button
            class="toggle"
            class:active={config.settings.alwaysOnTop}
            onclick={toggleAlwaysOnTop}
          >
            {config.settings.alwaysOnTop ? m.toggle_on() : m.toggle_off()}
          </button>
        </div>
      </div>
    </section>

    <!-- Groups Section -->
    <section class="section">
      <div class="section-header">
        <h2>{m.settings_groups()}</h2>
        <button class="btn-primary" onclick={startNewGroup}>
          <Plus size={14} />
          {m.btn_add_group()}
        </button>
      </div>

      {#if config.groups.length === 0}
        <p class="empty-text">{m.empty_no_groups()}</p>
      {:else}
        <div class="groups-list">
          {#each config.groups as group (group.id)}
            <div class="group-row">
              <div class="group-info">
                <div class="group-icon-preview">
                  <Icon icon={group.icon} size={24} />
                </div>
                <span class="group-name">{group.name}</span>
                <span class="group-type-badge" class:program={group.itemType === 'Program'} class:url={group.itemType === 'Url'} class:system={group.itemType === 'SystemApp'} class:shell={group.itemType === 'Shell'}>
                  {ITEM_TYPE_LABELS()[group.itemType]}
                </span>
                <span class="group-count">{m.group_count_items({ count: group.items.length })}</span>
              </div>
              <div class="group-actions">
                <button class="icon-btn" onclick={() => startEditGroup(group)} title={m.btn_edit_group()}>
                  <Pencil size={14} />
                </button>
                <button class="icon-btn danger" onclick={() => deleteGroup(group)} title={m.btn_delete_group()}>
                  <Trash2 size={14} />
                </button>
              </div>
            </div>
          {/each}
        </div>
      {/if}
    </section>

    <!-- Launcher Items Section -->
    <section class="section">
      <div class="section-header">
        <h2>{m.settings_items()}</h2>
        <button class="btn-primary" onclick={startNewItem} disabled={!selectedGroupId}>
          <Plus size={14} />
          {m.btn_add_item()}
        </button>
      </div>

      {#if config.groups.length === 0}
        <p class="empty-text">{m.empty_create_group_first()}</p>
      {:else}
        <div class="group-select-row">
          <label>{m.group_select_label()}</label>
          <select
            value={selectedGroupId}
            onchange={(e) => (selectedGroupId = (e.target as HTMLSelectElement).value)}
          >
            {#each config.groups as g}
              <option value={g.id}>{g.name} ({ITEM_TYPE_LABELS()[g.itemType]})</option>
            {/each}
          </select>
        </div>

        {#if selectedGroup()}
          {@const sg = selectedGroup()!}
          {#if sg.items.length === 0}
            <p class="empty-text">{m.empty_no_items_in_group()}</p>
          {:else}
            <div class="items-list">
              {#each sg.items as item (item.id)}
                <div class="item-row">
                  <div class="item-info">
                    <span class="item-label">{item.name}</span>
                  </div>
                  <div class="item-actions">
                    <button class="icon-btn" onclick={() => startEditItem(item)} title={m.btn_edit()}>
                      <Pencil size={14} />
                    </button>
                    <button class="icon-btn danger" onclick={() => deleteItem(item)} title={m.btn_delete()}>
                      <Trash2 size={14} />
                    </button>
                  </div>
                </div>
              {/each}
            </div>
          {/if}
        {/if}
      {/if}
    </section>
  </div>

  <!-- ── Edit / Add Group Modal ── -->
  {#if editingGroup !== null || isNewGroup}
    <div class="modal-overlay" onclick={cancelGroupEdit}>
      <div class="modal" onclick={(e) => e.stopPropagation()}>
        <h3>{isNewGroup ? m.modal_add_group() : m.modal_edit_group()}</h3>

        <div class="form-field">
          <label>{m.field_group_name()}</label>
          <input type="text" bind:value={groupForm.name} placeholder={m.placeholder_group_name()} />
        </div>

        <div class="form-field">
          <label>{m.field_launch_type()}</label>
          <select
            value={groupForm.itemType}
            onchange={(e) => (groupForm.itemType = (e.target as HTMLSelectElement).value as ItemType)}
          >
            <option value="Program">{m.launch_type_program()}</option>
            <option value="Url">{m.launch_type_url()}</option>
            <option value="SystemApp">{m.launch_type_system_app()}</option>
            <option value="Shell">{m.launch_type_shell()}</option>
          </select>
          <span class="desc" style="margin-top: 4px;">
            {m.launch_type_help()}
          </span>
        </div>

        <div class="form-field">
          <label>{m.field_group_icon()}</label>
          <button
            class="icon-picker-trigger"
            onclick={() => (showGroupIconPicker = !showGroupIconPicker)}
          >
            <Icon icon={groupForm.icon} size={20} />
            <span>{groupForm.icon && isIconKey(groupForm.icon) ? groupForm.icon : m.btn_choose_icon()}</span>
            {#if groupForm.icon}
              <span
                class="icon-btn-clear"
                role="button"
                tabindex="0"
                onclick={(e) => {
                  e.stopPropagation();
                  groupForm.icon = undefined;
                }}
                onkeydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.stopPropagation(); groupForm.icon = undefined; } }}
                title={m.tooltip_clear()}
              >
                <X size={12} />
              </span>
            {/if}
          </button>
          {#if showGroupIconPicker}
            <div class="icon-picker-grid">
              {#each ICON_LIST as entry}
                <button
                  class="icon-picker-item"
                  class:selected={groupForm.icon === entry.key}
                  onclick={() => {
                    groupForm.icon = entry.key;
                    showGroupIconPicker = false;
                  }}
                  title={entry.label}
                >
                  <Icon icon={entry.key} size={20} />
                </button>
              {/each}
            </div>
          {/if}
        </div>

        <div class="modal-actions">
          <button class="btn-secondary" onclick={cancelGroupEdit}>
            <X size={14} /> {m.btn_cancel()}
          </button>
          <button class="btn-primary" onclick={saveGroup}>
            <Check size={14} /> {m.btn_save()}
          </button>
        </div>
      </div>
    </div>
  {/if}

  <!-- ── Edit / Add Item Modal ── -->
  {#if editingItem !== null || isNewItem}
    <div class="modal-overlay" onclick={cancelEdit}>
      <div class="modal" onclick={(e) => e.stopPropagation()}>
        <h3>{isNewItem ? m.modal_add_item() : m.modal_edit_item()}</h3>
        <p class="modal-subtitle">
          {m.modal_item_subtitle({
            type: ITEM_TYPE_LABELS()[selectedGroup()?.itemType || 'Program'],
            group: selectedGroup()?.name || '',
          })}
        </p>

        <div class="form-field">
          <label>{m.field_name()}</label>
          <input type="text" bind:value={itemForm.name} placeholder={m.placeholder_app_name()} />
        </div>

        {#if (selectedGroup()?.itemType) === 'SystemApp'}
          <div class="form-field">
            <label>{m.field_system_app()}</label>
            <select
              value={itemForm.path}
              onchange={(e) => (itemForm.path = (e.target as HTMLSelectElement).value)}
            >
              <option value="">{m.placeholder_select()}</option>
              {#each SYSTEM_APPS as app}
                <option value={app.key}>{app.label}</option>
              {/each}
            </select>
          </div>
        {:else}
          <div class="form-field">
            <label>{(selectedGroup()?.itemType) === 'Url' ? m.field_url() : (selectedGroup()?.itemType) === 'Shell' ? m.field_startup_directory() : m.field_program_path()}</label>
            <div class="path-input">
              <input
                type="text"
                bind:value={itemForm.path}
                placeholder={(selectedGroup()?.itemType) === 'Url' ? m.placeholder_url() : (selectedGroup()?.itemType) === 'Shell' ? m.placeholder_startup_directory() : m.placeholder_program_path()}
              />
              {#if (selectedGroup()?.itemType) === 'Program'}
                <button class="icon-btn" onclick={browsePath} title={m.tooltip_browse()}>
                  ...
                </button>
              {/if}
            </div>
          </div>
        {/if}

        {#if (selectedGroup()?.itemType) === 'Program' || (selectedGroup()?.itemType) === 'Shell'}
          <div class="form-field">
            <label>{(selectedGroup()?.itemType) === 'Shell' ? m.field_command_line() : m.field_args_optional()}</label>
            <input type="text" bind:value={itemForm.args} placeholder={(selectedGroup()?.itemType) === 'Shell' ? m.placeholder_command_line() : m.placeholder_args()} />
          </div>
        {/if}

        <div class="form-field">
          <label>{m.field_icon()}</label>
          <button
            class="icon-picker-trigger"
            onclick={() => (showItemIconPicker = !showItemIconPicker)}
          >
            <Icon icon={itemForm.icon} size={20} />
            <span>{itemForm.icon && isIconKey(itemForm.icon) ? itemForm.icon : m.btn_choose_icon()}</span>
            {#if itemForm.icon}
              <span
                class="icon-btn-clear"
                role="button"
                tabindex="0"
                onclick={(e) => {
                  e.stopPropagation();
                  itemForm.icon = undefined;
                }}
                onkeydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.stopPropagation(); itemForm.icon = undefined; } }}
                title={m.tooltip_clear()}
              >
                <X size={12} />
              </span>
            {/if}
          </button>
          {#if showItemIconPicker}
            <div class="icon-picker-grid">
              {#each ICON_LIST as entry}
                <button
                  class="icon-picker-item"
                  class:selected={itemForm.icon === entry.key}
                  onclick={() => {
                    itemForm.icon = entry.key;
                    showItemIconPicker = false;
                  }}
                  title={entry.label}
                >
                  <Icon icon={entry.key} size={20} />
                </button>
              {/each}
            </div>
          {/if}
        </div>

        <div class="modal-actions">
          <button class="btn-secondary" onclick={cancelEdit}>
            <X size={14} /> {m.btn_cancel()}
          </button>
          <button class="btn-primary" onclick={saveItem}>
            <Check size={14} /> {m.btn_save()}
          </button>
        </div>
      </div>
    </div>
  {/if}
</div>

<style>
  .settings-view {
    display: flex;
    flex-direction: column;
    height: 100%;
    overflow: hidden;
  }

  .settings-header {
    display: flex;
    align-items: center;
    padding: 10px 16px;
    border-bottom: 1px solid var(--border-color);
    flex-shrink: 0;
  }

  .settings-header h1 {
    font-size: 16px;
    font-weight: 600;
    margin: 0;
  }

  .settings-content {
    flex: 1;
    overflow-y: auto;
    padding: 16px;
  }

  .section {
    margin-bottom: 24px;
  }

  .section h2 {
    font-size: 14px;
    font-weight: 600;
    margin: 0 0 12px;
    color: var(--text-color);
  }

  .section-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 12px;
  }

  .section-header h2 {
    margin: 0;
  }

  .setting-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 10px 0;
    border-bottom: 1px solid var(--border-color);
  }

  .setting-row:last-child {
    border-bottom: none;
  }

  .setting-info label {
    display: block;
    font-size: 13px;
    font-weight: 500;
    margin-bottom: 2px;
  }

  .setting-info .desc {
    font-size: 11px;
    color: var(--text-secondary);
  }

  .toggle {
    padding: 5px 16px;
    border: none;
    border-radius: 12px;
    font-size: 11px;
    font-weight: 600;
    cursor: pointer;
    background: var(--border-color);
    color: var(--text-secondary);
    transition: all 0.15s;
  }

  .toggle.active {
    background: var(--accent-color);
    color: #ffffff;
  }

  .btn-primary {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 6px 14px;
    border: none;
    border-radius: 6px;
    background: var(--accent-color);
    color: #ffffff;
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    transition: background 0.15s;
  }

  .btn-primary:hover {
    background: var(--accent-hover);
  }

  .btn-primary:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .btn-secondary {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 6px 14px;
    border: 1px solid var(--border-color);
    border-radius: 6px;
    background: transparent;
    color: var(--text-color);
    font-size: 12px;
    cursor: pointer;
    transition: background 0.15s;
  }

  .btn-secondary:hover {
    background: var(--hover-bg);
  }

  /* Groups list */
  .groups-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .group-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 10px;
    border-radius: 8px;
    transition: background 0.15s;
  }

  .group-row:hover {
    background: var(--hover-bg);
  }

  .group-info {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
    flex: 1;
  }

  .group-icon-preview {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    border-radius: 4px;
    color: var(--text-secondary);
    flex-shrink: 0;
  }

  .group-name {
    font-size: 13px;
    font-weight: 500;
  }

  .group-type-badge {
    font-size: 10px;
    font-weight: 600;
    padding: 2px 7px;
    border-radius: 4px;
    flex-shrink: 0;
  }

  .group-type-badge.program {
    background: #e8f4e8;
    color: #2d8a2d;
  }

  .group-type-badge.url {
    background: #e8eaf6;
    color: #3f51b5;
  }

  .group-type-badge.system {
    background: #fff3e0;
    color: #e65100;
  }

  .group-type-badge.shell {
    background: #e0f7fa;
    color: #00838f;
  }

  :global([data-theme='dark']) .group-type-badge.program {
    background: rgba(45, 138, 45, 0.2);
    color: #5cb85c;
  }

  :global([data-theme='dark']) .group-type-badge.url {
    background: rgba(63, 81, 181, 0.2);
    color: #7986cb;
  }

  :global([data-theme='dark']) .group-type-badge.system {
    background: rgba(230, 81, 0, 0.2);
    color: #ff9800;
  }

  :global([data-theme='dark']) .group-type-badge.shell {
    background: rgba(0, 131, 143, 0.2);
    color: #26c6da;
  }

  .group-count {
    font-size: 11px;
    color: var(--text-secondary);
  }

  .group-actions {
    display: flex;
    gap: 4px;
    flex-shrink: 0;
  }

  /* Group selector */
  .group-select-row {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 12px;
  }

  .group-select-row label {
    font-size: 12px;
    font-weight: 500;
    flex-shrink: 0;
  }

  .group-select-row select {
    flex: 1;
  }

  /* Items list */
  .items-list {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .item-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 10px;
    border-radius: 8px;
    transition: background 0.15s;
  }

  .item-row:hover {
    background: var(--hover-bg);
  }

  .item-info {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
    flex: 1;
  }

  .item-label {
    font-size: 13px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .item-actions {
    display: flex;
    gap: 4px;
    flex-shrink: 0;
  }

  .icon-btn {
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

  .icon-btn:hover {
    background: var(--hover-bg);
    color: var(--text-color);
  }

  .icon-btn.danger:hover {
    background: rgba(231, 76, 60, 0.15);
    color: var(--danger-color);
  }

  .empty-text {
    text-align: center;
    padding: 20px;
    color: var(--text-secondary);
    font-size: 13px;
  }

  .path-input {
    display: flex;
    gap: 4px;
  }

  .path-input input {
    flex: 1;
  }

  .form-field {
    margin-bottom: 12px;
  }

  .form-field label {
    display: block;
    font-size: 12px;
    font-weight: 500;
    margin-bottom: 4px;
  }

  .form-field input,
  .form-field select {
    width: 100%;
  }

  /* Modal */
  .modal-overlay {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.4);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 1000;
  }

  .modal {
    background: var(--bg-color);
    border-radius: 12px;
    padding: 20px 24px;
    width: 400px;
    max-height: 80vh;
    overflow-y: auto;
    box-shadow: 0 8px 32px rgba(0, 0, 0, 0.2);
    border: 1px solid var(--border-color);
  }

  .modal h3 {
    font-size: 15px;
    font-weight: 600;
    margin: 0 0 4px;
  }

  .modal-subtitle {
    font-size: 12px;
    color: var(--text-secondary);
    margin: 0 0 16px;
  }

  .modal-actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 20px;
  }

  .desc {
    display: block;
    font-size: 11px;
    color: var(--text-secondary);
  }

  /* Icon picker */
  .icon-picker-trigger {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 6px 10px;
    border: 1px solid var(--input-border);
    border-radius: 6px;
    background: var(--input-bg);
    color: var(--text-color);
    font-size: 13px;
    cursor: pointer;
    transition: border-color 0.15s;
  }

  .icon-picker-trigger:hover {
    border-color: var(--accent-color);
  }

  .icon-picker-trigger span {
    flex: 1;
    text-align: left;
    color: var(--text-secondary);
  }

  .icon-btn-clear {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 20px;
    height: 20px;
    border: none;
    border-radius: 50%;
    background: transparent;
    color: var(--text-secondary);
    cursor: pointer;
    flex-shrink: 0;
  }

  .icon-btn-clear:hover {
    background: var(--hover-bg);
    color: var(--danger-color);
  }

  .icon-picker-grid {
    display: grid;
    grid-template-columns: repeat(8, 1fr);
    gap: 4px;
    margin-top: 6px;
    padding: 8px;
    border: 1px solid var(--border-color);
    border-radius: 8px;
    background: var(--bg-color);
    max-height: 200px;
    overflow-y: auto;
  }

  .icon-picker-item {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 36px;
    height: 36px;
    border: 1px solid transparent;
    border-radius: 6px;
    background: transparent;
    color: var(--text-secondary);
    cursor: pointer;
    transition: background 0.15s, border-color 0.15s, color 0.15s;
  }

  .icon-picker-item:hover {
    background: var(--hover-bg);
    color: var(--text-color);
  }

  .icon-picker-item.selected {
    background: var(--accent-color);
    color: #ffffff;
    border-color: var(--accent-color);
  }
</style>
