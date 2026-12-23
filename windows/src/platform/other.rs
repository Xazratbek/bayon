//! Not Windows: enough to build the app and look at its windows.

use std::sync::mpsc::Sender;

use crate::dictation::Msg;
use crate::trigger::Key;

pub fn only_one() -> bool {
    true
}
pub fn watch_keys(_: Sender<Msg>) {}
pub fn listen_for(_: Key) {}
pub fn set_recording(_: bool) {}
pub fn hide_alt() {}
pub fn let_go(_: Key) {}
pub fn type_text(erase: usize, text: &str) {
    println!("type: -{erase} {text:?}");
}
pub fn copy(text: &str) {
    println!("copy: {text:?}");
}
pub fn front() -> isize {
    1
}
pub fn bring_back(_: isize) {}
pub fn tick() {}
pub fn show_overlay(_: &slint::Window, _: bool) {}
pub fn hide_overlay(_: &slint::Window) {}
pub fn focus(_: &slint::Window) {}
pub fn open(target: &str) {
    println!("open: {target}");
}
pub fn starts_with_windows() -> bool {
    false
}
pub fn start_with_windows(_: bool) {}
pub fn newest_release() -> Option<String> {
    None
}
