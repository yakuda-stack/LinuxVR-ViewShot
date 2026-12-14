use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::time::Duration;
use viewshot_core::ocr::{Engine, Line};
use viewshot_core::render::Fonts;
use viewshot_core::settings::{self, Cfg};
use viewshot_core::tr::{self as trn, llm, PhotoResult};
use viewshot_core::{log, overlay};

const IDLE: Duration = Duration::from_secs(60);

pub enum Job {
    Photo { id: u64, path: PathBuf, cfg: Cfg, force: bool },
    Text { id: u64, text: String, cfg: Cfg },
    Live { id: u64, path: PathBuf, cfg: Cfg, last_text: String, last: Option<(String, String)> },
}

pub enum Msg {
    Progress { id: u64, step: String, arg: String },
    Photo { id: u64, path: PathBuf, res: Result<PhotoResult, String> },
    Text { id: u64, text: String, res: Result<(String, String), String> },
    Live { id: u64, text: String, res: Result<Option<(String, String)>, String> },
}

pub type Deliver = Box<dyn Fn(Msg) + Send>;

pub struct Worker {
    jobs: Sender<Job>,
}

impl Worker {
    pub fn start(deliver: Deliver) -> Worker {
        let (jobs, rx) = channel();
        std::thread::spawn(move || run(rx, deliver));
        Worker { jobs }
    }

    pub fn send(&self, job: Job) {
        let _ = self.jobs.send(job);
    }
}

struct State {
    engine: Option<Engine>,
    fonts: Option<Fonts>,
}

fn run(jobs: Receiver<Job>, deliver: Deliver) {
    let mut state = State { engine: None, fonts: None };
    loop {
        let job = match jobs.recv_timeout(IDLE) {
            Ok(job) => job,
            Err(RecvTimeoutError::Timeout) => {
                state.engine = None;
                continue;
            }
            Err(RecvTimeoutError::Disconnected) => return,
        };
        let fallback = failed_msg(&job);
        let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| handle(job, &mut state, &deliver)));
        if let Err(p) = done {
            let why = p
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default();
            log::line(&format!("App: Auftrag abgestürzt: {why}"));
            state.engine = None;
            deliver(fallback(why));
        }
    }
}

fn failed_msg(job: &Job) -> Box<dyn FnOnce(String) -> Msg> {
    match job {
        Job::Photo { id, path, .. } => {
            let (id, path) = (*id, path.clone());
            Box::new(move |e| Msg::Photo { id, path, res: Err(e) })
        }
        Job::Text { id, text, .. } => {
            let (id, text) = (*id, text.clone());
            Box::new(move |e| Msg::Text { id, text, res: Err(e) })
        }
        Job::Live { id, .. } => {
            let id = *id;
            Box::new(move |e| Msg::Live { id, text: String::new(), res: Err(e) })
        }
    }
}

fn read(engine: &mut Option<Engine>, path: &Path) -> Result<Vec<Line>, String> {
    if engine.is_none() {
        *engine = Some(Engine::load()?);
    }
    engine.as_mut().map(|e| e.read(path)).unwrap_or_else(|| Err(String::new()))
}

fn handle(job: Job, state: &mut State, deliver: &Deliver) {
    let progress_for = |id: u64| move |step: &str, arg: &str| deliver(Msg::Progress { id, step: step.into(), arg: arg.into() });
    match job {
        Job::Photo { id, path, cfg, force } => {
            let progress = progress_for(id);
            let res = trn::translate_photo(&path, &cfg, force, &mut |p: &Path| read(&mut state.engine, p), &progress);
            deliver(Msg::Photo { id, path, res });
        }
        Job::Text { id, text, cfg } => {
            let progress = progress_for(id);
            let mut errors = Vec::new();
            let res = match trn::translate_text_used(&text, &cfg, &mut errors, &progress, None) {
                Some(done) => Ok((done.text, done.method)),
                None => Err(errors.join("; ")),
            };
            deliver(Msg::Text { id, text, res });
        }
        Job::Live { id, path, cfg, last_text, last } => {
            let progress = progress_for(id);
            let (text, res) = live(state, &path, &cfg, &last_text, last, &progress);
            deliver(Msg::Live { id, text, res });
        }
    }
}

type LiveOut = (String, Result<Option<(String, String)>, String>);

fn live(state: &mut State, path: &Path, cfg: &Cfg, last_text: &str, last: Option<(String, String)>, progress: &dyn trn::Progress) -> LiveOut {
    let snap = std::env::temp_dir().join("linuxvr-viewshot-app-live.png");
    let (size, seq, roll) = match overlay::upright_snapshot(path, &snap) {
        Ok(v) => v,
        Err(e) => return (String::new(), Err(e)),
    };
    let lines = match read(&mut state.engine, &snap) {
        Ok(l) => l,
        Err(e) => return (String::new(), Err(e)),
    };
    let text = lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join("\n");
    if text.is_empty() && cfg.s("tr_method") != llm::VISION {
        overlay::clear();
        return (text, Ok(None));
    }
    let result = match last.filter(|l| !text.is_empty() && text == last_text && !l.0.is_empty()) {
        Some(l) => l,
        None => {
            let mut errors = Vec::new();
            match trn::translate_text_used(&text, cfg, &mut errors, progress, Some(&snap)) {
                Some(done) => (done.text, done.method),
                None => return (text, Err(errors.join("; "))),
            }
        }
    };
    if settings::load_layer().b("overlay") && size.0 > 0 {
        let fonts = state.fonts.get_or_insert_with(Fonts::new);
        overlay::write_live(fonts, size, &lines, &result.0, &seq, &roll);
    }
    (text, Ok(Some(result)))
}
