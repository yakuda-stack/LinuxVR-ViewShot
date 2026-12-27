use super::*;
use crate::mirror::view::{self, Eye, Shot, Smoother};
use openxr_sys as xr;

struct Vk {
    _entry: ash::Entry,
    instance: ash::Instance,
    physical: vk::PhysicalDevice,
    device: ash::Device,
    family: u32,
}

impl Vk {
    unsafe fn new() -> Option<Vk> {
        let entry = ash::Entry::load().ok()?;
        let app = vk::ApplicationInfo::default().api_version(vk::API_VERSION_1_0);
        let instance = entry.create_instance(&vk::InstanceCreateInfo::default().application_info(&app), None).ok()?;
        let physical = *instance.enumerate_physical_devices().ok()?.first()?;
        let need = vk::QueueFlags::GRAPHICS | vk::QueueFlags::COMPUTE;
        let families = instance.get_physical_device_queue_family_properties(physical);
        let family = families.iter().position(|f| f.queue_flags.contains(need))? as u32;
        let queues = [vk::DeviceQueueCreateInfo::default().queue_family_index(family).queue_priorities(&[1.0])];
        let device = instance.create_device(physical, &vk::DeviceCreateInfo::default().queue_create_infos(&queues), None).ok()?;
        Some(Vk { _entry: entry, instance, physical, device, family })
    }

    fn handles(&self) -> Handles {
        Handles {
            instance: self.instance.handle().as_raw() as usize,
            physical_device: self.physical.as_raw() as usize,
            device: self.device.handle().as_raw() as usize,
            queue_family: self.family,
            queue_index: 0,
        }
    }

    unsafe fn game_image(&self, w: u32, h: u32, format: vk::Format) -> (vk::Image, vk::DeviceMemory) {
        let info = vk::ImageCreateInfo::default()
            .image_type(vk::ImageType::TYPE_2D)
            .format(format)
            .extent(vk::Extent3D { width: w, height: h, depth: 1 })
            .mip_levels(1)
            .array_layers(2)
            .samples(vk::SampleCountFlags::TYPE_1)
            .usage(vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::TRANSFER_SRC | vk::ImageUsageFlags::TRANSFER_DST);
        let image = self.device.create_image(&info, None).unwrap();
        let req = self.device.get_image_memory_requirements(image);
        let info = vk::MemoryAllocateInfo::default().allocation_size(req.size).memory_type_index(req.memory_type_bits.trailing_zeros());
        let memory = self.device.allocate_memory(&info, None).unwrap();
        self.device.bind_image_memory(image, memory, 0).unwrap();
        (image, memory)
    }
}

fn eyes(ipd: f32) -> [Eye; 2] {
    let eye = |x: f32, l: f32, r: f32| {
        let pose = xr::Posef {
            orientation: xr::Quaternionf { x: 0.0, y: 0.0, z: 0.0, w: 1.0 },
            position: xr::Vector3f { x, y: 0.0, z: 0.0 },
        };
        let fov = xr::Fovf { angle_left: l.atan(), angle_right: r.atan(), angle_up: 1.1f32.atan(), angle_down: (-1.1f32).atan() };
        Eye::new(pose, fov).unwrap()
    };
    [eye(-ipd / 2.0, -1.2, 0.9), eye(ipd / 2.0, -0.9, 1.2)]
}

fn world(x: f32, y: f32) -> [f32; 2] {
    [(x + 1.5) / 3.0 * 255.0, (y + 1.5) / 3.0 * 255.0]
}

fn painted(e: &Eye, w: u32, h: u32, id: u8) -> Vec<u8> {
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for py in 0..h {
        for px in 0..w {
            let x = e.left + (px as f32 + 0.5) / w as f32 * (e.right - e.left);
            let y = e.up - (py as f32 + 0.5) / h as f32 * (e.up - e.down);
            let c = world(x, y);
            out.extend_from_slice(&[id, c[1].round() as u8, c[0].round() as u8, 255]);
        }
    }
    out
}

fn picture(shared: &Shared, seq: &mut u64) -> (u32, u32, Vec<u8>) {
    for _ in 0..500 {
        if let Some(p) = shared.read(seq, |w, h, px| (w, h, px.to_vec())) {
            return p;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("kein Bild");
}

fn save(name: &str, (w, h, px): &(u32, u32, Vec<u8>)) {
    let Some(dir) = std::env::var_os("VIEWSHOT_SHOTS") else { return };
    let file = std::fs::File::create(std::path::Path::new(&dir).join(name)).unwrap();
    let mut enc = png::Encoder::new(file, *w, *h);
    enc.set_color(png::ColorType::Rgb);
    enc.write_header().unwrap().write_image_data(px).unwrap();
}

#[test]
fn both_eyes_become_one_seamless_picture() {
    let Some(vk) = (unsafe { Vk::new() }) else { return };
    let file = std::path::PathBuf::from(format!("/dev/shm/viewshot-test-gpu-{}", std::process::id()));
    let app = Shared::create(&file).unwrap();
    let layer = Arc::new(Shared::open(&file).unwrap());
    let (w, h) = (1400u32, 1400u32);
    let e = eyes(0.0);
    unsafe {
        let ctx = crate::capture::VkCtx::new(
            vk.handles().instance,
            vk.handles().physical_device,
            vk.handles().device,
            vk.family,
            0,
        )
        .unwrap();
        let (image, memory) = vk.game_image(w, h, vk::Format::B8G8R8A8_SRGB);
        ctx.upload_layers(image, &[painted(&e[0], w, h, 0), painted(&e[1], w, h, 200)], w, h).unwrap();
        let mut gpu = Gpu::new(vk.handles(), layer.clone(), Arc::new(Borders::default())).unwrap();
        let format = vk::Format::B8G8R8A8_SRGB.as_raw() as i64;
        let source = |layer| Source { image: image.as_raw(), format, layer, rect: (0, 0, w, h), eye: layer as usize, crop: [0.0; 2] };
        let mut seq = 0;
        for (name, main, both, size, density) in [
            ("links.png", 0usize, false, (1280u32, 720u32), 1.0),
            ("rechts.png", 1, false, (1280, 720), 1.0),
            ("beide_links.png", 0, true, (1920, 1080), 1.0),
            ("beide_rechts.png", 1, true, (640, 360), 2.1),
        ] {
            let shot = Shot { both, zoom: 1.0, shift: 0.0, smooth: 0.0, aspect: 16.0 / 9.0 };
            let push = view::push(&e[main], &e[1 - main], &shot, size, &mut Smoother::default(), 1, 1.0);
            let order = [source(main as u32), source(1 - main as u32)];
            let used = if both { &order[..] } else { &order[..1] };
            while !gpu.frame(used, density, &push).unwrap() {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            let p = picture(&app, &mut seq);
            save(name, &p);
            assert_eq!((p.0, p.1), size);
            let win = push.window;
            for y in (1..size.1 - 1).step_by(7) {
                for x in (1..size.0 - 1).step_by(7) {
                    let i = ((y * size.0 + x) * 3) as usize;
                    let nx = (x as f32 + 0.5) / size.0 as f32 * 2.0 - 1.0;
                    let ny = (y as f32 + 0.5) / size.1 as f32 * 2.0 - 1.0;
                    let want = world(win[0] + nx * win[2], win[1] - ny * win[3]);
                    assert!((p.2[i] as f32 - want[0]).abs() < 2.5, "{name} rot {x},{y}: {} statt {}", p.2[i], want[0]);
                    assert!((p.2[i + 1] as f32 - want[1]).abs() < 2.5, "{name} grün {x},{y}: {} statt {}", p.2[i + 1], want[1]);
                }
            }
            let blue = |x: u32| p.2[((size.1 / 2 * size.0 + x) * 3 + 2) as usize];
            let (left, mid, right) = (blue(2), blue(size.0 / 2), blue(size.0 - 3));
            let main_id = main as u8 * 200;
            assert!(mid.abs_diff(main_id) < 3);
            if both {
                assert!(left < 3 && right > 197, "{name}: links {left}, rechts {right}");
            } else {
                assert!(left.abs_diff(main_id) < 3 && right.abs_diff(main_id) < 3);
            }
        }
        for _ in 0..200 {
            let shot = Shot { both: true, zoom: 1.1, shift: 0.0, smooth: 0.0, aspect: 16.0 / 9.0 };
            let push = view::push(&e[0], &e[1], &shot, (1280, 720), &mut Smoother::default(), 1, 1.0);
            gpu.frame(&[source(0), source(1)], 1.0, &push).unwrap();
        }
        let bad = Source { format: 0, ..source(0) };
        while gpu.targets.as_ref().is_some_and(|t| t.slots.iter().any(|s| s.busy.load(Ordering::Acquire))) {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let shot = Shot { both: false, zoom: 1.0, shift: 0.0, smooth: 0.0, aspect: 16.0 / 9.0 };
        let push = view::push(&e[0], &e[1], &shot, (1920, 1080), &mut Smoother::default(), 1, 1.0);
        assert!(matches!(gpu.frame(&[bad], 1.0, &push), Err(Fail::Unsupported(_))));
        drop(gpu);
        drop(ctx);
        vk.device.device_wait_idle().unwrap();
        vk.device.destroy_image(image, None);
        vk.device.free_memory(memory, None);
        vk.device.destroy_device(None);
        vk.instance.destroy_instance(None);
    }
    app.close();
}

#[test]
fn a_black_edge_from_the_game_disappears() {
    let Some(vk) = (unsafe { Vk::new() }) else { return };
    let file = std::path::PathBuf::from(format!("/dev/shm/viewshot-test-edge-{}", std::process::id()));
    let app = Shared::create(&file).unwrap();
    let layer = Arc::new(Shared::open(&file).unwrap());
    let (w, h) = (1400u32, 1400u32);
    let e = eyes(0.0);
    let banded = |eye: &Eye, id: u8, left: bool| {
        let mut out = painted(eye, w, h, id);
        for row in out.chunks_exact_mut(w as usize * 4) {
            let start = if left { 0 } else { (w - 140) as usize * 4 };
            row[start..start + 140 * 4].fill(0);
        }
        out
    };
    unsafe {
        let hs = vk.handles();
        let ctx = crate::capture::VkCtx::new(hs.instance, hs.physical_device, hs.device, vk.family, 0).unwrap();
        let (image, memory) = vk.game_image(w, h, vk::Format::B8G8R8A8_SRGB);
        ctx.upload_layers(image, &[banded(&e[0], 0, false), banded(&e[1], 200, true)], w, h).unwrap();
        let borders = Arc::new(Borders::default());
        let mut gpu = Gpu::new(vk.handles(), layer.clone(), borders.clone()).unwrap();
        let format = vk::Format::B8G8R8A8_SRGB.as_raw() as i64;
        let mut seq = 0;
        for (name, main, both) in [("rand_rechts", 1usize, true), ("rand_links", 0, true), ("rand_ein_auge", 1, false)] {
            let mut show = |label: &str| {
                let crops = [borders.crop(0), borders.crop(1)];
                let cut = [0, 1].map(|i| e[i].cropped(crops[i]));
                let shot = Shot { both, zoom: 1.0, shift: 0.0, smooth: 0.0, aspect: 16.0 / 9.0 };
                let push = view::push(&cut[main], &cut[1 - main], &shot, (1280, 720), &mut Smoother::default(), 1, 1.0);
                let source = |i: usize| Source { image: image.as_raw(), format, layer: i as u32, rect: (0, 0, w, h), eye: i, crop: crops[i] };
                let order = [source(main), source(1 - main)];
                while !gpu.frame(if both { &order[..] } else { &order[..1] }, 1.0, &push).unwrap() {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                let p = picture(&app, &mut seq);
                save(&format!("{name}_{label}.png"), &p);
                std::thread::sleep(std::time::Duration::from_millis(20));
                let win = push.window;
                let mut worst = 0.0f32;
                for x in 2..1278u32 {
                    let i = ((360 * 1280 + x) * 3) as usize;
                    let want = world(win[0] + ((x as f32 + 0.5) / 640.0 - 1.0) * win[2], 0.0);
                    worst = worst.max((p.2[i] as f32 - want[0]).abs());
                }
                worst
            };
            if name == "rand_rechts" {
                assert!(show("vorher") > 40.0);
            }
            (0..4).for_each(|_| {
                show("lernt");
            });
            let worst = show("nachher");
            assert!(worst < 3.0, "{name}: {worst}");
        }
        drop(gpu);
        drop(ctx);
        vk.device.device_wait_idle().unwrap();
        vk.device.destroy_image(image, None);
        vk.device.free_memory(memory, None);
        vk.device.destroy_device(None);
        vk.instance.destroy_instance(None);
    }
    app.close();
}
