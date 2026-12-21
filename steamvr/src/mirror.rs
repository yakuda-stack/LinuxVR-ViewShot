use crate::vr::Vr;
use khronos_egl as egl;
use openvr_sys as sys;
use std::ffi::c_void;

const PLATFORM_SURFACELESS_MESA: egl::Enum = 0x31DD;
const GL_TEXTURE_2D: u32 = 0x0DE1;
const GL_TEXTURE_WIDTH: u32 = 0x1000;
const GL_TEXTURE_HEIGHT: u32 = 0x1001;
const GL_RGBA: u32 = 0x1908;
const GL_UNSIGNED_BYTE: u32 = 0x1401;
const GL_PACK_ALIGNMENT: u32 = 0x0D05;

type BindTexture = unsafe extern "system" fn(u32, u32);
type GetTexLevelParameteriv = unsafe extern "system" fn(u32, i32, u32, *mut i32);
type GetTexImage = unsafe extern "system" fn(u32, i32, u32, u32, *mut c_void);
type PixelStorei = unsafe extern "system" fn(u32, i32);
type GetError = unsafe extern "system" fn() -> u32;

struct Gl {
    bind_texture: BindTexture,
    get_tex_level_parameteriv: GetTexLevelParameteriv,
    get_tex_image: GetTexImage,
    pixel_storei: PixelStorei,
    get_error: GetError,
}

pub struct Mirror {
    egl: egl::DynamicInstance<egl::EGL1_4>,
    display: egl::Display,
    context: egl::Context,
    gl: Gl,
    textures: [Option<(sys::glUInt_t, sys::glSharedTextureHandle_t)>; 2],
}

pub struct Picture {
    pub rgba: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

fn proc<T>(e: &egl::DynamicInstance<egl::EGL1_4>, name: &str) -> Result<T, String> {
    let f = e.get_proc_address(name).ok_or_else(|| format!("{name} fehlt"))?;
    Ok(unsafe { std::mem::transmute_copy::<extern "system" fn(), T>(&f) })
}

fn open_display(e: &egl::DynamicInstance<egl::EGL1_4>) -> Result<egl::Display, String> {
    if let Some(e15) = e.upcast::<egl::EGL1_5>() {
        if let Ok(d) = unsafe { e15.get_platform_display(PLATFORM_SURFACELESS_MESA, egl::DEFAULT_DISPLAY, &[egl::ATTRIB_NONE]) } {
            if e.initialize(d).is_ok() {
                return Ok(d);
            }
        }
    }
    let d = unsafe { e.get_display(egl::DEFAULT_DISPLAY) }.ok_or("kein EGL-Display")?;
    e.initialize(d).map_err(|err| format!("eglInitialize: {err}"))?;
    Ok(d)
}

impl Mirror {
    pub fn new() -> Result<Self, String> {
        let e = unsafe { egl::DynamicInstance::<egl::EGL1_4>::load_required() }.map_err(|err| format!("libEGL: {err}"))?;
        let display = open_display(&e)?;
        e.bind_api(egl::OPENGL_API).map_err(|err| format!("eglBindAPI: {err}"))?;
        let config = e
            .choose_first_config(display, &[egl::RENDERABLE_TYPE, egl::OPENGL_BIT, egl::NONE])
            .map_err(|err| format!("eglChooseConfig: {err}"))?
            .ok_or("keine OpenGL-Konfiguration")?;
        let context = e.create_context(display, config, None, &[egl::NONE]).map_err(|err| format!("eglCreateContext: {err}"))?;
        e.make_current(display, None, None, Some(context)).map_err(|err| format!("eglMakeCurrent: {err}"))?;
        let gl = Gl {
            bind_texture: proc(&e, "glBindTexture")?,
            get_tex_level_parameteriv: proc(&e, "glGetTexLevelParameteriv")?,
            get_tex_image: proc(&e, "glGetTexImage")?,
            pixel_storei: proc(&e, "glPixelStorei")?,
            get_error: proc(&e, "glGetError")?,
        };
        Ok(Self { egl: e, display, context, gl, textures: [None, None] })
    }

    fn texture(&mut self, vr: &Vr, eye: usize) -> Result<(sys::glUInt_t, sys::glSharedTextureHandle_t), String> {
        if let Some(t) = self.textures[eye] {
            return Ok(t);
        }
        let f = vr.compositor.GetMirrorTextureGL.ok_or("GetMirrorTextureGL fehlt")?;
        let (mut id, mut handle): (sys::glUInt_t, sys::glSharedTextureHandle_t) = (0, std::ptr::null_mut());
        let which = if eye == 1 { sys::EVREye_Eye_Right } else { sys::EVREye_Eye_Left };
        let err = unsafe { f(which, &mut id, &mut handle) };
        if err != sys::EVRCompositorError_VRCompositorError_None || id == 0 {
            return Err(format!("GetMirrorTextureGL: Fehler {err}"));
        }
        self.textures[eye] = Some((id, handle));
        Ok((id, handle))
    }

    pub fn read(&mut self, vr: &Vr, right: bool) -> Result<Picture, String> {
        self.egl
            .make_current(self.display, None, None, Some(self.context))
            .map_err(|err| format!("eglMakeCurrent: {err}"))?;
        let eye = usize::from(right);
        let (id, handle) = self.texture(vr, eye)?;
        let lock = vr.compositor.LockGLSharedTextureForAccess;
        let unlock = vr.compositor.UnlockGLSharedTextureForAccess;
        let gl = &self.gl;
        unsafe {
            if let Some(f) = lock {
                f(handle);
            }
            (gl.bind_texture)(GL_TEXTURE_2D, id);
            let (mut w, mut h) = (0i32, 0i32);
            (gl.get_tex_level_parameteriv)(GL_TEXTURE_2D, 0, GL_TEXTURE_WIDTH, &mut w);
            (gl.get_tex_level_parameteriv)(GL_TEXTURE_2D, 0, GL_TEXTURE_HEIGHT, &mut h);
            let result = if w <= 0 || h <= 0 {
                Err(format!("Spiegelbild hat keine Größe ({w}x{h})"))
            } else {
                let mut rgba = vec![0u8; (w * h * 4) as usize];
                (gl.pixel_storei)(GL_PACK_ALIGNMENT, 1);
                (gl.get_tex_image)(GL_TEXTURE_2D, 0, GL_RGBA, GL_UNSIGNED_BYTE, rgba.as_mut_ptr() as *mut c_void);
                match (gl.get_error)() {
                    0 => Ok(Picture { rgba, width: w as u32, height: h as u32 }),
                    e => Err(format!("glGetTexImage: GL-Fehler 0x{e:x}")),
                }
            };
            (gl.bind_texture)(GL_TEXTURE_2D, 0);
            if let Some(f) = unlock {
                f(handle);
            }
            result
        }
    }

    pub fn release(&mut self, vr: &Vr) {
        if let Some(f) = vr.compositor.ReleaseSharedGLTexture {
            for (id, handle) in self.textures.iter_mut().filter_map(Option::take) {
                unsafe { f(id, handle) };
            }
        }
        let _ = self.egl.make_current(self.display, None, None, None);
        let _ = self.egl.destroy_context(self.display, self.context);
    }
}

pub fn flip_rows(rgba: &mut [u8], width: u32, height: u32) {
    let row = (width * 4) as usize;
    let h = height as usize;
    for y in 0..h / 2 {
        let (top, bottom) = rgba.split_at_mut((h - 1 - y) * row);
        top[y * row..(y + 1) * row].swap_with_slice(&mut bottom[..row]);
    }
}

pub fn crop_rgb(rgba: &[u8], width: u32, x: i32, y: i32, w: i32, h: i32) -> Vec<u8> {
    let mut out = Vec::with_capacity((w.max(0) * h.max(0) * 3) as usize);
    for row in y..y + h {
        let start = (row as usize * width as usize + x as usize) * 4;
        for px in rgba[start..start + w as usize * 4].as_chunks::<4>().0 {
            out.extend_from_slice(&px[..3]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flip_swaps_rows() {
        let mut px: Vec<u8> = (0..3).flat_map(|r| [r, r, r, 255]).collect();
        flip_rows(&mut px, 1, 3);
        assert_eq!(px.chunks(4).map(|c| c[0]).collect::<Vec<_>>(), vec![2, 1, 0]);
    }

    #[test]
    fn crop_takes_inner_block() {
        let px: Vec<u8> = (0..16u8).flat_map(|i| [i, 0, 0, 255]).collect();
        let out = crop_rgb(&px, 4, 1, 1, 2, 2);
        assert_eq!(out.chunks(3).map(|c| c[0]).collect::<Vec<_>>(), vec![5, 6, 9, 10]);
    }
}
