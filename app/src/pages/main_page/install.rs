use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use viewshot_core::{layer_install, paths};

pub const SCRIPT: &str = "scripts/install-layer.sh";
pub const TEMPLATE: &str = "manifest/linuxvr_viewshot.json.in";
pub const PACKAGE_DIR: &str = "/usr/lib/linuxvr-viewshot";
pub const SYSTEM_MANIFEST: &str = "/usr/share/openxr/1/api_layers/implicit.d/linuxvr_viewshot.json";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    AppImage,
    Source,
    Package,
}

#[derive(Clone, Debug)]
pub struct Setup {
    pub mode: Mode,
    pub project: Option<PathBuf>,
    pub bundled: Option<PathBuf>,
    pub template: Option<PathBuf>,
}

impl Setup {
    pub fn copies_layer(&self) -> bool {
        self.bundled.is_some() && self.template.is_some()
    }

    pub fn script(&self) -> Option<PathBuf> {
        let script = self.project.as_ref()?.join(SCRIPT);
        (self.mode == Mode::Source && script.is_file()).then_some(script)
    }

    pub fn can_install(&self) -> bool {
        self.copies_layer() || self.script().is_some()
    }

    pub fn needs_update(&self) -> bool {
        self.copies_layer() && layer_install::outdated()
    }
}

fn template_in(base: &Path) -> Option<PathBuf> {
    [base.join(TEMPLATE), base.join("share/linuxvr-viewshot").join(TEMPLATE)].into_iter().find(|t| t.is_file())
}

pub fn detect(bases: &[PathBuf], package_dir: &Path, share_dirs: &[PathBuf]) -> Setup {
    for base in bases {
        let layer = base.join("lib").join(paths::LAYER_NAME);
        if layer.is_file() {
            return Setup { mode: Mode::AppImage, project: Some(base.clone()), template: template_in(base), bundled: Some(layer) };
        }
        if base.join(SCRIPT).is_file() {
            return Setup { mode: Mode::Source, project: Some(base.clone()), bundled: None, template: None };
        }
    }
    let layer = package_dir.join(paths::LAYER_NAME);
    let template = std::iter::once(package_dir.to_path_buf()).chain(share_dirs.iter().cloned()).find_map(|d| template_in(&d));
    Setup { mode: Mode::Package, project: None, bundled: layer.is_file().then_some(layer), template }
}

pub fn search_bases() -> Vec<PathBuf> {
    let mut bases: Vec<PathBuf> = Vec::new();
    let exe = std::env::current_exe().ok().and_then(|e| e.canonicalize().ok());
    let cwd = std::env::current_dir().ok();
    for start in [exe.as_deref().and_then(Path::parent), cwd.as_deref()].into_iter().flatten() {
        for dir in start.ancestors() {
            if !bases.iter().any(|b| b == dir) {
                bases.push(dir.to_path_buf());
            }
        }
    }
    bases
}

pub fn current() -> Setup {
    detect(&search_bases(), Path::new(PACKAGE_DIR), &[PathBuf::from("/usr/share/linuxvr-viewshot")])
}

pub fn legacy_system_layer() -> bool {
    Path::new(SYSTEM_MANIFEST).is_file()
}

pub fn uninstall_user_layer(manifest: &Path, lib: &Path, version_file: &Path) -> std::io::Result<()> {
    for f in [manifest, lib, version_file] {
        match std::fs::remove_file(f) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
    }
    if let Some(dir) = lib.parent() {
        std::fs::remove_dir(dir).ok();
    }
    Ok(())
}

fn progress_of(part: &str) -> Option<u32> {
    let rest = &part[part.find("Building [")?..];
    let after = rest[rest.find(']')? + 1..].trim_start();
    let digits = |s: &str| s.chars().take_while(char::is_ascii_digit).collect::<String>();
    let done = digits(after);
    let total = digits(after[done.len()..].strip_prefix('/')?);
    let (done, total): (u32, u32) = (done.parse().ok()?, total.parse().ok()?);
    (total > 0).then(|| (done * 100 / total).min(99))
}

fn pieces(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    for (i, c) in text.char_indices() {
        if c == '\r' || c == '\n' {
            out.push(&text[start..i]);
            out.push(&text[i..i + 1]);
            start = i + 1;
        }
    }
    out.push(&text[start..]);
    out
}

fn strip_ansi(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' && chars.peek() == Some(&'[') {
            chars.next();
            while let Some(&n) = chars.peek() {
                chars.next();
                if n.is_ascii_alphabetic() {
                    break;
                }
            }
            continue;
        }
        out.push(c);
    }
    out
}

fn squeeze_blank_lines(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut newlines = 0;
    for c in text.chars() {
        newlines = if c == '\n' { newlines + 1 } else { 0 };
        if newlines <= 2 {
            out.push(c);
        }
    }
    out
}

pub fn build_progress(text: &str) -> (Option<u32>, String) {
    let parts = pieces(text);
    let percent = parts.iter().filter_map(|p| progress_of(p)).next_back();
    let keep: String = parts.into_iter().filter(|p| !p.contains("Building [") && *p != "\r").collect();
    (percent, squeeze_blank_lines(&strip_ansi(&keep)))
}

pub fn run_script(script: &Path, project: &Path, mut on_output: impl FnMut(&str)) -> bool {
    let Ok((mut reader, writer)) = std::io::pipe() else { return false };
    let Ok(err_writer) = writer.try_clone() else { return false };
    let cargo_bin = dirs::home_dir().unwrap_or_default().join(".cargo/bin");
    let path = std::env::var("PATH").unwrap_or_else(|_| "/usr/bin:/bin".into());
    let mut cmd = Command::new("bash");
    cmd.arg(script)
        .current_dir(project)
        .env("PATH", format!("{}:{path}", cargo_bin.display()))
        .env("CARGO_TERM_PROGRESS_WHEN", "always")
        .env("CARGO_TERM_PROGRESS_WIDTH", "100")
        .stdin(Stdio::null())
        .stdout(writer)
        .stderr(err_writer);
    let child = cmd.spawn();
    drop(cmd);
    let Ok(mut child) = child else { return false };
    let mut buf = [0u8; 4096];
    let mut pending: Vec<u8> = Vec::new();
    while let Ok(n) = reader.read(&mut buf) {
        if n == 0 {
            break;
        }
        pending.extend_from_slice(&buf[..n]);
        let cut = match std::str::from_utf8(&pending) {
            Ok(_) => pending.len(),
            Err(e) if e.error_len().is_none() => e.valid_up_to(),
            Err(_) => pending.len(),
        };
        let chunk: Vec<u8> = pending.drain(..cut).collect();
        on_output(&String::from_utf8_lossy(&chunk));
    }
    if !pending.is_empty() {
        on_output(&String::from_utf8_lossy(&pending));
    }
    child.wait().map(|s| s.success()).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("vs-main-install-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn touch(path: &Path) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"x").unwrap();
    }

    #[test]
    fn detects_source_appimage_and_package() {
        let dir = temp("detect");
        let project = dir.join("project");
        touch(&project.join(SCRIPT));
        let bin = project.join("target/release");
        let setup = detect(&[bin.clone(), project.join("target"), project.clone()], &dir.join("none"), &[]);
        assert_eq!(setup.mode, Mode::Source);
        assert_eq!(setup.script(), Some(project.join(SCRIPT)));
        assert!(!setup.copies_layer() && setup.can_install());

        let appdir = dir.join("appdir");
        touch(&appdir.join("lib").join(paths::LAYER_NAME));
        touch(&appdir.join(TEMPLATE));
        let setup = detect(&[appdir.join("usr/bin"), appdir.join("usr"), appdir.clone()], &dir.join("none"), &[]);
        assert_eq!(setup.mode, Mode::AppImage);
        assert!(setup.copies_layer() && setup.script().is_none());

        let pkg = dir.join("usr/lib/linuxvr-viewshot");
        touch(&pkg.join(paths::LAYER_NAME));
        let share = dir.join("usr/share/linuxvr-viewshot");
        touch(&share.join(TEMPLATE));
        let setup = detect(&[dir.join("usr/bin")], &pkg, std::slice::from_ref(&share));
        assert_eq!(setup.mode, Mode::Package);
        assert!(setup.copies_layer());
        assert_eq!(setup.template, Some(share.join(TEMPLATE)));

        let setup = detect(&[dir.join("nothing")], &dir.join("none"), &[]);
        assert!(setup.mode == Mode::Package && !setup.can_install());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn uninstall_removes_files_and_empty_folder() {
        let dir = temp("uninstall");
        let lib = dir.join("lib/linuxvr-viewshot").join(paths::LAYER_NAME);
        let version = lib.with_file_name("VERSION");
        let manifest = dir.join("share/implicit.d/linuxvr_viewshot.json");
        for f in [&lib, &version, &manifest] {
            touch(f);
        }
        uninstall_user_layer(&manifest, &lib, &version).unwrap();
        assert!(!lib.parent().unwrap().exists() && !manifest.exists());
        uninstall_user_layer(&manifest, &lib, &version).unwrap();
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn cargo_progress_becomes_percent() {
        let (percent, clean) = build_progress("    Building [=======> ] 180/240: bar\r   Compiling x\n\n\n\nFinished\n");
        assert_eq!(percent, Some(75));
        assert_eq!(clean, "   Compiling x\n\nFinished\n");
        assert_eq!(build_progress("Building [==] 240/240: x\r").0, Some(99));
        assert_eq!(strip_ansi("\x1b[1;32mok\x1b[0m"), "ok");
    }

    #[test]
    fn script_output_is_streamed() {
        let dir = temp("script");
        let script = dir.join(SCRIPT);
        std::fs::create_dir_all(script.parent().unwrap()).unwrap();
        std::fs::write(&script, "echo out\necho err >&2\necho \"$CARGO_TERM_PROGRESS_WHEN\"\nexit 3\n").unwrap();
        let mut log = String::new();
        let ok = run_script(&script, &dir, |s| log.push_str(s));
        assert!(!ok);
        assert!(log.contains("out\n") && log.contains("err\n") && log.contains("always\n"));
        std::fs::remove_dir_all(&dir).ok();
    }
}
