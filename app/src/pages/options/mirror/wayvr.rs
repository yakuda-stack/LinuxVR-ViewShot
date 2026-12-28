use super::super::shot::layer::Watcher;
use crate::ui::{AppWindow, Nav, OptionsState, WayvrButton, WayvrRow, WayvrState, WayvrZone};
use crate::wayvr::{self, Button, Clock, Design, Found, Problem, Target, Watch};
use slint::{ComponentHandle, Image, ModelRc, Timer, TimerMode, VecModel};
use std::cell::RefCell;
use std::time::Duration;
use viewshot_core::actions;

const CHECK: Duration = Duration::from_secs(1);
const OPTIONS_PAGE: i32 = 4;
const MIRROR_TAB: i32 = 4;

macro_rules! icons {
    ($($name:literal),*) => {
        &[$(($name, include_bytes!(concat!("../../../../ui/icons/wayvr/", $name, ".svg")))),*]
    };
}

const ICONS: &[(&str, &[u8])] = icons!(
    "wayvr_dashboard_mono",
    "edit",
    "keyboard",
    "recenter",
    "fix-floor",
    "previous",
    "play_pause",
    "next",
    "volume_down",
    "volume_up",
    "chat"
);

const NAMES: [(&str, &str); 5] = [
    ("::DashToggle", "wayvr_name_dashboard"),
    ("::EditToggle", "wayvr_name_edit"),
    ("::OverlayToggle kbd", "wayvr_name_keyboard"),
    ("::PlayspaceRecenter", "wayvr_name_recenter"),
    ("::PlayspaceFixFloor", "wayvr_name_floor"),
];

thread_local! {
    static WATCH: Timer = Timer::default();
    static SHOWN: RefCell<Option<Found>> = const { RefCell::new(None) };
}

pub fn setup(window: &AppWindow) {
    let watcher = Watcher::new(vec![Watch::of_user().file]);
    window.global::<WayvrState>().set_code(wayvr::button(&wayvr::command(), 2).into());
    connect(window);
    refresh(window);
    let weak = window.as_weak();
    let minute = RefCell::new(minute_now());
    WATCH.with(|t| {
        t.start(TimerMode::Repeated, CHECK, move || {
            let Some(w) = weak.upgrade() else { return };
            let open = w.global::<Nav>().get_page() == OPTIONS_PAGE && w.global::<OptionsState>().get_tab() == MIRROR_TAB;
            let new_minute = open && minute.replace(minute_now()) != minute_now();
            if watcher.changed() || new_minute {
                refresh(&w);
            }
        })
    });
}

fn minute_now() -> String {
    chrono::Local::now().format("%H:%M").to_string()
}

fn refresh(window: &AppWindow) {
    let weak = window.as_weak();
    std::thread::spawn(move || {
        let found = Watch::of_user().find();
        weak.upgrade_in_event_loop(move |w| apply(&w, found)).ok();
    });
}

fn connect(window: &AppWindow) {
    let state = window.global::<WayvrState>();
    let weak = window.as_weak();
    state.on_install(move || {
        let Some(w) = weak.upgrade() else { return };
        let state = w.global::<WayvrState>();
        let Some(target) = Target::from_parts(state.get_kind(), usize::try_from(state.get_index()).unwrap_or(0)) else { return };
        let watch = Watch::of_user();
        let now = watch.find();
        let same = SHOWN.with(|s| s.borrow().as_ref().is_some_and(|s| s.buttons == now.buttons));
        if !same {
            apply(&w, now);
            return note(&w, "wayvr_reloaded", "", false);
        }
        report(&w, "wayvr_installed", watch.install(&target, &wayvr::command()));
    });
    let weak = window.as_weak();
    state.on_undo(move || {
        if let Some(w) = weak.upgrade() {
            report(&w, "wayvr_removed", Watch::of_user().undo());
        }
    });
    let weak = window.as_weak();
    state.on_copy(move || {
        let Some(w) = weak.upgrade() else { return };
        let copied = actions::copy_text(&w.global::<WayvrState>().get_code());
        note(&w, if copied { "wayvr_copied" } else { "wayvr_copy_failed" }, "", copied);
    });
}

fn report(window: &AppWindow, done: &str, result: Result<(), Problem>) {
    apply(window, Watch::of_user().find());
    match result {
        Ok(()) => note(window, done, "", true),
        Err(Problem::NoDesign) => note(window, "wayvr_no_design", "", false),
        Err(Problem::NoPlace) => note(window, "wayvr_no_place", "", false),
        Err(Problem::Changed) => note(window, "wayvr_changed", "", false),
        Err(Problem::Io(e)) => note(window, "wayvr_failed", &e, false),
    }
}

fn note(window: &AppWindow, key: &str, detail: &str, good: bool) {
    let state = window.global::<WayvrState>();
    state.set_note(key.into());
    state.set_detail(detail.into());
    state.set_good(good);
}

fn shown_button(index: usize, button: &Button) -> WayvrButton {
    let key = NAMES.iter().find(|(action, _)| *action == button.action).map(|(_, key)| *key);
    let icon = ICONS.iter().find(|(name, _)| *name == button.icon).and_then(|(_, data)| Image::load_from_svg_data(data).ok());
    WayvrButton {
        index: index as i32,
        key: key.unwrap_or("wayvr_name_none").into(),
        name: if key.is_some() { "" } else { button.name.as_str() }.into(),
        action: button.action.as_str().into(),
        has_icon: icon.is_some(),
        icon: icon.unwrap_or_default(),
        important: button.important(),
    }
}

fn model<T: Clone + 'static>(items: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(items))
}

fn rows(buttons: &[Button], in_clock: bool) -> ModelRc<WayvrRow> {
    let mut rows: Vec<(usize, Vec<WayvrButton>)> = Vec::new();
    for (i, button) in buttons.iter().enumerate().filter(|(_, b)| b.in_clock == in_clock) {
        let group = if in_clock { button.row } else { 0 };
        match rows.last_mut().filter(|(row, _)| *row == group) {
            Some((_, list)) => list.push(shown_button(i, button)),
            None => rows.push((group, vec![shown_button(i, button)])),
        }
    }
    model(rows.into_iter().map(|(_, list)| WayvrRow { buttons: model(list) }).collect())
}

fn apply_clock(window: &AppWindow, clock: &Clock) {
    let state = window.global::<WayvrState>();
    state.set_time(clock.time.as_str().into());
    state.set_date(clock.date.as_str().into());
    state.set_zones(model(
        clock.zones.iter().map(|z| WayvrZone { name: z.name.as_str().into(), time: z.time.as_str().into() }).collect(),
    ));
}

pub fn apply(window: &AppWindow, found: Found) {
    let state = window.global::<WayvrState>();
    apply_clock(window, &found.clock);
    let same = SHOWN.with(|s| {
        s.borrow().as_ref().is_some_and(|s| Found { clock: found.clock.clone(), ..s.clone() } == found)
    });
    if same {
        return;
    }
    state.set_asking(false);
    state.set_kind(0);
    state.set_index(0);
    state.set_design(match found.design {
        Design::Unknown => 0,
        Design::Standard => 1,
        Design::Cubee => 2,
    });
    state.set_installed(found.installed);
    state.set_code(wayvr::button(&wayvr::command(), found.version).into());
    state.set_buttons(model(found.buttons.iter().enumerate().map(|(i, b)| shown_button(i, b)).collect()));
    state.set_clock_rows(rows(&found.buttons, true));
    state.set_bottom_rows(rows(&found.buttons, false));
    state.set_last_bottom(found.buttons.iter().rposition(|b| !b.in_clock).map_or(-1, |i| i as i32));
    let target = if found.installed { found.target.clone() } else { found.suggestion() };
    if let Some(target) = target.filter(|t| t.index() < found.buttons.len()) {
        state.set_index(target.index() as i32);
        state.set_kind(target.kind());
    }
    SHOWN.with(|s| *s.borrow_mut() = Some(found));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shots::{app_window, render};
    use crate::texts;
    use crate::wayvr::tests::{put, watch, CUBEE, STANDARD};
    use slint::Model;

    const FOREIGN: &str = r#"<layout version="2"><elements><div>
      <Button _press="::OverlayToggle kbd" /><Button _press="::EditToggle" />
      <Button tooltip_str="Lauter" _press="::ShellExec wpctl set-volume @DEFAULT_SINK@ .05+" />
      <Button tooltip_str="Open Chatbox" _press="::OscSend /chatbox/input" /><Button _press="::ShellExec mein-skript.sh" />
    </div></elements></layout>"#;

    #[test]
    fn every_text_exists() {
        for key in [
            "wayvr_installed", "wayvr_removed", "wayvr_copied", "wayvr_copy_failed", "wayvr_no_design", "wayvr_no_place",
            "wayvr_changed", "wayvr_failed", "wayvr_reloaded", "wayvr_name_none", "wayvr_pick_replace", "wayvr_pick_beside",
            "wayvr_pick_above", "wayvr_pick_left", "wayvr_pick_under", "wayvr_pick_none",
        ] {
            assert!(texts::has(key), "{key}");
        }
        assert!(NAMES.iter().all(|(_, key)| texts::has(key)));
    }

    #[test]
    fn watch_and_list() {
        let (dir, watch) = watch("ui");
        std::fs::create_dir_all(dir.join("conf.d")).unwrap();
        std::fs::write(dir.join("conf.d/tz.yaml"), "timezones:\n- America/New_York\n- Europe/London\n").unwrap();
        for (name, lang, mode, xml, design, kind) in [
            ("cubee", "de", "dark", CUBEE, 2, 1),
            ("standard", "en", "light", STANDARD, 1, 2),
            ("list", "de", "dark", FOREIGN, 0, 0),
            ("code", "fr", "dark", "<layout/>", 0, 0),
        ] {
            let w = app_window(lang, mode);
            put(&watch, xml);
            apply(&w, watch.find());
            let state = w.global::<WayvrState>();
            assert_eq!((state.get_design(), state.get_kind()), (design, kind), "{name}");
            if name == "list" {
                assert_eq!(state.get_buttons().row_count(), 5);
                state.invoke_select(1, 0);
                assert!(state.get_replaces_important());
                state.set_asking(true);
            }
            if name == "cubee" {
                assert_eq!(state.get_clock_rows().row_count(), 2);
                assert_eq!(state.get_zones().row_count(), 2);
                assert!(state.get_buttons().iter().all(|b| b.has_icon));
                state.invoke_select(5, 0);
                apply(&w, watch.find());
                assert_eq!(state.get_kind(), 5);
                state.invoke_select(1, 5);
            }
            w.global::<OptionsState>().set_tab(MIRROR_TAB);
            w.global::<Nav>().set_page(OPTIONS_PAGE);
            if let Some(out) = std::env::var_os("VIEWSHOT_SHOTS") {
                render(1200, 1650).save(std::path::Path::new(&out).join(format!("wayvr_{name}.png"))).ok();
            }
            w.hide().ok();
        }
        std::fs::remove_dir_all(dir).ok();
    }
}
