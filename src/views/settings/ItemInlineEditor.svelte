<script lang="ts">
  import type { Group, LauncherItem, ItemType, AppConfig } from '../../types';
  import ProgramItemForm from './forms/ProgramItemForm.svelte';
  import ExploreItemForm from './forms/ExploreItemForm.svelte';
  import UrlItemForm from './forms/UrlItemForm.svelte';
  import WebviewItemForm from './forms/WebviewItemForm.svelte';
  import ShellItemForm from './forms/ShellItemForm.svelte';
  import SystemAppItemForm from './forms/SystemAppItemForm.svelte';

  /**
   * Routes to the correct per-type inline form component based on `itemType`.
   *
   * Each form component is self-contained: it calls `useItemDialog`, manages
   * its own local state, and renders `ItemFormShell` with type-specific
   * form fields.
   */
  interface Props {
    itemType: ItemType;
    editingItem: LauncherItem | null;
    group: Group;
    onSaved: (config: AppConfig) => void;
    onDismiss: () => void;
  }

  let { itemType, editingItem, group, onSaved, onDismiss }: Props = $props();
</script>

{#if itemType === 'Program'}
  <ProgramItemForm {editingItem} {group} {onSaved} {onDismiss} />
{:else if itemType === 'Explore'}
  <ExploreItemForm {editingItem} {group} {onSaved} {onDismiss} />
{:else if itemType === 'Url'}
  <UrlItemForm {editingItem} {group} {onSaved} {onDismiss} />
{:else if itemType === 'Webview'}
  <WebviewItemForm {editingItem} {group} {onSaved} {onDismiss} />
{:else if itemType === 'Shell'}
  <ShellItemForm {editingItem} {group} {onSaved} {onDismiss} />
{:else if itemType === 'SystemApp'}
  <SystemAppItemForm {editingItem} {group} {onSaved} {onDismiss} />
{/if}
