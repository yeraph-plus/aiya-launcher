/**
 * Reactive locale bridge for ParaglideJS.
 *
 * ParaglideJS's `m.*()` message functions read their current locale at call
 * time from the runtime, but they are not Svelte-reactive on their own. We
 * mirror the current locale into a Svelte store, and every translated
 * component subscribes to `$locale` so its `m.*()` expressions re-evaluate
 * whenever the user switches languages.
 *
 * `applyLocale()` is the single entry point for changing locale: it updates
 * the ParaglideJS runtime (without reloading the page, which is meaningless
 * in a Tauri WebView), updates `<html lang>`, and bumps the store.
 */
import { writable, type Writable } from 'svelte/store';
import {
  getLocale,
  setLocale as paraglideSetLocale,
  locales,
  baseLocale,
  type Locale,
} from '../paraglide/runtime';

export type { Locale };
export { locales, baseLocale };

export const locale: Writable<Locale> = writable(getLocale());

export function applyLocale(next: string | null | undefined): void {
  const target = isSupportedLocale(next) ? next : baseLocale;
  paraglideSetLocale(target, { reload: false });
  if (typeof document !== 'undefined') {
    document.documentElement.lang = target;
  }
  locale.set(target);
}

export function isSupportedLocale(value: unknown): value is Locale {
  return typeof value === 'string' && (locales as readonly string[]).includes(value);
}
