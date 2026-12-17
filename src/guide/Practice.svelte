<script lang="ts">
  import { onMount, tick } from "svelte";
  import type { ClipSummary, Separator } from "../lib/types";
  import { emptySelection, extendRange, separators, toggleEntry } from "../panel/selection";
  import Icon from "../panel/Icon.svelte";
  import { itinerary } from "./guide";

  let { separator, ondone }: { separator: Separator; ondone: (value: boolean) => void } = $props();

  const rows: ClipSummary[] = itinerary.slice(0, 3).map((item, id) => ({
    id, kind: "text", preview: item.time + "　" + item.name,
    sourceName: item.app, charCount: 0, lineCount: 1, pinned: false,
    categoryId: null, sourceId: null, iconPath: null, width: null, height: null,
    thumbPath: null, createdAt: 0, usedAt: 0,
  }));
  let list = $state<HTMLElement>();
  let focus = $state(0);
  let selection = $state(toggleEntry(emptySelection(), rows[0]));
  let result = $state("");
  const count = $derived(selection.entries.length);
  const order = $derived(new Map(selection.entries.map((item, i) => [item.id, i + 1])));

  async function reset() {
    result = "";
    ondone(false);
    focus = 0;
    selection = toggleEntry(emptySelection(), rows[0]);
    await tick();
    list?.focus();
  }

  function select(i: number, extend: boolean) {
    selection = extend ? extendRange(selection, rows, focus, i) : toggleEntry(selection, rows[i]);
    focus = i;
    list?.focus();
  }

  function paste() {
    if (count < 2) return;
    result = selection.entries.map((item) => item.preview).join(separators[separator].value);
    ondone(true);
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.isComposing || e.metaKey || e.altKey || e.ctrlKey) return;
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      const to = Math.max(0, Math.min(rows.length - 1, focus + (e.key === "ArrowUp" ? -1 : 1)));
      if (e.shiftKey) select(to, true);
      else {
        selection = { entries: selection.entries, anchor: null };
        focus = to;
      }
    } else if (e.key === " ") {
      e.preventDefault();
      if (!e.repeat) select(focus, false);
    } else if (e.key === "Enter") {
      e.preventDefault();
      paste();
    } else if (e.key === "Escape") {
      e.preventDefault();
      reset();
    }
  }

  onMount(() => list?.focus({ preventScroll: true }));
</script>

<div class="exercise">
  {#if result}
    <div class="paper" role="status">
      <h3>尾道の日帰り旅</h3>
      <div class="lines">{result}</div>
    </div>
    <div class="bottom">
      <strong class="success"><Icon name="check" size={16} />{count} 件をまとめて貼り付けました</strong>
      <button class="again" onclick={reset}><Icon name="replay" size={14} />もう一度</button>
    </div>
  {:else}
    <ul
      role="listbox" tabindex="0" aria-label="練習用の履歴" aria-multiselectable="true"
      aria-activedescendant="sample-{focus}" bind:this={list} {onkeydown}
    >
      {#each rows as row, i}
        {@const position = order.get(row.id)}
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <li
          id="sample-{i}" role="option" aria-selected={!!position}
          class:focus={i === focus} onclick={(e) => select(i, e.shiftKey)}
        >
          <b>{position ?? ""}</b>
          <span>{row.preview}</span>
          <small>{itinerary[i].age}</small>
        </li>
      {/each}
    </ul>
    <div class="bottom">
      <span aria-live="polite">{count} 件選択中</span>
      <button class="submit" disabled={count < 2} onclick={paste}>{count < 2 ? "2 件以上選択" : count + " 件を貼り付け"} <Icon name="enter" size={14} /></button>
    </div>
  {/if}
</div>

<style>
  .exercise { background: var(--paper); padding: 13px; border: 1px solid var(--rule); border-radius: 16px; box-shadow: 0 5px 16px -11px #24325c50; }
  ul { list-style: none; padding: 0; margin: 0; outline: none; }
  li { display: flex; height: 43px; align-items: center; padding: 0 12px; gap: 12px; cursor: pointer; user-select: none; border-radius: 8px; }
  li:hover { background: var(--hover); }
  li[aria-selected="true"] { color: var(--carbon); background: var(--select); font-weight: 570; }
  ul:focus .focus { box-shadow: inset 0 0 0 1px var(--carbon); }
  b { display: grid; place-items: center; width: 18px; height: 18px; border-radius: 6px; box-shadow: inset 0 0 0 1.3px var(--faint); font-size: 11px; }
  li[aria-selected="true"] b { background: var(--action); box-shadow: none; color: white; }
  small { margin-left: auto; color: var(--pencil); font-size: var(--t-xs); }
  .bottom { display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 12px 0 0 8px; margin-top: 12px; border-top: 1px solid var(--rule); color: var(--pencil); font-size: var(--t-s); }
  .success, button { display: inline-flex; align-items: center; gap: 7px; }
  button { padding: 0 14px; border: 0; border-radius: 9px; height: 32px; cursor: pointer; font-weight: 600; }
  .submit { color: #fff; background: var(--action); }
  .again { background: var(--well); color: var(--ink); }
  .success { color: var(--ok); }
  button:disabled { background: var(--well); color: var(--pencil); cursor: default; }
  .paper { padding: 4px 12px; min-height: 129px; }
  h3 { font-size: 15px; margin: 0 0 7px; }
  .lines { line-height: 29px; white-space: pre-wrap; min-height: 87px; background: repeating-linear-gradient(transparent 0px 28px, var(--rule) 28px 29px); }
</style>
