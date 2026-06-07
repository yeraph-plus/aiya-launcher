// SystemApp launch-key → Lucide icon + localized label mapping.
//
// The dropdown in `SystemAppItemDialog` is built from this object, and the
// save handler reads it to fill in `name` and `icon` automatically — users
// never set those fields manually for SystemApp items.
//
// Keys MUST match the backend allowlist in
// `src-tauri/src/commands/run_system_app.rs::SYSTEM_APP_KEYS`. Add a key in
// both places when extending the supported set.

import { m } from '../paraglide/messages';

export interface SystemAppMeta {
  /** Lucide icon key (resolved through `ICON_MAP` in `./icons.ts`). */
  icon: string;
  /** Localized display name. Functioned so paraglide picks up the current
   *  locale at render time. */
  label: () => string;
}

export const SYSTEM_APP_META: Record<string, SystemAppMeta> = {
  calculator:    { icon: 'calculator', label: () => m.system_app_calculator() },
  notepad:       { icon: 'file-text',  label: () => m.system_app_notepad() },
  screenshot:    { icon: 'camera',     label: () => m.system_app_screenshot() },
  cmd:           { icon: 'terminal',   label: () => m.system_app_cmd() },
  explorer:      { icon: 'folder',     label: () => m.system_app_explorer() },
  taskmgr:       { icon: 'cpu',        label: () => m.system_app_taskmgr() },
  powershell:    { icon: 'terminal',   label: () => m.system_app_powershell() },
  control_panel: { icon: 'settings',   label: () => m.system_app_control_panel() },
  paint:         { icon: 'pen-tool',   label: () => m.system_app_paint() },
};

/** Stable key list in the order the dropdown should present them. */
export const SYSTEM_APP_KEYS: string[] = Object.keys(SYSTEM_APP_META);
