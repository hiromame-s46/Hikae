//! コピー元アプリ（最前面のアプリ）を調べる。除外設定と履歴の表示に使う。
use crate::settings::AppRef;

pub struct Frontmost {
    pub app: AppRef,
    /// アプリ本体の場所（アイコンを作るため。分からなければ None）
    pub path: Option<String>,
}

#[cfg(target_os = "macos")]
pub fn frontmost() -> Option<Frontmost> {
    use objc2_app_kit::NSWorkspace;
    let workspace = NSWorkspace::sharedWorkspace();
    let app = workspace.frontmostApplication()?;
    let id = app.bundleIdentifier().map(|s| s.to_string()).unwrap_or_default();
    let name = app.localizedName().map(|s| s.to_string()).unwrap_or_else(|| id.clone());
    if id.is_empty() && name.is_empty() {
        return None;
    }
    let path = app.bundleURL().and_then(|u| u.path()).map(|p| p.to_string());
    Some(Frontmost { app: AppRef { id, name }, path })
}

#[cfg(windows)]
pub fn frontmost() -> Option<Frontmost> {
    let win = active_win_pos_rs::get_active_window().ok()?;
    let id = win
        .process_path
        .file_name()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let name = if win.app_name.is_empty() { id.clone() } else { win.app_name };
    Some(Frontmost { app: AppRef { id, name }, path: Some(win.process_path.to_string_lossy().into_owned()) })
}

#[cfg(not(any(target_os = "macos", windows)))]
pub fn frontmost() -> Option<Frontmost> {
    None
}

/// アイコンのファイル名（バンドル ID / 実行ファイル名から、ファイル名に使える文字だけ残す）
pub fn icon_file_name(app_id: &str) -> String {
    let safe: String = app_id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') { c } else { '_' })
        .collect();
    format!("{safe}.png")
}

/// macOS: アプリのアイコンを 64px の PNG にして保存する（コピー元ごとに一度だけ）
#[cfg(target_os = "macos")]
pub fn export_icon(app_path: &str, out: &std::path::Path) -> bool {
    use objc2::AllocAnyThread;
    use objc2_app_kit::{
        NSBitmapImageFileType, NSBitmapImageRep, NSCompositingOperation, NSDeviceRGBColorSpace, NSGraphicsContext,
        NSWorkspace,
    };
    use objc2_foundation::{NSDictionary, NSPoint, NSRect, NSSize, NSString};

    const PX: isize = 64;
    let image = NSWorkspace::sharedWorkspace().iconForFile(&NSString::from_str(app_path));
    let rep = unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            std::ptr::null_mut(),
            PX,
            PX,
            8,
            4,
            true,
            false,
            NSDeviceRGBColorSpace,
            0,
            0,
        )
    };
    let Some(rep) = rep else { return false };
    let size = NSSize::new(PX as f64, PX as f64);
    rep.setSize(size);
    let Some(ctx) = NSGraphicsContext::graphicsContextWithBitmapImageRep(&rep) else { return false };
    NSGraphicsContext::saveGraphicsState_class();
    NSGraphicsContext::setCurrentContext(Some(&ctx));
    image.drawInRect_fromRect_operation_fraction(
        NSRect::new(NSPoint::new(0.0, 0.0), size),
        NSRect::ZERO,
        NSCompositingOperation::SourceOver,
        1.0,
    );
    ctx.flushGraphics();
    NSGraphicsContext::restoreGraphicsState_class();

    let props = NSDictionary::new();
    let Some(png) = (unsafe { rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &props) }) else {
        return false;
    };
    std::fs::write(out, png.to_vec()).is_ok()
}

/// Windows のアイコン取り出しは未対応（一覧では種類のアイコンで代用する）
#[cfg(not(target_os = "macos"))]
pub fn export_icon(_app_path: &str, _out: &std::path::Path) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::icon_file_name;

    #[test]
    fn icon_names_are_safe() {
        assert_eq!(icon_file_name("com.apple.Safari"), "com.apple.Safari.png");
        assert_eq!(icon_file_name("../evil/x"), ".._evil_x.png");
        assert_eq!(icon_file_name("ノート.exe"), "___.exe.png");
    }
}
