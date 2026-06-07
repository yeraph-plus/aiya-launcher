<script lang="ts">
  import { RadioGroup } from 'bits-ui';
  import { m } from '../../../paraglide/messages';
  import { locale } from '../../../lib/i18n';

  /**
   * Theme selector rendered as a segmented pill group (system / light / dark).
   * Three options is too few to justify a Select; a radio row keeps the
   * choices visible and one-tap to switch.
   */
  interface Props {
    value: string;
    onChange: (next: string) => void;
  }

  let { value, onChange }: Props = $props();

  // Re-render labels on locale switch.
  $effect(() => {
    void $locale;
  });

  const options = $derived.by(() => {
    void $locale;
    return [
      { value: 'system', label: m.theme_system() },
      { value: 'light', label: m.theme_light() },
      { value: 'dark', label: m.theme_dark() },
    ];
  });
</script>

<RadioGroup.Root
  {value}
  onValueChange={onChange}
  class="inline-flex items-center gap-0.5 rounded-md border border-input-border bg-input-bg p-0.5"
>
  {#each options as opt (opt.value)}
    <RadioGroup.Item
      value={opt.value}
      aria-label={opt.label}
      class="rounded px-2.5 py-1 text-[11px] font-medium text-fg-muted cursor-pointer
             transition-colors duration-150 hover:text-fg
             data-[state=checked]:bg-accent data-[state=checked]:text-white
             focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-accent"
    >
      {opt.label}
    </RadioGroup.Item>
  {/each}
</RadioGroup.Root>
