pub mod general;
pub mod mirror;
pub mod shot;
pub mod vr;
pub mod translation;

use crate::ui::AppWindow;

pub fn setup(window: &AppWindow) {
    general::setup(window);
    shot::setup(window);
    vr::setup(window);
    mirror::setup(window);
    translation::setup(window);
}

pub fn needs_changed(window: &AppWindow) {
    translation::needs_changed(window);
}
