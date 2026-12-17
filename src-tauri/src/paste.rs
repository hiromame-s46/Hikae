//! 直前のアプリへ貼り付ける。
//!
//! macOS では次の順に試す（どれも Hikae の中で完結し、外へは何も送らない）:
//!  1. 前面が Hikae 自身（ようこそ画面の練習欄など）なら、自分の画面で paste: を実行する（許可は要らない）
//!  2. ⌘V のキー入力を送る（CGEventPost）。「キー入力の送信」（kTCCServicePostEvent）の許可が要る
//!  3. 前面のアプリの「編集 › ペースト」メニューを押す（AXUIElementPerformAction）。
//!     「アクセシビリティ」（kTCCServiceAccessibility）の許可だけで動く
//!
//! macOS 27 では、システム設定でアクセシビリティをオンにしても、キー入力の送信は拒否されたままのことがある
//! （tccd のログで PostEvent が authValue=0）。そのとき ⌘V は何のエラーもなく捨てられるので、
//! 送れるかを先に確かめて、送れなければ 3 に切り替える。
use serde::Serialize;

/// 貼り付けに関わる許可の状態
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Access {
    /// アクセシビリティ（メニューを押して貼り付けられる）
    pub accessibility: bool,
    /// キー入力の送信（⌘V を送れる）
    pub post_events: bool,
}

impl Access {
    /// どちらかの方法で他のアプリに貼り付けられる
    pub fn can_paste(&self) -> bool {
        self.accessibility || self.post_events
    }
}

#[cfg(target_os = "macos")]
pub use mac::*;
#[cfg(not(target_os = "macos"))]
pub use other::*;

#[cfg(target_os = "macos")]
mod mac {
    use super::Access;
    use objc2::rc::Retained;
    use objc2_foundation::{NSDictionary, NSNumber, NSString};
    use std::ffi::c_void;

    type CFTypeRef = *const c_void;

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXIsProcessTrusted() -> bool;
        fn AXIsProcessTrustedWithOptions(options: CFTypeRef) -> bool;
        static kAXTrustedCheckOptionPrompt: CFTypeRef;
        fn AXUIElementCreateApplication(pid: i32) -> CFTypeRef;
        fn AXUIElementCopyAttributeValue(element: CFTypeRef, attribute: CFTypeRef, value: *mut CFTypeRef) -> i32;
        fn AXUIElementPerformAction(element: CFTypeRef, action: CFTypeRef) -> i32;
        fn AXUIElementSetMessagingTimeout(element: CFTypeRef, seconds: f32) -> i32;
    }

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGPreflightPostEventAccess() -> bool;
        fn CGRequestPostEventAccess() -> bool;
        fn CGEventSourceCreate(state_id: i32) -> *mut c_void;
        fn CGEventSourceSetLocalEventsSuppressionInterval(source: *mut c_void, seconds: f64);
        fn CGEventCreateKeyboardEvent(source: *mut c_void, keycode: u16, key_down: bool) -> *mut c_void;
        fn CGEventSetFlags(event: *mut c_void, flags: u64);
        fn CGEventPost(tap: u32, event: *mut c_void);
    }

    #[link(name = "Carbon", kind = "framework")]
    extern "C" {
        fn TISCopyCurrentKeyboardLayoutInputSource() -> *mut c_void;
        fn TISGetInputSourceProperty(source: *mut c_void, key: CFTypeRef) -> CFTypeRef;
        static kTISPropertyUnicodeKeyLayoutData: CFTypeRef;
        fn LMGetKbdType() -> u8;
        #[allow(clippy::too_many_arguments)]
        fn UCKeyTranslate(
            layout: *const c_void,
            keycode: u16,
            action: u16,
            modifiers: u32,
            keyboard_type: u32,
            options: u32,
            dead_key_state: *mut u32,
            max_len: usize,
            actual_len: *mut usize,
            chars: *mut u16,
        ) -> i32;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFRelease(cf: CFTypeRef);
        fn CFGetTypeID(cf: CFTypeRef) -> usize;
        fn CFArrayGetTypeID() -> usize;
        fn CFStringGetTypeID() -> usize;
        fn CFNumberGetTypeID() -> usize;
        fn CFArrayGetCount(array: CFTypeRef) -> isize;
        fn CFArrayGetValueAtIndex(array: CFTypeRef, index: isize) -> CFTypeRef;
        fn CFNumberGetValue(number: CFTypeRef, kind: isize, out: *mut c_void) -> bool;
        fn CFDataGetBytePtr(data: CFTypeRef) -> *const u8;
    }

    /// Copy / Create で受け取った CF オブジェクト（スコープを抜けたら解放）
    struct Owned(CFTypeRef);
    impl Drop for Owned {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe { CFRelease(self.0) }
            }
        }
    }

    pub fn access() -> Access {
        unsafe { Access { accessibility: AXIsProcessTrusted(), post_events: CGPreflightPostEventAccess() } }
    }

    /// 許可を求める。macOS がダイアログを出し、システム設定の「アクセシビリティ」の一覧に Hikae を加える
    /// （利用者は一覧でスイッチを入れるだけで済む）。
    pub fn request_trust() -> Access {
        let before = access();
        if !before.accessibility {
            unsafe {
                // kAXTrustedCheckOptionPrompt は CFString（NSString と相互に使える）
                let key = &*(kAXTrustedCheckOptionPrompt as *const NSString);
                let yes = NSNumber::numberWithBool(true);
                let options = NSDictionary::from_slices(&[key], &[&*yes]);
                AXIsProcessTrustedWithOptions(Retained::as_ptr(&options) as CFTypeRef);
            }
        } else if !before.post_events {
            // アクセシビリティは許可済みだが、キー入力の送信が拒否されている（macOS 27 で起きる）
            unsafe { CGRequestPostEventAccess() };
        }
        let after = access();
        log::info!("request trust: {before:?} -> {after:?}");
        after
    }

    /// 許可をやり直す。アプリを作り直したり更新したりすると、一覧ではオンのままでも
    /// 許可が効かなくなることがある（署名が変わるため）。いったん消してから求め直す。
    pub fn reset_trust(bundle_id: &str) -> Access {
        for service in ["Accessibility", "PostEvent"] {
            let status = std::process::Command::new("/usr/bin/tccutil")
                .args(["reset", service, bundle_id])
                .status();
            log::info!("tccutil reset {service} {bundle_id}: {status:?}");
        }
        request_trust()
    }

    /// システム設定の「アクセシビリティ」を開く。
    /// `open` コマンドを使うと、強化ランタイムでは Apple Events の権限が無いと言われて開かないことがあるので、
    /// NSWorkspace で直接開く。
    pub fn open_accessibility_settings() {
        open_url("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility");
    }

    pub fn open_url(url: &str) -> bool {
        use objc2_app_kit::NSWorkspace;
        use objc2_foundation::NSURL;
        let Some(url) = NSURL::URLWithString(&NSString::from_str(url)) else { return false };
        NSWorkspace::sharedWorkspace().openURL(&url)
    }

    /// 貼り付ける（メインスレッドで呼ぶ）。どの方法を使ったかを返す。
    pub fn paste_now() -> &'static str {
        use objc2::sel;
        use objc2_app_kit::{NSApplication, NSWorkspace};

        let front = NSWorkspace::sharedWorkspace().frontmostApplication();
        let pid = front.as_ref().map(|a| a.processIdentifier()).unwrap_or(0);
        let name = front.and_then(|a| a.localizedName()).map(|n| n.to_string()).unwrap_or_default();

        let method = if pid as u32 == std::process::id() {
            // Hikae 自身のウィンドウ（練習欄）。自分の画面なので許可は要らない
            if let Some(mtm) = objc2::MainThreadMarker::new() {
                unsafe { NSApplication::sharedApplication(mtm).sendAction_to_from(sel!(paste:), None, None) };
            }
            "own"
        } else {
            let a = access();
            if a.post_events {
                post_command_v();
                "keystroke"
            } else if a.accessibility && pid > 0 {
                // 相手のアプリが応答しないとき固まらないよう、別スレッドで
                std::thread::spawn(move || {
                    let pressed = press_paste_menu(pid);
                    log::info!("paste via menu: pressed={pressed}");
                });
                "menu"
            } else {
                "none"
            }
        };
        log::info!("paste into {name} (pid {pid}) via {method}");
        method
    }

    /// ⌘V を送る。V の位置は今のキー配列から探す（Dvorak などでも ⌘V になるように）。
    pub fn replay_paste() {
        post_command_v();
    }

    fn post_command_v() {
        const COMBINED_SESSION_STATE: i32 = 0;
        const SESSION_EVENT_TAP: u32 = 1;
        // kCGEventFlagMaskCommand | NX_DEVICELCMDKEYMASK（左の ⌘ を押している）
        const COMMAND: u64 = 0x0010_0000 | 0x0000_0008;
        let keycode = v_keycode();
        unsafe {
            let source = CGEventSourceCreate(COMBINED_SESSION_STATE);
            if !source.is_null() {
                // このイベントだけに ⌘ のフラグをセットし、直後の実際のキー入力は抑制しない。
                CGEventSourceSetLocalEventsSuppressionInterval(source, 0.0);
            }
            for down in [true, false] {
                let event = CGEventCreateKeyboardEvent(source, keycode, down);
                if event.is_null() {
                    continue;
                }
                CGEventSetFlags(event, COMMAND);
                CGEventPost(SESSION_EVENT_TAP, event);
                CFRelease(event);
            }
            if !source.is_null() {
                CFRelease(source);
            }
        }
        log::info!("posted ⌘V (keycode {keycode})");
    }

    /// 今のキー配列で ⌘ を押しながら「v」になるキー。見つからなければ ANSI の V（9）。
    fn v_keycode() -> u16 {
        const ANSI_V: u16 = 9;
        const ACTION_DISPLAY: u16 = 3;
        const CMD: u32 = 1; // (cmdKey >> 8) & 0xFF
        const NO_DEAD_KEYS: u32 = 1;
        unsafe {
            let source = TISCopyCurrentKeyboardLayoutInputSource();
            if source.is_null() {
                return ANSI_V;
            }
            let source = Owned(source);
            let data = TISGetInputSourceProperty(source.0 as *mut c_void, kTISPropertyUnicodeKeyLayoutData);
            if data.is_null() {
                return ANSI_V;
            }
            let layout = CFDataGetBytePtr(data) as *const c_void;
            let keyboard = u32::from(LMGetKbdType());
            // まず ANSI の V（ほとんどの配列はここ）、違えば全部のキーを調べる
            for code in std::iter::once(ANSI_V).chain((0u16..128).filter(|&c| c != ANSI_V)) {
                let (mut dead, mut len, mut buf) = (0u32, 0usize, [0u16; 4]);
                let status =
                    UCKeyTranslate(layout, code, ACTION_DISPLAY, CMD, keyboard, NO_DEAD_KEYS, &mut dead, 4, &mut len, buf.as_mut_ptr());
                if status == 0 && len == 1 && (buf[0] == u16::from(b'v') || buf[0] == u16::from(b'V')) {
                    return code;
                }
            }
            ANSI_V
        }
    }

    fn ns(s: &str) -> Retained<NSString> {
        NSString::from_str(s)
    }

    fn copy_attr(element: CFTypeRef, name: &str) -> Option<Owned> {
        let name = ns(name);
        let mut value: CFTypeRef = std::ptr::null();
        let err = unsafe { AXUIElementCopyAttributeValue(element, Retained::as_ptr(&name) as CFTypeRef, &mut value) };
        (err == 0 && !value.is_null()).then(|| Owned(value))
    }

    fn children(element: CFTypeRef) -> Vec<CFTypeRef> {
        // 要素は配列が持っているので、探し終わるまで配列を KEEP に置いて生かしておく
        let Some(array) = copy_attr(element, "AXChildren") else { return Vec::new() };
        unsafe {
            if CFGetTypeID(array.0) != CFArrayGetTypeID() {
                return Vec::new();
            }
            let items = (0..CFArrayGetCount(array.0)).map(|i| CFArrayGetValueAtIndex(array.0, i)).collect();
            KEEP.with(|k| k.borrow_mut().push(array));
            items
        }
    }

    thread_local! {
        static KEEP: std::cell::RefCell<Vec<Owned>> = const { std::cell::RefCell::new(Vec::new()) };
    }

    fn string_attr(element: CFTypeRef, name: &str) -> Option<String> {
        let value = copy_attr(element, name)?;
        unsafe {
            if CFGetTypeID(value.0) != CFStringGetTypeID() {
                return None;
            }
            Some((*(value.0 as *const NSString)).to_string())
        }
    }

    fn int_attr(element: CFTypeRef, name: &str) -> Option<i32> {
        let value = copy_attr(element, name)?;
        unsafe {
            if CFGetTypeID(value.0) != CFNumberGetTypeID() {
                return None;
            }
            let mut out = 0i32;
            const SINT32: isize = 3;
            CFNumberGetValue(value.0, SINT32, &mut out as *mut i32 as *mut c_void).then_some(out)
        }
    }

    /// 前面のアプリのメニューから「⌘V」の項目を探して押す
    fn press_paste_menu(pid: i32) -> bool {
        let app = unsafe { AXUIElementCreateApplication(pid) };
        if app.is_null() {
            return false;
        }
        let app = Owned(app);
        unsafe { AXUIElementSetMessagingTimeout(app.0, 1.0) };
        let result = (|| {
            let bar = copy_attr(app.0, "AXMenuBar")?;
            // 1 つ目は Apple メニュー。「編集」は多くのアプリで 4 つ目なので、そこから探す
            let mut menus = children(bar.0);
            if menus.len() > 3 {
                menus.rotate_left(3);
            }
            for top in menus {
                for menu in children(top) {
                    for item in children(menu) {
                        let is_paste = string_attr(item, "AXMenuItemCmdChar").is_some_and(|c| c.eq_ignore_ascii_case("v"))
                            // 0 = ⌘ だけ（⌥⇧⌘V の「スタイルを合わせて貼り付け」などは選ばない）
                            && int_attr(item, "AXMenuItemCmdModifiers") == Some(0);
                        if is_paste {
                            let press = ns("AXPress");
                            let err = unsafe { AXUIElementPerformAction(item, Retained::as_ptr(&press) as CFTypeRef) };
                            log::info!("AXPress paste menu item: {err}");
                            return Some(err == 0);
                        }
                    }
                }
            }
            log::warn!("paste menu item not found (pid {pid})");
            Some(false)
        })();
        KEEP.with(|k| k.borrow_mut().clear());
        result.unwrap_or(false)
    }
}

#[cfg(not(target_os = "macos"))]
mod other {
    use super::Access;

    pub fn access() -> Access {
        Access { accessibility: true, post_events: true }
    }

    pub fn request_trust() -> Access {
        access()
    }

    pub fn reset_trust(_bundle_id: &str) -> Access {
        access()
    }

    pub fn open_accessibility_settings() {}

    /// 直前のウィンドウに戻ったことを呼び出し元で確認してから送る。
    pub fn paste_now() -> &'static str {
        send_paste()
    }

    pub fn replay_paste() {
        send_paste();
    }

    fn send_paste() -> &'static str {
        use enigo::{Direction, Enigo, Key, Keyboard, Settings};
        let mut enigo = match Enigo::new(&Settings::default()) {
            Ok(e) => e,
            Err(e) => {
                log::warn!("input simulation unavailable: {e}");
                return "none";
            }
        };
        // Key::V は仮想キー VK_V（Unicode の 'v' として送ると Ctrl と組み合わさらないアプリがある）
        #[cfg(windows)]
        let v = Key::V;
        #[cfg(not(windows))]
        let v = Key::Unicode('v');
        #[cfg(windows)]
        let held = crate::quick::modifier_down();
        #[cfg(not(windows))]
        let held = false;
        if !held {
            let _ = enigo.key(Key::Control, Direction::Press);
        }
        let _ = enigo.key(v, Direction::Click);
        if !held {
            let _ = enigo.key(Key::Control, Direction::Release);
        }
        log::info!("paste keystroke sent");
        "keystroke"
    }
}
