<script lang="ts">
  import { onMount } from 'svelte';
  import { getVersion, getName } from '@tauri-apps/api/app';
  import { ExternalLink } from '@lucide/svelte';
  import { m } from '../../paraglide/messages';
  import { locale } from '../../lib/i18n';
  import { APP_NAME, AUTHOR, REPO_URL } from '../../lib/about';

  /**
   * About page. Reads name + version from the Tauri runtime so the values
   * come straight from `tauri.conf.json` and stay in sync with the actual
   * built app. Author and repository are static constants in `lib/about.ts`
   * — left blank by default for the project owner to fill in.
   */
  $effect(() => {
    void $locale;
  });

  let appName = $state(APP_NAME);
  let version = $state<string | null>(null);

  onMount(async () => {
    try {
      appName = await getName();
    } catch {
      // Tauri API unavailable (e.g. in non-tauri preview) — keep static fallback.
    }
    try {
      version = await getVersion();
    } catch {
      version = null;
    }
  });
</script>

<div class="mx-auto max-w-2xl px-6 py-8">
  <header class="flex items-center gap-4 border-b border-border pb-6">
    <div
      class="flex h-16 w-16 shrink-0 items-center justify-center rounded-xl
             bg-accent text-2xl font-bold text-white shadow"
    >
      {appName.charAt(0).toUpperCase()}
    </div>
    <div>
      <h2 class="text-[20px] font-semibold text-fg">{appName}</h2>
      <p class="mt-1 text-[12px] text-fg-muted">
        {#if version}
          {m.about_version({ version })}
        {:else}
          {m.about_version({ version: m.about_unknown() })}
        {/if}
      </p>
    </div>
  </header>

  <dl class="mt-6 flex flex-col divide-y divide-border rounded-lg border border-border px-4">
    <div class="flex items-center justify-between py-3">
      <dt class="text-[12px] font-medium text-fg">{m.about_author()}</dt>
      <dd class="text-[12px] text-fg-muted">
        {AUTHOR || m.about_unknown()}
      </dd>
    </div>
    <div class="flex items-center justify-between py-3">
      <dt class="text-[12px] font-medium text-fg">{m.about_repository()}</dt>
      <dd class="text-[12px]">
        {#if REPO_URL}
          <a
            href={REPO_URL}
            target="_blank"
            rel="noreferrer"
            class="inline-flex items-center gap-1.5 text-accent hover:underline"
          >
            <ExternalLink size={13} />
            <span class="font-mono">{REPO_URL}</span>
          </a>
        {:else}
          <span class="text-fg-muted">{m.about_no_repo()}</span>
        {/if}
      </dd>
    </div>
  </dl>
</div>
