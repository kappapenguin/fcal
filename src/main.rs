#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(target_os = "windows")]
fn main() {
    fcal_core::run_desktop();
}

#[cfg(not(target_os = "windows"))]
fn main() {}
