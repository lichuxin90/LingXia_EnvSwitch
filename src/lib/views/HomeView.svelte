<script lang="ts">
  import { onMount, tick } from "svelte";
  import { ArrowUpRight, CircleCheck, FolderTree, HardDrive, Radar, RefreshCw, ShieldCheck, Terminal, Wand } from "@lucide/svelte";
  import Button from "$lib/components/Button.svelte";
  import PrismScene from "$lib/components/PrismScene.svelte";
  import RepoActions from "$lib/components/RepoActions.svelte";
  import ExternalRuntimes from "$lib/components/ExternalRuntimes.svelte";
  import AppCompatibility from "$lib/components/AppCompatibility.svelte";
  import { api } from "$lib/ipc";
  import { t } from "$lib/i18n/store.svelte";
  import { app } from "$lib/state.svelte";
  import { ALL_TOOLS, TOOL_LABEL } from "$lib/utils";
  import type { InstalledPage, ToolId } from "$lib/types";

  type Tone = "ok" | "warn" | "bad";

  interface Check {
    id: string;
    title: string;
    tone: Tone;
    /** 一句话说清现在是什么状态，收在明细里，需要动手的行才留在页面上。 */
    detail: string;
    /** 能自动修的就带上动作，一键优化会按顺序执行。 */
    fix?: () => Promise<void>;
    fixLabel?: string;
    action?: () => void;
    actionLabel?: string;
  }

  /** 检测结果缓存：下次进首页直接显示上次的现场，不必再扫一遍机器。 */
  const CACHE_KEY = "envswitch.home.check.v2";

  interface Cache {
    at: number;
    conflicts: number;
    perTool: Record<ToolId, InstalledPage>;
  }

  let perTool = $state<Record<ToolId, InstalledPage> | null>(null);
  let visibility = $state<DocumentVisibilityState>("visible");
  let checking = $state(false);
  let optimizing = $state(false);
  let progress = $state(0);
  let checkedAt = $state<number | null>(null);
  let cachedConflicts = $state(0);

  /** 四段进度只是给等待一个着落，不代表真按这四步扫。 */
  const phases = $derived([
    t("home.phasePath"),
    t("home.phaseShim"),
    t("home.phaseVersion"),
    t("home.phaseSum"),
  ]);
  const phase = $derived(phases[Math.min(phases.length - 1, Math.floor((progress / 100) * phases.length))]);

  function readCache(): Cache | null {
    try {
      const raw = localStorage.getItem(CACHE_KEY);
      if (!raw) return null;
      const c = JSON.parse(raw) as Cache;
      if (typeof c?.at !== "number" || !c.perTool) return null;
      return c;
    } catch {
      return null;
    }
  }

  function writeCache(): void {
    if (!perTool) return;
    const cache: Cache = {
      at: Date.now(),
      conflicts: app.scan?.conflicts.length ?? 0,
      perTool,
    };
    try {
      localStorage.setItem(CACHE_KEY, JSON.stringify(cache));
      checkedAt = cache.at;
    } catch {
      // 缓存写不进去只是下次要重扫，不该拦住任何人。
    }
  }

  const cached = readCache();
  if (cached) {
    perTool = cached.perTool;
    cachedConflicts = cached.conflicts;
    checkedAt = cached.at;
  }

  onMount(() => { if (!app.scan) void app.refreshEnv(); });

  /** 进度按完成的本地检查推进，不添加人为等待。 */
  async function scan(): Promise<boolean> {
    let completed = 0;
    const advance = () => { progress = Math.round(++completed / (ALL_TOOLS.length + 2) * 100); };
    try {
      const [envOk] = await Promise.all([app.refreshEnv().then((ok) => { advance(); return ok; }), app.refreshDir(app.dirContext?.dir ?? null).then(advance)]);
      if (!envOk) return false;
      const pages = await Promise.all(ALL_TOOLS.map(async (tool) => {
        const page = await api.installedVersions(tool, app.dirContext?.dir ?? null);
        advance();
        return page;
      }));
      perTool = Object.fromEntries(ALL_TOOLS.map((tool, i) => [tool, pages[i]])) as Record<ToolId, InstalledPage>;
      return true;
    } catch (e) {
      app.fail(e, t("msg.envScanFailed"));
      return false;
    }
  }

  async function startCheck(): Promise<void> {
    if (checking || optimizing) return;
    checking = true;
    progress = 0;
    try { if (await scan()) writeCache(); }
    finally { checking = false; }
  }

  /** 完整体检由按钮触发；后台只读已有环境，及时展示接管入口。 */
  const stage = $derived(checking ? "checking" : perTool && checkedAt ? "done" : "idle");

  const scope = $derived(app.settings?.pathScope ?? "user");
  const userPathOnWindows = $derived(app.boot?.platform === "windows" && scope === "user");
  const activePath = $derived(app.paths.find((p) => p.scope === scope) ?? app.paths[0] ?? null);
  const otherShimDirs = $derived([...new Set(app.paths.flatMap((status) => status.otherShimDirs ?? []))]);
  const requiredShims = $derived((app.boot?.shims ?? []).filter((s) => s.tool && (perTool?.[s.tool]?.versions.length ?? 0) > 0));
  const missingShims = $derived(requiredShims.filter((s) => !s.exists));
  const brokenRecords = $derived(
    Object.entries(perTool ?? {}).flatMap(([tool, page]) =>
      page.versions.filter((v) => !v.usable).map((v) => ({ tool: tool as ToolId, version: v.version })),
    ),
  );
  const hooksToEnable = $derived(app.hooks.filter((h) => h.detected && !h.installed));
  const conflictCount = $derived(app.scan?.conflicts.length ?? cachedConflicts);
  const sep = $derived(t("home.listSep"));

  const checks = $derived(stage === "done" ? checksList() : []);

  function checksList(): Check[] {
    const out: Check[] = [];
    const root = app.boot?.layout?.root ?? "";
    if (root && /^[cC]:/.test(root)) {
      out.push({
        id: "root",
        title: t("home.check.rootTitle"),
        tone: "warn",
        detail: t("home.check.rootDetail", { dir: root }),
      });
    } else {
      out.push({
        id: "root-ok",
        title: t("home.check.rootOkTitle"),
        tone: "ok",
        detail: root ? t("home.check.rootOkDetail", { dir: root }) : t("home.check.rootUnsetDetail"),
      });
    }

    if (!activePath) {
      out.push({
        id: "path-read",
        title: t("home.check.readFailTitle"),
        tone: "warn",
        detail: t("home.check.readFailDetail"),
      });
    } else if (!activePath.installed) {
      out.push({
        id: "path",
        title: t("home.check.pathTitle"),
        tone: "bad",
        detail: t("home.check.pathDetail", { scope: scope === "system" ? t("home.scopeWhole") : t("home.scopeUser") }),
        fixLabel: t("home.check.pathFix"),
        fix: async () => { if (!await app.ensureForwarding()) throw new Error(t("home.configureHint")); await api.pathApply(scope); },
      });
    } else if (userPathOnWindows && app.settings?.shimPriority && activePath.scopePosition === 0 && !activePath.isFirst) {
      out.push({
        id: "system-order",
        title: t("home.check.systemOrderTitle"),
        tone: "warn",
        detail: t("home.check.systemOrderDetail", { pos: (activePath.position ?? 0) + 1 }),
        actionLabel: t("home.check.systemOrderAction"),
        action: async () => {
          app.setView("env");
          await tick();
          document.getElementById("terminal-integration")?.scrollIntoView({ block: "start" });
        },
      });
    } else if (app.settings?.shimPriority && !activePath.isFirst) {
      out.push({
        id: "order",
        title: t("home.check.orderTitle"),
        tone: "warn",
        detail: userPathOnWindows
          ? t("home.check.userOrderDetail", { pos: (activePath.scopePosition ?? 0) + 1, totalPos: (activePath.position ?? 0) + 1 })
          : t("home.check.orderDetail", { pos: (activePath.position ?? 0) + 1 }),
        fixLabel: t(userPathOnWindows ? "home.check.userOrderFix" : "home.check.orderFix"),
        fix: async () => {
          const updated = await api.pathReorder(scope);
          app.paths = await api.pathStatus();
          if (!(userPathOnWindows ? updated.scopePosition === 0 : updated.isFirst)) {
            throw new Error(t("home.check.orderFailed"));
          }
          app.toast(t(userPathOnWindows ? "home.check.userOrderDone" : "home.check.orderDone"), "ok");
        },
      });
    } else {
      out.push({
        id: "path-ok",
        title: t("home.check.pathOkTitle"),
        tone: "ok",
        detail: t("home.check.pathOkDetail", {
          where: scope === "system" ? t("home.pathOfSystem") : t("home.pathOfUser"),
          first: activePath.isFirst ? t("home.firstBonus") : "",
        }),
      });
    }

    if (otherShimDirs.length) {
      out.push({
        id: "other-shims",
        title: t("env.otherShimTitle"),
        tone: "warn",
        detail: otherShimDirs.join("\n"),
      });
    }

    if ((app.boot?.shims.length ?? 0) === 0) {
      out.push({
        id: "shim-none",
        title: t("home.check.shimNoneTitle"),
        tone: "bad",
        detail: t("home.check.shimNoneDetail"),
        fixLabel: t("home.check.shimNoneFix"),
        fix: async () => { const shims = await api.shimSync(); if (app.boot) app.boot.shims = shims; },
      });
    } else if (missingShims.length) {
      out.push({
        id: "shim",
        title: t("home.check.shimMissingTitle", { n: missingShims.length }),
        tone: "warn",
        detail: t("home.check.shimMissingDetail", { names: missingShims.map((s) => s.name).join(sep) }),
        fixLabel: t("env.shimSync"),
        fix: async () => { const shims = await api.shimSync(); if (app.boot) app.boot.shims = shims; },
      });
    } else {
      out.push({
        id: "shim-ok",
        title: t("home.check.shimOkTitle", { n: requiredShims.length }),
        tone: "ok",
        detail: t("home.check.shimOkDetail"),
      });
    }

    if (hooksToEnable.length) {
      out.push({
        id: "hook",
        title: t("home.check.hookTitle"),
        tone: "warn",
        detail: t("home.check.hookDetail", { names: hooksToEnable.map((h) => h.label).join(sep) }),
        fixLabel: t("home.check.hookFix"),
        fix: async () => {
          if (!await app.ensureForwarding()) throw new Error(t("home.configureHint"));
          for (const h of hooksToEnable) await api.hookSet(h.shell, true);
        },
      });
    } else if (app.hooks.some((h) => h.installed)) {
      out.push({
        id: "hook-ok",
        title: t("home.check.hookOkTitle"),
        tone: "ok",
        detail: t("home.check.hookOkDetail", { names: app.hooks.filter((h) => h.installed).map((h) => h.label).join(sep) }),
      });
    } else {
      out.push({
        id: "hook-none",
        title: t("home.check.hookNoneTitle"),
        tone: "ok",
        detail: t("home.check.hookNoneDetail"),
      });
    }

    if (brokenRecords.length) {
      out.push({
        id: "broken",
        title: t("home.check.brokenTitle", { n: brokenRecords.length }),
        tone: "bad",
        detail: t("home.check.brokenDetail", {
          names: brokenRecords.map((b) => `${TOOL_LABEL[b.tool]} ${b.version}`).join(sep),
        }),
        fixLabel: t("home.check.brokenFix"),

      });
    }

    if (conflictCount) {
      out.push({
        id: "conflict",
        title: t("home.check.conflictTitle", { n: conflictCount }),
        tone: "warn",
        detail: t("home.check.conflictDetail"),
      });
    } else {
      out.push({
        id: "conflict-ok",
        title: t("home.check.conflictOkTitle"),
        tone: "ok",
        detail: t("home.check.conflictOkDetail"),
      });
    }

    return out;
  }

  const fixable = $derived(checks.filter((c) => c.fix));
  const problems = $derived(checks.filter((c) => c.tone !== "ok"));
  const passed = $derived(checks.filter((c) => c.tone === "ok"));

  const timeText = $derived(checkedAt ? new Date(checkedAt).toLocaleString() : "");
  async function optimize(): Promise<void> {
    if (!fixable.length) {
      app.toast(t("home.optimizeAllDone"), "ok");
      return;
    }
    optimizing = true;
    try {
      if (!await app.ensureForwarding()) { optimizing = false; return; }
    } catch (e) { optimizing = false; app.fail(e); return; }
    const done: string[] = [];
    const failed: string[] = [];
    for (const c of fixable) {
      try {
        await c.fix?.();
        done.push(c.fixLabel ?? c.title);
      } catch (e) {
        failed.push(c.title);
        app.fail(e, t("home.stepFailed", { title: c.title }));
      }
    }
    optimizing = false;
    await startCheck();
    if (failed.length) {
      app.toast(t("home.optimizePartial", { n: done.length, m: failed.length }), "warn", 8000);
    } else {
      app.toast(t("home.optimizeDone", { n: done.length, names: done.join(sep) }), "ok", 8000);
    }
  }
</script>

<svelte:document bind:visibilityState={visibility} />

<div class="home-view flex h-full flex-col overflow-y-auto" class:prism-paused={visibility === "hidden" || app.settingsOpen || !!app.danger}>
  <div class="home-content">
    <section class="welcome-banner" aria-labelledby="home-title">
      <div class="aurora prism-loop" aria-hidden="true"></div>
      <div class="welcome-copy">
        <p class="hero-meta">{t("home.workspaceTitle")} <span class="mono">v{app.boot?.version}</span></p>
        <h1 id="home-title" class="hero-title">EnvSwitch</h1>
        <RepoActions hero />
      </div>
      <PrismScene />
    </section>
    <div class="workspace-deck">
      <section class="scan-card prism-panel overflow-hidden" aria-label={t("home.scanTitle")}>
        <div class="scan-heading">
          <span class="prism-icon"><ShieldCheck class="size-5" strokeWidth={1.6} /></span>
          <div class="min-w-0 flex-1">
            <h2 class="font-semibold">{t("home.scanTitle")}</h2>
            <p class="mt-1 text-xs text-muted-foreground">{stage === "done" ? t("home.checkedAt", { time: timeText }) : t("home.detectDesc")}</p>
          </div>
        </div>
        <div class="scan-actions">
          <Button variant="default" disabled={checking || optimizing} onclick={() => void startCheck()}>
            {#if checking}<RefreshCw class="size-3.5 animate-spin" />{:else}<Radar class="size-3.5" />{/if}
            {checking ? t("home.scanning") : stage === "done" ? t("home.recheck") : t("home.detectBtn")}
          </Button>
          <Button variant="outline" disabled={optimizing || checking || stage !== "done" || !fixable.length} title={stage !== "done" ? t("home.configureHint") : undefined} onclick={() => void optimize()}><Wand class="size-4" />{optimizing ? t("home.optimizing") : t("home.configure")}</Button>
          {#if stage === "done"}
            <span class="text-xs {problems.length ? 'text-warning' : 'text-success'}">{problems.length ? t("home.todoPanel", { n: problems.length }) : t("home.healthy")}</span>
          {/if}
        </div>
        {#if checking}
          <div class="border-t border-border px-5 py-4">
            <div class="h-1 overflow-hidden rounded-full bg-muted" role="progressbar" aria-label={t("home.scanning")} aria-valuemin={0} aria-valuemax={100} aria-valuenow={progress}>
              <span class="block h-full bg-primary transition-[width] duration-150" style="width:{progress}%"></span>
            </div>
            <p class="mt-2 flex justify-between text-xs text-muted-foreground"><span>{phase}</span><span class="mono">{progress}%</span></p>
          </div>
        {:else if stage === "done"}
          {#if problems.length}
            <ul class="divide-y divide-border border-t border-border">
              {#each problems as c (c.id)}
                <li class="flex flex-wrap items-center gap-3 px-5 py-3.5">
                  <span class="size-1.5 shrink-0 rounded-full {c.tone === 'bad' ? 'bg-destructive' : 'bg-warning'}"></span>
                  <div class="min-w-0 flex-1"><p class="text-sm">{c.title}</p><p class="mt-1 break-all whitespace-pre-line text-xs leading-relaxed text-muted-foreground">{c.detail}</p></div>
                  {#if c.fix}<Button size="sm" variant="outline" disabled={optimizing} onclick={async () => { try { await c.fix?.(); await startCheck(); } catch (e) { app.fail(e); } }}>{c.fixLabel ?? t("home.fixThis")}</Button>{:else if c.action}<Button size="sm" variant="outline" onclick={c.action}>{c.actionLabel}</Button>{/if}
                </li>
              {/each}
            </ul>
          {/if}
          {#if passed.length}
            <details class="border-t border-border px-5 py-3">
              <summary class="cursor-pointer text-xs text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring">{t("home.donePanel", { n: passed.length })}</summary>
              <ul class="mt-3 space-y-3">
                {#each passed as c (c.id)}
                  <li class="flex items-start gap-2.5"><CircleCheck class="mt-0.5 size-3.5 shrink-0 text-success" /><div><p class="text-xs">{c.title}</p><p class="mt-1 text-xs text-muted-foreground">{c.detail}</p></div></li>
                {/each}
              </ul>
            </details>
          {/if}
        {/if}
      </section>
      <div class="quick-grid prism-panel" aria-label={t("nav.workspace")}>
        <button type="button" class="quick-card" onclick={() => app.setView("project")}>
          <span class="prism-icon"><FolderTree size={18} strokeWidth={1.6} /></span>
          <span class="min-w-0 flex-1">
            <strong>{t("home.projectQuickTitle")}</strong>
            <small>{t("home.projectQuickHint")}</small>
          </span>
          <ArrowUpRight size={15} />
        </button>
        <button type="button" class="quick-card" onclick={() => app.setView("env")}>
          <span class="prism-icon"><Terminal size={18} strokeWidth={1.6} /></span>
          <span class="min-w-0 flex-1">
            <strong>{t("home.terminalQuickTitle")}</strong>
            <small>{t(activePath?.installed ? "home.pathReady" : "home.pathPending")}</small>
          </span>
          <ArrowUpRight size={15} />
        </button>
      </div>
    </div>
    {#if app.boot?.platform === "windows"}<AppCompatibility compact />{/if}
    <ExternalRuntimes />
    <div class="workspace-location">
      <HardDrive size={14} />
      <span>{t("nav.dataDir")}</span>
      <button type="button" class="mono" title={app.boot?.layout?.root} onclick={() => void app.revealPath(app.boot?.layout?.root ?? null)}>{app.boot?.layout?.root}</button>
    </div>
  </div>
</div>

<style>
  .home-content {
    width: 100%;
    max-width: 1220px;
    margin: 0 auto;
    padding: 22px clamp(18px, 3.4cqw, 42px) 24px;
    display: grid;
    gap: 16px;
  }
  .welcome-banner {
    position: relative;
    isolation: isolate;
    display: grid;
    grid-template-columns: minmax(0, 1.45fr) minmax(200px, 1fr);
    min-height: 292px;
    overflow: hidden;
    border: 1px solid #8da9f152;
    border-radius: 17px;
    background: linear-gradient(110deg, #101521 12%, #141a31 58%, #102648);
    box-shadow: inset 0 1px #e2eaff1e, 0 13px 36px #060b2d38;
  }
  .welcome-banner::after {
    position: absolute;
    z-index: -1;
    inset: 0;
    content: "";
    pointer-events: none;
    background: radial-gradient(circle, #c5dcff85 .7px, transparent 1px) 0 0 / 7px 7px;
    mask-image: radial-gradient(ellipse at 75% 105%, black, transparent 65%);
    opacity: .58;
  }
  .aurora {
    position: absolute;
    z-index: -2;
    inset: -16% -14% -25%;
    pointer-events: none;
    background:
      radial-gradient(ellipse 33% 14% at 73% 73%, #bcafffe0, transparent),
      radial-gradient(ellipse 40% 22% at 66% 82%, #59c7ffe0, transparent),
      radial-gradient(ellipse 48% 35% at 79% 82%, #664cffb0, transparent),
      radial-gradient(ellipse 16% 42% at 87% 39%, #559fff71, transparent);
    transform: translate(-1%, 4%) rotate(-10deg) scale(1.02);
    animation: aurora 8s ease-in-out infinite alternate;
    animation-play-state: var(--prism-play-state, running);
  }
  .welcome-copy {
    min-width: 0;
    align-self: center;
    padding: 24px 6px 24px clamp(24px, 5cqw, 55px);
    --foreground: #f3f5ff;
    --muted-foreground: #bac6e0;
    --border: #63759e73;
    --input: #7188b3a1;
    --surface: #15213b;
    --surface-top: #242e4a;
    --card: #141e34;
    --accent: #27375b;
    --accent-foreground: #e0e9ff;
    --primary: #bcd5ff;
    --primary-foreground: #091629;
    --ring: #b4cbff;
    --warning: #ffe0a5;
    --destructive: #ffb1c3;
    color: var(--foreground);
  }
  .hero-meta {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 9px;
    color: #c3cfeb;
    font-size: 12px;
    font-weight: 550;
  }
  .hero-meta .mono {
    border-left: 1px solid #8ca3cf68;
    padding-left: 9px;
    color: #acbde0;
    font-size: 11px;
  }
  .hero-title {
    margin: 4px 0 9px;
    color: #f3f6ff;
    font-size: clamp(38px, 7.1cqw, 76px);
    font-weight: 700;
    line-height: 1.02;
    letter-spacing: -.068em;
    text-shadow: 0 6px 32px #8db5ff50;
  }
  @keyframes aurora {
    to { transform: translate(2%, -6%) rotate(9deg) scale(1.13); }
  }

  .workspace-deck {
    display: grid;
    grid-template-columns: minmax(0, 1.85fr) minmax(0, 1fr);
    align-items: stretch;
    gap: 16px;
  }
  .scan-card {
    border-top-color: color-mix(in srgb, var(--primary) 48%, var(--border));
  }
  .scan-heading, .scan-actions {
    display: flex;
    align-items: center;
    gap: 12px;
    padding-inline: 18px;
  }
  .scan-heading { padding-block: 16px 10px; }
  .scan-actions { flex-wrap: wrap; gap: 8px; padding-block: 0 14px; }
  .scan-card :global(.ui-button) {
    min-height: 36px;
  }
  .quick-grid {
    display: grid;
    align-content: start;
    padding: 4px;
  }
  .quick-card {
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 0;
    padding: 10px 12px;
    border-radius: 8px;
    text-align: left;
    transition: background .2s, color .2s;
  }
  .quick-card:hover {
    background: var(--accent);
    color: var(--accent-foreground);
  }
  .quick-card + .quick-card {
    border-top: 1px solid var(--border);
  }
  .quick-card strong {
    display: block;
    font-size: 13px;
    font-weight: 600;
  }
  .quick-card small {
    display: block;
    margin-top: 2px;
    color: var(--muted-foreground);
    font-size: 12px;
  }
  .quick-card > :global(svg) {
    flex-shrink: 0;
    color: var(--muted-foreground);
    transition: transform .23s cubic-bezier(.18, .9, .34, 1.15), color .23s;
  }
  .quick-card:hover > :global(svg),
  .quick-card:focus-visible > :global(svg) {
    transform: translate(2px, -2px);
    color: var(--primary);
  }
  .workspace-location {
    display: flex;
    gap: 8px;
    align-items: center;
    min-width: 0;
    padding: 4px 0;
    color: var(--muted-foreground);
    font-size: 11px;
  }
  .workspace-location > :global(svg), .workspace-location > span {
    flex-shrink: 0;
  }
  .workspace-location button {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    text-align: left;
  }
  .workspace-location button:hover {
    color: var(--primary);
    text-decoration: underline;
  }
  @container (max-width: 735px) {
    .workspace-deck { grid-template-columns: minmax(0, 1.7fr) minmax(0, 1fr); gap: 10px; }
    .quick-card { gap: 8px; padding-inline: 8px; }
  }
  @container (max-width: 585px) {
    .welcome-banner { grid-template-columns: minmax(0, 1fr); }
    .welcome-copy { padding: 22px 20px 10px; }
    .workspace-deck { grid-template-columns: minmax(0, 1fr); }
  }
</style>
