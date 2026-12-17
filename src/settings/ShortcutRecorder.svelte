<script lang="ts">
  import { onDestroy } from "svelte";
  import { api } from "../lib/api";
  import { accelFromEvent, isMac, shortcutKeys } from "../lib/format";

  let { value, onchange }: { value: string; onchange: (accel: string) => Promise<string | null> } = $props();

  let recording = $state(false);
  let error = $state<string | null>(null);

  let saving = $state(false);

  async function start(button: HTMLButtonElement) {
    // macOS の WebKit ではクリックしたボタンに自動でフォーカスが移らない。
    button.focus();
    error = null;
    recording = true;
    try {
      await api.suspendShortcut(true);
    } catch {
      error = "キーの変更を開始できませんでした。もう一度お試しください。";
      await stop();
    }
  }

  async function stop() {
    recording = false;
    try {
      await api.suspendShortcut(false);
    } catch (e) {
      error = String(e);
    }
  }

  async function onkeydown(e: KeyboardEvent) {
    if (!recording) return;
    e.preventDefault();
    e.stopPropagation();
    if (e.key === "Escape") return stop();
    if (e.isComposing || e.repeat) return;
    const accel = accelFromEvent(e);
    if (!accel) return;
    recording = false;
    saving = true;
    try {
      error = await onchange(accel);
    } finally {
      await stop();
      saving = false;
    }
  }

  onDestroy(() => {
    if (recording) void stop();
  });
</script>

<div class="recorder">
  <button
    class="field"
    class:recording
    aria-label="履歴を開くキーを変更"
    aria-pressed={recording}
    disabled={saving}
    onclick={(e) => recording ? stop() : start(e.currentTarget)}
    {onkeydown}
    onblur={() => recording && stop()}
  >
    {#if recording}
      <span class="hint">キーを押してください</span>
    {:else}
      {#each shortcutKeys(value) as k}<kbd>{k}</kbd>{/each}
    {/if}
  </button>
  {#if error}
    <p class="error" role="alert">{error}</p>
  {:else if recording}
    <p class="sub">{isMac ? "⌘ ⌥ ⌃" : "Ctrl / Alt"} のいずれかと組み合わせてください。Esc で取り消し。</p>
  {/if}
</div>

<style>
  .recorder {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
  }
  .field {
    display: inline-flex;
    gap: 3px;
    align-items: center;
    justify-content: center;
    min-width: 132px;
    height: 30px;
    padding: 0 10px;
    border: 1px solid var(--rule);
    border-radius: 7px;
    background: var(--well);
    cursor: pointer;
  }
  .field.recording {
    border-color: var(--carbon);
    box-shadow: 0 0 0 3px var(--carbon-soft);
  }
  kbd {
    min-width: 20px;
    padding: 1px 5px;
    border-radius: 4px;
    background: var(--surface-raised);
    box-shadow: inset 0 -1px 0 var(--rule), 0 0 0 0.5px var(--rule);
    font-size: var(--t-s);
  }
  .hint {
    color: var(--carbon);
    font-size: var(--t-s);
  }
  .sub,
  .error {
    margin: 6px 0 0;
    font-size: var(--t-xs);
    color: var(--pencil);
    text-align: right;
  }
  .error {
    color: var(--seal);
  }
</style>
