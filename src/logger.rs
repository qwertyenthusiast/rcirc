use log::{Log, Level, Record, Metadata, set_max_level, LevelFilter};
use liso::{liso, OutputOnly};

/// Simple implementation of a `log`-based logger, stylized for special IRC messages.
pub struct Logger(OutputOnly);

impl Logger {
    pub fn new(out: OutputOnly) -> Self {
        set_max_level(LevelFilter::Trace);
        Self(out)
    }
}

impl Log for Logger {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &Record<'_>) {
        match record.level() {
            Level::Trace => {
                self.0.println(liso!(bg = magenta, format!("<{}:{}> {}", record.file().unwrap_or("?"), record.line().unwrap_or(0), record.args()), reset))
            }
            Level::Debug => {
                self.0.println(liso!(bg = magenta, format!("<#> {}", record.args()), reset))
            }
            Level::Info => {
                self.0.println(liso!(bg = blue, fg = black, format!("<i> {}", record.args()), reset))
            }
            Level::Warn => {
                self.0.println(liso!(bg = yellow, format!("<?> {}", record.args()), reset))
            }
            Level::Error => {
                self.0.println(liso!(bg = red, format!("<!> {}", record.args()), reset))
            }
        }
    }

    fn flush(&self) { }
}
