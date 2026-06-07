<script lang="ts">
  import { Popover } from 'bits-ui';
  import { m } from '../../../paraglide/messages';
  import { locale } from '../../../lib/i18n';
  import { DEFAULT_ACCENT_COLOR } from '../../../lib/theme';

  /**
   * Accent color picker. The trigger is a small swatch button; the popover
   * holds the native color picker (for visual selection), a hex text input
   * (for paste / typing), and a Reset button.
   *
   * Each change calls `onChange` immediately so the live preview matches the
   * legacy behavior in the old settings page.
   */
  interface Props {
    value: string;
    onChange: (next: string) => void;
  }

  let { value, onChange }: Props = $props();

  $effect(() => {
    void $locale;
  });

  let hexDraft = $state('');
  $effect(() => {
    hexDraft = value;
  });

  function commitHex() {
    // Loose validation — the theme.ts parser handles `#rgb` and `#rrggbb`
    // and silently reverts on bad input. Surface anything that looks shaped
    // like a hex; defer real validation to the theme layer.
    const trimmed = hexDraft.trim();
    if (/^#?[0-9a-fA-F]{3}([0-9a-fA-F]{3})?$/.test(trimmed)) {
      const normalized = trimmed.startsWith('#') ? trimmed : `#${trimmed}`;
      onChange(normalized);
    } else {
      // Reset draft so user sees current value
      hexDraft = value;
    }
  }
</script>

<Popover.Root>
  <Popover.Trigger
    class="inline-flex h-8 items-center gap-2 rounded-md border border-input-border bg-input-bg
           px-2 transition-colors duration-150 hover:border-accent
           focus-visible:outline-none focus-visible:border-accent"
    aria-label={m.settings_accent_color_label()}
  >
    <span
      class="block h-4 w-4 rounded-sm border border-border"
      style="background-color: {value};"
    ></span>
    <span class="font-mono text-[11px] text-fg-muted">{value}</span>
  </Popover.Trigger>
  <Popover.Portal>
    <Popover.Content
      sideOffset={6}
      class="z-50 w-[240px] rounded-md border border-border bg-[color:var(--bg-color)] p-3 shadow-lg"
    >
      <div class="flex flex-col gap-2">
        <input
          type="color"
          value={value}
          oninput={(e) => onChange((e.target as HTMLInputElement).value)}
          class="h-9 w-full cursor-pointer rounded-md border border-input-border bg-input-bg p-1"
          aria-label="Color picker"
        />
        <div class="flex items-center gap-2">
          <input
            type="text"
            bind:value={hexDraft}
            onchange={commitHex}
            placeholder={DEFAULT_ACCENT_COLOR}
            spellcheck="false"
            class="h-8 flex-1 rounded-md border border-input-border bg-input-bg px-2 font-mono
                   text-[12px] text-fg outline-none transition-colors duration-150
                   focus:border-accent"
          />
          <button
            type="button"
            onclick={() => onChange(DEFAULT_ACCENT_COLOR)}
            class="h-8 rounded-md border border-input-border bg-transparent px-3 text-[11px]
                   text-fg transition-colors duration-150 hover:bg-hover"
          >
            {m.btn_reset()}
          </button>
        </div>
      </div>
    </Popover.Content>
  </Popover.Portal>
</Popover.Root>
