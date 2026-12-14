use super::ctl::Main;
use super::{install, with};
use crate::ui::GalleryState;
use slint::ComponentHandle;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::ChildStdin;
use viewshot_core::stream::{self, Report};

pub const PREPARE: &str = "prepare";
pub const IDLE: &str = "idle";

#[derive(Default)]
pub struct StreamRun {
    pub stdin: Option<ChildStdin>,
    pub running: bool,
    pub setup: bool,
    pub state: String,
    pub last: Report,
}

pub fn helper_bases() -> Vec<PathBuf> {
    let mut bases = install::search_bases();
    bases.push(PathBuf::from("/usr/share/linuxvr-viewshot"));
    bases.push(PathBuf::from(install::PACKAGE_DIR));
    bases
}

pub fn show_message(state: &str, message: &str) -> bool {
    !message.is_empty() && (state == IDLE || state == PREPARE)
}

impl Main {
    pub fn stream_toggle(&mut self) {
        if self.stream.running {
            self.stream_stop();
        } else {
            self.stream_start(false);
        }
    }

    pub fn stream_setup(&mut self) {
        if !self.stream.running {
            self.stream_start(true);
        }
    }

    pub fn stream_forget(&mut self) {
        if self.stream.running {
            return;
        }
        stream::forget_window();
        self.stream.last.message = self.t("stream_forgot");
        self.stream.state = IDLE.to_string();
        self.sync_stream();
    }

    pub fn stream_stop(&mut self) {
        if let Some(stdin) = self.stream.stdin.as_mut() {
            let _ = stdin.write_all(b"stop\n");
            let _ = stdin.flush();
        }
    }

    fn stream_start(&mut self, setup: bool) {
        let Some(cmd) = stream::helper_command(&helper_bases()) else {
            self.stream.last = Report { message: self.t("main_stream_no_helper"), ..Report::default() };
            self.stream.state = IDLE.to_string();
            self.sync_stream();
            return;
        };
        let mut child = match stream::spawn_helper(&cmd, setup) {
            Ok(child) => child,
            Err(e) => {
                self.stream.last = Report { message: format!("{}: {e}", cmd[0]), ..Report::default() };
                self.stream.state = IDLE.to_string();
                self.sync_stream();
                return;
            }
        };
        let stdout = child.stdout.take();
        self.stream = StreamRun {
            stdin: child.stdin.take(),
            running: true,
            setup,
            state: PREPARE.to_string(),
            last: Report { label: format!("⏳  {}", self.t("stream_prepare")), busy: true, ..Report::default() },
        };
        self.sync_stream();
        std::thread::spawn(move || {
            if let Some(out) = stdout {
                for line in BufReader::new(out).lines().map_while(Result::ok) {
                    let Some(report) = stream::parse(&line) else { continue };
                    let state = stream::state_of(&line).unwrap_or_default();
                    let _ = slint::invoke_from_event_loop(move || {
                        with(|m| m.stream_report(report, state));
                    });
                }
            }
            let _ = child.wait();
            let _ = slint::invoke_from_event_loop(|| {
                with(Main::stream_finished);
            });
        });
    }

    pub fn stream_report(&mut self, report: Report, state: String) {
        self.stream.last = report;
        self.stream.state = state;
        self.sync_stream();
    }

    pub fn stream_finished(&mut self) {
        let saved = !self.stream.setup && self.stream.last.message.starts_with('✔');
        self.stream.running = false;
        self.stream.stdin = None;
        self.stream.last.busy = false;
        self.stream.state = IDLE.to_string();
        self.sync_stream();
        if saved {
            if let Some(w) = self.weak.upgrade() {
                w.global::<GalleryState>().invoke_refresh();
            }
        }
    }

    pub fn sync_stream(&mut self) {
        let busy = self.stream.running;
        let label = if busy && !self.stream.last.label.is_empty() {
            self.stream.last.label.clone()
        } else {
            format!("🎥  {}", self.t("stream_start"))
        };
        let msg = if show_message(&self.stream.state, &self.stream.last.message) {
            self.stream.last.message.clone()
        } else {
            self.t("stream_hint")
        };
        let done = stream::has_window();
        let setup = format!("{}  {}", if done { "✔" } else { "🖥" }, self.t("stream_setup"));
        self.state(|s| {
            s.set_stream_label(label.into());
            s.set_stream_busy(busy);
            s.set_stream_msg(msg.into());
            s.set_stream_setup_text(setup.into());
            s.set_stream_setup_done(done);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn message_only_when_idle_or_preparing() {
        assert!(show_message(IDLE, "✔ Gespeichert: a.gif"));
        assert!(show_message(PREPARE, "👀 Schau auf deinen Desktop"));
        assert!(!show_message("rec", "👀 Schau auf deinen Desktop"));
        assert!(!show_message(IDLE, ""));
        assert!(helper_bases().iter().any(|b| b.ends_with("linuxvr-viewshot")));
    }
}
