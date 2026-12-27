use super::border::{self, Borders, Crop, PROBE, PROBE_BYTES};
use super::shm::{self, Shared};
use super::view::Push;
use ash::vk::{self, Handle};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, SyncSender};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Instant;

const SLOTS: usize = 3;
const FENCE_NS: u64 = 1_000_000_000;
const EYE_FORMAT: vk::Format = vk::Format::R8G8B8A8_SRGB;
static SHADER: &[u8] = include_bytes!("mirror.spv");

#[derive(Clone, Copy, Debug)]
pub struct Handles {
    pub instance: usize,
    pub physical_device: usize,
    pub device: usize,
    pub queue_family: u32,
    pub queue_index: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct Source {
    pub image: u64,
    pub format: i64,
    pub layer: u32,
    pub rect: (i32, i32, u32, u32),
    pub eye: usize,
    pub crop: Crop,
}

#[derive(Debug, PartialEq)]
pub enum Fail {
    Unsupported(String),
    Gpu(String),
}

struct EyeImage {
    image: vk::Image,
    memory: vk::DeviceMemory,
    view: vk::ImageView,
    size: (u32, u32),
}

struct Buffer {
    buffer: vk::Buffer,
    memory: vk::DeviceMemory,
}

struct Slot {
    cmd: vk::CommandBuffer,
    fence: vk::Fence,
    host: Buffer,
    ptr: usize,
    busy: Arc<AtomicBool>,
}

struct Targets {
    out: (u32, u32),
    eyes: Vec<EyeImage>,
    probes: Vec<EyeImage>,
    pixels: Buffer,
    slots: Vec<Slot>,
}

struct Job {
    fence: vk::Fence,
    ptr: usize,
    size: (u32, u32),
    eyes: [Option<usize>; 2],
    busy: Arc<AtomicBool>,
}

pub struct Gpu {
    _entry: ash::Entry,
    instance: ash::Instance,
    physical_device: vk::PhysicalDevice,
    device: ash::Device,
    queue: vk::Queue,
    pool: vk::CommandPool,
    sampler: vk::Sampler,
    set_layout: vk::DescriptorSetLayout,
    set_pool: vk::DescriptorPool,
    set: vk::DescriptorSet,
    layout: vk::PipelineLayout,
    pipeline: vk::Pipeline,
    targets: Option<Targets>,
    failed: Arc<AtomicBool>,
    jobs: Option<SyncSender<Job>>,
    worker: Option<JoinHandle<()>>,
}

fn gpu<T>(what: &str, r: Result<T, vk::Result>) -> Result<T, Fail> {
    r.map_err(|e| Fail::Gpu(format!("{what}: {e}")))
}

fn work(device: ash::Device, shared: Arc<Shared>, borders: Arc<Borders>, failed: Arc<AtomicBool>, jobs: Receiver<Job>) {
    for job in jobs {
        let done = unsafe { device.wait_for_fences(&[job.fence], true, FENCE_NS) };
        match done {
            Ok(()) => {
                let bytes = job.size.0 as usize * job.size.1 as usize * 3;
                let pixels = unsafe { std::slice::from_raw_parts(job.ptr as *const u8, bytes) };
                shared.publish(job.size.0, job.size.1, pixels);
                for (i, eye) in job.eyes.iter().enumerate() {
                    let Some(eye) = *eye else { continue };
                    let start = (job.ptr + bytes + i * PROBE_BYTES) as *const u8;
                    let rows = unsafe { std::slice::from_raw_parts(start, PROBE_BYTES) };
                    if let Some([l, r]) = borders.update(eye, rows, Instant::now()) {
                        let name = if eye == 0 { "links" } else { "rechts" };
                        crate::log!("VR-Spiegel: schwarzer Rand, Auge {name}: {:.1} % / {:.1} % abgeschnitten", l * 100.0, r * 100.0);
                    }
                }
                job.busy.store(false, Ordering::Release);
            }
            Err(_) => failed.store(true, Ordering::Release),
        }
    }
}

pub fn scaled(size: (u32, u32), density: f32) -> (u32, u32) {
    if density >= 2.0 { ((size.0 / 2).max(1), (size.1 / 2).max(1)) } else { size }
}

impl Gpu {
    pub unsafe fn new(h: Handles, shared: Arc<Shared>, borders: Arc<Borders>) -> Result<Gpu, Fail> {
        let entry = ash::Entry::load().map_err(|e| Fail::Gpu(format!("libvulkan: {e}")))?;
        let instance = ash::Instance::load(entry.static_fn(), vk::Instance::from_raw(h.instance as u64));
        let device = ash::Device::load(instance.fp_v1_0(), vk::Device::from_raw(h.device as u64));
        let physical_device = vk::PhysicalDevice::from_raw(h.physical_device as u64);
        let families = instance.get_physical_device_queue_family_properties(physical_device);
        let need = vk::QueueFlags::GRAPHICS | vk::QueueFlags::COMPUTE;
        if !families.get(h.queue_family as usize).is_some_and(|f| f.queue_flags.contains(need)) {
            return Err(Fail::Unsupported("Queue ohne Grafik/Compute".into()));
        }
        let queue = device.get_device_queue(h.queue_family, h.queue_index);
        let failed = Arc::new(AtomicBool::new(false));
        let mut g = Gpu {
            _entry: entry,
            instance,
            physical_device,
            device,
            queue,
            pool: vk::CommandPool::null(),
            sampler: vk::Sampler::null(),
            set_layout: vk::DescriptorSetLayout::null(),
            set_pool: vk::DescriptorPool::null(),
            set: vk::DescriptorSet::null(),
            layout: vk::PipelineLayout::null(),
            pipeline: vk::Pipeline::null(),
            targets: None,
            failed: failed.clone(),
            jobs: None,
            worker: None,
        };
        g.build(h.queue_family)?;
        let (tx, rx) = std::sync::mpsc::sync_channel(SLOTS);
        let device = g.device.clone();
        let worker = std::thread::Builder::new()
            .name("viewshot-mirror".into())
            .spawn(move || work(device, shared, borders, failed, rx))
            .map_err(|e| Fail::Gpu(format!("Thread: {e}")))?;
        g.jobs = Some(tx);
        g.worker = Some(worker);
        Ok(g)
    }

    unsafe fn build(&mut self, family: u32) -> Result<(), Fail> {
        let d = self.device.clone();
        let pool = vk::CommandPoolCreateInfo::default()
            .queue_family_index(family)
            .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER);
        self.pool = gpu("CommandPool", d.create_command_pool(&pool, None))?;
        let sampler = vk::SamplerCreateInfo::default()
            .mag_filter(vk::Filter::LINEAR)
            .min_filter(vk::Filter::LINEAR)
            .address_mode_u(vk::SamplerAddressMode::CLAMP_TO_EDGE)
            .address_mode_v(vk::SamplerAddressMode::CLAMP_TO_EDGE)
            .address_mode_w(vk::SamplerAddressMode::CLAMP_TO_EDGE);
        self.sampler = gpu("Sampler", d.create_sampler(&sampler, None))?;
        let binding = |i, ty| {
            vk::DescriptorSetLayoutBinding::default()
                .binding(i)
                .descriptor_type(ty)
                .descriptor_count(1)
                .stage_flags(vk::ShaderStageFlags::COMPUTE)
        };
        let bindings = [
            binding(0, vk::DescriptorType::COMBINED_IMAGE_SAMPLER),
            binding(1, vk::DescriptorType::COMBINED_IMAGE_SAMPLER),
            binding(2, vk::DescriptorType::STORAGE_BUFFER),
        ];
        let info = vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings);
        self.set_layout = gpu("SetLayout", d.create_descriptor_set_layout(&info, None))?;
        let sizes = [
            vk::DescriptorPoolSize { ty: vk::DescriptorType::COMBINED_IMAGE_SAMPLER, descriptor_count: 2 },
            vk::DescriptorPoolSize { ty: vk::DescriptorType::STORAGE_BUFFER, descriptor_count: 1 },
        ];
        let info = vk::DescriptorPoolCreateInfo::default().max_sets(1).pool_sizes(&sizes);
        self.set_pool = gpu("DescriptorPool", d.create_descriptor_pool(&info, None))?;
        let layouts = [self.set_layout];
        let info = vk::DescriptorSetAllocateInfo::default().descriptor_pool(self.set_pool).set_layouts(&layouts);
        self.set = gpu("DescriptorSet", d.allocate_descriptor_sets(&info))?[0];
        let ranges = [vk::PushConstantRange {
            stage_flags: vk::ShaderStageFlags::COMPUTE,
            offset: 0,
            size: std::mem::size_of::<Push>() as u32,
        }];
        let info = vk::PipelineLayoutCreateInfo::default().set_layouts(&layouts).push_constant_ranges(&ranges);
        self.layout = gpu("PipelineLayout", d.create_pipeline_layout(&info, None))?;
        let code = ash::util::read_spv(&mut std::io::Cursor::new(SHADER)).map_err(|e| Fail::Gpu(format!("Shader: {e}")))?;
        let module = gpu("Shader", d.create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&code), None))?;
        let stage = vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::COMPUTE)
            .module(module)
            .name(c"main");
        let info = [vk::ComputePipelineCreateInfo::default().stage(stage).layout(self.layout)];
        let pipelines = d.create_compute_pipelines(vk::PipelineCache::null(), &info, None);
        d.destroy_shader_module(module, None);
        self.pipeline = pipelines.map_err(|(_, e)| Fail::Gpu(format!("Pipeline: {e}")))?[0];
        Ok(())
    }

    unsafe fn allocate(
        &self,
        req: vk::MemoryRequirements,
        wishes: &[vk::MemoryPropertyFlags],
    ) -> Result<vk::DeviceMemory, Fail> {
        let props = self.instance.get_physical_device_memory_properties(self.physical_device);
        let found = wishes.iter().find_map(|w| {
            (0..props.memory_type_count).find(|&i| {
                req.memory_type_bits & (1 << i) != 0 && props.memory_types[i as usize].property_flags.contains(*w)
            })
        });
        let index = found.ok_or_else(|| Fail::Gpu("kein passender Speicher".into()))?;
        let info = vk::MemoryAllocateInfo::default().allocation_size(req.size).memory_type_index(index);
        gpu("Speicher", self.device.allocate_memory(&info, None))
    }

    unsafe fn make_buffer(&self, size: u64, usage: vk::BufferUsageFlags, wishes: &[vk::MemoryPropertyFlags]) -> Result<Buffer, Fail> {
        let info = vk::BufferCreateInfo::default().size(size).usage(usage).sharing_mode(vk::SharingMode::EXCLUSIVE);
        let buffer = gpu("Buffer", self.device.create_buffer(&info, None))?;
        let mut b = Buffer { buffer, memory: vk::DeviceMemory::null() };
        let bound = self.allocate(self.device.get_buffer_memory_requirements(buffer), wishes).and_then(|m| {
            b.memory = m;
            gpu("Bind", self.device.bind_buffer_memory(buffer, m, 0))
        });
        if let Err(e) = bound {
            self.free_buffer(&b);
            return Err(e);
        }
        Ok(b)
    }

    unsafe fn free_buffer(&self, b: &Buffer) {
        self.device.destroy_buffer(b.buffer, None);
        self.device.free_memory(b.memory, None);
    }

    unsafe fn make_eye(&self, size: (u32, u32)) -> Result<EyeImage, Fail> {
        let d = &self.device;
        let info = vk::ImageCreateInfo::default()
            .image_type(vk::ImageType::TYPE_2D)
            .format(EYE_FORMAT)
            .extent(vk::Extent3D { width: size.0, height: size.1, depth: 1 })
            .mip_levels(1)
            .array_layers(1)
            .samples(vk::SampleCountFlags::TYPE_1)
            .tiling(vk::ImageTiling::OPTIMAL)
            .usage(vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::TRANSFER_SRC | vk::ImageUsageFlags::SAMPLED);
        let image = gpu("Bild", d.create_image(&info, None))?;
        let mut eye = EyeImage { image, memory: vk::DeviceMemory::null(), view: vk::ImageView::null(), size };
        let wishes = [vk::MemoryPropertyFlags::DEVICE_LOCAL, vk::MemoryPropertyFlags::empty()];
        let made = self.allocate(d.get_image_memory_requirements(image), &wishes).and_then(|m| {
            eye.memory = m;
            gpu("Bind", d.bind_image_memory(image, m, 0))?;
            let info = vk::ImageViewCreateInfo::default()
                .image(image)
                .view_type(vk::ImageViewType::TYPE_2D)
                .format(EYE_FORMAT)
                .subresource_range(range(0));
            eye.view = gpu("ImageView", d.create_image_view(&info, None))?;
            Ok(())
        });
        if let Err(e) = made {
            self.free_eye(&eye);
            return Err(e);
        }
        Ok(eye)
    }

    unsafe fn free_eye(&self, e: &EyeImage) {
        self.device.destroy_image_view(e.view, None);
        self.device.destroy_image(e.image, None);
        self.device.free_memory(e.memory, None);
    }

    unsafe fn make_slot(&self, bytes: u64) -> Result<Slot, Fail> {
        let d = &self.device;
        type F = vk::MemoryPropertyFlags;
        let wishes = [F::HOST_VISIBLE | F::HOST_COHERENT | F::HOST_CACHED, F::HOST_VISIBLE | F::HOST_COHERENT];
        let host = self.make_buffer(bytes, vk::BufferUsageFlags::TRANSFER_DST, &wishes)?;
        let mut slot = Slot {
            cmd: vk::CommandBuffer::null(),
            fence: vk::Fence::null(),
            host,
            ptr: 0,
            busy: Arc::new(AtomicBool::new(false)),
        };
        let made = (|| {
            slot.ptr = gpu("Map", d.map_memory(slot.host.memory, 0, bytes, vk::MemoryMapFlags::empty()))? as usize;
            slot.fence = gpu("Fence", d.create_fence(&vk::FenceCreateInfo::default(), None))?;
            let info = vk::CommandBufferAllocateInfo::default()
                .command_pool(self.pool)
                .level(vk::CommandBufferLevel::PRIMARY)
                .command_buffer_count(1);
            slot.cmd = gpu("CommandBuffer", d.allocate_command_buffers(&info))?[0];
            Ok(())
        })();
        if let Err(e) = made {
            self.free_slot(&slot);
            return Err(e);
        }
        Ok(slot)
    }

    unsafe fn free_slot(&self, s: &Slot) {
        if s.cmd != vk::CommandBuffer::null() {
            self.device.free_command_buffers(self.pool, &[s.cmd]);
        }
        self.device.destroy_fence(s.fence, None);
        self.free_buffer(&s.host);
    }

    unsafe fn free_targets(&mut self) {
        let Some(t) = self.targets.take() else { return };
        t.slots.iter().for_each(|s| self.free_slot(s));
        t.eyes.iter().chain(&t.probes).for_each(|e| self.free_eye(e));
        self.free_buffer(&t.pixels);
    }

    unsafe fn make_targets(&mut self, out: (u32, u32), eyes: &[(u32, u32)]) -> Result<(), Fail> {
        let bytes = out.0 as u64 * out.1 as u64 * 3;
        let wishes = [vk::MemoryPropertyFlags::DEVICE_LOCAL, vk::MemoryPropertyFlags::empty()];
        let usage = vk::BufferUsageFlags::STORAGE_BUFFER | vk::BufferUsageFlags::TRANSFER_SRC;
        let pixels = self.make_buffer(bytes, usage, &wishes)?;
        self.targets = Some(Targets { out, eyes: Vec::new(), probes: Vec::new(), pixels, slots: Vec::new() });
        let made = self.fill_targets(eyes, bytes);
        if made.is_err() {
            self.free_targets();
        }
        made
    }

    unsafe fn fill_targets(&mut self, eyes: &[(u32, u32)], bytes: u64) -> Result<(), Fail> {
        for size in eyes {
            let eye = self.make_eye(*size)?;
            if let Some(t) = self.targets.as_mut() {
                t.eyes.push(eye);
            }
            let probe = self.make_eye(PROBE)?;
            if let Some(t) = self.targets.as_mut() {
                t.probes.push(probe);
            }
        }
        for _ in 0..SLOTS {
            let slot = self.make_slot(bytes + (eyes.len() * PROBE_BYTES) as u64)?;
            if let Some(t) = self.targets.as_mut() {
                t.slots.push(slot);
            }
        }
        let Some(t) = self.targets.as_ref() else { return Ok(()) };
        let image = |i: usize| {
            [vk::DescriptorImageInfo {
                sampler: self.sampler,
                image_view: t.eyes[i.min(t.eyes.len() - 1)].view,
                image_layout: vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
            }]
        };
        let (a, b) = (image(0), image(1));
        let buffer = [vk::DescriptorBufferInfo { buffer: t.pixels.buffer, offset: 0, range: vk::WHOLE_SIZE }];
        let write = |i| vk::WriteDescriptorSet::default().dst_set(self.set).dst_binding(i);
        let sampler = vk::DescriptorType::COMBINED_IMAGE_SAMPLER;
        let writes = [
            write(0).descriptor_type(sampler).image_info(&a),
            write(1).descriptor_type(sampler).image_info(&b),
            write(2).descriptor_type(vk::DescriptorType::STORAGE_BUFFER).buffer_info(&buffer),
        ];
        self.device.update_descriptor_sets(&writes, &[]);
        Ok(())
    }

    unsafe fn check_format(&self, format: i64) -> Result<(), Fail> {
        let vk_format = vk::Format::from_raw(format as i32);
        let props = self.instance.get_physical_device_format_properties(self.physical_device, vk_format);
        let need = vk::FormatFeatureFlags::BLIT_SRC | vk::FormatFeatureFlags::SAMPLED_IMAGE_FILTER_LINEAR;
        if props.optimal_tiling_features.contains(need) {
            Ok(())
        } else {
            Err(Fail::Unsupported(format!("Bildformat {vk_format:?}")))
        }
    }

    pub unsafe fn frame(&mut self, sources: &[Source], density: f32, push: &Push) -> Result<bool, Fail> {
        if self.failed.load(Ordering::Acquire) {
            return Err(Fail::Gpu("GPU antwortet nicht".into()));
        }
        let out = (push.size[0], push.size[1]);
        let size_ok = out.0 > 0 && out.1 > 0 && out.0 <= shm::MAX_WIDTH && out.1 <= shm::MAX_HEIGHT && out.0.is_multiple_of(4);
        if !size_ok || sources.is_empty() || sources.len() > 2 {
            return Err(Fail::Unsupported(format!("Größe {out:?}")));
        }
        let eyes: Vec<(u32, u32)> = sources.iter().map(|s| scaled((s.rect.2, s.rect.3), density)).collect();
        let fits = |t: &Targets| t.out == out && t.eyes.iter().map(|e| e.size).eq(eyes.iter().copied());
        if !self.targets.as_ref().is_some_and(fits) {
            let idle = |t: &Targets| t.slots.iter().all(|s| !s.busy.load(Ordering::Acquire));
            if !self.targets.as_ref().is_none_or(idle) {
                return Ok(false);
            }
            for s in sources {
                self.check_format(s.format)?;
            }
            self.free_targets();
            self.make_targets(out, &eyes)?;
        }
        let Some(t) = self.targets.as_ref() else { return Ok(false) };
        let Some(slot) = t.slots.iter().find(|s| !s.busy.load(Ordering::Acquire)) else { return Ok(false) };
        self.record(t, slot, sources, push)?;
        gpu("Fence", self.device.reset_fences(&[slot.fence]))?;
        let cmds = [slot.cmd];
        let submit = [vk::SubmitInfo::default().command_buffers(&cmds)];
        gpu("Submit", self.device.queue_submit(self.queue, &submit, slot.fence))?;
        slot.busy.store(true, Ordering::Release);
        let job = Job { fence: slot.fence, ptr: slot.ptr, size: out, eyes: [0, 1].map(|i| sources.get(i).map(|s| s.eye)), busy: slot.busy.clone() };
        let sent = self.jobs.as_ref().is_some_and(|j| j.try_send(job).is_ok());
        if !sent {
            self.failed.store(true, Ordering::Release);
            return Err(Fail::Gpu("Kopier-Thread beendet".into()));
        }
        Ok(true)
    }

    unsafe fn record(&self, t: &Targets, slot: &Slot, sources: &[Source], push: &Push) -> Result<(), Fail> {
        type A = vk::AccessFlags;
        type L = vk::ImageLayout;
        type S = vk::PipelineStageFlags;
        let d = &self.device;
        let cmd = slot.cmd;
        let begin = vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
        gpu("Begin", d.begin_command_buffer(cmd, &begin))?;
        let barrier = |image, layer, from: (L, A), to: (L, A)| {
            vk::ImageMemoryBarrier::default()
                .image(image)
                .subresource_range(range(layer))
                .old_layout(from.0)
                .src_access_mask(from.1)
                .new_layout(to.0)
                .dst_access_mask(to.1)
                .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        };
        let color = (L::COLOR_ATTACHMENT_OPTIMAL, A::COLOR_ATTACHMENT_WRITE);
        let read = (L::TRANSFER_SRC_OPTIMAL, A::TRANSFER_READ);
        let write = (L::TRANSFER_DST_OPTIMAL, A::TRANSFER_WRITE);
        let sample = (L::SHADER_READ_ONLY_OPTIMAL, A::SHADER_READ);
        let mut game: Vec<(vk::Image, u32)> = Vec::new();
        for s in sources {
            let key = (vk::Image::from_raw(s.image), s.layer);
            if !game.contains(&key) {
                game.push(key);
            }
        }
        let mut before: Vec<_> = game.iter().map(|(i, l)| barrier(*i, *l, color, read)).collect();
        before.extend(t.eyes.iter().chain(&t.probes).map(|e| barrier(e.image, 0, (L::UNDEFINED, A::empty()), write)));
        let none = vk::DependencyFlags::empty();
        d.cmd_pipeline_barrier(cmd, S::COLOR_ATTACHMENT_OUTPUT | S::COMPUTE_SHADER, S::TRANSFER, none, &[], &[], &before);
        let blit = |s: &Source, e: &EyeImage, rect: (i32, i32, u32, u32), filter: vk::Filter| {
            let (x, y, w, h) = rect;
            let sub = |layer| {
                vk::ImageSubresourceLayers::default()
                    .aspect_mask(vk::ImageAspectFlags::COLOR)
                    .base_array_layer(layer)
                    .layer_count(1)
            };
            let blit = vk::ImageBlit::default()
                .src_subresource(sub(s.layer))
                .src_offsets([
                    vk::Offset3D { x, y, z: 0 },
                    vk::Offset3D { x: x + w as i32, y: y + h as i32, z: 1 },
                ])
                .dst_subresource(sub(0))
                .dst_offsets([
                    vk::Offset3D::default(),
                    vk::Offset3D { x: e.size.0 as i32, y: e.size.1 as i32, z: 1 },
                ]);
            let image = vk::Image::from_raw(s.image);
            d.cmd_blit_image(cmd, image, read.0, e.image, write.0, &[blit], filter);
        };
        for (s, (e, probe)) in sources.iter().zip(t.eyes.iter().zip(&t.probes)) {
            blit(s, e, border::cut(s.rect, s.crop), vk::Filter::LINEAR);
            blit(s, probe, s.rect, vk::Filter::NEAREST);
        }
        let back: Vec<_> = game.iter().map(|(i, l)| barrier(*i, *l, read, color)).collect();
        d.cmd_pipeline_barrier(cmd, S::TRANSFER, S::COLOR_ATTACHMENT_OUTPUT, none, &[], &[], &back);
        let probed: Vec<_> = t.probes.iter().map(|e| barrier(e.image, 0, write, read)).collect();
        d.cmd_pipeline_barrier(cmd, S::TRANSFER, S::TRANSFER, none, &[], &[], &probed);
        let bytes_out = t.out.0 as u64 * t.out.1 as u64 * 3;
        for (i, e) in t.probes.iter().enumerate() {
            let layers = vk::ImageSubresourceLayers::default().aspect_mask(vk::ImageAspectFlags::COLOR).layer_count(1);
            let copy = vk::BufferImageCopy::default()
                .buffer_offset(bytes_out + (i * PROBE_BYTES) as u64)
                .image_subresource(layers)
                .image_extent(vk::Extent3D { width: PROBE.0, height: PROBE.1, depth: 1 });
            d.cmd_copy_image_to_buffer(cmd, e.image, read.0, slot.host.buffer, &[copy]);
        }
        let ready: Vec<_> = t.eyes.iter().map(|e| barrier(e.image, 0, write, sample)).collect();
        let buffer = |from, to| {
            [vk::BufferMemoryBarrier::default()
                .buffer(t.pixels.buffer)
                .size(vk::WHOLE_SIZE)
                .src_access_mask(from)
                .dst_access_mask(to)
                .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)]
        };
        let again = buffer(A::TRANSFER_READ, A::SHADER_WRITE);
        d.cmd_pipeline_barrier(cmd, S::TRANSFER, S::COMPUTE_SHADER, none, &[], &again, &ready);
        d.cmd_bind_pipeline(cmd, vk::PipelineBindPoint::COMPUTE, self.pipeline);
        d.cmd_bind_descriptor_sets(cmd, vk::PipelineBindPoint::COMPUTE, self.layout, 0, &[self.set], &[]);
        let bytes = std::slice::from_raw_parts(push as *const Push as *const u8, std::mem::size_of::<Push>());
        d.cmd_push_constants(cmd, self.layout, vk::ShaderStageFlags::COMPUTE, 0, bytes);
        d.cmd_dispatch(cmd, (t.out.0 / 4).div_ceil(16), t.out.1.div_ceil(16), 1);
        let drawn = buffer(A::SHADER_WRITE, A::TRANSFER_READ);
        d.cmd_pipeline_barrier(cmd, S::COMPUTE_SHADER, S::TRANSFER, none, &[], &drawn, &[]);
        let copy = vk::BufferCopy { src_offset: 0, dst_offset: 0, size: bytes_out };
        d.cmd_copy_buffer(cmd, t.pixels.buffer, slot.host.buffer, &[copy]);
        let host = [vk::MemoryBarrier::default().src_access_mask(A::TRANSFER_WRITE).dst_access_mask(A::HOST_READ)];
        d.cmd_pipeline_barrier(cmd, S::TRANSFER, S::HOST, none, &host, &[], &[]);
        gpu("End", d.end_command_buffer(cmd))
    }
}

fn range(layer: u32) -> vk::ImageSubresourceRange {
    vk::ImageSubresourceRange::default()
        .aspect_mask(vk::ImageAspectFlags::COLOR)
        .level_count(1)
        .base_array_layer(layer)
        .layer_count(1)
}

impl Drop for Gpu {
    fn drop(&mut self) {
        self.jobs = None;
        if let Some(w) = self.worker.take() {
            w.join().ok();
        }
        unsafe {
            self.free_targets();
            let d = &self.device;
            d.destroy_pipeline(self.pipeline, None);
            d.destroy_pipeline_layout(self.layout, None);
            d.destroy_descriptor_pool(self.set_pool, None);
            d.destroy_descriptor_set_layout(self.set_layout, None);
            d.destroy_sampler(self.sampler, None);
            d.destroy_command_pool(self.pool, None);
        }
    }
}

#[cfg(test)]
#[path = "gpu_tests.rs"]
mod tests;
