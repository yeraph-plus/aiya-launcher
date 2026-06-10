export type ItemType = 'Program' | 'Url' | 'SystemApp' | 'Shell' | 'Webview' | 'Explore';

export interface LauncherItem {
  id: string;
  name: string;
  path: string;
  args?: string;
  icon?: string;
  /** Optional notes shown as the native hover tooltip on the launcher tile.
   * Falls back to `name` when blank. */
  description?: string;
  /** Program / Shell only — when true, launch via Windows UAC elevation.
   * Omitted from disk when false. */
  elevated?: boolean;
}

export interface Group {
  id: string;
  name: string;
  icon?: string;
  itemType: ItemType;
  /** When false, the group is hidden from the main launcher window's TabBar
   * but remains editable in the settings UI. Required — the backend always
   * serializes this field (legacy `groups.json` files load as `true`). */
  enabled: boolean;
  items: LauncherItem[];
}

export interface AppSettings {
  hotkey: string;
  /** When false, the global hotkey is not registered. The `hotkey` string is
   * preserved across toggles so the user can re-enable without re-recording. */
  hotkeyEnabled: boolean;
  autostart: boolean;
  alwaysOnTop: boolean;
  autoHide: boolean;
  theme: string;
  locale: string;
  /** Main-window opacity, 0.3 – 1.0. */
  windowOpacity: number;
  /** Accent color as `#rrggbb`. */
  accentColor: string;
}

export interface AppConfig {
  settings: AppSettings;
  groups: Group[];
}

export type HotkeyStatus = 'idle' | 'checking' | 'available' | 'occupied' | 'invalid';
