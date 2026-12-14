use crate::ui::{AppWindow, Nav};
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{ComponentHandle, PhysicalSize, Rgb8Pixel};
use std::rc::Rc;

struct Headless(Rc<MinimalSoftwareWindow>);

impl Platform for Headless {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}

thread_local! {
    static WINDOW: Rc<MinimalSoftwareWindow> = {
        let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        slint::platform::set_platform(Box::new(Headless(window.clone()))).ok();
        window
    };
}

pub fn render(width: u32, height: u32) -> image::RgbImage {
    WINDOW.with(|window| {
        window.set_size(PhysicalSize::new(width, height));
        slint::platform::update_timers_and_animations();
        window.request_redraw();
        let mut buffer = vec![Rgb8Pixel::default(); (width * height) as usize];
        window.draw_if_needed(|renderer| {
            renderer.render(&mut buffer, width as usize);
        });
        let raw: Vec<u8> = buffer.iter().flat_map(|p| [p.r, p.g, p.b]).collect();
        image::RgbImage::from_raw(width, height, raw).unwrap()
    })
}

pub fn app_window(lang: &str, mode: &str) -> AppWindow {
    WINDOW.with(|_| ());
    let window = AppWindow::new().unwrap();
    crate::app::init(&window, lang, mode);
    window.show().unwrap();
    window
}

pub fn shot(window: &AppWindow, page: i32, name: &str) -> Option<std::path::PathBuf> {
    window.global::<Nav>().set_page(page);
    let dir = std::env::var_os("VIEWSHOT_SHOTS")?;
    let path = std::path::Path::new(&dir).join(format!("{name}.png"));
    render(1200, 780).save(&path).ok()?;
    Some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_pages_render() {
        for (lang, mode) in [("de", "dark"), ("en", "light")] {
            let window = app_window(lang, mode);
            for (i, page) in ["main", "gallery", "converter", "editor", "options"].iter().enumerate() {
                shot(&window, i as i32, &format!("{page}_{lang}_{mode}"));
                let img = render(400, 300);
                assert_eq!(img.dimensions(), (400, 300));
            }
            window.hide().ok();
        }
    }
}
