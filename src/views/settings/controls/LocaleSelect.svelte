<script lang="ts">
  import { Select } from 'bits-ui';
  import { Check, ChevronDown } from '@lucide/svelte';
  import { m } from '../../../paraglide/messages';
  import { locale, locales } from '../../../lib/i18n';

  /**
   * Locale picker. Wraps bits-ui Select for theme consistency with the rest
   * of the redesigned settings. The trigger mirrors the standard input chrome
   * so the page reads as a uniform form.
   */
  interface Props {
    value: string;
    onChange: (next: string) => void;
  }

  let { value, onChange }: Props = $props();

  $effect(() => {
    void $locale;
  });

  function localeLabel(loc: string): string {
    if (loc === 'en') return m.lang_en();
    if (loc === 'zh') return m.lang_zh();
    return loc;
  }

  const currentLabel = $derived.by(() => {
    void $locale;
    return localeLabel(value);
  });
</script>

<Select.Root type="single" {value} onValueChange={onChange} items={locales.map(l => ({ value: l, label: localeLabel(l) }))}>
  <Select.Trigger
    class="inline-flex h-8 min-w-[140px] items-center justify-between gap-2 rounded-md
           border border-input-border bg-input-bg px-2.5 text-[12px] text-fg
           transition-colors duration-150 hover:border-accent
           data-[state=open]:border-accent
           focus-visible:outline-none focus-visible:border-accent"
  >
    <span class="truncate">{currentLabel}</span>
    <ChevronDown size={14} class="opacity-60" />
  </Select.Trigger>
  <Select.Portal>
    <Select.Content
      sideOffset={4}
      class="z-50 min-w-[var(--bits-select-anchor-width)] overflow-hidden rounded-md border border-border
             bg-[color:var(--bg-color)] py-1 shadow-lg"
    >
      <Select.Viewport class="p-0">
        {#each locales as loc (loc)}
          <Select.Item
            value={loc}
            label={localeLabel(loc)}
            class="relative flex h-7 cursor-pointer select-none items-center pl-7 pr-2 text-[12px] text-fg
                   outline-none transition-colors duration-150
                   data-[highlighted]:bg-hover data-[state=checked]:font-medium"
          >
            {#snippet children({ selected })}
              {#if selected}
                <span class="absolute left-2 inline-flex h-3.5 w-3.5 items-center justify-center text-accent">
                  <Check size={12} />
                </span>
              {/if}
              <span>{localeLabel(loc)}</span>
            {/snippet}
          </Select.Item>
        {/each}
      </Select.Viewport>
    </Select.Content>
  </Select.Portal>
</Select.Root>
