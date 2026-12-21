use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Auto,
    SteamVr,
    OpenXr,
}

impl Choice {
    pub fn parse(text: &str) -> Self {
        match text.trim().to_lowercase().as_str() {
            "steamvr" | "openvr" => Self::SteamVr,
            "openxr" => Self::OpenXr,
            _ => Self::Auto,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::SteamVr => "steamvr",
            Self::OpenXr => "openxr",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Runtime {
    SteamVr,
    WiVRn,
    Monado,
    Other,
}

pub fn runtime_from_manifest(json: &str) -> Runtime {
    let lower = json.to_lowercase();
    if lower.contains("steamvr") || lower.contains("vrclient") {
        Runtime::SteamVr
    } else if lower.contains("wivrn") {
        Runtime::WiVRn
    } else if lower.contains("monado") || lower.contains("libopenxr_monado") {
        Runtime::Monado
    } else {
        Runtime::Other
    }
}

fn manifest_candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(p) = std::env::var("XR_RUNTIME_JSON") {
        if !p.trim().is_empty() {
            out.push(PathBuf::from(p));
        }
    }
    if let Some(dir) = dirs::config_dir() {
        out.push(dir.join("openxr/1/active_runtime.json"));
    }
    let xdg = std::env::var("XDG_CONFIG_DIRS").unwrap_or_else(|_| "/etc/xdg".into());
    for dir in xdg.split(':').filter(|d| !d.is_empty()) {
        out.push(Path::new(dir).join("openxr/1/active_runtime.json"));
    }
    out.push(PathBuf::from("/etc/openxr/1/active_runtime.json"));
    out
}

pub fn active_runtime() -> Option<Runtime> {
    manifest_candidates().iter().find_map(|p| {
        let text = std::fs::read_to_string(p).ok()?;
        let target = std::fs::canonicalize(p).map(|t| t.display().to_string()).unwrap_or_default();
        Some(runtime_from_manifest(&format!("{target}\n{text}")))
    })
}

pub fn process_running(names: &[&str]) -> bool {
    let Ok(dir) = std::fs::read_dir("/proc") else { return false };
    dir.flatten().any(|e| {
        std::fs::read_to_string(e.path().join("comm"))
            .map(|c| names.contains(&c.trim()))
            .unwrap_or(false)
    })
}

pub fn steamvr_running() -> bool {
    process_running(&["vrserver", "vrcompositor"])
}

pub fn openxr_server_running() -> bool {
    process_running(&["wivrn-server", "monado-service"])
}

pub fn layer_should_run(choice: Choice, runtime: Option<Runtime>) -> bool {
    match choice {
        Choice::OpenXr => true,
        Choice::SteamVr => false,
        Choice::Auto => runtime != Some(Runtime::SteamVr),
    }
}

pub fn overlay_should_run(choice: Choice) -> bool {
    choice != Choice::OpenXr
}

pub fn detected() -> Option<Choice> {
    if openxr_server_running() {
        Some(Choice::OpenXr)
    } else if steamvr_running() {
        Some(Choice::SteamVr)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_choice() {
        assert_eq!(Choice::parse("SteamVR"), Choice::SteamVr);
        assert_eq!(Choice::parse("openvr"), Choice::SteamVr);
        assert_eq!(Choice::parse("openxr"), Choice::OpenXr);
        assert_eq!(Choice::parse(""), Choice::Auto);
        assert_eq!(Choice::parse("auto").as_str(), "auto");
    }

    #[test]
    fn runtime_names() {
        let steam = r#"{"runtime":{"library_path":"/home/x/.steam/steam/steamapps/common/SteamVR/bin/linux64/vrclient.so"}}"#;
        assert_eq!(runtime_from_manifest(steam), Runtime::SteamVr);
        assert_eq!(runtime_from_manifest(r#"{"runtime":{"library_path":"/usr/lib/wivrn/libopenxr_wivrn.so"}}"#), Runtime::WiVRn);
        assert_eq!(runtime_from_manifest(r#"{"runtime":{"library_path":"../../lib/libopenxr_monado.so"}}"#), Runtime::Monado);
        assert_eq!(runtime_from_manifest("{}"), Runtime::Other);
    }

    #[test]
    fn who_runs() {
        assert!(layer_should_run(Choice::Auto, Some(Runtime::WiVRn)));
        assert!(layer_should_run(Choice::Auto, None));
        assert!(!layer_should_run(Choice::Auto, Some(Runtime::SteamVr)));
        assert!(!layer_should_run(Choice::SteamVr, Some(Runtime::WiVRn)));
        assert!(layer_should_run(Choice::OpenXr, Some(Runtime::SteamVr)));
        assert!(overlay_should_run(Choice::Auto) && overlay_should_run(Choice::SteamVr));
        assert!(!overlay_should_run(Choice::OpenXr));
    }
}
