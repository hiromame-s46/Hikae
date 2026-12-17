//! あとから埋める検索用の情報（ひとつの低優先度スレッドで順に処理する）。
//!  - 以前の版で保存したテキストの読み（ひらがな）
//!  - 画像の中の文字（OCR）。新しい画像をコピーしたときに起こされる
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

use crate::state::AppState;
use crate::{ocr, reading};

/// 仕事があることを伝える
pub struct Kick(Mutex<Sender<()>>);

impl Kick {
    pub fn kick(&self) {
        let _ = self.0.lock().unwrap().send(());
    }
}

pub fn spawn(app: &AppHandle) -> Kick {
    let (tx, rx) = channel();
    let handle = app.clone();
    let _ = std::thread::Builder::new()
        .name("hikae-background".into())
        .spawn(move || run(handle, rx));
    // 起動直後は他の処理を優先し、少し待ってから始める
    let _ = tx.send(());
    Kick(Mutex::new(tx))
}

fn run(app: AppHandle, rx: Receiver<()>) {
    std::thread::sleep(Duration::from_secs(3));
    backfill_readings(&app);
    loop {
        drain_ocr(&app);
        // 次に起こされるまで待つ（定期的に起きて仕事を探すことはしない）
        match rx.recv_timeout(Duration::from_secs(3600)) {
            Ok(()) => while rx.try_recv().is_ok() {},
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

/// 以前の版で保存したテキストにも読みを付ける（一度だけ。数千件でも数秒）
fn backfill_readings(app: &AppHandle) {
    let state = app.state::<AppState>();
    let mut done = 0;
    loop {
        let batch = match state.db.lock().unwrap().missing_readings(200) {
            Ok(b) if !b.is_empty() => b,
            _ => break,
        };
        // 読みを作る間は DB を握らない（パネルの検索を待たせない）
        let readings: Vec<(i64, String)> =
            batch.into_iter().map(|(id, text)| (id, reading::reading(&text).unwrap_or_default())).collect();
        let db = state.db.lock().unwrap();
        for (id, r) in &readings {
            let _ = db.set_reading(*id, r);
        }
        done += readings.len();
    }
    if done > 0 {
        log::info!("backfilled readings for {done} clips");
    }
}

/// まだ読み取っていない画像の文字を読み取る（新しいものから）
fn drain_ocr(app: &AppHandle) {
    let state = app.state::<AppState>();
    loop {
        if !state.settings.read().unwrap().ocr {
            return;
        }
        let batch = match state.db.lock().unwrap().missing_ocr(4) {
            Ok(b) if !b.is_empty() => b,
            _ => return,
        };
        for (id, path) in batch {
            let text = match ocr::recognize_in_helper(std::path::Path::new(&path)) {
                Ok(t) => t,
                Err(e) => {
                    // 読めない画像は空として記録し、何度も試さない
                    log::warn!("ocr failed for clip {id}: {e}");
                    String::new()
                }
            };
            let r = reading::reading(&text).unwrap_or_default();
            log::info!("ocr clip {id}: {} chars", text.chars().count());
            let _ = state.db.lock().unwrap().set_ocr(id, &text, &r);
            if !text.is_empty() {
                let _ = app.emit("clip-updated", id);
            }
        }
    }
}
