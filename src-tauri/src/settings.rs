use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// 記録しないアプリ。id は macOS ではバンドル ID、Windows では実行ファイル名。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AppRef {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// パネルを開くショートカット（global-hotkey の表記）
    pub shortcut: String,
    /// 選んだあと直前のアプリに自動で貼り付ける
    pub auto_paste: bool,
    /// 通常の貼り付けキーを長押しして選ぶ（明示的に有効にしたときだけ）
    pub hold_to_paste: bool,
    /// まとめて使うときの初期の区切り
    pub separator: crate::batch::Separator,
    /// ピン留め以外で保持する最大件数
    pub max_items: u32,
    /// この日数より古い履歴を削除する（0 = 無期限）
    pub retention_days: u32,
    /// 記録の一時停止
    pub paused: bool,
    /// パスワードマネージャー等が「機密」と示したコピーを記録しない
    pub skip_concealed: bool,
    /// 記録しないアプリ
    pub excluded_apps: Vec<AppRef>,
    /// 画像の中の文字を読み取って、検索できるようにする（端末内の OCR）
    pub ocr: bool,
    /// パネル・設定の背景をすりガラスにする（macOS）
    pub glass: bool,
    /// はじめの案内を終えた（終えるまでは起動のたびに案内を出す）
    pub onboarded: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            shortcut: "CommandOrControl+Shift+KeyV".into(),
            auto_paste: true,
            hold_to_paste: false,
            separator: crate::batch::Separator::Line,
            max_items: 5000,
            retention_days: 0,
            paused: false,
            skip_concealed: true,
            excluded_apps: default_excluded_apps(),
            ocr: true,
            glass: true,
            onboarded: false,
        }
    }
}

fn default_excluded_apps() -> Vec<AppRef> {
    let list: &[(&str, &str)] = if cfg!(target_os = "macos") {
        &[
            ("com.1password.1password", "1Password"),
            ("com.bitwarden.desktop", "Bitwarden"),
            ("org.keepassxc.keepassxc", "KeePassXC"),
            ("com.apple.keychainaccess", "キーチェーンアクセス"),
            ("com.apple.Passwords", "パスワード"),
        ]
    } else {
        &[
            ("1password.exe", "1Password"),
            ("bitwarden.exe", "Bitwarden"),
            ("keepassxc.exe", "KeePassXC"),
            ("keepass.exe", "KeePass"),
        ]
    };
    list.iter()
        .map(|(id, name)| AppRef { id: (*id).into(), name: (*name).into() })
        .collect()
}

pub struct SettingsFile {
    path: PathBuf,
}

impl SettingsFile {
    pub fn new(dir: &Path) -> Self {
        Self { path: dir.join("settings.json") }
    }

    pub fn load(&self) -> Settings {
        fs::read_to_string(&self.path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, settings: &Settings) -> std::io::Result<()> {
        let tmp = self.path.with_extension("json.tmp");
        fs::write(&tmp, serde_json::to_vec_pretty(settings)?)?;
        fs::rename(tmp, &self.path)
    }
}

impl Settings {
    pub fn is_excluded(&self, app_id: &str) -> bool {
        self.excluded_apps.iter().any(|a| a.id.eq_ignore_ascii_case(app_id))
    }
}
