//! What a browser gives the `ts/` samples for free: a window, a frame loop, pointer input and image
//! decoding. Flight's native hosts provide each piece; this crate only wires them together so a
//! sample's `main.rs` reads like its `app.ts`.

use std::path::Path;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use flight_host_headless::*;
use flight_host_image_codecs::*;
use flight_host_winit::*;
use flight_sdk::*;

/// Some samples advance once per frame, so frames have to arrive at the rate a browser would give
/// them. The native window does not wait for the display on every driver.
const FRAME: Duration = Duration::from_nanos(1_000_000_000 / 60);
const FRAME_MS: f64 = 1000.0 / 60.0;

const WHITE: RenderTargetClear = RenderTargetClear {
    color: Some([1.0, 1.0, 1.0, 1.0]),
    colors: None,
    depth: Some(1.0),
    stencil: None,
};

pub trait Sample {
    fn root(&self) -> NodeRef;

    /// Called once before the first frame, then whenever the window's logical size changes.
    fn resize(&mut self, _width: f64, _height: f64) {}

    /// Advances the sample by `delta` milliseconds.
    fn update(&mut self, _delta: f64) {}

    /// Text for the title bar, for samples whose web version shows a DOM overlay.
    fn status(&self) -> Option<String> {
        None
    }
}

/// What a sample is handed while it builds its scene.
pub struct Stage {
    pub input: Ref<InputManager>,
    pub headless: bool,
}

/// Options that differ from the renderer's defaults.
#[derive(Clone, Copy)]
pub struct StageOptions {
    pub title: &'static str,
    pub width: u32,
    pub height: u32,
    pub smoothing: bool,
}

/// Runs the sample in a window, or renders one frame to a PNG: `<sample> --capture out.png [ms]`.
pub fn run<S: Sample>(options: StageOptions, create: impl FnOnce(&Stage) -> S) {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--capture") {
        let path = args
            .get(1)
            .expect("usage: --capture <out.png> [milliseconds]");
        let elapsed = args
            .get(2)
            .map_or(1000.0, |ms| ms.parse().expect("milliseconds"));
        let frame = render_headless(options, elapsed, create).expect("no GPU adapter available");
        save_png(Path::new(path), &frame);
        return;
    }
    run_windowed(options, create);
}

/// Simulates `elapsed` milliseconds and returns the resulting frame, or `None` without a GPU adapter.
pub fn render_headless<S: Sample>(
    options: StageOptions,
    elapsed: f64,
    create: impl FnOnce(&Stage) -> S,
) -> Option<DecodedImage> {
    let mut host = create_headless_host(None)?;
    let target = create_headless_host_render_target(&host, options.width, options.height)?;
    let WgpuRenderTarget::Screen(screen) = &target else {
        unreachable!("a headless target is a screen target");
    };
    let mut renderer = Renderer::new(
        get_headless_host_wgpu_device(&host)?,
        Some(wgpu::TextureFormat::Rgba8Unorm),
        options.smoothing,
    );

    let mut sample = create(&Stage {
        input: create_input_manager(),
        headless: true,
    });
    sample.resize(options.width.into(), options.height.into());
    // Every step renders, as it does in a window, so renderer caches are exercised across frames.
    for _ in 0..(elapsed / FRAME_MS).ceil().max(1.0) as u32 {
        sample.update(FRAME_MS);
        renderer.render(&target, &sample.root(), 1.0);
    }

    let bitmap = create_bitmap_from_headless_screen_render_target(screen, Some(10_000))
        .expect("read back the rendered frame");
    renderer.destroy();
    destroy_headless_host(&mut host);
    Some(DecodedImage {
        data: bitmap.data.clone(),
        width: options.width as usize,
        height: options.height as usize,
    })
}

fn run_windowed<S: Sample>(options: StageOptions, create: impl FnOnce(&Stage) -> S) {
    let mut host = create_winit_host(&create_winit_host_options(
        options.title,
        options.width.into(),
        options.height.into(),
        true,
    ))
    .unwrap_or_else(|failure| panic!("{}", explain_winit_host_failure(&failure)));

    let window = create_app_window();
    let geometry = get_winit_host_window_geometry_capability(&host)
        .expect("window geometry")
        .clone();
    let appearance = get_winit_host_window_appearance_capability(&host).cloned();
    let wgpu_host = get_winit_host_wgpu_capability(&host).clone();
    let surface = create_winit_host_surface(&host);
    let acquisition = pollster::block_on(create_wgpu_acquisition(&wgpu_host, &surface, None))
        .expect("acquire a GPU device");
    let screen = Arc::new(RwLock::new(create_wgpu_screen_render_target(
        &wgpu_host,
        &acquisition.device,
        &surface,
        None,
    )));
    let target = WgpuRenderTarget::Screen(screen.clone());

    let input = create_input_manager();
    let source = get_winit_host_input_source(&host).clone();
    let ingress = get_winit_host_input_ingress_capability(&host).clone();
    attach_pointer_input(&ingress, &input, &source, None);

    let mut renderer = Renderer::new(&acquisition.device, None, options.smoothing);
    let mut sample = create(&Stage {
        input: input.clone(),
        headless: false,
    });

    let mut size = (0.0, 0.0);
    let mut last_frame = Instant::now();
    let mut next_frame = Instant::now();
    let mut last_status = Instant::now();
    let mut frames = 0;
    loop {
        std::thread::sleep(next_frame.saturating_duration_since(Instant::now()));
        // After a stall, resume from now instead of rushing to catch up.
        next_frame = (next_frame + FRAME).max(Instant::now());

        match pump_winit_host(&mut host).expect("pump the window") {
            WinitPumpStatus::Continue => {}
            WinitPumpStatus::Exit(_) => break,
            status => panic!("{}", explain_winit_pump_status(status)),
        }

        let mut bounds = WindowBounds::default();
        (geometry.get_bounds)(&mut bounds, &window);
        let current = (f64::from(bounds.width), f64::from(bounds.height));
        if current.0 < 1.0 || current.1 < 1.0 {
            // Minimized: there is nothing to present, so do not spin or let time accumulate.
            std::thread::sleep(Duration::from_millis(50));
            last_frame = Instant::now();
            continue;
        }
        if current != size {
            size = current;
            sample.resize(size.0, size.1);
        }

        let now = Instant::now();
        let delta = (now - last_frame).as_secs_f64() * 1000.0;
        last_frame = now;
        sample.update(delta);

        let pixel_ratio = (f64::from((screen.read().unwrap().surface.width)()) / size.0).max(0.01);
        renderer.render(&target, &sample.root(), pixel_ratio);

        frames += 1;
        let since_status = last_status.elapsed().as_secs_f64();
        if since_status >= 0.5 {
            if let (Some(status), Some(appearance)) = (sample.status(), &appearance) {
                let fps = f64::from(frames) / since_status;
                (appearance.set_title)(
                    &window,
                    &format!("{} - {status} - {fps:.0} fps", options.title),
                );
            }
            last_status = Instant::now();
            frames = 0;
        }
    }

    detach_pointer_input(&input, &source);
    renderer.destroy();
    (wgpu_host.release)(&acquisition);
    destroy_winit_host(host).expect("close the window");
}

struct Renderer {
    state: WgpuRenderState,
    proxies: RenderProxies2D<WgpuRenderState>,
}

impl Renderer {
    fn new(device: &WgpuDevice, format: Option<wgpu::TextureFormat>, smoothing: bool) -> Self {
        let mut state = create_wgpu_render_state(
            device,
            Some(&WgpuRenderStateOptions {
                format,
                image_smoothing_enabled: Some(smoothing),
                ..Default::default()
            }),
        );
        register_wgpu_scene2d_render_preset(&mut state);
        register_standard_wgpu_texture_resolvers(&mut state);
        register_wgpu_color_adjustment_material_feature(&mut state);
        Self {
            state,
            proxies: RenderProxies2D::default(),
        }
    }

    fn render(&mut self, target: &WgpuRenderTarget, root: &NodeRef, pixel_ratio: f64) {
        self.state.render_state_mut().pixel_ratio = pixel_ratio;
        let device_transform = create_matrix(pixel_ratio, 0.0, 0.0, pixel_ratio, 0.0, 0.0);
        prepare_scene_2d_render(&mut self.state, &mut self.proxies, root);
        let mut pass = begin_wgpu_render_pass(&mut self.state, target, Some(&WHITE));
        render_wgpu_scene2d(&mut pass, &mut self.proxies, root, Some(&device_transform));
        end_wgpu_render_pass(pass);
    }

    fn destroy(mut self) {
        destroy_render_state(&mut self.state, &mut self.proxies);
    }
}

/// Decodes a PNG. Panics on malformed input: samples embed their own assets.
pub fn load_image(png: &[u8]) -> Image {
    let host = create_image_codecs_host(None);
    let decoded = decode_image_with_image_codecs_host(&host, png, "image/png", None)
        .expect("decode an embedded PNG");
    let (width, height) = (decoded.width as u32, decoded.height as u32);
    let mut bitmap = create_bitmap(width, height, None);
    bitmap.data = decoded.data;

    Image {
        source: Arc::new(RwLock::new(bitmap)),
        width: width.into(),
        height: height.into(),
    }
}

/// Decoded pixels and their size. Each texture made from an image shares those pixels.
#[derive(Clone)]
pub struct Image {
    source: TextureSourceRef,
    pub width: f64,
    pub height: f64,
}

impl Image {
    pub fn to_texture_2d(&self) -> Texture2D {
        let mut texture = create_texture_2d();
        texture.source = Some(self.source.clone());
        texture
    }

    /// The form a sprite takes, which accepts any kind of texture.
    pub fn to_texture(&self) -> Ref<Texture> {
        Arc::new(RwLock::new(Texture::Texture2D(self.to_texture_2d())))
    }
}

/// How many distinct colors a frame contains. A blank frame has exactly one, which is how a sample
/// fails when its assets never reach the renderer: no error, just the background.
pub fn count_colors(frame: &DecodedImage) -> usize {
    frame
        .data
        .as_chunks::<4>()
        .0
        .iter()
        .collect::<std::collections::HashSet<_>>()
        .len()
}

fn save_png(path: &Path, frame: &DecodedImage) {
    let host = create_image_codecs_host(None);
    let png = encode_image_with_image_codecs_host(&host, frame, "image/png", None)
        .expect("encode the frame");
    std::fs::write(path, png).expect("write the PNG");
}
