pub mod trim;
pub mod meme;

use crate::ui::AppWindow;

pub fn needs_changed(window: &AppWindow) {
    trim::needs_changed(window);
    meme::needs_changed(window);
}

pub fn setup(window: &AppWindow) {
    trim::setup(window);
    meme::setup(window);
}
