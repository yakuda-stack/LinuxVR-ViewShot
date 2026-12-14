use crate::ui::AppWindow;

pub mod converter;
pub mod editor;
pub mod gallery;
pub mod main_page;
pub mod options;

pub fn setup(window: &AppWindow) {
    main_page::setup(window);
    gallery::setup(window);
    converter::setup(window);
    editor::setup(window);
    options::setup(window);
}
