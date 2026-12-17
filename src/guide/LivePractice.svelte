<script lang="ts">
  import { onMount, tick } from "svelte";
  import { api } from "../lib/api";
  import { mod, shortcutKeys } from "../lib/format";
  import type { Settings } from "../lib/types";
  import Icon from "../panel/Icon.svelte";

  let { settings, ondone }: { settings: Settings; ondone: (done: boolean) => void } = $props();
  const sample = "16:30　駅前から渡船に乗る";
  let copied = $state(false);
  let opened = $state(false);
  let value = $state("");
  let error = $state("");
  let practice = $state<HTMLTextAreaElement>();
  const pasted = $derived(value.includes(sample));

  async function copy() {
    error = "";
    try {
      await api.copyText(sample);
      copied = true;
      await tick();
      practice?.focus();
    } catch {
      error = "見本をコピーできませんでした。もう一度お試しください。";
    }
  }

  onMount(() => {
    const offs = [
      api.on("panel-shown", () => { if (copied) opened = true; }),
      api.on("pasted", (method) => {
        if (method === "none") error = "コピーしました。" + mod + "V で下の欄に貼り付けてください。";
      }),
    ];
    return () => offs.forEach((p) => p.then((off) => off()));
  });
  $effect(() => ondone(copied && opened && pasted));
</script>

{#if settings.paused}
  <p>履歴の記録を一時停止しています。再開してから見本をコピーしてください。</p>
  <button class="small" onclick={() => api.updateSettings({ ...settings, paused: false })}>記録を再開</button>
{:else}
  <ol>
    <li class:ok={copied}>
      <span>{#if copied}<Icon name="check" size={12} />{:else}1{/if}</span>
      <div>{sample}</div>
      <button class="small" onclick={copy}>見本をコピー</button>
    </li>
    <li class:ok={opened}>
      <span>{#if opened}<Icon name="check" size={12} />{:else}2{/if}</span>
      <div>下の欄を選び、{#each shortcutKeys(settings.shortcut) as k}<kbd>{k}</kbd>{/each} で履歴を開く</div>
    </li>
    <li class:ok={pasted}>
      <span>{#if pasted}<Icon name="check" size={12} />{:else}3{/if}</span>
      <div>見本を選んで <kbd>Enter</kbd>{#if !settings.autoPaste}、続けて <kbd>{mod}V</kbd>{/if} を押す</div>
    </li>
  </ol>
  <textarea rows="3" bind:this={practice} bind:value placeholder="ここに見本を貼り付けてください" aria-label="試しに貼り付ける欄" class:ok={pasted} spellcheck="false"></textarea>
  {#if copied && opened && pasted}
    <p class="success" role="status">履歴から見本を貼り付けられました。</p>
  {:else if error}
    <p role="alert">{error}</p>
  {/if}
{/if}

<style>
  ol { margin: 0; list-style: none; padding: 0; }
  li { display: flex; align-items: center; gap: 10px; min-height: 42px; }
  li > span { flex: none; display: grid; place-items: center; font-size: var(--t-xs); font-weight: 650; border-radius: 50%; width: 21px; height: 21px; background: var(--carbon-soft); color: var(--carbon); }
  .ok > span { background: var(--ok); color: #fff; }
  .small { margin-left: auto; height: 30px; border: 0; border-radius: 8px; padding: 0 12px; color: var(--carbon); background: var(--carbon-soft); font-weight: 600; font-size: var(--t-s); cursor: pointer; }
  kbd { margin: 0 1px; font-size: var(--t-s); background: var(--paper); padding: 2px 5px; border: 1px solid var(--rule); border-radius: 5px; }
  textarea { margin-top: 12px; display: block; border-radius: 11px; background: var(--paper); width: 100%; padding: 12px; font: inherit; resize: none; outline: none; border: 1px solid var(--rule); color: var(--ink); }
  textarea:focus { border-color: var(--carbon); box-shadow: 0 0 0 3px var(--carbon-soft); }
  textarea.ok { border-color: var(--ok); box-shadow: none; }
  p { margin: 12px 0 0; font-size: var(--t-s); color: var(--pencil); }
  .success { color: var(--ok); }
</style>
