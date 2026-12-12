<script lang="ts">
  import { ArrowUpRight } from "@lucide/svelte";
  import { t } from "$lib/i18n/store.svelte";
  import { app } from "$lib/state.svelte";
  import { SITE_URL } from "$lib/utils";
</script>

<div class="prism-scene">
  <div class="orbit prism-loop" aria-hidden="true"></div>
  <button type="button" class="prism-link" aria-label={t("window.website")} title={t("window.website")} onclick={() => void app.openLink(SITE_URL)}>
    <span class="prism-float prism-loop">
      <span class="prism-plate">
        <span class="prism-reflection prism-loop"></span>
      </span>
      <img src="/logo.svg" alt="" />
    </span>
    <ArrowUpRight class="prism-link-icon" size={15} aria-hidden="true" />
  </button>
</div>

<style>
  .prism-scene {
    position: relative;
    display: grid;
    place-items: center;
    align-self: stretch;
    min-width: 0;
    min-height: 230px;
    isolation: isolate;
  }
  .orbit {
    position: absolute;
    inset: 50% auto auto 50%;
    width: clamp(220px, 32cqw, 350px);
    aspect-ratio: 1;
    border-radius: 50%;
    background: conic-gradient(from 20deg, transparent 4%, #69d9ffdc 21%, transparent 35%, transparent 51%, #b5a0ffe5 73%, transparent 90%);
    mask-image: radial-gradient(closest-side, transparent 72%, black 73% 74%, transparent 75% 85%, black 86% 87%, transparent 88% 96%, black 97% 98%, transparent 99%);
    transform: translate(-50%, -50%);
    animation: orbit 21s linear infinite;
    animation-play-state: var(--prism-play-state, running);
    pointer-events: none;
  }
  .prism-link {
    position: relative;
    display: grid;
    width: clamp(150px, 25cqw, 235px);
    aspect-ratio: 1;
    place-items: center;
    border-radius: 22px;
  }
  .prism-link:focus-visible {
    outline: 2px solid #d1d7ff;
    outline-offset: 4px;
  }
  .prism-float {
    position: relative;
    display: grid;
    width: 74%;
    aspect-ratio: 1;
    place-items: center;
    transform: translateY(-7px);
    animation: float 5.6s ease-in-out infinite alternate;
    animation-play-state: var(--prism-play-state, running);
  }
  .prism-plate {
    position: absolute;
    inset: 0;
    overflow: hidden;
    border: 1px solid #d6ebffb3;
    border-right-color: #b5a5ff93;
    border-bottom-color: #82acff60;
    border-radius: 20%;
    background:
      linear-gradient(142deg, #e2f2ff47, #bed4ff14 43%, #6b7fd54a 44%, #0c1037cf 100%);
    box-shadow:
      inset 0 1px 1px #fff9, inset 0 -2px 18px #a493ff50,
      0 12px 34px #030612a8, 0 0 45px #71abfd46;
    transform: rotate(29deg) skew(-8deg, -8deg);
    transition: transform .48s cubic-bezier(.18, .9, .34, 1.16);
  }
  .prism-link:hover .prism-plate,
  .prism-link:focus-visible .prism-plate {
    transform: rotate(19deg) skew(-6deg, -6deg) scale(1.07);
  }
  .prism-reflection {
    position: absolute;
    inset: -30%;
    background: linear-gradient(120deg, transparent 42%, #cff7ff35 48%, #e5f2ff90 51%, #bba8ff43 56%, transparent 63%);
    transform: translateX(-52%);
    animation: reflect 4.8s cubic-bezier(.35, .1, .5, 1) infinite;
    animation-play-state: var(--prism-play-state, running);
  }
  .prism-float img {
    position: relative;
    width: 79%;
    filter: brightness(0) invert(.96) drop-shadow(0 4px 12px #07122c9e);
  }
  .prism-link :global(.prism-link-icon) {
    position: absolute;
    right: 4%;
    bottom: 7%;
    color: #d2dbfa;
    opacity: .65;
    transform: translate(-2px, 2px);
    transition: transform .2s, opacity .2s;
  }
  .prism-link:hover :global(.prism-link-icon),
  .prism-link:focus-visible :global(.prism-link-icon) {
    opacity: 1;
    transform: translate(1px, -1px);
  }
  @keyframes orbit {
    to { transform: translate(-50%, -50%) rotate(1turn); }
  }
  @keyframes float {
    to { transform: translateY(8px) rotate(-4deg); }
  }
  @keyframes reflect {
    72%, 100% { transform: translateX(53%); }
  }
  @container (max-width: 585px) {
    .prism-scene { min-height: 160px; }
    .orbit { width: 205px; }
  }
</style>
