// 依存なしでアイコン PNG を生成する。
// モチーフ: 「控え」= 切り取り線の付いた伝票の半券（左右に半円の切り欠き）。
//   node scripts/gen-icons.mjs  →  src-tauri/icons/app-icon.png（tauri icon の元画像）と tray 用 PNG
import { mkdirSync, writeFileSync } from "node:fs";
import { deflateSync } from "node:zlib";

const crcTable = Array.from({ length: 256 }, (_, n) => {
  let c = n;
  for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
  return c >>> 0;
});
const crc32 = (buf) => {
  let c = 0xffffffff;
  for (const b of buf) c = crcTable[(c ^ b) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
};
const chunk = (type, data) => {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length);
  const td = Buffer.concat([Buffer.from(type), data]);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(td));
  return Buffer.concat([len, td, crc]);
};
function encodePng(size, pixel) {
  const raw = Buffer.alloc((size * 4 + 1) * size);
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      // 4x4 スーパーサンプリングでアンチエイリアス
      let r = 0, g = 0, b = 0, a = 0;
      for (let sy = 0; sy < 4; sy++)
        for (let sx = 0; sx < 4; sx++) {
          const [pr, pg, pb, pa] = pixel((x + (sx + 0.5) / 4) / size, (y + (sy + 0.5) / 4) / size);
          r += pr * pa; g += pg * pa; b += pb * pa; a += pa;
        }
      const o = y * (size * 4 + 1) + 1 + x * 4;
      raw[o] = a ? r / a : 0; raw[o + 1] = a ? g / a : 0; raw[o + 2] = a ? b / a : 0; raw[o + 3] = (a / 16) * 255;
    }
  }
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(size, 0); ihdr.writeUInt32BE(size, 4);
  ihdr[8] = 8; ihdr[9] = 6;
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk("IHDR", ihdr), chunk("IDAT", deflateSync(raw, { level: 9 })), chunk("IEND", Buffer.alloc(0)),
  ]);
}

// 角丸矩形の内側判定 (u,v は 0..1)
const inRoundRect = (u, v, x0, y0, x1, y1, r) => {
  if (u < x0 || u > x1 || v < y0 || v > y1) return false;
  const cx = Math.min(Math.max(u, x0 + r), x1 - r);
  const cy = Math.min(Math.max(v, y0 + r), y1 - r);
  return (u - cx) ** 2 + (v - cy) ** 2 <= r * r;
};
const inCircle = (u, v, cx, cy, r) => (u - cx) ** 2 + (v - cy) ** 2 <= r * r;

/** 半券の形。notchY の高さで左右に半円の切り欠き */
function stub(u, v, { x0, y0, x1, y1, r, notchY, notchR }) {
  if (!inRoundRect(u, v, x0, y0, x1, y1, r)) return false;
  if (inCircle(u, v, x0, notchY, notchR) || inCircle(u, v, x1, notchY, notchR)) return false;
  return true;
}

const CARBON = [63, 58, 196];
const PAPER = [250, 250, 252];
const PENCIL = [176, 178, 196];
const SEAL = [214, 64, 44];

// アプリアイコン（macOS のグリッドに合わせ 824/1024 の角丸正方形）
function appIcon(u, v) {
  const m = 100 / 1024;
  if (!inRoundRect(u, v, m, m, 1 - m, 1 - m, 0.18)) return [0, 0, 0, 0];
  const s = { x0: 0.29, y0: 0.22, x1: 0.71, y1: 0.78, r: 0.035, notchY: 0.6, notchR: 0.045 };
  if (stub(u, v, s)) {
    // 切り取り線（点線）
    if (Math.abs(v - s.notchY) < 0.007 && u > s.x0 + 0.06 && u < s.x1 - 0.06 && Math.floor((u - s.x0) / 0.03) % 2 === 0)
      return [...PENCIL, 1];
    // 本文の 2 行
    if (inRoundRect(u, v, 0.35, 0.31, 0.65, 0.335, 0.012)) return [...PENCIL, 1];
    if (inRoundRect(u, v, 0.35, 0.39, 0.56, 0.415, 0.012)) return [...PENCIL, 1];
    // 控えの印（朱の丸印）
    if (inCircle(u, v, 0.6, 0.69, 0.042)) return [...SEAL, 1];
    return [...PAPER, 1];
  }
  return [...CARBON, 1];
}

// メニューバー / タスクトレイ用（単色シルエット、本文の行は抜き）
function trayIcon([r, g, b]) {
  return (u, v) => {
    const s = { x0: 0.2, y0: 0.08, x1: 0.8, y1: 0.92, r: 0.08, notchY: 0.66, notchR: 0.1 };
    if (!stub(u, v, s)) return [r, g, b, 0];
    const line1 = inRoundRect(u, v, 0.33, 0.24, 0.67, 0.32, 0.03);
    const line2 = inRoundRect(u, v, 0.33, 0.42, 0.56, 0.5, 0.03);
    const perf = Math.abs(v - s.notchY) < 0.035 && u > 0.33 && u < 0.67;
    return [r, g, b, line1 || line2 || perf ? 0 : 1];
  };
}

mkdirSync("src-tauri/icons", { recursive: true });
writeFileSync("src-tauri/icons/app-icon.png", encodePng(1024, appIcon));
writeFileSync("src-tauri/icons/tray-template.png", encodePng(22, trayIcon([0, 0, 0])));
writeFileSync("src-tauri/icons/tray-template@2x.png", encodePng(44, trayIcon([0, 0, 0])));
writeFileSync("src-tauri/icons/tray-light.png", encodePng(32, trayIcon([255, 255, 255])));
console.log("icons → src-tauri/icons/");
