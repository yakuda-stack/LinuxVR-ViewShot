mod clock;
mod xml;

use crate::mirror::switch::{BUTTON_ID, FLAG};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use viewshot_core::{convert, paths};
pub use clock::Clock;
pub use xml::{Button, Target};

const PROGRAM: &str = "linuxvr-viewshot";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Design {
    Unknown,
    Standard,
    Cubee,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Problem {
    NoDesign,
    NoPlace,
    Changed,
    Io(String),
}

impl From<std::io::Error> for Problem {
    fn from(e: std::io::Error) -> Self {
        Problem::Io(e.to_string())
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Record {
    target: Option<Target>,
    before: String,
    after: String,
    created: bool,
}

impl Record {
    fn load(file: &Path) -> Option<Record> {
        let value: Value = serde_json::from_str(&std::fs::read_to_string(file).ok()?).ok()?;
        let text = |key: &str| value[key].as_str().map(String::from);
        let number = |key: &str| value[key].as_u64().unwrap_or_default();
        Some(Record {
            target: Target::from_parts(number("kind") as i32, number("index") as usize),
            before: text("before")?,
            after: text("after").filter(|a| !a.is_empty())?,
            created: value["created"].as_bool()?,
        })
    }

    fn save(&self, file: &Path) -> std::io::Result<()> {
        let (kind, index) = self.target.as_ref().map_or((0, 0), |t| (t.kind(), t.index()));
        write(file, &json!({"kind": kind, "index": index, "before": self.before, "after": self.after, "created": self.created}).to_string())
    }

    fn undone(&self, xml: &str) -> Option<String> {
        (xml.matches(&self.after).count() == 1).then(|| xml.replacen(&self.after, &self.before, 1))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    pub design: Design,
    pub installed: bool,
    pub target: Option<Target>,
    pub version: u32,
    pub buttons: Vec<Button>,
    pub clock: Clock,
}

impl Found {
    pub fn suggestion(&self) -> Option<Target> {
        let chat = self.buttons.iter().position(|b| b.action.contains("/chatbox/input"));
        match self.design {
            Design::Unknown => None,
            Design::Cubee if chat.is_some() => chat.map(Target::Replace),
            _ => self.buttons.iter().rposition(|b| !b.in_clock).map(Target::Beside),
        }
    }
}

pub struct Watch {
    pub root: PathBuf,
    pub file: PathBuf,
    pub record: PathBuf,
    pub program: Option<PathBuf>,
}

impl Watch {
    pub fn of_user() -> Watch {
        let config = paths::config_dir();
        let root = config.parent().map(|p| p.join("wayvr")).unwrap_or_default();
        Watch {
            file: root.join("theme/gui/watch.xml"),
            record: config.join("wayvr_button.json"),
            program: convert::which("wayvr"),
            root,
        }
    }

    fn original(&self) -> (Option<String>, bool, Option<Target>) {
        match std::fs::read_to_string(&self.file) {
            Ok(xml) if has_button(&xml) => {
                let record = Record::load(&self.record);
                match record.as_ref().and_then(|r| r.undone(&xml)) {
                    Some(before) => (Some(before), true, record.and_then(|r| r.target)),
                    None => (Some(xml), true, None),
                }
            }
            Ok(xml) => (Some(xml), false, None),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (self.built_in(), false, None),
            Err(_) => (None, false, None),
        }
    }

    fn built_in(&self) -> Option<String> {
        built_in(&std::fs::read(self.program.as_ref()?).ok()?)
    }

    pub fn find(&self) -> Found {
        let (xml, installed, target) = self.original();
        let xml = xml.unwrap_or_default();
        let mut buttons = xml::buttons(&xml);
        buttons.retain(|b| !xml[b.range.clone()].contains(&format!("id=\"{BUTTON_ID}\"")));
        Found {
            design: xml::design_of(&xml),
            installed,
            target,
            version: if xml.is_empty() { 2 } else { xml::version_of(&xml) },
            buttons,
            clock: clock::read(&self.root, &xml::zones(&xml)),
        }
    }

    pub fn install(&self, target: &Target, command: &str) -> Result<(), Problem> {
        let present = std::fs::read_to_string(&self.file).ok();
        if present.as_deref().is_some_and(has_button) {
            self.undo()?;
        }
        let created = !self.file.exists();
        let xml = if created { self.built_in().ok_or(Problem::NoDesign)? } else { std::fs::read_to_string(&self.file)? };
        let edit = xml::edit(&xml, target, command).ok_or(Problem::NoPlace)?;
        if !created {
            std::fs::copy(&self.file, self.backup())?;
        }
        let mut changed = xml;
        changed.replace_range(edit.at..edit.at + edit.before.len(), &edit.after);
        Record { target: Some(target.clone()), before: edit.before, after: edit.after, created }.save(&self.record)?;
        write(&self.file, &changed)?;
        Ok(())
    }

    pub fn undo(&self) -> Result<(), Problem> {
        let record = Record::load(&self.record).ok_or(Problem::Changed)?;
        let original = record.undone(&std::fs::read_to_string(&self.file)?).ok_or(Problem::Changed)?;
        if record.created && self.built_in().is_some_and(|b| b == original) {
            std::fs::remove_file(&self.file)?;
        } else {
            write(&self.file, &original)?;
        }
        std::fs::remove_file(&self.record)?;
        Ok(())
    }

    fn backup(&self) -> PathBuf {
        self.file.with_extension("xml.viewshot-backup")
    }
}

fn write(file: &Path, text: &str) -> std::io::Result<()> {
    let file = file.canonicalize().unwrap_or_else(|_| file.to_path_buf());
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = file.with_extension("viewshot-tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(tmp, file)
}

pub fn command() -> String {
    let cmd = crate::launch::command();
    let path = cmd.first().map(String::as_str).unwrap_or(PROGRAM);
    let program = if path == format!("/usr/bin/{PROGRAM}") { PROGRAM.to_string() } else { quoted(path) };
    format!("{program} {FLAG}")
}

fn quoted(path: &str) -> String {
    if path.chars().all(|c| c.is_ascii_alphanumeric() || "/._-+".contains(c)) {
        path.to_string()
    } else {
        format!("'{}'", path.replace('\'', "'\\''"))
    }
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub fn button(command: &str, version: u32) -> String {
    let icon = if version >= 2 { "@/edit/screen.svg" } else { "edit/screen.svg" };
    format!(
        "<Button id=\"{BUTTON_ID}\" macro=\"button_style\" _press=\"::ShellExec {}\" tooltip_str=\"Stream: VR / Desktop\" tooltip_side=\"top\">\n  \
         <sprite color=\"on_background_variant\" width=\"40\" height=\"40\" src_builtin=\"{icon}\" />\n</Button>",
        escaped(command)
    )
}

pub fn has_button(xml: &str) -> bool {
    xml::find_once(xml, &format!("id=\"{BUTTON_ID}\"")).is_some()
}

fn built_in(program: &[u8]) -> Option<String> {
    const START: &[u8] = b"<layout";
    const END: &[u8] = b"</layout>";
    let mut from = 0;
    while let Some(start) = position(&program[from..], START).map(|p| p + from) {
        let end = position(&program[start..], END)? + start + END.len();
        if let Ok(xml) = std::str::from_utf8(&program[start..end]) {
            if xml::design_of(xml) == Design::Standard {
                return Some(format!("{xml}\n"));
            }
        }
        from = start + START.len();
    }
    None
}

fn position(data: &[u8], needle: &[u8]) -> Option<usize> {
    let mut from = 0;
    loop {
        let at = data[from..].iter().position(|b| *b == needle[0])? + from;
        if data[at..].starts_with(needle) {
            return Some(at);
        }
        from = at + 1;
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub const STANDARD: &str = include_str!("../tests/wayvr/standard.xml");
    pub const CUBEE: &str = include_str!("../tests/wayvr/cubee.xml");
    const COMMAND: &str = "linuxvr-viewshot --mirror-switch";
    const CHAT: Target = Target::Replace(5);

    pub fn watch(name: &str) -> (PathBuf, Watch) {
        let dir = std::env::temp_dir().join(format!("vs-wayvr-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).unwrap();
        let watch =
            Watch { file: dir.join("theme/gui/watch.xml"), record: dir.join("button.json"), program: None, root: dir.clone() };
        (dir, watch)
    }

    pub fn put(watch: &Watch, xml: &str) {
        std::fs::create_dir_all(watch.file.parent().unwrap()).unwrap();
        std::fs::write(&watch.file, xml).unwrap();
    }

    #[test]
    fn every_place_goes_in_and_out_again() {
        for (name, xml) in [("standard", STANDARD), ("cubee", CUBEE)] {
            let (dir, watch) = watch(name);
            put(&watch, xml);
            let before = watch.find();
            let mut targets = vec![Target::Above, Target::LeftOfClock, Target::UnderClock];
            targets.extend((0..before.buttons.len()).flat_map(|i| [Target::Replace(i), Target::Beside(i)]));
            for target in targets {
                watch.install(&target, COMMAND).unwrap();
                let changed = std::fs::read_to_string(&watch.file).unwrap();
                assert_eq!(changed.matches(BUTTON_ID).count(), 1);
                assert_eq!(changed.matches("<div").count(), changed.matches("</div>").count());
                let after = watch.find();
                assert_eq!((after.design, &after.buttons), (before.design, &before.buttons));
                assert_eq!((after.installed, after.target), (true, Some(target.clone())));
                if let Some(out) = std::env::var_os("VIEWSHOT_SHOTS") {
                    let file = format!("watch_{name}_{}_{}.xml", target.kind(), target.index());
                    std::fs::write(Path::new(&out).join(file), &changed).unwrap();
                }
            }
            watch.undo().unwrap();
            assert_eq!(std::fs::read_to_string(&watch.file).unwrap(), xml);
            assert!(!watch.find().installed);
            std::fs::remove_dir_all(dir).ok();
        }
    }

    #[test]
    fn suggests_a_place_for_known_designs() {
        let (dir, watch) = watch("suggest");
        for (xml, want) in [(CUBEE, Some(CHAT)), (STANDARD, Some(Target::Beside(4))), ("<layout/>", None)] {
            put(&watch, xml);
            assert_eq!(watch.find().suggestion(), want);
        }
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn without_a_theme_the_design_comes_from_the_program() {
        let (dir, mut watch) = watch("builtin");
        assert_eq!(watch.find().design, Design::Unknown);
        assert_eq!(watch.install(&Target::Above, COMMAND), Err(Problem::NoDesign));
        let program = dir.join("wayvr");
        let mut bytes = b"\x7fELF\xff\xfe<layout>other</layout>\0".to_vec();
        bytes.extend_from_slice(STANDARD.as_bytes());
        bytes.extend_from_slice(b"\xff\0rest");
        std::fs::write(&program, bytes).unwrap();
        watch.program = Some(program.clone());
        assert_eq!(watch.find().design, Design::Standard);
        watch.install(&Target::Beside(4), COMMAND).unwrap();
        assert!(watch.find().installed);
        watch.undo().unwrap();
        assert!(!watch.file.exists());
        std::fs::write(&program, "script").unwrap();
        assert_eq!(watch.find().design, Design::Unknown);
        assert_eq!(watch.install(&Target::Above, COMMAND), Err(Problem::NoDesign));
        assert!(!watch.file.exists());
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn button_from_the_first_version_can_be_undone() {
        let (dir, watch) = watch("first");
        put(&watch, CUBEE);
        watch.install(&CHAT, COMMAND).unwrap();
        let mut old: Value = serde_json::from_str(&std::fs::read_to_string(&watch.record).unwrap()).unwrap();
        old["place"] = "chatbox".into();
        old.as_object_mut().unwrap().remove("kind");
        std::fs::write(&watch.record, old.to_string()).unwrap();
        assert_eq!((watch.find().installed, watch.find().target), (true, None));
        watch.undo().unwrap();
        assert_eq!(std::fs::read_to_string(&watch.file).unwrap(), CUBEE);
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn other_changes_survive_and_a_changed_button_is_left_alone() {
        let (dir, watch) = watch("edited");
        put(&watch, CUBEE);
        watch.install(&CHAT, COMMAND).unwrap();
        assert_eq!(std::fs::read_to_string(watch.backup()).unwrap(), CUBEE);
        let xml = std::fs::read_to_string(&watch.file).unwrap();
        put(&watch, &xml.replace("Volume Up", "Louder"));
        watch.undo().unwrap();
        assert_eq!(std::fs::read_to_string(&watch.file).unwrap(), CUBEE.replace("Volume Up", "Louder"));
        watch.install(&CHAT, COMMAND).unwrap();
        let mine = std::fs::read_to_string(&watch.file).unwrap().replace("Stream: VR / Desktop", "Mine");
        put(&watch, &mine);
        assert_eq!(watch.undo(), Err(Problem::Changed));
        assert_eq!(watch.install(&Target::Above, COMMAND), Err(Problem::Changed));
        assert_eq!(std::fs::read_to_string(&watch.file).unwrap(), mine);
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn linked_theme_files_stay_links() {
        let (dir, watch) = watch("link");
        std::fs::create_dir_all(watch.file.parent().unwrap()).unwrap();
        let real = dir.join("dotfiles.xml");
        std::fs::write(&real, CUBEE).unwrap();
        std::os::unix::fs::symlink(&real, &watch.file).unwrap();
        watch.install(&CHAT, COMMAND).unwrap();
        assert!(watch.file.is_symlink());
        assert!(has_button(&std::fs::read_to_string(&real).unwrap()));
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn odd_paths_are_quoted() {
        assert_eq!(quoted("/opt/View-Shot.AppImage"), "/opt/View-Shot.AppImage");
        assert_eq!(quoted("/home/a b/it's"), "'/home/a b/it'\\''s'");
        assert!(button("'/a&b' x", 2).contains("::ShellExec '/a&amp;b' x\""));
    }
}
