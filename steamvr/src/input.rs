use crate::vr::{cstr, to_pose, Vr};
use linuxvr_viewshot_layer::log;
use openvr_sys as sys;
use openxr_sys as xr;
use std::path::{Path, PathBuf};

const FILES: [(&str, &str); 4] = [
    ("actions.json", include_str!("../bindings/actions.json")),
    ("bindings_knuckles.json", include_str!("../bindings/bindings_knuckles.json")),
    ("bindings_oculus_touch.json", include_str!("../bindings/bindings_oculus_touch.json")),
    ("bindings_vive_controller.json", include_str!("../bindings/bindings_vive_controller.json")),
];

pub fn manifest_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("linuxvr-viewshot")
        .join("steamvr")
}

pub fn write_manifest(dir: &Path) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    for (name, text) in FILES {
        let path = dir.join(name);
        if std::fs::read_to_string(&path).ok().as_deref() != Some(text) {
            std::fs::write(&path, text)?;
        }
    }
    Ok(dir.join("actions.json"))
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Hand {
    pub grip: f32,
    pub trigger: f32,
    pub buttons: bool,
    pub pose: Option<xr::Posef>,
    pub aim: Option<xr::Posef>,
}

pub struct Input {
    set: sys::VRActionSetHandle_t,
    grip: sys::VRActionHandle_t,
    grip_click: sys::VRActionHandle_t,
    trigger: sys::VRActionHandle_t,
    buttons: sys::VRActionHandle_t,
    hand: sys::VRActionHandle_t,
    aim: sys::VRActionHandle_t,
    haptic: sys::VRActionHandle_t,
    sources: [sys::VRInputValueHandle_t; 2],
}

fn check(what: &str, err: sys::EVRInputError) -> Result<(), String> {
    if err == sys::EVRInputError_VRInputError_None {
        Ok(())
    } else {
        Err(format!("{what}: Fehler {err}"))
    }
}

impl Input {
    pub fn new(vr: &Vr) -> Result<Self, String> {
        let i = vr.input;
        let path = write_manifest(&manifest_dir()).map_err(|e| format!("Action-Manifest: {e}"))?;
        let manifest = cstr(&path.display().to_string());
        unsafe {
            check("SetActionManifestPath", (i.SetActionManifestPath.ok_or("SetActionManifestPath")?)(manifest.as_ptr() as *mut _))?;
            let action = |name: &str| -> Result<sys::VRActionHandle_t, String> {
                let mut h = 0;
                let c = cstr(&format!("/actions/viewshot/{name}"));
                check(name, (i.GetActionHandle.ok_or("GetActionHandle")?)(c.as_ptr() as *mut _, &mut h))?;
                Ok(h)
            };
            let source = |name: &str| -> Result<sys::VRInputValueHandle_t, String> {
                let mut h = 0;
                let c = cstr(name);
                check(name, (i.GetInputSourceHandle.ok_or("GetInputSourceHandle")?)(c.as_ptr() as *mut _, &mut h))?;
                Ok(h)
            };
            let mut set = 0;
            let name = cstr("/actions/viewshot");
            check("GetActionSetHandle", (i.GetActionSetHandle.ok_or("GetActionSetHandle")?)(name.as_ptr() as *mut _, &mut set))?;
            Ok(Self {
                set,
                grip: action("in/grip")?,
                grip_click: action("in/grip_click")?,
                trigger: action("in/trigger")?,
                buttons: action("in/buttons")?,
                hand: action("in/hand")?,
                aim: action("in/aim")?,
                haptic: action("out/haptic")?,
                sources: [source("/user/hand/left")?, source("/user/hand/right")?],
            })
        }
    }

    pub fn update(&self, vr: &Vr) -> [Hand; 2] {
        let i = vr.input;
        let mut hands = [Hand::default(); 2];
        unsafe {
            if let Some(f) = i.UpdateActionState {
                let mut active = sys::VRActiveActionSet_t {
                    ulActionSet: self.set,
                    ulRestrictedToDevice: 0,
                    ulSecondaryActionSet: 0,
                    unPadding: 0,
                    nPriority: 0,
                };
                f(&mut active, std::mem::size_of::<sys::VRActiveActionSet_t>() as u32, 1);
            }
            for (k, hand) in hands.iter_mut().enumerate() {
                let src = self.sources[k];
                let click = self.digital(vr, self.grip_click, src);
                hand.grip = self.analog(vr, self.grip, src).max(if click { 1.0 } else { 0.0 });
                hand.trigger = self.analog(vr, self.trigger, src);
                hand.buttons = self.digital(vr, self.buttons, src);
                hand.pose = self.pose(vr, self.hand, src);
                hand.aim = self.pose(vr, self.aim, src);
            }
        }
        hands
    }

    unsafe fn analog(&self, vr: &Vr, action: sys::VRActionHandle_t, src: sys::VRInputValueHandle_t) -> f32 {
        let Some(f) = vr.input.GetAnalogActionData else { return 0.0 };
        let mut d: sys::InputAnalogActionData_t = std::mem::zeroed();
        let ok = f(action, &mut d, std::mem::size_of::<sys::InputAnalogActionData_t>() as u32, src) == sys::EVRInputError_VRInputError_None;
        if ok && d.bActive {
            d.x
        } else {
            0.0
        }
    }

    unsafe fn digital(&self, vr: &Vr, action: sys::VRActionHandle_t, src: sys::VRInputValueHandle_t) -> bool {
        let Some(f) = vr.input.GetDigitalActionData else { return false };
        let mut d: sys::InputDigitalActionData_t = std::mem::zeroed();
        let ok = f(action, &mut d, std::mem::size_of::<sys::InputDigitalActionData_t>() as u32, src) == sys::EVRInputError_VRInputError_None;
        ok && d.bActive && d.bState
    }

    unsafe fn pose(&self, vr: &Vr, action: sys::VRActionHandle_t, src: sys::VRInputValueHandle_t) -> Option<xr::Posef> {
        let f = vr.input.GetPoseActionDataRelativeToNow?;
        let mut d: sys::InputPoseActionData_t = std::mem::zeroed();
        let err = f(
            action,
            sys::ETrackingUniverseOrigin_TrackingUniverseStanding,
            0.0,
            &mut d,
            std::mem::size_of::<sys::InputPoseActionData_t>() as u32,
            src,
        );
        (err == sys::EVRInputError_VRInputError_None && d.bActive && d.pose.bPoseIsValid).then(|| to_pose(&d.pose.mDeviceToAbsoluteTracking))
    }

    pub fn vibrate(&self, vr: &Vr, hand: Option<usize>, ms: u32, amplitude: f32) {
        let Some(f) = vr.input.TriggerHapticVibrationAction else { return };
        let targets: Vec<usize> = match hand {
            Some(h) => vec![h],
            None => vec![0, 1],
        };
        for h in targets {
            let err = unsafe { f(self.haptic, 0.0, ms as f32 / 1000.0, 150.0, amplitude, self.sources[h]) };
            if err != sys::EVRInputError_VRInputError_None {
                log!("SteamVR: Vibration Fehler {err}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_files_are_valid_json() {
        for (name, text) in FILES {
            serde_json::from_str::<serde_json::Value>(text).unwrap_or_else(|e| panic!("{name}: {e}"));
        }
        let actions: serde_json::Value = serde_json::from_str(FILES[0].1).unwrap();
        for b in actions["default_bindings"].as_array().unwrap() {
            let url = b["binding_url"].as_str().unwrap();
            assert!(FILES.iter().any(|(n, _)| *n == url), "{url}");
        }
    }

    #[test]
    fn manifest_is_written_once() {
        let dir = std::env::temp_dir().join(format!("viewshot_manifest_{}", std::process::id()));
        let path = write_manifest(&dir).unwrap();
        assert!(path.ends_with("actions.json") && path.exists());
        let t = std::fs::metadata(&path).unwrap().modified().unwrap();
        write_manifest(&dir).unwrap();
        assert_eq!(std::fs::metadata(&path).unwrap().modified().unwrap(), t);
        std::fs::remove_dir_all(dir).ok();
    }
}
