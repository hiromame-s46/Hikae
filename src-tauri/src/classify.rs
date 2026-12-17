//! テキストの種類を判定する（URL・カラーコード・その他）。

pub fn classify_text(text: &str) -> &'static str {
    let t = text.trim();
    if t.is_empty() || t.contains('\n') {
        return "text";
    }
    if is_url(t) {
        "url"
    } else if is_color(t) {
        "color"
    } else {
        "text"
    }
}

fn is_url(t: &str) -> bool {
    (t.starts_with("https://") || t.starts_with("http://"))
        && t.len() > 10
        && !t.chars().any(char::is_whitespace)
}

fn is_color(t: &str) -> bool {
    if let Some(hex) = t.strip_prefix('#') {
        return matches!(hex.len(), 3 | 4 | 6 | 8) && hex.chars().all(|c| c.is_ascii_hexdigit());
    }
    let lower = t.to_ascii_lowercase();
    ["rgb(", "rgba(", "hsl(", "hsla(", "oklch(", "oklab("]
        .iter()
        .any(|p| lower.starts_with(p))
        && lower.ends_with(')')
        && lower.len() < 64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_kinds() {
        assert_eq!(classify_text("https://example.com/a?b=c"), "url");
        assert_eq!(classify_text("#3F3AC4"), "color");
        assert_eq!(classify_text("rgb(10, 20, 30)"), "color");
        assert_eq!(classify_text("#hashtag"), "text");
        assert_eq!(classify_text("https://a.com\nfoo"), "text");
        assert_eq!(classify_text("こんにちは"), "text");
    }
}
