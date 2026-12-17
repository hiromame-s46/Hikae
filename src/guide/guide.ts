import { isMac, modifier, shortcutKeys } from "../lib/format";

export const guides = [
  { id: "open", label: "履歴を開く", icon: "pointer" },
  { id: "quick", label: "片手で選ぶ", icon: "keyboard" },
  { id: "batch", label: "まとめて貼る", icon: "stack" },
] as const;

export type Guide = (typeof guides)[number]["id"];
export const duration = 7200;
export const poster = 0.615;
export const itinerary = [
  { time: "09:30", name: "海辺のパン屋", app: "メモ", age: "今", color: "#e89739", icon: "text" },
  { time: "13:00", name: "坂の上の喫茶店", app: "地図", age: "3分", color: "#379b80", icon: "pin" },
  { time: "16:30", name: "駅前から渡船に乗る", app: "メール", age: "8分", color: "#4a92e3", icon: "text" },
  { time: "18:00", name: "尾道駅で待ち合わせ", app: "メッセージ", age: "12分", color: "#8b79d0", icon: "history" },
] as const;

// 動きと字幕は同じ時刻を参照する。コマ送り・途中からの再生でも手順がずれない。
export function frame(kind: Guide, t: number, shortcut: string, hold: boolean, copy: boolean) {
  const quick = kind === "quick";
  const batch = kind === "batch";
  const direct = quick && hold;
  const selected = t < .342 ? 0 : t < .51 ? 1 : 2;
  const verb = copy ? "コピー" : "貼り付け";
  const openingKeys = direct ? [modifier, "V"] : shortcutKeys(shortcut);
  const arrow = batch ? [isMac ? "⇧" : "Shift", "↓"] : ["↓"];
  const keys = t < .28 ? openingKeys
    : quick ? [modifier, "V"]
    : t < .63 ? arrow : [isMac ? "↵" : "Enter"];
  const active = (i: number) => {
    if (t < .28) return (t >= .075 && t < (direct ? .239 : .165)) || (quick && t >= .045 && keys[i] === modifier);
    if (quick && i === 0) return t < .71;
    if (batch && i === 0 && t < .63) return true;
    if (t >= .63) return !quick && t >= .684 && t < .76;
    return (t >= .326 && t < .405) || (t >= .498 && t < .576);
  };
  const caption = t < .15
    ? (direct ? modifier + " と V を長押し" : "履歴を開く")
    : t < .29 ? "ポインタの下が先頭の行"
    : t < .63 ? (quick ? modifier + " を押したまま V で次へ" : batch ? "Shift と ↓ で範囲を広げる" : "↓ で項目を選ぶ")
    : t < .776 ? (quick ? modifier + " を離して" : "Enter で") + verb
    : copy ? "クリップボードにコピーしました"
    : batch ? "3 件を一度に貼り付けました" : "元のアプリに貼り付けました";
  return { quick, batch, direct, selected, keys, active, caption };
}

export function ease(t: number, start: number, end: number) {
  const f = Math.max(0, Math.min(1, (t - start) / (end - start)));
  return f * f * (3 - 2 * f);
}
