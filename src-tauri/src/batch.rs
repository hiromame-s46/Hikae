//! 選択順に履歴をまとめ、貼り付け先には一度だけ渡す。
//! 一覧の preview は省略・空白の圧縮済みなので、必ず DB の原文を使う。
use crate::db::Db;
use base64::prelude::*;
use clipboard_rs::common::RustImage;
use clipboard_rs::{ClipboardContent, RustImageData};
use image::{imageops, DynamicImage, ImageFormat, RgbaImage};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::Path;

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Separator {
    Line,
    Blank,
    Space,
    Tab,
    None,
}

impl Separator {
    fn text(self) -> &'static str {
        match self {
            Self::Line => "\n",
            Self::Blank => "\n\n",
            Self::Space => " ",
            Self::Tab => "\t",
            Self::None => "",
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Selection {
    pub id: i64,
    // 履歴消去後、SQLite が同じ ID を別のコピーに再利用することがある。
    pub created_at: i64,
}

pub enum Part {
    Text(String),
    Image(String),
}

pub enum Payload {
    Text(String),
    Image(RustImageData),
    Rich { html: String, plain: String },
}

impl Payload {
    pub fn write(self, ctx: &impl clipboard_rs::Clipboard) -> Result<(), String> {
        match self {
            Self::Text(text) => ctx.set_text(text),
            Self::Image(image) => ctx.set_image(image),
            Self::Rich { html, plain } => ctx.set(vec![
                ClipboardContent::Html(html),
                ClipboardContent::Text(plain),
            ]),
        }
        .map_err(|_| "クリップボードに書き込めません。もう一度お試しください".into())
    }
}

const CHANGED: &str = "履歴が変わりました。選び直してください";
const TOO_LARGE: &str = "サイズが大きすぎます。選ぶ項目を減らしてください";
const MISSING: &str = "選んだ画像を読み込めません";
const MAX_BYTES: usize = 32 * 1024 * 1024;
const MAX_PIXELS: u64 = 24_000_000;

/// DB のロック中には画像を読み込まない。
pub fn resolve(db: &Db, selection: &[Selection]) -> Result<Vec<Part>, String> {
    if selection.len() < 2 {
        return Err("2 件以上選んでください".into());
    }
    let mut seen = HashSet::new();
    let mut remaining = MAX_BYTES;
    let mut parts = Vec::new();
    for item in selection {
        if !seen.insert(item.id) {
            return Err(CHANGED.into());
        }
        let clip = db
            .get(item.id)
            .map_err(|_| "履歴を読み込めません")?
            .filter(|c| c.created_at == item.created_at)
            .ok_or(CHANGED)?;
        parts.push(match (clip.kind.as_str(), clip.text, clip.image_path) {
            ("image", _, Some(path)) => Part::Image(path),
            (_, Some(text), _) => {
                remaining = remaining.checked_sub(text.len()).ok_or(TOO_LARGE)?;
                Part::Text(text)
            }
            _ => return Err(CHANGED.into()),
        });
    }
    Ok(parts)
}

pub fn combine(parts: Vec<Part>, separator: Separator, horizontal: bool) -> Result<Payload, String> {
    let images = parts.iter().filter(|p| matches!(p, Part::Image(_))).count();
    if images == parts.len() {
        return join_images(parts, horizontal).map(Payload::Image);
    }

    let mut plain = String::new();
    let mut html = String::new();
    let mut remaining = MAX_BYTES;
    for (i, part) in parts.into_iter().enumerate() {
        if i > 0 {
            plain.push_str(separator.text());
            if images > 0 {
                push_escaped(&mut html, separator.text());
            }
        }
        match part {
            Part::Text(text) => {
                plain.push_str(&text);
                if images > 0 {
                    push_escaped(&mut html, &text);
                }
            }
            Part::Image(path) => {
                // ローカルのパスや OCR 結果は外に出さない。画像は PNG 自体を埋め込む。
                let bytes = read_png(&path, &mut remaining)?;
                html.push_str("<img alt=\"[画像]\" src=\"data:image/png;base64,");
                BASE64_STANDARD.encode_string(&bytes, &mut html);
                html.push_str("\">");
                plain.push_str("[画像]");
            }
        }
        if html.len() > MAX_BYTES * 2 || plain.len() > MAX_BYTES {
            return Err(TOO_LARGE.into());
        }
    }
    if images == 0 {
        Ok(Payload::Text(plain))
    } else {
        Ok(Payload::Rich { html, plain })
    }
}

fn push_escaped(html: &mut String, text: &str) {
    html.push_str("<span style=\"white-space:pre-wrap\">");
    for ch in text.replace("\r\n", "\n").chars() {
        match ch {
            '&' => html.push_str("&amp;"),
            '<' => html.push_str("&lt;"),
            '>' => html.push_str("&gt;"),
            '\n' | '\r' => html.push_str("<br>"),
            ch => html.push(ch),
        }
    }
    html.push_str("</span>");
}

fn read_png(path: &str, remaining: &mut usize) -> Result<Vec<u8>, String> {
    use std::io::Read;
    let file = std::fs::File::open(path).map_err(|_| MISSING)?;
    let mut data = Vec::new();
    file.take(*remaining as u64 + 1).read_to_end(&mut data).map_err(|_| MISSING)?;
    *remaining = remaining.checked_sub(data.len()).ok_or(TOO_LARGE)?;
    if !data.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err(MISSING.into());
    }
    Ok(data)
}

/// 画像だけなら通常の画像貼り付けに対応するアプリでも使えるよう、等倍で 1 枚にする。
fn join_images(parts: Vec<Part>, horizontal: bool) -> Result<RustImageData, String> {
    let mut files = vec![];
    let (mut width, mut height) = (0u32, 0u32);
    for part in parts {
        let Part::Image(path) = part else { return Err(MISSING.into()) };
        let (w, h) = image::image_dimensions(Path::new(&path)).map_err(|_| MISSING)?;
        if horizontal {
            width = width.checked_add(w).ok_or(TOO_LARGE)?;
            height = height.max(h);
        } else {
            width = width.max(w);
            height = height.checked_add(h).ok_or(TOO_LARGE)?;
        }
        if w == 0 || h == 0 || width as u64 * height as u64 > MAX_PIXELS {
            return Err(TOO_LARGE.into());
        }
        files.push((path, w, h));
    }
    let mut canvas = RgbaImage::new(width, height);
    let (mut x, mut y) = (0, 0);
    let mut remaining = MAX_BYTES;
    for (path, w, h) in files {
        let png = read_png(&path, &mut remaining)?;
        let img = image::load_from_memory_with_format(&png, ImageFormat::Png).map_err(|_| MISSING)?;
        if img.width() != w || img.height() != h {
            return Err(CHANGED.into());
        }
        imageops::replace(&mut canvas, &img, x, y);
        if horizontal {
            x += w as i64;
        } else {
            y += h as i64;
        }
    }
    Ok(RustImageData::from_dynamic_image(DynamicImage::ImageRgba8(canvas)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::NewClip;
    use image::Rgba;

    fn insert(db: &Db, text: &str, now: i64) -> Selection {
        let row = NewClip {
            kind: "text", text: Some(text), hash: text, image_path: None, thumb_path: None,
            width: None, height: None, source_id: None, source_name: None, reading: None,
        };
        db.upsert(&row, now).unwrap();
        Selection { id: db.id_of(text).unwrap().unwrap(), created_at: now }
    }

    #[test]
    fn preserves_full_text_order_and_whitespace() {
        let db = Db::open(Path::new(":memory:")).unwrap();
        let long = " 先頭\t".to_owned() + &"控え".repeat(501) + "\r\n  末尾  ";
        let a = insert(&db, &long, 10);
        let b = insert(&db, "1\n2", 20);
        let selection = [a, b];
        for sep in [Separator::Line, Separator::Blank, Separator::Space, Separator::Tab, Separator::None] {
            let parts = resolve(&db, &selection).unwrap();
            let Payload::Text(out) = combine(parts, sep, false).unwrap() else { panic!() };
            assert_eq!(out, format!("{long}{}1\n2", sep.text()));
        }
    }

    #[test]
    fn removed_or_reused_rows_fail_the_entire_operation() {
        let db = Db::open(Path::new(":memory:")).unwrap();
        let first = insert(&db, "a", 1);
        let last = insert(&db, "b", 2);
        db.delete(last.id).unwrap();
        let selection = [first, last];
        assert!(resolve(&db, &selection).is_err());
        let replacement = insert(&db, "replacement", 3);
        assert_eq!(replacement.id, selection[1].id);
        assert!(resolve(&db, &selection).is_err());
        assert!(resolve(&db, &[]).is_err());
        assert!(resolve(&db, &[Selection { id: replacement.id, created_at: 3 }, replacement]).is_err());
    }

    fn png(path: &Path, width: u32, height: u32, color: [u8; 4]) -> Part {
        RgbaImage::from_pixel(width, height, Rgba(color)).save(path).unwrap();
        Part::Image(path.to_string_lossy().into_owned())
    }

    #[test]
    fn images_join_at_actual_size_with_transparent_margins_in_both_directions() {
        let dir = tempfile::tempdir().unwrap();
        let red = [250, 0, 0, 255];
        let blue = [0, 0, 250, 180];
        for horizontal in [true, false] {
            let a = png(&dir.path().join("a.png"), 1, 3, red);
            let b = png(&dir.path().join("b.png"), 2, 1, blue);
            let Payload::Image(out) = combine(vec![a, b], Separator::Line, horizontal).unwrap() else { panic!() };
            let rgba = out.to_rgba8().unwrap();
            assert_eq!(rgba.dimensions(), if horizontal { (3, 3) } else { (2, 4) });
            assert_eq!(rgba[(0, 0)], Rgba(red));
            assert_eq!(rgba[if horizontal { (2, 0) } else { (1, 3) }], Rgba(blue));
            assert_eq!(rgba[(1, 1)].0[3], 0);
        }
    }

    #[test]
    fn mixed_paste_embeds_png_and_escapes_user_markup() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("private-name.png");
        let img = png(&path, 2, 2, [1, 2, 3, 255]);
        let text = "<img src=x>\r\n<a>& の控え";
        let parts = vec![Part::Text(text.into()), img, Part::Text("終わり".into())];
        let Payload::Rich { html, plain } = combine(parts, Separator::Tab, false).unwrap() else { panic!() };
        assert_eq!(plain, format!("{text}\t[画像]\t終わり"));
        assert_eq!(html.matches("<img ").count(), 1);
        assert!(html.contains("&lt;img src=x&gt;<br>&lt;a&gt;&amp;"));
        assert!(html.contains("data:image/png;base64,iVBOR"));
        assert!(!html.contains("private-name"));
        assert!(!html.contains("file://"));
    }

    #[test]
    fn a_missing_file_does_not_silently_drop_an_image() {
        let parts = vec![Part::Text("x".into()), Part::Image("".into())];
        assert!(combine(parts, Separator::Line, false).is_err());
    }

    #[test]
    fn old_preferences_keep_paste_untouched() {
        let s: crate::settings::Settings = serde_json::from_str(r#"{"maxItems":1000,"autoPaste":false}"#).unwrap();
        assert!(!s.hold_to_paste);
        assert_eq!(s.separator, Separator::Line);
        assert!(!s.auto_paste);
        assert_eq!(s.max_items, 1000);
    }
}
