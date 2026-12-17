//! Feasibility test: the Emberwood painting and fire, drawn behind the desktop icons.
//!
//! Two layers keep it cheap: a full-size painting window that refreshes slowly, and a
//! small child window around the hearth that runs at the full frame rate.
//! Usage: emberwood-engine start|stop|toggle|status, or in the foreground:
//! emberwood-engine [--fps N] [--painting-fps N] [--seconds N]
#[cfg(unix)]
mod control;

use std::{sync::Arc, time::{Duration, Instant}};
use winit::{
    application::ApplicationHandler, event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowAttributes, WindowId},
    dpi::{PhysicalPosition, PhysicalSize},
};

const ART: [f32; 2] = [1672.0, 941.0];
/// Artwork-space box holding everything that flickers: left, top, right, bottom.
const HEARTH: [f32; 4] = [582.0, 454.0, 1122.0, 941.0];

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Globals { scene: [f32; 2], offset: [f32; 2], time: f32, wind: f32, slow_time: f32, slow_wind: f32, characters: f32, pad: f32 }

#[derive(Clone, Copy, Debug)]
struct Rect { x: i32, y: i32, w: u32, h: u32 }

/// Where the artwork and both windows go.
struct Layout { scene: [f32; 2], painting: Rect, hearth: Rect, painting_offset: [f32; 2], hearth_offset: [f32; 2] }

impl Layout {
    fn new(area: Rect) -> Self {
        let (mw, mh) = (area.w as f32, area.h as f32);
        let sw = mw.max(mh * ART[0] / ART[1]);
        let scene = [sw, sw * ART[1] / ART[0]];
        let off = [(mw - scene[0]) / 2.0, (mh - scene[1]) / 2.0];
        let px = |v: f32, axis: usize, max: u32| (off[axis] + v / ART[axis] * scene[axis]).clamp(0.0, max as f32);
        let (l, t) = (px(HEARTH[0], 0, area.w).floor(), px(HEARTH[1], 1, area.h).floor());
        let (r, b) = (px(HEARTH[2], 0, area.w).ceil(), px(HEARTH[3], 1, area.h).ceil());
        Self {
            scene, painting: area, painting_offset: off, hearth_offset: [off[0] - l, off[1] - t],
            hearth: Rect { x: l as i32, y: t as i32, w: ((r - l) as u32).max(1), h: ((b - t) as u32).max(1) },
        }
    }
}

/// One window with its own swapchain, pipeline and uniforms.
struct Layer {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    globals: wgpu::Buffer,
    bind: wgpu::BindGroup,
    scene: [f32; 2],
    offset: [f32; 2],
}

struct Gpu { device: wgpu::Device, queue: wgpu::Queue, painting: Layer, hearth: Layer }

fn load_art() -> (u32, u32, Vec<u8>) {
    let mut dec = png::Decoder::new(&include_bytes!("../assets/forest.png")[..]);
    dec.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut reader = dec.read_info().expect("artwork header");
    let mut data = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut data).expect("artwork pixels");
    assert_eq!(info.color_type, png::ColorType::Rgba);
    (info.width, info.height, data)
}

fn wind_at(t: f32) -> f32 {
    ((t * 0.31).sin() * 0.62 + (t * 0.73 + 0.8).sin() * 0.25 + (t * 0.12 + 1.0).sin() * 0.13) * 0.55
}

impl Gpu {
    fn new(painting: Arc<Window>, hearth: Arc<Window>, layout: &Layout) -> Self {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::VULKAN | wgpu::Backends::DX12, ..Default::default()
        });
        let surfaces = [&painting, &hearth].map(|w| instance.create_surface(w.clone()).expect("surface"));
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: Some(&surfaces[0]), force_fallback_adapter: false,
        })).expect("no usable GPU");
        let info = adapter.get_info();
        eprintln!("gpu: {} ({:?}, {:?})", info.name, info.backend, info.device_type);
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            memory_hints: wgpu::MemoryHints::MemoryUsage, ..Default::default()
        })).expect("device");

        let (w, h, pixels) = load_art();
        let extent = wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: None, size: extent, mip_level_count: 1, sample_count: 1,
            dimension: wgpu::TextureDimension::D2, format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST, view_formats: &[],
        });
        queue.write_texture(texture.as_image_copy(), &pixels,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: None }, extent);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default()
        });
        let shader = device.create_shader_module(wgpu::include_wgsl!("scene.wgsl"));
        let view = texture.create_view(&Default::default());
        let [ps, hs] = surfaces;
        let layer = |window: Arc<Window>, surface: wgpu::Surface<'static>, entry, r: Rect, offset| {
            let caps = surface.get_capabilities(&adapter);
            let format = caps.formats.iter().copied().find(|f| !f.is_srgb()).unwrap_or(caps.formats[0]);
            // Fifo also provides pausing: the compositor withholds frames
            // while a full-screen window is on top.
            let config = wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT, format, width: r.w, height: r.h,
                present_mode: wgpu::PresentMode::Fifo, desired_maximum_frame_latency: 1,
                alpha_mode: wgpu::CompositeAlphaMode::Auto, view_formats: vec![],
            };
            surface.configure(&device, &config);
            eprintln!("{entry}: {r:?}");
            let globals = device.create_buffer(&wgpu::BufferDescriptor {
                label: None, size: size_of::<Globals>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false,
            });
            let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: None, layout: None,
                vertex: wgpu::VertexState { module: &shader, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
                fragment: Some(wgpu::FragmentState { module: &shader, entry_point: Some(entry), compilation_options: Default::default(), targets: &[Some(format.into())] }),
                primitive: Default::default(), depth_stencil: None, multisample: Default::default(), multiview: None, cache: None,
            });
            let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None, layout: &pipeline.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: globals.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&view) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&sampler) },
                ],
            });
            Layer { window, surface, config, pipeline, globals, bind, scene: layout.scene, offset }
        };
        let painting = layer(painting, ps, "fs_painting", layout.painting, layout.painting_offset);
        let hearth = layer(hearth, hs, "fs_hearth", layout.hearth, layout.hearth_offset);
        Self { device, queue, painting, hearth }
    }
}

impl Layer {
    fn place(&mut self, device: &wgpu::Device, r: Rect, scene: [f32; 2], offset: [f32; 2]) {
        (self.scene, self.offset) = (scene, offset);
        (self.config.width, self.config.height) = (r.w, r.h);
        self.surface.configure(device, &self.config);
    }

    fn draw(&self, device: &wgpu::Device, queue: &wgpu::Queue, t: f32, slow: f32) -> bool {
        let frame = match self.surface.get_current_texture() {
            Ok(f) => f,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                self.surface.configure(device, &self.config);
                return false;
            }
            Err(wgpu::SurfaceError::Timeout) => return false,
            Err(e) => panic!("surface: {e}"),
        };
        queue.write_buffer(&self.globals, 0, bytemuck::bytes_of(&Globals {
            scene: self.scene, offset: self.offset, time: t, wind: wind_at(t),
            slow_time: slow, slow_wind: wind_at(slow), characters: 0.65, pad: 0.0,
        }));
        let view = frame.texture.create_view(&Default::default());
        let mut enc = device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view, resolve_target: None, depth_slice: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
                })], ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind, &[]);
            pass.draw(0..3, 0..1);
        }
        queue.submit([enc.finish()]);
        self.window.pre_present_notify();
        frame.present();
        true
    }
}

struct App {
    gpu: Option<Gpu>,
    start: Instant,
    next: Instant,
    step: Duration,
    /// The painting redraws once per this many hearth frames.
    divisor: u32,
    tick: u32,
    slow: f32,
    limit: Option<Duration>,
    frames: [u32; 2],
    report: Instant,
}

impl App {
    fn draw(&mut self) {
        let Some(gpu) = &self.gpu else { return };
        let t = self.start.elapsed().as_secs_f32();
        if self.tick % self.divisor == 0 {
            self.slow = t;
            self.frames[0] += gpu.painting.draw(&gpu.device, &gpu.queue, t, t) as u32;
        }
        self.frames[1] += gpu.hearth.draw(&gpu.device, &gpu.queue, t, self.slow) as u32;
        self.tick = self.tick.wrapping_add(1);
    }
}

fn monitor_rect(m: &winit::monitor::MonitorHandle) -> Rect {
    let (p, s) = (m.position(), m.size());
    Rect { x: p.x, y: p.y, w: s.width, h: s.height }
}

fn attributes(r: Rect) -> WindowAttributes {
    Window::default_attributes().with_title("Emberwood").with_decorations(false).with_active(false)
        .with_inner_size(PhysicalSize::new(r.w, r.h)).with_position(PhysicalPosition::new(r.x, r.y))
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.gpu.is_some() { return; }
        let monitor = monitor_rect(&el.primary_monitor().or_else(|| el.available_monitors().next()).expect("monitor"));
        let layout = Layout::new(monitor);
        let (mut back, mut front) = (attributes(layout.painting), attributes(layout.hearth));
        #[cfg(target_os = "linux")]
        {
            // The compositor keeps a desktop-type window beneath every normal window.
            use winit::platform::x11::{WindowAttributesExtX11, WindowType};
            back = back.with_x11_window_type(vec![WindowType::Desktop]).with_name("emberwood-engine", "emberwood-engine");
        }
        let painting = Arc::new(el.create_window(back).expect("window"));
        {
            use winit::raw_window_handle::HasWindowHandle;
            let parent = painting.window_handle().expect("window handle").as_raw();
            // SAFETY: the parent window outlives its child; both live in `Gpu`.
            front = unsafe { front.with_parent_window(Some(parent)) };
        }
        let hearth = Arc::new(el.create_window(front).expect("hearth window"));
        for w in [&painting, &hearth] {
            if let Err(e) = w.set_cursor_hittest(false) { eprintln!("click-through unavailable: {e}"); }
        }
        self.gpu = Some(Gpu::new(painting, hearth, &layout));
    }

    fn window_event(&mut self, el: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(gpu) = &mut self.gpu else { return };
        match event {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(s) if id == gpu.painting.window.id() && s.width > 0 && s.height > 0
                && (s.width, s.height) != (gpu.painting.config.width, gpu.painting.config.height) => {
                let Some(m) = gpu.painting.window.current_monitor() else { return };
                let monitor = monitor_rect(&m);
                let l = Layout::new(Rect { w: s.width, h: s.height, ..monitor });
                eprintln!("resized: {:?}", l.painting);
                gpu.hearth.window.set_outer_position(PhysicalPosition::new(l.hearth.x, l.hearth.y));
                let _ = gpu.hearth.window.request_inner_size(PhysicalSize::new(l.hearth.w, l.hearth.h));
                gpu.painting.place(&gpu.device, l.painting, l.scene, l.painting_offset);
                gpu.hearth.place(&gpu.device, l.hearth, l.scene, l.hearth_offset);
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        let now = Instant::now();
        if self.limit.is_some_and(|l| now - self.start >= l) { return el.exit(); }
        if now - self.report >= Duration::from_secs(5) {
            let s = (now - self.report).as_secs_f32();
            eprintln!("fps: hearth {:.1}, painting {:.1}", self.frames[1] as f32 / s, self.frames[0] as f32 / s);
            (self.frames, self.report) = ([0; 2], now);
        }
        if now >= self.next {
            self.draw();
            self.next = (self.next + self.step).max(now);
        }
        el.set_control_flow(ControlFlow::WaitUntil(self.next));
    }
}

fn arg(name: &str) -> Option<f64> {
    let mut args = std::env::args().skip_while(|a| a != name);
    args.next()?;
    args.next()?.parse().ok().filter(|v| *v > 0.0)
}

/// Handle start, stop, toggle and status. Returns false when asked to run in the foreground.
#[cfg(unix)]
fn command() -> bool {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let rest = args.get(1..).unwrap_or_default();
    let result = match args.first().map(String::as_str) {
        Some("start") => control::start(rest),
        Some("stop") => control::stop(),
        Some("toggle") if control::running() => control::stop(),
        Some("toggle") => control::start(rest),
        Some("status") => { println!("{}", if control::running() { "running" } else { "stopped" }); Ok(()) }
        Some(a) if !a.starts_with("--") => Err(std::io::Error::other(format!("unknown command: {a}"))),
        _ => match control::serve() { Ok(()) => return false, Err(e) => Err(e) },
    };
    if let Err(e) = result { eprintln!("emberwood: {e}"); std::process::exit(1); }
    true
}

fn main() {
    #[cfg(unix)]
    if command() { return; }
    let mut builder = EventLoop::builder();
    #[cfg(target_os = "linux")]
    {
        use winit::platform::x11::EventLoopBuilderExtX11;
        builder.with_x11();
    }
    let now = Instant::now();
    let fps = arg("--fps").unwrap_or(30.0);
    let mut app = App {
        gpu: None, start: now, next: now, report: now, frames: [0; 2],
        step: Duration::from_secs_f64(1.0 / fps), tick: 0, slow: 0.0,
        divisor: (fps / arg("--painting-fps").unwrap_or(10.0)).round().max(1.0) as u32,
        limit: arg("--seconds").map(Duration::from_secs_f64),
    };
    builder.build().expect("event loop").run_app(&mut app).expect("run");
}
