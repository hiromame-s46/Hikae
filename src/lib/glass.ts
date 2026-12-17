// すりガラスの見た目の切り替え。ぼかしは OS（Rust 側の NSVisualEffectView）が描き、
// 画面側は html[data-glass="on"] のときに地の色を半透明にする。いまは macOS のみ。
import { api } from "./api";
import { isMac } from "./format";

declare global {
  interface Window {
    /** 設定・案内のウィンドウを開いたときの設定（最初の描画から合わせるため） */
    __HIKAE_GLASS__?: boolean;
  }
}

function apply(on: boolean) {
  document.documentElement.dataset.glass = on && isMac ? "on" : "off";
}

export function watchGlass() {
  if (window.__HIKAE_GLASS__ !== undefined) apply(window.__HIKAE_GLASS__);
  const sync = () => api.getSettings().then((s) => apply(s.glass));
  sync();
  api.on("settings-changed", sync);
}
