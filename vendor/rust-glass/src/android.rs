//! Android platform services: clipboard, browser intents and the Activity
//! handle shared by the window host.

use jni::{
    Env, JavaVM,
    errors::Result as JResult,
    objects::{JObject, JString, Reference},
    sys::jobject,
};
use std::sync::OnceLock;
use winit::platform::android::activity::AndroidApp;

static APP: OnceLock<AndroidApp> = OnceLock::new();

pub(crate) fn set_app(app: AndroidApp) {
    let _ = APP.set(app);
}

/// Runs `f` on the current thread attached to the JVM with the Activity object.
/// Returns `None` when no Activity is available yet.
fn with_activity<F, R>(f: F) -> Option<JResult<R>>
where
    F: for<'j> FnOnce(&mut Env<'j>, &JObject<'j>) -> JResult<R>,
{
    let app = APP.get()?;
    // SAFETY: android-activity keeps the JavaVM alive for the whole process,
    // and the Activity reference is valid while android_main is running.
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let raw = app.activity_as_ptr() as jobject;
    let attached = vm.attach_current_thread(|env: &mut Env<'_>| -> JResult<JResult<R>> {
        // SAFETY: the Activity jobject comes from android-activity and is valid
        // for as long as the native activity exists.
        let activity = unsafe { JObject::from_raw(env, raw) };
        Ok(f(env, &activity))
    });
    Some(match attached {
        Ok(result) => result,
        Err(e) => Err(e),
    })
}

/// Writes a line to logcat (priority as in `android.util.Log`, for example
/// 4 for info and 6 for error). Falls back to stderr before the app is ready.
pub fn logcat(priority: i32, message: &str) {
    let logged = with_activity(|env, _| {
        let tag = env.new_string("Rustify")?;
        let msg = env.new_string(message)?;
        env.call_static_method(
            jni::jni_str!("android/util/Log"),
            jni::jni_str!("println"),
            jni::jni_sig!("(ILjava/lang/String;Ljava/lang/String;)I"),
            &[
                jni::objects::JValue::Int(priority),
                (&tag).into(),
                (&msg).into(),
            ],
        )?;
        Ok(())
    });
    if !logged.is_some_and(|r| r.is_ok()) {
        eprintln!("{message}");
    }
}

fn clipboard<'j>(env: &mut Env<'j>, activity: &JObject<'j>) -> JResult<JObject<'j>> {
    let service = env.new_string("clipboard")?;
    let manager = env
        .call_method(
            activity,
            jni::jni_str!("getSystemService"),
            jni::jni_sig!("(Ljava/lang/String;)Ljava/lang/Object;"),
            &[(&service).into()],
        )?
        .l()?;
    Ok(manager)
}

/// Puts `text` on the Android clipboard. Returns `false` if it could not be set.
pub(crate) fn copy_text(text: &str) -> bool {
    with_activity(|env, activity| {
        let text = env.new_string(text)?;
        let manager = clipboard(env, activity)?;
        let clip = env
            .call_static_method(
                jni::jni_str!("android/content/ClipData"),
                jni::jni_str!("newPlainText"),
                jni::jni_sig!(
                    "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/ClipData;"
                ),
                &[(&text).into(), (&text).into()],
            )?
            .l()?;
        env.call_method(
            &manager,
            jni::jni_str!("setPrimaryClip"),
            jni::jni_sig!("(Landroid/content/ClipData;)V"),
            &[(&clip).into()],
        )?;
        Ok(())
    })
    .is_some_and(|r| r.is_ok())
}

/// Reads text from the Android clipboard.
pub(crate) fn paste_text() -> Option<String> {
    with_activity(|env, activity| {
        let manager = clipboard(env, activity)?;
        let clip = env
            .call_method(
                &manager,
                jni::jni_str!("getPrimaryClip"),
                jni::jni_sig!("()Landroid/content/ClipData;"),
                &[],
            )?
            .l()?;
        if clip.is_null() {
            return Ok(None);
        }
        let item = env
            .call_method(
                &clip,
                jni::jni_str!("getItemAt"),
                jni::jni_sig!("(I)Landroid/content/ClipData$Item;"),
                &[0i32.into()],
            )?
            .l()?;
        if item.is_null() {
            return Ok(None);
        }
        let chars = env
            .call_method(
                &item,
                jni::jni_str!("coerceToText"),
                jni::jni_sig!("(Landroid/content/Context;)Ljava/lang/CharSequence;"),
                &[activity.into()],
            )?
            .l()?;
        if chars.is_null() {
            return Ok(None);
        }
        let string = env
            .call_method(
                &chars,
                jni::jni_str!("toString"),
                jni::jni_sig!("()Ljava/lang/String;"),
                &[],
            )?
            .l()?;
        if string.is_null() {
            return Ok(None);
        }
        let string = unsafe { JString::from_raw(env, string.into_raw()) };
        Ok(Some(string.try_to_string(env)?))
    })
    .and_then(Result::ok)
    .flatten()
}

/// Opens a web address in the browser through an Android `ACTION_VIEW` intent.
pub(crate) fn open_url(url: &str) -> std::io::Result<()> {
    let opened = with_activity(|env, activity| {
        let url = env.new_string(url)?;
        let uri = env
            .call_static_method(
                jni::jni_str!("android/net/Uri"),
                jni::jni_str!("parse"),
                jni::jni_sig!("(Ljava/lang/String;)Landroid/net/Uri;"),
                &[(&url).into()],
            )?
            .l()?;
        let action = env.new_string("android.intent.action.VIEW")?;
        let intent = env
            .new_object(
                jni::jni_str!("android/content/Intent"),
                jni::jni_sig!("(Ljava/lang/String;Landroid/net/Uri;)V"),
                &[(&action).into(), (&uri).into()],
            )?;
        env.call_method(
            &intent,
            jni::jni_str!("addFlags"),
            jni::jni_sig!("(I)Landroid/content/Intent;"),
            &[0x1000_0000i32.into()],
        )?;
        env.call_method(
            activity,
            jni::jni_str!("startActivity"),
            jni::jni_sig!("(Landroid/content/Intent;)V"),
            &[(&intent).into()],
        )?;
        Ok(())
    });
    match opened {
        Some(Ok(())) => Ok(()),
        Some(Err(e)) => Err(std::io::Error::other(e.to_string())),
        None => Err(std::io::Error::other("the Android activity is not available")),
    }
}
