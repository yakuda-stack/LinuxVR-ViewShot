use openvr_sys as sys;
use openxr_sys as xr;
use std::ffi::CString;

pub struct Vr {
    pub system: &'static sys::VR_IVRSystem_FnTable,
    pub overlay: &'static sys::VR_IVROverlay_FnTable,
    pub input: &'static sys::VR_IVRInput_FnTable,
    pub compositor: &'static sys::VR_IVRCompositor_FnTable,
    pub apps: &'static sys::VR_IVRApplications_FnTable,
}

fn version(raw: &[u8]) -> String {
    String::from_utf8_lossy(raw).trim_end_matches('\0').to_string()
}

unsafe fn table<T>(raw: &[u8]) -> Result<&'static T, String> {
    let name = CString::new(format!("FnTable:{}", version(raw))).map_err(|e| e.to_string())?;
    let mut err = sys::EVRInitError_VRInitError_None;
    let ptr = sys::VR_GetGenericInterface(name.as_ptr(), &mut err);
    if err != sys::EVRInitError_VRInitError_None || ptr == 0 {
        return Err(format!("{}: {}", version(raw), init_error(err)));
    }
    Ok(&*(ptr as *const T))
}

pub fn init_error(err: sys::EVRInitError) -> String {
    unsafe {
        let p = sys::VR_GetVRInitErrorAsEnglishDescription(err);
        if p.is_null() {
            format!("Fehler {err}")
        } else {
            std::ffi::CStr::from_ptr(p).to_string_lossy().into_owned()
        }
    }
}

impl Vr {
    pub fn init() -> Result<Self, String> {
        unsafe {
            let mut err = sys::EVRInitError_VRInitError_None;
            sys::VR_InitInternal(&mut err, sys::EVRApplicationType_VRApplication_Overlay);
            if err != sys::EVRInitError_VRInitError_None {
                return Err(init_error(err));
            }
            Ok(Self {
                system: table(sys::IVRSystem_Version)?,
                overlay: table(sys::IVROverlay_Version)?,
                input: table(sys::IVRInput_Version)?,
                compositor: table(sys::IVRCompositor_Version)?,
                apps: table(sys::IVRApplications_Version)?,
            })
        }
    }

    pub fn shutdown(&self) {
        unsafe { sys::VR_ShutdownInternal() }
    }

    pub fn quit_requested(&self) -> bool {
        let Some(poll) = self.system.PollNextEvent else { return false };
        let mut quit = false;
        unsafe {
            let mut event: sys::VREvent_t = std::mem::zeroed();
            while poll(&mut event, std::mem::size_of::<sys::VREvent_t>() as u32) {
                if event.eventType == sys::EVREventType_VREvent_Quit {
                    quit = true;
                }
            }
        }
        quit
    }

    pub fn hmd_pose(&self, predict_s: f32) -> Option<xr::Posef> {
        let f = self.system.GetDeviceToAbsoluteTrackingPose?;
        unsafe {
            let mut poses: [sys::TrackedDevicePose_t; 1] = std::mem::zeroed();
            f(sys::ETrackingUniverseOrigin_TrackingUniverseStanding, predict_s, poses.as_mut_ptr(), 1);
            poses[0].bPoseIsValid.then(|| to_pose(&poses[0].mDeviceToAbsoluteTracking))
        }
    }

    pub fn eye(&self, right: bool) -> Option<(xr::Posef, xr::Fovf)> {
        let eye = if right { sys::EVREye_Eye_Right } else { sys::EVREye_Eye_Left };
        let head = self.system.GetEyeToHeadTransform?;
        let raw = self.system.GetProjectionRaw?;
        unsafe {
            let offset = to_pose(&head(eye));
            let (mut l, mut r, mut t, mut b) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
            raw(eye, &mut l, &mut r, &mut t, &mut b);
            Some((offset, fov_from_raw(l, r, t, b)))
        }
    }

    pub fn render_size(&self) -> (u32, u32) {
        let Some(f) = self.system.GetRecommendedRenderTargetSize else { return (1440, 1600) };
        let (mut w, mut h) = (0u32, 0u32);
        unsafe { f(&mut w, &mut h) };
        if w == 0 || h == 0 {
            (1440, 1600)
        } else {
            (w, h)
        }
    }

    pub fn wait_frame(&self) {
        match self.overlay.WaitFrameSync {
            Some(f) => unsafe {
                if f(50) != sys::EVROverlayError_VROverlayError_None {
                    std::thread::sleep(std::time::Duration::from_millis(11));
                }
            },
            None => std::thread::sleep(std::time::Duration::from_millis(11)),
        }
    }
}

pub fn fov_from_raw(left: f32, right: f32, top: f32, bottom: f32) -> xr::Fovf {
    xr::Fovf { angle_left: left.atan(), angle_right: right.atan(), angle_up: (-top).atan(), angle_down: (-bottom).atan() }
}

pub fn to_pose(m: &sys::HmdMatrix34_t) -> xr::Posef {
    let r = &m.m;
    let (m00, m01, m02) = (r[0][0], r[0][1], r[0][2]);
    let (m10, m11, m12) = (r[1][0], r[1][1], r[1][2]);
    let (m20, m21, m22) = (r[2][0], r[2][1], r[2][2]);
    let trace = m00 + m11 + m22;
    let (x, y, z, w) = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        ((m21 - m12) / s, (m02 - m20) / s, (m10 - m01) / s, 0.25 * s)
    } else if m00 > m11 && m00 > m22 {
        let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        (0.25 * s, (m01 + m10) / s, (m02 + m20) / s, (m21 - m12) / s)
    } else if m11 > m22 {
        let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        ((m01 + m10) / s, 0.25 * s, (m12 + m21) / s, (m02 - m20) / s)
    } else {
        let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        ((m02 + m20) / s, (m12 + m21) / s, 0.25 * s, (m10 - m01) / s)
    };
    let n = (x * x + y * y + z * z + w * w).sqrt().max(1e-6);
    xr::Posef {
        orientation: xr::Quaternionf { x: x / n, y: y / n, z: z / n, w: w / n },
        position: xr::Vector3f { x: r[0][3], y: r[1][3], z: r[2][3] },
    }
}

pub fn to_matrix(p: &xr::Posef) -> sys::HmdMatrix34_t {
    let q = p.orientation;
    let (x, y, z, w) = (q.x, q.y, q.z, q.w);
    sys::HmdMatrix34_t {
        m: [
            [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w), p.position.x],
            [2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w), p.position.y],
            [2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y), p.position.z],
        ],
    }
}

pub fn cstr(text: &str) -> CString {
    CString::new(text).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_round_trip() {
        let a = 0.7f32;
        let pose = xr::Posef {
            orientation: xr::Quaternionf { x: 0.0, y: (a / 2.0).sin(), z: 0.0, w: (a / 2.0).cos() },
            position: xr::Vector3f { x: 1.0, y: 2.0, z: -3.0 },
        };
        let back = to_pose(&to_matrix(&pose));
        assert!((back.orientation.y - pose.orientation.y).abs() < 1e-5);
        assert!((back.orientation.w - pose.orientation.w).abs() < 1e-5);
        assert_eq!(back.position.z, -3.0);
    }

    #[test]
    fn raw_projection_to_fov() {
        let f = fov_from_raw(-1.0, 1.0, -1.0, 1.0);
        let q = std::f32::consts::FRAC_PI_4;
        assert!((f.angle_left + q).abs() < 1e-5 && (f.angle_right - q).abs() < 1e-5);
        assert!((f.angle_up - q).abs() < 1e-5 && (f.angle_down + q).abs() < 1e-5);
    }
}
