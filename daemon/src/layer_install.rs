use crate::paths;
use std::path::Path;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

fn replace(target: &Path, write: impl FnOnce(&Path) -> std::io::Result<()>) -> std::io::Result<()> {
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let name = target.file_name().unwrap_or_default().to_string_lossy();
    let tmp = target.with_file_name(format!("{name}.new"));
    write(&tmp)?;
    std::fs::rename(&tmp, target)
}

pub fn install_to(
    layer_so: &Path,
    template: &Path,
    lib: &Path,
    manifest: &Path,
    version_file: &Path,
) -> std::io::Result<()> {
    replace(lib, |tmp| {
        std::fs::copy(layer_so, tmp)?;
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(tmp, std::fs::Permissions::from_mode(0o755))
    })?;
    let text = std::fs::read_to_string(template)?.replace("@LIBRARY_PATH@", &lib.to_string_lossy());
    replace(manifest, |tmp| std::fs::write(tmp, &text))?;
    std::fs::write(version_file, format!("{VERSION}\n"))
}

pub fn install_bundled(layer_so: &Path, template: &Path) -> std::io::Result<()> {
    install_to(layer_so, template, &paths::layer_lib(), &paths::layer_manifest(), &paths::layer_version_file())?;
    std::fs::create_dir_all(paths::photo_dir())
}

pub fn installed_version() -> String {
    std::fs::read_to_string(paths::layer_version_file()).map(|v| v.trim().to_string()).unwrap_or_default()
}

pub fn installed() -> bool {
    paths::layer_manifest().is_file()
}

pub fn outdated() -> bool {
    installed() && installed_version() != VERSION
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installs_lib_manifest_and_version() {
        let dir = std::env::temp_dir().join(format!("viewshot_layer_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let so = dir.join("built.so");
        std::fs::write(&so, b"ELF").unwrap();
        let template = dir.join("manifest.json.in");
        std::fs::write(&template, r#"{"library_path": "@LIBRARY_PATH@"}"#).unwrap();
        let lib = dir.join("lib/linuxvr-viewshot/liblinuxvr_viewshot_layer.so");
        let manifest = dir.join("share/openxr/1/api_layers/implicit.d/linuxvr_viewshot.json");
        let version = dir.join("lib/linuxvr-viewshot/VERSION");
        install_to(&so, &template, &lib, &manifest, &version).unwrap();
        install_to(&so, &template, &lib, &manifest, &version).unwrap();
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(&lib).unwrap().permissions().mode() & 0o777, 0o755);
        let text = std::fs::read_to_string(&manifest).unwrap();
        assert_eq!(text, format!(r#"{{"library_path": "{}"}}"#, lib.display()));
        assert_eq!(std::fs::read_to_string(&version).unwrap(), format!("{VERSION}\n"));
        assert!(!lib.with_file_name("liblinuxvr_viewshot_layer.so.new").exists());
        std::fs::remove_dir_all(&dir).ok();
    }
}
