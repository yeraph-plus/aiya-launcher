<script lang="ts">
  import { Slider } from 'bits-ui';

  /**
   * Window opacity slider, 30% – 100%. The clamping matches the range
   * supported by `applyWindowOpacity()` in `lib/theme.ts`. Drag commits the
   * new value on every change; the parent decides whether to persist
   * immediately or debounce.
   */
  interface Props {
    value: number;
    onChange: (next: number) => void;
  }

  let { value, onChange }: Props = $props();

  // bits-ui Slider in `type="single"` mode expects a plain number for value
  // and emits a number through onValueChange.
  function handleChange(next: number) {
    onChange(next);
  }
</script>

<div class="inline-flex items-center gap-3">
  <Slider.Root
    type="single"
    value={value}
    onValueChange={handleChange}
    min={0.3}
    max={1}
    step={0.05}
    aria-label="Window opacity"
    class="relative flex h-5 w-[120px] touch-none select-none items-center"
  >
    <span class="relative h-1 w-full grow overflow-hidden rounded-full bg-[color:var(--border-color)]">
      <Slider.Range class="absolute h-full bg-accent" />
    </span>
    <Slider.Thumb
      index={0}
      class="block h-3.5 w-3.5 rounded-full border border-accent bg-white shadow
             transition-transform duration-100
             hover:scale-110
             focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent
             data-[disabled]:cursor-not-allowed data-[disabled]:opacity-50"
    />
  </Slider.Root>
  <span class="min-w-[36px] text-right text-[12px] font-semibold tabular-nums text-fg">
    {Math.round(value * 100)}%
  </span>
</div>
