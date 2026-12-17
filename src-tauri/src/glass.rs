//! すりガラス（背景を半透明にして、後ろの画面をぼかして見せる）。いまは macOS のみ。
//!
//! WebView の後ろに NSVisualEffectView を 1 枚敷く。ぼかしはウィンドウサーバーが描くので、
//! パネルが隠れている間は何も動かない（常駐中のメモリ・電池は増えない）。
//!
//! - パネル: 透明なウィンドウに一覧と吹き出しを CSS で描いているので、ガラスも同じ形に型抜きする。
//!   画面側がカードの位置・角丸・吹き出しの三角を送り、ここで型（maskImage）を作る。
//! - 設定・案内のウィンドウ: ウィンドウ全体に敷く。
use serde::Deserialize;

/// 角を丸めた四角（ウィンドウ左上からの論理 px）
#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub struct Card {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub r: f64,
}

/// パネルのガラスの形: 一覧・吹き出しのカードと、吹き出しの三角（3 点）
#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub struct Shape {
    pub cards: Vec<Card>,
    pub arrow: Option<[[f64; 2]; 3]>,
}

#[cfg(target_os = "macos")]
pub use mac::*;

#[cfg(target_os = "macos")]
mod mac {
    use super::Shape;
    use block2::RcBlock;
    use objc2::rc::Retained;
    use objc2::runtime::Bool;
    use objc2::MainThreadOnly;
    use objc2_app_kit::{
        NSAutoresizingMaskOptions, NSBezierPath, NSColor, NSImage, NSImageResizingMode,
        NSUserInterfaceItemIdentification, NSView, NSVisualEffectBlendingMode, NSVisualEffectMaterial,
        NSVisualEffectState, NSVisualEffectView, NSWindow, NSWindowOrderingMode,
    };
    use objc2_foundation::{NSPoint, NSRect, NSString};
    use tauri::WebviewWindow;

    const ID: &str = "hikae.glass";

    pub enum Kind {
        /// 一覧と吹き出しの形に切り抜く。形が届くまでは出さない
        Panel,
        /// ウィンドウ全体
        Window,
    }

    fn ns_window(win: &WebviewWindow) -> Option<&NSWindow> {
        let ptr = win.ns_window().ok()? as *const NSWindow;
        // SAFETY: Tauri が持つ NSWindow。ウィンドウが閉じるまで生存し、ここはメインスレッドからだけ呼ぶ。
        unsafe { ptr.as_ref() }
    }

    fn find(win: &WebviewWindow) -> Option<Retained<NSVisualEffectView>> {
        let content = ns_window(win)?.contentView()?;
        content
            .subviews()
            .iter()
            .find(|v| v.identifier().is_some_and(|id| id.to_string() == ID))
            .and_then(|v| v.downcast::<NSVisualEffectView>().ok())
    }

    /// WebView の後ろにガラスを敷く（メインスレッドで、ウィンドウごとに一度だけ）
    pub fn install(win: &WebviewWindow, kind: Kind, on: bool) {
        if find(win).is_some() {
            return;
        }
        let Some(window) = ns_window(win) else { return };
        let Some(content) = window.contentView() else { return };
        let view = NSVisualEffectView::initWithFrame(NSVisualEffectView::alloc(window.mtm()), content.bounds());
        view.setBlendingMode(NSVisualEffectBlendingMode::BehindWindow);
        view.setAutoresizingMask(NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable);
        view.setIdentifier(Some(&NSString::from_str(ID)));
        // 素材はどのウィンドウも同じ（浮かぶ小窓用）。UnderWindowBackground などは明るい外観で
        // ほぼ不透明な灰色になり、すりガラスに見えない。
        view.setMaterial(NSVisualEffectMaterial::Popover);
        // 常に「アクティブ」の見た目にする。既定（ウィンドウの状態に従う）だと、パネルは Hikae を
        // アクティブにしないので常に、設定・案内も他のアプリへ移るたびに、ぼかしの無い灰色になる
        view.setState(NSVisualEffectState::Active);
        // パネルは形が届くまで出さない
        view.setHidden(matches!(kind, Kind::Panel) || !on);
        content.addSubview_positioned_relativeTo(&view, NSWindowOrderingMode::Below, None::<&NSView>);
    }

    /// ガラスを出す / 隠す（設定の切り替え）
    pub fn set_visible(win: &WebviewWindow, on: bool) {
        if let Some(view) = find(win) {
            view.setHidden(!on);
        }
    }

    /// パネルのガラスをこの形に切り抜いて出す。None なら隠す
    pub fn set_shape(win: &WebviewWindow, shape: Option<Shape>) {
        let Some(view) = find(win) else { return };
        let Some(shape) = shape.filter(|s| !s.cards.is_empty()) else {
            view.setHidden(true);
            return;
        };
        let size = view.bounds().size;
        // 型は描画のたびに画面の解像度で描き直される（Retina でも縁がにじまない）
        let draw = RcBlock::new(move |_rect: NSRect| -> Bool {
            NSColor::blackColor().setFill();
            for c in &shape.cards {
                let rect = NSRect::new(NSPoint::new(c.x, c.y), objc2_foundation::NSSize::new(c.w, c.h));
                NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(rect, c.r, c.r).fill();
            }
            if let Some([a, b, c]) = shape.arrow {
                let path = NSBezierPath::bezierPath();
                path.moveToPoint(NSPoint::new(a[0], a[1]));
                path.lineToPoint(NSPoint::new(b[0], b[1]));
                path.lineToPoint(NSPoint::new(c[0], c[1]));
                path.closePath();
                path.fill();
            }
            Bool::YES
        });
        // flipped = true: 左上が原点（CSS と同じ向き）
        let mask = NSImage::imageWithSize_flipped_drawingHandler(size, true, &draw);
        mask.setResizingMode(NSImageResizingMode::Stretch);
        view.setMaskImage(Some(&mask));
        view.setHidden(false);
    }
}
