//! 検索用の「読み」（ひらがな）。漢字やカタカナを含むものを、ひらがなでも探せるようにする。
//! 例: 「東京タワーに行く」→「とうきょうたわーにいく」
//!
//! 読みは OS の辞書で作る（macOS: CFStringTokenizer、Windows: JapanesePhoneticAnalyzer）。
//! どちらも端末内で完結する。
//! 読みの付け方が分からない語は元のまま残し、カタカナはひらがなにそろえる。

/// 読みを作る長さの上限（長い文書をコピーしても重くならないよう、先頭だけ）
const MAX_CHARS: usize = 20_000;

pub fn is_kanji(c: char) -> bool {
    matches!(c,
        '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}' | '\u{20000}'..='\u{2FA1F}'
        | '々' | '〆' | 'ヶ' | 'ヵ')
}

fn is_katakana(c: char) -> bool {
    matches!(c, '\u{30A1}'..='\u{30FA}' | '\u{FF66}'..='\u{FF9D}')
}

/// カタカナをひらがなにする（読みと検索語の表記をそろえる）
pub fn to_hiragana(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '\u{30A1}'..='\u{30F6}' => char::from_u32(c as u32 - 0x60).unwrap_or(c),
            _ => c,
        })
        .collect()
}

/// 本文の読み。漢字もカタカナも含まなければ None（本文そのままで探せるので作らない）。
pub fn reading(text: &str) -> Option<String> {
    if !text.chars().any(|c| is_kanji(c) || is_katakana(c)) {
        return None;
    }
    let head: String = text.chars().take(MAX_CHARS).collect();
    let r = platform::reading(&head).unwrap_or_else(|| to_hiragana(&head));
    Some(with_common_readings(&r))
}

/// 辞書の読みが、ふだん使う読みと違いやすいところを補う
///  - 「12月」は「12つき」と読まれるので「12がつ」にする
///  - 「日本」は「にっぽん」と読まれるので「にほん」でも見つかるよう、言い換えを後ろに足す
fn with_common_readings(r: &str) -> String {
    let chars: Vec<char> = r.chars().collect();
    let mut out = String::with_capacity(r.len());
    let mut i = 0;
    while i < chars.len() {
        if i > 0 && chars[i - 1].is_ascii_digit() && chars[i..].starts_with(&['つ', 'き']) {
            out.push_str("がつ");
            i += 2;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    if out.contains("にっぽん") {
        let alt = out.replace("にっぽん", "にほん");
        out.push('\n');
        out.push_str(&alt);
    }
    out
}

/// 検索語の言い換え（そのまま・ひらがな・漢字なら読み）。重複は除く。
pub fn query_variants(token: &str) -> Vec<String> {
    let mut out = vec![token.to_string()];
    let hira = to_hiragana(token);
    if !out.contains(&hira) {
        out.push(hira);
    }
    if token.chars().any(is_kanji) {
        if let Some(r) = platform::reading(token) {
            if !out.contains(&r) {
                out.push(r);
            }
        }
    }
    out
}

#[cfg(target_os = "macos")]
mod platform {
    use objc2_core_foundation::{
        kCFStringTokenizerAttributeLatinTranscription, kCFStringTokenizerUnitWordBoundary, CFLocale, CFRange, CFString,
        CFStringTokenizer, CFStringTokenizerTokenType,
    };
    use objc2_foundation::{NSString, NSStringTransformLatinToHiragana};

    pub fn reading(text: &str) -> Option<String> {
        // 半角カナ・全角英数をそろえる（NFKC）
        let text = NSString::from_str(text).precomposedStringWithCompatibilityMapping().to_string();
        let units: Vec<u16> = text.encode_utf16().collect();
        let string = CFString::from_str(&text);
        let locale = CFLocale::new(None, Some(&CFString::from_static_str("ja")))?;
        let range = CFRange { location: 0, length: units.len() as isize };
        let tokenizer =
            unsafe { CFStringTokenizer::new(None, Some(&string), range, kCFStringTokenizerUnitWordBoundary, Some(&locale)) }?;

        let slice = |a: usize, b: usize| String::from_utf16_lossy(&units[a.min(units.len())..b.min(units.len())]);
        let mut out = String::with_capacity(text.len() * 2);
        let mut pos = 0usize;
        while tokenizer.advance_to_next_token() != CFStringTokenizerTokenType::None {
            let r = tokenizer.current_token_range();
            let (start, end) = (r.location.max(0) as usize, (r.location + r.length).max(0) as usize);
            if start < pos {
                continue;
            }
            // 語と語のあいだ（空白・記号）はそのまま
            out.push_str(&super::to_hiragana(&slice(pos, start)));
            let word = slice(start, end);
            match word.chars().any(super::is_kanji).then(|| kanji_reading(&tokenizer)).flatten() {
                Some(r) => out.push_str(&r),
                None => out.push_str(&super::to_hiragana(&word)),
            }
            pos = end;
        }
        out.push_str(&super::to_hiragana(&slice(pos, units.len())));
        Some(out)
    }

    /// 今の語のローマ字表記（例: tōkyō）をひらがなにする
    fn kanji_reading(tokenizer: &CFStringTokenizer) -> Option<String> {
        let latin = tokenizer.current_token_attribute(kCFStringTokenizerAttributeLatinTranscription)?;
        let latin = latin.downcast_ref::<CFString>()?.to_string();
        let hira = NSString::from_str(&latin).stringByApplyingTransform_reverse(unsafe { NSStringTransformLatinToHiragana }, false)?;
        let hira = hira.to_string();
        // 変換しきれなかったローマ字が残るなら使わない
        (!hira.chars().any(|c| c.is_ascii_alphabetic())).then_some(hira)
    }
}

/// Windows: このスレッドで WinRT（読み・文字認識）を使えるようにする（スレッドごとに一度）
#[cfg(windows)]
pub fn init_winrt() {
    use std::cell::Cell;
    use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};
    thread_local!(static DONE: Cell<bool> = const { Cell::new(false) });
    DONE.with(|done| {
        if !done.get() {
            // 既に別の方式で初期化済みのスレッドではエラーになるが、そのまま使える
            let _ = unsafe { RoInitialize(RO_INIT_MULTITHREADED) };
            done.set(true);
        }
    });
}

#[cfg(windows)]
mod platform {
    use windows::core::HSTRING;
    use windows::Globalization::JapanesePhoneticAnalyzer;

    /// JapanesePhoneticAnalyzer は一度に 100 文字までしか受け付けないので、区切って読む
    const CHUNK: usize = 100;

    pub fn reading(text: &str) -> Option<String> {
        super::init_winrt();
        let chars: Vec<char> = text.chars().collect();
        let mut out = String::with_capacity(text.len() * 2);
        for chunk in chars.chunks(CHUNK) {
            let part: String = chunk.iter().collect();
            let words = JapanesePhoneticAnalyzer::GetWords(&HSTRING::from(part.as_str())).ok()?;
            for word in words {
                let display = word.DisplayText().map(|s| s.to_string()).unwrap_or_default();
                if display.chars().any(super::is_kanji) {
                    match word.YomiText() {
                        Ok(yomi) if !yomi.is_empty() => out.push_str(&super::to_hiragana(&yomi.to_string())),
                        _ => out.push_str(&display),
                    }
                } else {
                    out.push_str(&super::to_hiragana(&display));
                }
            }
        }
        Some(out)
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
mod platform {
    pub fn reading(_text: &str) -> Option<String> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn katakana_becomes_hiragana() {
        assert_eq!(to_hiragana("コーヒー"), "こーひー");
        assert_eq!(to_hiragana("abc あ"), "abc あ");
    }

    #[test]
    fn common_readings() {
        assert_eq!(with_common_readings("2026ねん12つきぶん"), "2026ねん12がつぶん");
        assert_eq!(with_common_readings("にっぽんご"), "にっぽんご\nにほんご");
        assert_eq!(with_common_readings("つきみ"), "つきみ");
    }

    #[test]
    fn plain_text_needs_no_reading() {
        assert_eq!(reading("hello world"), None);
        assert_eq!(reading("ありがとう"), None);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn kanji_gets_hiragana_reading() {
        let r = reading("東京タワーに行く").unwrap();
        assert!(r.contains("とうきょう"), "{r}");
        assert!(r.contains("たわー"), "{r}");
        let r = reading("会議の議事録").unwrap();
        assert!(r.contains("かいぎ"), "{r}");
        assert!(r.contains("ぎじろく"), "{r}");
        // 英字はそのまま
        let r = reading("Rust で開発").unwrap();
        assert!(r.starts_with("Rust で"), "{r}");
        assert!(query_variants("議事録").iter().any(|v| v == "ぎじろく"));
    }
}

#[cfg(all(test, target_os = "macos"))]
mod samples {
    /// 読みの例を表示する（cargo test print_readings -- --ignored --nocapture）
    #[test]
    #[ignore = "prints samples"]
    fn print_readings() {
        for s in [
            "東京タワーに行く",
            "会議の議事録を共有します",
            "株式会社ひかえ 御中",
            "請求書 2026年12月分",
            "ｺｰﾋｰ豆を注文",
            "日本語入力で漢字変換",
            "Rust で開発中の新機能",
            "明日の打ち合わせは渋谷で",
        ] {
            println!("{s} → {}", super::reading(s).unwrap_or_default());
        }
    }
}
