<script lang="ts">
  import { Popover } from 'bits-ui';
  import { X } from '@lucide/svelte';
  import Icon from '../../../components/Icon.svelte';
  import { ICON_LIST, isIconKey } from '../../../lib/icons';
  import { m } from '../../../paraglide/messages';
  import { locale } from '../../../lib/i18n';

  /**
   * Icon picker used inside the group/item edit dialogs. Trigger button
   * shows the current icon (or a "choose" hint), with an inline clear
   * affordance. Popover content is a flat grid over `ICON_LIST`.
   */
  interface Props {
    value: string | undefined;
    onChange: (next: string | undefined) => void;
  }

  let { value, onChange }: Props = $props();
  let open = $state(false);

  $effect(() => {
    void $locale;
  });
</script>

<Popover.Root bind:open>
  <Popover.Trigger
    class="flex w-full items-center gap-2 rounded-md border border-input-border bg-input-bg
           px-2.5 py-1.5 text-[13px] text-fg transition-colors duration-150
           hover:border-accent focus-visible:outline-none focus-visible:border-accent"
  >
    <Icon icon={value} size={18} />
    <span class="flex-1 text-left text-fg-muted">
      {value && isIconKey(value) ? value : m.btn_choose_icon()}
    </span>
    {#if value}
      <span
        role="button"
        tabindex="0"
        title={m.tooltip_clear()}
        class="inline-flex h-5 w-5 items-center justify-center rounded-full text-fg-muted
               hover:bg-hover hover:text-danger"
        onclick={(e) => {
          e.stopPropagation();
          onChange(undefined);
        }}
        onkeydown={(e) => {
          if (e.key === 'Enter' || e.key === ' ') {
            e.stopPropagation();
            e.preventDefault();
            onChange(undefined);
          }
        }}
      >
        <X size={12} />
      </span>
    {/if}
  </Popover.Trigger>
  <Popover.Portal>
    <Popover.Content
      sideOffset={4}
      class="z-50 w-[300px] max-h-[240px] overflow-y-auto rounded-md border border-border
             bg-[color:var(--bg-color)] p-2 shadow-lg"
    >
      <div class="grid grid-cols-8 gap-1">
        {#each ICON_LIST as entry (entry.key)}
          <button
            type="button"
            title={entry.label}
            onclick={() => {
              onChange(entry.key);
              open = false;
            }}
            class="flex h-8 w-8 items-center justify-center rounded border border-transparent
                   text-fg-muted transition-colors duration-150
                   hover:bg-hover hover:text-fg"
            class:selected={value === entry.key}
          >
            <Icon icon={entry.key} size={18} />
          </button>
        {/each}
      </div>
    </Popover.Content>
  </Popover.Portal>
</Popover.Root>

<style>
  @reference '../../../assets/global.css';

  .selected {
    @apply bg-accent text-white border-accent;
  }
</style>
