// パネルの寸法（px）。src-tauri/src/placement.rs と tauri.conf.json（706×440）と揃えること。
// ウィンドウは透明で、一覧と吹き出しを横に並べて描く。

/** 影のための余白 */
export const MARGIN = 18;
export const LIST_W = 340;
export const GAP = 10;
export const POP_W = 320;
export const PANEL_H = 404;
/** 一覧の上（検索欄 + 絞り込みのタブ）の高さ。1 行目の中心（= カーソルの位置）は HEADER_H + ROW_H / 2 */
export const HEADER_H = 82;
export const ROW_H = 32;

/** パネルで編集・変換して使ったもののコピー元 ID */
export const HIKAE_ID = "app.hikae.clipboard";
