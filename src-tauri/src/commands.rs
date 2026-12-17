//! UI から呼ばれるコマンド。
use clipboard_rs::common::RustImage;
use clipboard_rs::{Clipboard, ClipboardContext, RustImageData};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

use crate::background::Kick;
use crate::batch::{self, Selection, Separator};
use crate::db::{Category, ClipDetail, ClipSummary};
use crate::settings::{AppRef, Settings};
use crate::state::{clipboard_revision, now_ms, remove_files, AppState, WriteKind};
use crate::window::{self, TrayHandles};
use crate::{paste, quick};
use std::sync::atomic::Ordering;

type CmdResult<T> = Result<T, String>;

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

#[tauri::command]
pub fn list_clips(state: State<AppState>, query: String, filter: String, offset: u32, limit: u32) -> CmdResult<Vec<ClipSummary>> {
    let mut rows = state.db.lock().unwrap().list(&query, &filter, offset, limit.min(500)).map_err(err)?;
    for r in &mut rows {
        r.icon_path = state.icon_path(r.source_id.as_deref());
    }
    Ok(rows)
}

#[tauri::command]
pub fn get_clip(state: State<AppState>, id: i64) -> CmdResult<Option<ClipDetail>> {
    let mut clip = state.db.lock().unwrap().get(id).map_err(err)?;
    if let Some(c) = &mut clip {
        c.icon_path = state.icon_path(c.source_id.as_deref());
    }
    Ok(clip)
}

fn current(state: &AppState, session: u64) -> bool {
    session != 0 && state.panel_session.load(Ordering::Acquire) == session
}

/// クリップボードに入れたあと、パネルを閉じて直前のアプリへ貼り付ける。
/// mode: "paste" = 貼り付け / "copy" = クリップボードに入れるだけ
fn deliver(app: &AppHandle, state: &AppState, session: u64, mode: &str, revision: u64) {
    if !current(state, session) {
        return;
    }
    let target = state.paste_target.load(Ordering::Acquire);
    let _ = app.emit("clips-changed", ());
    window::hide_panel(app, true);
    let auto = state.settings.read().unwrap().auto_paste;
    if mode != "paste" || !auto {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        // パネルが閉じ、直前のアプリ（またはようこそ画面）にキー入力が戻るのを待ってから、メインスレッドで貼り付ける
        std::thread::sleep(std::time::Duration::from_millis(60));
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            let state = handle.state::<AppState>();
            // 明示的に閉じた直後だけ有効。貼り付け先やコピー内容が変わったら送らない。
            if !current(&state, session + 1) || target == 0 || quick::foreground() != target
                || clipboard_revision() != revision || !quick::passthrough(&handle)
            {
                let _ = handle.emit("pasted", "none");
                return;
            }
            let method = paste::paste_now();
            let _ = handle.emit("pasted", method);
            if method == "none" {
                // 貼り付けられなかった理由が分かるよう、起動中に一度だけ macOS の許可ダイアログを出す
                if !state.trust_prompted.swap(true, Ordering::Relaxed) {
                    log::warn!("auto paste skipped: not permitted");
                    paste::request_trust();
                }
            }
        });
    });
}

/// 履歴の項目をそのまま使う
#[tauri::command]
pub fn use_clip(app: AppHandle, state: State<AppState>, selection: Selection, mode: String, session: u64) -> CmdResult<()> {
    if !current(&state, session) {
        return Ok(());
    }
    let clip = state.db.lock().unwrap().get(selection.id).map_err(err)?
        .filter(|c| c.created_at == selection.created_at)
        .ok_or("履歴が変わりました。選び直してください")?;
    let ctx = ClipboardContext::new().map_err(err)?;
    let payload = match (clip.kind.as_str(), clip.text, clip.image_path) {
        ("image", _, Some(path)) => batch::Payload::Image(RustImageData::from_path(&path).map_err(|_| "画像を読み込めません")?),
        (_, Some(text), _) => batch::Payload::Text(text),
        _ => return Err("内容がありません".into()),
    };
    let revision = state.write_clipboard(WriteKind::Reuse, || payload.write(&ctx))?;
    state.db.lock().unwrap().mark_used(selection.id, now_ms()).map_err(err)?;
    deliver(&app, &state, session, &mode, revision);
    Ok(())
}

/// 画像合成や長文の組み立てをメインスレッドの外で済ませる。準備中に閉じたら書き込まない。
#[tauri::command]
pub async fn use_clips(
    app: AppHandle,
    selection: Vec<Selection>,
    separator: Separator,
    horizontal: bool,
    mode: String,
    session: u64,
) -> CmdResult<()> {
    let state = app.state::<AppState>();
    if !current(&state, session) {
        return Ok(());
    }
    let worker = app.clone();
    let payload = tauri::async_runtime::spawn_blocking(move || {
        let state = worker.state::<AppState>();
        let parts = batch::resolve(&state.db.lock().unwrap(), &selection)?;
        batch::combine(parts, separator, horizontal)
    }).await.map_err(err)??;
    if !current(&state, session)
        || !app.get_webview_window(window::PANEL).is_some_and(|w| w.is_visible().unwrap_or(false))
    {
        return Ok(());
    }
    let ctx = ClipboardContext::new().map_err(err)?;
    let revision = state.write_clipboard(WriteKind::Reuse, || payload.write(&ctx))?;
    deliver(&app, &state, session, &mode, revision);
    Ok(())
}

/// 編集・変換したテキストを使う（新しい履歴として「Hikae」から記録される）
#[tauri::command]
pub fn paste_text(app: AppHandle, state: State<AppState>, text: String, mode: String, session: u64) -> CmdResult<()> {
    if !current(&state, session) {
        return Ok(());
    }
    if text.is_empty() {
        return Err("内容がありません".into());
    }
    let ctx = ClipboardContext::new().map_err(err)?;
    let revision = state.write_clipboard(WriteKind::New, || ctx.set_text(text).map_err(err))?;
    deliver(&app, &state, session, &mode, revision);
    Ok(())
}

/// http(s) の URL だけを既定のブラウザで開く
#[tauri::command]
pub fn open_url(app: AppHandle, url: String) -> CmdResult<()> {
    let ok = (url.starts_with("https://") || url.starts_with("http://"))
        && !url.chars().any(|c| c.is_whitespace() || c.is_control() || c == '"');
    if !ok {
        return Err("開けない URL です".into());
    }
    #[cfg(target_os = "macos")]
    if !paste::open_url(&url) {
        return Err("開けませんでした".into());
    }
    #[cfg(windows)]
    std::process::Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", &url])
        .spawn()
        .map_err(err)?;
    #[cfg(not(any(target_os = "macos", windows)))]
    std::process::Command::new("xdg-open").arg(&url).spawn().map_err(err)?;
    window::hide_panel(&app, false);
    Ok(())
}

#[tauri::command]
pub fn toggle_pin(app: AppHandle, state: State<AppState>, id: i64) -> CmdResult<()> {
    state.db.lock().unwrap().toggle_pin(id).map_err(err)?;
    let _ = app.emit("clips-changed", ());
    Ok(())
}

#[tauri::command]
pub fn delete_clip(app: AppHandle, state: State<AppState>, id: i64) -> CmdResult<()> {
    let files = state.db.lock().unwrap().delete(id).map_err(err)?;
    remove_files(files);
    let _ = app.emit("clips-changed", ());
    Ok(())
}

#[tauri::command]
pub fn clear_history(app: AppHandle, state: State<AppState>, include_pinned: bool) -> CmdResult<()> {
    let files = state.db.lock().unwrap().clear(include_pinned).map_err(err)?;
    remove_files(files);
    let _ = app.emit("clips-changed", ());
    let _ = app.emit("categories-changed", ());
    Ok(())
}

// ---- カテゴリ ----

const CATEGORY_COLORS: &[&str] = &["red", "orange", "yellow", "green", "blue", "purple", "gray"];

fn check_category(name: &str, color: &str) -> CmdResult<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("名前を入れてください".into());
    }
    if name.chars().count() > 24 {
        return Err("名前は 24 文字までです".into());
    }
    if !CATEGORY_COLORS.contains(&color) {
        return Err("色が正しくありません".into());
    }
    Ok(name.to_string())
}

fn categories_changed(app: &AppHandle) {
    let _ = app.emit("categories-changed", ());
    let _ = app.emit("clips-changed", ());
}

#[tauri::command]
pub fn list_categories(state: State<AppState>) -> CmdResult<Vec<Category>> {
    state.db.lock().unwrap().categories().map_err(err)
}

/// 作ったカテゴリの ID を返す。同じ名前があればそれを使う
#[tauri::command]
pub fn create_category(app: AppHandle, state: State<AppState>, name: String, color: String) -> CmdResult<i64> {
    let name = check_category(&name, &color)?;
    let db = state.db.lock().unwrap();
    if let Some(found) = db.categories().map_err(err)?.into_iter().find(|c| c.name == name) {
        return Ok(found.id);
    }
    let id = db.create_category(&name, &color, now_ms()).map_err(err)?;
    drop(db);
    categories_changed(&app);
    Ok(id)
}

#[tauri::command]
pub fn update_category(app: AppHandle, state: State<AppState>, id: i64, name: String, color: String) -> CmdResult<()> {
    let name = check_category(&name, &color)?;
    state.db.lock().unwrap().update_category(id, &name, &color).map_err(err)?;
    categories_changed(&app);
    Ok(())
}

/// カテゴリを消す（中の項目は履歴に残る）
#[tauri::command]
pub fn delete_category(app: AppHandle, state: State<AppState>, id: i64) -> CmdResult<()> {
    state.db.lock().unwrap().delete_category(id).map_err(err)?;
    state.prune();
    categories_changed(&app);
    Ok(())
}

#[tauri::command]
pub fn reorder_categories(app: AppHandle, state: State<AppState>, ids: Vec<i64>) -> CmdResult<()> {
    state.db.lock().unwrap().reorder_categories(&ids).map_err(err)?;
    categories_changed(&app);
    Ok(())
}

/// 項目をカテゴリに入れる（None で外す）
#[tauri::command]
pub fn set_clip_category(app: AppHandle, state: State<AppState>, id: i64, category_id: Option<i64>) -> CmdResult<()> {
    state.db.lock().unwrap().set_category(id, category_id).map_err(err)?;
    if category_id.is_none() {
        state.prune();
    }
    categories_changed(&app);
    Ok(())
}

#[tauri::command]
pub fn hide_panel(app: AppHandle) {
    window::hide_panel(&app, true);
}

#[tauri::command]
pub fn open_settings(app: AppHandle) {
    window::open_settings(&app);
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Environment {
    platform: &'static str,
    /// 他のアプリに貼り付けられる（下の access のどちらか）
    accessibility_granted: bool,
    access: paste::Access,
    launch_at_login: bool,
    /// 履歴を開くキーを登録できているか（他のアプリが使っていると登録できない）
    shortcut_registered: bool,
    hold_registered: bool,
    total_clips: i64,
    version: String,
}

#[tauri::command]
pub fn get_environment(app: AppHandle, state: State<AppState>) -> Environment {
    let access = paste::access();
    // 設定で許可を変更したあと、アプリの再起動を必要としない。
    let hold = state.settings.read().unwrap().hold_to_paste;
    if hold && access.post_events != quick::registered(&app) {
        quick::sync(&app);
    }
    Environment {
        platform: std::env::consts::OS,
        accessibility_granted: access.can_paste(),
        access,
        launch_at_login: app.autolaunch().is_enabled().unwrap_or(false),
        hold_registered: quick::registered(&app),
        shortcut_registered: {
            let shortcut = state.settings.read().unwrap().shortcut.clone();
            app.global_shortcut().is_registered(shortcut.as_str())
        },
        total_clips: state.db.lock().unwrap().count().unwrap_or(0),
        version: app.package_info().version.to_string(),
    }
}

#[tauri::command]
pub fn open_accessibility_settings() {
    paste::open_accessibility_settings();
}

/// 許可を求める（macOS のダイアログが出て、システム設定の一覧に Hikae が加わる）
#[tauri::command]
pub fn request_accessibility() -> paste::Access {
    paste::request_trust()
}

/// 一覧ではオンなのに効かないとき（アプリの更新後など）に、許可を消してから求め直す
#[tauri::command]
pub fn reset_accessibility(app: AppHandle) -> paste::Access {
    paste::reset_trust(&app.config().identifier)
}

/// はじめの案内を開く（step: "permission" などで途中のページから）
#[tauri::command]
pub fn open_welcome(app: AppHandle, step: Option<String>) {
    window::open_welcome(&app, step.as_deref());
}

/// はじめの案内を終える
#[tauri::command]
pub fn finish_onboarding(app: AppHandle, state: State<AppState>, launch_at_login: bool) -> CmdResult<()> {
    let al = app.autolaunch();
    let result = if launch_at_login { al.enable() } else { al.disable() };
    if let Err(e) = result {
        log::warn!("autostart: {e}");
    }
    let saved = state.update_settings(|s| s.onboarded = true);
    let _ = app.emit("settings-changed", &saved);
    if let Some(win) = app.get_webview_window(window::WELCOME) {
        let _ = win.close();
    }
    Ok(())
}

/// パネルの画面が読み込まれた（起動直後に出す予定なら、ここで出す）
#[tauri::command]
pub fn panel_ready(app: AppHandle, state: State<AppState>) {
    quick::sync(&app);
    if state.show_when_ready.swap(false, Ordering::Relaxed) {
        window::show_panel(&app);
    }
}

#[tauri::command]
pub fn watch_release(app: AppHandle, session: u64) {
    quick::watch(&app, session);
}

/// 案内の「見本をコピー」用。Hikae から記録されたものとして履歴に入る
#[tauri::command]
pub fn copy_text(state: State<AppState>, text: String) -> CmdResult<()> {
    let ctx = ClipboardContext::new().map_err(err)?;
    state.write_clipboard(WriteKind::New, || ctx.set_text(text).map_err(err)).map(|_| ())
}

#[tauri::command]
pub fn get_settings(state: State<AppState>) -> Settings {
    state.settings.read().unwrap().clone()
}

#[tauri::command]
pub fn update_settings(app: AppHandle, state: State<AppState>, settings: Settings) -> CmdResult<Settings> {
    let old = state.settings.read().unwrap().clone();
    if settings.hold_to_paste && !old.hold_to_paste && !paste::access().post_events {
        return Err("長押しを使うには、先にキー入力の送信を許可してください".into());
    }
    let new_key = settings.shortcut.parse::<Shortcut>().map_err(|_| "このショートカットは使えません")?;
    if quick::is_paste(&new_key) {
        return Err("通常の貼り付けキーです。長押しは「片手で選ぶ」で有効にできます".into());
    }
    if settings.hold_to_paste != old.hold_to_paste || (settings.hold_to_paste && !quick::registered(&app)) {
        let result = quick::configure(&app, settings.hold_to_paste);
        // 他のアプリが先に取得したときも、無関係の設定は変更できるようにする。
        if settings.hold_to_paste != old.hold_to_paste {
            result?;
        }
    }
    // CommandOrControl と Command のような同じキーの表記違いでは登録を壊さない。
    if old.shortcut.parse::<Shortcut>().ok() != Some(new_key) {
        let gs = app.global_shortcut();
        if gs.register(new_key).is_err() {
            quick::sync(&app);
            return Err("使用中のショートカットです。別のキーを選んでください".into());
        }
        if gs.is_registered(old.shortcut.as_str()) {
            let _ = gs.unregister(old.shortcut.as_str());
        }
    }
    let ocr_turned_on = settings.ocr && !old.ocr;
    let glass_changed = settings.glass != old.glass;
    let saved = state.update_settings(|s| *s = settings);
    if glass_changed {
        crate::window::apply_glass(&app, saved.glass);
    }
    state.prune();
    if ocr_turned_on {
        if let Some(kick) = app.try_state::<Kick>() {
            kick.kick();
        }
    }
    if let Some(tray) = app.try_state::<TrayHandles>() {
        let _ = tray.pause.set_checked(saved.paused);
    }
    let _ = app.emit("settings-changed", &saved);
    let _ = app.emit("clips-changed", ());
    Ok(saved)
}

/// パネルのすりガラスの形（一覧と吹き出しのカード）。画面側が配置を変えるたびに送る。
#[tauri::command]
pub fn set_glass_shape(window: tauri::WebviewWindow, state: State<AppState>, shape: Option<crate::glass::Shape>) {
    #[cfg(target_os = "macos")]
    {
        let shape = shape.filter(|_| state.settings.read().unwrap().glass);
        let w = window.clone();
        let _ = window.run_on_main_thread(move || crate::glass::set_shape(&w, shape));
    }
    #[cfg(not(target_os = "macos"))]
    let _ = (window, state, shape);
}

#[tauri::command]
pub fn set_launch_at_login(app: AppHandle, enabled: bool) -> CmdResult<bool> {
    let al = app.autolaunch();
    let result = if enabled { al.enable() } else { al.disable() };
    result.map_err(err)?;
    al.is_enabled().map_err(err)
}

#[tauri::command]
pub fn recent_sources(state: State<AppState>) -> CmdResult<Vec<AppRef>> {
    let rows = state.db.lock().unwrap().recent_sources().map_err(err)?;
    Ok(rows.into_iter().map(|(id, name)| AppRef { id, name }).collect())
}

/// 設定・案内でショートカットを入力中だけ、登録を一時的に外す。
#[tauri::command]
pub fn suspend_shortcut(app: AppHandle, state: State<AppState>, suspended: bool) -> CmdResult<()> {
    let shortcut = state.settings.read().unwrap().shortcut.clone();
    let gs = app.global_shortcut();
    state.quick.recording.store(suspended, Ordering::Release);
    quick::sync(&app);
    if suspended {
        if gs.is_registered(shortcut.as_str()) {
            gs.unregister(shortcut.as_str()).map_err(err)?;
        }
    } else {
        if !gs.is_registered(shortcut.as_str()) {
            gs.register(shortcut.as_str()).map_err(|_| "ショートカットを登録できません。別のキーを選んでください")?;
        }
        let _ = app.emit("settings-changed", ());
    }
    Ok(())
}

/// 開発時の診断用（配布版ではロガーが warn 以上しか出さないので表示されない）
#[tauri::command]
pub fn log_from_ui(message: String) {
    log::info!("ui: {message}");
}
