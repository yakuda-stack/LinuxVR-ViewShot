pub mod trim;
pub mod meme;

use crate::ui::AppWindow;

pub fn setup(window: &AppWindow) {
    trim::setup(window);
    meme::setup(window);
}
