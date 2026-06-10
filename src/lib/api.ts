import { invoke } from '@tauri-apps/api/core';
import type { AppConfig, AppSettings, Group, LauncherItem } from '../types';

// ── Config ──────────────────────────────────────────────────────────────────

export function getConfig(): Promise<AppConfig> {
  return invoke<AppConfig>('get_config');
}

export function updateSettings(settings: AppSettings): Promise<void> {
  return invoke('update_settings', { settings });
}

// ── Groups ──────────────────────────────────────────────────────────────────

export function addGroup(group: Group): Promise<void> {
  return invoke('add_group', { group });
}

export function updateGroup(group: Group): Promise<void> {
  return invoke('update_group', { group });
}

export function removeGroup(groupId: string): Promise<void> {
  return invoke('remove_group', { groupId });
}

// ── Items ───────────────────────────────────────────────────────────────────

export function addItem(groupId: string, item: LauncherItem): Promise<void> {
  return invoke('add_item', { groupId, item });
}

export function updateItem(groupId: string, item: LauncherItem): Promise<void> {
  return invoke('update_item', { groupId, item });
}

export function deleteItem(groupId: string, itemId: string): Promise<void> {
  return invoke('delete_item', { groupId, itemId });
}

// ── Hotkey ──────────────────────────────────────────────────────────────────

export function isHotkeyOccupied(hotkey: string): Promise<boolean> {
  return invoke<boolean>('is_hotkey_occupied', { hotkey });
}

// ── Icons & Metadata ────────────────────────────────────────────────────────

export function getIconDataUrl(source: string): Promise<string> {
  return invoke<string>('get_icon_data_url', { source });
}

export interface UrlMeta {
  name: string | null;
  icon: string | null;
}

export function fetchUrlMeta(url: string): Promise<UrlMeta> {
  return invoke<UrlMeta>('fetch_url_meta', { url });
}

// ── Launch (item execution) ─────────────────────────────────────────────────

export function runProgram(
  path: string,
  args?: string | null,
  elevated?: boolean,
): Promise<string> {
  return invoke<string>('run_program', {
    path,
    args: args ?? null,
    elevated: elevated ?? false,
  });
}

export function runBrowser(url: string): Promise<string> {
  return invoke<string>('run_browser', { url });
}

export function runSystemApp(appKey: string): Promise<string> {
  return invoke<string>('run_system_app', { appKey });
}

export function runShell(
  startupDir: string,
  commandLine: string,
  elevated?: boolean,
): Promise<string> {
  return invoke<string>('run_shell', {
    startupDir,
    commandLine,
    elevated: elevated ?? false,
  });
}

export function runWebview(
  id: string,
  url: string,
  title: string,
): Promise<string> {
  return invoke<string>('run_webview', { id, url, title });
}

export function runExplore(path: string): Promise<string> {
  return invoke<string>('run_explore', { path });
}
