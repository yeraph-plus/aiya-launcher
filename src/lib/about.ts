/**
 * Static metadata shown on the Settings → About page.
 *
 * Version is read at runtime from `tauri.conf.json` via
 * `@tauri-apps/api/app`'s `getVersion()`, so it isn't duplicated here.
 *
 * Author and repository URL are placeholders for the user to fill in. An
 * empty string renders the localized "not specified" fallback in the UI.
 */

export const APP_NAME = 'Aiya Launcher';

/** Set to the project author's name. Leave empty to hide the row. */
export const AUTHOR = '';

/** Project repository URL (https://…). Leave empty to hide the row. */
export const REPO_URL = '';
