export type ClipKind = "text" | "url" | "color" | "image";
export type Separator = "line" | "blank" | "space" | "tab" | "none";
/** 一覧の絞り込み。cat:<id> は利用者が作ったカテゴリ */
export type Filter = "all" | "text" | "url" | "image" | "color" | "pinned" | `cat:${number}`;

export type CategoryColor = "red" | "orange" | "yellow" | "green" | "blue" | "purple" | "gray";

export interface Category {
  id: number;
  name: string;
  color: CategoryColor;
  /** 入っている項目の数 */
  count: number;
}

export interface ClipSummary {
  id: number;
  kind: ClipKind;
  preview: string;
  charCount: number;
  lineCount: number;
  thumbPath: string | null;
  width: number | null;
  height: number | null;
  sourceId: string | null;
  sourceName: string | null;
  /** コピー元アプリのアイコン（macOS のみ。無ければ null） */
  iconPath: string | null;
  pinned: boolean;
  categoryId: number | null;
  createdAt: number;
  usedAt: number;
}

export interface ClipDetail {
  id: number;
  kind: ClipKind;
  text: string | null;
  imagePath: string | null;
  thumbPath: string | null;
  width: number | null;
  height: number | null;
  sourceId: string | null;
  sourceName: string | null;
  iconPath: string | null;
  pinned: boolean;
  categoryId: number | null;
  /** 画像の中の文字（読み取り前・文字が無いときは null） */
  ocr: string | null;
  createdAt: number;
  usedAt: number;
  useCount: number;
}

export interface AppRef {
  id: string;
  name: string;
}

export interface Settings {
  shortcut: string;
  autoPaste: boolean;
  holdToPaste: boolean;
  separator: Separator;
  maxItems: number;
  retentionDays: number;
  paused: boolean;
  skipConcealed: boolean;
  excludedApps: AppRef[];
  /** 画像の中の文字を読み取って検索できるようにする */
  ocr: boolean;
  /** 背景をすりガラスにする（macOS） */
  glass: boolean;
  onboarded: boolean;
}

/** macOS の貼り付けに関わる許可 */
export interface Access {
  /** アクセシビリティ（メニューの「ペースト」を押して貼り付けられる） */
  accessibility: boolean;
  /** キー入力の送信（⌘V を送れる） */
  postEvents: boolean;
}

/** 貼り付けに使った方法 */
export type PasteMethod = "own" | "keystroke" | "menu" | "none";

export interface Environment {
  platform: "macos" | "windows" | "linux";
  /** 他のアプリに貼り付けられる（access のどちらか） */
  accessibilityGranted: boolean;
  access: Access;
  launchAtLogin: boolean;
  /** 履歴を開くキーを登録できているか */
  shortcutRegistered: boolean;
  holdRegistered: boolean;
  totalClips: number;
  version: string;
}

export interface PanelShown {
  /** 吹き出しを一覧の右に出すか左に出すか */
  side: "right" | "left";
  flow: "down" | "headerBelow" | "up";
  listHeight: number;
  listTop: number;
  quick: boolean;
  session: number;
}

/** パネルのすりガラスの形（ウィンドウ左上からの px）。一覧・吹き出しのカードと、吹き出しの三角 */
export interface GlassShape {
  cards: { x: number; y: number; w: number; h: number; r: number }[];
  arrow: [[number, number], [number, number], [number, number]] | null;
}
