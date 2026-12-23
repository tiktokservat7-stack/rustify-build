//! iOS entry point, called from `main` in the app bundle.

pub fn main() {
    // Settings, the session and the audio cache live in the app's own Library
    // folder (see `user_data::data_dir`).
    rust_glass::configure_audio();
    crate::native::tune_allocator();
    let _ = crate::i18n::init_for_launch();
    if let Err(error) = crate::run_app() {
        crate::report_startup_error(&error);
    }
}
