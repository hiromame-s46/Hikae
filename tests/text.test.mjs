import test from "node:test";
import assert from "node:assert/strict";
import { around, highlight, tokenize } from "../src/lib/highlight.ts";
import { singleLine } from "../src/lib/transforms.ts";

test("検索語の順序やプレビュー外の語にかかわらず最初の一致を表示", () => {
  const text = "あ".repeat(50) + "検索" + "い".repeat(40) + "末尾";
  for (const terms of [["別の語", "検索"], ["末尾", "検索"]]) {
    assert.equal(around(text, terms), "…" + text.slice(34));
  }
  assert.equal(around(text, ["なし"]), text);
});

test("省略位置で絵文字を分断しない", () => {
  assert.equal(around("あ".repeat(30) + "🙂検索", ["検索"], 1), "…🙂検索");
});

test("元の文字位置で記号も含めて強調し、空の語は無視する", () => {
  assert.deepEqual(highlight("İABC.[x]!", ["abc.[x]", ""]), [
    { text: "İ", hit: false }, { text: "ABC.[x]", hit: true }, { text: "!", hit: false },
  ]);
});

test("改行形式が混在しても1行に変換する", () => {
  assert.equal(singleLine("日\r本\r\n語\nhello\u2028world\u2029!"), "日本語 hello world !");
});
test("検索語自体の文字数を保つ", () => {
  assert.deepEqual(highlight("İ", tokenize("İ")), [{ text: "İ", hit: true }]);
});
