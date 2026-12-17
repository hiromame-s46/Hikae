import type { ClipSummary, Separator } from "../lib/types";

export const separators: Record<Separator, { label: string; value: string }> = {
  line: { label: "改行", value: "\n" },
  blank: { label: "空行", value: "\n\n" },
  space: { label: "空白", value: " " },
  tab: { label: "タブ", value: "\t" },
  none: { label: "なし", value: "" },
};

export const separatorKeys = Object.keys(separators) as Separator[];

export interface Selection {
  // 選択順を一覧の位置から独立させる。検索やタブをまたいで追加できる。
  entries: ClipSummary[];
  anchor: number | null;
  // Shift で伸縮する範囲を、個別に選んだ項目と区別する。
  beforeRange?: ClipSummary[];
}

export function emptySelection(): Selection {
  return { entries: [], anchor: null };
}

export function toggleEntry(selection: Selection, clip: ClipSummary): Selection {
  const { entries } = selection;
  return {
    entries: entries.some((c) => c.id === clip.id) ? entries.filter((c) => c.id !== clip.id) : [...entries, clip],
    anchor: clip.id,
  };
}

/** 選択を始めた側から順に追加。逆向きの選択、範囲の縮小、起点を越えた折り返しにも対応。 */
export function extendRange(selection: Selection, rows: ClipSummary[], from: number, to: number): Selection {
  if (!rows[from] || !rows[to]) return selection;
  const anchor = rows.findIndex((c) => c.id === selection.anchor);
  const start = anchor === -1 ? from : anchor;
  const beforeRange = selection.beforeRange ?? selection.entries;
  const seen = new Set(beforeRange.map((c) => c.id));
  const range = rows.slice(Math.min(start, to), Math.max(start, to) + 1);
  if (to < start) range.reverse();
  return {
    entries: [...beforeRange, ...range.filter((c) => !seen.has(c.id))],
    anchor: rows[start].id,
    beforeRange,
  };
}

export function moveEntry(selection: Selection, from: number, to: number): Selection {
  const entries = [...selection.entries];
  if (!entries[from] || !entries[to] || from === to) return selection;
  entries.splice(to, 0, ...entries.splice(from, 1));
  return { entries, anchor: null };
}

export function nextIndex(index: number, count: number) {
  return count ? (index + 1) % count : 0;
}
