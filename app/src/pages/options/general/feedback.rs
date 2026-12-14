use crate::pages::main_page::install::{self, Mode};
use crate::texts::{t, t_args};
use crate::ui::{AppWindow, FeedbackState, Texts};
use slint::{ComponentHandle, Weak};
use viewshot_core::feedback::{self, SendError};
use viewshot_core::paths;

fn state(w: &AppWindow) -> FeedbackState<'_> {
    w.global::<FeedbackState>()
}

fn lang(w: &AppWindow) -> String {
    w.global::<Texts>().get_lang().to_string()
}

pub fn install_kind(mode: Mode) -> &'static str {
    match mode {
        Mode::AppImage => "appimage",
        Mode::Source => "source",
        Mode::Package => "aur",
    }
}

pub fn kind_name(index: i32) -> &'static str {
    feedback::KINDS.get(index.max(0) as usize).copied().unwrap_or("other")
}

pub fn contact_name(index: i32) -> &'static str {
    feedback::CONTACT_TYPES.get(index.max(0) as usize).copied().unwrap_or("other")
}

pub fn problem_text(kind: i32, title: &str, text: &str, lang: &str) -> String {
    match feedback::check(kind_name(kind), title, text) {
        Ok(()) => String::new(),
        Err(p) => t(p.key(), lang),
    }
}

pub fn error_text(e: &SendError, lang: &str) -> String {
    t_args(e.key(), lang, &[("code", &e.detail()), ("e", &e.detail())])
}

pub fn logs_info(logs: &str, lang: &str) -> String {
    let files: Vec<&str> = feedback::LOG_NAMES.iter().copied().filter(|n| logs.contains(&format!("===== {n} ====="))).collect();
    if files.is_empty() {
        return t("feedback_logs_none", lang);
    }
    let n = logs.chars().count().min(feedback::MAX_LOGS).to_string();
    t_args("feedback_logs_info", lang, &[("n", &n), ("files", &files.join(", "))])
}

pub fn setup(window: &AppWindow) {
    let s = state(window);
    let weak = window.as_weak();
    s.on_problem(|kind, title, text, lang| problem_text(kind, &title, &text, &lang).into());
    s.on_show(super::on(&weak, show));
    s.on_close(super::on(&weak, |w| state(w).set_open(false)));
    s.on_send(super::on(&weak, send));
}

fn show(w: &AppWindow) {
    let s = state(w);
    s.set_status("".into());
    s.set_sending(false);
    s.set_sysinfo(s.get_kind() == 2);
    s.set_sysinfo_preview("…".into());
    s.set_logs_info("…".into());
    s.set_open(true);
    load_details(w.as_weak(), lang(w));
}

fn load_details(weak: Weak<AppWindow>, lang: String) {
    std::thread::spawn(move || {
        let preview = feedback::preview(&feedback::system_info(install_kind(install::current().mode)));
        let info = logs_info(&feedback::logs_in(&paths::state_dir()), &lang);
        weak.upgrade_in_event_loop(move |w| {
            let s = state(&w);
            s.set_sysinfo_preview(preview.into());
            s.set_logs_info(info.into());
        })
        .ok();
    });
}

fn send(w: &AppWindow) {
    let s = state(w);
    let lang = lang(w);
    let kind = kind_name(s.get_kind());
    let title = s.get_title().to_string();
    let text = s.get_text().to_string();
    if !s.get_consent() || feedback::check(kind, &title, &text).is_err() {
        return;
    }
    let name = s.get_name().to_string();
    let contacts = vec![
        (contact_name(s.get_contact_type()).to_string(), s.get_contact().to_string()),
        (contact_name(s.get_contact2_type()).to_string(), s.get_contact2().to_string()),
    ];
    let with_info = s.get_sysinfo();
    let with_logs = s.get_logs();
    s.set_sending(true);
    s.set_status_kind(0);
    s.set_status("".into());
    let weak = w.as_weak();
    std::thread::spawn(move || {
        let info = with_info.then(|| feedback::system_info(install_kind(install::current().mode)));
        let logs = with_logs.then(feedback::logs);
        let payload = feedback::build_payload(kind, &title, &text, &name, &contacts, info.as_deref(), logs.as_deref());
        let result = feedback::send(&payload);
        weak.upgrade_in_event_loop(move |w| finished(&w, result, &lang)).ok();
    });
}

fn finished(w: &AppWindow, result: Result<(), SendError>, lang: &str) {
    let s = state(w);
    s.set_sending(false);
    match result {
        Ok(()) => {
            s.set_status_kind(1);
            s.set_status(t("feedback_ok", lang).into());
            s.set_title("".into());
            s.set_text("".into());
            s.set_consent(false);
        }
        Err(e) => {
            s.set_status_kind(2);
            s.set_status(error_text(&e, lang).into());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shots::{app_window, render};
    use crate::ui::OptionsState;
    use std::path::Path;

    #[test]
    fn helpers() {
        assert_eq!(install_kind(Mode::Package), "aur");
        assert_eq!(kind_name(2), "bug");
        assert_eq!(kind_name(9), "other");
        assert_eq!(contact_name(1), "email");
        assert_eq!(problem_text(0, "ab", "0123456789", "en"), "Title: at least 3 characters.");
        assert_eq!(problem_text(2, "abc", "0123456789", "de"), "");
        assert_eq!(error_text(&SendError::Status(500), "en"), "✘  Sending failed (HTTP 500).");
        assert_eq!(error_text(&SendError::TooMany, "de"), "✘  Zu viele Berichte – bitte in einer Stunde nochmal versuchen.");
        assert_eq!(logs_info("", "en"), "No log files found – nothing will be attached.");
        assert!(logs_info("===== daemon.log =====\nx\n", "en").contains("daemon.log"));
        for key in ["feedback_btn", "feedback_consent", "feedback_err_502", "feedback_logs_info"] {
            assert!(crate::texts::has(key), "{key}");
        }
    }

    #[test]
    fn feedback_dialog_screenshots() {
        for (lang, mode) in [("de", "dark"), ("en", "light")] {
            let w = app_window(lang, mode);
            w.global::<OptionsState>().set_tab(0);
            crate::shots::shot(&w, 4, &format!("feedback_button_{lang}_{mode}"));
            let s = state(&w);
            s.invoke_show();
            assert!(s.get_open());
            s.set_sysinfo_preview("…".into());
            let dir = std::env::var_os("VIEWSHOT_SHOTS");
            if let Some(dir) = &dir {
                render(1200, 780).save(Path::new(dir).join(format!("feedback_empty_{lang}_{mode}.png"))).ok();
            }
            s.set_kind(2);
            s.set_sysinfo(true);
            s.set_title("VR-Panel bleibt leer".into());
            s.set_text("Nach dem Foto bleibt das Panel in VRChat leer, die Übersetzung kommt aber an.".into());
            s.set_name("Yakuda".into());
            s.set_contact("yakuda".into());
            s.set_logs(true);
            s.set_consent(true);
            s.set_sysinfo_preview(feedback::preview(&feedback::system_info("aur")).into());
            s.set_logs_info(logs_info("===== layer.log =====\nx\n===== daemon.log =====\ny\n", lang).into());
            if let Some(dir) = &dir {
                render(1200, 780).save(Path::new(dir).join(format!("feedback_bug_{lang}_{mode}.png"))).ok();
                render(1200, 1100).save(Path::new(dir).join(format!("feedback_bug_tall_{lang}_{mode}.png"))).ok();
            }
            s.invoke_close();
            assert!(!s.get_open());
            w.hide().ok();
        }
    }
}
