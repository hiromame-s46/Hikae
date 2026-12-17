<script lang="ts">
  import { tick } from "svelte";
  import { api } from "../lib/api";
  import { mod } from "../lib/format";
  import type { ClipSummary, Separator } from "../lib/types";
  import { separatorKeys, separators } from "./selection";
  import Icon from "./Icon.svelte";

  let {
    entries, separator = $bindable(), horizontal = $bindable(), pasteLabel, busy,
    onmove, onremove, onreverse, onconfirm, oncancel,
  }: {
    entries: ClipSummary[];
    separator: Separator;
    horizontal: boolean;
    pasteLabel: string;
    busy: boolean;
    onmove: (from: number, to: number) => void;
    onremove: (clip: ClipSummary) => void;
    onreverse: () => void;
    onconfirm: (how: "paste" | "copy") => void;
    oncancel: () => void;
  } = $props();

  const images = $derived(entries.filter((c) => c.kind === "image").length);
  const allImages = $derived(entries.length > 1 && images === entries.length);
  const mixed = $derived(images > 0 && images < entries.length);
  let list = $state<HTMLOListElement>();
  let count = 0;
  $effect(() => {
    const n = entries.length;
    if (n > count) tick().then(() => { if (list) list.scrollTop = list.scrollHeight; });
    count = n;
  });
</script>

<div class="batch">
  <header>
    <h2>貼り付ける順番</h2>
    {#if entries.length > 1}
      <button class="quiet" onclick={onreverse} disabled={busy} title="並びを逆にする"><Icon name="reverse" size={13} />逆順</button>
    {/if}
    <button class="small" aria-label={busy ? "貼り付けを中止" : "複数選択をやめる"} title={busy ? "貼り付けを中止（Esc）" : "選択を解除（Esc）"} onclick={oncancel}><Icon name="close" /></button>
  </header>
  {#if entries.length}
    <ol bind:this={list}>
      {#each entries as entry, i (entry.id)}
        <li>
          <span class="ord">{i + 1}</span>
          {#if entry.kind === "image" && entry.thumbPath}
            <img src={api.imageSrc(entry.thumbPath)} alt="画像" draggable="false" />
            <span class="name">{entry.width} × {entry.height}</span>
          {:else}
            {#if entry.kind === "color"}<span class="color" style:background={entry.preview}></span>{/if}
            <span class="name" title={entry.preview}>{entry.preview}</span>
          {/if}
          <div class="tools">
            <button class="small" aria-label="{i + 1} 件目を上へ" disabled={busy || i === 0} onclick={() => onmove(i, i - 1)}><Icon name="up" size={14} /></button>
            <button class="small" aria-label="{i + 1} 件目を下へ" disabled={busy || i === entries.length - 1} onclick={() => onmove(i, i + 1)}><Icon name="down" size={14} /></button>
            <button class="small remove" aria-label="{i + 1} 件目を外す" title="選択から外す" disabled={busy} onclick={() => onremove(entry)}><Icon name="close" size={14} /></button>
          </div>
        </li>
      {/each}
    </ol>
  {:else}
    <p class="instructions">貼り付けたい順に行をクリック。<br />連続した行は <kbd>Shift</kbd> ＋ <kbd>↑</kbd> <kbd>↓</kbd> で選べます。</p>
  {/if}
  {#if entries.length > 1}
    <div class="options">
      {#if allImages}
        <span>1 枚に連結</span>
        <div role="group" aria-label="画像の連結方向" class="choices">
          <button disabled={busy} aria-pressed={!horizontal} onclick={() => horizontal = false}>縦に並べる</button>
          <button disabled={busy} aria-pressed={horizontal} onclick={() => horizontal = true}>横に並べる</button>
        </div>
      {:else}
        <span>区切り</span>
        <div role="group" aria-label="区切り" class="choices">
          {#each separatorKeys as key}
            <button disabled={busy} aria-pressed={separator === key} onclick={() => separator = key}>{separators[key].label}</button>
          {/each}
        </div>
      {/if}
    </div>
  {/if}
  {#if mixed}
    <p class="mixed">画像は HTML に埋め込みます。文字のみのアプリでは「[画像]」になります。</p>
  {:else if entries.length === 1}
    <p class="mixed">検索やタブを切り替えて、さらに追加できます。</p>
  {/if}
  <footer>
    {#if pasteLabel === "貼り付け"}
      <button class="copy" disabled={busy || !entries.length} onclick={() => onconfirm("copy")} title="{mod}↵">コピー</button>
    {/if}
    <button class="primary" disabled={busy || !entries.length} onclick={() => onconfirm("paste")}>
      {busy ? "準備中…" : entries.length ? entries.length + " 件を" + pasteLabel : "項目を選択"}
      <Icon name="enter" size={14} />
    </button>
  </footer>
</div>

<style>
  .batch {
    display: flex;
    flex-direction: column;
    max-height: var(--panel-h);
    padding: 12px;
    gap: 10px;
  }
  header, li, footer, .tools, button, .choices, .options {
    display: flex;
    align-items: center;
  }
  header { gap: 5px; }
  h2 { flex: 1; font-size: var(--t-m); margin: 0 0 0 4px; font-weight: 650; }
  button {
    cursor: pointer;
    justify-content: center;
    border: none;
    border-radius: 7px;
    font-size: var(--t-s);
    gap: 4px;
    color: var(--pencil);
    background: transparent;
    padding: 0 7px;
    height: 24px;
    white-space: nowrap;
  }
  button:not(:disabled):hover { background: var(--hover); color: var(--ink); }
  button:disabled { cursor: default; opacity: 0.32; }
  .quiet { color: var(--carbon); background: var(--well); }
  .small { width: 23px; padding: 0; }
  .remove:not(:disabled):hover { color: var(--seal); }
  ol {
    flex: 1 1 auto;
    min-height: 0;
    margin: 0;
    padding: 0;
    overflow-y: auto;
    scrollbar-width: thin;
    list-style: none;
  }
  li { gap: 7px; padding: 5px 2px 5px 4px; }
  li + li { border-top: 1px solid var(--rule); }
  .ord {
    flex: none;
    display: grid;
    place-items: center;
    color: var(--carbon);
    background: var(--carbon-soft);
    min-width: 19px;
    height: 19px;
    padding: 0 3px;
    border-radius: 6px;
    font-size: var(--t-xs);
    font-weight: 650;
    font-variant-numeric: tabular-nums;
  }
  .name { flex: 1; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; font-size: var(--t-s); }
  img { max-width: 64px; height: 28px; object-fit: contain; border-radius: 4px; }
  .color { width: 11px; height: 11px; border-radius: 50%; }
  .options { gap: 10px; font-size: var(--t-s); color: var(--pencil); padding-left: 3px; }
  .choices { flex: 1; gap: 1px; padding: 3px; border-radius: 9px; background: var(--well); }
  .choices button { flex: 1; padding: 0 3px; border-radius: 6px; }
  .choices button[aria-pressed="true"] { background: var(--surface-raised); color: var(--ink); box-shadow: 0 1px 4px #13153520; font-weight: 600; }
  p { margin: 0; line-height: 1.65; font-size: var(--t-s); color: var(--pencil); }
  .instructions { padding: 15px 3px; text-align: center; }
  kbd { background: var(--well); padding: 2px 5px; border-radius: 4px; }
  .mixed { margin: -1px 4px 1px; }
  footer { gap: 8px; }
  footer button { height: 32px; border-radius: 9px; font-weight: 600; }
  .copy { background: var(--well); padding: 0 15px; color: var(--ink); }
  .primary, .primary:not(:disabled):hover { flex: 1; color: #fff; background: var(--action); gap: 10px; }
  .primary:not(:disabled):hover { filter: brightness(1.1); }
</style>
