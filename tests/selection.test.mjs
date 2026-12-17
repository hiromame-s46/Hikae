import test from "node:test";
import assert from "node:assert/strict";
import {
  emptySelection,
  extendRange,
  moveEntry,
  nextIndex,
  separators,
  toggleEntry,
} from "../src/panel/selection.ts";

const rows = Array.from({ length: 8 }, (_, id) => ({ id, createdAt: id + 100, preview: "行 " + id }));
const ids = (selection) => selection.entries.map((c) => c.id);

test("Shift で選択・縮小・起点を越えて反転する", () => {
  const a = extendRange(emptySelection(), rows, 2, 5);
  assert.deepEqual(ids(a), [2, 3, 4, 5]);
  const b = extendRange(a, rows, 5, 3);
  assert.deepEqual(ids(b), [2, 3]);
  assert.deepEqual(ids(extendRange(b, rows, 3, 0)), [2, 1, 0]);
  assert.deepEqual(ids(a), [2, 3, 4, 5]);
});

test("個別に選んだものは Shift の範囲を戻しても残る", () => {
  const a = toggleEntry(toggleEntry(emptySelection(), rows[5]), rows[3]);
  const b = extendRange(a, rows, 3, 6);
  assert.deepEqual(ids(b), [5, 3, 4, 6]);
  assert.deepEqual(ids(extendRange(b, rows, 6, 3)), [5, 3]);
  assert.deepEqual(ids(toggleEntry(b, rows[3])), [5, 4, 6]);
});

test("検索をまたぐ追加と、順番の入れ替え", () => {
  const added = toggleEntry(emptySelection(), rows[4]);
  const picks = extendRange(added, [rows[3], rows[2], rows[0]], 0, 2);
  assert.deepEqual(ids(picks), [4, 3, 2, 0]);
  const moved = moveEntry(picks, 3, 1);
  assert.deepEqual(ids(moved), [4, 0, 3, 2]);
  assert.equal(moveEntry(moved, -1, 0), moved);
  assert.equal(moveEntry(moved, 0, 4), moved);
});

test("選択は画面上の行番号ではなく ID を追跡する", () => {
  const initial = toggleEntry(emptySelection(), rows[5]);
  const updated = [rows[7], ...rows.slice(1, 7)].reverse();
  const more = extendRange(initial, updated, 0, 3);
  assert.deepEqual(ids(more), [5, 4, 3]);
  const fresh = structuredClone(rows[4]);
  assert.deepEqual(ids(toggleEntry(more, fresh)), [5, 3]);
});

test("空の一覧、1 件、V で末尾から先頭へ", () => {
  assert.equal(nextIndex(0, 0), 0);
  assert.equal(nextIndex(0, 1), 0);
  assert.equal(nextIndex(1, 3), 2);
  assert.equal(nextIndex(2, 3), 0);
  assert.deepEqual(ids(extendRange(emptySelection(), [], 0, 4)), []);
});

test("改行・空行・空白・タブ・区切りなしを区別", () => {
  assert.deepEqual(Object.values(separators).map((s) => s.value), ["\n", "\n\n", " ", "\t", ""]);
});
