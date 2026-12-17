//! パネル（履歴一覧）・ようこそ / 設定ウィンドウ、メニューバー / タスクトレイ。
use serde::Serialize;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder, Wry};

use crate::state::AppState;

pub const PANEL: &str = "panel";
pub const SETTINGS: &str = "settings";
pub const WELCOME: &str = "welcome";

#[derive(Clone, Serialize)]
struct Shown {
    #[serde(flatten)]
    layout: crate::placement::Layout,
    quick: bool,
    session: u64,
}

pub fn show_panel(app: &AppHandle) {
    show(app, false);
}

/// macOS の画面座標とパネルの操作はすべてメインスレッドで行う。
pub fn show(app: &AppHandle, quick: bool) {
    show_with(app, quick, None);
}

/// chord: 呼び出しキーで開いたときの修飾キー。押したままなら同じキーで次の候補へ進む。
pub fn show_with(app: &AppHandle, quick: bool, chord: Option<u32>) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let Some(win) = handle.get_webview_window(PANEL) else { return };
        let state = handle.state::<AppState>();
        crate::quick::panel_visibility(&handle, true);
        let session = state.panel_session.fetch_add(1, std::sync::atomic::Ordering::AcqRel) + 1;
        state.paste_target.store(crate::quick::foreground(), std::sync::atomic::Ordering::Release);
        let layout = if let Some((x, y)) = debug_position() {
            let _ = win.set_position(tauri::LogicalPosition::new(x, y));
            crate::placement::Layout::default()
        } else {
            let image = state.db.lock().unwrap().first_is_image().unwrap_or(false);
            #[cfg(target_os = "macos")]
            let pos = crate::mac_panel::place(&win, image);
            #[cfg(not(target_os = "macos"))]
            let pos = place(&handle, &win, image);
            pos.unwrap_or_default()
        };
        log::info!("show panel {layout:?} quick={quick}");
        let _ = win.emit("panel-shown", Shown { layout, quick, session });
        #[cfg(target_os = "macos")]
        {
            let fade = state.settings.read().unwrap().glass && !quick;
            crate::mac_panel::show(&win, fade);
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = win.show();
            let _ = win.set_focus();
        }
        if let Some(mask) = chord {
            crate::quick::track_chord(&handle, session, mask);
        }
        if quick {
            crate::quick::watch(&handle, session);
        }
    });
}

#[cfg(not(target_os = "macos"))]
fn place(app: &AppHandle, win: &tauri::WebviewWindow, image: bool) -> Option<crate::placement::Layout> {
    let cursor = app.cursor_position().ok()?;
    let monitor = app.monitor_from_point(cursor.x, cursor.y).ok().flatten()
        .or_else(|| app.primary_monitor().ok().flatten())?;
    let area = monitor.work_area();
    let scale = monitor.scale_factor();
    let (x, y) = (area.position.x as f64, area.position.y as f64);
    let p = crate::placement::place(
        (cursor.x - x) / scale, (cursor.y - y) / scale,
        area.size.width as f64 / scale, area.size.height as f64 / scale, image,
    );
    let _ = win.set_position(tauri::PhysicalPosition::new(
        (x + p.x * scale).round() as i32, (y + p.y * scale).round() as i32,
    ));
    Some(p.layout)
}

/// 開発版の見た目の確認用: HIKAE_PANEL_AT="x,y"（論理座標）でパネルの左上を固定する
fn debug_position() -> Option<(f64, f64)> {
    if !cfg!(debug_assertions) {
        return None;
    }
    let v = std::env::var("HIKAE_PANEL_AT").ok()?;
    let (x, y) = v.split_once(',')?;
    Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
}

/// パネルを隠す。restore_focus のときは直前のアプリ（または Hikae の別ウィンドウ）に操作を戻す。
pub fn hide_panel(app: &AppHandle, restore_focus: bool) {
    crate::quick::panel_visibility(app, false);
    let Some(win) = app.get_webview_window(PANEL) else { return };
    #[cfg(target_os = "macos")]
    {
        let (w, app) = (win.clone(), app.clone());
        let _ = win.run_on_main_thread(move || {
            crate::mac_panel::hide(&w);
            // 通常はパネルを開いても Hikae はアクティブにならないので何もしない。
            // ようこそ / 設定ウィンドウの上で開いたときは、そのウィンドウへ戻す（練習欄に貼り付けるため）。
            if restore_focus && crate::mac_panel::app_is_active() {
                match own_window(&app) {
                    Some(other) => {
                        let _ = other.set_focus();
                    }
                    None => {
                        let _ = app.hide();
                    }
                }
            }
        });
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = win.hide();
        #[cfg(windows)]
        if restore_focus {
            use windows::Win32::Foundation::HWND;
            use windows::Win32::UI::WindowsAndMessaging::SetForegroundWindow;
            let raw = app.state::<AppState>().paste_target.load(std::sync::atomic::Ordering::Acquire);
            if raw != 0 {
                let _ = unsafe { SetForegroundWindow(HWND(raw as *mut core::ffi::c_void)) };
            }
        }
        #[cfg(not(windows))]
        let _ = restore_focus;
    }
}

#[cfg(target_os = "macos")]
fn own_window(app: &AppHandle) -> Option<tauri::WebviewWindow> {
    [WELCOME, SETTINGS]
        .iter()
        .filter_map(|l| app.get_webview_window(l))
        .find(|w| w.is_visible().unwrap_or(false))
}

pub fn toggle_panel(app: &AppHandle) {
    let visible = app
        .get_webview_window(PANEL)
        .and_then(|w| w.is_visible().ok())
        .unwrap_or(false);
    log::info!("toggle panel (visible={visible})");
    if visible {
        hide_panel(app, true);
    } else {
        show_panel(app);
    }
}

/// Finder / Spotlight / スタートメニューからアプリを開いたとき。
/// 常駐アプリは開いても何も起きないように見えがちなので、必ず目に見える反応を返す。
pub fn on_launch(app: &AppHandle) {
    let onboarded = app.state::<AppState>().settings.read().unwrap().onboarded;
    if onboarded {
        toggle_panel(app);
    } else {
        open_welcome(app, None);
    }
}

pub fn open_settings(app: &AppHandle) {
    open_window(app, SETTINGS, "Hikae の設定", (774.0, 676.0), None);
}

/// はじめの案内（キー・許可・試す）。step を指定するとそのページから（例: 許可を求めるとき "permission"）
pub fn open_welcome(app: &AppHandle, step: Option<&str>) {
    // ページ名は案内の中の決まった名前だけ（スクリプトに埋め込むため）
    let step = step.filter(|s| matches!(*s, "key" | "permission" | "try"));
    if let (Some(step), Some(win)) = (step, app.get_webview_window(WELCOME)) {
        let _ = win.emit_to(WELCOME, "welcome-step", step);
    }
    open_window(app, WELCOME, "Hikae へようこそ", (594.0, 658.0), step);
}

/// すりガラスの切り替え（設定から）。パネルは次に形が届いたときに出る
pub fn apply_glass(app: &AppHandle, on: bool) {
    #[cfg(target_os = "macos")]
    {
        let app2 = app.clone();
        let _ = app.run_on_main_thread(move || {
            for (label, win) in app2.webview_windows() {
                if label == PANEL {
                    if !on {
                        crate::glass::set_shape(&win, None);
                    }
                } else {
                    crate::glass::set_visible(&win, on);
                }
            }
        });
    }
    #[cfg(not(target_os = "macos"))]
    let _ = (app, on);
}

/// ウィンドウは開くたびに作り、閉じたら破棄する（常駐時のメモリを増やさない）
fn open_window(app: &AppHandle, label: &str, title: &str, (w, h): (f64, f64), step: Option<&str>) {
    log::info!("open window {label}");
    hide_panel(app, false);
    if let Some(win) = app.get_webview_window(label) {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
        return;
    }
    let step = step.map(|s| format!(" window.__HIKAE_STEP__ = '{s}';")).unwrap_or_default();
    // 最初の描画からすりガラスの見た目にする（設定を読み込むまで不透明、のちらつきを防ぐ）
    let glass = cfg!(target_os = "macos") && app.state::<AppState>().settings.read().unwrap().glass;
    let builder = WebviewWindowBuilder::new(app, label, WebviewUrl::App("index.html".into()))
        .initialization_script(format!("window.__HIKAE_VIEW__ = '{label}'; window.__HIKAE_GLASS__ = {glass};{step}"))
        .title(title)
        .inner_size(w, h)
        .min_inner_size(460.0, 480.0)
        .center()
        .focused(true);
    // macOS: 後ろにすりガラスを敷けるよう、ウィンドウと WebView の地を透明にしておく
    // （すりガラスをオフにしたときは、画面側が不透明な地を塗る）
    #[cfg(target_os = "macos")]
    let builder = builder.transparent(true);
    match builder.build() {
        // 常駐型（Dock なし）のアプリは、作っただけでは前面に来ないことがあるので明示的に前へ出す
        Ok(win) => {
            #[cfg(target_os = "macos")]
            {
                let w = win.clone();
                let _ = win.run_on_main_thread(move || crate::glass::install(&w, crate::glass::Kind::Window, glass));
            }
            let _ = win.set_focus();
        }
        Err(e) => log::error!("open {label}: {e}"),
    }
}

pub struct TrayHandles {
    pub pause: CheckMenuItem<Wry>,
}

pub fn create_tray(app: &AppHandle) -> tauri::Result<TrayHandles> {
    let paused = app.state::<AppState>().settings.read().unwrap().paused;
    let open = MenuItem::with_id(app, "open", "履歴を開く", true, None::<&str>)?;
    let pause = CheckMenuItem::with_id(app, "pause", "記録を一時停止", true, paused, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", "設定…", true, Some("CmdOrCtrl+,"))?;
    let welcome = MenuItem::with_id(app, "welcome", "はじめの案内…", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Hikae を終了", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &open,
            &PredefinedMenuItem::separator(app)?,
            &pause,
            &settings,
            &welcome,
            &PredefinedMenuItem::separator(app)?,
            &quit,
        ],
    )?;

    #[cfg(target_os = "macos")]
    let icon = tauri::image::Image::from_bytes(include_bytes!("../icons/tray-template@2x.png"))?;
    #[cfg(not(target_os = "macos"))]
    let icon = tauri::image::Image::from_bytes(include_bytes!("../icons/tray-light.png"))?;

    // macOS はテンプレート画像（メニューバーの明暗に合わせて OS が着色）
    TrayIconBuilder::with_id("main")
        .icon_templated(icon)
        .tooltip("Hikae")
        .menu(&menu)
        .show_menu_on_left_click(cfg!(target_os = "macos"))
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show_panel(app),
            "pause" => {
                let state = app.state::<AppState>();
                let s = state.update_settings(|s| s.paused = !s.paused);
                let _ = app.emit("settings-changed", &s);
            }
            "settings" => open_settings(app),
            "welcome" => open_welcome(app, None),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            // Windows: 左クリックでパネル、右クリックでメニュー
            #[cfg(not(target_os = "macos"))]
            if let tauri::tray::TrayIconEvent::Click {
                button: tauri::tray::MouseButton::Left,
                button_state: tauri::tray::MouseButtonState::Up,
                ..
            } = event
            {
                toggle_panel(tray.app_handle());
            }
            #[cfg(target_os = "macos")]
            let _ = (tray, event);
        })
        .build(app)?;

    Ok(TrayHandles { pause })
}
