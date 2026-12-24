//! Cross-platform library entry point for Dawngasm (Windows, Linux, macOS, iOS, Android).

pub mod anim;
pub mod icons;
pub mod theme;
pub mod ui;

pub use ui::DawngasmApp;

/// Runs the native desktop window (Windows, Linux, macOS).
pub fn run_desktop() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Dawngasm")
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([360.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Dawngasm",
        options,
        Box::new(|cc| Ok(Box::new(DawngasmApp::new(cc)))),
    )
}

/// Android `NativeActivity` entry point.
#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Dawngasm",
        options,
        Box::new(|cc| Ok(Box::new(DawngasmApp::new(cc)))),
    );
}
