//! ⌘V / Ctrl+V の長押し。通常の呼び出しキーとは独立した、利用者がオンにする機能。
//! OS には該当するショートカットだけを登録する。全キーボードのイベントは受け取らない。
//! パネル内は WebView に任せる（検索欄と編集欄の通常の貼り付けを妨げない）。
use crate::{paste, state::AppState, window};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

const KEY: &str = "CommandOrControl+KeyV";
const HOLD: Duration = Duration::from_millis(270);

#[derive(Clone, Copy, Debug, PartialEq)]
struct Press {
    id: u64,
    target: isize,
}

#[derive(Default)]
pub struct QuickPaste {
    // 入力中のショートカット、貼り付けキーの再送、パネルが開いている間は登録を外す。
    pub recording: AtomicBool,
    panel: AtomicBool,
    bypass: AtomicBool,
    generation: AtomicU64,
    pending: Mutex<Option<Press>>,
    watching: AtomicU64,
    /// 呼び出しキー（⇧⌘V など）で開き、その修飾キーをまだ離していないパネルのセッション。
    chord: AtomicU64,
    /// 呼び出しキーの押下中（OS の自動リピートで何行も進まないように）。
    chord_down: AtomicBool,
    /// 確定（パネルでの貼り付け）の合図にする修飾キー。0 は ⌘ / Ctrl。
    release_mods: AtomicU32,
}

pub fn is_paste(shortcut: &Shortcut) -> bool {
    KEY.parse::<Shortcut>().is_ok_and(|key| key == *shortcut)
}

impl QuickPaste {
    /// 1 回の物理キー押下につき、短押しか長押しの一方だけが確定できる。
    fn begin(&self, target: isize) -> Option<Press> {
        let mut slot = self.pending.lock().unwrap();
        if slot.is_some() || target == 0 {
            return None;
        }
        let press = Press { id: self.generation.fetch_add(1, Ordering::Relaxed) + 1, target };
        *slot = Some(press);
        Some(press)
    }

    fn current(&self) -> Option<Press> {
        *self.pending.lock().unwrap()
    }

    fn take(&self, press: Press) -> bool {
        let mut slot = self.pending.lock().unwrap();
        if *slot != Some(press) {
            return false;
        }
        *slot = None;
        true
    }

    fn idle(&self) -> bool {
        !self.recording.load(Ordering::Relaxed)
            && !self.panel.load(Ordering::Relaxed)
            && !self.bypass.load(Ordering::Relaxed)
    }
}

/// メインスレッドで登録する。許可がないときはキーを奪わず OS の標準動作を保つ。
pub fn configure(app: &AppHandle, requested: bool) -> Result<(), String> {
    let state = app.state::<AppState>();
    let q = &state.quick;
    let gs = app.global_shortcut();
    let armed = gs.is_registered(KEY);
    let want = requested && q.idle() && paste::access().post_events;
    if want && !armed {
        gs.register(KEY).map_err(|_| "貼り付けキーは他のアプリが使用中です。長押しを有効にできません".to_string())?;
    } else if !want && armed {
        q.pending.lock().unwrap().take();
        gs.unregister(KEY).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn sync(app: &AppHandle) {
    let requested = app.state::<AppState>().settings.read().unwrap().hold_to_paste;
    if let Err(e) = configure(app, requested) {
        log::warn!("quick paste: {e}");
    }
}

pub fn registered(app: &AppHandle) -> bool {
    app.global_shortcut().is_registered(KEY)
}

pub fn panel_visibility(app: &AppHandle, visible: bool) {
    let state = app.state::<AppState>();
    if state.quick.panel.swap(visible, Ordering::AcqRel) != visible {
        if !visible {
            // 明示的な非表示と Focused(false) が両方届いても一度だけ進める。
            state.panel_session.fetch_add(1, Ordering::AcqRel);
            state.quick.chord.store(0, Ordering::Release);
            state.quick.chord_down.store(false, Ordering::Release);
        }
        sync(app);
    }
}

/// 通常の貼り付けと、選択結果を使う貼り付けの両方で、送ったキーの再捕捉を避ける。
pub fn passthrough(app: &AppHandle) -> bool {
    let state = app.state::<AppState>();
    if !registered(app) {
        return true;
    }
    state.quick.bypass.store(true, Ordering::Release);
    if configure(app, false).is_err() {
        state.quick.bypass.store(false, Ordering::Release);
        return false;
    }
    let handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(80));
        let app = handle.clone();
        let _ = handle.run_on_main_thread(move || {
            app.state::<AppState>().quick.bypass.store(false, Ordering::Release);
            sync(&app);
        });
    });
    true
}

/// 確定する前に前面アプリが変わったら、別のアプリには送らない。
fn finish(app: &AppHandle, press: Press, held: bool) {
    let state = app.state::<AppState>();
    if !state.quick.take(press) || !state.quick.idle() || foreground() != press.target {
        return;
    }
    if !paste::access().post_events {
        sync(app);
        return;
    }
    if held && modifier_down() {
        window::show(app, true);
    } else if passthrough(app) {
        // 短押し時には履歴・クリップボード・フォーカスを一切操作しない。
        paste::replay_paste();
    }
}

pub fn handle(app: &AppHandle, event: ShortcutState) {
    let state = app.state::<AppState>();
    if !state.quick.idle() {
        return;
    }
    if event == ShortcutState::Released {
        // macOS は登録したキーの解放通知を使う。物理キーの監視や入力監視の許可は不要。
        #[cfg(target_os = "macos")]
        if let Some(press) = state.quick.current() {
            finish(app, press, false);
        }
        return;
    }
    let Some(press) = state.quick.begin(foreground()) else { return };
    let handle = app.clone();
    let start = Instant::now();
    std::thread::spawn(move || {
        let state = handle.state::<AppState>();
        loop {
            if state.quick.current() != Some(press) {
                return;
            }
            // 修飾キーを先に離す場合もある。Windows の Released は次の押下より遅い
            // 場合があるため、登録した組み合わせを押している間だけ V の状態も見る。
            #[cfg(windows)]
            let down = modifier_down() && v_down();
            #[cfg(not(windows))]
            let down = modifier_down();
            let held = start.elapsed() >= HOLD;
            if !down || held {
                let app = handle.clone();
                let _ = handle.run_on_main_thread(move || finish(&app, press, down && held));
                return;
            }
            std::thread::sleep(Duration::from_millis(7));
        }
    });
}

/// WKWebView が修飾キーの keyup を受け取れない場合の補助。選択中だけ動く。
pub fn watch(app: &AppHandle, session: u64) {
    let state = app.state::<AppState>();
    if session == 0 || state.panel_session.load(Ordering::Acquire) != session
        || state.quick.watching.swap(session, Ordering::AcqRel) == session
    {
        return;
    }
    let mask = if state.quick.chord.load(Ordering::Acquire) == session {
        state.quick.release_mods.load(Ordering::Acquire)
    } else {
        0
    };
    let app = app.clone();
    std::thread::spawn(move || {
        let state = app.state::<AppState>();
        while state.panel_session.load(Ordering::Acquire) == session && state.quick.panel.load(Ordering::Acquire) {
            if !held(mask) {
                let _ = state.quick.watching.compare_exchange(session, 0, Ordering::AcqRel, Ordering::Relaxed);
                let _ = app.emit_to(window::PANEL, "quick-release", session);
                break;
            }
            std::thread::sleep(Duration::from_millis(12));
        }
    });
}

/// 呼び出しキー（⇧⌘V など）。開いていなければ開き、開いた直後に修飾キーを押したまま
/// もう一度押されたら次の候補へ進める。修飾キーを離したあとの押下は従来どおり閉じる。
pub fn chord(app: &AppHandle, shortcut: &Shortcut, event: ShortcutState) {
    let state = app.state::<AppState>();
    if event == ShortcutState::Released {
        state.quick.chord_down.store(false, Ordering::Release);
        return;
    }
    // Windows は登録時に自動リピートを止めている（MOD_NOREPEAT）。解放通知は 50ms 間隔の
    // 確認で遅れることがあり、素早い連打を取りこぼすので macOS だけで判定する。
    if cfg!(target_os = "macos") && state.quick.chord_down.swap(true, Ordering::AcqRel) {
        return;
    }
    let visible = state.quick.panel.load(Ordering::Acquire);
    let session = state.panel_session.load(Ordering::Acquire);
    if visible && session != 0 && state.quick.chord.load(Ordering::Acquire) == session {
        let _ = app.emit_to(window::PANEL, "panel-cycle", session);
        return;
    }
    let mask = mask(shortcut.mods);
    if visible || mask == 0 || !held(mask) {
        window::toggle_panel(app);
        return;
    }
    state.quick.release_mods.store(mask, Ordering::Release);
    window::show_with(app, false, Some(mask));
}

/// パネルを開いた呼び出しキーの修飾キーを離すまで見張る。離したら次の押下は「閉じる」に戻る。
pub fn track_chord(app: &AppHandle, session: u64, mask: u32) {
    let state = app.state::<AppState>();
    state.quick.chord.store(session, Ordering::Release);
    let app = app.clone();
    std::thread::spawn(move || {
        let state = app.state::<AppState>();
        while state.quick.chord.load(Ordering::Acquire) == session {
            if !held(mask) {
                let _ = state.quick.chord.compare_exchange(session, 0, Ordering::AcqRel, Ordering::Relaxed);
                break;
            }
            std::thread::sleep(Duration::from_millis(12));
        }
    });
}

const SHIFT: u32 = 1;
const CTRL: u32 = 2;
const ALT: u32 = 4;
const META: u32 = 8;

/// ⇧ は途中で離しやすいので、⌘ / Ctrl / ⌥ があればそれだけを「押したまま」の条件にする。
fn mask(mods: Modifiers) -> u32 {
    let mut m = 0;
    if mods.contains(Modifiers::CONTROL) { m |= CTRL; }
    if mods.contains(Modifiers::ALT) { m |= ALT; }
    if mods.contains(Modifiers::SUPER) { m |= META; }
    if m == 0 && mods.contains(Modifiers::SHIFT) { m = SHIFT; }
    m
}

/// mask が 0 のときは ⌘ / Ctrl（従来の片手操作）。
fn held(mask: u32) -> bool {
    if mask == 0 {
        return modifier_down();
    }
    let down = mods_down();
    down & mask == mask
}

#[cfg(target_os = "macos")]
fn mods_down() -> u32 {
    use objc2_app_kit::{NSEvent, NSEventModifierFlags as F};
    let f = NSEvent::modifierFlags_class();
    [(F::Shift, SHIFT), (F::Control, CTRL), (F::Option, ALT), (F::Command, META)]
        .iter()
        .filter(|(flag, _)| f.contains(*flag))
        .fold(0, |m, (_, bit)| m | bit)
}

#[cfg(windows)]
fn mods_down() -> u32 {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT};
    let down = |vk: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY| unsafe { GetAsyncKeyState(vk.0 as i32) < 0 };
    let mut m = 0;
    if down(VK_SHIFT) { m |= SHIFT; }
    if down(VK_CONTROL) { m |= CTRL; }
    if down(VK_MENU) { m |= ALT; }
    if down(VK_LWIN) || down(VK_RWIN) { m |= META; }
    m
}

#[cfg(not(any(windows, target_os = "macos")))]
fn mods_down() -> u32 { 0 }

#[cfg(target_os = "macos")]
pub fn foreground() -> isize {
    objc2_app_kit::NSWorkspace::sharedWorkspace()
        .frontmostApplication()
        .map_or(0, |a| a.processIdentifier() as isize)
}

#[cfg(target_os = "macos")]
pub fn modifier_down() -> bool {
    use objc2_app_kit::{NSEvent, NSEventModifierFlags};
    NSEvent::modifierFlags_class().contains(NSEventModifierFlags::Command)
}


#[cfg(windows)]
pub fn foreground() -> isize {
    unsafe { windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow().0 as isize }
}

#[cfg(windows)]
pub fn modifier_down() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_CONTROL};
    unsafe { GetAsyncKeyState(VK_CONTROL.0 as i32) < 0 }
}

#[cfg(windows)]
fn v_down() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_V};
    unsafe { GetAsyncKeyState(VK_V.0 as i32) < 0 }
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn foreground() -> isize { 0 }
#[cfg(not(any(windows, target_os = "macos")))]
fn modifier_down() -> bool { false }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chord_waits_for_the_main_modifier() {
        assert_eq!(mask(Modifiers::SHIFT | Modifiers::SUPER), META);
        assert_eq!(mask(Modifiers::SHIFT | Modifiers::CONTROL), CTRL);
        assert_eq!(mask(Modifiers::CONTROL | Modifiers::ALT), CTRL | ALT);
        assert_eq!(mask(Modifiers::SHIFT), SHIFT);
        assert_eq!(mask(Modifiers::empty()), 0);
    }

    #[test]
    fn no_auto_repeat_or_double_commit() {
        let q = QuickPaste::default();
        let first = q.begin(46).unwrap();
        assert!(q.begin(46).is_none());
        assert!(q.take(first));
        assert!(!q.take(first));
        let later = q.begin(46).unwrap();
        assert!(!q.take(first));
        assert!(q.take(later));
    }

    #[test]
    fn canceled_press_cannot_trigger_the_next_gesture() {
        let q = QuickPaste::default();
        assert!(q.begin(0).is_none());
        let canceled = q.begin(100).unwrap();
        q.pending.lock().unwrap().take();
        let next = q.begin(200).unwrap();
        assert!(!q.take(canceled));
        assert_eq!(q.current(), Some(next));
        assert!(q.take(next));
    }

    #[test]
    fn paste_aliases_are_reserved_but_shift_is_free() {
        assert!(is_paste(&KEY.parse().unwrap()));
        assert!(is_paste(&"CmdOrCtrl+V".parse().unwrap()));
        assert!(!is_paste(&"CmdOrCtrl+Shift+V".parse().unwrap()));
    }
}
