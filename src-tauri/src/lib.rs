mod background;
mod batch;
mod capture;
mod classify;
mod commands;
mod db;
mod glass;
mod logger;
#[cfg(target_os = "macos")]
mod mac_panel;
mod ocr;
mod paste;
mod placement;
mod quick;
mod reading;
mod settings;
mod source_app;
mod state;
mod window;

use tauri::{Manager, WindowEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_global_shortcut::GlobalShortcutExt;

use state::AppState;

const AUTOSTART_ARG: &str = "--autostart";

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // 画像の文字を読み取るための補助プロセスとして起動された（ocr.rs）
    if let Some(code) = ocr::run_helper() {
        std::process::exit(code);
    }
    logger::init();
    tauri::Builder::default()
        // もう一度起動されたら（Finder / Spotlight / スタートメニューから）パネルを開閉する
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| window::on_launch(app)))
        // ログイン時の起動には目印を付け、黙って常駐させる（手で開いたときだけ画面を出す）
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![AUTOSTART_ARG])))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if quick::is_paste(shortcut) {
                        quick::handle(app, event.state());
                    } else {
                        quick::chord(app, shortcut, event.state());
                    }
                })
                .build(),
        )
        .setup(|app| {
            // Dock / タスクバーに出さない常駐アプリにする
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let data_dir = app.path().app_data_dir()?;
            app.manage(AppState::open(data_dir)?);

            #[cfg(target_os = "macos")]
            if let Some(panel) = app.get_webview_window(window::PANEL) {
                mac_panel::convert(&panel);
                glass::install(&panel, glass::Kind::Panel, true);
            }

            let tray = window::create_tray(app.handle())?;
            app.manage(tray);

            let shortcut = app.state::<AppState>().settings.read().unwrap().shortcut.clone();
            if shortcut.parse().is_ok_and(|s| quick::is_paste(&s)) {
                // 古い設定でも、通常の貼り付けキーがパネルの開閉キーにならないようにする
                let fallback = settings::Settings::default().shortcut;
                app.state::<AppState>().update_settings(|s| s.shortcut = fallback.clone());
                let _ = app.global_shortcut().register(fallback.as_str());
            } else if let Err(e) = app.global_shortcut().register(shortcut.as_str()) {
                log::error!("register shortcut {shortcut}: {e}");
            }

            // 読みの補完と画像の文字読み取り（低優先度・必要なときだけ動く）
            let kick = background::spawn(app.handle());
            app.manage(kick);
            capture::spawn_watcher(app.handle().clone());

            // 以前の版で登録した自動起動には目印が無いので、登録し直しておく
            let autolaunch = app.autolaunch();
            if autolaunch.is_enabled().unwrap_or(false) {
                let _ = autolaunch.enable();
            }

            // 手で開いたときは必ず何かを見せる（案内がまだなら案内、済んでいればパネル）
            let autostarted = std::env::args().any(|a| a == AUTOSTART_ARG);
            let onboarded = app.state::<AppState>().settings.read().unwrap().onboarded;
            log::info!("launched (autostart={autostarted}, onboarded={onboarded}, access={:?})", paste::access());
            if !onboarded {
                window::open_welcome(app.handle(), None);
            } else if !autostarted {
                app.state::<AppState>().show_when_ready.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            Ok(())
        })
        .on_window_event(|win, event| {
            // 記録中にウィンドウごと閉じた場合も、ショートカットを確実に戻す。
            if matches!(win.label(), window::SETTINGS | window::WELCOME) && matches!(event, WindowEvent::Destroyed) {
                let app = win.app_handle();
                let state = app.state::<AppState>();
                if state.quick.recording.load(std::sync::atomic::Ordering::Acquire) {
                    let _ = commands::suspend_shortcut(app.clone(), state, false);
                }
            }
            // パネルはフォーカスが外れたら閉じる
            if win.label() == window::PANEL {
                if let WindowEvent::Focused(focused) = event {
                    log::info!("panel focused={focused}");
                    if !focused {
                        let app = win.app_handle();
                        quick::panel_visibility(app, false);
                        let _ = win.hide();
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_clips,
            commands::get_clip,
            commands::use_clip,
            commands::use_clips,
            commands::paste_text,
            commands::open_url,
            commands::toggle_pin,
            commands::delete_clip,
            commands::clear_history,
            commands::list_categories,
            commands::create_category,
            commands::update_category,
            commands::delete_category,
            commands::reorder_categories,
            commands::set_clip_category,
            commands::hide_panel,
            commands::open_settings,
            commands::get_environment,
            commands::open_accessibility_settings,
            commands::request_accessibility,
            commands::reset_accessibility,
            commands::open_welcome,
            commands::finish_onboarding,
            commands::copy_text,
            commands::panel_ready,
            commands::watch_release,
            commands::get_settings,
            commands::update_settings,
            commands::set_launch_at_login,
            commands::recent_sources,
            commands::suspend_shortcut,
            commands::log_from_ui,
            commands::set_glass_shape,
        ])
        .build(tauri::generate_context!())
        .expect("error while building Hikae")
        .run(|app, event| match event {
            // 全ウィンドウを閉じても常駐を続ける
            tauri::RunEvent::ExitRequested { api, code, .. } if code.is_none() => api.prevent_exit(),
            // macOS: 起動中にもう一度開かれた（Finder でダブルクリック、Spotlight など）
            #[cfg(target_os = "macos")]
            tauri::RunEvent::Reopen { .. } => window::on_launch(app),
            _ => {
                let _ = app;
            }
        });
}
