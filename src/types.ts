export type ItemType = 'Program' | 'Url' | 'SystemApp' | 'Shell';

export interface LauncherItem {
  id: string;
  name: string;
  path: string;
  args?: string;
  icon?: string;
}

export interface Group {
  id: string;
  name: string;
  icon?: string;
  itemType: ItemType;
  items: LauncherItem[];
}

export interface AppSettings {
  hotkey: string;
  autostart: boolean;
  alwaysOnTop: boolean;
  autoHide: boolean;
  theme: string;
  windowWidth: number;
  windowHeight: number;
  locale: string;
}

export interface AppConfig {
  settings: AppSettings;
  groups: Group[];
}
