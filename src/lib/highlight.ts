export interface Segment {
  text: string;
  hit: boolean;
}

// 大文字小文字の変換で文字数が変わっても、元の文字列上の位置を使う。
function literal(token: string): RegExp {
  return new RegExp(token.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"), "giu");
}

/** 検索語の位置で文字列を分割する（大文字小文字を区別しない） */
export function highlight(text: string, tokens: string[]): Segment[] {
  if (!tokens.length || !text) return [{ text, hit: false }];
  const marks = new Array<boolean>(text.length).fill(false);
  for (const token of tokens) {
    if (!token) continue;
    for (const match of text.matchAll(literal(token))) {
      marks.fill(true, match.index, match.index + match[0].length);
    }
  }
  const out: Segment[] = [];
  for (let i = 0; i < text.length; i++) {
    const last = out[out.length - 1];
    if (last && last.hit === marks[i]) last.text += text[i];
    else out.push({ text: text[i], hit: marks[i] });
  }
  return out;
}

/** 1 行表示用: 最初に見つかった語が見えるように前を省く */
export function around(text: string, tokens: string[], lead = 16): string {
  if (!tokens.length) return text;
  let first = Infinity;
  for (const token of tokens) {
    if (!token) continue;
    const index = text.search(literal(token));
    if (index >= 0) first = Math.min(first, index);
  }
  if (!Number.isFinite(first) || first <= lead + 8) return text;
  let start = first - lead;
  if (/[\uDC00-\uDFFF]/.test(text[start])) start--;
  return "…" + text.slice(start);
}

export function tokenize(query: string): string[] {
  return query.split(/\s+/).filter(Boolean);
}
