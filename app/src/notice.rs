use crate::prompt::{self, INFO};
use crate::texts;
use crate::ui::{AppWindow, Texts};
use slint::ComponentHandle;
use viewshot_core::notice::{self, Notice};
use viewshot_core::settings;

pub const SEEN_KEY: &str = "notice_seen";

pub fn maybe_show(window: &AppWindow) {
    let seen = settings::load_ui().s(SEEN_KEY);
    let weak = window.as_weak();
    std::thread::spawn(move || {
        if let Some(n) = notice::pending(&seen) {
            let _ = weak.upgrade_in_event_loop(move |w| show(&w, n));
        }
    });
}

pub fn show(window: &AppWindow, n: Notice) {
    let lang = window.global::<Texts>().get_lang().to_string();
    let link = n.safe_link().map(str::to_string);
    let mut buttons = vec![texts::t("notice_ok", &lang)];
    if link.is_some() {
        let label = n.button(&lang);
        buttons.push(if label.is_empty() { texts::t("notice_more", &lang) } else { label });
    }
    let id = n.id.clone();
    prompt::ask(window, INFO, n.title(&lang), n.text(&lang), buttons, move |_, i| {
        settings::update_file(&settings::ui_file(), &[(SEEN_KEY, id.into())]).ok();
        if let (1, Some(url)) = (i, link) {
            std::process::Command::new("xdg-open").arg(url).spawn().ok();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::Prompt;

    #[test]
    fn shows_with_link_button() {
        let w = crate::shots::app_window("de", "dark");
        prompt::clear();
        let n = notice::parse(include_str!("../../notice.json")).unwrap();
        show(&w, n);
        let p = w.global::<Prompt>();
        assert!(p.get_open());
        assert_eq!(p.get_main_button(), texts::t("notice_ok", "de").as_str());
        prompt::clear();
        w.hide().ok();
    }
}
