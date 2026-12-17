const preview = typeof window !== "undefined" && !("__TAURI_INTERNALS__" in window)
  ? new URLSearchParams(location.search).get("platform") ?? "macos"
  : null;
export const isMac = preview ? preview === "macos" : typeof navigator !== "undefined" && /Mac/.test(navigator.platform || navigator.userAgent);
export const modifier = isMac ? "⌘" : "Ctrl";

/** 修飾キーの表記（macOS は記号、Windows は Ctrl+ 形式） */
export const mod = isMac ? "⌘" : "Ctrl+";

export function relativeTime(ts: number, now = Date.now()): string {
  const s = Math.max(0, Math.floor((now - ts) / 1000));
  if (s < 45) return "たった今";
  if (s < 3600) return `${Math.max(1, Math.round(s / 60))}分前`;
  if (s < 86400) return `${Math.floor(s / 3600)}時間前`;
  const d = Math.floor(s / 86400);
  if (d === 1) return "昨日";
  if (d < 7) return `${d}日前`;
  return absoluteDate(ts);
}

/** 一覧の右端に出す短い時刻（今 / 5分 / 3時間 / 昨日 / 4日 / 12/3） */
export function shortTime(ts: number, now = Date.now()): string {
  const s = Math.max(0, Math.floor((now - ts) / 1000));
  if (s < 60) return "今";
  if (s < 3600) return `${Math.floor(s / 60)}分`;
  if (s < 86400) return `${Math.floor(s / 3600)}時間`;
  const d = Math.floor(s / 86400);
  if (d === 1) return "昨日";
  if (d < 7) return `${d}日`;
  const date = new Date(ts);
  return date.getFullYear() === new Date(now).getFullYear()
    ? `${date.getMonth() + 1}/${date.getDate()}`
    : `${date.getFullYear()}/${date.getMonth() + 1}`;
}

export function absoluteDate(ts: number): string {
  const d = new Date(ts);
  const sameYear = d.getFullYear() === new Date().getFullYear();
  const hm = `${d.getHours()}:${String(d.getMinutes()).padStart(2, "0")}`;
  return sameYear ? `${d.getMonth() + 1}月${d.getDate()}日 ${hm}` : `${d.getFullYear()}年${d.getMonth() + 1}月${d.getDate()}日`;
}

export function splitUrl(url: string): { host: string; rest: string } {
  try {
    const u = new URL(url);
    return { host: u.host.replace(/^www\./, ""), rest: (u.pathname === "/" ? "" : u.pathname) + u.search + u.hash };
  } catch {
    return { host: url, rest: "" };
  }
}

export function looksLikeCode(text: string): boolean {
  const lines = text.split("\n");
  if (lines.length === 1) return /^(\$ |git |npm |brew |cd |SELECT |sudo )/i.test(text) || /[;{}]\s*$/.test(text);
  const signals = [/[{};]\s*$/m, /^\s{2,}\S/m, /=>|function\s|const\s|let\s|import\s|def\s|<\/?[a-z][\w-]*[\s>]/];
  return signals.filter((r) => r.test(text)).length >= 2;
}

// ---- ショートカット表記 ----

const MAC_SYMBOL: Record<string, string> = { control: "⌃", alt: "⌥", shift: "⇧", command: "⌘" };
const ORDER = ["control", "alt", "shift", "command"];

/** "CommandOrControl+Shift+KeyV" → macOS: ["⇧","⌘","V"] / Windows: ["Ctrl","Shift","V"] */
export function shortcutKeys(accel: string): string[] {
  const mods = new Set<string>();
  let key = "";
  for (const raw of accel.split("+")) {
    const t = raw.toLowerCase();
    if (t === "commandorcontrol" || t === "cmdorctrl" || t === "cmdorcontrol") mods.add(isMac ? "command" : "control");
    else if (t === "command" || t === "cmd" || t === "super" || t === "meta") mods.add("command");
    else if (t === "control" || t === "ctrl") mods.add("control");
    else if (t === "alt" || t === "option") mods.add("alt");
    else if (t === "shift") mods.add("shift");
    else key = keyLabel(raw);
  }
  const sorted = ORDER.filter((m) => mods.has(m));
  if (isMac) return [...sorted.map((m) => MAC_SYMBOL[m]), key];
  const win: Record<string, string> = { control: "Ctrl", alt: "Alt", shift: "Shift", command: "Win" };
  return [...sorted.map((m) => win[m]), key];
}

function keyLabel(code: string): string {
  if (/^Key[A-Z]$/.test(code)) return code.slice(3);
  if (/^Digit\d$/.test(code)) return code.slice(5);
  const names: Record<string, string> = {
    Space: isMac ? "Space" : "Space", Backquote: "`", Minus: "-", Equal: "=", BracketLeft: "[", BracketRight: "]",
    Backslash: "\\", Semicolon: ";", Quote: "'", Comma: ",", Period: ".", Slash: "/",
  };
  return names[code] ?? code;
}

/** KeyboardEvent → global-hotkey 形式。修飾キーが無い・修飾キーだけの場合は null */
export function accelFromEvent(e: KeyboardEvent): string | null {
  if (["Meta", "Control", "Alt", "Shift", "OS"].includes(e.key)) return null;
  const parts: string[] = [];
  if (e.ctrlKey) parts.push("Control");
  if (e.altKey) parts.push("Alt");
  if (e.shiftKey) parts.push("Shift");
  if (e.metaKey) parts.push(isMac ? "Command" : "Super");
  const needsModifier = !/^F\d{1,2}$/.test(e.code);
  if (needsModifier && parts.filter((p) => p !== "Shift").length === 0) return null;
  return [...parts, e.code].join("+");
}

// ---- 色 ----

export interface ColorFormats {
  css: string;
  hex: string;
  rgb: string;
  hsl: string;
  oklch: string;
}

/** CSS の色文字列をブラウザに解釈させ、各形式に変換する */
export function colorFormats(input: string): ColorFormats | null {
  const ctx = document.createElement("canvas").getContext("2d");
  if (!ctx) return null;
  ctx.fillStyle = "#000";
  ctx.fillStyle = input.trim();
  const probe = ctx.fillStyle;
  ctx.fillStyle = "#fff";
  ctx.fillStyle = input.trim();
  if (probe !== ctx.fillStyle) return null; // 解釈できなかった
  ctx.clearRect(0, 0, 1, 1);
  ctx.fillRect(0, 0, 1, 1);
  const [r, g, b, a] = ctx.getImageData(0, 0, 1, 1).data;
  const alpha = a / 255;
  const hex = "#" + [r, g, b].map((v) => v.toString(16).padStart(2, "0")).join("").toUpperCase() + (a < 255 ? a.toString(16).padStart(2, "0").toUpperCase() : "");
  const [h, s, l] = rgbToHsl(r, g, b);
  const [L, C, H] = rgbToOklch(r, g, b);
  const al = alpha < 1 ? ` / ${+alpha.toFixed(2)}` : "";
  return {
    css: input.trim(),
    hex,
    rgb: `rgb(${r} ${g} ${b}${al})`,
    hsl: `hsl(${h} ${s}% ${l}%${al})`,
    oklch: `oklch(${+L.toFixed(3)} ${+C.toFixed(3)} ${+H.toFixed(1)}${al})`,
  };
}

function rgbToHsl(r: number, g: number, b: number): [number, number, number] {
  r /= 255; g /= 255; b /= 255;
  const max = Math.max(r, g, b), min = Math.min(r, g, b);
  const l = (max + min) / 2;
  let h = 0, s = 0;
  if (max !== min) {
    const d = max - min;
    s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
    h = max === r ? (g - b) / d + (g < b ? 6 : 0) : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
    h *= 60;
  }
  return [Math.round(h), Math.round(s * 100), Math.round(l * 100)];
}

function rgbToOklch(r: number, g: number, b: number): [number, number, number] {
  const lin = (c: number) => ((c /= 255) <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
  const [R, G, B] = [lin(r), lin(g), lin(b)];
  const l = Math.cbrt(0.4122214708 * R + 0.5363325363 * G + 0.0514459929 * B);
  const m = Math.cbrt(0.2119034982 * R + 0.6806995451 * G + 0.1073969566 * B);
  const s = Math.cbrt(0.0883024619 * R + 0.2817188376 * G + 0.6299787005 * B);
  const L = 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s;
  const A = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s;
  const Bb = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s;
  const C = Math.hypot(A, Bb);
  let H = (Math.atan2(Bb, A) * 180) / Math.PI;
  if (H < 0) H += 360;
  return [L, C, C < 0.0001 ? 0 : H];
}

/** 背景色に対して読みやすい文字色 */
export function readableOn(hex: string): string {
  const n = parseInt(hex.slice(1, 7), 16);
  const [r, g, b] = [(n >> 16) & 255, (n >> 8) & 255, n & 255];
  return 0.299 * r + 0.587 * g + 0.114 * b > 150 ? "#1B1C22" : "#FFFFFF";
}
