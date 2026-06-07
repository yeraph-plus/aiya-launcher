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

export const DEFAULT_ACCENT_COLOR = '#4a90d9';
export const DEFAULT_WINDOW_OPACITY = 1.0;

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

// ── Accent color ────────────────────────────────────────────────────────────

/** Parse `#rgb` / `#rrggbb` into `[r, g, b]`. Returns null on bad input. */
function parseHex(hex: string): [number, number, number] | null {
  const s = hex.trim().replace(/^#/, '');
  if (s.length === 3) {
    const r = parseInt(s[0] + s[0], 16);
    const g = parseInt(s[1] + s[1], 16);
    const b = parseInt(s[2] + s[2], 16);
    if ([r, g, b].some(Number.isNaN)) return null;
    return [r, g, b];
  }
  if (s.length === 6) {
    const r = parseInt(s.slice(0, 2), 16);
    const g = parseInt(s.slice(2, 4), 16);
    const b = parseInt(s.slice(4, 6), 16);
    if ([r, g, b].some(Number.isNaN)) return null;
    return [r, g, b];
  }
  return null;
}

function toHex(n: number): string {
  return Math.max(0, Math.min(255, Math.round(n))).toString(16).padStart(2, '0');
}

/** Darken an RGB triple by `amount` (0–1). */
function darken([r, g, b]: [number, number, number], amount: number): string {
  const f = 1 - amount;
  return `#${toHex(r * f)}${toHex(g * f)}${toHex(b * f)}`;
}

/**
 * Apply the accent color across the design tokens that previously hardcoded
 * `#4a90d9`. `--accent-hover` is derived by darkening the base, matching the
 * original ratio (~#3a7bc8 ≈ 13% darker than #4a90d9).
 */
export function applyAccentColor(color: string | null | undefined): void {
  if (typeof document === 'undefined') return;
  const root = document.documentElement;
  const hex = color && color.trim() ? color.trim() : DEFAULT_ACCENT_COLOR;
  const rgb = parseHex(hex);
  if (!rgb) {
    // Bad input: revert to defaults rather than leaving an inconsistent state.
    root.style.removeProperty('--accent-color');
    root.style.removeProperty('--accent-hover');
    root.style.removeProperty('--tab-active-bg');
    return;
  }
  const hover = darken(rgb, 0.13);
  root.style.setProperty('--accent-color', hex);
  root.style.setProperty('--accent-hover', hover);
  root.style.setProperty('--tab-active-bg', hex);
}

// ── Window opacity ──────────────────────────────────────────────────────────

/**
 * Set the main-window opacity CSS variable (`--window-opacity`) consumed by
 * `MainView`. Clamped to a usable range so the launcher never becomes fully
 * invisible.
 */
export function applyWindowOpacity(opacity: number | null | undefined): void {
  if (typeof document === 'undefined') return;
  const root = document.documentElement;
  const raw = typeof opacity === 'number' && Number.isFinite(opacity)
    ? opacity
    : DEFAULT_WINDOW_OPACITY;
  const clamped = Math.max(0.3, Math.min(1, raw));
  root.style.setProperty('--window-opacity', String(clamped));
}
