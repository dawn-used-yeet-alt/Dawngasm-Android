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

#[cfg(target_os = "android")]
static ANDROID_APP: std::sync::OnceLock<winit::platform::android::activity::AndroidApp> =
    std::sync::OnceLock::new();

/// Shows or hides the Android soft keyboard when an egui `TextEdit` gains or loses focus.
pub fn set_soft_keyboard_visible(visible: bool) {
    #[cfg(target_os = "android")]
    if let Some(app) = ANDROID_APP.get() {
        if visible {
            app.show_soft_input(true);
        } else {
            app.hide_soft_input(true);
        }
    }
    #[cfg(not(target_os = "android"))]
    let _ = visible;
}

/// Android `NativeActivity` entry point.
#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("Dawngasm"),
    );
    std::panic::set_hook(Box::new(|info| {
        log::error!("Dawngasm panic: {info}");
    }));
    log::info!("Starting Dawngasm on Android");
    let _ = ANDROID_APP.set(app.clone());

    let mut options = eframe::NativeOptions {
        persistence_path: app
            .internal_data_path()
            .map(|p| p.join("eframe_state.ron")),
        android_app: Some(app),
        ..Default::default()
    };
    options.renderer = eframe::Renderer::Wgpu;
    options.wgpu_options.wgpu_setup = eframe::egui_wgpu::WgpuSetup::CreateNew(
        eframe::egui_wgpu::WgpuSetupCreateNew {
            instance_descriptor: eframe::wgpu::InstanceDescriptor {
                backends: eframe::wgpu::Backends::PRIMARY | eframe::wgpu::Backends::GL,
                ..Default::default()
            },
            ..Default::default()
        },
    );

    if let Err(err) = eframe::run_native(
        "Dawngasm",
        options,
        Box::new(|cc| Ok(Box::new(DawngasmApp::new(cc)))),
    ) {
        log::error!("eframe::run_native failed: {err}");
    }
}
