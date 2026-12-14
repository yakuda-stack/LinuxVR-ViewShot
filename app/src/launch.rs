use crate::texts;
use std::path::Path;
use viewshot_core::{paths, settings, stream};

pub const APP_ID: &str = "linuxvr-viewshot";
pub const HELPER_FLAG: &str = "--stream-rec";

pub fn command_from(appimage: Option<String>, exe: Option<String>) -> Vec<String> {
    appimage.filter(|a| !a.is_empty()).or(exe).into_iter().collect()
}

pub fn command() -> Vec<String> {
    let appimage = std::env::var("APPIMAGE").ok();
    let exe = std::env::current_exe().ok().map(|e| e.to_string_lossy().to_string());
    command_from(appimage, exe)
}

pub fn write_command_to(file: &Path, cmd: &[String]) -> std::io::Result<()> {
    if cmd.is_empty() {
        return Ok(());
    }
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(file, serde_json::json!({ "cmd": cmd }).to_string())
}

pub fn register() {
    write_command_to(&stream::command_file(), &command()).ok();
    paths::make_sorted_dirs();
    slint::set_xdg_app_id(APP_ID).ok();
}

pub fn helper_requested(args: &[String]) -> bool {
    args.iter().skip(1).any(|a| a == HELPER_FLAG)
}

pub fn refuse_helper() -> i32 {
    let lang = settings::load_ui().s("language");
    let report = serde_json::json!({ "label": "", "message": texts::t("main_stream_missing", &lang), "busy": false });
    println!("{report}");
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_prefers_appimage() {
        let exe = Some("/usr/bin/linuxvr-viewshot".to_string());
        assert_eq!(command_from(Some("/x/ViewShot.AppImage".into()), exe.clone()), vec!["/x/ViewShot.AppImage"]);
        assert_eq!(command_from(Some(String::new()), exe.clone()), vec!["/usr/bin/linuxvr-viewshot"]);
        assert_eq!(command_from(None, exe), vec!["/usr/bin/linuxvr-viewshot"]);
        assert!(command_from(None, None).is_empty());
    }

    #[test]
    fn command_file_is_read_by_the_service() {
        let dir = std::env::temp_dir().join(format!("vs-launch-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let file = dir.join("state/app_command.json");
        write_command_to(&file, &["/usr/bin/linuxvr-viewshot".to_string()]).unwrap();
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!(v["cmd"], serde_json::json!(["/usr/bin/linuxvr-viewshot"]));
        write_command_to(&dir.join("empty.json"), &[]).unwrap();
        assert!(!dir.join("empty.json").exists());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn helper_flag_only_after_program_name() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(helper_requested(&args(&["linuxvr-viewshot", "--stream-rec", "--setup"])));
        assert!(!helper_requested(&args(&["linuxvr-viewshot"])));
        assert!(!helper_requested(&args(&["--stream-rec"])));
    }
}
