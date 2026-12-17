<script lang="ts">
  import Icon from "../panel/Icon.svelte";
  import { separators } from "../panel/selection";
  import type { Separator } from "../lib/types";
  import Brand from "./Brand.svelte";
  import InlandSea from "./InlandSea.svelte";
  import { ease, itinerary, type frame } from "./guide";

  let { f, t, copy, separator }: { f: ReturnType<typeof frame>; t: number; copy: boolean; separator: Separator } = $props();
  const opening = $derived(ease(t, f.direct ? .127 : .095, f.direct ? .177 : .145));
  const closing = $derived(ease(t, .71, .75));
  const show = $derived(opening - closing);
  const result = $derived(ease(t, .744, .79));
  const slide = $derived(ease(t, .323, .365) + ease(t, .493, .535));
  const entry = $derived(itinerary[f.selected]);
  const count = $derived(f.batch ? f.selected + 1 : 1);
  const many = $derived(count > 1);
  const joined = $derived(itinerary.slice(f.batch ? 0 : 2, 3).map((x) => x.time + "  " + x.name).join(separators[separator].value));
  const cardTop = $derived(many ? 38 - (count - 2) * 13 : 48 + slide * 27);
</script>

<div class="scene" aria-hidden="true">
  <InlandSea t={t * 7.2} />
  <div class="note" style:transform="translateX({show * 24}px) scale({1 - .07 * show})" style:opacity={1 - show}>
    <div class="note-title">
      {#if copy && result > 0}
        <Brand size={22} />クリップボード
      {:else}
        <svg width="22" height="22" viewBox="0 0 24 24" fill="none">
          <rect x="4.5" y="2.5" width="16" height="19" rx="3" fill="#f8b055"/>
          <rect x="4.5" y="7.5" width="16" height="14" rx="2" fill="#ffda86"/>
          <path d="M8.5 12h8m-8 4h5" stroke="#b67e36" stroke-width="1.4" stroke-linecap="round"/>
          <path d="M3 8h3m-3 5h3m-3 5h3" stroke="#bc8952" stroke-width="1.35" stroke-linecap="round"/>
        </svg>
        尾道の日帰り旅
      {/if}
      <span class="note-dots"><Icon name="more" size={17} /></span>
    </div>
    <div class="paper">
      {#if result > 0}
        <span class="written" style:opacity={result}>{joined}</span><i></i>
      {:else}
        <i></i><span class="ghost">行きたい場所をメモ</span>
      {/if}
    </div>
  </div>

  {#if show > 0}
    <div class="window" style:opacity={show} style:transform="scale({.94 + show * .06})">
      <div class="mini">
        <div class="search">
          <div class="well"><Icon name="search" size={13} />検索</div>
          <span class:on={many}><Icon name="stack" size={13} /></span>
          <span><Icon name="gear" size={13} /></span>
        </div>
        <div class="tabs">
          <b>すべて</b>
          <Icon name="pin" size={12} />
          <Icon name="image" size={12} />
          <Icon name="url" size={12} />
          <Icon name="color" size={12} />
          <span></span><em></em>旅
        </div>
        <div class="records">
          <span class="highlight" style:top="{many ? 0 : slide * 27}px" style:height="{many ? (slide + 1) * 27 : 27}px"></span>
          {#each itinerary as item, i}
            <div class="record" class:chosen={many ? i < count : i === f.selected}>
              {#if many}
                <span class="index" class:active={i < count}>{i < count ? i + 1 : ""}</span>
              {:else}
                <span class="source" style:background={item.color}><Icon name={item.icon} size={12} /></span>
              {/if}
              <span class="time">{item.time}</span>
              <span>{item.name}</span>
              <small>{item.age}</small>
            </div>
          {/each}
        </div>
      </div>
      <div class="preview" class:many style:top="{cardTop}px">
        <span class="tip" style:top="{72 + slide * 27 - cardTop - 6}px"></span>
        {#if many}
          <div class="preview-title">貼り付ける順番 <span>逆順</span></div>
          {#each itinerary.slice(0, count) as item, i}
            <div class="item"><b>{i + 1}</b>{item.time}　{item.name}</div>
          {/each}
          <div class="summary">
            <span>区切り</span>
            <b>{separators[separator].label}</b>
            <span class="finish">{count} 件を{copy ? "コピー" : "貼り付け"}</span>
          </div>
        {:else}
          <div class="excerpt">{entry.time}　{entry.name}</div>
          <div class="meta"><span style:background={entry.color}></span>{entry.app} <small>{entry.age}</small><b>編集</b><Icon name="more" size={13} /></div>
        {/if}
      </div>
    </div>
  {/if}

  <div class="pointer" style:opacity={1 - ease(t, .247, .31)} style:transform="translate({-18 * (1 - ease(t, 0, .085))}px, {10 * (1 - ease(t, 0, .085))}px)">
    <svg width="24" height="28" viewBox="0 0 24 28">
      <path d="M2 2.1v20l5.1-5.5 4.1 8.2 4.3-2-4-8.2 7.7-.4L2 2.1Z" fill="#212339" stroke="white" stroke-width="1.7" stroke-linejoin="round"/>
    </svg>
  </div>
  <div class="keystrokes">
    {#if t < .774}
      {#each f.keys as key, i}
        <kbd class:pressed={f.active(i)}>{key}</kbd>
      {/each}
    {:else}
      <div class="complete" style:opacity={result} style:transform="translateY({(1-result) * 4}px)">
        <span><Icon name="check" size={13}/></span>
        {f.batch ? "3 件を" : ""}{copy ? "コピー" : "貼り付け"}
      </div>
    {/if}
  </div>
</div>

<style>
  .scene {
    --card: rgba(251, 252, 255, .9);
    --card-solid: #f9fbff;
    --card-shadow: 0 13px 30px -10px rgba(24, 37, 69, .4), 0 2px 4px rgba(24, 34, 67, .1),
      inset 0 1px .5px rgba(255,255,255,.9), 0 0 0 .6px rgba(29, 42, 72, .1);
    position: relative;
    width: 540px;
    height: 248px;
    overflow: hidden;
    user-select: none;
    font-size: 12px;
    line-height: 1.35;
    letter-spacing: 0;
    color: var(--ink);
    pointer-events: none;
    font-variant-numeric: tabular-nums;
  }
  @media (prefers-color-scheme: dark) {
    .scene {
      --card: rgba(37, 38, 55, .88);
      --card-solid: #292a38;
      --card-shadow: 0 13px 30px -8px #0e142b80, inset 0 1px 1px #ffffff30, 0 0 0 .5px #0b1026b0;
    }
  }
  .window { position: absolute; inset: 19px auto auto 45px; transform-origin: 70px 72px; }
  .mini, .preview, .note {
    box-shadow: var(--card-shadow);
    background: var(--card);
    -webkit-backdrop-filter: blur(18px) saturate(1.35);
    backdrop-filter: blur(18px) saturate(1.35);
  }
  .mini { width: 224px; padding: 6px; border-radius: 14px; }
  .search, .tabs, .well, .record, .meta, .summary, .preview-title, .item, .note-title { display: flex; align-items: center; }
  .search { gap: 4px; }
  .well, .search span {
    height: 24px;
    color: var(--pencil);
    font-size: 11px;
    background: var(--well);
    border-radius: 12px;
  }
  .well { flex: 1; padding-left: 8px; gap: 5px; }
  .search span { display: grid; place-items: center; width: 24px; }
  .search .on { color: white; background: var(--action); }
  .tabs { gap: 13px; height: 28px; color: var(--pencil); font-size: 10px; }
  .tabs b { font-weight: 650; border-radius: 9px; color: var(--carbon); padding: 2px 8px; background: var(--carbon-soft); }
  .tabs span { height: 10px; width: 1px; background: var(--rule); }
  .tabs em { background: #499d91; height: 6px; width: 6px; border-radius: 2px; margin-right: -9px; }
  .records { position: relative; }
  .highlight { position: absolute; left: 0; right: 0; border-radius: 7px; background: var(--select); box-shadow: inset 0 0 0 .65px var(--carbon-soft); }
  .record { position: relative; height: 27px; gap: 6px; font-size: 11.5px; padding: 0 6px; }
  .record.chosen { color: var(--carbon); font-weight: 600; }
  .record small { margin-left: auto; color: var(--pencil); font-size: 9px; font-weight: 400; }
  .time { font-size: 11px; }
  .source, .index, .item b {
    width: 15px;
    height: 15px;
    border-radius: 4px;
    display: grid;
    place-items: center;
    color: white;
    font-weight: 650;
    font-size: 10px;
  }
  .index { box-shadow: inset 0 0 0 1px var(--rule); }
  .active { background: var(--action); }
  .preview { position: absolute; left: 234px; width: 191px; border-radius: 12px; padding: 12px; }
  .preview.many { width: 208px; }
  .tip { position: absolute; left: -6px; width: 7px; height: 12px; background: var(--card); clip-path: polygon(100% 0,0 50%,100% 100%); }
  .excerpt { font-weight: 550; }
  .meta { margin-top: 9px; font-size: 10px; color: var(--pencil); gap: 5px; }
  .meta span { width: 10px; height: 10px; border-radius: 3px; }
  .meta b { font-weight: 500; padding: 2px 8px; border-radius: 8px; background: var(--well); margin-left: auto; }
  .meta small { font-size: 9px; }
  .preview-title { justify-content: space-between; margin-bottom: 5px; font-weight: 650; }
  .preview-title span { font-size: 10px; color: var(--carbon); }
  .item { font-size: 11px; gap: 8px; height: 24px; border-top: .5px solid var(--rule); }
  .item b { background: var(--carbon-soft); color: var(--carbon); }
  .summary { gap: 6px; margin-top: 7px; font-size: 10px; }
  .summary b { background: var(--well); border-radius: 4px; padding: 3px 7px; font-weight: 500; }
  .finish { font-weight: 600; margin-left: auto; background: var(--action); color: #fff; border-radius: 6px; padding: 6px 10px; }
  .note {
    position: absolute;
    left: 138px;
    top: 32px;
    width: 264px;
    min-height: 147px;
    border-radius: 15px;
    padding: 18px 20px;
    background: var(--card-solid);
  }
  .note-title { font-size: 16px; font-weight: 650; gap: 8px; }
  .note-dots { display: grid; color: var(--pencil); margin-left: auto; }
  .paper { white-space: pre-wrap; margin-top: 11px; font-size: 13px; line-height: 26px; min-height: 78px; background: repeating-linear-gradient(transparent 0px 25px, var(--rule) 25px 26px); }
  .written { background: var(--carbon-soft); padding: 2px 0; border-radius: 3px; }
  .ghost { color: var(--pencil); opacity: .75; }
  .paper i { display: inline-block; height: 16px; width: 1.8px; border-radius: 2px; margin-right: 3px; vertical-align: middle; background: var(--carbon); }
  .pointer { position: absolute; top: 89px; left: 115px; filter: drop-shadow(0 2px 2px #14255342); }
  .keystrokes {
    position: absolute;
    bottom: 13px;
    left: 36px;
    right: 36px;
    height: 34px;
    display: flex;
    justify-content: center;
    align-items: center;
    gap: 6px;
  }
  kbd {
    min-width: 35px;
    height: 31px;
    padding: 0 9px;
    display: grid;
    place-items: center;
    font-size: 16px;
    font-weight: 650;
    color: #252c46;
    border-radius: 8px;
    background: linear-gradient(#fff,#f0f1f8);
    box-shadow: inset 0 1px 0 #fff, 0 0 0 .7px #3945642e, 0 3px 0 #b0bdd1, 0 5px 8px #07102b42;
  }
  .pressed {
    background: linear-gradient(#675fe3,#4a42c5);
    color: #fff;
    transform: translateY(2px);
    box-shadow: inset 0 1px 0 #ffffff4f, 0 1px 0 #312a93, 0 3px 6px #10193638;
  }
  .complete {
    border-radius: 18px;
    background: #1c2747de;
    padding: 7px 14px 7px 9px;
    display: flex;
    align-items: center;
    gap: 6px;
    font-weight: 600;
    font-size: 12px;
    color: white;
    box-shadow: 0 3px 9px #17244b30;
  }
  .complete span { display: grid; place-items: center; width: 18px; height: 18px; background: #75e4bf; color: #203b48; border-radius: 50%; }
</style>
