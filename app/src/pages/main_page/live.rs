use super::ctl::Main;
use super::photos;
use super::work::Job;
use viewshot_core::output;
use viewshot_core::paths;
use viewshot_core::tags;
use viewshot_core::tr::{self as trn, llm};

const STALE_MIN_S: f64 = 10.0;

pub fn is_stale(age_s: Option<f64>, interval_s: f64) -> bool {
    match age_s {
        None => true,
        Some(_) if interval_s <= 0.0 => false,
        Some(age) => age > (3.0 * interval_s).max(STALE_MIN_S),
    }
}

impl Main {
    pub fn init_live(&mut self) {
        self.live.mtime = photos::mtime(&paths::live_file());
    }

    pub fn check_live(&mut self) {
        let file = paths::live_file();
        let mtime = photos::mtime(&file);
        if self.photo_only() {
            self.live.mtime = self.live.mtime.max(mtime);
            if self.live.shown && !self.live.busy {
                self.stop_live_view();
            }
            return;
        }
        if self.live.shown && !self.live.busy {
            let interval = self.live.interval_s;
            let age = mtime.and_then(|m| m.elapsed().ok()).map(|d| d.as_secs_f64());
            if is_stale(age, interval) {
                self.stop_live_view();
                return;
            }
        }
        if self.live.busy || self.translating.is_some() {
            return;
        }
        let Some(m) = mtime else { return };
        if self.live.mtime.is_some_and(|old| m <= old) {
            return;
        }
        self.live.mtime = Some(m);
        self.live.interval_s = tags::live_interval_s(&file).unwrap_or_else(|| self.lcfg.f("live_interval_s", 3.0));
        self.live.shown = true;
        self.live.busy = true;
        let title = format!("🔁  {}", self.t("live_title"));
        self.state(|s| {
            s.set_photo_title(title.into());
            s.set_has_photo(true);
        });
        self.load_picture(file.clone());
        let mut cfg = trn::task_cfg(&self.cfg);
        cfg.set("tr_llm_mode", llm::MODE_TRANSLATE);
        let id = self.new_id();
        self.live.id = Some(id);
        let (last_text, last) = (self.live.text.clone(), self.live.result.clone());
        self.send(Job::Live { id, path: file, cfg, last_text, last });
    }

    pub fn stop_live_view(&mut self) {
        self.live.shown = false;
        self.live.text.clear();
        self.live.result = None;
        self.last_photo = None;
        self.refresh();
    }

    pub fn on_live_done(&mut self, id: u64, text: &str, res: Result<Option<(String, String)>, String>) {
        if self.live.id != Some(id) {
            return;
        }
        self.live.busy = false;
        if !self.live.shown || self.photo_only() {
            return;
        }
        let now = chrono::Local::now().format("%H:%M:%S").to_string();
        let lens = self.t("live_status");
        let (translated, used) = match res {
            Err(e) => {
                self.set_status(format!("🔁  {}: {e}", self.t("tr_failed")));
                return;
            }
            Ok(None) => {
                self.set_status(format!("🔁  {lens} · {now} · {}", self.t("no_text")));
                return;
            }
            Ok(Some(r)) => r,
        };
        if (text, translated.as_str()) != (self.live.text.as_str(), self.live.result.as_ref().map(|r| r.0.as_str()).unwrap_or("")) {
            self.set_last_ai(&used, &self.last_task(&used));
            output::publish(&self.cfg, &translated, text, "lens");
        }
        self.auto_task.clear();
        self.live.text = text.to_string();
        self.live.result = Some((translated.clone(), used));
        self.history_entry = None;
        self.show_translation(text, &translated);
        self.set_status(format!("🔁  {lens} · {now}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lens_ends_without_new_pictures() {
        assert!(is_stale(None, 3.0));
        assert!(!is_stale(Some(9.0), 3.0));
        assert!(is_stale(Some(11.0), 3.0));
        assert!(!is_stale(Some(14.0), 5.0));
        assert!(is_stale(Some(16.0), 5.0));
        assert!(!is_stale(Some(1000.0), 0.0));
        assert!(is_stale(None, 0.0));
    }
}
