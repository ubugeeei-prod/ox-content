//! Entry points for a native host that owns its application lifecycle.
use super::{Markdown, MarkdownView};
use gpui::{App, AppContext, WindowOptions};

fn open(cx: &mut App, document: Markdown) {
    if let Err(error) =
        cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| MarkdownView::new(document)))
    {
        eprintln!("Failed to open Markdown view: {error}");
    }
}

/// Call on the main thread from the iOS app delegate. The host forwards
/// display-link, input and application events to gpui_mobile::ios::ffi.
#[cfg(target_os = "ios")]
pub fn run_ios(document: Markdown) {
    use gpui_mobile::ios::ffi;
    ffi::set_app_callback(Box::new(move |cx| open(cx, document)));
    ffi::run_app();
}

/// Call once from the NativeActivity android_main entry point.
#[cfg(target_os = "android")]
pub fn run_android(app: android_activity::AndroidApp, document: Markdown) {
    use gpui_mobile::android::jni;
    jni::init_platform(&app);
    if let Some(platform) = jni::shared_platform() {
        gpui::Application::with_platform(platform.into_rc()).run(move |cx| open(cx, document));
    }
}
