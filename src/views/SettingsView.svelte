<script lang="ts">
  import {
    deleteItem as deleteConfigItem,
    getConfig,
    removeGroup,
    updateSettings,
  } from "../lib/api";
  import { ScrollArea } from "bits-ui";
  import type {
    AppConfig,
    AppSettings,
    Group,
    LauncherItem,
    HotkeyStatus,
  } from "../types";
  import { m } from "../paraglide/messages";
  import { applyLocale, locale } from "../lib/i18n";
  import { applyTheme, applyAccentColor } from "../lib/theme";

  import Sidebar from "./settings/Sidebar.svelte";
  import GroupSection from "./settings/GroupSection.svelte";
  import GeneralSection from "./settings/GeneralSection.svelte";
  import AboutSection from "./settings/AboutSection.svelte";
  import GroupEditDialog from "./settings/modals/GroupEditDialog.svelte";

  // helpers (which centralize the `invoke → get_config → onConfigChanged round-trip), and the dialog open state for group/item editing.

  interface Props {
    config: AppConfig;
    // `onNavigate` is part of the existing parent contract but unused here
    // (settings is its own window). Kept for prop compatibility.
    onNavigate: (view: "main" | "settings") => void;
    onConfigChanged: (config: AppConfig) => void;
  }

  let { config, onConfigChanged }: Props = $props();

  // Re-render translated strings on locale switch.
  $effect(() => {
    void $locale;
  });

  type ActiveSection =
    | { type: "group"; id: string }
    | { type: "general" }
    | { type: "about" };

  let activeSection = $state<ActiveSection>(
    config.groups[0]
      ? { type: "group", id: config.groups[0].id }
      : { type: "general" },
  );

  // If the currently-viewed group disappears (deletion from another window
  // or via the local delete flow), fall back to General Settings — neutral,
  $effect(() => {
    const section = activeSection;
    if (
      section.type === "group" &&
      !config.groups.some((g) => g.id === section.id)
    ) {
      activeSection = { type: "general" };
    }
  });

  // autostart plugin call, alwaysOnTop window pinning, applyTheme, etc.

  async function persistSettings(next: AppSettings) {
    await updateSettings(next);
    const updated = await getConfig();
    onConfigChanged(updated);
  }

  async function mutateSettings(partial: Partial<AppSettings>) {
    await persistSettings({ ...config.settings, ...partial });
  }

  async function reloadConfig(): Promise<AppConfig> {
    const updated = await getConfig();
    onConfigChanged(updated);
    return updated;
  }

  async function onHotkeyCommit(next: string, status: HotkeyStatus) {
    // Only persist when the probe confirms it's actually registrable.
    // 'idle' covers the empty-string clear case (no probe was run).
    if (status !== "available" && status !== "idle") return;
    if (next === config.settings.hotkey) return;
    try {
      await mutateSettings({ hotkey: next });
    } catch (err) {
      console.error("Failed to save hotkey:", err);
    }
  }

  async function setHotkeyEnabled(next: boolean) {
    // `update_settings` handles register / unregister server-side, so unlike
    // setAutostart there's no pre-call OS effect to perform here.
    try {
      await mutateSettings({ hotkeyEnabled: next });
    } catch (err) {
      console.error("Failed to toggle hotkey enabled:", err);
    }
  }

  async function setAutostart(next: boolean) {
    try {
      // Toggle the OS-level autostart entry BEFORE persisting — if the
      // plugin call fails we don't want a desynced state on disk.
      const { enable, disable } = await import("@tauri-apps/plugin-autostart");
      if (next) await enable();
      else await disable();
      await mutateSettings({ autostart: next });
    } catch (err) {
      console.error("Failed to toggle autostart:", err);
    }
  }

  async function setTheme(next: string) {
    // Apply locally first so the settings window re-themes instantly. The
    // main window picks it up via Index.svelte's onConfigChanged diff.
    applyTheme(next);
    try {
      await mutateSettings({ theme: next });
    } catch (err) {
      console.error("Failed to set theme:", err);
    }
  }

  async function setAppLocale(next: string) {
    applyLocale(next);
    try {
      await mutateSettings({ locale: next });
    } catch (err) {
      console.error("Failed to set locale:", err);
    }
  }

  async function setAlwaysOnTop(next: boolean) {
    try {
      const { WebviewWindow } = await import("@tauri-apps/api/webviewWindow");
      // Apply to BOTH windows so the settings window doesn't end up below
      // the pinned main window where it can't be reached.
      const mainWindow = await WebviewWindow.getByLabel("main");
      if (mainWindow) await mainWindow.setAlwaysOnTop(next);
      const settingsWindow = await WebviewWindow.getByLabel("settings");
      if (settingsWindow) await settingsWindow.setAlwaysOnTop(next);
      await mutateSettings({ alwaysOnTop: next });
    } catch (err) {
      console.error("Failed to toggle always on top:", err);
    }
  }

  async function setAutoHide(next: boolean) {
    try {
      await mutateSettings({ autoHide: next });
    } catch (err) {
      console.error("Failed to toggle auto hide:", err);
    }
  }

  async function setWindowOpacity(next: number) {
    // The settings window deliberately does NOT preview opacity — dimming
    // the settings while the user drags the slider is disorienting. The
    // main window picks the new value up through Index.svelte's diff.
    const clamped = Math.max(0.3, Math.min(1, next));
    try {
      await mutateSettings({ windowOpacity: clamped });
    } catch (err) {
      console.error("Failed to set window opacity:", err);
    }
  }

  async function setAccentColor(next: string) {
    applyAccentColor(next);
    try {
      await mutateSettings({ accentColor: next });
    } catch (err) {
      console.error("Failed to set accent color:", err);
    }
  }

  // ── Group dialog state ────────────────────────────────────────────────────

  let groupDialogOpen = $state(false);
  let groupBeingEdited = $state<Group | null>(null);

  function openAddGroup() {
    groupBeingEdited = null;
    groupDialogOpen = true;
  }

  function openEditGroup(g: Group) {
    groupBeingEdited = g;
    groupDialogOpen = true;
  }

  function onGroupSaved(updated: AppConfig, savedGroup: Group) {
    onConfigChanged(updated);
    activeSection = { type: "group", id: savedGroup.id };
  }

  async function deleteGroup(g: Group) {
    try {
      await removeGroup(g.id);
      await reloadConfig();
      // Effect above falls back to General when the active group vanishes.
    } catch (err) {
      console.error("Failed to delete group:", err);
    }
  }

  // ── Item deletion ────────────────────────────────────────────────────────

  async function deleteItem(g: Group, it: LauncherItem) {
    if (!confirm(m.confirm_delete_item({ name: it.name }))) return;
    try {
      await deleteConfigItem(g.id, it.id);
      await reloadConfig();
    } catch (err) {
      console.error("Failed to delete item:", err);
    }
  }

  // Derived current-group lookup so child components always see fresh data
  // after a save/delete round-trip.
  const activeGroup = $derived.by(() => {
    const section = activeSection;
    if (section.type !== "group") return null;
    return config.groups.find((g) => g.id === section.id) ?? null;
  });
</script>

<div class="flex h-full overflow-hidden bg-[color:var(--bg-color)] text-fg">
  <Sidebar
    groups={config.groups}
    {activeSection}
    onSelectGroup={(id) => (activeSection = { type: "group", id })}
    onSelectGeneral={() => (activeSection = { type: "general" })}
    onSelectAbout={() => (activeSection = { type: "about" })}
    onAddGroup={openAddGroup}
  />

  <main class="min-w-0 flex-1">
    <ScrollArea.Root type="auto" scrollHideDelay={400} class="h-full">
      <ScrollArea.Viewport class="h-full w-full">
        {#if activeSection.type === "general"}
          <GeneralSection
            settings={config.settings}
            {onHotkeyCommit}
            {setHotkeyEnabled}
            {setAutostart}
            {setTheme}
            {setAppLocale}
            {setAlwaysOnTop}
            {setAutoHide}
            {setWindowOpacity}
            {setAccentColor}
          />
        {:else if activeSection.type === "about"}
          <AboutSection />
        {:else if activeGroup}
          <GroupSection
            group={activeGroup}
            onEditGroup={openEditGroup}
            onDeleteGroup={deleteGroup}
            onDeleteItem={(it) => deleteItem(activeGroup!, it)}
            onConfigChanged={(config) => onConfigChanged(config)}
          />
        {:else}
          <div
            class="flex h-full items-center justify-center px-6 py-8 text-[12px] text-fg-muted"
          >
            {m.settings_empty_select_section()}
          </div>
        {/if}
      </ScrollArea.Viewport>
      <ScrollArea.Scrollbar orientation="vertical" class="main-scrollbar">
        <ScrollArea.Thumb class="main-thumb" />
      </ScrollArea.Scrollbar>
    </ScrollArea.Root>
  </main>
</div>

<GroupEditDialog
  open={groupDialogOpen}
  group={groupBeingEdited}
  onOpenChange={(next) => (groupDialogOpen = next)}
  onSaved={onGroupSaved}
/>

<style>
  :global(.main-scrollbar) {
    display: flex;
    width: 10px;
    padding: 2px;
    touch-action: none;
    user-select: none;
    background: transparent;
  }

  :global(.main-thumb) {
    flex: 1;
    border-radius: 999px;
    background: var(--scrollbar-thumb-bg);
  }

  :global(.main-thumb:hover) {
    background: var(--scrollbar-thumb-hover-bg);
  }
</style>
