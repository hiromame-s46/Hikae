<script lang="ts">
  import { onMount } from "svelte";
  import type { Settings } from "../lib/types";
  import Icon from "../panel/Icon.svelte";
  import Scene from "./Scene.svelte";
  import { duration, frame, guides, poster, type Guide } from "./guide";

  let { kind, settings, direct = settings.holdToPaste, copy = !settings.autoPaste }: {
    kind: Guide;
    settings: Settings;
    direct?: boolean;
    copy?: boolean;
  } = $props();

  let host = $state<HTMLElement>();
  let width = $state(540);
  let time = $state(poster);
  let playing = $state(false);
  let inView = $state(false);
  let visible = $state(true);
  const f = $derived(frame(kind, time, settings.shortcut, direct, copy));
  const title = $derived(guides.find((g) => g.id === kind)!.label);

  function play() {
    if (time >= 1) time = 0;
    playing = !playing;
  }

  function seek(value: number) {
    playing = false;
    time = value / 1000;
  }

  onMount(() => {
    const reduce = matchMedia("(prefers-reduced-motion: reduce)");
    const setMotion = () => {
      playing = !reduce.matches;
      time = reduce.matches ? poster : 0;
    };
    setMotion();
    const setVisibility = () => visible = !document.hidden;
    setVisibility();
    const io = new IntersectionObserver(([entry]) => inView = entry.isIntersecting);
    io.observe(host!);
    document.addEventListener("visibilitychange", setVisibility);
    reduce.addEventListener("change", setMotion);
    return () => {
      document.removeEventListener("visibilitychange", setVisibility);
      reduce.removeEventListener("change", setMotion);
      io.disconnect();
    };
  });

  // 1 回で止める。非表示中は再生位置を保ったままフレームの生成も停止。
  $effect(() => {
    if (!playing || !inView || !visible) return;
    let last = 0;
    let handle = requestAnimationFrame(advance);
    function advance(now: number) {
      if (!last) last = now;
      if (now - last >= 1000 / 36) {
        time = Math.min(1, time + Math.min(100, now - last) / duration);
        last = now;
      }
      if (time < 1) handle = requestAnimationFrame(advance);
      else playing = false;
    }
    return () => cancelAnimationFrame(handle);
  });
</script>

<section class="player" aria-label="{title}の操作デモ" bind:this={host} bind:clientWidth={width}>
  <div class="stage" style:height="{width * 248 / 540}px">
    <div class="scale" style:transform="scale({width / 540})">
      <Scene {f} t={time} {copy} separator={settings.separator} />
    </div>
  </div>
  <div class="controls">
    <button onclick={play} aria-label={playing ? "一時停止" : time === 1 ? "もう一度再生" : "再生"}>
      <Icon name={playing ? "pause" : time === 1 ? "replay" : "play"} size={14} />
    </button>
    <span class="caption">{f.caption}</span>
    <input
      aria-label="デモの再生位置"
      aria-valuetext={f.caption}
      type="range" min="0" max="1000" step="1"
      value={Math.round(time * 1000)}
      oninput={(e) => seek(e.currentTarget.valueAsNumber)}
      style:--position="{time * 100}%"
    />
    <span class="clock">0:0{Math.floor(time * duration / 1000)}</span>
  </div>
</section>

<style>
  .player {
    width: 100%;
    border-radius: 16px;
    overflow: hidden;
    flex: none;
    background: var(--paper);
    box-shadow: 0 0 0 .75px var(--rule), 0 5px 14px -6px #1c2a4a21;
  }
  .stage { position: relative; overflow: hidden; }
  .scale { position: absolute; top: 0; left: 0; width: 540px; height: 248px; transform-origin: 0 0; }
  .controls {
    display: flex;
    padding: 0 14px 0 10px;
    height: 41px;
    align-items: center;
    gap: 9px;
  }
  button {
    flex: none;
    display: grid;
    place-items: center;
    border: none;
    background: var(--carbon-soft);
    color: var(--carbon);
    width: 25px;
    height: 25px;
    border-radius: 50%;
    cursor: pointer;
    padding: 0;
  }
  button:hover { background: var(--action); color: #fff; }
  .caption { font-size: var(--t-s); font-weight: 550; white-space: nowrap; }
  .clock { font-size: var(--t-xs); color: var(--pencil); font-variant-numeric: tabular-nums; }
  input {
    flex: 1;
    min-width: 32px;
    max-width: 42%;
    margin: 0 0 0 auto;
    appearance: none;
    cursor: pointer;
    height: 24px;
    outline-offset: -1px;
    background: transparent;
  }
  input::-webkit-slider-runnable-track {
    height: 3px;
    border-radius: 4px;
    background: linear-gradient(to right, var(--carbon) var(--position), var(--rule) var(--position));
  }
  input::-webkit-slider-thumb {
    appearance: none;
    width: 9px;
    height: 9px;
    margin-top: -3px;
    border-radius: 50%;
    background: var(--carbon);
  }
  @media (max-width: 510px) {
    .clock { display: none; }
    .controls { gap: 7px; }
    .caption { font-size: 11px; }
  }
</style>
