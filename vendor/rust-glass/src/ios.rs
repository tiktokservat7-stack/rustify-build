//! iOS platform services: pasteboard, browser links and the audio session.

use objc2::rc::Retained;
use objc2_foundation::{MainThreadMarker, NSString, NSURL};
use objc2_ui_kit::{UIApplication, UIPasteboard};

/// Puts `text` on the system pasteboard. Returns `false` when it fails.
pub(crate) fn copy_text(text: &str) -> bool {
    if MainThreadMarker::new().is_none() {
        return false;
    }
    let text = NSString::from_str(text);
    let pasteboard: Retained<UIPasteboard> = UIPasteboard::generalPasteboard();
    unsafe { pasteboard.setString(Some(&text)) };
    true
}

/// Reads text from the system pasteboard.
pub(crate) fn paste_text() -> Option<String> {
    MainThreadMarker::new()?;
    let pasteboard: Retained<UIPasteboard> = UIPasteboard::generalPasteboard();
    let text: Option<Retained<NSString>> = unsafe { pasteboard.string() };
    text.map(|t| t.to_string())
}

/// Opens a web address in the default browser.
pub(crate) fn open_url(url: &str) -> std::io::Result<()> {
    let Some(mtm) = MainThreadMarker::new() else {
        return Err(std::io::Error::other("not on the main thread"));
    };
    let app = UIApplication::sharedApplication(mtm);
    let string = NSString::from_str(url);
    let url =
        NSURL::URLWithString(&string).ok_or_else(|| std::io::Error::other("invalid address"))?;
    #[allow(deprecated)]
    if app.openURL(&url) {
        Ok(())
    } else {
        Err(std::io::Error::other("the system could not open the address"))
    }
}

/// Music keeps playing with the silent switch on: use the playback audio
/// category instead of the default ambient one.
pub fn configure_audio() {
    use objc2_avf_audio::{AVAudioSession, AVAudioSessionCategoryPlayback};
    unsafe {
        let session = AVAudioSession::sharedInstance();
        if let Some(category) = AVAudioSessionCategoryPlayback {
            let _ = session.setCategory_error(category);
        }
        let _ = session.setActive_error(true);
    }
}
