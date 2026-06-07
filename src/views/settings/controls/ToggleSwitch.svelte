<script lang="ts">
  import { Switch } from 'bits-ui';

  /**
   * Thin wrapper around bits-ui Switch. The visual chrome (track + thumb) is
   * defined here so every callsite stays a one-liner. The change handler
   * receives the new boolean — callers wire it directly to their setter.
   */
  interface Props {
    checked: boolean;
    onChange: (next: boolean) => void;
    /** Disables interaction (e.g. while a request is in flight). */
    disabled?: boolean;
    /** Accessible label for screen readers when no visible label is nearby. */
    ariaLabel?: string;
  }

  let { checked, onChange, disabled = false, ariaLabel }: Props = $props();
</script>

<Switch.Root
  {checked}
  onCheckedChange={onChange}
  {disabled}
  aria-label={ariaLabel}
  class="relative inline-flex h-5 w-9 shrink-0 cursor-pointer rounded-full border border-transparent
         bg-[color:var(--border-color)] transition-colors duration-150
         data-[state=checked]:bg-accent
         data-[disabled]:opacity-50 data-[disabled]:cursor-not-allowed
         focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent focus-visible:ring-offset-1
         focus-visible:ring-offset-[color:var(--bg-color)]"
>
  <Switch.Thumb
    class="pointer-events-none block h-4 w-4 translate-x-0.5 rounded-full bg-white shadow
           transition-transform duration-150
           data-[state=checked]:translate-x-[18px]"
  />
</Switch.Root>
