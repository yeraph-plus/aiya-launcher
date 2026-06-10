import { addItem, getConfig, updateItem } from './api';
import type { AppConfig, Group, LauncherItem } from '../types';

interface UseItemDialogParams {
  getOpen: () => boolean;
  getItem: () => LauncherItem | null;
  getGroup: () => Group;
  onOpenChange: (open: boolean) => void;
  onSaved: (config: AppConfig) => void;
  createEmpty: () => LauncherItem;
  buildPayload: (form: LauncherItem) => LauncherItem;
  isValid?: (form: LauncherItem) => boolean;
  onReset?: () => void;
}

/** Shared state + save flow for the six launcher item dialogs. */
export function useItemDialog(params: UseItemDialogParams) {
  let form = $state<LauncherItem>(params.createEmpty());
  let saving = $state(false);
  let errorMessage = $state('');

  const isNew = $derived(params.getItem() === null);

  const canSave = $derived.by(() => {
    if (saving) return false;
    if (params.isValid) return params.isValid(form);
    return form.name.trim().length > 0 && form.path.trim().length > 0;
  });

  function resetForm() {
    const item = params.getItem();
    form = item ? { ...item } : params.createEmpty();
    saving = false;
    errorMessage = '';
    params.onReset?.();
  }

  $effect(() => {
    const open = params.getOpen();
    // Also track item identity so that when the inline editor switches from
    // "add" to "edit" (or between different items), the form resets even
    // though getOpen() stays true.
    const item = params.getItem();
    if (open) {
      resetForm();
    }
  });

  async function save() {
    if (!canSave) return;
    errorMessage = '';
    saving = true;

    const payload = params.buildPayload({
      ...form,
      id: form.id || crypto.randomUUID(),
    });

    try {
      const group = params.getGroup();
      if (isNew) {
        await addItem(group.id, payload);
      } else {
        await updateItem(group.id, payload);
      }
      const updated = await getConfig();
      params.onSaved(updated);
      params.onOpenChange(false);
    } catch (err) {
      errorMessage = String(err);
    } finally {
      saving = false;
    }
  }

  return {
    get form() {
      return form;
    },
    set form(next: LauncherItem) {
      form = next;
    },
    get saving() {
      return saving;
    },
    get errorMessage() {
      return errorMessage;
    },
    get isNew() {
      return isNew;
    },
    get canSave() {
      return canSave;
    },
    resetForm,
    save,
  };
}
