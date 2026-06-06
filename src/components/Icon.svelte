<script lang="ts">
  import { Folder } from '@lucide/svelte';
  import { ICON_MAP } from '../lib/icons';

  interface Props {
    icon?: string | null;
    size?: number;
    class?: string;
  }

  let { icon, size = 16, class: cls = '' }: Props = $props();

  let IconComponent = $derived(icon ? ICON_MAP[icon] : undefined);
</script>

{#if IconComponent}
  <IconComponent {size} class={cls} />
{:else if icon}
  <img src={icon} alt="" class={cls} style="width: {size}px; height: {size}px; object-fit: contain;" />
{:else}
  <Folder {size} class={cls} />
{/if}
