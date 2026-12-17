// カテゴリの色。実際の色は app.css の --cat-* （明暗それぞれ）
import type { Category, CategoryColor } from "./types";

export const CATEGORY_COLORS: { id: CategoryColor; name: string }[] = [
  { id: "red", name: "赤" },
  { id: "orange", name: "橙" },
  { id: "yellow", name: "黄" },
  { id: "green", name: "緑" },
  { id: "blue", name: "青" },
  { id: "purple", name: "紫" },
  { id: "gray", name: "灰" },
];

export const catColor = (c: CategoryColor) => `var(--cat-${c})`;

/** 新しく作るカテゴリの色（まだ使っていない色から順に） */
export function nextColor(existing: Category[]): CategoryColor {
  const used = new Set(existing.map((c) => c.color));
  return (CATEGORY_COLORS.find((c) => !used.has(c.id)) ?? CATEGORY_COLORS[existing.length % CATEGORY_COLORS.length]).id;
}
