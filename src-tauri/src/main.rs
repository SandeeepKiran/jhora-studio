// Release builds: do not open a console window next to the app window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! The desktop start point. All the frame code is in `lib.rs`, so that the Android and iOS builds can use it too.

fn main() {
    jhora_studio_lib::run();
}
