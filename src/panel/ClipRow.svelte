<script lang="ts">
  import type { ClipSummary } from "../lib/types";
  import { api } from "../lib/api";
  import { around, highlight } from "../lib/highlight";
  import { looksLikeCode, shortTime, splitUrl } from "../lib/format";
  import { HIKAE_ID } from "./layout";
  import Icon, { type IconName } from "./Icon.svelte";

  let {
    clip,
    key,
    index,
    selected,
    multi,
    order,
    tokens,
    trailing,
    category,
    onactivate,
    onmenu,
  }: {
    clip: ClipSummary;
    key: string;
    index: number;
    selected: boolean;
    multi: boolean;
    order?: number;
    tokens: string[];
    /** 右端に出す文字（⌘ を押している間は ⌘1 など。それ以外は時刻） */
    trailing: string | null;
    /** 入っているカテゴリ（色の付箋として左端に出す。そのカテゴリを見ているときは null） */
    category: { name: string; color: string } | null;
    onactivate: (i: number, e: MouseEvent) => void;
    onmenu: (i: number) => void;
  } = $props();

  const url = $derived(clip.kind === "url" ? splitUrl(clip.preview) : null);
  const segments = $derived(highlight(around(clip.preview, tokens), tokens));
  const glyph = $derived<IconName>(
    clip.kind === "url" ? "url" : clip.kind === "image" ? "image" : clip.kind === "color" ? "color" : looksLikeCode(clip.preview) ? "code" : "text",
  );
</script>

<!-- キー操作は検索欄（combobox）で受ける。行はマウス用 -->
<!-- svelte-ignore a11y_click_events_have_key_events -->
<li
  class="row"
  class:selected
  class:picked={order != null}
  class:image={clip.kind === "image"}
  id="row-{key}"
  data-index={index}
  role="option"
  aria-selected={multi ? order != null : selected}
  onmousedown={(e) => e.preventDefault()}
  onclick={(e) => onactivate(index, e)}
  oncontextmenu={(e) => {
    e.preventDefault();
    onmenu(index);
  }}
>
  {#if category}
    <span class="tag" style:background={category.color} title={category.name}></span>
  {/if}
  <span class="app" title={clip.sourceName ?? undefined}>
    {#if multi}
      <span class="ordinal" aria-label={order ? `貼り付け順 ${order}` : "未選択"}>{order ?? ""}</span>
    {:else if clip.sourceId === HIKAE_ID}
      <span class="own"><Icon name="hikae" size={14} /></span>
    {:else if clip.iconPath}
      <img src={api.imageSrc(clip.iconPath)} alt="" draggable="false" />
    {:else}
      <span class="glyph"><Icon name={glyph} size={13} /></span>
    {/if}
  </span>

  <span class="body" class:inline={clip.kind === "image" || clip.kind === "color"}>
    {#if clip.kind === "image" && clip.thumbPath}
      <img class="thumb" src={api.imageSrc(clip.thumbPath)} alt="画像 {clip.width}×{clip.height}" draggable="false" />
    {:else if clip.kind === "color"}
      <span class="swatch" style:background={clip.preview}></span><span class="mono">{clip.preview}</span>
    {:else if url}
      {url.host}<span class="dim">{url.rest}</span>
    {:else}
      {#each segments as s}{#if s.hit}<mark>{s.text}</mark>{:else}{s.text}{/if}{/each}
    {/if}
  </span>

  {#if clip.pinned}
    <span class="seal" title="ピン留め中"></span>
  {/if}
  <span class="trailing" class:num={trailing != null}>{trailing ?? shortTime(clip.usedAt)}</span>
</li>

<style>
  .row {
    position: relative;
    flex: none;
    cursor: pointer;
    display: flex;
    align-items: center;
    gap: 8px;
    height: 32px;
    padding: 0 10px 0 8px;
    border-radius: var(--r-row);
    color: var(--ink);
  }
  .row.image {
    height: 52px;
  }
  .row.selected {
    background: var(--select);
  }
  .picked {
    background: var(--carbon-soft);
  }
  .picked.selected, .selected:has(.ordinal) {
    box-shadow: inset 0 0 0 1px var(--carbon);
  }
  .ordinal {
    display: grid;
    place-items: center;
    min-width: 16px;
    height: 16px;
    border-radius: 5px;
    color: white;
    box-shadow: inset 0 0 0 1.2px var(--faint);
    font-size: 10px;
    font-weight: 650;
    font-variant-numeric: tabular-nums;
  }
  .picked .ordinal { background: var(--action); box-shadow: none; }

  /* カテゴリの付箋（行の左端の細い色） */
  .tag {
    position: absolute;
    left: 1px;
    top: 50%;
    width: 3px;
    height: 14px;
    margin-top: -7px;
    border-radius: 2px;
  }

  .app {
    flex: none;
    display: grid;
    place-items: center;
    width: 18px;
    height: 18px;
  }
  .app img {
    width: 18px;
    height: 18px;
  }
  .glyph,
  .own {
    display: grid;
    place-items: center;
    width: 18px;
    height: 18px;
    border-radius: 5px;
    background: var(--well);
    color: var(--pencil);
  }
  .own {
    background: var(--carbon-soft);
    color: var(--carbon);
  }

  /* テキストは 1 行で省略 */
  .body {
    flex: 1;
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .body.inline {
    display: flex;
    align-items: center;
  }
  .thumb {
    height: 40px;
    max-width: 120px;
    object-fit: cover;
    border-radius: var(--r-small);
    box-shadow: 0 0 0 0.5px var(--rule);
  }
  .swatch {
    flex: none;
    width: 12px;
    height: 12px;
    margin-right: 7px;
    border-radius: 50%;
    box-shadow: inset 0 0 0 0.5px rgba(0, 0, 0, 0.25);
  }
  .mono {
    font-family: var(--mono);
    font-size: var(--t-s);
  }
  .dim {
    color: var(--pencil);
  }
  mark {
    color: inherit;
    background: var(--carbon-soft);
    box-shadow: 0 1px 0 var(--carbon);
    border-radius: 2px;
  }

  /* 朱の印。押したときだけ判を押すように一度縮む */
  .seal {
    flex: none;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--seal);
    animation: stamp 180ms cubic-bezier(0.3, 1.6, 0.5, 1);
  }
  @keyframes stamp {
    from {
      transform: scale(2);
      opacity: 0;
    }
  }

  .trailing {
    flex: none;
    min-width: 22px;
    text-align: right;
    font-size: var(--t-xs);
    color: var(--faint);
    font-feature-settings: "tnum" 1;
  }
  .selected .trailing {
    color: var(--pencil);
  }
  .trailing.num {
    color: var(--carbon);
    font-weight: 600;
  }
</style>
