use crate::vr::{cstr, Vr};
use linuxvr_viewshot_layer::log;
use openvr_sys as sys;
use std::path::{Path, PathBuf};

pub const APP_KEY: &str = "yakuda.linuxvr-viewshot";

pub fn manifest_text(binary: &Path) -> String {
    let doc = serde_json::json!({
        "source": "builtin",
        "applications": [{
            "app_key": APP_KEY,
            "launch_type": "binary",
            "binary_path_linux": binary.display().to_string(),
            "is_dashboard_overlay": true,
            "strings": {
                "en_us": { "name": "ViewShot", "description": "Photos in VR with a hand-frame gesture" },
                "de_de": { "name": "ViewShot", "description": "Fotos in VR mit der Hand-Rahmen-Geste" }
            }
        }]
    });
    serde_json::to_string_pretty(&doc).unwrap_or_default()
}

fn manifest_path() -> PathBuf {
    crate::input::manifest_dir().join("viewshot.vrmanifest")
}

pub fn register(vr: &Vr, on: bool) -> Result<(), String> {
    let apps = vr.apps;
    let key = cstr(APP_KEY);
    let path = manifest_path();
    if on {
        let binary = std::env::current_exe().map_err(|e| e.to_string())?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::write(&path, manifest_text(&binary)).map_err(|e| e.to_string())?;
        let p = cstr(&path.display().to_string());
        unsafe {
            let err = (apps.AddApplicationManifest.ok_or("AddApplicationManifest")?)(p.as_ptr() as *mut _, false);
            if err != sys::EVRApplicationError_VRApplicationError_None {
                return Err(format!("AddApplicationManifest: Fehler {err}"));
            }
            let err = (apps.SetApplicationAutoLaunch.ok_or("SetApplicationAutoLaunch")?)(key.as_ptr() as *mut _, true);
            if err != sys::EVRApplicationError_VRApplicationError_None {
                return Err(format!("SetApplicationAutoLaunch: Fehler {err}"));
            }
        }
        log!("SteamVR: Autostart eingerichtet ({})", binary.display());
    } else {
        unsafe {
            if let Some(f) = apps.SetApplicationAutoLaunch {
                f(key.as_ptr() as *mut _, false);
            }
            if let Some(f) = apps.RemoveApplicationManifest {
                let p = cstr(&path.display().to_string());
                f(p.as_ptr() as *mut _);
            }
        }
        log!("SteamVR: Autostart entfernt");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_has_key_and_binary() {
        let text = manifest_text(Path::new("/usr/lib/linuxvr-viewshot/viewshot-steamvr"));
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        let app = &v["applications"][0];
        assert_eq!(app["app_key"], APP_KEY);
        assert_eq!(app["binary_path_linux"], "/usr/lib/linuxvr-viewshot/viewshot-steamvr");
        assert_eq!(app["is_dashboard_overlay"], true);
    }
}
