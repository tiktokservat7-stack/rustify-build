//! Android entry point: runs Rustify inside a `NativeActivity`.

use rust_glass::winit::platform::android::activity::AndroidApp;

/// Sends `log` records to logcat, visible with `adb logcat -s Rustify`.
struct Logger;

impl log::Log for Logger {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= log::Level::Info
    }

    fn log(&self, record: &log::Record<'_>) {
        if self.enabled(record.metadata()) {
            let priority = match record.level() {
                log::Level::Error => 6,
                log::Level::Warn => 5,
                log::Level::Info => 4,
                log::Level::Debug => 3,
                log::Level::Trace => 2,
            };
            rust_glass::logcat(priority, &format!("{}", record.args()));
        }
    }

    fn flush(&self) {}
}

static LOGGER: Logger = Logger;

pub fn main(app: AndroidApp) {
    let _ = log::set_logger(&LOGGER);
    log::set_max_level(log::LevelFilter::Info);
    // Android gives each app a private files directory; keep settings, the
    // session and the audio cache there instead of a home directory.
    if let Some(dir) = app.internal_data_path() {
        rustify_core::user_data::set_data_dir(dir.join("rustify"));
    }
    let config = app.config();
    if let Some(language) = config.language() {
        let locale = match config.country() {
            Some(country) if !country.is_empty() => format!("{language}_{country}"),
            _ => language,
        };
        // First launch picks the interface language from the system locale.
        std::env::set_var("LANG", locale);
    }
    crate::native::tune_allocator();
    let _ = crate::i18n::init_for_launch();
    if let Err(error) = crate::run_android_app(app) {
        crate::report_startup_error(&error);
    }
}
