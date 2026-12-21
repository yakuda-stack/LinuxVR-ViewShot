use crate::pages::main_page::{install, service};
use std::path::{Path, PathBuf};
use viewshot_backend::{self as backend, Choice};
use viewshot_core::paths;

pub fn binary() -> Option<PathBuf> {
    service::source_binary(&service::named_candidates(&install::current(), service::STEAMVR_NAME))
}

pub fn running() -> bool {
    backend::process_running(&["viewshot-steamv"])
}

pub fn stable_copy(src: &Path, package_dir: &Path, lib_dir: &Path) -> PathBuf {
    if src.starts_with(package_dir) {
        return src.to_path_buf();
    }
    let dst = lib_dir.join(service::STEAMVR_NAME);
    std::fs::create_dir_all(lib_dir).ok();
    service::copy_if_changed(src, &dst, 0o755);
    if dst.is_file() {
        dst
    } else {
        src.to_path_buf()
    }
}

pub fn start() -> bool {
    let Some(src) = binary() else { return false };
    let run = stable_copy(&src, Path::new(install::PACKAGE_DIR), &paths::lib_dir());
    std::process::Command::new(run).spawn().is_ok()
}

pub fn status_key(choice: Choice, detected: Option<Choice>) -> &'static str {
    match (detected, choice) {
        (None, _) => "vr_status_none",
        (Some(Choice::SteamVr), Choice::OpenXr) => "vr_status_steamvr_off",
        (Some(Choice::SteamVr), _) => "vr_status_steamvr",
        (Some(_), Choice::SteamVr) => "vr_status_openxr_off",
        (Some(_), _) => "vr_status_openxr",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_out_of_appimage_but_not_from_package() {
        let dir = std::env::temp_dir().join(format!("vs-steamvr-copy-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let pkg = dir.join("usr/lib/linuxvr-viewshot");
        std::fs::create_dir_all(&pkg).unwrap();
        std::fs::write(pkg.join("viewshot-steamvr"), b"ELF").unwrap();
        assert_eq!(stable_copy(&pkg.join("viewshot-steamvr"), &pkg, &dir.join("lib")), pkg.join("viewshot-steamvr"));
        let mount = dir.join("tmp/.mount_x/lib");
        std::fs::create_dir_all(&mount).unwrap();
        std::fs::write(mount.join("viewshot-steamvr"), b"ELF").unwrap();
        let out = stable_copy(&mount.join("viewshot-steamvr"), &pkg, &dir.join("lib"));
        assert_eq!(out, dir.join("lib/viewshot-steamvr"));
        assert!(out.is_file());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn status_for_each_case() {
        assert_eq!(status_key(Choice::Auto, None), "vr_status_none");
        assert_eq!(status_key(Choice::Auto, Some(Choice::SteamVr)), "vr_status_steamvr");
        assert_eq!(status_key(Choice::OpenXr, Some(Choice::SteamVr)), "vr_status_steamvr_off");
        assert_eq!(status_key(Choice::Auto, Some(Choice::OpenXr)), "vr_status_openxr");
        assert_eq!(status_key(Choice::SteamVr, Some(Choice::OpenXr)), "vr_status_openxr_off");
        for key in ["vr_status_none", "vr_status_steamvr", "vr_status_steamvr_off", "vr_status_openxr", "vr_status_openxr_off"] {
            assert!(crate::texts::has(key), "{key}");
        }
    }
}
