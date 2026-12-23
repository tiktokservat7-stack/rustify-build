//! iOS entry point, called from `main` in the app bundle.

pub fn main() {
    // The app sandbox home; settings, the session and the audio cache stay
    // inside the app's own Library folder.
    if let Ok(home) = std::env::var("HOME") {
        let dir = std::path::PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("rustify");
        let _ = std::fs::create_dir_all(&dir);
        rustify_core::user_data::set_data_dir(dir);
    }
    rust_glass::configure_audio();
    crate::native::tune_allocator();
    let _ = crate::i18n::init_for_launch();
    if let Err(error) = crate::run_app() {
        crate::report_startup_error(&error);
    }
}
