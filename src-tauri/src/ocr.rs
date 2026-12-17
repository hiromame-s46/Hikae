//! 画像の中の文字を読み取る（OCR）。OS に入っている文字認識を使い、端末の外へは何も送らない
//! （macOS: Vision、Windows: Windows.Media.Ocr）。
//!
//! 読み取りは別プロセス（`hikae --ocr <画像>`）で行う。文字認識のモデルは数十〜百 MB のメモリを使い、
//! 一度読み込むとプロセスが終わるまで残るため、常駐している本体では動かさない。
//! 別プロセスは優先度を下げて動かす（省電力）。
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub const ARG: &str = "--ocr";
const TIMEOUT: Duration = Duration::from_secs(30);

/// `hikae --ocr <画像>` として起動されたときの処理。読み取った文字を標準出力に書いて終わる。
/// それ以外の起動なら None（通常どおりアプリを起動する）。
pub fn run_helper() -> Option<i32> {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() != Some(std::ffi::OsStr::new(ARG)) {
        return None;
    }
    let Some(path) = args.next() else { return Some(2) };
    match recognize(Path::new(&path)) {
        Ok(text) => {
            use std::io::Write;
            let mut out = std::io::stdout().lock();
            let _ = out.write_all(tidy(&text).as_bytes());
            let _ = out.flush();
            Some(0)
        }
        Err(e) => {
            eprintln!("{e}");
            Some(1)
        }
    }
}

/// 本体から呼ぶ: 別プロセスで画像の文字を読み取る
pub fn recognize_in_helper(image: &Path) -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut cmd = helper_command(&exe);
    cmd.arg(ARG).arg(image).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| e.to_string())?;

    // 出力は別スレッドで読む（たくさん出てもパイプが詰まらないように）
    let mut stdout = child.stdout.take().ok_or("no stdout")?;
    let reader = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = stdout.read_to_string(&mut s);
        s
    });
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() > TIMEOUT => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("timed out".into());
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(e) => return Err(e.to_string()),
        }
    };
    let text = reader.join().unwrap_or_default();
    if status.success() {
        Ok(text.trim().to_string())
    } else {
        let mut err = String::new();
        if let Some(mut e) = child.stderr.take() {
            let _ = e.read_to_string(&mut err);
        }
        Err(format!("{status}: {}", err.trim()))
    }
}

#[cfg(target_os = "macos")]
fn helper_command(exe: &Path) -> Command {
    // QoS を utility に抑えて動かす（省電力コアを使い、前面の作業を邪魔しない）
    let taskpolicy = Path::new("/usr/sbin/taskpolicy");
    if taskpolicy.exists() {
        let mut c = Command::new(taskpolicy);
        c.args(["-c", "utility"]).arg(exe);
        c
    } else {
        Command::new(exe)
    }
}

#[cfg(windows)]
fn helper_command(exe: &Path) -> Command {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x0000_4000;
    let mut c = Command::new(exe);
    c.creation_flags(CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS);
    c
}

#[cfg(not(any(target_os = "macos", windows)))]
fn helper_command(exe: &Path) -> Command {
    Command::new(exe)
}

/// 日本語の文字の間に入った空白を詰める（Windows の OCR は「請 求 書」のように区切って返す）
fn tidy(text: &str) -> String {
    let wide = |c: char| crate::reading::is_kanji(c) || matches!(c, '\u{3040}'..='\u{30FF}' | '\u{FF01}'..='\u{FF60}' | '、' | '。');
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    for (i, &c) in chars.iter().enumerate() {
        if c == ' ' && i > 0 && i + 1 < chars.len() && wide(chars[i - 1]) && wide(chars[i + 1]) {
            continue;
        }
        out.push(c);
    }
    out.trim().to_string()
}

#[cfg(target_os = "macos")]
fn recognize(path: &Path) -> Result<String, String> {
    use objc2::rc::{autoreleasepool, Retained};
    use objc2::AllocAnyThread;
    use objc2_foundation::{NSArray, NSDictionary, NSString, NSURL};
    use objc2_vision::{VNImageRequestHandler, VNRecognizeTextRequest, VNRequest, VNRequestTextRecognitionLevel};

    autoreleasepool(|_| {
        let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
        let handler =
            unsafe { VNImageRequestHandler::initWithURL_options(VNImageRequestHandler::alloc(), &url, &NSDictionary::new()) };
        let request = VNRecognizeTextRequest::new();
        request.setRecognitionLevel(VNRequestTextRecognitionLevel::Accurate);
        request.setUsesLanguageCorrection(true);
        // 日本語は macOS 13 から。対応している言語だけを渡す（未対応の言語を渡すと失敗する）
        if let Ok(supported) = unsafe { request.supportedRecognitionLanguagesAndReturnError() } {
            let wanted: Vec<Retained<NSString>> = ["ja-JP", "en-US", "zh-Hans", "zh-Hant", "ko-KR"]
                .iter()
                .map(|l| NSString::from_str(l))
                .filter(|l| supported.containsObject(l))
                .collect();
            if !wanted.is_empty() {
                request.setRecognitionLanguages(&NSArray::from_retained_slice(&wanted));
            }
        }
        let as_request: &VNRequest = &request;
        handler
            .performRequests_error(&NSArray::from_slice(&[as_request]))
            .map_err(|e| e.localizedDescription().to_string())?;
        let lines: Vec<String> = request
            .results()
            .map(|results| {
                results
                    .iter()
                    .filter_map(|obs| obs.topCandidates(1).firstObject().map(|t| t.string().to_string()))
                    .collect()
            })
            .unwrap_or_default();
        Ok(lines.join("\n"))
    })
}

#[cfg(windows)]
fn recognize(path: &Path) -> Result<String, String> {
    use windows::core::HSTRING;
    use windows::Graphics::Imaging::BitmapDecoder;
    use windows::Media::Ocr::OcrEngine;
    use windows::Storage::{FileAccessMode, StorageFile};

    let run = || -> windows::core::Result<String> {
        crate::reading::init_winrt();
        let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(path.to_string_lossy().as_ref()))?.get()?;
        let stream = file.OpenAsync(FileAccessMode::Read)?.get()?;
        let decoder = BitmapDecoder::CreateAsync(&stream)?.get()?;
        let bitmap = decoder.GetSoftwareBitmapAsync()?.get()?;
        // 利用者の言語設定（日本語なら日本語）で読む
        let engine = OcrEngine::TryCreateFromUserProfileLanguages()?;
        let result = engine.RecognizeAsync(&bitmap)?.get()?;
        let mut lines = Vec::new();
        for line in result.Lines()? {
            lines.push(line.Text()?.to_string());
        }
        Ok(lines.join("\n"))
    };
    run().map_err(|e| e.to_string())
}

#[cfg(not(any(target_os = "macos", windows)))]
fn recognize(_path: &Path) -> Result<String, String> {
    Err("OCR is not supported on this platform".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tidy_joins_japanese_spacing() {
        assert_eq!(tidy("請 求 書 の 件"), "請求書の件");
        assert_eq!(tidy("Hello World"), "Hello World");
        assert_eq!(tidy(" 合計 1,200 円 "), "合計 1,200 円");
    }

    /// 実際に Vision で読めるか（画面に文字を描いた PNG を用意して確かめる）
    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "needs a sample image: HIKAE_OCR_SAMPLE=/path/to.png"]
    fn recognizes_sample_image() {
        let path = std::env::var("HIKAE_OCR_SAMPLE").unwrap();
        let text = recognize(Path::new(&path)).unwrap();
        println!("{text}");
        assert!(!text.is_empty());
    }
}
