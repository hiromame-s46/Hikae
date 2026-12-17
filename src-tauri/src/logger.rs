//! 依存なしの最小ロガー（標準エラーへ出力）。開発時は info、配布版は warn 以上。
use log::{Level, LevelFilter, Log, Metadata, Record};

struct StderrLogger;

impl Log for StderrLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.target().starts_with("hikae") && metadata.level() <= max_level()
    }
    fn log(&self, record: &Record) {
        if self.enabled(record.metadata()) {
            eprintln!("[hikae {}] {}", record.level(), record.args());
        }
    }
    fn flush(&self) {}
}

fn max_level() -> Level {
    if cfg!(debug_assertions) { Level::Info } else { Level::Warn }
}

pub fn init() {
    static LOGGER: StderrLogger = StderrLogger;
    if log::set_logger(&LOGGER).is_ok() {
        log::set_max_level(LevelFilter::Info);
    }
}
