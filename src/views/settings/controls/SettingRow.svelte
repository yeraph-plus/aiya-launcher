<script lang="ts">
  import type { Snippet } from 'svelte';

  /**
   * Layout primitive for a single setting row.
   *
   * Left column: label + optional muted description.
   * Right column: control slot (Switch / Select / Slider / …).
   *
   * Centralizes the row chrome so every control component focuses purely on
   * its own behavior, and so spacing/dividers stay consistent.
   */
  interface Props {
    label: string;
    description?: string;
    /** Set false to remove the bottom divider (e.g. last row in a section). */
    divider?: boolean;
    control: Snippet;
  }

  let { label, description, divider = true, control }: Props = $props();
</script>

<div
  class="flex items-start justify-between gap-4 py-3"
  class:border-b={divider}
  class:border-border={divider}
>
  <div class="min-w-0 flex-1">
    <div class="text-[13px] font-medium text-fg">{label}</div>
    {#if description}
      <div class="mt-0.5 text-[11px] leading-tight text-fg-muted">{description}</div>
    {/if}
  </div>
  <div class="shrink-0 flex flex-col items-end gap-1">
    {@render control()}
  </div>
</div>
