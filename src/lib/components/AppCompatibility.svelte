<script lang="ts">
  import { onMount } from "svelte";
  import { Play, Plus, RefreshCw, Settings2, Trash2 } from "@lucide/svelte";
  import Button from "$lib/components/Button.svelte";
  import Modal from "$lib/components/Modal.svelte";
  import Section from "$lib/components/Section.svelte";
  import { t } from "$lib/i18n/store.svelte";
  import { api } from "$lib/ipc";
  import { app } from "$lib/state.svelte";
  import { ALL_TOOLS, TOOL_LABEL } from "$lib/utils";
  import type { CompatibilityStatus, CompatibleApp, ToolId } from "$lib/types";

  let { compact = false }: { compact?: boolean } = $props();
  let status = $state<CompatibilityStatus | null>(null);
  let editing = $state<CompatibleApp | null>(null);
  let busy = $state(false);

  onMount(() => { void refresh(); });

  function nameOf(exe: string): string {
    return exe.split(/[\\/]/).pop()?.replace(/\.exe$/i, "") || exe;
  }

  async function refresh(): Promise<void> {
    try {
      status = await api.compatibilityStatus();
    } catch (error) {
      if (!compact) app.fail(error);
    }
  }

  function edit(profile: CompatibleApp): void {
    editing = { exe: profile.exe, versions: { ...profile.versions } };
  }

  async function add(): Promise<void> {
    try {
      const exe = await api.pickCompatibleExe();
      if (!exe) return;
      if (!/\.exe$/i.test(exe)) {
        app.toast(t("compat.chooseExe"), "warn");
        return;
      }
      const existing = status?.profiles.find((profile) => profile.exe.toLowerCase() === exe.toLowerCase());
      edit(existing ?? { exe, versions: {} });
    } catch (error) {
      app.fail(error);
    }
  }

  function setVersion(tool: ToolId, version: string): void {
    if (!editing) return;
    if (version) editing.versions[tool] = version;
    else delete editing.versions[tool];
  }

  async function save(): Promise<void> {
    if (!editing || busy) return;
    busy = true;
    try {
      await api.saveCompatibleApp({ exe: editing.exe, versions: { ...editing.versions } });
      editing = null;
      if (compact) app.setView("env");
      else await refresh();
    } catch (error) {
      app.fail(error);
    } finally {
      busy = false;
    }
  }

  async function remove(profile: CompatibleApp): Promise<void> {
    if (busy || !await app.askDanger(t("compat.remove"), t("compat.removeConfirm", { name: nameOf(profile.exe) }), t("compat.remove"))) return;
    busy = true;
    try {
      await api.removeCompatibleApp(profile.exe);
      await refresh();
    } catch (error) {
      app.fail(error);
    } finally {
      busy = false;
    }
  }

  async function launch(profile: CompatibleApp): Promise<void> {
    if (busy) return;
    busy = true;
    try {
      if (await app.ensureForwarding()) await api.launchCompatibleApp(profile.exe);
    } catch (error) {
      app.fail(error);
    } finally {
      busy = false;
    }
  }
</script>

{#snippet detected()}
  {#each status?.detected ?? [] as candidate (candidate.exe)}
    <div class="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-border bg-card px-4 py-3">
      <span class="text-sm">{t("compat.detected", { name: candidate.name })}</span>
      <Button size="sm" variant="outline" onclick={() => edit({ exe: candidate.exe, versions: {} })}>
        <Settings2 size={14} />{t("compat.enable")}
      </Button>
    </div>
  {/each}
{/snippet}

{#if compact}
  {#if status?.detected.length}
    <div class="space-y-2">{@render detected()}</div>
  {/if}
{:else}
  <Section title={t("compat.title")}>
    {#snippet trailing()}
      <Button size="sm" variant="ghost" title={t("external.refresh")} aria-label={t("external.refresh")} onclick={() => void refresh()}>
        <RefreshCw size={14} />
      </Button>
      <Button size="sm" variant="outline" disabled={busy} onclick={() => void add()}>
        <Plus size={14} />{t("compat.add")}
      </Button>
    {/snippet}
    {#if status?.detected.length}
      <div class="space-y-2 py-2">{@render detected()}</div>
    {/if}
    {#each status?.profiles ?? [] as profile (profile.exe)}
      <div class="flex flex-wrap items-center justify-between gap-2 border-t border-border py-3 last:pb-0">
        <div class="min-w-0 flex-1">
          <p class="text-sm font-medium">{nameOf(profile.exe)}</p>
          <p class="mono truncate text-xs text-muted-foreground" title={profile.exe}>{profile.exe}</p>
          <p class="mt-1 text-xs text-muted-foreground">
            {ALL_TOOLS.filter((tool) => profile.versions[tool]).map((tool) => `${TOOL_LABEL[tool]} ${profile.versions[tool]}`).join(" · ") || t("compat.follow")}
          </p>
        </div>
        <div class="flex flex-wrap gap-2">
          <Button size="sm" variant="ghost" disabled={busy} title={t("compat.configure")} aria-label={t("compat.configure")} onclick={() => edit(profile)}>
            <Settings2 size={14} />
          </Button>
          <Button size="sm" variant="ghost" disabled={busy} title={t("compat.remove")} aria-label={t("compat.remove")} onclick={() => void remove(profile)}>
            <Trash2 size={14} />
          </Button>
          <Button size="sm" disabled={busy} title={t("compat.restart")} onclick={() => void launch(profile)}>
            <Play size={14} />{t("compat.launch")}
          </Button>
        </div>
      </div>
    {/each}
  </Section>
{/if}

{#if editing}
  <Modal title={t("compat.configure")} onclose={() => { if (!busy) editing = null; }}>
    <p class="font-medium">{nameOf(editing.exe)}</p>
    <p class="mono mb-3 break-all text-xs text-muted-foreground">{editing.exe}</p>
    <p class="mb-3 text-xs text-muted-foreground">{t("compat.restart")}</p>
    <div class="grid gap-2 sm:grid-cols-2">
      {#each ALL_TOOLS as tool (tool)}
        {@const selected = editing.versions[tool] ?? ""}
        {@const available = status?.installed[tool] ?? []}
        {#if selected || available.length}
          <label class="flex min-w-0 flex-col gap-1 text-xs">
            {TOOL_LABEL[tool]}
            <select class="min-w-0 rounded-md border border-input bg-card p-2" value={selected} onchange={(e) => setVersion(tool, e.currentTarget.value)}>
              <option value="">{t("compat.follow")}</option>
              {#if selected && !available.includes(selected)}
                <option value={selected}>{selected} ({t("env.notInstalled")})</option>
              {/if}
              {#each available as version (version)}
                <option value={version}>{version}</option>
              {/each}
            </select>
          </label>
        {/if}
      {/each}
    </div>
    {#snippet footer()}
      <Button variant="outline" disabled={busy} onclick={() => editing = null}>{t("common.cancel")}</Button>
      <Button disabled={busy} onclick={() => void save()}>{t("compat.save")}</Button>
    {/snippet}
  </Modal>
{/if}
