<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { api } from "../lib/api";
  import type { Category, ClipDetail, ClipSummary, Environment, Filter, GlassShape, PanelShown, Separator, Settings } from "../lib/types";
  import { colorFormats, isMac, mod, modifier, shortcutKeys } from "../lib/format";
  import { emptySelection, extendRange, moveEntry, nextIndex, toggleEntry } from "./selection";
  import { tokenize } from "../lib/highlight";
  import { applicableTransforms } from "../lib/transforms";
  import { catColor, nextColor } from "../lib/categories";
  import { GAP, HEADER_H, LIST_W, MARGIN, PANEL_H, POP_W } from "./layout";
  import ClipRow from "./ClipRow.svelte";
  import BatchPreview from "./BatchPreview.svelte";
  import Popover from "./Popover.svelte";
  import Icon, { type IconName } from "./Icon.svelte";
  import ActionMenu, { type Action, type ActionGroup } from "./ActionMenu.svelte";

  const PAGE = 60;
  const UNDO_MS = 5000;
  const del = isMac ? "⌫" : "Del";

  /** 絞り込みのタブ。種類（自動）と、利用者が作ったカテゴリ */
  type Tab = { filter: Filter; label: string; icon?: IconName; color?: string };

  let query = $state("");
  let filter = $state<Filter>("all");
  let items = $state<ClipSummary[]>([]);
  let categories = $state<Category[]>([]);
  let selected = $state(0);
  let detail = $state<ClipDetail | null>(null);
  let env = $state<Environment | null>(null);
  let settings = $state<Settings | null>(null);
  let loaded = $state(false);
  /** パネルが見えているか（隠れている間は描画も更新もしない） */
  let visible = $state(false);
  let side = $state<"right" | "left">("right");
  let flow = $state<PanelShown["flow"]>("down");
  let listHeight = $state(PANEL_H);
  let listTop = $state(0);
  let session = 0;
  let opening = false;
  let quick = $state(false);
  let pendingSteps = 0;
  let released = false;
  /** 呼び出しキーで送っているときの表示（キーと、離すと確定する修飾キー）。⌘V の片手操作では null */
  let cycleKeys = $state<{ key: string; hold: string } | null>(null);
  let busy = $state(false);
  let multi = $state(false);
  let selection = $state(emptySelection());
  let separator = $state<Separator>("line");
  let horizontal = $state(false);
  let rangeOrigin = 0;
  const order = $derived(new Map(selection.entries.map((entry, i) => [entry.id, i + 1])));
  let mode = $state<"view" | "menu" | "edit" | "newcat">("view");
  let editing = $state("");
  let newCatName = $state("");
  let cmdHeld = $state(false);
  /** 取り消せる削除（パネルを閉じるか 5 秒たつと確定） */
  let pendingDelete = $state<{ clip: ClipSummary; timer: ReturnType<typeof setTimeout> } | null>(null);
  /** 一行のお知らせ（カテゴリに入れた、など） */
  let notice = $state<string | null>(null);
  let exhausted = false;

  let searchEl = $state<HTMLInputElement>();
  let listEl = $state<HTMLUListElement>();
  let tabsEl = $state<HTMLElement>();
  let panelEl = $state<HTMLElement>();
  let popEl = $state<HTMLElement>();
  let editorEl = $state<HTMLTextAreaElement>();
  let newCatEl = $state<HTMLInputElement>();
  let arrowEl = $state<HTMLElement>();
  let popTop = $state(0);
  let arrowY = $state(24);
  /** タブが右にはみ出している（右端をぼかして続きがあることを示す） */
  let tabsMore = $state(false);

  const tokens = $derived(tokenize(query));
  /** すりガラス（macOS）。ぼかしは OS が後ろに敷くので、カードの形を伝える */
  const glass = $derived(isMac && !!settings?.glass);
  const tabs = $derived<Tab[]>([
    { filter: "all", label: "すべて" },
    { filter: "pinned", label: "ピン留め", icon: "pin" },
    { filter: "image", label: "画像", icon: "image" },
    { filter: "url", label: "リンク", icon: "url" },
    { filter: "color", label: "色", icon: "color" },
    ...categories.map((c): Tab => ({ filter: `cat:${c.id}`, label: c.name, color: catColor(c.color) })),
  ]);
  const activeTab = $derived(tabs.find((t) => t.filter === filter) ?? tabs[0]);
  const catById = $derived(new Map(categories.map((c) => [c.id, { name: c.name, color: catColor(c.color) }])));
  const current = $derived(items[selected] ?? null);
  // 再読み込みで同じ項目のオブジェクトが作り直されても反応しないよう、ID だけを見る
  const currentId = $derived(current?.id ?? null);
  const editableText = $derived(detail && detail.kind !== "image" && detail.id === currentId ? detail.text : null);
  const needsAccessibility = $derived(
    !!env && env.platform === "macos" && !env.accessibilityGranted && !!settings?.autoPaste,
  );
  /** ↵ で起きること。許可が無い・自動貼り付けがオフならコピーだけ */
  const pasteLabel = $derived(settings && !settings.autoPaste ? "コピー" : needsAccessibility ? "コピー" : "貼り付け");
  /** 行に出すカテゴリの付箋（そのカテゴリのタブを見ているときは出さない） */
  const tagFor = (c: ClipSummary) =>
    c.categoryId != null && filter !== `cat:${c.categoryId}` ? (catById.get(c.categoryId) ?? null) : null;

  // ---- 読み込み ----

  let request = 0;
  async function load(reset = false) {
    const id = ++request;
    const keepId = reset ? null : current?.id;
    const rows = await api.listClips(query, filter, 0, PAGE);
    if (id !== request) return;
    items = rows.filter((r) => r.id !== pendingDelete?.clip.id);
    exhausted = rows.length < PAGE;
    loaded = true;
    const kept = keepId != null ? items.findIndex((c) => c.id === keepId) : -1;
    selected = kept >= 0 ? kept : 0;
    if (reset) {
      rangeOrigin = 0;
      selection = { entries: selection.entries, anchor: null };
    }
    if (reset && listEl) listEl.scrollTop = 0;
  }

  let loadingMore = false;
  async function loadMore() {
    if (exhausted || loadingMore) return;
    loadingMore = true;
    const id = request;
    const rows = await api.listClips(query, filter, items.length, PAGE);
    loadingMore = false;
    if (id !== request) return;
    const existing = new Set(items.map((c) => c.id));
    items = [...items, ...rows.filter((r) => r.id !== pendingDelete?.clip.id && !existing.has(r.id))];
    exhausted = rows.length < PAGE;
  }

  async function loadCategories() {
    categories = await api.listCategories();
    // 見ていたカテゴリが消えたら「すべて」へ
    if (filter.startsWith("cat:") && !categories.some((c) => `cat:${c.id}` === filter)) {
      filter = "all";
      load(true);
    }
  }

  async function refreshDetail() {
    if (currentId == null) return;
    const d = await api.getClip(currentId);
    if (d && d.id === currentId) detail = d;
  }

  // 選択が変わったら本文全体を取得（一覧には先頭しか持たない）
  let detailRequest = 0;
  $effect(() => {
    const id = currentId;
    const req = ++detailRequest;
    untrack(() => {
      if (mode !== "view" && mode !== "newcat") mode = "view";
    });
    if (id == null) {
      detail = null;
      return;
    }
    api.getClip(id).then((d) => {
      if (req === detailRequest) detail = d;
    });
  });

  let searchTimer: ReturnType<typeof setTimeout>;
  function onInput() {
    cancelQuick();
    clearTimeout(searchTimer);
    searchTimer = setTimeout(() => load(true), 50);
  }

  function rowEl(i: number) {
    return listEl?.querySelector<HTMLElement>(`[data-index="${i}"]`) ?? null;
  }

  async function select(i: number, scroll = true) {
    if (!items.length) return;
    selected = Math.max(0, Math.min(i, items.length - 1));
    if (scroll) {
      rangeOrigin = selected;
      clearTimeout(hoverTimer);
      await tick();
      rowEl(selected)?.scrollIntoView({ block: "nearest" });
    }
    if (selected > items.length - 10) loadMore();
  }

  // ---- タブ（種類・カテゴリ） ----

  async function setFilter(f: Filter) {
    if (f === filter) return;
    cancelQuick();
    filter = f;
    await load(true);
    await tick();
    tabsEl?.querySelector(".tab.on")?.scrollIntoView({ block: "nearest", inline: "nearest" });
  }

  function onTabsScroll() {
    if (tabsEl) tabsMore = tabsEl.scrollLeft + tabsEl.clientWidth < tabsEl.scrollWidth - 2;
  }

  $effect(() => {
    tabs.length;
    mode;
    tick().then(onTabsScroll);
  });

  function cycleTab(delta: number) {
    const i = tabs.findIndex((t) => t.filter === filter);
    setFilter(tabs[(i + delta + tabs.length) % tabs.length].filter);
  }

  async function startNewCategory() {
    newCatName = "";
    mode = "newcat";
    await tick();
    newCatEl?.focus();
  }

  async function submitNewCategory() {
    const name = newCatName.trim();
    if (!name) return cancelNewCategory();
    try {
      const id = await api.createCategory(name, nextColor(categories));
      mode = "view";
      await loadCategories();
      await setFilter(`cat:${id}`);
      say(`「${name}」を作りました。項目を入れるには ${mod}K`);
    } catch (e) {
      say(String(e));
    }
    searchEl?.focus();
  }

  function cancelNewCategory() {
    mode = "view";
    searchEl?.focus();
  }

  function onNewCatKey(e: KeyboardEvent) {
    if (e.isComposing || e.keyCode === 229) return;
    if (e.key === "Enter") {
      e.preventDefault();
      submitNewCategory();
    } else if (e.key === "Escape") {
      e.preventDefault();
      cancelNewCategory();
    }
  }

  /** 選んでいる項目をカテゴリに入れる・外す */
  async function setCategory(categoryId: number | null) {
    const clip = current;
    if (!clip) return;
    await api.setClipCategory(clip.id, categoryId);
    const name = categoryId != null ? categories.find((c) => c.id === categoryId)?.name : null;
    say(name ? `「${name}」に入れました` : "カテゴリから外しました");
  }

  async function createAndAssign(name: string) {
    const clip = current;
    if (!clip) return;
    try {
      const id = await api.createCategory(name, nextColor(categories));
      await api.setClipCategory(clip.id, id);
      await loadCategories();
      say(`「${name}」を作って入れました`);
    } catch (e) {
      say(String(e));
    }
  }

  let noticeTimer: ReturnType<typeof setTimeout>;
  function say(text: string) {
    notice = text;
    clearTimeout(noticeTimer);
    noticeTimer = setTimeout(() => (notice = null), 2600);
  }

  // ---- 吹き出しの位置（選んでいる行を指す） ----

  function placePopover() {
    if (!panelEl || !popEl) return;
    const panelTop = panelEl.getBoundingClientRect().top - listTop;
    const row = rowEl(selected)?.getBoundingClientRect();
    let center = row ? row.top + row.height / 2 - panelTop : HEADER_H + 16;
    const list = listEl?.getBoundingClientRect();
    if (list) center = Math.max(list.top - panelTop + 10, Math.min(list.bottom - panelTop - 10, center));
    const h = popEl.offsetHeight;
    const top = Math.max(0, Math.min(PANEL_H - h, center - 26));
    popTop = top;
    arrowY = Math.max(16, Math.min(h - 16, center - top));
    tick().then(syncGlass);
  }

  // ---- すりガラスの形（macOS）: 一覧と吹き出しのカードの形を OS に伝え、同じ形にガラスを敷く ----

  let glassSent = "";
  function syncGlass() {
    if (!glass || !visible || !panelEl) return;
    const radius = parseFloat(getComputedStyle(panelEl).borderTopLeftRadius) || 0;
    const card = (el: Element) => {
      const b = el.getBoundingClientRect();
      return { x: b.left, y: b.top, w: b.width, h: b.height, r: radius };
    };
    const shape: GlassShape = { cards: [card(panelEl)], arrow: null };
    if (popEl?.isConnected) {
      shape.cards.push(card(popEl));
      if (arrowEl?.isConnected) {
        // 三角の底辺を吹き出しに 1px 食い込ませて、継ぎ目を出さない
        const a = arrowEl.getBoundingClientRect();
        const mid = a.top + a.height / 2;
        shape.arrow =
          side === "right"
            ? [[a.right + 1, a.top], [a.left, mid], [a.right + 1, a.bottom]]
            : [[a.left - 1, a.top], [a.right, mid], [a.left - 1, a.bottom]];
      }
    }
    const json = JSON.stringify(shape);
    if (json === glassSent) return;
    glassSent = json;
    api.setGlassShape(shape);
  }

  $effect(() => {
    // 開いた・左右が入れ替わった・吹き出しが出た / 消えた・すりガラスを切り替えた
    if (!glass) {
      glassSent = "";
      return;
    }
    visible;
    side;
    current;
    detail;
    tick().then(syncGlass);
  });

  $effect(() => {
    // 選択・中身・状態が変わったら置き直す
    selected;
    multi;
    flow;
    listTop;
    quick;
    notice;
    detail;
    mode;
    items.length;
    tick().then(placePopover);
  });

  $effect(() => {
    if (!popEl) return;
    const ro = new ResizeObserver(() => placePopover());
    ro.observe(popEl);
    return () => ro.disconnect();
  });

  // ---- 操作 ----

  function cancelQuick() {
    quick = false;
    cycleKeys = null;
    released = false;
    pendingSteps = 0;
  }

  function clearSelection() {
    if (busy) {
      close();
      return;
    }
    multi = false;
    selection = emptySelection();
    rangeOrigin = selected;
    searchEl?.focus();
  }

  function enterSelection() {
    cancelQuick();
    mode = "view";
    multi = true;
    cmdHeld = false;
    clearTimeout(hoverTimer);
    searchEl?.focus();
  }

  function togglePicked(clip: ClipSummary) {
    if (busy) return;
    enterSelection();
    selection = toggleEntry(selection, clip);
  }

  function rangeTo(index: number, byMouse = false) {
    if (!items.length) return;
    const to = Math.max(0, Math.min(items.length - 1, index));
    enterSelection();
    selection = extendRange(selection, items, byMouse ? rangeOrigin : selected, to);
    select(to);
  }

  function onRow(i: number, e: MouseEvent) {
    if (busy) return;
    if (e.shiftKey) {
      rangeTo(i, true);
    } else if (multi || (isMac ? e.metaKey : e.ctrlKey)) {
      select(i, false);
      rangeOrigin = i;
      togglePicked(items[i]);
    } else {
      activate(i);
    }
  }

  function leave() {
    visible = false;
    opening = false;
    busy = false;
    session = 0;
    request++;
    cancelQuick();
    multi = false;
    selection = emptySelection();
    cmdHeld = false;
    clearTimeout(searchTimer);
    clearTimeout(hoverTimer);
    lastMouse = null;
    commitDelete();
  }

  /** 書き込みに失敗しても、パネルや選択を消さずに再試行できるようにする。 */
  async function deliver(action: () => Promise<void>) {
    if (!visible || busy) return;
    const token = session;
    cancelQuick();
    busy = true;
    clearTimeout(hoverTimer);
    try {
      await action();
      if (session === token) leave();
    } catch (e) {
      if (session !== token) return;
      busy = false;
      say(String(e));
      await tick();
      if (session === token && mode === "view") searchEl?.focus();
    }
  }

  function clipRef({ id, createdAt }: ClipSummary) {
    return { id, createdAt };
  }

  function activate(i: number, how: "paste" | "copy" = "paste") {
    const clip = items[i];
    if (clip) deliver(() => api.useClip(clipRef(clip), how, session));
  }

  function confirmSelection(how: "paste" | "copy") {
    const entries = selection.entries;
    if (!entries.length) return say("貼り付ける項目を選んでください");
    if (entries.length === 1) return deliver(() => api.useClip(clipRef(entries[0]), how, session));
    const refs = entries.map(clipRef);
    deliver(() => api.useClips(refs, separator, horizontal, how, session));
  }

  function pasteText(text: string, how: "paste" | "copy" = "paste") {
    deliver(() => api.pasteText(text, how, session));
  }

  function openUrl(url: string) {
    deliver(() => api.openUrl(url));
  }

  async function close() {
    leave();
    await api.hidePanel();
  }

  // 片手操作中は V を離しても選択を維持し、⌘ / Ctrl を離した瞬間に 1 回だけ確定する。
  function stepQuick() {
    if (!quick) {
      quick = true;
      api.watchRelease(session);
    }
    if (opening) {
      pendingSteps++;
      return;
    }
    if (items.length) select(nextIndex(selected, items.length));
  }

  // 呼び出しキー（⇧⌘V など）を押したまま、もう一度押すたびに次の候補へ。修飾キーを離すと貼り付け。
  function cycle(token: number) {
    if (token !== session || busy || multi || mode !== "view") return;
    if (!quick && settings) {
      const keys = shortcutKeys(settings.shortcut);
      const mods = keys.slice(0, -1);
      const main = mods.filter((m) => m !== "⇧" && m !== "Shift");
      cycleKeys = { key: keys[keys.length - 1], hold: (main.length ? main : mods).join(isMac ? "" : "+") };
    }
    stepQuick();
  }

  function releaseQuick(token: number) {
    if (!quick || token !== session || busy || multi || mode !== "view") return;
    if (opening) {
      released = true;
      return;
    }
    cancelQuick();
    if (visible && current) activate(selected);
    else if (visible) close();
  }

  function togglePin() {
    if (current) api.togglePin(current.id);
  }

  function remove() {
    const clip = current;
    if (!clip) return;
    commitDelete();
    const index = selected;
    items = items.filter((c) => c.id !== clip.id);
    selected = Math.min(index, Math.max(0, items.length - 1));
    pendingDelete = { clip, timer: setTimeout(commitDelete, UNDO_MS) };
  }

  function commitDelete() {
    if (!pendingDelete) return;
    clearTimeout(pendingDelete.timer);
    api.deleteClip(pendingDelete.clip.id);
    pendingDelete = null;
  }

  async function undoDelete() {
    if (!pendingDelete) return;
    clearTimeout(pendingDelete.timer);
    const id = pendingDelete.clip.id;
    pendingDelete = null;
    await load();
    const i = items.findIndex((c) => c.id === id);
    if (i >= 0) select(i);
  }

  async function startEditing() {
    if (editableText == null) return;
    editing = editableText;
    mode = "edit";
    await tick();
    editorEl?.focus();
    editorEl?.setSelectionRange(editorEl.value.length, editorEl.value.length);
  }

  function backToList() {
    mode = "view";
    tick().then(() => searchEl?.focus());
  }

  function openMenu() {
    if (current && !multi) mode = "menu";
  }

  async function resume() {
    if (settings) settings = await api.updateSettings({ ...settings, paused: false });
  }

  // 選んでいる項目でできること（種類によって変わる）
  const actionGroups = $derived.by((): ActionGroup[] => {
    if (!current) return [];
    const text = editableText;
    const groups: ActionGroup[] = [
      [
        { id: "paste", label: pasteLabel, keys: "↵", run: () => activate(selected) },
        ...(pasteLabel === "貼り付け"
          ? [{ id: "copy", label: "コピーだけする", keys: `${mod}↵`, run: () => activate(selected, "copy") }]
          : []),
        { id: "multi", label: "まとめて貼り付ける項目に追加", keys: "⇧↵", run: () => current && togglePicked(current) },
        ...(text != null ? [{ id: "edit", label: "編集してから使う", keys: `${mod}E`, run: startEditing }] : []),
      ],
    ];
    const special: ActionGroup = [];
    if (current.kind === "url" && text) {
      special.push({ id: "open", label: "ブラウザで開く", keys: `${mod}O`, run: () => openUrl(text) });
    }
    if (current.kind === "image" && detail?.ocr) {
      const ocr = detail.ocr;
      special.push({ id: "ocr", label: `画像の中の文字を${pasteLabel}`, preview: ocr, run: () => pasteText(ocr) });
    }
    if (current.kind === "color" && text) {
      const c = colorFormats(text);
      if (c) {
        for (const [name, value] of [["HEX", c.hex], ["RGB", c.rgb], ["HSL", c.hsl], ["OKLCH", c.oklch]]) {
          if (value !== text) special.push({ id: `color-${name}`, label: `${name} にする`, preview: value, run: () => pasteText(value) });
        }
      }
    }
    if (current.kind === "text" && text) {
      for (const t of applicableTransforms(text)) {
        const result = t.apply(text);
        special.push({ id: t.id, label: t.label, preview: result, run: () => pasteText(result) });
      }
    }
    groups.push(special);
    // カテゴリ（今入っているものには ✓。もう一度選ぶと外す）
    const cats: Action[] = categories.map((c) => {
      const inIt = current.categoryId === c.id;
      return {
        id: `cat-${c.id}`,
        label: inIt ? `「${c.name}」から外す` : `「${c.name}」に入れる`,
        dot: catColor(c.color),
        checked: inIt,
        run: () => setCategory(inIt ? null : c.id),
      };
    });
    cats.push({
      id: "cat-new",
      label: "新しいカテゴリに入れる…",
      prompt: "新しいカテゴリの名前",
      run: (name) => name && createAndAssign(name),
    });
    groups.push(cats);
    groups.push([
      { id: "pin", label: current.pinned ? "ピン留めを外す" : "ピン留めする", keys: `${mod}P`, run: togglePin },
      { id: "delete", label: "削除", keys: `${mod}${del}`, danger: true, run: remove },
    ]);
    return groups;
  });

  /** ⌘K で入力した名前のカテゴリが無ければ「作って入れる」を出す */
  function menuExtra(text: string): Action | null {
    if (!text || categories.some((c) => c.name === text)) return null;
    return { id: "cat-create", label: `「${text}」を新しいカテゴリにして入れる`, run: () => createAndAssign(text) };
  }

  async function onShown(payload: PanelShown) {
    clearTimeout(searchTimer);
    clearTimeout(hoverTimer);
    clearTimeout(noticeTimer);
    session = payload.session ?? session + 1;
    const token = session;
    opening = true;
    busy = false;
    cmdHeld = false;
    cancelQuick();
    quick = !!payload.quick;
    multi = false;
    selection = emptySelection();
    horizontal = false;
    rangeOrigin = 0;
    side = payload.side;
    flow = payload.flow ?? "down";
    listHeight = payload.listHeight ?? PANEL_H;
    listTop = payload.listTop ?? 0;
    query = "";
    filter = "all";
    mode = "view";
    notice = null;
    // まず一覧を表示する。押し続けた V の入力と、読み込み中に離された修飾キーも取りこぼさない。
    const [e, s, c] = await Promise.all([api.getEnvironment(), api.getSettings(), api.listCategories(), load(true)]);
    if (session !== token || !opening) return;
    env = e;
    settings = s;
    separator = s.separator;
    categories = c;
    visible = true;
    opening = false;
    if (quick && items.length && pendingSteps) select(pendingSteps % items.length);
    if (released) return releaseQuick(token);
    await tick();
    if (session !== token) return;
    if (tabsEl) tabsEl.scrollLeft = 0;
    searchEl?.focus();
    if (import.meta.env.DEV) {
      setTimeout(() => {
        const active = document.activeElement?.tagName.toLowerCase();
        api.logFromUi(`shown items=${items.length} hasFocus=${document.hasFocus()} active=${active} side=${side}`);
      }, 300);
    }
  }

  function onkeydown(e: KeyboardEvent) {
    // メニューの確定で同じ Enter がパネルにも届く。処理済みのキーは再利用しない。
    if (e.defaultPrevented || (!visible && !opening)) return;
    const cmd = isMac ? e.metaKey : e.ctrlKey;
    const k = e.key;
    if (k === (isMac ? "Meta" : "Control")) cmdHeld = true;
    if (e.isComposing || e.keyCode === 229) {
      cancelQuick();
      return;
    }
    if (mode === "menu" || mode === "newcat") return;
    if (busy) {
      e.preventDefault();
      if (k === "Escape") close();
      return;
    }
    if (mode === "edit") {
      if (cmd && k === "Enter") {
        e.preventDefault();
        pasteText(editing, e.shiftKey ? "copy" : "paste");
      } else if (k === "Escape") {
        e.preventDefault();
        backToList();
      }
      return;
    }

    // 検索語や編集中のテキストがあれば通常の貼り付けを優先する。
    if (cmd && !e.altKey && !e.shiftKey && (k.toLowerCase() === "v" || e.code === "KeyV") && !multi && !query) {
      e.preventDefault();
      if (!e.repeat) stepQuick();
      return;
    }
    if (quick && !["Meta", "Control", "Shift", "Alt"].includes(k)) cancelQuick();
    if (opening && k !== "Escape") return;

    if (k === "ArrowDown" || k === "ArrowUp" || (isMac && e.ctrlKey && (k === "n" || k === "p"))) {
      e.preventDefault();
      const down = k === "ArrowDown" || k === "n";
      const delta = down !== (flow === "up") ? 1 : -1;
      const index = cmd ? (delta === 1 ? items.length - 1 : 0) : selected + delta;
      if (e.shiftKey) rangeTo(index);
      else {
        if (multi) selection = { entries: selection.entries, anchor: null };
        select(index);
      }
    } else if (k === "PageDown" || k === "PageUp") {
      e.preventDefault();
      const index = selected + ((k === "PageDown") !== (flow === "up") ? 8 : -8);
      if (e.shiftKey) rangeTo(index);
      else select(index);
    } else if (k === "Tab") {
      e.preventDefault();
      cycleTab(e.shiftKey ? -1 : 1);
    } else if ((k === "Enter" && e.shiftKey) || (k === " " && !cmd && !e.altKey && !query)) {
      e.preventDefault();
      if (!e.repeat && current) togglePicked(current);
    } else if (k === "Enter") {
      e.preventDefault();
      if (e.repeat) return;
      if (multi) confirmSelection(cmd ? "copy" : "paste");
      else activate(selected, cmd ? "copy" : "paste");
    } else if (cmd && /^[1-9]$/.test(k)) {
      e.preventDefault();
      const index = Number(k) - 1;
      if (multi) {
        if (!e.repeat && items[index]) togglePicked(items[index]);
      } else activate(index);
    } else if (cmd && k === ",") {
      e.preventDefault();
      api.openSettings();
    } else if (k === "Escape") {
      e.preventDefault();
      if (multi) {
        clearSelection();
      } else if (query) {
        query = "";
        onInput();
      } else if (filter !== "all") {
        setFilter("all");
      } else {
        close();
      }
    } else if (multi) {
      // 履歴そのものを削除しない。Backspace は選択から外すだけ。
      if (!query && (k === "Backspace" || k === "Delete")) {
        e.preventDefault();
        if (current && order.has(current.id)) togglePicked(current);
      }
    } else if (cmd && k.toLowerCase() === "k") {
      e.preventDefault();
      openMenu();
    } else if (cmd && k.toLowerCase() === "e") {
      e.preventDefault();
      startEditing();
    } else if (cmd && k.toLowerCase() === "o" && current?.kind === "url" && editableText) {
      e.preventDefault();
      openUrl(editableText);
    } else if (cmd && k.toLowerCase() === "p") {
      e.preventDefault();
      togglePin();
    } else if (cmd && k.toLowerCase() === "z" && pendingDelete) {
      e.preventDefault();
      undoDelete();
    } else if ((cmd && k === "Backspace") || (k === "Delete" && !query)) {
      e.preventDefault();
      remove();
    }
  }

  function onkeyup(e: KeyboardEvent) {
    if (e.key === (isMac ? "Meta" : "Control") && !(isMac ? e.metaKey : e.ctrlKey)) {
      cmdHeld = false;
      releaseQuick(session);
    }
  }

  function onListScroll() {
    placePopover();
    if (listEl && Math.abs(listEl.scrollTop) + listEl.clientHeight > listEl.scrollHeight - 240) loadMore();
  }

  // ---- マウス ----

  let lastMouse: { x: number; y: number } | null = null;
  let hoverTimer: ReturnType<typeof setTimeout>;

  /** マウスが乗った行を選ぶ。ただし吹き出しへ向かって斜めに動かしている途中の行では選び直さない */
  function onListMouseMove(e: MouseEvent) {
    // キー操作でスクロールしたとき、止まっているカーソルの下の行を選ばないよう、本当に動いたときだけ
    if (lastMouse && e.screenX === lastMouse.x && e.screenY === lastMouse.y) return;
    const dx = e.screenX - (lastMouse?.x ?? e.screenX);
    const dy = e.screenY - (lastMouse?.y ?? e.screenY);
    lastMouse = { x: e.screenX, y: e.screenY };
    const row = (e.target as HTMLElement).closest<HTMLElement>("[data-index]");
    if (!row || mode !== "view" || quick || busy) return;
    const i = Number(row.dataset.index);
    clearTimeout(hoverTimer);
    if (i === selected) return;
    const towardPopover = side === "right" ? dx > 0 : dx < 0;
    if (towardPopover && Math.abs(dx) > Math.abs(dy) * 0.5) {
      // そのまま止まったら選ぶ
      hoverTimer = setTimeout(() => select(i, false), 140);
    } else {
      select(i, false);
    }
  }

  /** パネルの外（透明な部分）を押したら閉じる */
  function onBackdrop(e: MouseEvent) {
    if (e.target === e.currentTarget) close();
    else if (quick) cancelQuick();
  }

  /** ボタンを押しても検索欄からフォーカスを動かさない */
  const keepFocus = (e: MouseEvent) => e.preventDefault();

  onMount(() => {
    const offs: Promise<() => void>[] = [
      api.on("panel-shown", onShown),
      api.on("quick-release", releaseQuick),
      api.on("panel-cycle", cycle),
      // 隠れている間はクリップボードが変わっても描画しない（省電力）
      api.on("clips-changed", () => visible && !busy && !quick && load()),
      api.on("categories-changed", () => visible && loadCategories()),
      api.on("clip-updated", (id) => visible && id === currentId && refreshDetail()),
      api.on("settings-changed", async () => (settings = await api.getSettings())),
    ];
    const onBlur = () => leave();
    window.addEventListener("blur", onBlur);
    // 受け取る準備ができたことを伝える（起動直後にパネルを出す場合はここから）
    Promise.all(offs).then(() => api.panelReady());
    return () => {
      offs.forEach((p) => p.then((off) => off()));
      window.removeEventListener("blur", onBlur);
    };
  });
</script>

<svelte:window {onkeydown} {onkeyup} />

<!-- svelte-ignore a11y_no_static_element_interactions a11y_click_events_have_key_events -->
<div
  class="frame"
  class:left={side === "left"}
  class:shown={visible}
  class:quick
  class:up={flow === "up"}
  class:below={flow === "headerBelow"}
  style:--margin="{MARGIN}px"
  style:--gap="{GAP}px"
  style:--list-w="{LIST_W}px"
  style:--pop-w="{POP_W}px"
  style:--panel-h="{PANEL_H}px"
  style:--header-h="{HEADER_H}px"
  style:--list-height="{listHeight}px"
  style:--list-top="{listTop}px"
  onmousedown={onBackdrop}
>
    <section class="list-panel" aria-label="クリップボードの履歴" bind:this={panelEl}>
      <header>
        <div class="top">
          <label class="search">
            <Icon name="search" />
            <input
              bind:this={searchEl}
              bind:value={query}
              oninput={onInput}
              placeholder={filter === "all" ? "検索" : `${activeTab.label}を検索`}
              aria-label="履歴を検索"
              readonly={busy}
              spellcheck="false"
              autocomplete="off"
              role="combobox"
              aria-expanded="true"
              aria-controls="clip-list"
              aria-activedescendant={current ? `row-${current.id}` : undefined}
            />
          </label>
          <button
            class="round"
            class:active={multi}
            title={multi ? "選択を解除（Esc）" : "複数選択（Shift ＋ ↑ ↓ ／ " + modifier + " ＋ クリック）"}
            aria-label="複数選択"
            aria-pressed={multi}
            onmousedown={keepFocus}
            onclick={() => multi ? clearSelection() : enterSelection()}
          >
            <Icon name="stack" size={17} />
          </button>
          <button class="round" title="設定（{mod},）" aria-label="設定" onmousedown={keepFocus} onclick={() => api.openSettings()}>
            <Icon name="gear" />
          </button>
        </div>

        <!-- 絞り込み: 種類（自動）とカテゴリ。Tab / ⇧Tab で切り替え -->
        <div class="tabs" class:more={tabsMore} role="tablist" aria-label="絞り込み" bind:this={tabsEl} onscroll={onTabsScroll}>
          {#each tabs as tab, i (tab.filter)}
            {#if i === 5}<span class="divider" aria-hidden="true"></span>{/if}
            <button
              class="tab"
              class:on={tab.filter === filter}
              class:icon={!!tab.icon}
              role="tab"
              aria-selected={tab.filter === filter}
              aria-label={tab.label}
              title="{tab.label}（Tab で切り替え）"
              onmousedown={keepFocus}
              onclick={() => setFilter(tab.filter)}
            >
              {#if tab.icon}
                <Icon name={tab.icon} size={14} />
              {:else}
                {#if tab.color}<span class="dot" style:background={tab.color}></span>{/if}{tab.label}
              {/if}
            </button>
          {/each}
          {#if mode === "newcat"}
            <input
              class="newcat"
              bind:this={newCatEl}
              bind:value={newCatName}
              onkeydown={onNewCatKey}
              onblur={() => mode === "newcat" && submitNewCategory()}
              placeholder="カテゴリの名前"
              maxlength="24"
              spellcheck="false"
              aria-label="新しいカテゴリの名前"
            />
          {:else}
            <button
              class="tab add"
              title="カテゴリを作る"
              aria-label="カテゴリを作る"
              onmousedown={keepFocus}
              onclick={startNewCategory}
            >{categories.length ? "+" : "+ カテゴリ"}</button>
          {/if}
        </div>
      </header>

      <ul
        class="list"
        id="clip-list"
        role="listbox"
        aria-label="履歴"
        aria-multiselectable={multi}
        bind:this={listEl}
        onscroll={onListScroll}
        onmousemove={onListMouseMove}
        onmouseleave={() => clearTimeout(hoverTimer)}
      >
        {#each items as clip, i (clip.id)}
          <ClipRow
            {clip}
            key={String(clip.id)}
            index={i}
            selected={i === selected}
            {multi}
            order={order.get(clip.id)}
            {tokens}
            trailing={cmdHeld && !quick && i < 9 ? `${mod}${i + 1}` : null}
            category={tagFor(clip)}
            onactivate={onRow}
            onmenu={(i) => !multi && select(i, false).then(tick).then(openMenu)}
          />
        {/each}
      </ul>

      {#if loaded && items.length === 0}
        <div class="empty">
          {#if query}
            <p class="title">「{query}」は見つかりません</p>
            <p>ひらがなでも、画像の中の文字でも探せます。スペースで区切ると、すべての語を含むものを探します。</p>
          {:else if filter === "pinned"}
            <p class="title">ピン留めはまだありません</p>
            <p>よく使うものを選んで <kbd>{mod}P</kbd> を押すと、ここにまとまり、消えずに残ります。</p>
          {:else if filter.startsWith("cat:")}
            <p class="title">「{activeTab.label}」はまだ空です</p>
            <p>項目を選んで <kbd>{mod}K</kbd> から「{activeTab.label}」に入れられます。カテゴリに入れたものは消えずに残ります。</p>
          {:else if filter !== "all"}
            <p class="title">{activeTab.label}はまだありません</p>
          {:else}
            <p class="title">まだ履歴がありません</p>
            <p>テキストや画像をコピーすると、ここに並びます</p>
          {/if}
        </div>
      {/if}

      {#if quick}
        <div class="bar cycling" role="status">
          <span><kbd>{cycleKeys?.key ?? "V"}</kbd> で次へ</span>
          <span><kbd>{cycleKeys?.hold ?? modifier}</kbd> を離して{pasteLabel}</span>
          <span class="esc">Esc で中止</span>
        </div>
      {:else if notice}
        <div class="bar toast" role="status"><span>{notice}</span></div>
      {:else if multi}
        <div class="bar selecting" role="status">
          <b>{selection.entries.length} 件選択中</b>
          <span>クリックで追加・解除</span>
          <button onmousedown={keepFocus} onclick={clearSelection}>やめる <kbd>esc</kbd></button>
        </div>
      {:else if pendingDelete}
        <div class="bar toast" role="status">
          <span>削除しました</span>
          <button onclick={undoDelete}>取り消す <kbd>{mod}Z</kbd></button>
        </div>
      {:else if needsAccessibility}
        <div class="bar">
          <span>自動で貼り付けるには許可が必要です</span>
          <button onclick={() => api.openWelcome("permission")}>許可する</button>
        </div>
      {:else if settings?.paused}
        <div class="bar">
          <span class="paused">記録を一時停止中</span>
          <button onclick={resume}>再開</button>
        </div>
      {/if}
    </section>

    <div class="pop-col">
      <!-- 次の項目の本文が届くまでは前の中身を出しておく（ちらつかせない） -->
      {#if multi || (current && detail)}
        <div class="popover" class:wide={mode === "menu" || mode === "edit"} style:top="{mode === 'edit' ? 0 : popTop}px" bind:this={popEl}>
          {#if current && (mode === "view" || mode === "newcat")}
            <span class="arrow" style:top="{arrowY}px" aria-hidden="true" bind:this={arrowEl}></span>
          {/if}
          {#if multi}
            <BatchPreview
              entries={selection.entries}
              bind:separator
              bind:horizontal
              {busy}
              {pasteLabel}
              onmove={(from, to) => selection = moveEntry(selection, from, to)}
              onreverse={() => selection = { entries: [...selection.entries].reverse(), anchor: null }}
              onremove={togglePicked}
              onconfirm={confirmSelection}
              oncancel={clearSelection}
            />
          {:else if mode === "menu"}
            <ActionMenu groups={actionGroups} extra={menuExtra} onclose={backToList} />
          {:else if mode === "edit"}
            <div class="editor">
              <div class="editor-bar">
                <button class="chip" onclick={backToList}>やめる <kbd>esc</kbd></button>
                <button class="chip primary" onclick={() => pasteText(editing)}>{pasteLabel} <kbd>{mod}↵</kbd></button>
              </div>
              <textarea bind:this={editorEl} bind:value={editing} spellcheck="false" aria-label="使う前に編集"></textarea>
              <p class="note">編集しても、元の履歴は変わりません</p>
            </div>
          {:else if detail}
            <Popover
              clip={detail}
              {tokens}
              {pasteLabel}
              category={detail.categoryId != null ? (catById.get(detail.categoryId) ?? null) : null}
              onedit={startEditing}
              onmenu={openMenu}
              onpastetext={(t) => pasteText(t)}
              onopenurl={openUrl}
            />
          {/if}
        </div>
      {/if}
    </div>
</div>

<style>
  /* ウィンドウ全体は透明。一覧と吹き出しを横に並べ、影は CSS で描く */
  .frame {
    display: flex;
    gap: var(--gap);
    height: 100%;
    padding: var(--margin);
    opacity: 0;
  }
  .frame.left {
    flex-direction: row-reverse;
  }
  .frame.shown {
    opacity: 1;
  }

  .list-panel {
    position: relative;
    flex: none;
    display: flex;
    flex-direction: column;
    width: var(--list-w);
    margin-top: var(--list-top);
    height: var(--list-height);
    border-radius: var(--r-panel);
    background: var(--surface);
    box-shadow: var(--shadow);
    overflow: hidden;
  }
  .shown .list-panel {
    animation: open 110ms cubic-bezier(0.2, 0.9, 0.3, 1);
  }
  @keyframes open {
    from {
      opacity: 0;
      transform: translateY(-4px);
    }
  }

  header {
    flex: none;
    height: var(--header-h);
    padding: 8px 8px 0;
  }
  .top {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .search {
    min-width: 0;
    flex: 1;
    display: flex;
    align-items: center;
    gap: 7px;
    height: 34px;
    padding: 0 6px 0 11px;
    border-radius: 17px;
    background: var(--well);
    color: var(--pencil);
  }
  .search input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: 0;
    background: none;
    color: var(--ink);
    font: inherit;
    font-size: var(--t-m);
  }
  .search input::placeholder {
    color: var(--faint);
  }
  /* 絞り込みのタブ（横に流れる。はみ出したら横にスクロール） */
  .tabs {
    display: flex;
    align-items: center;
    gap: 2px;
    height: 40px;
    margin: 0 -8px;
    padding: 0 8px;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .tabs.more {
    mask-image: linear-gradient(to right, #000 calc(100% - 22px), transparent);
  }
  .tabs::-webkit-scrollbar {
    display: none;
  }
  .tab {
    flex: none;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 24px;
    padding: 0 9px;
    border: 0;
    border-radius: 12px;
    background: none;
    color: var(--pencil);
    font-size: var(--t-s);
    white-space: nowrap;
    cursor: pointer;
  }
  .tab.icon {
    width: 26px;
    padding: 0;
    justify-content: center;
  }
  .tab:hover {
    background: var(--hover);
    color: var(--ink);
  }
  .tab.on {
    background: var(--select);
    color: var(--carbon);
    font-weight: 600;
  }
  .tab .dot {
    width: 7px;
    height: 7px;
    border-radius: 2px;
  }
  .tab.add {
    color: var(--faint);
  }
  .divider {
    flex: none;
    width: 1px;
    height: 14px;
    margin: 0 4px;
    background: var(--rule);
  }
  .newcat {
    flex: none;
    width: 120px;
    height: 24px;
    padding: 0 9px;
    border: 1px solid var(--carbon);
    border-radius: 12px;
    outline: 0;
    box-shadow: 0 0 0 3px var(--carbon-soft);
    background: var(--surface-raised);
    color: var(--ink);
    font: inherit;
    font-size: var(--t-s);
  }
  .round {
    flex: none;
    display: grid;
    place-items: center;
    width: 34px;
    height: 34px;
    border: 0;
    border-radius: 50%;
    background: var(--well);
    color: var(--pencil);
    cursor: pointer;
  }
  .round:hover {
    color: var(--ink);
  }
  .round.active { background: var(--action); color: #fff; }
  .quick .search, .quick .round { opacity: 0.62; }
  .quick .list-panel, .quick .popover { animation: none; }
  .up .list {
    display: flex;
    flex-direction: column-reverse;
    order: 1;
  }
  .up .bar { margin-bottom: 4px; }
  .below header { order: 1; }
  .below .list { padding-top: 6px; }
  .below .empty { inset: 20px 28px calc(var(--header-h) + 8px); }
  .cycling, .selecting { color: var(--ink); }
  .cycling kbd {
    background: var(--surface-raised);
    padding: 2px 4px;
    border-radius: 5px;
    box-shadow: 0 1px 2px #1112;
    color: var(--carbon);
  }
  .cycling .esc, .selecting span { font-size: var(--t-xs); color: var(--pencil); }
  .selecting b { color: var(--carbon); font-size: var(--t-s); }

  .list {
    position: relative; /* 行の offsetTop を一覧の中の位置にする */
    flex: 1;
    min-height: 0;
    margin: 0;
    padding: 0 6px 6px;
    list-style: none;
    overflow-y: auto;
    scrollbar-width: thin;
  }

  .empty {
    position: absolute;
    inset: 82px 28px 24px;
    display: flex;
    flex-direction: column;
    justify-content: center;
    text-align: center;
    color: var(--pencil);
    font-size: var(--t-s);
  }
  .empty p {
    margin: 0 0 4px;
  }
  .empty .title {
    color: var(--ink);
    font-size: var(--t-m);
    font-weight: 600;
  }
  .empty kbd {
    padding: 0 4px;
    border-radius: 4px;
    background: var(--well);
    color: var(--ink);
  }

  /* 一覧の下に出る 1 行のお知らせ */
  .bar {
    flex: none;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin: 0 8px 8px;
    min-height: 34px;
    padding: 0 4px 0 12px;
    border-radius: 9px;
    background: var(--well);
    font-size: var(--t-s);
  }
  .bar button {
    flex: none;
    height: 26px;
    padding: 0 10px;
    border: 0;
    border-radius: 7px;
    background: var(--surface-raised);
    box-shadow: 0 0 0 0.5px var(--rule);
    color: var(--carbon);
    font-size: var(--t-s);
    font-weight: 600;
    cursor: pointer;
  }
  .toast {
    background: var(--ink);
    color: var(--surface);
    animation: toast 160ms cubic-bezier(0.2, 0.9, 0.3, 1);
  }
  .toast button {
    background: rgba(255, 255, 255, 0.14);
    box-shadow: none;
    color: inherit;
  }
  @keyframes toast {
    from {
      opacity: 0;
      transform: translateY(6px);
    }
  }
  .bar kbd {
    margin-left: 4px;
    font-weight: 400;
    opacity: 0.7;
  }
  .paused {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--seal);
    font-weight: 600;
  }
  .paused::before {
    content: "";
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: currentColor;
  }

  /* 吹き出し */
  .pop-col {
    position: relative;
    flex: none;
    width: var(--pop-w);
    height: var(--panel-h);
    pointer-events: none;
  }
  .popover {
    position: absolute;
    left: 0;
    right: 0;
    border-radius: var(--r-panel);
    background: var(--surface);
    box-shadow: var(--shadow);
    pointer-events: auto;
    transition: top 70ms ease-out;
  }
  .shown .popover {
    animation: open 110ms cubic-bezier(0.2, 0.9, 0.3, 1);
  }
  .popover.wide {
    transition: none;
  }
  /* 選んでいる行を指す小さな三角 */
  .arrow {
    position: absolute;
    left: -6px;
    width: 12px;
    height: 12px;
    margin-top: -6px;
    background: var(--surface);
    transform: rotate(45deg);
    border-radius: 2px;
    box-shadow: -0.5px 0.5px 0 rgba(0, 0, 0, 0.1);
  }
  .left .arrow {
    left: auto;
    right: -6px;
    box-shadow: 0.5px -0.5px 0 rgba(0, 0, 0, 0.1);
  }

  /* すりガラス（macOS）: ぼかしは OS が同じ形で後ろに敷く。ここでは薄紙の色と縁の光だけ。
     OS 側の形と食い違わないよう、動き（ずれる・滑る）は付けない（現れ方はウィンドウごとのフェード） */
  :global(html[data-glass="on"]) .list-panel,
  :global(html[data-glass="on"]) .popover {
    background: var(--glass-tint);
    box-shadow: var(--glass-edge), var(--shadow);
  }
  :global(html[data-glass="on"]) .shown .list-panel,
  :global(html[data-glass="on"]) .shown .popover {
    animation: none;
  }
  :global(html[data-glass="on"]) .popover {
    transition: none;
  }
  /* 三角は吹き出しの外側だけに描く（重なると色が二重になる） */
  :global(html[data-glass="on"]) .arrow {
    left: -7px;
    width: 7px;
    height: 14px;
    margin-top: -7px;
    border-radius: 0;
    transform: none;
    box-shadow: none;
    background: var(--glass-tint);
    clip-path: polygon(100% 0, 0 50%, 100% 100%);
  }
  :global(html[data-glass="on"]) .left .arrow {
    left: auto;
    right: -7px;
    clip-path: polygon(0 0, 100% 50%, 0 100%);
  }

  .editor {
    display: flex;
    flex-direction: column;
    height: var(--panel-h);
  }
  .editor-bar {
    flex: none;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px;
  }
  .editor-bar {
    justify-content: space-between;
  }
  .note {
    margin: -2px 12px 8px;
    font-size: var(--t-xs);
    color: var(--pencil);
  }
  .editor textarea {
    flex: 1;
    margin: 0 8px 8px;
    padding: 10px 12px;
    border: 1px solid var(--carbon);
    border-radius: 9px;
    outline: 0;
    box-shadow: 0 0 0 3px var(--carbon-soft);
    background: var(--surface-raised);
    color: var(--ink);
    font: inherit;
    line-height: 1.6;
    resize: none;
  }
  .chip {
    flex: none;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 28px;
    padding: 0 10px;
    border: 0;
    border-radius: 14px;
    background: var(--well);
    font-size: var(--t-s);
    white-space: nowrap;
    cursor: pointer;
  }
  .chip.primary {
    background: var(--carbon-soft);
    color: var(--carbon);
    font-weight: 600;
  }
  .chip kbd {
    font-size: var(--t-xs);
    font-weight: 400;
    opacity: 0.75;
  }
</style>
