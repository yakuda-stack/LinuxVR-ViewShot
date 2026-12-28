//! 🎥 Desktop-GIF, wenn die App zu ist: Der Dienst startet den Helfer der App
//! (`<App> --stream-rec`, wie er die App startet, steht in app_command.json – schreibt
//! die App bei jedem Start). Der Helfer macht alles wie in der App (KDE-Portal, Aufnahme,
//! GIF/Video) und meldet seinen Stand als JSON-Zeilen; „stop“ an stdin = ⏹.
//! Die ⏺ Anzeige in VR malt der Layer selbst (stream_status.json schreibt der Helfer).

use crate::{log, paths};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver};

pub fn command_file() -> std::path::PathBuf {
    paths::state_dir().join("app_command.json")
}

/// Startbefehl der App (None = App noch nie gestartet)
fn app_command() -> Option<Vec<String>> {
    let text = std::fs::read_to_string(command_file()).ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    let cmd: Vec<String> = v["cmd"].as_array()?.iter().filter_map(|s| s.as_str().map(String::from)).collect();
    (!cmd.is_empty()).then_some(cmd)
}

/// Eine Zeile des Helfers
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Report {
    pub label: String,
    pub message: String,
    pub busy: bool,
}

pub fn parse(line: &str) -> Option<Report> {
    let v: serde_json::Value = serde_json::from_str(line.trim()).ok()?;
    Some(Report {
        label: v["label"].as_str()?.to_string(),
        message: v["message"].as_str().unwrap_or("").to_string(),
        busy: v["busy"].as_bool().unwrap_or(false),
    })
}

#[derive(Default)]
pub struct Stream {
    child: Option<Child>,
    stdin: Option<ChildStdin>,
    lines: Option<Receiver<String>>,
    /// letzter Stand (leer = noch nie gelaufen → Standard-Text im Panel)
    pub last: Report,
}

impl Stream {
    pub fn busy(&self) -> bool {
        self.child.is_some() && self.last.busy
    }

    /// Knopf: starten – oder läuft schon → ⏹ (beendet Timer früher / bricht Countdown ab)
    pub fn toggle(&mut self, no_app: &str) {
        if self.child.is_some() {
            if let Some(stdin) = self.stdin.as_mut() {
                let _ = stdin.write_all(b"stop\n");
                let _ = stdin.flush();
            }
            return;
        }
        // let Some(cmd) = app_command() else {
        let Some(cmd) = rust_helper().or_else(app_command) else {
            self.last = Report { message: no_app.to_string(), ..Report::default() };
            return;
        };
        let mut c = Command::new(&cmd[0]);
        c.args(&cmd[1..]).arg("--stream-rec").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        match c.spawn() {
            Ok(mut child) => {
                log::line("🎥 Desktop-GIF: Helfer gestartet");
                let (tx, rx) = channel();
                if let Some(out) = child.stdout.take() {
                    std::thread::spawn(move || {
                        for line in BufReader::new(out).lines().map_while(Result::ok) {
                            if tx.send(line).is_err() {
                                break;
                            }
                        }
                    });
                }
                self.stdin = child.stdin.take();
                self.lines = Some(rx);
                self.child = Some(child);
                self.last = Report { busy: true, ..self.last.clone() };
            }
            Err(e) => {
                log::line(&format!("🎥 Desktop-GIF: Helfer startet nicht ({e})"));
                self.last = Report { message: format!("{}: {e}", cmd[0]), ..Report::default() };
            }
        }
    }

    /// Neue Zeilen lesen, beendeten Helfer aufräumen. true = es hat sich etwas geändert.
    pub fn poll(&mut self) -> bool {
        let mut changed = false;
        if let Some(rx) = &self.lines {
            while let Ok(line) = rx.try_recv() {
                if let Some(r) = parse(&line) {
                    changed |= r != self.last;
                    self.last = r;
                }
            }
        }
        if let Some(child) = self.child.as_mut() {
            if let Ok(Some(status)) = child.try_wait() {
                log::line(&format!("🎥 Desktop-GIF: Helfer fertig ({status})"));
                // letzte Zeilen noch abholen, dann zu
                if let Some(rx) = &self.lines {
                    while let Ok(line) = rx.try_recv() {
                        if let Some(r) = parse(&line) {
                            self.last = r;
                        }
                    }
                }
                self.last.busy = false;
                self.child = None;
                self.stdin = None;
                self.lines = None;
                changed = true;
            }
        }
        changed
    }

    /// Dienst endet → laufende Aufnahme sauber stoppen
    pub fn stop(&mut self) {
        if let Some(stdin) = self.stdin.as_mut() {
            let _ = stdin.write_all(b"stop\n");
        }
    }
}

pub const HELPER_SCRIPT: &str = "UI/main.py";

pub fn token_file() -> std::path::PathBuf {
    paths::config_dir().join("stream_token")
}

pub fn has_window() -> bool {
    std::fs::read_to_string(token_file()).is_ok_and(|t| !t.trim().is_empty())
}

pub fn forget_window() {
    std::fs::remove_file(token_file()).ok();
}

pub fn load_token() -> String {
    load_token_from(&token_file())
}

pub fn load_token_from(file: &std::path::Path) -> String {
    std::fs::read_to_string(file).map(|t| t.trim().to_string()).unwrap_or_default()
}

pub fn save_token(token: &str) {
    save_token_to(&token_file(), token);
}

pub fn save_token_to(file: &std::path::Path, token: &str) {
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).ok();
    }
    std::fs::write(file, format!("{token}\n")).ok();
}

pub const DAEMON_BINARY: &str = "viewshot-daemon";
pub const PACKAGE_LIB_DIR: &str = "/usr/lib/linuxvr-viewshot";

pub fn rust_helper_candidates() -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if exe.file_name().is_some_and(|n| n == DAEMON_BINARY) {
            found.push(exe.clone());
        }
        if let Some(dir) = exe.parent() {
            found.push(dir.join(DAEMON_BINARY));
        }
    }
    found.push(paths::lib_dir().join(DAEMON_BINARY));
    found.push(std::path::Path::new(PACKAGE_LIB_DIR).join(DAEMON_BINARY));
    if let Some(path) = crate::convert::which(DAEMON_BINARY) {
        found.push(path);
    }
    found
}

pub fn rust_helper_in(
    candidates: &[std::path::PathBuf],
    works: impl Fn(&std::path::Path) -> bool,
) -> Option<Vec<String>> {
    let found = candidates.iter().find(|p| p.is_file() && works(p))?;
    Some(vec![found.to_string_lossy().to_string()])
}

pub fn can_record(binary: &std::path::Path) -> bool {
    Command::new(binary)
        .args(["--stream-rec", "--check"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

pub fn rust_helper() -> Option<Vec<String>> {
    rust_helper_in(&rust_helper_candidates(), can_record)
}

pub fn saved_command() -> Option<Vec<String>> {
    app_command()
}

pub fn python_helper(bases: &[std::path::PathBuf]) -> Option<Vec<String>> {
    let script = bases.iter().map(|b| b.join(HELPER_SCRIPT)).find(|s| s.is_file())?;
    Some(vec!["python3".to_string(), script.to_string_lossy().to_string()])
}

pub fn helper_command(bases: &[std::path::PathBuf]) -> Option<Vec<String>> {
    // python_helper(bases).or_else(saved_command)
    rust_helper().or_else(|| python_helper(bases)).or_else(saved_command)
}

pub fn helper_args(setup: bool) -> Vec<&'static str> {
    if setup {
        vec!["--stream-rec", "--setup"]
    } else {
        vec!["--stream-rec"]
    }
}

pub fn spawn_helper(cmd: &[String], setup: bool) -> std::io::Result<Child> {
    let (program, args) = cmd.split_first().ok_or_else(|| std::io::Error::from(std::io::ErrorKind::NotFound))?;
    Command::new(program)
        .args(args)
        .args(helper_args(setup))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
}

pub fn state_of(line: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(line.trim()).ok()?;
    v["state"].as_str().map(String::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helper_lookup_and_args() {
        let dir = std::env::temp_dir().join(format!("viewshot-stream-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("UI")).unwrap();
        assert_eq!(python_helper(std::slice::from_ref(&dir)), None);
        std::fs::write(dir.join(HELPER_SCRIPT), "").unwrap();
        let cmd = python_helper(&[dir.join("nothing"), dir.clone()]).unwrap();
        assert_eq!(cmd, vec!["python3".to_string(), dir.join(HELPER_SCRIPT).to_string_lossy().to_string()]);
        assert_eq!(helper_args(false), vec!["--stream-rec"]);
        assert_eq!(helper_args(true), vec!["--stream-rec", "--setup"]);
        assert_eq!(state_of(r#"{"state": "rec", "label": "x", "busy": true}"#).as_deref(), Some("rec"));
        assert_eq!(spawn_helper(&[], false).err().map(|e| e.kind()), Some(std::io::ErrorKind::NotFound));
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn rust_helper_first_and_token_file() {
        let dir = std::env::temp_dir().join(format!("viewshot-stream-rust-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let bin = dir.join(DAEMON_BINARY);
        assert_eq!(rust_helper_in(std::slice::from_ref(&bin), |_| true), None);
        std::fs::write(&bin, b"ELF").unwrap();
        assert_eq!(rust_helper_in(&[dir.join("nothing"), bin.clone()], |_| true), Some(vec![bin.to_string_lossy().to_string()]));
        assert_eq!(rust_helper_in(std::slice::from_ref(&bin), |_| false), None);
        assert!(!can_record(&bin));
        assert!(rust_helper_candidates().iter().any(|p| p.ends_with(format!("linuxvr-viewshot/{DAEMON_BINARY}"))));
        let token = dir.join("sub/stream_token");
        save_token_to(&token, "abc-123");
        assert_eq!(std::fs::read_to_string(&token).unwrap(), "abc-123\n");
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn report_lines() {
        let r = parse(r#"{"state": "rec", "label": "🔴  3 / 10 s  ⏹", "message": "", "busy": true}"#).unwrap();
        assert_eq!(r, Report { label: "🔴  3 / 10 s  ⏹".into(), message: String::new(), busy: true });
        assert_eq!(parse("Qt: irgendeine Warnung"), None, "fremde Zeilen ignorieren");
    }
}
