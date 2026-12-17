use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64};
use std::sync::{Mutex, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::db::{Db, Leftovers};
use crate::settings::{Settings, SettingsFile};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WriteKind {
    /// 履歴の再利用。まとめた結果の代替テキスト（[画像] 等）を新しい履歴にしない。
    Reuse,
    /// 編集、変換、明示的な見本のコピーは Hikae からの新しいコピー。
    New,
}

/// 直前の書き込みの識別には時刻ではなく OS の変更番号を使う。
pub fn clipboard_revision() -> u64 {
    #[cfg(target_os = "macos")]
    { objc2_app_kit::NSPasteboard::generalPasteboard().changeCount() as u64 }
    #[cfg(windows)]
    { unsafe { windows::Win32::System::DataExchange::GetClipboardSequenceNumber() as u64 } }
    #[cfg(not(any(target_os = "macos", windows)))]
    { 0 }
}

pub struct AppState {
    pub quick: crate::quick::QuickPaste,
    pub db: Mutex<Db>,
    pub settings: RwLock<Settings>,
    pub settings_file: SettingsFile,
    pub images_dir: PathBuf,
    pub thumbs_dir: PathBuf,
    /// コピー元アプリのアイコン（macOS）
    pub icons_dir: PathBuf,
    /// アプリ ID → アイコンの場所（無ければ None）。ファイルの有無を毎回調べないためのキャッシュ
    icons: Mutex<HashMap<String, Option<String>>>,
    /// 許可がないまま貼り付けようとしたとき、許可のダイアログを出したか（起動中に一度だけ）
    pub trust_prompted: AtomicBool,
    /// 起動直後にパネルを出す（画面の読み込みが終わってから。先に出すと透明なまま入力だけ奪う）
    pub show_when_ready: AtomicBool,
    /// 開き直した後に前の操作の結果を貼り付けないための世代番号
    pub panel_session: AtomicU64,
    /// パネルを開く直前のアプリ（macOS ではプロセス、Windows ではウィンドウ）。
    pub paste_target: AtomicIsize,
    own_write: Mutex<Option<(u64, WriteKind)>>,
}

impl AppState {
    pub fn open(data_dir: PathBuf) -> Result<Self, Box<dyn std::error::Error>> {
        let images_dir = data_dir.join("images");
        let thumbs_dir = data_dir.join("thumbs");
        let icons_dir = data_dir.join("icons");
        std::fs::create_dir_all(&images_dir)?;
        std::fs::create_dir_all(&thumbs_dir)?;
        std::fs::create_dir_all(&icons_dir)?;
        restrict_permissions(&data_dir);

        let db_path = data_dir.join("history.sqlite3");
        let db = Db::open(&db_path)?;
        restrict_permissions(&db_path);

        let settings_file = SettingsFile::new(&data_dir);
        let settings = settings_file.load();
        let _ = settings_file.save(&settings);

        let state = Self {
            quick: Default::default(),
            db: Mutex::new(db),
            settings: RwLock::new(settings),
            settings_file,
            images_dir,
            thumbs_dir,
            icons_dir,
            icons: Mutex::new(HashMap::new()),
            trust_prompted: AtomicBool::new(false),
            show_when_ready: AtomicBool::new(false),
            panel_session: AtomicU64::new(0),
            paste_target: AtomicIsize::new(0),
            own_write: Mutex::new(None),
        };
        state.prune();
        Ok(state)
    }

    /// 件数上限・保存期間を適用し、不要になった画像ファイルも消す
    pub fn prune(&self) {
        let (max, days) = {
            let s = self.settings.read().unwrap();
            (s.max_items, s.retention_days)
        };
        let leftovers = self.db.lock().unwrap().prune(max, days, now_ms());
        if let Ok(files) = leftovers {
            remove_files(files);
        }
    }

    /// 書き込みが失敗しても、次の外部コピーを Hikae のものと誤認しない。
    pub fn write_clipboard(&self, kind: WriteKind, write: impl FnOnce() -> Result<(), String>) -> Result<u64, String> {
        let mut own = self.own_write.lock().unwrap();
        write()?;
        let revision = clipboard_revision();
        *own = Some((revision, kind));
        Ok(revision)
    }

    pub fn take_own_write(&self) -> Option<WriteKind> {
        self.own_write.lock().unwrap().take()
            .filter(|(revision, _)| *revision == clipboard_revision())
            .map(|(_, kind)| kind)
    }

    /// コピー元アプリのアイコンの場所
    pub fn icon_path(&self, app_id: Option<&str>) -> Option<String> {
        let id = app_id.filter(|s| !s.is_empty())?;
        let mut icons = self.icons.lock().unwrap();
        icons
            .entry(id.to_string())
            .or_insert_with(|| {
                let path = self.icons_dir.join(crate::source_app::icon_file_name(id));
                path.exists().then(|| path.to_string_lossy().into_owned())
            })
            .clone()
    }

    /// まだアイコンが無ければ作る（コピーを記録するときに呼ぶ）
    pub fn ensure_icon(&self, app_id: &str, app_path: Option<&str>) {
        if app_id.is_empty() || self.icon_path(Some(app_id)).is_some() {
            return;
        }
        let Some(app_path) = app_path else { return };
        let out = self.icons_dir.join(crate::source_app::icon_file_name(app_id));
        if crate::source_app::export_icon(app_path, &out) {
            self.icons
                .lock()
                .unwrap()
                .insert(app_id.to_string(), Some(out.to_string_lossy().into_owned()));
        }
    }

    pub fn update_settings(&self, f: impl FnOnce(&mut Settings)) -> Settings {
        let mut s = self.settings.write().unwrap();
        f(&mut s);
        let _ = self.settings_file.save(&s);
        s.clone()
    }
}

pub fn remove_files(files: Leftovers) {
    for f in files {
        let _ = std::fs::remove_file(f);
    }
}

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// 履歴は本人だけが読めるようにする（macOS）。Windows は %APPDATA% の ACL に従う。
fn restrict_permissions(path: &std::path::Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = if path.is_dir() { 0o700 } else { 0o600 };
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode));
    }
    #[cfg(not(unix))]
    let _ = path;
}
