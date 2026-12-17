<script lang="ts">
  import { onMount, tick } from "svelte";
  import { api } from "../lib/api";
  import type { Environment, Settings } from "../lib/types";
  import { mod, modifier } from "../lib/format";
  import Toggle from "../settings/Toggle.svelte";
  import ShortcutRecorder from "../settings/ShortcutRecorder.svelte";
  import Icon from "../panel/Icon.svelte";
  import Brand from "../guide/Brand.svelte";
  import GuidePlayer from "../guide/GuidePlayer.svelte";
  import GuideTabs from "../guide/GuideTabs.svelte";
  import HoldControl from "../guide/HoldControl.svelte";
  import Practice from "../guide/Practice.svelte";
  import LivePractice from "../guide/LivePractice.svelte";
  import type { Guide } from "../guide/guide";

  type Step = "intro" | "permission" | "key" | "try" | "done";
  const labels = { intro: "はじめに", permission: "許可", key: "キー設定", try: "練習", done: "完了" };
  let settings = $state<Settings | null>(null);
  let env = $state<Environment | null>(null);
  let guide = $state<Guide>("open");
  let step = $state<Step>("intro");
  let live = $state(false);
  let tried = $state(false);
  let asked = $state(false);
  let launchAtLogin = $state(true);
  let error = $state("");
  let primary = $state<HTMLButtonElement>();
  let content = $state<HTMLElement>();
  const mac = $derived(env?.platform === "macos");
  const steps = $derived<Step[]>(mac ? ["intro", "permission", "key", "try", "done"] : ["intro", "key", "try", "done"]);
  const index = $derived(steps.indexOf(step));
  const granted = $derived(!!env?.accessibilityGranted);
  const where = $derived(mac ? "メニューバー" : "タスクトレイ");

  async function refresh() {
    const [s, e] = await Promise.all([api.getSettings(), api.getEnvironment()]);
    if (!settings && s.onboarded) launchAtLogin = e.launchAtLogin;
    settings = s;
    env = e;
  }

  async function go(name?: string | null) {
    if (!steps.includes(name as Step)) return;
    step = name as Step;
    error = "";
    tried = false;
    if (step === "try") live = false;
    await tick();
    if (content) content.scrollTop = 0;
    if (step !== "try") primary?.focus({ preventScroll: true });
  }

  async function update(patch: Partial<Settings>) {
    if (!settings) return;
    settings = await api.updateSettings({ ...settings, ...patch });
    env = await api.getEnvironment();
  }

  async function changeShortcut(accel: string): Promise<string | null> {
    try {
      await update({ shortcut: accel });
      return null;
    } catch (e) {
      return String(e);
    }
  }

  async function allow(reset = false) {
    asked = true;
    if (reset) await api.resetAccessibility();
    else await api.requestAccessibility();
    await refresh();
  }

  async function finish() {
    try {
      await api.finishOnboarding(launchAtLogin);
    } catch {
      error = "ログイン時の起動を設定できません。オフにしてから、もう一度お試しください。";
    }
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.defaultPrevented || e.isComposing) return;
    if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "w") {
      e.preventDefault();
      api.closeWindow();
    }
  }

  // システム設定での変更を、このページを見ている間だけ待つ。
  $effect(() => {
    if (step !== "permission" || env?.access.postEvents || (granted && !asked)) return;
    const timer = setInterval(refresh, 1000);
    return () => clearInterval(timer);
  });

  onMount(() => {
    refresh().then(() => go(window.__HIKAE_STEP__ ?? new URLSearchParams(location.search).get("step")));
    const offs = [api.on("settings-changed", refresh), api.on("welcome-step", go)];
    window.addEventListener("focus", refresh);
    return () => {
      offs.forEach((p) => p.then((off) => off()));
      window.removeEventListener("focus", refresh);
    };
  });
</script>

<svelte:window {onkeydown} />

{#if settings && env}
  <main>
    <header>
      <div class="brand"><Brand size={28} />Hikae</div>
      <div class="progress">
        <span>{labels[step]}　{index + 1} / {steps.length}</span>
        <ol aria-label="進み具合">
          {#each steps as s, i}
            <li class:passed={i <= index} aria-label={labels[s]} aria-current={s === step ? "step" : undefined}></li>
          {/each}
        </ol>
      </div>
    </header>

    <div class="content" bind:this={content}>
      {#key step}
        <section class="page">
          {#if step === "intro"}
            <h1>Hikae へようこそ</h1>
            <p class="lead">コピーした文章や画像を、作業中のアプリからいつでも呼び出せます。</p>
            <div class="preview">
              <GuideTabs bind:kind={guide} />
              {#key guide}
                <GuidePlayer kind={guide} {settings} direct={settings.holdToPaste && env.holdRegistered} />
              {/key}
            </div>
            <p class="privacy"><Icon name="lock" size={15} />履歴はこの端末にだけ保存します。外部には送信しません。</p>

          {:else if step === "permission"}
            <h1>選んだら、元のアプリへ</h1>
            <p class="lead">貼り付けを自動で行うには、macOS の「アクセシビリティ」で Hikae を許可します。</p>
            <div class="permission">
              <div class="path"><Icon name="gear" />システム設定 <Icon name="arrow" size={12} /> プライバシーとセキュリティ</div>
              <h2>アクセシビリティ</h2>
              <div class="app">
                <Brand size={32} />Hikae
                <div class="switch" class:granted aria-hidden="true"><span></span></div>
              </div>
              {#if granted}
                <p class="positive" role="status"><Icon name="check" />自動貼り付けを使えます</p>
              {:else if asked}
                <p role="status" class="waiting">システム設定で Hikae をオンにすると、ここに反映されます。</p>
              {:else}
                <p>「許可する」を押して、一覧の Hikae をオンにしてください。</p>
              {/if}
            </div>
            {#if !granted}
              {#if asked}
                <p class="support">オンにしても反映されない場合 <button class="link" onclick={() => allow(true)}>許可をやり直す</button></p>
              {/if}
              <p class="hint">あとで設定する場合、選んだ項目はクリップボードに入ります。<kbd>⌘</kbd><kbd>V</kbd> で貼り付けてください。</p>
            {:else if !env.access.postEvents}
              <p class="hint">今はアプリの「ペースト」メニューを使います。⌘V の長押しも使うには、キー入力の送信を許可してください。</p>
              <p class="support"><button class="link" onclick={() => allow()}>キー入力の送信を許可する…</button></p>
            {:else}
              <p class="hint">次の画面で、片手で履歴を選べる ⌘V の長押しも設定できます。</p>
            {/if}

          {:else if step === "key"}
            <h1>片手で履歴を選ぶ</h1>
            <p class="lead">履歴を開き、{modifier} を押したまま V で次へ。{modifier} を離すと{settings.autoPaste && granted ? "貼り付けます" : "コピーします"}。</p>
            <div class="preview compact">
              {#key settings.shortcut + settings.holdToPaste}
                <GuidePlayer kind="quick" {settings} direct={settings.holdToPaste && env.holdRegistered} copy={!settings.autoPaste || !granted} />
              {/key}
            </div>
            <div class="card">
              <div class="row">
                <div>
                  <h3>履歴を開くキー</h3>
                  {#if !env.shortcutRegistered}<p class="warn">キーを登録できません。別のキーを選んでください。</p>{/if}
                </div>
                <ShortcutRecorder value={settings.shortcut} onchange={changeShortcut} />
              </div>
              <div class="hold">
                <HoldControl {settings} {env} onchange={(v) => update({ holdToPaste: v })} onpermission={() => go("permission")} />
              </div>
            </div>

          {:else if step === "try"}
            <h1>貼り付けてみましょう</h1>
            <p class="lead">見本で練習してから、実際の履歴を使って試すこともできます。</p>
            <div class="choice" role="group" aria-label="練習の種類">
              <button aria-pressed={!live} onclick={() => { if (live) tried = false; live = false; }}>見本で練習</button>
              <button aria-pressed={live} onclick={() => { if (!live) tried = false; live = true; }}>実際の履歴で試す</button>
            </div>
            {#if live}
              <p class="hint">「見本をコピー」を押すと、クリップボードの内容が見本に置き換わります。</p>
              <LivePractice {settings} ondone={(value) => tried = value} />
            {:else}
              <p class="instruction">1 件目を選んであります。<kbd>Shift</kbd> ＋ <kbd>↓</kbd> で範囲を広げて、<kbd>Enter</kbd> でまとめて貼り付けましょう。クリックでも選べます。</p>
              <Practice separator={settings.separator} ondone={(value) => tried = value} />
              <p class="privacy"><Icon name="lock" size={14} />練習用です。クリップボードや履歴は変わりません。</p>
            {/if}

          {:else}
            <h1>準備ができました</h1>
            <p class="lead">{where}のアイコンから、設定やこの案内を開けます。</p>
            <div class="preview compact">
              <GuidePlayer kind="batch" {settings} copy={!settings.autoPaste || !granted} />
            </div>
            <div class="card">
              <div class="row">
                <div>
                  <h3>ログイン時に起動</h3>
                  <p>Hikae が起動している間、コピーを記録します。</p>
                </div>
                <Toggle label="ログイン時に起動" checked={launchAtLogin} onchange={(v) => launchAtLogin = v} />
              </div>
            </div>
            <p class="hint">履歴を開いてそのまま検索できます。<kbd>{mod}K</kbd> で編集やピン留め、<kbd>Tab</kbd> でカテゴリの切り替えもできます。</p>
          {/if}
          {#if error}<p class="warn" role="alert">{error}</p>{/if}
        </section>
      {/key}
    </div>

    <footer>
      {#if index > 0}
        <button class="back" onclick={() => go(steps[index - 1])}>戻る</button>
      {/if}
      <span></span>
      {#if step === "permission" && !granted}
        <button class="back" onclick={() => go("key")}>あとで</button>
        <button class="primary" bind:this={primary} onclick={() => asked ? api.openAccessibilitySettings() : allow()}>{asked ? "設定を開く" : "許可する…"}</button>
      {:else if step === "done"}
        <button class="primary" bind:this={primary} onclick={finish}>{settings.onboarded ? "閉じる" : "使いはじめる"}<Icon name="check" /></button>
      {:else}
        <button class="primary" bind:this={primary} onclick={() => go(steps[index + 1])}>
          {step === "intro" ? "はじめる" : step === "try" && !tried ? "練習をとばす" : "次へ"} <Icon name="arrow" />
        </button>
      {/if}
    </footer>
  </main>
{/if}

<style>
  main {
    display: flex;
    flex-direction: column;
    height: 100%;
    max-width: 648px;
    margin: 0 auto;
    padding: 0 30px;
  }
  header, .progress, .brand, footer, .row, .path, .app, .positive, .support, .privacy {
    display: flex;
    align-items: center;
  }
  header { flex: none; justify-content: space-between; height: 66px; gap: 10px; }
  .brand { gap: 9px; font-size: 17px; letter-spacing: -.02em; font-weight: 680; }
  .progress { gap: 12px; font-size: var(--t-xs); color: var(--pencil); font-variant-numeric: tabular-nums; }
  .progress ol { display: flex; gap: 4px; margin: 0; padding: 0; list-style: none; }
  .progress li { height: 4px; width: 20px; border-radius: 2px; background: var(--rule); transition: background .2s; }
  .progress li.passed { background: var(--carbon); }
  .content { min-height: 0; flex: 1; overflow-y: auto; margin: 0 -16px; padding: 0 16px; scrollbar-width: thin; }
  .page { padding: 4px 0 12px; animation: enter 205ms cubic-bezier(.15,.86,.33,1); }
  @keyframes enter { from { opacity: 0; transform: translateY(5px); } }
  h1 { font-weight: 690; font-size: 24px; line-height: 1.45; letter-spacing: -.025em; margin: 0; }
  h2 { font-size: 17px; margin: 0; }
  h3 { font-weight: 600; font-size: var(--t-m); margin: 0; }
  p { font-size: var(--t-s); line-height: 1.65; color: var(--pencil); margin: 4px 0 0; }
  .lead { font-size: var(--t-m); margin-top: 5px; }
  .preview { display: grid; gap: 14px; margin: 19px 0 0; }
  .preview.compact { margin-top: 12px; }
  .privacy { gap: 7px; margin: 18px 0 0; color: var(--pencil); font-size: var(--t-s); }
  .card, .permission {
    border-radius: 15px;
    background: var(--paper);
    border: 1px solid var(--rule);
  }
  .card { margin-top: 14px; padding: 0 16px; }
  .row { padding: 12px 0; justify-content: space-between; gap: 20px; }
  .hold { border-top: 1px solid var(--rule); padding: 12px 0; }
  .permission { padding: 22px; margin-top: 24px; }
  .path { gap: 8px; color: var(--pencil); font-size: var(--t-s); margin-bottom: 23px; }
  .permission .app { background: var(--well); padding: 16px; border-radius: 12px; margin: 12px 0 18px; gap: 12px; font-size: 15px; font-weight: 600; }
  .switch { flex: none; width: 36px; height: 22px; padding: 3px; border-radius: 11px; margin-left: auto; background: var(--faint); transition: background .2s; }
  .switch span { display: block; width: 16px; height: 16px; background: #fff; border-radius: 50%; transition: transform .22s; }
  .switch.granted { background: var(--action); }
  .switch.granted span { transform: translateX(14px); }
  .positive { font-weight: 600; gap: 6px; color: var(--ok); }
  .waiting { color: var(--carbon); }
  .support { gap: 22px; margin-top: 14px; }
  .hint { margin-top: 16px; }
  .instruction { color: var(--ink); margin: 20px 0 14px; font-size: var(--t-m); line-height: 1.9; }
  .warn { color: var(--seal); }
  kbd {
    margin: 0 1px;
    padding: 1px 5px;
    border-radius: 5px;
    background: var(--paper);
    border: 1px solid var(--rule);
    color: var(--ink);
    font-weight: 550;
    font-size: var(--t-s);
    white-space: nowrap;
  }
  button { padding: 0; border: 0; background: none; cursor: pointer; }
  .link { font-weight: 600; color: var(--carbon); }
  .link:hover { text-decoration: underline; }
  .choice { display: flex; background: var(--well); padding: 3px; border-radius: 11px; margin: 22px 0 16px; }
  .choice button { flex: 1; border-radius: 8px; height: 31px; font-weight: 550; color: var(--pencil); font-size: var(--t-s); }
  .choice button[aria-pressed=true] { background: var(--surface-raised); color: var(--carbon); box-shadow: 0 1px 4px #19213a1a; }
  footer { height: 70px; flex: none; gap: 12px; border-top: 1px solid var(--rule); }
  footer span { flex: 1; }
  footer button { height: 36px; border-radius: 10px; padding: 0 14px; font-weight: 550; }
  .back { color: var(--pencil); }
  .back:hover { background: var(--well); color: var(--ink); }
  .primary {
    display: flex;
    gap: 12px;
    align-items: center;
    justify-content: center;
    background: var(--action);
    color: #fff;
    font-weight: 600;
    padding: 0 17px;
    min-width: 102px;
    box-shadow: 0 2px 5px #3326c024, inset 0 1px .5px #ffffff30;
    transition: filter .15s, transform .15s;
  }
  .primary:hover { filter: brightness(1.08); }
  .primary:active { transform: scale(.98); }
  @media (max-height: 620px), (max-width: 520px) {
    main { padding: 0 20px; }
    header { height: 53px; }
    h1 { font-size: 21px; }
    .preview { gap: 11px; margin-top: 12px; }
    footer { height: 60px; }
    .privacy { font-size: 11px; margin-top: 12px; }
  }
</style>
