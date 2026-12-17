// 貼り付け前にテキストを整える変換。結果が元と同じになる変換はメニューに出さない。

const CJK = /[　-ヿ㐀-鿿豈-﫿＀-￯]/;

/** 前後の空白・空行を除く */
export function trimmed(text: string): string {
  return text.trim();
}

/** 改行をなくして 1 行にする。日本語どうしの境目は詰め、英語などは空白でつなぐ */
export function singleLine(text: string): string {
  const lines = text
    .split(/\r\n|[\r\n\u2028\u2029]/)
    .map((l) => l.trim())
    .filter(Boolean);
  return lines.reduce((acc, line) => {
    if (!acc) return line;
    const joinTight = CJK.test(acc.at(-1)!) && CJK.test(line[0]);
    return acc + (joinTight ? "" : " ") + line;
  }, "");
}

/** 全角の英数字・記号・空白を半角にする（カタカナはそのまま） */
export function halfWidth(text: string): string {
  return text
    .replace(/[！-～]/g, (c) => String.fromCharCode(c.charCodeAt(0) - 0xfee0))
    .replace(/　/g, " ");
}

export interface TextTransform {
  id: string;
  label: string;
  apply: (text: string) => string;
}

export const TEXT_TRANSFORMS: TextTransform[] = [
  { id: "trim", label: "前後の空白を除いて貼り付け", apply: trimmed },
  { id: "single", label: "1 行にして貼り付け", apply: singleLine },
  { id: "half", label: "全角英数を半角にして貼り付け", apply: halfWidth },
];

/** この文字列で効果のある変換だけ */
export function applicableTransforms(text: string): TextTransform[] {
  return TEXT_TRANSFORMS.filter((t) => t.apply(text) !== text);
}
