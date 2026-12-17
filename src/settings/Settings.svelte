<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "../lib/api";
  import type { AppRef, Category, CategoryColor, Environment, Settings } from "../lib/types";
  import { CATEGORY_COLORS, catColor, nextColor } from "../lib/categories";
  import Toggle from "./Toggle.svelte";
  import ShortcutRecorder from "./ShortcutRecorder.svelte";

  import { mod, modifier, shortcutKeys } from "../lib/format";
  import { separators, separatorKeys } from "../panel/selection";
  import Icon from "../panel/Icon.svelte";
  import Brand from "../guide/Brand.svelte";
  import GuidePlayer from "../guide/GuidePlayer.svelte";
  import GuideTabs from "../guide/GuideTabs.svelte";
  import HoldControl from "../guide/HoldControl.svelte";
  import type { Guide } from "../guide/guide";

  const pages = [
    { id: "paste", title: "貼り付け", icon: "keyboard" },
    { id: "history", title: "履歴と検索", icon: "history" },
    { id: "categories", title: "カテゴリ", icon: "folder" },
    { id: "privacy", title: "プライバシー", icon: "shield" },
    { id: "general", title: "一般", icon: "gear" },
  ] as const;
  let current = $state<(typeof pages)[number]>(pages[0]);
  let guide = $state<Guide>("open");
  let area = $state<HTMLElement>();
  let error = $state("");

  function navigate(page: (typeof pages)[number]) {
    current = page;
    confirming = null;
    confirmingCategory = null;
    error = "";
    if (area) area.scrollTop = 0;
  }

  let settings = $state<Settings | null>(null);
  let env = $state<Environment | null>(null);
  let recent = $state<AppRef[]>([]);
  let categories = $state<Category[]>([]);
  let newCategory = $state("");
  let categoryError = $state<string | null>(null);
  /** 削除の確認中のカテゴリ */
  let confirmingCategory = $state<number | null>(null);
  /** 色を選んでいるカテゴリ */
  let pickingColor = $state<number | null>(null);
  let confirming = $state<"unpinned" | "all" | null>(null);
  let cleared = $state<string | null>(null);

  const MAX_ITEMS = [500, 1000, 5000, 10000, 50000, 100000];
  const RETENTION = [
    { days: 0, label: "無期限" },
    { days: 1, label: "1 日" },
    { days: 7, label: "1 週間" },
    { days: 30, label: "1 か月" },
    { days: 90, label: "3 か月" },
    { days: 365, label: "1 年" },
  ];

  const isMacLike = $derived(env?.platform === "macos");
  const suggestions = $derived(recent.filter((r) => !settings?.excludedApps.some((a) => a.id === r.id)));

  async function update(patch: Partial<Settings>) {
    if (!settings) return;
    settings = await api.updateSettings({ ...settings, ...patch });
    env = await api.getEnvironment();
  }

  async function save(patch: Partial<Settings>) {
    error = "";
    try {
      await update(patch);
    } catch (e) {
      error = String(e);
    }
  }

  async function changeShortcut(accel: string): Promise<string | null> {
    try {
      await update({ shortcut: accel });
      return null;
    } catch (e) {
      return String(e);
    }
  }

  async function setLogin(v: boolean) {
    try {
      error = "";
      const enabled = await api.setLaunchAtLogin(v);
      if (env) env = { ...env, launchAtLogin: enabled };
    } catch {
      error = "ログイン時の起動を変更できませんでした。";
    }
  }

  // ---- カテゴリ ----

  async function addCategory() {
    const name = newCategory.trim();
    if (!name) return;
    try {
      await api.createCategory(name, nextColor(categories));
      newCategory = "";
      categoryError = null;
    } catch (e) {
      categoryError = String(e);
    }
  }

  async function renameCategory(c: Category, name: string) {
    if (!name.trim() || name.trim() === c.name) return;
    try {
      await api.updateCategory(c.id, name.trim(), c.color);
      categoryError = null;
    } catch (e) {
      categoryError = String(e);
    }
  }

  async function recolor(c: Category, color: CategoryColor) {
    pickingColor = null;
    await api.updateCategory(c.id, c.name, color);
  }

  async function moveCategory(i: number, delta: number) {
    const ids = categories.map((c) => c.id);
    const j = i + delta;
    if (j < 0 || j >= ids.length) return;
    [ids[i], ids[j]] = [ids[j], ids[i]];
    await api.reorderCategories(ids);
  }

  let categoryTimer: ReturnType<typeof setTimeout>;
  async function removeCategory(c: Category) {
    if (confirmingCategory !== c.id) {
      confirmingCategory = c.id;
      clearTimeout(categoryTimer);
      categoryTimer = setTimeout(() => (confirmingCategory = null), 4000);
      return;
    }
    confirmingCategory = null;
    await api.deleteCategory(c.id);
  }

  let confirmTimer: ReturnType<typeof setTimeout>;
  async function clear(kind: "unpinned" | "all") {
    if (confirming !== kind) {
      confirming = kind;
      clearTimeout(confirmTimer);
      confirmTimer = setTimeout(() => (confirming = null), 4000);
      return;
    }
    confirming = null;
    await api.clearHistory(kind === "all");
    env = await api.getEnvironment();
    cleared = kind === "all" ? "すべての履歴を消去しました" : "ピン留め・カテゴリ以外の履歴を消去しました";
  }

  // ⌘W / Ctrl+W / Esc で閉じる（常駐アプリにはメニューが無いので自前で）
  function onkeydown(e: KeyboardEvent) {
    if (e.defaultPrevented || e.isComposing) return; // ショートカット入力中などは除く
    const cmd = e.metaKey || e.ctrlKey;
    if ((cmd && e.key.toLowerCase() === "w") || e.key === "Escape") {
      e.preventDefault();
      api.closeWindow();
    }
  }

  onMount(() => {
    const load = async () => {
      [settings, env, recent, categories] = await Promise.all([
        api.getSettings(),
        api.getEnvironment(),
        api.recentSources(),
        api.listCategories(),
      ]);
    };
    load();
    const offs = [
      api.on("settings-changed", load),
      api.on("categories-changed", async () => (categories = await api.listCategories())),
    ];
    window.addEventListener("focus", load); // アクセシビリティ許可から戻ったとき
    return () => {
      clearTimeout(categoryTimer);
      clearTimeout(confirmTimer);
      offs.forEach((p) => p.then((f) => f()));
      window.removeEventListener("focus", load);
    };
  });
</script>

<svelte:window {onkeydown} />

{#if settings && env}
  <div class="shell">
    <aside>
      <div class="identity"><Brand size={32} /><strong>Hikae</strong></div>
      <nav aria-label="設定">
        {#each pages as page}
          <button aria-current={current.id === page.id ? "page" : undefined} onclick={() => navigate(page)}>
            <Icon name={page.icon} size={17} />{page.title}
          </button>
        {/each}
      </nav>
      <footer>
        <button onclick={() => api.openWelcome()} title="はじめの案内をもう一度見る"><Icon name="book" />はじめの案内</button>
        <span>Hikae {env.version}</span>
      </footer>
    </aside>

    <main bind:this={area}>
      <div class="page">
        <h1>{current.title}</h1>
        {#if error}<p class="sub warn" role="alert">{error}</p>{/if}
        {#if current.id === "paste"}
          <div class="demo">
            <GuideTabs bind:kind={guide} />
            {#key guide + settings.shortcut + settings.holdToPaste + settings.autoPaste}
              <GuidePlayer kind={guide} {settings} copy={!settings.autoPaste || !env.accessibilityGranted} direct={settings.holdToPaste && env.holdRegistered} />
            {/key}
          </div>
          <section class="controls">
            {#if guide === "open"}
              <div class="row">
                <div class="label">
                  <p>履歴を開くショートカット</p>
                  <p class="sub">クリックしてキーを変更できます。</p>
                  {#if !env.shortcutRegistered}
                    <p class="sub warn">他のアプリが使っているため登録できませんでした。別のキーに変えてください。</p>
                  {/if}
                </div>
                <ShortcutRecorder value={settings.shortcut} onchange={changeShortcut} />
              </div>
              <div class="row">
                <div class="label">
                  <p>選んだら、そのまま貼り付ける</p>
                  {#if env.platform === "macos" && !env.accessibilityGranted}
                    <p class="sub warn">
                      macOS の許可がないため、今はコピーまでしか行いません。
                      <button class="link" onclick={() => api.openWelcome("permission")}>許可する…</button>
                    </p>
                  {:else if env.platform === "macos" && !env.access.postEvents}
                    <!-- アクセシビリティだけ許可されている（macOS 27 など）。メニューの「ペースト」で貼り付ける -->
                    <p class="sub">
                      メニューの「ペースト」を使って貼り付けます。うまく貼り付けられないアプリがあるときは
                      <button class="link" onclick={() => api.requestAccessibility()}>キー入力の送信も許可する…</button>
                    </p>
                  {:else}
                    <p class="sub">オフにすると、クリップボードに入れるだけになります。</p>
                  {/if}
                </div>
                <Toggle label="選んだら、そのまま貼り付ける" checked={settings.autoPaste} onchange={(v) => save({ autoPaste: v })} />
              </div>

            {:else if guide === "quick"}
              <div class="hold">
                <HoldControl {settings} {env} onchange={(v) => update({ holdToPaste: v })} onpermission={() => api.openWelcome("permission")} />
              </div>
              <div class="row">
                <div class="label">
                  <p>パネルを開いた後も、片手で</p>
                  <p class="sub">{#each shortcutKeys(settings.shortcut) as k}<kbd>{k}</kbd>{/each} で開き、<kbd>{modifier}</kbd> を押しながら <kbd>V</kbd> で次へ。{modifier} を離すと{settings.autoPaste && env.accessibilityGranted ? "貼り付け" : "コピー"}、<kbd>Esc</kbd> で中止します。長押しがオフでも使えます。</p>
                </div>
              </div>
            {:else}
              <div class="row">
                <div class="label">
                  <p>区切りの初期設定</p>
                  <p class="sub">貼り付ける直前にも変更できます。</p>
                </div>
                <select aria-label="区切りの初期設定" value={settings.separator} onchange={(e) => save({ separator: e.currentTarget.value as Settings["separator"] })}>
                  {#each separatorKeys as key}<option value={key}>{separators[key].label}</option>{/each}
                </select>
              </div>
              <div class="row">
                <div class="label">
                  <p>離れた項目も好きな順番で</p>
                  <p class="sub"><kbd>{modifier}</kbd> ＋ クリックで追加、<kbd>Shift</kbd> ＋ <kbd>↑</kbd> <kbd>↓</kbd> で範囲選択。番号順に <kbd>Enter</kbd> で確定します。画像だけなら縦か横に連結できます。</p>
                </div>
              </div>
            {/if}
          </section>
        {:else if current.id === "history"}
          <section>
            <h2>履歴</h2>
            <div class="row">
              <div class="label">
                <p>残す件数</p>
                <p class="sub">ピン留めとカテゴリに入れた項目は数えず、消えません。いまは {env.totalClips.toLocaleString()} 件です。</p>
              </div>
              <select aria-label="残す件数" value={settings.maxItems} onchange={(e) => save({ maxItems: Number(e.currentTarget.value) })}>
                {#each MAX_ITEMS as n}<option value={n}>{n.toLocaleString()} 件</option>{/each}
              </select>
            </div>
            <div class="row">
              <div class="label">
                <p>残す期間</p>
                <p class="sub">これより前に使った項目は自動で消えます。</p>
              </div>
              <select aria-label="残す期間" value={settings.retentionDays} onchange={(e) => save({ retentionDays: Number(e.currentTarget.value) })}>
                {#each RETENTION as r}<option value={r.days}>{r.label}</option>{/each}
              </select>
            </div>
            <div class="row">
              <div class="label">
                <p>履歴を消去</p>
                {#if cleared}<p class="sub">{cleared}</p>{/if}
              </div>
              <div class="buttons">
                <button class="button" class:danger={confirming === "unpinned"} onclick={() => clear("unpinned")}>
                  {confirming === "unpinned" ? "もう一度押して消去" : "ピン留め・カテゴリ以外"}
                </button>
                <button class="button" class:danger={confirming === "all"} onclick={() => clear("all")}>
                  {confirming === "all" ? "もう一度押して消去" : "すべて"}
                </button>
              </div>
            </div>
          </section>

          <section>
            <h2>検索</h2>
            <div class="row">
              <div class="label">
                <p>画像の中の文字でも探す</p>
                <p class="sub">コピーした画像の文字を読み取ります。読み取りはこのパソコンの中で行い、外へは送りません。</p>
              </div>
              <Toggle label="画像の中の文字でも探す" checked={settings.ocr} onchange={(v) => save({ ocr: v })} />
            </div>
            <p class="promise">漢字やカタカナは読みでも探せます（「ぎじろく」で「議事録」）。</p>
          </section>

        {:else if current.id === "categories"}
          <section>
            <div class="row column">
              <div class="label">
                <p class="sub first">
                  パネルで項目を選び、{mod}K からカテゴリに追加できます。追加したものは保存期間や件数の上限を超えても残ります。
                </p>
              </div>
              <ul class="cats">
                {#each categories as c, i (c.id)}
                  <li>
                    {#if pickingColor === c.id}
                      <div class="colors" role="radiogroup" aria-label="{c.name} の色">
                        {#each CATEGORY_COLORS as col}
                          <button
                            class="swatch"
                            class:on={c.color === col.id}
                            style:background={catColor(col.id)}
                            role="radio"
                            aria-checked={c.color === col.id}
                            aria-label={col.name}
                            title={col.name}
                            onclick={() => recolor(c, col.id)}
                          ></button>
                        {/each}
                      </div>
                    {:else}
                      <button
                        class="swatch on"
                        style:background={catColor(c.color)}
                        aria-label="{c.name} の色を変える"
                        title="色を変える"
                        onclick={() => (pickingColor = c.id)}
                      ></button>
                    {/if}
                    <input
                      class="name"
                      value={c.name}
                      maxlength="24"
                      aria-label="カテゴリの名前"
                      onchange={(e) => renameCategory(c, e.currentTarget.value)}
                      onkeydown={(e) => e.key === "Enter" && e.currentTarget.blur()}
                    />
                    <span class="count">{c.count.toLocaleString()} 件</span>
                    <span class="order">
                      <button class="mini" aria-label="上へ" disabled={i === 0} onclick={() => moveCategory(i, -1)}>↑</button>
                      <button class="mini" aria-label="下へ" disabled={i === categories.length - 1} onclick={() => moveCategory(i, 1)}>↓</button>
                    </span>
                    <button class="button small" class:danger={confirmingCategory === c.id} onclick={() => removeCategory(c)}>
                      {confirmingCategory === c.id ? "もう一度押して削除" : "削除"}
                    </button>
                  </li>
                {/each}
                <li class="add">
                  <input
                    class="name"
                    bind:value={newCategory}
                    maxlength="24"
                    placeholder="新しいカテゴリの名前"
                    aria-label="新しいカテゴリの名前"
                    onkeydown={(e) => !e.isComposing && e.key === "Enter" && addCategory()}
                  />
                  <button class="button small" disabled={!newCategory.trim()} onclick={addCategory}>追加</button>
                </li>
              </ul>
              {#if categoryError}<p class="sub warn">{categoryError}</p>{/if}
              {#if categories.length}
                <p class="sub">カテゴリを削除しても、中の項目は履歴に残ります。</p>
              {/if}
            </div>
          </section>

        {:else if current.id === "privacy"}
          <section>
            <h2>履歴に残すもの</h2>
            <div class="row">
              <div class="label">
                <p>記録を一時停止</p>
                <p class="sub">画面共有の前などに。{isMacLike ? "メニューバー" : "タスクトレイ"}からも切り替えられます。</p>
              </div>
              <Toggle label="記録を一時停止" checked={settings.paused} onchange={(v) => save({ paused: v })} />
            </div>
            <div class="row">
              <div class="label">
                <p>パスワードなどを記録しない</p>
                <p class="sub">パスワード管理アプリが「機密」として扱うコピーを残しません。</p>
              </div>
              <Toggle label="パスワードなどを記録しない" checked={settings.skipConcealed} onchange={(v) => save({ skipConcealed: v })} />
            </div>
            <div class="row column">
              <div class="label">
                <p>記録しないアプリ</p>
                <p class="sub">これらのアプリでコピーしたものは、中身を読まずに無視します。</p>
              </div>
              <ul class="apps">
                {#each settings.excludedApps as app (app.id)}
                  <li>
                    <span>{app.name}</span>
                    <button
                      class="remove"
                      aria-label="{app.name} を外す"
                      onclick={() => save({ excludedApps: settings!.excludedApps.filter((a) => a.id !== app.id) })}
                    >×</button>
                  </li>
                {:else}
                  <li class="none">なし</li>
                {/each}
              </ul>
              {#if suggestions.length}
                <p class="sub add-label">最近コピーしたアプリから追加</p>
                <div class="suggest">
                  {#each suggestions as app (app.id)}
                    <button class="chip" onclick={() => save({ excludedApps: [...settings!.excludedApps, app] })}>+ {app.name}</button>
                  {/each}
                </div>
              {/if}
            </div>
            <p class="promise">
              履歴はこのパソコンの中だけに保存され、外部には送信されません。Hikae はインターネットに接続しません。
            </p>
          </section>

        {:else}
          <section>
            <h2>起動</h2>
            <div class="row">
              <div class="label"><p>ログイン時に起動</p><p class="sub">次回から{isMacLike ? "メニューバー" : "タスクトレイ"}に常駐します。</p></div>
              <Toggle label="ログイン時に起動" checked={env.launchAtLogin} onchange={setLogin} />
            </div>
          </section>
          {#if isMacLike}
            <section>
              <h2>見た目</h2>
              <div class="row">
                <div class="label">
                  <p>すりガラス</p>
                  <p class="sub">パネルと設定の背景を半透明にして、後ろの画面をぼかして見せます。</p>
                </div>
                <Toggle label="すりガラス" checked={settings.glass} onchange={(v) => save({ glass: v })} />
              </div>
            </section>
          {/if}

          <section>
            <h2>使い方</h2>
            <div class="row">
              <div class="label"><p>操作を試す</p><p class="sub">見本を使って、貼り付けまで練習できます。</p></div>
              <button class="button" onclick={() => api.openWelcome("try")}>練習を開く</button>
            </div>
            <div class="row">
              <div class="label"><p>パネルのショートカット</p></div>
              <button class="button" onclick={() => navigate(pages[0])}>操作デモを見る</button>
            </div>
          </section>
        {/if}
      </div>
    </main>
  </div>
{/if}

<style>
  .shell { display: flex; height: 100%; }
  aside { display: flex; flex-direction: column; flex: none; width: 176px; padding: 24px 12px 16px; border-right: 1px solid var(--rule); }
  .identity { display: flex; align-items: center; gap: 10px; margin: 0 10px 24px; font-size: 19px; letter-spacing: -.025em; }
  nav { display: flex; flex-direction: column; gap: 4px; }
  aside button {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 12px;
    height: 36px;
    text-align: left;
    color: var(--pencil);
    background: none;
    font-weight: 500;
    border: none;
    border-radius: 9px;
    white-space: nowrap;
    cursor: pointer;
  }
  aside button:hover { background: var(--hover); }
  aside button[aria-current] { color: var(--carbon); background: var(--select); font-weight: 650; }
  footer { display: grid; gap: 8px; margin-top: auto; }
  footer span { margin-left: 12px; color: var(--faint); font-size: 11px; }
  main { flex: 1; min-width: 0; overflow-y: auto; background: var(--sheet); }
  .page { max-width: 620px; margin: 0 auto; padding: 24px 28px; }
  h1 { margin: 0 0 16px; font-size: 21px; letter-spacing: -.025em; font-weight: 680; }
  .demo { display: grid; gap: 14px; }
  section {
    margin-top: 16px;
    padding: 0 16px;
    background: var(--paper);
    border-radius: 14px;
    border: .75px solid var(--rule);
  }
  section + section { margin-top: 18px; }
  h2 { font-size: var(--t-s); margin: 14px 0 0; color: var(--pencil); font-weight: 600; }
  kbd { border-radius: 4px; display: inline-block; padding: 0 4px; line-height: 17px; font-size: var(--t-xs); background: var(--well); color: var(--ink); margin: 0 1px; }
  .hold { padding: 14px 0; border-bottom: 1px solid var(--rule); }
  .row:last-child { border: 0; }
  .label > p:first-child:not(.sub) { font-weight: 550; }
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 24px;
    padding: 14px 0;
    border-bottom: 1px solid var(--rule);
  }
  .row.column {
    flex-direction: column;
    align-items: stretch;
    gap: 10px;
  }
  .label p {
    margin: 0;
  }
  .sub {
    margin-top: 2px !important;
    font-size: var(--t-s);
    color: var(--pencil);
    line-height: 1.65;
  }
  .warn {
    color: var(--seal);
  }
  .link {
    border: 0;
    background: none;
    padding: 0;
    color: var(--carbon);
    font-weight: 600;
    cursor: pointer;
  }

  select,
  .button,
  .chip {
    height: 28px;
    padding: 0 10px;
    border: 1px solid var(--rule);
    border-radius: 7px;
    background: var(--surface-raised);
    color: var(--ink);
    font: inherit;
    font-size: var(--t-s);
    cursor: pointer;
  }
  select {
    min-width: 132px;
  }
  .buttons {
    display: flex;
    gap: 8px;
  }
  .button.danger {
    border-color: var(--seal);
    background: var(--seal);
    color: #fff;
  }

  .apps {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .apps li {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    height: 26px;
    padding: 0 4px 0 10px;
    border-radius: 13px;
    background: var(--well);
    font-size: var(--t-s);
  }
  .apps li.none {
    padding-right: 10px;
    color: var(--pencil);
  }
  .remove {
    width: 20px;
    height: 20px;
    border: 0;
    border-radius: 50%;
    background: none;
    color: var(--pencil);
    cursor: pointer;
  }
  .remove:hover {
    background: var(--hover);
    color: var(--ink);
  }
  .add-label {
    margin: 4px 0 0 !important;
  }
  .suggest {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .chip {
    height: 26px;
    border-style: dashed;
    border-radius: 13px;
    color: var(--pencil);
  }
  .chip:hover {
    color: var(--carbon);
    border-color: var(--carbon);
  }

  /* カテゴリ */
  .first {
    margin-top: 0 !important;
  }
  .cats {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .cats li {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 6px 0;
  }
  .colors {
    display: flex;
    gap: 3px;
  }
  .swatch {
    flex: none;
    width: 14px;
    height: 14px;
    padding: 0;
    border: 0;
    border-radius: 4px;
    cursor: pointer;
  }
  .colors .swatch:not(.on) {
    opacity: 0.45;
  }
  .colors .swatch.on {
    box-shadow: 0 0 0 2px var(--surface), 0 0 0 3.5px var(--faint);
  }
  .swatch:hover {
    opacity: 1 !important;
  }
  .name {
    flex: 1;
    min-width: 0;
    height: 28px;
    padding: 0 8px;
    border: 1px solid transparent;
    border-radius: 6px;
    background: none;
    color: var(--ink);
    font: inherit;
  }
  .name:hover,
  .add .name {
    border-color: var(--rule);
  }
  .name:focus {
    border-color: var(--carbon);
    outline: 0;
    box-shadow: 0 0 0 3px var(--carbon-soft);
  }
  .count {
    flex: none;
    font-size: var(--t-s);
    color: var(--pencil);
    font-feature-settings: "tnum" 1;
  }
  .order {
    display: flex;
  }
  .mini {
    width: 22px;
    height: 22px;
    border: 0;
    border-radius: 5px;
    background: none;
    color: var(--pencil);
    cursor: pointer;
  }
  .mini:hover:not(:disabled) {
    background: var(--hover);
    color: var(--ink);
  }
  .mini:disabled {
    opacity: 0.3;
    cursor: default;
  }
  .button.small {
    height: 26px;
    padding: 0 9px;
  }
  .button:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .add {
    padding-left: 0;
  }

  .promise {
    margin: 12px 0 14px;
    font-size: var(--t-s);
    color: var(--pencil);
    line-height: 1.6;
  }
  @media (max-width: 680px) {
    .shell { flex-direction: column; }
    aside { flex-direction: row; width: 100%; padding: 8px 12px; border: none; border-bottom: 1px solid var(--rule); overflow: auto; }
    .identity, footer { display: none; }
    nav { flex-direction: row; gap: 3px; margin: auto; }
    nav button { font-size: 12px; padding: 0 10px; gap: 4px; height: 32px; }
    .page { padding: 16px 20px; }
    .row { gap: 12px; }
  }
  @media (max-width: 539px) {
    nav :global(svg) { display: none; }
    nav button { padding: 0 8px; }
    .buttons { gap: 4px; flex-wrap: wrap; }
    .colors { gap: 5px; }
  }
</style>
