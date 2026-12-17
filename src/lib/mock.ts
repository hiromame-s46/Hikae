// ブラウザ確認用の見本データ（Tauri なしで UI を作り込むため）
import type { Api } from "./api";
import { modifier, shortcutKeys } from "./format";
import { separators } from "../panel/selection";
import type { Category, ClipDetail, ClipSummary, Environment, PasteMethod, Settings } from "./types";

const params = new URLSearchParams(location.search);
// 見本で動いている印（すりガラスを CSS で真似るため）
document.documentElement.dataset.mock = "";
const min = 60_000;
const now = Date.now();

const sampleImage =
  "data:image/svg+xml;utf8," +
  encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="640" height="400" viewBox="0 0 640 400">
  <rect width="640" height="400" fill="#e9ecf3"/>
  <rect x="40" y="40" width="560" height="44" rx="8" fill="#fff"/>
  <rect x="56" y="56" width="180" height="12" rx="6" fill="#c5c9d6"/>
  <rect x="40" y="104" width="270" height="256" rx="10" fill="#fff"/>
  <rect x="330" y="104" width="270" height="120" rx="10" fill="#4b47c9"/>
  <rect x="330" y="240" width="270" height="120" rx="10" fill="#fff"/>
  <path d="M60 320 L120 260 L170 290 L240 200 L290 240" stroke="#4b47c9" stroke-width="6" fill="none" stroke-linecap="round"/>
</svg>`);

// 見本のアプリアイコン（色付きの角丸に頭文字。実在のロゴは使わない）
const ICON_COLORS: Record<string, string> = {
  Slack: "#7a4fd8", Safari: "#2e8ff0", Figma: "#e8613c", スクリーンショット: "#7d8592", "Visual Studio Code": "#2a7fd4",
  メール: "#3d9bf2", ターミナル: "#2f3238", Arc: "#e8456b", メモ: "#f2b632", TablePlus: "#e0a02e", Notion: "#3a3a3a",
};
const iconFor = (name: string) =>
  "data:image/svg+xml;utf8," +
  encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64">
  <rect x="4" y="4" width="56" height="56" rx="13" fill="${ICON_COLORS[name] ?? "#888"}"/>
  <text x="32" y="42" font-family="-apple-system, sans-serif" font-size="26" font-weight="700" fill="#fff" text-anchor="middle">${[...name][0]}</text>
</svg>`);

let seq = 0;
const rows: (ClipDetail & { reading: string })[] = [
  { kind: "text", text: "明日の定例、資料は共有ドライブの「2026Q4 / 営業」フォルダに置いてあります。\n差し替えがあれば 17 時までにお願いします。", sourceName: "Slack", t: 1, reading: "あすのていれい、しりょうはきょうゆうどらいぶの「2026Q4 / えいぎょう」ふぉるだにおいてあります。", cat: 1 },
  { kind: "url", text: "https://developer.apple.com/documentation/appkit/nspasteboard", sourceName: "Safari", t: 4 },
  { kind: "color", text: "#4B47C9", sourceName: "Figma", t: 9 },
  { kind: "image", imagePath: sampleImage, thumbPath: sampleImage, width: 1280, height: 800, sourceName: "スクリーンショット", t: 16, ocr: "売上ダッシュボード\n2026年12月 前月比 +12%", reading: "うりあげだっしゅぼーど 2026ねん12がつ ぜんげつひ", cat: 1 },
  { kind: "text", text: "const debounce = (fn, ms) => {\n  let timer;\n  return (...args) => {\n    clearTimeout(timer);\n    timer = setTimeout(() => fn(...args), ms);\n  };\n};", sourceName: "Visual Studio Code", t: 32, cat: 2 },
  { kind: "text", text: "お世話になっております。\nご連絡ありがとうございます。内容を確認のうえ、本日中にご返信いたします。\n引き続きよろしくお願いいたします。", sourceName: "メール", t: 60 * 30, pinned: true },
  { kind: "text", text: "git rebase -i HEAD~3", sourceName: "ターミナル", t: 75, cat: 2 },
  { kind: "color", text: "oklch(0.72 0.15 160)", sourceName: "Visual Studio Code", t: 90 },
  { kind: "url", text: "https://github.com/tauri-apps/tauri/releases", sourceName: "Arc", t: 120 },
  { kind: "text", text: "〒100-0005 東京都千代田区丸の内 1-1-1", sourceName: "メモ", t: 60 * 26, pinned: true },
  { kind: "text", text: "SELECT kind, count(*) FROM clips GROUP BY kind ORDER BY 2 DESC;", sourceName: "TablePlus", t: 200 },
  { kind: "text", text: "議事録\n・リリース日は 1/20 で確定\n・告知文は広報が下書き、レビューは開発チーム\n・次回までに FAQ を 10 件用意", sourceName: "Notion", t: 260, reading: "ぎじろく ・りりーすびは 1/20 でかくてい ・こくちぶんはこうほうがしたがき、れびゅーはかいはつちーむ", cat: 1 },
  { kind: "text", text: "ありがとうございます！確認しました 🙏", sourceName: "Slack", t: 300 },
  { kind: "text", text: "brew install --cask hikae", sourceName: "ターミナル", t: 420 },
  { kind: "color", text: "rgb(214, 64, 44)", sourceName: "Figma", t: 600 },
].map((r: any) => ({
  id: ++seq,
  kind: r.kind,
  text: r.text ?? null,
  imagePath: r.imagePath ?? null,
  thumbPath: r.thumbPath ?? null,
  width: r.width ?? null,
  height: r.height ?? null,
  sourceId: r.sourceName,
  sourceName: r.sourceName,
  iconPath: params.has("noicons") ? null : iconFor(r.sourceName),
  pinned: !!r.pinned,
  categoryId: r.cat ?? null,
  ocr: r.ocr ?? null,
  reading: r.reading ?? "",
  createdAt: now - r.t * min - 3 * 86_400_000,
  usedAt: now - r.t * min,
  useCount: r.pinned ? 24 : 1,
}));

if (params.has("images")) {
  const sample = rows.find((r) => r.kind === "image")!;
  rows.push({ ...sample, id: ++seq, createdAt: now - min, usedAt: now, sourceName: "プレビュー", categoryId: null });
}

let categories: Category[] = params.has("nocats")
  ? []
  : [
      { id: 1, name: "仕事", color: "blue", count: 0 },
      { id: 2, name: "コード", color: "green", count: 0 },
    ];
let catSeq = 2;
const withCounts = () => categories.map((c) => ({ ...c, count: rows.filter((r) => r.categoryId === c.id).length }));
const toHiragana = (s: string) => s.replace(/[\u30a1-\u30f6]/g, (c) => String.fromCharCode(c.charCodeAt(0) - 0x60));

let settings: Settings = {
  shortcut: "CommandOrControl+Shift+KeyV",
  autoPaste: !params.has("copy"),
  holdToPaste: params.has("hold"),
  separator: "line",
  maxItems: 5000,
  retentionDays: 0,
  paused: params.has("paused"),
  skipConcealed: true,
  excludedApps: [
    { id: "com.1password.1password", name: "1Password" },
    { id: "com.apple.keychainaccess", name: "キーチェーンアクセス" },
  ],
  ocr: true,
  glass: !params.has("noglass"),
  onboarded: !params.has("new"),
};

const listeners = new Map<string, Set<(payload: any) => void>>();
const emit = (e: string, payload?: unknown) => listeners.get(e)?.forEach((cb) => cb(payload));

const summary = (c: ClipDetail): ClipSummary => ({
  id: c.id,
  kind: c.kind,
  preview: (c.text ?? "").slice(0, 400).replace(/\s+/g, " ").trim(),
  charCount: c.text?.length ?? 0,
  lineCount: (c.text ?? "").replace(/\n+$/, "").split("\n").length,
  thumbPath: c.thumbPath,
  width: c.width,
  height: c.height,
  sourceId: c.sourceId,
  sourceName: c.sourceName,
  iconPath: c.iconPath,
  pinned: c.pinned,
  categoryId: c.categoryId,
  createdAt: c.createdAt,
  usedAt: c.usedAt,
});

let access = { accessibility: !params.has("noax"), postEvents: !params.has("noax") && !params.has("nopost") };

let mockClipboard = "";
const deliveries: string[] = [];
(window as any).__mockDeliveries = () => [...deliveries];

function recordDelivery(mode: "paste" | "copy") {
  const method = mode === "paste" && settings.autoPaste
    ? access.postEvents ? "keystroke" : access.accessibility ? "menu" : "none"
    : "copy";
  deliveries.push(method);
  if (method !== "copy") emit("pasted", method);
}
let launchAtLogin = false;
(window as any).__mockClipboard = () => mockClipboard;
// 画面確認用のスクリプトから出来事を起こせるようにする（例: __mockEmit("panel-shown", { side: "right" })）
(window as any).__mockEmit = emit;
(window as any).__mockPaste = () => pasteInto(mockClipboard);

/** ブラウザ確認用: 「貼り付け」を、いまフォーカスのある入力欄への書き込みで真似る */
function pasteInto(text: string) {
  const el = document.activeElement;
  const method: PasteMethod = access.postEvents ? "keystroke" : access.accessibility ? "menu" : "none";
  if (method !== "none" && (el instanceof HTMLTextAreaElement || el instanceof HTMLInputElement)) {
    el.focus();
    document.execCommand("insertText", false, text || mockClipboard);
  }
  emit("pasted", method);
}

export const mockApi: Api = {
  async listClips(query, filter, offset, limit) {
    if (params.has("empty")) return [];
    const tokens = query.toLowerCase().split(/\s+/).filter(Boolean);
    const cat = filter.startsWith("cat:") ? Number(filter.slice(4)) : null;
    const hay = (c: (typeof rows)[number]) => [c.text ?? "", c.reading, c.ocr ?? ""].join("\n").toLowerCase();
    return rows
      .filter((c) =>
        filter === "all" ? true : filter === "pinned" ? c.pinned : cat != null ? c.categoryId === cat : c.kind === filter,
      )
      .filter((c) => tokens.every((t) => hay(c).includes(t) || hay(c).includes(toHiragana(t))))
      .sort((a, b) => b.usedAt - a.usedAt)
      .slice(offset, offset + limit)
      .map(summary);
  },
  async getClip(id) {
    const r = rows.find((r) => r.id === id);
    return r ? { ...r } : null;
  },
  async useClip({ id, createdAt }, mode) {
    const r = rows.find((r) => r.id === id && r.createdAt === createdAt);
    if (!r) throw Error("履歴が変わりました。選び直してください");
    r.usedAt = Date.now();
    r.useCount++;
    mockClipboard = r.text ?? "[画像]";
    emit("clips-changed");
    recordDelivery(mode);
  },
  async useClips(selection, separator, _horizontal, mode) {
    const content = selection.map((c) => rows.find((r) => r.id === c.id && r.createdAt === c.createdAt));
    if (content.some((c) => !c) || params.has("missing")) throw "履歴が変わりました。選び直してください";
    mockClipboard = content.map((c) => c!.text ?? "[画像]").join(separators[separator].value);
    recordDelivery(mode);
  },
  async pasteText(text, mode) {
    mockClipboard = text;
    recordDelivery(mode);
  },
  async openUrl(url) {
    console.info("openUrl:", url);
  },
  async togglePin(id) {
    const r = rows.find((r) => r.id === id);
    if (r) r.pinned = !r.pinned;
    emit("clips-changed");
  },
  async deleteClip(id) {
    const i = rows.findIndex((r) => r.id === id);
    if (i >= 0) rows.splice(i, 1);
    emit("clips-changed");
  },
  async clearHistory(includePinned) {
    for (let i = rows.length - 1; i >= 0; i--) if (includePinned || (!rows[i].pinned && rows[i].categoryId == null)) rows.splice(i, 1);
    emit("clips-changed");
  },
  async listCategories() {
    return withCounts();
  },
  async createCategory(name, color) {
    const found = categories.find((c) => c.name === name.trim());
    if (found) return found.id;
    const id = ++catSeq;
    categories = [...categories, { id, name: name.trim(), color, count: 0 }];
    emit("categories-changed");
    return id;
  },
  async updateCategory(id, name, color) {
    categories = categories.map((c) => (c.id === id ? { ...c, name, color } : c));
    emit("categories-changed");
    emit("clips-changed");
  },
  async deleteCategory(id) {
    categories = categories.filter((c) => c.id !== id);
    rows.forEach((r) => r.categoryId === id && (r.categoryId = null));
    emit("categories-changed");
    emit("clips-changed");
  },
  async reorderCategories(ids) {
    categories = ids.map((id) => categories.find((c) => c.id === id)!).filter(Boolean);
    emit("categories-changed");
  },
  async setClipCategory(id, categoryId) {
    const r = rows.find((r) => r.id === id);
    if (r) r.categoryId = categoryId;
    emit("categories-changed");
    emit("clips-changed");
  },
  async hidePanel() {},
  async openSettings() {
    location.hash = "#settings";
    location.reload();
  },
  async getEnvironment(): Promise<Environment> {
    return {
      platform: params.get("platform") === "windows" ? "windows" : "macos",
      accessibilityGranted: access.accessibility || access.postEvents,
      access,
      launchAtLogin,
      shortcutRegistered: !params.has("taken"),
      holdRegistered: settings.holdToPaste && access.postEvents,
      totalClips: rows.length,
      version: "0.1.0",
    };
  },
  async openAccessibilitySettings() {},
  async requestAccessibility() {
    // ブラウザ確認用: 押してから 2 秒後に許可されたことにする（?noax でずっと許可されない）
    if (!params.has("noax")) setTimeout(() => (access = { accessibility: true, postEvents: !params.has("nopost") }), 2000);
    return access;
  },
  async resetAccessibility() {
    return access;
  },
  async openWelcome(step) {
    const url = new URL(location.href);
    if (step) url.searchParams.set("step", step);
    else url.searchParams.delete("step");
    url.hash = "welcome";
    location.assign(url);
    if (url.search === location.search) location.reload();
  },
  async finishOnboarding() {
    settings.onboarded = true;
  },
  async copyText(text) {
    console.info("copyText:", text);
    mockClipboard = text;
    setTimeout(() => emit("clips-changed"), 50);
  },
  async panelReady() {},
  async watchRelease() {},
  async getSettings() {
    return { ...settings };
  },
  async updateSettings(s) {
    if (shortcutKeys(s.shortcut).join("") === modifier + "V") throw "通常の貼り付けキーです。長押しは「片手で選ぶ」で有効にできます";
    settings = JSON.parse(JSON.stringify(s));
    emit("settings-changed");
    return settings;
  },
  async setLaunchAtLogin(enabled) {
    launchAtLogin = enabled;
    return enabled;
  },
  async recentSources() {
    return [
      { id: "com.tinyspeck.slackmacgap", name: "Slack" },
      { id: "com.apple.Safari", name: "Safari" },
      { id: "com.figma.Desktop", name: "Figma" },
      { id: "com.microsoft.VSCode", name: "Visual Studio Code" },
    ];
  },
  async suspendShortcut() {},
  async closeWindow() {},
  async setGlassShape() {},
  async logFromUi(message) {
    console.info(message);
  },
  imageSrc: (path) => path,
  async on(event, cb) {
    if (!listeners.has(event)) listeners.set(event, new Set());
    listeners.get(event)!.add(cb);
    // ブラウザでは読み込み直後に「パネルが開いた」ことにする（?side=left で吹き出しを左に）
    if (event === "panel-shown" && document.documentElement.dataset.view === "panel")
      setTimeout(() => cb({
        side: params.get("side") === "left" ? "left" : "right",
        flow: params.get("flow") ?? "down", listHeight: 404, listTop: 0,
        quick: params.has("quick"), session: 1,
      } as never), 0);
    return () => listeners.get(event)!.delete(cb);
  },
};
