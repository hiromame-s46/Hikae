<script lang="ts">
  import Icon from "../panel/Icon.svelte";
  import { guides, type Guide } from "./guide";

  let { kind = $bindable() }: { kind: Guide } = $props();

  function move(e: KeyboardEvent, i: number) {
    const d = e.key === "ArrowLeft" ? -1 : e.key === "ArrowRight" ? 1 : 0;
    if (!d) return;
    e.preventDefault();
    const next = (i + d + guides.length) % guides.length;
    kind = guides[next].id;
    (e.currentTarget as HTMLElement).parentElement?.querySelectorAll("button")[next].focus();
  }
</script>

<div class="modes" role="group" aria-label="操作デモを選択">
  {#each guides as guide, i}
    <button aria-pressed={kind === guide.id} onclick={() => kind = guide.id} onkeydown={(e) => move(e, i)}>
      <Icon name={guide.icon} size={15} />
      {guide.label}
    </button>
  {/each}
</div>

<style>
  .modes {
    display: flex;
    gap: 2px;
    padding: 3px;
    background: var(--well);
    box-shadow: inset 0 0 0 .5px var(--rule);
    border-radius: 11px;
    width: 100%;
  }
  button {
    display: flex;
    justify-content: center;
    align-items: center;
    gap: 7px;
    flex: 1;
    border-radius: 8px;
    height: 30px;
    border: none;
    padding: 0 5px;
    font-size: var(--t-s);
    font-weight: 550;
    color: var(--pencil);
    background: none;
    cursor: pointer;
    white-space: nowrap;
  }
  button:hover { color: var(--ink); }
  button[aria-pressed="true"] {
    box-shadow: 0 1px 3px #17244b1a, 0 0 0 .5px #17244b10;
    background: var(--surface-raised);
    color: var(--carbon);
    font-weight: 650;
  }
</style>
