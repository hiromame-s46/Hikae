import { mount } from "svelte";
import "./app.css";
import { watchGlass } from "./lib/glass";

declare global {
  interface Window {
    __HIKAE_VIEW__?: string;
    /** はじめの案内を途中のページから開く */
    __HIKAE_STEP__?: string;
  }
}

// ウィンドウの種類は Rust 側の初期化スクリプトで指定（ブラウザ確認時は #settings / #welcome）
const view = window.__HIKAE_VIEW__ ?? (location.hash.slice(1) || "panel");
const name = view === "settings" || view === "welcome" ? view : "panel";
document.documentElement.dataset.view = name;
watchGlass();

// 常駐するパネルには案内のイラストや動画プレイヤーを読み込まない。
const { default: View } = await (name === "settings"
  ? import("./settings/Settings.svelte")
  : name === "welcome"
    ? import("./welcome/Welcome.svelte")
    : import("./panel/Panel.svelte"));

export default mount(View, { target: document.getElementById("app")! });
