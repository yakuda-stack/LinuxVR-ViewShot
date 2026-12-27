use openxr_sys as xr;

pub const SEAM_DEPTH: f32 = 3.0;
const SMOOTH_MARGIN: f32 = 0.15;
const SMOOTH_MAX_S: f32 = 0.6;

#[derive(Clone, Copy, Debug)]
pub struct Eye {
    pub pose: xr::Posef,
    pub left: f32,
    pub right: f32,
    pub up: f32,
    pub down: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub both: bool,
    pub zoom: f32,
    pub shift: f32,
    pub smooth: f32,
    pub aspect: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Window {
    pub cx: f32,
    pub cy: f32,
    pub hw: f32,
    pub hh: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Push {
    pub q: [[f32; 4]; 2],
    pub t: [[f32; 4]; 2],
    pub fov: [[f32; 4]; 2],
    pub window: [f32; 4],
    pub size: [u32; 2],
    pub inset: f32,
    pub feather: f32,
}

type Q = [f32; 4];

fn quat(q: xr::Quaternionf) -> Q {
    normalize([q.x, q.y, q.z, q.w])
}

fn normalize(q: Q) -> Q {
    let n = q.iter().map(|v| v * v).sum::<f32>().sqrt();
    if n.is_finite() && n > 1e-6 { q.map(|v| v / n) } else { [0.0, 0.0, 0.0, 1.0] }
}

fn conj(q: Q) -> Q {
    [-q[0], -q[1], -q[2], q[3]]
}

fn mul(a: Q, b: Q) -> Q {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}

fn rotate(q: Q, v: [f32; 3]) -> [f32; 3] {
    let r = mul(mul(q, [v[0], v[1], v[2], 0.0]), conj(q));
    [r[0], r[1], r[2]]
}

fn blend(a: Q, b: Q, t: f32) -> Q {
    let dot: f32 = (0..4).map(|i| a[i] * b[i]).sum();
    let s = if dot < 0.0 { -1.0 } else { 1.0 };
    normalize(std::array::from_fn(|i| a[i] + (b[i] * s - a[i]) * t))
}

impl Eye {
    pub fn new(pose: xr::Posef, fov: xr::Fovf) -> Option<Eye> {
        let eye = Eye {
            pose,
            left: fov.angle_left.tan(),
            right: fov.angle_right.tan(),
            up: fov.angle_up.tan(),
            down: fov.angle_down.tan(),
        };
        let ok = [eye.left, eye.right, eye.up, eye.down].iter().all(|v| v.is_finite());
        (ok && (eye.right - eye.left).abs() > 0.01 && (eye.up - eye.down).abs() > 0.01).then_some(eye)
    }

    pub fn cropped(self, crop: [f32; 2]) -> Eye {
        let wide = self.right - self.left;
        Eye { left: self.left + wide * crop[0], right: self.right - wide * crop[1], ..self }
    }

    fn sees(&self, q: Q, t: [f32; 4], ray: [f32; 3]) -> bool {
        let r = rotate(q, ray);
        let p = [r[0] + t[0], r[1] + t[1], r[2] + t[2]];
        if p[2] >= -1e-4 {
            return false;
        }
        let (x, y) = (p[0] / -p[2], p[1] / -p[2]);
        let u = (x - self.left) / (self.right - self.left);
        let v = (self.up - y) / (self.up - self.down);
        (-0.001..=1.001).contains(&u) && (-0.001..=1.001).contains(&v)
    }
}

pub fn window(main: &Eye, side: &Eye, shot: &Shot) -> Window {
    let (mut l, mut r) = (main.left.min(main.right), main.left.max(main.right));
    let (mut up, mut dn) = (main.up.max(main.down), main.up.min(main.down));
    if shot.both {
        let q = mul(conj(quat(main.pose.orientation)), quat(side.pose.orientation));
        for x in [side.left, side.right] {
            let p = rotate(q, [x, 0.0, -1.0]);
            if p[2] < -0.05 {
                l = l.min(p[0] / -p[2]);
                r = r.max(p[0] / -p[2]);
            }
        }
        up = up.min(side.up.max(side.down));
        dn = dn.max(side.up.min(side.down));
    }
    let keep = 1.0 - SMOOTH_MARGIN * shot.smooth.clamp(0.0, 1.0);
    let half_h = (up - dn) * 0.5;
    let hw = ((r - l) * 0.5 * keep).min(half_h * keep * shot.aspect) / shot.zoom.clamp(1.0, 4.0);
    let hh = hw / shot.aspect;
    let free = (half_h - hh).max(0.0);
    Window { cx: (l + r) * 0.5, cy: (up + dn) * 0.5 + free * shot.shift.clamp(-1.0, 1.0), hw, hh }
}

#[derive(Default)]
pub struct Smoother {
    last: Option<(u64, Q)>,
}

impl Smoother {
    fn follow(&mut self, space: u64, head: Q, smooth: f32, dt: f32) -> Q {
        let tau = SMOOTH_MAX_S * smooth.clamp(0.0, 1.0);
        let q = match self.last {
            Some((s, q)) if s == space && tau > 0.001 && dt < 1.0 => blend(q, head, 1.0 - (-dt / tau).exp()),
            _ => head,
        };
        self.last = Some((space, q));
        q
    }
}

fn eye_push(eye: &Eye, camera: Q, origin: xr::Vector3f) -> (Q, [f32; 4]) {
    let inv = conj(quat(eye.pose.orientation));
    let p = eye.pose.position;
    let off = rotate(inv, [origin.x - p.x, origin.y - p.y, origin.z - p.z]);
    let t = if off.iter().all(|v| v.is_finite()) { off.map(|v| v / SEAM_DEPTH) } else { [0.0; 3] };
    (mul(inv, camera), [t[0], t[1], t[2], 0.0])
}

pub fn push(main: &Eye, side: &Eye, shot: &Shot, size: (u32, u32), smoother: &mut Smoother, space: u64, dt: f32) -> Push {
    let w = window(main, side, shot);
    let head = quat(main.pose.orientation);
    let mut camera = smoother.follow(space, head, shot.smooth, dt);
    let build = |camera: Q| {
        let origin = main.pose.position;
        let ((q0, t0), (q1, mut t1)) = (eye_push(main, camera, origin), eye_push(side, camera, origin));
        t1[3] = if shot.both { 1.0 } else { 0.0 };
        ([q0, q1], [t0, t1])
    };
    let covered = |camera: Q| {
        let (q, t) = build(camera);
        [-1.0, 0.0, 1.0].iter().all(|x| {
            [-1.0, 1.0].iter().all(|y| {
                let ray = [w.cx + x * w.hw, w.cy + y * w.hh, -1.0];
                main.sees(q[0], t[0], ray) || (shot.both && side.sees(q[1], t[1], ray))
            })
        })
    };
    if shot.smooth > 0.0 && !covered(camera) {
        let (mut inside, mut outside) = (0.0, 1.0);
        for _ in 0..8 {
            let mid = (inside + outside) * 0.5;
            if covered(blend(head, camera, mid)) { inside = mid } else { outside = mid }
        }
        camera = blend(head, camera, inside);
        smoother.last = Some((space, camera));
    }
    let (q, t) = build(camera);
    let fov = |e: &Eye| [e.left, e.right, e.up, e.down];
    Push {
        q,
        t,
        fov: [fov(main), fov(side)],
        window: [w.cx, w.cy, w.hw, w.hh],
        size: [size.0, size.1],
        inset: 0.02,
        feather: 0.06,
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn eyes() -> (Eye, Eye) {
        let pose = |x: f32| xr::Posef {
            orientation: xr::Quaternionf { x: 0.0, y: 0.0, z: 0.0, w: 1.0 },
            position: xr::Vector3f { x, y: 1.6, z: 0.0 },
        };
        let fov = |l: f32, r: f32| xr::Fovf {
            angle_left: l.atan(),
            angle_right: r.atan(),
            angle_up: 1.1f32.atan(),
            angle_down: (-1.1f32).atan(),
        };
        (Eye::new(pose(-0.032), fov(-1.2, 0.9)).unwrap(), Eye::new(pose(0.032), fov(-0.9, 1.2)).unwrap())
    }

    fn shot(both: bool) -> Shot {
        Shot { both, zoom: 1.0, shift: 0.0, smooth: 0.0, aspect: 16.0 / 9.0 }
    }

    #[test]
    fn both_eyes_give_a_wider_picture() {
        let (l, r) = eyes();
        let one = window(&l, &r, &shot(false));
        let both = window(&l, &r, &shot(true));
        assert!((one.hw - 1.05).abs() < 1e-3 && (one.cx + 0.15).abs() < 1e-3);
        assert!((both.hw - 1.2).abs() < 1e-3 && both.cx.abs() < 1e-3);
        assert!((both.hw / both.hh - 16.0 / 9.0).abs() < 1e-3);
    }

    #[test]
    fn a_cropped_inner_edge_keeps_the_wide_picture() {
        let (l, r) = eyes();
        let cut = r.cropped([0.1, 0.0]);
        assert!((cut.left + 0.69).abs() < 1e-3 && cut.right == r.right);
        let (before, after) = (window(&r, &l, &shot(true)), window(&cut, &l, &shot(true)));
        assert!((before.hw - after.hw).abs() < 1e-3 && (before.cx - after.cx).abs() < 1e-3);
        assert!(window(&cut, &l, &shot(false)).hw < 1.0);
    }

    #[test]
    fn zoom_and_shift_stay_inside() {
        let (l, r) = eyes();
        let s = Shot { zoom: 1.5, shift: 1.0, ..shot(true) };
        let w = window(&l, &r, &s);
        assert!((w.hw - 0.8).abs() < 1e-3);
        assert!((w.cy + w.hh - 1.1).abs() < 1e-3);
        let w = window(&l, &r, &Shot { shift: -1.0, ..s });
        assert!((w.cy - w.hh + 1.1).abs() < 1e-3);
    }

    #[test]
    fn smoothing_never_leaves_the_picture() {
        let (mut l, mut r) = eyes();
        let s = Shot { smooth: 1.0, ..shot(true) };
        let mut smoother = Smoother::default();
        for i in 0..120 {
            let a = i as f32 * 0.05;
            let q = xr::Quaternionf { x: 0.0, y: (a / 2.0).sin(), z: 0.0, w: (a / 2.0).cos() };
            l.pose.orientation = q;
            r.pose.orientation = q;
            let p = push(&l, &r, &s, (1920, 1080), &mut smoother, 1, 1.0 / 60.0);
            for x in [-1.0, 1.0] {
                for y in [-1.0, 1.0] {
                    let ray = [p.window[0] + x * p.window[2], p.window[1] + y * p.window[3], -1.0];
                    assert!(l.sees(p.q[0], p.t[0], ray) || r.sees(p.q[1], p.t[1], ray), "Bild {i}");
                }
            }
        }
    }

    #[test]
    fn push_fits_the_guaranteed_size() {
        assert_eq!(std::mem::size_of::<Push>(), 128);
    }
}
