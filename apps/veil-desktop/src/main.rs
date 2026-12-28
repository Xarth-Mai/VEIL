#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(windows)]
mod actions;
#[cfg(any(windows, test))]
mod data;
#[cfg(windows)]
mod native;
#[cfg(windows)]
mod paint;
fn main() {
    #[cfg(windows)]
    native::run();
    #[cfg(not(windows))]
    eprintln!("VEIL requires Windows 11 x64");
}
