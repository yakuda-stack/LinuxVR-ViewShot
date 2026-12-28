use super::shm::{self, Shared};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use viewshot_core::{convert, paths};

pub const FLAG: &str = "--mirror-switch";
pub const NOT_OPEN: i32 = 4;
pub const OVERLAY: &str = "watch";
pub const BUTTON_ID: &str = "btn_viewshot";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Source {
    #[default]
    Vr,
    Desktop,
}

impl Source {
    pub fn other(self) -> Source {
        match self {
            Source::Vr => Source::Desktop,
            Source::Desktop => Source::Vr,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Source::Vr => "vr",
            Source::Desktop => "desktop",
        }
    }

    fn from_name(name: &str) -> Option<Source> {
        [Source::Vr, Source::Desktop].into_iter().find(|s| s.name() == name)
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct State {
    pub source: Source,
    pub note: String,
    pub detail: String,
}

impl State {
    pub fn only(source: Source) -> State {
        State { source, ..State::default() }
    }
}

pub fn file() -> PathBuf {
    paths::state_dir().join("mirror_source.json")
}

pub fn load_from(file: &Path) -> State {
    let value: Value = std::fs::read_to_string(file).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let text = |key: &str| value[key].as_str().unwrap_or_default().to_string();
    State { source: Source::from_name(&text("source")).unwrap_or_default(), note: text("note"), detail: text("detail") }
}

pub fn save_to(file: &Path, state: &State) -> std::io::Result<()> {
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = file.with_extension(format!("tmp{}", std::process::id()));
    std::fs::write(&tmp, json!({"source": state.source.name(), "note": state.note, "detail": state.detail}).to_string())?;
    std::fs::rename(tmp, file)
}

pub fn load() -> State {
    load_from(&file())
}

pub fn save(state: &State) {
    if let Err(e) = save_to(&file(), state) {
        eprintln!("VR mirror: {}: {e}", file().display());
    }
}

pub fn mirror_open() -> bool {
    Shared::open(&shm::path()).is_some()
}

pub fn requested(args: &[String]) -> Option<Option<Source>> {
    let at = args.iter().skip(1).position(|a| a == FLAG)? + 1;
    Some(args.get(at + 1).and_then(|a| Source::from_name(a)))
}

pub fn run(wanted: Option<Source>) -> i32 {
    if !mirror_open() {
        eprintln!("VR mirror: not open (linuxvr-viewshot --mirror)");
        return NOT_OPEN;
    }
    let source = wanted.unwrap_or_else(|| load().source.other());
    save(&State::only(source));
    println!("{}", source.name());
    0
}

pub fn lamp(on: bool) {
    let Some(ctl) = convert::which("wayvrctl") else { return };
    std::thread::spawn(move || {
        Command::new(ctl)
            .args(["panel-modify", OVERLAY, BUTTON_ID, "set-sticky-state", if on { "1" } else { "0" }])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .ok();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flag_with_and_without_target() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(requested(&args(&["app"])), None);
        assert_eq!(requested(&args(&["app", "--mirror"])), None);
        assert_eq!(requested(&args(&["app", FLAG])), Some(None));
        assert_eq!(requested(&args(&["app", FLAG, "vr"])), Some(Some(Source::Vr)));
        assert_eq!(requested(&args(&["app", FLAG, "desktop"])), Some(Some(Source::Desktop)));
    }

    #[test]
    fn state_survives_and_defaults_to_vr() {
        let file = std::env::temp_dir().join(format!("vs-switch-{}/s.json", std::process::id()));
        assert_eq!(load_from(&file), State::default());
        let state = State { source: Source::Desktop, note: "a".into(), detail: "b \"c\"".into() };
        save_to(&file, &state).unwrap();
        assert_eq!(load_from(&file), state);
        std::fs::write(&file, "broken").unwrap();
        assert_eq!(load_from(&file).source, Source::Vr);
        std::fs::remove_dir_all(file.parent().unwrap()).ok();
    }
}
