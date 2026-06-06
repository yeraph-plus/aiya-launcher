/**
 * Reactive theme bridge.
 *
 * Sets the `data-theme` attribute on `<html>` so the CSS variables defined
 * in `src/assets/global.css` resolve to the requested theme. Removing the
 * attribute (for `"system"` or anything unrecognized) lets the existing
 * `prefers-color-scheme` media query take over, so the OS preference is
 * followed live without any JS listener.
 *
 * `applyTheme()` is the single entry point and is safe to call before the
 * Svelte tree mounts — call it once at app boot to avoid a light-mode flash.
 */

export type Theme = 'system' | 'light' | 'dark';

export function applyTheme(next: string | null | undefined): void {
  if (typeof document === 'undefined') return;
  const root = document.documentElement;
  if (next === 'dark') {
    root.setAttribute('data-theme', 'dark');
  } else if (next === 'light') {
    root.setAttribute('data-theme', 'light');
  } else {
    root.removeAttribute('data-theme');
  }
}
