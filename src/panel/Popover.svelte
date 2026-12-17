<script lang="ts">
  // 選んでいる項目の中身（吹き出しの「見る」状態）
  import { tick } from "svelte";
  import type { ClipDetail } from "../lib/types";
  import { api } from "../lib/api";
  import { highlight } from "../lib/highlight";
  import { absoluteDate, colorFormats, looksLikeCode, mod, readableOn, relativeTime, splitUrl } from "../lib/format";
  import { HIKAE_ID } from "./layout";
  import Icon from "./Icon.svelte";

  let {
    clip,
    tokens,
    pasteLabel,
    category,
    onedit,
    onmenu,
    onpastetext,
    onopenurl,
  }: {
    clip: ClipDetail;
    tokens: string[];
    /** 「貼り付け」か「コピー」（許可がない・自動貼り付けがオフのとき） */
    pasteLabel: string;
    category: { name: string; color: string } | null;
    onedit: () => void;
    onmenu: () => void;
    onpastetext: (text: string) => void;
    onopenurl: (url: string) => void;
  } = $props();

  let contentEl = $state<HTMLDivElement>();

  // 項目が変わったら先頭へ。検索中は最初に一致した箇所が見えるところまで送る
  $effect(() => {
    clip.id;
    tokens.join(" ");
    tick().then(() => {
      if (!contentEl) return;
      const hit = contentEl.querySelector("mark");
      if (hit) hit.scrollIntoView({ block: "center" });
      else contentEl.scrollTop = 0;
    });
  });

  const text = $derived(clip.text ?? "");
  const code = $derived(clip.kind === "text" && looksLikeCode(text));
  const lines = $derived(text ? text.replace(/\n+$/, "").split("\n").length : 0);
  const color = $derived(clip.kind === "color" ? colorFormats(text) : null);
  const url = $derived(clip.kind === "url" ? splitUrl(text) : null);
  // 長文は先頭だけ描画（数 MB のテキストでも固まらないように）
  const shown = $derived(text.length > 20000 ? text.slice(0, 20000) : text);
  const segments = $derived(highlight(shown, tokens));
  const ocrSegments = $derived(clip.ocr ? highlight(clip.ocr, tokens) : []);
  const size = $derived(
    clip.kind === "image"
      ? `${clip.width} × ${clip.height}`
      : lines > 1
        ? `${lines}行 · ${text.length.toLocaleString()}字`
        : `${text.length.toLocaleString()}字`,
  );
</script>

<div class="content" class:flush={clip.kind === "image"} bind:this={contentEl}>
  {#if clip.kind === "image" && clip.imagePath}
    <div class="image" class:short={!!clip.ocr}>
      <img src={api.imageSrc(clip.imagePath)} alt="コピーした画像" draggable="false" />
    </div>
    {#if clip.ocr}
      <!-- 画像の中の文字（端末内で読み取ったもの。これでも検索できる） -->
      <p class="ocr-label">画像の中の文字</p>
      <pre class="ocr">{#each ocrSegments as s}{#if s.hit}<mark>{s.text}</mark>{:else}{s.text}{/if}{/each}</pre>
    {/if}
  {:else if color}
    <div class="color" style:background={color.css} style:color={readableOn(color.hex)}>{color.hex}</div>
    <div class="formats" role="group" aria-label="形式を選んで貼り付け">
      {#each [["HEX", color.hex], ["RGB", color.rgb], ["HSL", color.hsl], ["OKLCH", color.oklch]] as [name, value]}
        <button onclick={() => onpastetext(value)} title="{value} を{pasteLabel}">
          <span class="name">{name}</span>
          <span class="value">{value}</span>
        </button>
      {/each}
    </div>
  {:else if url}
    <p class="host">{url.host}</p>
    <p class="full">{text}</p>
  {:else}
    <pre class:code>{#each segments as s}{#if s.hit}<mark>{s.text}</mark>{:else}{s.text}{/if}{/each}{#if shown.length < text.length}<span class="more">…（以降 {(text.length - shown.length).toLocaleString()} 字は省略）</span>{/if}</pre>
  {/if}
</div>

<div class="foot">
  <p class="meta">
    {#if clip.sourceName}
      <span class="source">
        {#if clip.sourceId === HIKAE_ID}
          <span class="own"><Icon name="hikae" size={11} /></span>
        {:else if clip.iconPath}
          <img src={api.imageSrc(clip.iconPath)} alt="" draggable="false" />
        {/if}
        {clip.sourceName}
      </span>
    {/if}
    {#if category}
      <span class="cat"><span class="dot" style:background={category.color}></span>{category.name}</span>
    {/if}
    <span title={absoluteDate(clip.usedAt)}>{relativeTime(clip.usedAt)}</span>
    <span>{size}</span>
  </p>
  <div class="actions">
    {#if clip.kind === "image" && clip.ocr}
      <button class="chip" title="画像の中の文字を{pasteLabel}" onclick={() => onpastetext(clip.ocr ?? "")}>文字を{pasteLabel}</button>
    {/if}
    {#if url}
      <button class="chip" onclick={() => onopenurl(text)}>開く <kbd>{mod}O</kbd></button>
    {/if}
    {#if clip.kind !== "image"}
      <button class="chip" onclick={onedit}>編集 <kbd>{mod}E</kbd></button>
    {/if}
    <button class="chip more" title="その他の操作（{mod}K）" aria-label="その他の操作" onclick={onmenu}>
      <Icon name="more" />
    </button>
  </div>
</div>

<style>
  .content {
    max-height: 248px;
    overflow: auto;
    padding: 14px 16px 2px;
    user-select: text;
    cursor: auto;
    scrollbar-width: thin;
  }
  .content.flush {
    padding: 8px 8px 0;
  }

  pre {
    margin: 0;
    font: inherit;
    line-height: 1.6;
    white-space: pre-wrap;
    word-break: break-word;
  }
  pre.code {
    font-family: var(--mono);
    font-size: var(--t-s);
    line-height: 1.55;
    tab-size: 2;
  }
  mark {
    color: inherit;
    background: var(--carbon-soft);
    box-shadow: 0 1px 0 var(--carbon);
    border-radius: 2px;
  }
  .more {
    color: var(--pencil);
  }

  .host {
    margin: 0 0 4px;
    font-weight: 600;
  }
  .full {
    margin: 0;
    color: var(--pencil);
    font-family: var(--mono);
    font-size: var(--t-s);
    word-break: break-all;
    line-height: 1.5;
  }

  .image {
    display: grid;
    place-items: center;
    max-height: 232px;
    border-radius: 9px;
    overflow: hidden;
    background: repeating-conic-gradient(var(--well) 0 25%, transparent 0 50%) 0 0 / 14px 14px;
  }
  .image img {
    display: block;
    max-width: 100%;
    max-height: 232px;
    object-fit: contain;
  }
  .image.short,
  .image.short img {
    max-height: 150px;
  }
  .ocr-label {
    margin: 10px 8px 2px;
    font-size: var(--t-xs);
    color: var(--pencil);
  }
  pre.ocr {
    margin: 0 8px;
    font-size: var(--t-s);
    line-height: 1.55;
  }

  .color {
    display: flex;
    align-items: flex-end;
    height: 76px;
    padding: 10px 12px;
    border-radius: 9px;
    box-shadow: inset 0 0 0 0.5px rgba(0, 0, 0, 0.15);
    font-family: var(--mono);
    font-size: var(--t-m);
  }
  .formats {
    display: flex;
    flex-direction: column;
    margin: 8px -8px 0;
  }
  .formats button {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 28px;
    padding: 0 8px;
    border: 0;
    border-radius: 6px;
    background: none;
    text-align: left;
    font-size: var(--t-s);
    cursor: pointer;
  }
  .formats button:hover {
    background: var(--hover);
  }
  .formats .name {
    width: 40px;
    color: var(--pencil);
  }
  .formats .value {
    flex: 1;
    font-family: var(--mono);
  }

  /* 下の 1 行: 左にコピー元と時刻、右に操作 */
  .foot {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: 6px 8px;
    padding: 10px 10px 10px 16px;
  }
  /* 収まらないときは操作が次の行へ回る（コピー元の名前を削らない） */
  .meta {
    flex: 1 1 auto;
    min-width: 0;
    max-width: 100%;
    display: flex;
    align-items: center;
    gap: 9px;
    margin: 0;
    font-size: var(--t-xs);
    color: var(--pencil);
    white-space: nowrap;
    overflow: hidden;
  }
  .source {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    color: var(--ink);
  }
  .source img {
    flex: none;
    width: 14px;
    height: 14px;
  }
  .cat {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    color: var(--ink);
  }
  .cat .dot {
    width: 7px;
    height: 7px;
    border-radius: 2px;
  }
  .own {
    flex: none;
    display: grid;
    place-items: center;
    width: 14px;
    height: 14px;
    border-radius: 4px;
    background: var(--carbon-soft);
    color: var(--carbon);
  }

  .actions {
    flex: none;
    display: flex;
    gap: 6px;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 26px;
    padding: 0 10px;
    border: 0;
    border-radius: 13px;
    background: var(--well);
    font-size: var(--t-s);
    white-space: nowrap;
    cursor: pointer;
  }
  .chip:hover {
    background: var(--select);
    color: var(--carbon);
  }
  .chip.more {
    width: 26px;
    padding: 0;
    justify-content: center;
    color: var(--pencil);
  }
  .chip kbd {
    font-size: var(--t-xs);
    opacity: 0.7;
  }
</style>
