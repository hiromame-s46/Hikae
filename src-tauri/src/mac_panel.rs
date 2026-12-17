//! macOS: パネルを「キー入力は受けるが、アプリをアクティブにしない」NSPanel にする。
//!
//! 通常のウィンドウだと、パネルを開いた瞬間に Hikae がアクティブになり、
//! 貼り付けのたびに直前のアプリへフォーカスを戻す（= ちらつく）必要がある。
//! nonactivating panel なら直前のアプリはアクティブのままなので、
//! パネルを閉じてすぐ ⌘V を送れる（Spotlight / Raycast と同じ挙動）。
use objc2::runtime::{AnyClass, AnyObject, NSObjectProtocol};
use objc2::{define_class, ClassType, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAnimatablePropertyContainer, NSAnimationContext, NSApplication, NSPanel, NSResponder, NSStatusWindowLevel, NSWindow, NSWindowCollectionBehavior,
    NSWindowStyleMask,
};
use objc2_foundation::NSObject;
use tauri::WebviewWindow;
use crate::placement::{self, Layout};

define_class!(
    #[unsafe(super(NSPanel, NSWindow, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "HikaePanel"]
    struct HikaePanel;

    unsafe impl NSObjectProtocol for HikaePanel {}

    impl HikaePanel {
        // 枠なしウィンドウでもキー入力（検索欄への入力）を受けられるようにする
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key_window(&self) -> bool {
            true
        }

        #[unsafe(method(canBecomeMainWindow))]
        fn can_become_main_window(&self) -> bool {
            false
        }
    }
);

extern "C" {
    fn object_setClass(obj: *mut AnyObject, cls: *const AnyClass) -> *const AnyClass;
}

fn ns_panel(win: &WebviewWindow) -> Option<&NSPanel> {
    let ptr = win.ns_window().ok()? as *const NSPanel;
    // SAFETY: convert() でクラスを NSPanel のサブクラスに差し替え済み。ウィンドウはアプリ終了まで生存する。
    unsafe { ptr.as_ref() }
}

/// 起動時に一度だけ呼ぶ（メインスレッド）
pub fn convert(win: &WebviewWindow) {
    let Ok(ptr) = win.ns_window() else { return };
    unsafe {
        object_setClass(ptr as *mut AnyObject, HikaePanel::class() as *const AnyClass);
    }
    let Some(panel) = ns_panel(win) else { return };
    panel.setStyleMask(panel.styleMask() | NSWindowStyleMask::NonactivatingPanel);
    panel.setFloatingPanel(true);
    panel.setHidesOnDeactivate(false);
    panel.setLevel(NSStatusWindowLevel);
    // すべてのデスクトップ・フルスクリーンのアプリの上にも出す
    panel.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::Transient,
    );
}

/// 画面ごとに倍率が違っても、AppKit のポイントで最後まで揃える。
/// AppKit の原点は左下、配置の計算は作業領域の左上が原点。
pub fn place(win: &WebviewWindow, image: bool) -> Option<Layout> {
    use objc2_app_kit::{NSEvent, NSScreen};
    use objc2_foundation::NSPoint;
    let panel = ns_panel(win)?;
    let cursor = NSEvent::mouseLocation();
    let screen = NSScreen::screens(panel.mtm()).iter().find(|s| {
        let f = s.frame();
        cursor.x >= f.origin.x && cursor.x < f.origin.x + f.size.width
            && cursor.y > f.origin.y && cursor.y <= f.origin.y + f.size.height
    })?;
    let area = screen.visibleFrame();
    let top = area.origin.y + area.size.height;
    let p = placement::place(
        cursor.x - area.origin.x, top - cursor.y, area.size.width, area.size.height, image,
    );
    panel.setFrameTopLeftPoint(NSPoint::new(area.origin.x + p.x, top - p.y));
    Some(p.layout)
}

/// アプリをアクティブにせずに前面へ出し、キー入力を受ける。fade のときはウィンドウごと薄く出す
pub fn show(win: &WebviewWindow, fade: bool) {
    let Some(panel) = ns_panel(win) else { return };
    if fade {
        panel.setAlphaValue(0.0);
    }
    panel.orderFrontRegardless();
    panel.makeKeyWindow();
    if fade {
        NSAnimationContext::beginGrouping();
        NSAnimationContext::currentContext().setDuration(0.11);
        panel.animator().setAlphaValue(1.0);
        NSAnimationContext::endGrouping();
    } else {
        panel.setAlphaValue(1.0);
    }
}

pub fn hide(win: &WebviewWindow) {
    if let Some(panel) = ns_panel(win) {
        panel.orderOut(None);
    }
}

/// 設定ウィンドウなどで Hikae 自体がアクティブになっているか
pub fn app_is_active() -> bool {
    MainThreadMarker::new()
        .map(|mtm| NSApplication::sharedApplication(mtm).isActive())
        .unwrap_or(false)
}
