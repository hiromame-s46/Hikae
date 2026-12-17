<script lang="ts">
  import type { Environment, Settings } from "../lib/types";
  import { mod } from "../lib/format";
  import Toggle from "../settings/Toggle.svelte";

  let { settings, env, onchange, onpermission }: {
    settings: Settings;
    env: Environment;
    onchange: (on: boolean) => Promise<void>;
    onpermission: () => void;
  } = $props();

  let error = $state("");
  let saving = $state(false);

  async function update(on: boolean) {
    if (saving) return;
    saving = true;
    error = "";
    try {
      await onchange(on);
    } catch (e) {
      error = String(e);
    } finally {
      saving = false;
    }
  }
</script>

<div class="hold-row">
  <div>
    <strong>{mod}V の長押しで開く</strong>
    {#if !env.access.postEvents}
      <p class="warn">長押しには macOS でキー入力の送信許可が必要です。
        {#if settings.holdToPaste}<button onclick={onpermission}>許可を確認</button>{/if}
      </p>
    {:else if settings.holdToPaste && !env.holdRegistered && env.shortcutRegistered}
      <p class="warn">現在は長押しを利用できません。<button onclick={() => update(true)}>登録をやり直す</button></p>
    {:else}
      <p>長押しで履歴を開き、短押しでいつもどおり貼り付けます。</p>
    {/if}
    {#if error}<p class="warn" role="alert">{error}</p>{/if}
  </div>
  {#if env.access.postEvents || settings.holdToPaste}
    <Toggle label="{mod}V の長押しで開く" checked={settings.holdToPaste} onchange={update} />
  {:else}
    <button class="request" onclick={onpermission}>許可を確認</button>
  {/if}
</div>

<style>
  .hold-row { display: flex; align-items: center; gap: 24px; }
  .hold-row > div { flex: 1; }
  strong { font-size: var(--t-m); font-weight: 600; }
  p { font-size: var(--t-s); line-height: 1.65; margin: 4px 0 0; color: var(--pencil); }
  .warn { color: var(--seal); }
  button { border: 0; padding: 0; color: var(--carbon); font-weight: 600; background: transparent; cursor: pointer; }
  .request { padding: 7px 10px; border-radius: 8px; background: var(--carbon-soft); white-space: nowrap; font-size: var(--t-s); }
</style>
