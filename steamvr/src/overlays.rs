use crate::vr::{cstr, to_matrix, Vr};
use linuxvr_viewshot_layer::frame::EdgeQuad;
use linuxvr_viewshot_layer::icons::{self, PhotoType};
use openvr_sys as sys;

const EDGE_PX: f32 = 4.0;
const EDGE_MAX_PX: u32 = 2048;

pub const RED: [f32; 3] = [1.0, 0.05, 0.05];
pub const WHITE: [f32; 3] = [1.0, 1.0, 1.0];

struct Quad {
    handle: sys::VROverlayHandle_t,
    size: (u32, u32),
    shown: bool,
}

pub struct Overlays {
    edges: Vec<Quad>,
    icon: Quad,
    icon_kind: Option<PhotoType>,
    icon_pixels: Vec<Vec<u8>>,
}

pub fn edge_texture(width_m: f32, height_m: f32) -> (u32, u32) {
    if width_m <= 0.0 || height_m <= 0.0 {
        return (EDGE_PX as u32, EDGE_PX as u32);
    }
    let long = |ratio: f32| ((EDGE_PX * ratio).round() as u32).clamp(EDGE_PX as u32, EDGE_MAX_PX);
    if width_m >= height_m {
        (long(width_m / height_m), EDGE_PX as u32)
    } else {
        (EDGE_PX as u32, long(height_m / width_m))
    }
}

fn check(what: &str, err: sys::EVROverlayError) -> Result<(), String> {
    if err == sys::EVROverlayError_VROverlayError_None {
        Ok(())
    } else {
        Err(format!("{what}: Overlay-Fehler {err}"))
    }
}

fn create(vr: &Vr, key: &str, name: &str, sort: u32) -> Result<Quad, String> {
    let o = vr.overlay;
    let (k, n) = (cstr(key), cstr(name));
    let mut handle = 0;
    unsafe {
        if let Some(find) = o.FindOverlay {
            if find(k.as_ptr() as *mut _, &mut handle) == sys::EVROverlayError_VROverlayError_None && handle != 0 {
                if let Some(destroy) = o.DestroyOverlay {
                    destroy(handle);
                }
                handle = 0;
            }
        }
        check(key, (o.CreateOverlay.ok_or("CreateOverlay")?)(k.as_ptr() as *mut _, n.as_ptr() as *mut _, &mut handle))?;
        if let Some(f) = o.SetOverlaySortOrder {
            f(handle, sort);
        }
    }
    Ok(Quad { handle, size: (0, 0), shown: false })
}

impl Quad {
    fn upload(&mut self, vr: &Vr, size: (u32, u32), pixels: &mut [u8]) {
        if let Some(f) = vr.overlay.SetOverlayRaw {
            unsafe { f(self.handle, pixels.as_mut_ptr() as *mut _, size.0, size.1, 4) };
            self.size = size;
        }
    }

    fn place(&mut self, vr: &Vr, e: &EdgeQuad) {
        let o = vr.overlay;
        unsafe {
            if let Some(f) = o.SetOverlayWidthInMeters {
                f(self.handle, e.width.max(0.0005));
            }
            if let Some(f) = o.SetOverlayTransformAbsolute {
                let mut m = to_matrix(&e.pose);
                f(self.handle, sys::ETrackingUniverseOrigin_TrackingUniverseStanding, &mut m);
            }
            if !self.shown {
                if let Some(f) = o.ShowOverlay {
                    f(self.handle);
                }
                self.shown = true;
            }
        }
    }

    fn hide(&mut self, vr: &Vr) {
        if self.shown {
            if let Some(f) = vr.overlay.HideOverlay {
                unsafe { f(self.handle) };
            }
            self.shown = false;
        }
    }

    fn destroy(&mut self, vr: &Vr) {
        if let Some(f) = vr.overlay.DestroyOverlay {
            unsafe { f(self.handle) };
        }
    }
}

impl Overlays {
    pub fn new(vr: &Vr) -> Result<Self, String> {
        let mut edges = Vec::new();
        for i in 0..4 {
            edges.push(create(vr, &format!("yakuda.viewshot.edge{i}"), "ViewShot", 10)?);
        }
        Ok(Self {
            edges,
            icon: create(vr, "yakuda.viewshot.icon", "ViewShot", 11)?,
            icon_kind: None,
            icon_pixels: icons::pixels(false).unwrap_or_default(),
        })
    }

    pub fn show(&mut self, vr: &Vr, edges: &[EdgeQuad; 4], color: [f32; 3], icon: Option<(EdgeQuad, PhotoType)>) {
        for (q, e) in self.edges.iter_mut().zip(edges) {
            let size = edge_texture(e.width, e.height);
            if q.size != size {
                let mut white = vec![255u8; (size.0 * size.1 * 4) as usize];
                q.upload(vr, size, &mut white);
            }
            if let Some(f) = vr.overlay.SetOverlayColor {
                unsafe { f(q.handle, color[0], color[1], color[2]) };
            }
            q.place(vr, e);
        }
        match icon {
            Some((e, kind)) => {
                if self.icon_kind != Some(kind) {
                    if let Some(px) = self.icon_pixels.get(kind.index() as usize) {
                        let mut px = px.clone();
                        self.icon.upload(vr, (icons::ICON_SIZE, icons::ICON_SIZE), &mut px);
                        self.icon_kind = Some(kind);
                    }
                }
                self.icon.place(vr, &e);
            }
            None => self.icon.hide(vr),
        }
    }

    pub fn hide(&mut self, vr: &Vr) {
        for q in self.edges.iter_mut() {
            q.hide(vr);
        }
        self.icon.hide(vr);
    }

    pub fn destroy(&mut self, vr: &Vr) {
        for q in self.edges.iter_mut() {
            q.destroy(vr);
        }
        self.icon.destroy(vr);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edge_texture_keeps_aspect() {
        assert_eq!(edge_texture(0.5, 0.004), (500, 4));
        assert_eq!(edge_texture(0.004, 0.3), (4, 300));
        assert_eq!(edge_texture(10.0, 0.001), (EDGE_MAX_PX, 4));
        assert_eq!(edge_texture(0.0, 1.0), (4, 4));
    }
}
