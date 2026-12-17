//! 履歴の保存（SQLite + FTS5 trigram で日本語の部分一致検索）。
//! 本文のほか、読み（ひらがな）と画像の中の文字（OCR）も索引に入れる。
use rusqlite::{params, params_from_iter, Connection, OptionalExtension, Row};
use serde::Serialize;
use std::path::Path;

use crate::reading;

pub struct Db {
    conn: Connection,
}

pub struct NewClip<'a> {
    pub kind: &'a str,
    pub text: Option<&'a str>,
    pub hash: &'a str,
    pub image_path: Option<&'a str>,
    pub thumb_path: Option<&'a str>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub source_id: Option<&'a str>,
    pub source_name: Option<&'a str>,
    /// 検索用の読み（ひらがな）。不要なら空文字
    pub reading: Option<&'a str>,
}

/// 利用者が作る分類（「仕事」「コード」など）。項目は 1 つのカテゴリに入る。
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub id: i64,
    pub name: String,
    /// red | orange | yellow | green | blue | purple | gray
    pub color: String,
    pub count: i64,
}

/// 一覧表示用（本文は先頭だけ）
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipSummary {
    pub id: i64,
    pub kind: String,
    pub preview: String,
    pub char_count: i64,
    pub line_count: i64,
    pub thumb_path: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub source_id: Option<String>,
    pub source_name: Option<String>,
    /// コピー元アプリのアイコン（コマンド側で埋める）
    pub icon_path: Option<String>,
    pub pinned: bool,
    pub category_id: Option<i64>,
    pub created_at: i64,
    pub used_at: i64,
}

/// プレビュー表示用（本文すべて）
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipDetail {
    pub id: i64,
    pub kind: String,
    pub text: Option<String>,
    pub image_path: Option<String>,
    pub thumb_path: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub source_id: Option<String>,
    pub source_name: Option<String>,
    pub icon_path: Option<String>,
    pub pinned: bool,
    pub category_id: Option<i64>,
    /// 画像の中の文字（読み取り前・読み取れなかったときは None）
    pub ocr: Option<String>,
    pub created_at: i64,
    pub used_at: i64,
    pub use_count: i64,
}

/// 削除した行が持っていた画像ファイル（呼び出し側で消す）
pub type Leftovers = Vec<String>;

const PREVIEW_CHARS: i64 = 400;

impl Db {
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute_batch(
            r#"
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS clips (
              id          INTEGER PRIMARY KEY,
              kind        TEXT    NOT NULL,          -- text | url | color | image
              text        TEXT,
              hash        TEXT    NOT NULL UNIQUE,
              image_path  TEXT,
              thumb_path  TEXT,
              width       INTEGER,
              height      INTEGER,
              source_id   TEXT,
              source_name TEXT,
              pinned      INTEGER NOT NULL DEFAULT 0,
              created_at  INTEGER NOT NULL,
              used_at     INTEGER NOT NULL,
              use_count   INTEGER NOT NULL DEFAULT 0
            );
            CREATE INDEX IF NOT EXISTS clips_used ON clips (used_at DESC);
            CREATE INDEX IF NOT EXISTS clips_pinned ON clips (pinned, used_at DESC);

            CREATE VIRTUAL TABLE IF NOT EXISTS clips_fts USING fts5(
              text, content = 'clips', content_rowid = 'id', tokenize = 'trigram'
            );
            CREATE TRIGGER IF NOT EXISTS clips_ai AFTER INSERT ON clips BEGIN
              INSERT INTO clips_fts (rowid, text) VALUES (new.id, new.text);
            END;
            CREATE TRIGGER IF NOT EXISTS clips_ad AFTER DELETE ON clips BEGIN
              INSERT INTO clips_fts (clips_fts, rowid, text) VALUES ('delete', old.id, old.text);
            END;
            "#,
        )?;
        migrate(&conn)?;
        Ok(Self { conn })
    }

    /// 新規なら追加、同じ内容があれば「最後に使った時刻」を更新して先頭へ。新規なら true。
    pub fn upsert(&self, c: &NewClip, now: i64) -> rusqlite::Result<bool> {
        let bumped = self.conn.execute(
            "UPDATE clips SET used_at = ?1 WHERE hash = ?2",
            params![now, c.hash],
        )?;
        if bumped > 0 {
            return Ok(false);
        }
        self.conn.execute(
            "INSERT INTO clips (kind, text, hash, image_path, thumb_path, width, height,
                                source_id, source_name, reading, created_at, used_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?11)",
            params![
                c.kind, c.text, c.hash, c.image_path, c.thumb_path, c.width, c.height,
                c.source_id, c.source_name, c.reading, now
            ],
        )?;
        Ok(true)
    }

    #[cfg(test)]
    pub fn id_of(&self, hash: &str) -> rusqlite::Result<Option<i64>> {
        self.conn
            .query_row("SELECT id FROM clips WHERE hash = ?1", [hash], |r| r.get(0))
            .optional()
    }

    pub fn exists(&self, hash: &str) -> rusqlite::Result<bool> {
        self.conn
            .query_row("SELECT 1 FROM clips WHERE hash = ?1", [hash], |_| Ok(()))
            .optional()
            .map(|r| r.is_some())
    }

    /// 検索 + 絞り込み。query はスペース区切りで AND。
    /// 各語は本文・読み・画像の文字のどれかに含まれればよい。カタカナはひらがなに、漢字は読みにも言い換えて探す
    /// （「ぎじろく」で「議事録」、「とうきょう」で「東京」が見つかる）。
    /// 3 文字以上の語は FTS5 (trigram)、それより短い語は LIKE で探す。
    /// 並びは常に新しい順（⌘1 が直前のコピーになるように）。
    /// filter: all | text | url | color | image | pinned | cat:<id>
    pub fn list(&self, query: &str, filter: &str, offset: u32, limit: u32) -> rusqlite::Result<Vec<ClipSummary>> {
        let mut where_ = vec!["1 = 1".to_string()];
        let mut args: Vec<String> = Vec::new();

        match filter {
            "text" | "url" | "color" | "image" => {
                where_.push("kind = ?".into());
                args.push(filter.into());
            }
            "pinned" => where_.push("pinned = 1".into()),
            f => {
                if let Some(id) = f.strip_prefix("cat:").and_then(|id| id.parse::<i64>().ok()) {
                    where_.push("category_id = ?".into());
                    args.push(id.to_string());
                }
            }
        }

        let mut fts_terms = Vec::new();
        for token in query.split_whitespace() {
            let variants = reading::query_variants(token);
            if variants.iter().all(|v| v.chars().count() >= 3) {
                let phrases: Vec<String> = variants.iter().map(|v| format!("\"{}\"", v.replace('"', "\"\""))).collect();
                fts_terms.push(format!("({})", phrases.join(" OR ")));
            } else {
                let mut any = Vec::new();
                for v in &variants {
                    let escaped = v.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");
                    for col in ["text", "reading", "ocr"] {
                        any.push(format!("{col} LIKE ? ESCAPE '\\'"));
                        args.push(format!("%{escaped}%"));
                    }
                }
                where_.push(format!("({})", any.join(" OR ")));
            }
        }
        if !fts_terms.is_empty() {
            where_.push("id IN (SELECT rowid FROM clips_fts WHERE clips_fts MATCH ?)".into());
            args.push(fts_terms.join(" AND "));
        }

        let sql = format!(
            "SELECT id, kind, substr(text, 1, {PREVIEW_CHARS}), length(text), thumb_path, width, height,
                    source_name, pinned, used_at,
                    -- 行数（末尾の改行は数えない）
                    length(rtrim(text, char(10))) - length(replace(rtrim(text, char(10)), char(10), '')) + 1,
                    source_id, category_id, created_at
             FROM clips WHERE {} ORDER BY used_at DESC, id DESC LIMIT {limit} OFFSET {offset}",
            where_.join(" AND ")
        );
        let mut stmt = self.conn.prepare_cached(&sql)?;
        let rows = stmt.query_map(params_from_iter(args.iter()), |r| {
            let preview: Option<String> = r.get(2)?;
            Ok(ClipSummary {
                id: r.get(0)?,
                kind: r.get(1)?,
                preview: preview.map(|p| collapse_whitespace(&p)).unwrap_or_default(),
                char_count: r.get::<_, Option<i64>>(3)?.unwrap_or(0),
                line_count: r.get::<_, Option<i64>>(10)?.unwrap_or(1),
                thumb_path: r.get(4)?,
                width: r.get(5)?,
                height: r.get(6)?,
                source_id: r.get(11)?,
                source_name: r.get(7)?,
                icon_path: None,
                pinned: r.get::<_, i64>(8)? != 0,
                category_id: r.get(12)?,
                created_at: r.get(13)?,
                used_at: r.get(9)?,
            })
        })?;
        rows.collect()
    }

    pub fn first_is_image(&self) -> rusqlite::Result<bool> {
        self.conn.query_row(
            "SELECT kind='image' FROM clips ORDER BY used_at DESC, id DESC LIMIT 1",
            [],
            |r| r.get(0),
        ).optional().map(|v| v.unwrap_or(false))
    }

    pub fn get(&self, id: i64) -> rusqlite::Result<Option<ClipDetail>> {
        self.conn
            .query_row(
                "SELECT id, kind, text, image_path, thumb_path, width, height, source_id, source_name,
                        pinned, created_at, used_at, use_count, category_id, nullif(ocr, '')
                 FROM clips WHERE id = ?1",
                [id],
                detail_from_row,
            )
            .optional()
    }

    pub fn mark_used(&self, id: i64, now: i64) -> rusqlite::Result<()> {
        self.conn.execute(
            "UPDATE clips SET used_at = ?1, use_count = use_count + 1 WHERE id = ?2",
            params![now, id],
        )?;
        Ok(())
    }

    pub fn toggle_pin(&self, id: i64) -> rusqlite::Result<()> {
        self.conn.execute("UPDATE clips SET pinned = 1 - pinned WHERE id = ?1", [id])?;
        Ok(())
    }

    pub fn delete(&self, id: i64) -> rusqlite::Result<Leftovers> {
        self.delete_where("id = ?1", params![id])
    }

    /// 履歴を消す。include_kept が false なら、ピン留めとカテゴリに入れたものは残す
    pub fn clear(&self, include_kept: bool) -> rusqlite::Result<Leftovers> {
        if include_kept {
            self.delete_where("1 = 1", params![])
        } else {
            self.delete_where(UNKEPT, params![])
        }
    }

    /// 件数上限と保存期間を超えた履歴を消す（ピン留め・カテゴリに入れたものは残す）
    pub fn prune(&self, max_items: u32, retention_days: u32, now: i64) -> rusqlite::Result<Leftovers> {
        let mut left = self.delete_where(
            &format!("{UNKEPT} AND id NOT IN (SELECT id FROM clips WHERE {UNKEPT} ORDER BY used_at DESC LIMIT ?1)"),
            params![max_items],
        )?;
        if retention_days > 0 {
            let cutoff = now - i64::from(retention_days) * 86_400_000;
            left.extend(self.delete_where(&format!("{UNKEPT} AND used_at < ?1"), params![cutoff])?);
        }
        Ok(left)
    }

    // ---- カテゴリ ----

    pub fn categories(&self) -> rusqlite::Result<Vec<Category>> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT c.id, c.name, c.color, (SELECT count(*) FROM clips WHERE category_id = c.id)
             FROM categories c ORDER BY c.position, c.id",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(Category { id: r.get(0)?, name: r.get(1)?, color: r.get(2)?, count: r.get(3)? })
        })?;
        rows.collect()
    }

    pub fn create_category(&self, name: &str, color: &str, now: i64) -> rusqlite::Result<i64> {
        self.conn.execute(
            "INSERT INTO categories (name, color, position, created_at)
             VALUES (?1, ?2, (SELECT coalesce(max(position), 0) + 1 FROM categories), ?3)",
            params![name, color, now],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn update_category(&self, id: i64, name: &str, color: &str) -> rusqlite::Result<()> {
        self.conn
            .execute("UPDATE categories SET name = ?1, color = ?2 WHERE id = ?3", params![name, color, id])?;
        Ok(())
    }

    /// カテゴリを消す（中の項目は消さず、カテゴリから外すだけ）
    pub fn delete_category(&self, id: i64) -> rusqlite::Result<()> {
        self.conn.execute("UPDATE clips SET category_id = NULL WHERE category_id = ?1", [id])?;
        self.conn.execute("DELETE FROM categories WHERE id = ?1", [id])?;
        Ok(())
    }

    /// 並び順を ids の順にする
    pub fn reorder_categories(&self, ids: &[i64]) -> rusqlite::Result<()> {
        for (i, id) in ids.iter().enumerate() {
            self.conn
                .execute("UPDATE categories SET position = ?1 WHERE id = ?2", params![i as i64, id])?;
        }
        Ok(())
    }

    pub fn set_category(&self, clip_id: i64, category_id: Option<i64>) -> rusqlite::Result<()> {
        self.conn
            .execute("UPDATE clips SET category_id = ?1 WHERE id = ?2", params![category_id, clip_id])?;
        Ok(())
    }

    // ---- 読み・画像の文字（あとから埋める） ----

    /// 読みをまだ作っていないテキスト（以前の版で保存したもの）
    pub fn missing_readings(&self, limit: u32) -> rusqlite::Result<Vec<(i64, String)>> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT id, text FROM clips WHERE reading IS NULL AND text IS NOT NULL ORDER BY used_at DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map([limit], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect()
    }

    pub fn set_reading(&self, id: i64, reading: &str) -> rusqlite::Result<()> {
        self.conn.execute("UPDATE clips SET reading = ?1 WHERE id = ?2", params![reading, id])?;
        Ok(())
    }

    /// 文字をまだ読み取っていない画像（新しい順）
    pub fn missing_ocr(&self, limit: u32) -> rusqlite::Result<Vec<(i64, String)>> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT id, image_path FROM clips
             WHERE kind = 'image' AND ocr IS NULL AND image_path IS NOT NULL ORDER BY used_at DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map([limit], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect()
    }

    /// 読み取った文字（無ければ空文字。もう一度読み取らないための印になる）と、その読み
    pub fn set_ocr(&self, id: i64, text: &str, reading: &str) -> rusqlite::Result<()> {
        self.conn
            .execute("UPDATE clips SET ocr = ?1, reading = ?2 WHERE id = ?3", params![text, reading, id])?;
        Ok(())
    }

    /// 最近のコピー元アプリ（除外設定の候補）
    pub fn recent_sources(&self) -> rusqlite::Result<Vec<(String, String)>> {
        let mut stmt = self.conn.prepare(
            "SELECT source_id, source_name FROM clips
             WHERE source_id IS NOT NULL AND source_id != ''
             GROUP BY source_id ORDER BY max(used_at) DESC LIMIT 12",
        )?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get::<_, Option<String>>(1)?.unwrap_or_default())))?;
        rows.collect()
    }

    pub fn count(&self) -> rusqlite::Result<i64> {
        self.conn.query_row("SELECT count(*) FROM clips", [], |r| r.get(0))
    }

    fn delete_where(&self, cond: &str, args: impl rusqlite::Params + Clone) -> rusqlite::Result<Leftovers> {
        let mut leftovers = Vec::new();
        {
            let mut stmt = self
                .conn
                .prepare(&format!("SELECT image_path, thumb_path FROM clips WHERE {cond}"))?;
            let rows = stmt.query_map(args.clone(), |r| {
                Ok((r.get::<_, Option<String>>(0)?, r.get::<_, Option<String>>(1)?))
            })?;
            for row in rows {
                let (a, b) = row?;
                leftovers.extend(a);
                leftovers.extend(b);
            }
        }
        self.conn.execute(&format!("DELETE FROM clips WHERE {cond}"), args)?;
        Ok(leftovers)
    }
}

/// ピン留めもカテゴリも無い（件数上限・保存期間で消してよい）履歴
const UNKEPT: &str = "pinned = 0 AND category_id IS NULL";

/// 版ごとの変更。PRAGMA user_version に適用済みの版を記録する。
fn migrate(conn: &Connection) -> rusqlite::Result<()> {
    let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if version < 1 {
        // 読み・画像の文字・カテゴリを追加し、検索の索引を 3 列で作り直す
        conn.execute_batch(
            r#"
            BEGIN;
            CREATE TABLE IF NOT EXISTS categories (
              id         INTEGER PRIMARY KEY,
              name       TEXT    NOT NULL,
              color      TEXT    NOT NULL,
              position   INTEGER NOT NULL DEFAULT 0,
              created_at INTEGER NOT NULL
            );
            ALTER TABLE clips ADD COLUMN reading TEXT;     -- NULL = まだ作っていない / '' = 不要
            ALTER TABLE clips ADD COLUMN ocr TEXT;         -- NULL = まだ読み取っていない / '' = 文字なし
            ALTER TABLE clips ADD COLUMN category_id INTEGER REFERENCES categories (id) ON DELETE SET NULL;
            CREATE INDEX IF NOT EXISTS clips_category ON clips (category_id, used_at DESC);

            DROP TRIGGER IF EXISTS clips_ai;
            DROP TRIGGER IF EXISTS clips_ad;
            DROP TABLE IF EXISTS clips_fts;
            CREATE VIRTUAL TABLE clips_fts USING fts5(
              text, reading, ocr, content = 'clips', content_rowid = 'id', tokenize = 'trigram'
            );
            CREATE TRIGGER clips_ai AFTER INSERT ON clips BEGIN
              INSERT INTO clips_fts (rowid, text, reading, ocr) VALUES (new.id, new.text, new.reading, new.ocr);
            END;
            CREATE TRIGGER clips_ad AFTER DELETE ON clips BEGIN
              INSERT INTO clips_fts (clips_fts, rowid, text, reading, ocr)
                VALUES ('delete', old.id, old.text, old.reading, old.ocr);
            END;
            CREATE TRIGGER clips_au AFTER UPDATE OF text, reading, ocr ON clips BEGIN
              INSERT INTO clips_fts (clips_fts, rowid, text, reading, ocr)
                VALUES ('delete', old.id, old.text, old.reading, old.ocr);
              INSERT INTO clips_fts (rowid, text, reading, ocr) VALUES (new.id, new.text, new.reading, new.ocr);
            END;
            INSERT INTO clips_fts (clips_fts) VALUES ('rebuild');
            PRAGMA user_version = 1;
            COMMIT;
            "#,
        )?;
    }
    Ok(())
}

fn detail_from_row(r: &Row) -> rusqlite::Result<ClipDetail> {
    Ok(ClipDetail {
        id: r.get(0)?,
        kind: r.get(1)?,
        text: r.get(2)?,
        image_path: r.get(3)?,
        thumb_path: r.get(4)?,
        width: r.get(5)?,
        height: r.get(6)?,
        source_id: r.get(7)?,
        source_name: r.get(8)?,
        icon_path: None,
        pinned: r.get::<_, i64>(9)? != 0,
        category_id: r.get(13)?,
        ocr: r.get(14)?,
        created_at: r.get(10)?,
        used_at: r.get(11)?,
        use_count: r.get(12)?,
    })
}

fn collapse_whitespace(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clip<'a>(text: &'a str, hash: &'a str) -> NewClip<'a> {
        NewClip {
            kind: "text",
            text: Some(text),
            hash,
            image_path: None,
            thumb_path: None,
            width: None,
            height: None,
            source_id: Some("com.example"),
            source_name: Some("Example"),
            reading: None,
        }
    }

    #[test]
    fn search_japanese_and_short_terms() {
        let db = Db::open(Path::new(":memory:")).unwrap();
        assert!(db.upsert(&clip("会議の議事録をまとめる", "a"), 1).unwrap());
        assert!(db.upsert(&clip("Hello World", "b"), 2).unwrap());
        assert!(!db.upsert(&clip("Hello World", "b"), 3).unwrap());

        assert_eq!(db.list("議事録", "all", 0, 10).unwrap().len(), 1);
        assert_eq!(db.list("会議", "all", 0, 10).unwrap().len(), 1); // 2 文字 → LIKE
        assert_eq!(db.list("hello wor", "all", 0, 10).unwrap().len(), 1);
        assert_eq!(db.list("nothing", "all", 0, 10).unwrap().len(), 0);
        assert_eq!(db.list("", "all", 0, 10).unwrap()[0].preview, "Hello World");
    }

    #[test]
    fn counts_lines_ignoring_trailing_newline() {
        let db = Db::open(Path::new(":memory:")).unwrap();
        db.upsert(&clip("一行目\n二行目\n三行目\n", "x"), 1).unwrap();
        db.upsert(&clip("one line", "y"), 0).unwrap();
        let rows = db.list("", "all", 0, 10).unwrap();
        assert_eq!(rows[0].line_count, 3);
        assert_eq!(rows[0].preview, "一行目 二行目 三行目");
        assert_eq!(rows[1].line_count, 1);
    }

    #[test]
    fn search_by_reading_and_ocr() {
        let db = Db::open(Path::new(":memory:")).unwrap();
        let mut c = clip("議事録を共有します", "r");
        c.reading = Some("ぎじろくをきょうゆうします");
        db.upsert(&c, 1).unwrap();
        db.upsert(&clip("コーヒー豆", "k"), 2).unwrap();
        db.set_reading(db.id_of("k").unwrap().unwrap(), "こーひーまめ").unwrap();
        db.upsert(&NewClip { kind: "image", text: None, image_path: Some("/x.png"), ..clip("", "i") }, 3).unwrap();
        let image = db.id_of("i").unwrap().unwrap();
        assert_eq!(db.missing_ocr(10).unwrap().len(), 1);
        db.set_ocr(image, "請求書 2026年12月", "せいきゅうしょ 2026ねん12がつ").unwrap();
        assert!(db.missing_ocr(10).unwrap().is_empty());

        let ids = |q: &str| db.list(q, "all", 0, 10).unwrap().into_iter().map(|c| c.kind).collect::<Vec<_>>();
        assert_eq!(ids("ぎじろく").len(), 1); // ひらがな → 漢字
        assert_eq!(ids("ギジロク").len(), 1); // カタカナ → ひらがなの読み
        assert_eq!(ids("こーひー").len(), 1); // ひらがな → カタカナ
        assert_eq!(ids("ひー").len(), 1); // 2 文字（LIKE）
        assert_eq!(ids("請求書"), vec!["image"]); // 画像の中の文字
        assert_eq!(ids("せいきゅう"), vec!["image"]);
        assert_eq!(db.get(image).unwrap().unwrap().ocr.as_deref(), Some("請求書 2026年12月"));
    }

    #[test]
    fn categories_keep_items_and_filter() {
        let db = Db::open(Path::new(":memory:")).unwrap();
        for i in 0..4 {
            db.upsert(&clip(&format!("item {i}"), &format!("h{i}")), i).unwrap();
        }
        let work = db.create_category("仕事", "blue", 0).unwrap();
        let oldest = db.id_of("h0").unwrap().unwrap();
        db.set_category(oldest, Some(work)).unwrap();
        assert_eq!(db.list("", &format!("cat:{work}"), 0, 10).unwrap().len(), 1);
        assert_eq!(db.categories().unwrap()[0].count, 1);

        // カテゴリに入れたものは件数上限でも消えない
        db.prune(1, 0, 10).unwrap();
        assert_eq!(db.count().unwrap(), 2);
        assert!(db.get(oldest).unwrap().is_some());

        // カテゴリを消しても項目は残る
        db.delete_category(work).unwrap();
        assert_eq!(db.get(oldest).unwrap().unwrap().category_id, None);
        assert!(db.categories().unwrap().is_empty());
    }

    #[test]
    fn migrates_old_database() {
        let dir = std::env::temp_dir().join(format!("hikae-migrate-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("old.sqlite3");
        let _ = std::fs::remove_file(&path);
        {
            // 以前の版の形（読み・OCR・カテゴリなし）
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(
                "CREATE TABLE clips (id INTEGER PRIMARY KEY, kind TEXT NOT NULL, text TEXT, hash TEXT NOT NULL UNIQUE,
                   image_path TEXT, thumb_path TEXT, width INTEGER, height INTEGER, source_id TEXT, source_name TEXT,
                   pinned INTEGER NOT NULL DEFAULT 0, created_at INTEGER NOT NULL, used_at INTEGER NOT NULL,
                   use_count INTEGER NOT NULL DEFAULT 0);
                 CREATE VIRTUAL TABLE clips_fts USING fts5(text, content = 'clips', content_rowid = 'id', tokenize = 'trigram');
                 CREATE TRIGGER clips_ai AFTER INSERT ON clips BEGIN INSERT INTO clips_fts (rowid, text) VALUES (new.id, new.text); END;
                 INSERT INTO clips (kind, text, hash, created_at, used_at) VALUES ('text', '東京で会議', 'a', 1, 1);",
            )
            .unwrap();
        }
        let db = Db::open(&path).unwrap();
        assert_eq!(db.list("東京で", "all", 0, 10).unwrap().len(), 1);
        let missing = db.missing_readings(10).unwrap();
        assert_eq!(missing.len(), 1);
        db.set_reading(missing[0].0, "とうきょうでかいぎ").unwrap();
        assert_eq!(db.list("かいぎ", "all", 0, 10).unwrap().len(), 1);
        drop(db);
        // 2 回目は何もしない
        assert!(Db::open(&path).is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn prune_keeps_pinned() {
        let db = Db::open(Path::new(":memory:")).unwrap();
        for i in 0..5 {
            db.upsert(&clip(&format!("item {i}"), &format!("h{i}")), i).unwrap();
        }
        let first = db.list("item 0", "all", 0, 1).unwrap()[0].id;
        db.toggle_pin(first).unwrap();
        db.prune(2, 0, 10).unwrap();
        assert_eq!(db.count().unwrap(), 3);
        assert!(db.list("", "pinned", 0, 10).unwrap().len() == 1);
    }
}

/// 実際の履歴（のコピー）で版の移行を確かめる:
/// HIKAE_DB_COPY=/tmp/copy.sqlite3 cargo test migrates_real_copy -- --ignored --nocapture
#[cfg(test)]
mod real_copy {
    use super::*;

    #[test]
    #[ignore = "needs HIKAE_DB_COPY"]
    fn migrates_real_copy() {
        let path = std::env::var("HIKAE_DB_COPY").unwrap();
        let db = Db::open(Path::new(&path)).unwrap();
        let before = db.count().unwrap();
        let missing = db.missing_readings(10_000).unwrap();
        for (id, text) in &missing {
            db.set_reading(*id, &reading::reading(text).unwrap_or_default()).unwrap();
        }
        println!(
            "clips={before} readings_filled={} ocr_pending={} after_count={}",
            missing.len(),
            db.missing_ocr(100).unwrap().len(),
            db.count().unwrap()
        );
        assert_eq!(before, db.count().unwrap());
        assert!(db.missing_readings(10).unwrap().is_empty());
        // 検索が壊れていないこと（件数だけ見る）
        assert_eq!(db.list("", "all", 0, 100).unwrap().len() as i64, before);
    }
}
