<script lang="ts">
  import { onMount } from "svelte";
  import { Download, RefreshCw, Star } from "@lucide/svelte";
  import Button from "$lib/components/Button.svelte";
  import GitHubMark from "$lib/components/GitHubMark.svelte";
  import Modal from "$lib/components/Modal.svelte";
  import { api, messageOf } from "$lib/ipc";
  import { t, type MsgKey } from "$lib/i18n/store.svelte";
  import { app } from "$lib/state.svelte";
  import { REPO_URL } from "$lib/utils";
  import type { UpdateInfo } from "$lib/types";

  let { hero = false }: { hero?: boolean } = $props();

  let info = $state<UpdateInfo | null>(null);
  let stars = $state<number | null>(null);
  let busy = $state(false);
  let failed = $state("");
  let showNotes = $state(false);
  let copy = $state(Math.floor(Math.random() * 3));
  const messages: [MsgKey, MsgKey][] = [
    ["repo.starTitle", "repo.starHint"],
    ["repo.starTitle2", "repo.starHint2"],
    ["repo.starTitle3", "repo.starHint3"],
  ];

  async function check(manual = true): Promise<void> {
    if (busy) return;
    busy = true;
    failed = "";
    try { info = await api.checkUpdate(); }
    catch (e) { if (manual) failed = messageOf(e); }
    finally { busy = false; }
  }

  onMount(() => {
    let disposed = false;
    void check(false);
    void api.repoStars().then((count) => { if (!disposed) stars = count; }).catch(() => {});
    const timer = window.setInterval(() => {
      if (!document.hidden && !app.settingsOpen && !app.danger && !window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
        copy = (copy + 1 + Math.floor(Math.random() * 2)) % messages.length;
      }
    }, 9000);
    return () => { disposed = true; window.clearInterval(timer); };
  });

  const release = $derived(info?.hasUpdate ? info : null);
  const status = $derived(busy ? t("repo.checking") : failed ? t("repo.failed", { reason: failed }) : info
    ? info.hasUpdate ? t("repo.found", { latest: info.latest, current: info.current }) : t("repo.latest", { current: info.current }) : "");
</script>

<div class="repo-card" class:hero>
  <div class="min-w-0 flex-1">
    {#key copy}
      <div class="star-copy">
        <p class="star-title">{t(messages[copy][0])}</p>
        <p class="mt-1 text-xs leading-relaxed text-muted-foreground">{t(messages[copy][1])}</p>
      </div>
    {/key}
    {#if status}
      <p class="mt-1 max-w-xl break-words text-xs {failed ? 'text-destructive' : release ? 'text-warning' : 'text-muted-foreground'}">{status}</p>
    {/if}
  </div>
  <div class="flex flex-wrap items-center gap-2">
    <Button size="sm" variant="outline" class="star-button" onclick={() => void app.openLink(REPO_URL)}>
      <GitHubMark class="size-3.5" />
      {t("repo.starCta")}
      <span class="star-spark prism-loop inline-flex"><Star class="size-3.5 text-muted-foreground" /></span>
      {#if stars !== null}<span class="mono border-l border-border pl-2 tabular-nums">{stars.toLocaleString()}</span>{/if}
    </Button>
    <Button size="sm" variant="outline" disabled={busy} onclick={() => void check()}>
      <RefreshCw class="size-3.5 {busy ? 'animate-spin' : ''}" />{t("repo.checkUpdate")}
    </Button>
    {#if release}
      <button type="button" class="text-xs text-primary underline-offset-4 hover:underline" onclick={() => showNotes = true}>{t("repo.changelog")} · {release.latest}</button>
      <Button size="sm" onclick={() => void app.openLink(release.url)}><Download class="size-3.5" />{t("repo.updateTo", { latest: release.latest })}</Button>
    {/if}
  </div>
</div>

{#if showNotes && release}
  <Modal title={`${t("repo.changelog")} · ${release.latest}`} onclose={() => showNotes = false}>
    <p class="whitespace-pre-wrap break-words text-sm">{release.notes || release.title}</p>
    {#snippet footer()}<Button size="sm" onclick={() => void app.openLink(release.url)}>{t("repo.updateTo", { latest: release.latest })}</Button>{/snippet}
  </Modal>
{/if}

<style>
  .repo-card {
    display: grid;
    gap: 12px;
  }
  .star-copy {
    animation: copy-enter .35s cubic-bezier(.2, .8, .2, 1);
  }
  .star-title {
    font-size: clamp(21px, 3.1cqw, 34px);
    font-weight: 650;
    line-height: 1.32;
    letter-spacing: -.035em;
    text-wrap: balance;
  }
  .repo-card :global(.star-button) {
    position: relative;
    overflow: hidden;
    min-height: 34px;
    border-color: color-mix(in srgb, var(--primary) 35%, var(--border));
    background: linear-gradient(130deg, var(--accent), var(--card));
    color: var(--accent-foreground);
  }
  .repo-card :global(.star-button)::after {
    content: "";
    position: absolute;
    inset: -50% auto -50% -80%;
    width: 35%;
    pointer-events: none;
    background: linear-gradient(90deg, transparent, #ffffff40, transparent);
    transform: translateX(0) skewX(-20deg);
    animation: star-sheen 1.1s ease-out .4s both;
  }
  .repo-card :global(.star-button:hover) {
    border-color: var(--ring);
  }
  .hero .star-copy {
    min-height: 43px;
  }
  .hero .star-title {
    font-size: clamp(15px, 2cqw, 20px);
    line-height: 1.35;
    letter-spacing: -.015em;
  }
  .hero :global(.star-button) {
    background: linear-gradient(115deg, #e8f2ff, #c1bcfa);
    color: #131b35;
    border-color: #e4eaffc9;
    box-shadow: 0 4px 19px #9bb4ff44, inset 0 1px 0 #fff;
  }
  .hero :global(.star-button)::after {
    animation: star-glint 6s ease-in-out infinite;
    animation-play-state: var(--prism-play-state, running);
  }
  .hero .star-spark {
    animation: star-lift 6s ease-in-out infinite;
    animation-play-state: var(--prism-play-state, running);
  }
  .hero .star-spark :global(svg) {
    color: #65461a;
    fill: #d7ad54aa;
  }
  .star-spark :global(svg) {
    color: var(--warning);
    fill: color-mix(in srgb, var(--warning) 20%, transparent);
  }
  @keyframes star-sheen {
    to { transform: translateX(655%) skewX(-20deg); }
  }
  @keyframes star-glint {
    0%, 67% { transform: translateX(0) skewX(-20deg); }
    88%, 100% { transform: translateX(655%) skewX(-20deg); }
  }
  @keyframes star-lift {
    0%, 70%, 96%, 100% { transform: translateY(0); }
    81% { transform: translateY(-3px) rotate(-15deg) scale(1.09); }
  }
  @keyframes copy-enter {
    from { opacity: .45; transform: translateY(4px); }
    to { opacity: 1; transform: translateY(0); }
  }
  @media (prefers-reduced-motion: reduce) {
    .star-copy, .repo-card :global(.star-button)::after { animation: none; }
  }
</style>
