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
        let Some(cmd) = app_command() else {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_lines() {
        let r = parse(r#"{"state": "rec", "label": "🔴  3 / 10 s  ⏹", "message": "", "busy": true}"#).unwrap();
        assert_eq!(r, Report { label: "🔴  3 / 10 s  ⏹".into(), message: String::new(), busy: true });
        assert_eq!(parse("Qt: irgendeine Warnung"), None, "fremde Zeilen ignorieren");
    }
}
