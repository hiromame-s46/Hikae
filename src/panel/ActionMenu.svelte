<script lang="ts" module>
  export interface Action {
    id: string;
    label: string;
    keys?: string;
    danger?: boolean;
    /** 変換した結果（貼り付ける内容を先に見せる） */
    preview?: string;
    /** 左に出す色（カテゴリ） */
    dot?: string;
    /** 選んでいる状態（今入っているカテゴリなど） */
    checked?: boolean;
    /** 選ぶと名前などの入力を求める（入力欄の案内文）。run には入力した文字が渡る */
    prompt?: string;
    run: (input?: string) => void;
  }
  export type ActionGroup = Action[];
</script>

<script lang="ts">
  // 吹き出しの中に出す操作の一覧（⌘K）
  import { onMount, tick } from "svelte";

  let {
    groups,
    extra,
    onclose,
  }: {
    groups: ActionGroup[];
    /** 絞り込みの文字から作る操作（例:「〇〇」を新しいカテゴリにして入れる） */
    extra?: (filter: string) => Action | null;
    onclose: () => void;
  } = $props();

  let filter = $state("");
  let active = $state(0);
  /** 入力を求めている操作（新しいカテゴリの名前など） */
  let asking = $state<Action | null>(null);
  let inputEl = $state<HTMLInputElement>();
  let listEl = $state<HTMLUListElement>();

  // 入力で絞り込み（区切り線は絞り込み中は出さない）
  const visibleGroups = $derived.by(() => {
    if (!filter) return groups.filter((g) => g.length);
    const q = filter.toLowerCase();
    const hits = groups.flat().filter((a) => a.label.toLowerCase().includes(q));
    const more = extra?.(filter.trim());
    return [hits, more ? [more] : []].filter((g) => g.length);
  });
  const flat = $derived(asking ? [] : visibleGroups.flat());

  $effect(() => {
    filter;
    active = 0;
  });

  async function move(delta: number) {
    if (!flat.length) return;
    active = (active + delta + flat.length) % flat.length;
    await tick();
    listEl?.querySelector(".active")?.scrollIntoView({ block: "nearest" });
  }

  function run(a: Action | undefined) {
    if (!a) return;
    if (a.prompt) {
      asking = a;
      filter = "";
      inputEl?.focus();
      return;
    }
    onclose();
    a.run();
  }

  function submitAnswer() {
    const text = filter.trim();
    if (!asking || !text) return;
    const a = asking;
    onclose();
    a.run(text);
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.isComposing || e.keyCode === 229) return;
    const cmd = e.metaKey || e.ctrlKey;
    if (asking) {
      if (e.key === "Enter") {
        e.preventDefault();
        submitAnswer();
      } else if (e.key === "Escape") {
        e.preventDefault();
        asking = null;
        filter = "";
      }
      return;
    }
    if (e.key === "ArrowDown") {
      e.preventDefault();
      move(1);
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      move(-1);
    } else if (e.key === "Enter") {
      e.preventDefault();
      run(flat[active]);
    } else if (e.key === "Escape" || (cmd && e.key.toLowerCase() === "k")) {
      e.preventDefault();
      onclose();
    }
  }

  onMount(() => inputEl?.focus());
</script>

<div class="menu" role="dialog" aria-label="操作">
  <input
    bind:this={inputEl}
    bind:value={filter}
    {onkeydown}
    placeholder={asking?.prompt ?? "操作を検索"}
    spellcheck="false"
    autocomplete="off"
    aria-label={asking?.prompt ?? "操作を検索"}
  />
  {#if asking}
    <p class="ask">
      {asking.label.replace(/…$/, "")}。名前を入れて <kbd>↵</kbd>、やめるときは <kbd>esc</kbd>
    </p>
  {:else}
  <ul bind:this={listEl} role="menu">
    {#each visibleGroups as group, gi}
      {#if gi > 0}<li class="sep" role="separator"></li>{/if}
      {#each group as a (a.id)}
        {@const index = flat.indexOf(a)}
        <li role="none">
          <button
            role="menuitem"
            class:active={index === active}
            class:danger={a.danger}
            onmousemove={() => (active = index)}
            onclick={() => run(a)}
          >
            {#if a.dot}<span class="dot" style:background={a.dot} aria-hidden="true"></span>{/if}
            <span class="label">
              {a.label}
              {#if a.preview != null}<span class="preview">{a.preview.replace(/\s+/g, " ")}</span>{/if}
            </span>
            {#if a.checked}<span class="check" aria-label="選択中">✓</span>{/if}
            {#if a.keys}<kbd>{a.keys}</kbd>{/if}
          </button>
        </li>
      {/each}
    {:else}
      <li class="none">該当する操作はありません</li>
    {/each}
  </ul>
  {/if}
</div>

<style>
  .menu {
    display: flex;
    flex-direction: column;
    max-height: 360px;
  }
  input {
    flex: none;
    height: 40px;
    margin: 0;
    padding: 0 14px;
    border: 0;
    border-bottom: 1px solid var(--rule);
    outline: 0;
    background: none;
    color: var(--ink);
    font: inherit;
  }
  input::placeholder {
    color: var(--faint);
  }
  ul {
    flex: 1;
    min-height: 0;
    margin: 0;
    padding: 6px;
    list-style: none;
    overflow-y: auto;
    scrollbar-width: thin;
  }
  .sep {
    height: 1px;
    margin: 5px 8px;
    background: var(--rule);
  }
  button {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    min-height: 30px;
    padding: 4px 10px;
    border: 0;
    border-radius: 7px;
    background: none;
    text-align: left;
    cursor: pointer;
  }
  button.active {
    background: var(--select);
  }
  button.danger {
    color: var(--seal);
  }
  .label {
    flex: 1;
    min-width: 0;
  }
  .preview {
    display: block;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
    font-size: var(--t-xs);
    color: var(--pencil);
  }
  kbd {
    flex: none;
    font-size: var(--t-xs);
    color: var(--pencil);
  }
  .none {
    padding: 10px;
    color: var(--pencil);
    font-size: var(--t-s);
  }
  .dot {
    flex: none;
    width: 8px;
    height: 8px;
    margin-right: -4px;
    border-radius: 2.5px;
  }
  .check {
    flex: none;
    color: var(--carbon);
    font-weight: 700;
  }
  .ask {
    margin: 0;
    padding: 12px 14px 14px;
    font-size: var(--t-s);
    color: var(--pencil);
    line-height: 1.6;
  }
  .ask kbd {
    padding: 0 4px;
    border-radius: 4px;
    background: var(--well);
    color: var(--ink);
  }
</style>
