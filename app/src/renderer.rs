use viewshot_core::settings::{self, Cfg};

pub const ENV: &str = "SLINT_BACKEND";

pub fn mode(cfg: &Cfg) -> &'static str {
    if cfg.s("renderer") == "gpu" {
        "gpu"
    } else {
        "software"
    }
}

pub fn backend(mode: &str) -> &'static str {
    if mode == "gpu" {
        "winit-femtovg"
    } else {
        "winit-software"
    }
}

pub fn apply(cfg: &Cfg) {
    if std::env::var_os(ENV).is_none() {
        std::env::set_var(ENV, backend(mode(cfg)));
    }
}

pub fn choose(mode: &str) {
    let mode = if mode == "gpu" { "gpu" } else { "software" };
    settings::update_file(&settings::ui_file(), &[("renderer", mode.into())]).ok();
}

#[cfg(test)]
mod tests {
    use super::*;
    use viewshot_core::settings::UI_DEFAULTS;

    #[test]
    fn backend_from_setting() {
        let cfg = Cfg::with_defaults(UI_DEFAULTS, None);
        assert_eq!(backend(mode(&cfg)), "winit-software");
        assert_eq!(backend(mode(&cfg.with(&[("renderer", "gpu")]))), "winit-femtovg");
        assert_eq!(backend(mode(&cfg.with(&[("renderer", "quatsch")]))), "winit-software");
    }
}
