#![allow(clippy::should_implement_trait, clippy::collapsible_str_replace)]

pub mod calc;
pub mod edit;
pub mod keys;
pub mod mathfmt;

#[cfg(target_os = "android")]
pub mod ui;

#[cfg(target_os = "windows")]
pub mod ui_lite;

#[cfg(target_os = "windows")]
pub fn run_desktop() {
    ui_lite::win32::run();
}

#[cfg(target_os = "android")]
mod android {
    use std::time::Instant;

    use eframe::egui;

    pub fn options() -> eframe::NativeOptions {
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([430.0, 820.0])
                .with_min_inner_size([330.0, 540.0])
                .with_title("fcal"),
            ..Default::default()
        }
    }

    pub fn android_main_entry(app: winit::platform::android::activity::AndroidApp) {
        android_logger::init_once(
            android_logger::Config::default().with_max_level(log::LevelFilter::Info),
        );
        let started = Instant::now();
        let mut options = options();
        options.android_app = Some(app);
        eframe::run_native(
            "fcal",
            options,
            Box::new(move |cc| Ok(Box::new(crate::ui::FcalApp::new(cc, started)))),
        )
        .expect("fcal failed to start");
    }
}

#[cfg(target_os = "android")]
#[allow(improper_ctypes_definitions)]
#[no_mangle]
pub extern "C" fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android::android_main_entry(app);
}
