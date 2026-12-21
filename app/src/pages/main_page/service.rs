use super::install::Setup;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use viewshot_core::{app::CONTROL_PORT, ocr, paths};

pub const UNIT: &str = "linuxvr-viewshot-daemon";
pub const BINARY_NAME: &str = "viewshot-daemon";
pub const STEAMVR_NAME: &str = "viewshot-steamvr";

pub fn binary() -> PathBuf {
    paths::lib_dir().join(BINARY_NAME)
}

pub fn models_dir() -> PathBuf {
    paths::lib_dir().join("ocr-models")
}

pub fn unit_dir() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| dirs::home_dir().unwrap_or_default().join(".config"))
        .join("systemd/user")
}

pub fn socket_unit() -> String {
    format!(
        "[Unit]\nDescription=LinuxVR-ViewShot – Hintergrund-Dienst (startet beim VR-Spiel)\n\n[Socket]\nListenDatagram=127.0.0.1:{CONTROL_PORT}\n\n[Install]\nWantedBy=sockets.target\n"
    )
}

pub fn service_unit(binary: &Path) -> String {
    format!(
        "[Unit]\nDescription=LinuxVR-ViewShot – Übersetzen + VR-Panel ohne offene App\n\n[Service]\nExecStart={}\n# RAM/CPU nie wichtiger als das Spiel\nNice=5\n",
        binary.display()
    )
}

pub fn binary_candidates(setup: &Setup) -> Vec<PathBuf> {
    named_candidates(setup, BINARY_NAME)
}

pub fn named_candidates(setup: &Setup, name: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    if let Some(dir) = setup.bundled.as_deref().and_then(Path::parent) {
        found.push(dir.join(name));
    }
    if let Some(project) = &setup.project {
        found.push(project.join("target/release").join(name));
    }
    found.push(Path::new(super::install::PACKAGE_DIR).join(name));
    // if let Some(project) = &setup.project {
    //     found.push(project.join("target/release").join(BINARY_NAME));
    // }
    if let Some(dir) = std::env::current_exe().ok().as_deref().and_then(Path::parent) {
        found.push(dir.join(name));
    }
    found
}

pub fn source_binary(candidates: &[PathBuf]) -> Option<PathBuf> {
    candidates.iter().find(|p| p.is_file()).cloned()
}

pub fn copy_if_changed(src: &Path, dst: &Path, mode: u32) -> bool {
    let (Ok(s), d) = (std::fs::metadata(src), std::fs::metadata(dst)) else { return false };
    if let Ok(d) = d {
        let newer = match (d.modified(), s.modified()) {
            (Ok(dm), Ok(sm)) => dm >= sm,
            _ => false,
        };
        if d.len() == s.len() && newer {
            return false;
        }
    }
    let copy = || -> std::io::Result<()> {
        if let Some(dir) = dst.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let name = dst.file_name().unwrap_or_default().to_string_lossy();
        let tmp = dst.with_file_name(format!("{name}.new"));
        std::fs::copy(src, &tmp)?;
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(mode))?;
        std::fs::rename(&tmp, dst)
    };
    match copy() {
        Ok(()) => true,
        Err(e) => {
            viewshot_core::log::line(&format!("Dienst: {} → {}: {e}", src.display(), dst.display()));
            false
        }
    }
}

pub fn write_units(dir: &Path, binary: &Path) -> std::io::Result<bool> {
    let mut changed = false;
    for (name, text) in [(format!("{UNIT}.socket"), socket_unit()), (format!("{UNIT}.service"), service_unit(binary))] {
        let file = dir.join(name);
        if std::fs::read_to_string(&file).ok().as_deref() != Some(text.as_str()) {
            std::fs::create_dir_all(dir)?;
            std::fs::write(&file, text)?;
            changed = true;
        }
    }
    Ok(changed)
}

fn systemctl(args: &[&str]) -> bool {
    Command::new("systemctl")
        .arg("--user")
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn from_system(lib: &Path) -> bool {
    lib.starts_with("/usr") && !lib.starts_with(ocr::SHARE_DIR)
}

fn copy_ocr() {
    let lib_dir = paths::lib_dir();
    if let Some(lib) = ocr::find_onnxruntime().filter(|l| l.parent() != Some(lib_dir.as_path()) && !from_system(l)) {
        if let Some(name) = lib.file_name() {
            copy_if_changed(&lib, &lib_dir.join(name), 0o755);
        }
    }
    let target = models_dir();
    if let Some(models) = ocr::find_models().filter(|m| *m != target) {
        for model in std::fs::read_dir(&models).into_iter().flatten().flatten().map(|e| e.path()) {
            if model.extension().is_some_and(|x| x == "onnx") {
                if let Some(name) = model.file_name() {
                    copy_if_changed(&model, &target.join(name), 0o644);
                }
            }
        }
    }
}

pub fn setup(setup: &Setup) {
    let Some(src) = source_binary(&binary_candidates(setup)) else { return };
    let new_binary = copy_if_changed(&src, &binary(), 0o755);
    copy_ocr();
    let changed = match write_units(&unit_dir(), &binary()) {
        Ok(c) => c,
        Err(e) => {
            viewshot_core::log::line(&format!("Dienst: {}: {e}", unit_dir().display()));
            return;
        }
    };
    if changed {
        systemctl(&["daemon-reload"]);
    }
    systemctl(&["enable", "--now", &format!("{UNIT}.socket")]);
    if new_binary {
        systemctl(&["try-restart", &format!("{UNIT}.service")]);
    }
}

pub fn handles_photos() -> bool {
    unit_dir().join(format!("{UNIT}.socket")).is_file() && binary().is_file()
}

pub fn uninstall() {
    systemctl(&["disable", "--now", &format!("{UNIT}.socket")]);
    systemctl(&["stop", &format!("{UNIT}.service")]);
    let dir = unit_dir();
    for f in [dir.join(format!("{UNIT}.socket")), dir.join(format!("{UNIT}.service")), binary()] {
        std::fs::remove_file(f).ok();
    }
    std::fs::remove_dir_all(models_dir()).ok();
    for e in std::fs::read_dir(paths::lib_dir()).into_iter().flatten().flatten() {
        if e.file_name().to_string_lossy().starts_with("libonnxruntime.so") {
            std::fs::remove_file(e.path()).ok();
        }
    }
    systemctl(&["daemon-reload"]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn units_written_once_and_copy_only_when_changed() {
        let dir = std::env::temp_dir().join(format!("vs-main-service-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let bin = dir.join("lib/viewshot-daemon");
        assert!(write_units(&dir.join("units"), &bin).unwrap());
        assert!(!write_units(&dir.join("units"), &bin).unwrap());
        let service = std::fs::read_to_string(dir.join("units").join(format!("{UNIT}.service"))).unwrap();
        assert!(service.contains(&format!("ExecStart={}", bin.display())));
        assert!(socket_unit().contains("ListenDatagram=127.0.0.1:47932"));

        let src = dir.join("built/viewshot-daemon");
        std::fs::create_dir_all(src.parent().unwrap()).unwrap();
        std::fs::write(&src, b"ELF").unwrap();
        assert_eq!(source_binary(&[dir.join("missing"), src.clone()]), Some(src.clone()));
        assert!(copy_if_changed(&src, &bin, 0o755));
        assert!(!copy_if_changed(&src, &bin, 0o755));
        assert_eq!(std::fs::metadata(&bin).unwrap().permissions().mode() & 0o777, 0o755);
        std::fs::remove_dir_all(&dir).ok();
    }
}
