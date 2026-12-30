#![windows_subsystem = "windows"]
mod app;
mod art;
mod deck;
mod effects;
mod gpu;
mod platform;
mod scene;
mod universe;
mod voyage;
mod widgets;
use app::App;
use gpu::Gpu;
use std::time::{Duration, Instant};
use windows::Win32::{Foundation::HWND, System::Com::*};
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy},
    raw_window_handle::{HasWindowHandle, RawWindowHandle},
    window::{Theme, Window, WindowId},
};
struct Desktop {
    proxy: EventLoopProxy<()>,
    live: Option<Live>,
    next: Option<Instant>,
    limit: Instant,
}
struct Live {
    window: Window,
    gpu: Option<Gpu>,
    state: egui_winit::State,
    ctx: egui::Context,
    app: App,
    hwnd: HWND,
    profile: bool,
    started: Instant,
    samples: Vec<(f64, f64)>,
    idle: usize,
}
impl Live {
    fn create(
        events: &ActiveEventLoop,
        proxy: EventLoopProxy<()>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let window = events.create_window(
            Window::default_attributes()
                .with_title("File Galaxy  •  Odyssey")
                .with_theme(Some(Theme::Dark))
                .with_min_inner_size(LogicalSize::new(960, 600))
                .with_window_icon(Some(app_icon()))
                .with_inner_size(LogicalSize::new(1380, 840))
                .with_maximized(true)
                .with_visible(false),
        )?;
        let RawWindowHandle::Win32(handle) = window.window_handle()?.as_raw() else {
            unreachable!()
        };
        let hwnd = HWND(handle.hwnd.get() as _);
        let gpu = Gpu::create(hwnd, std::env::args_os().any(|a| a == "--warp"))?;
        let ctx = egui::Context::default();
        let mut fonts = egui::FontDefinitions::default();
        if let Ok(data) = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf") {
            fonts
                .font_data
                .insert("segoe".into(), egui::FontData::from_owned(data).into());
            fonts
                .families
                .get_mut(&egui::FontFamily::Proportional)
                .unwrap()
                .insert(0, "segoe".into());
        }
        let mut strong = fonts.families[&egui::FontFamily::Proportional].clone();
        if let Ok(data) = std::fs::read(r"C:\Windows\Fonts\seguisb.ttf") {
            fonts
                .font_data
                .insert("semibold".into(), egui::FontData::from_owned(data).into());
            strong.insert(0, "semibold".into());
        }
        fonts
            .families
            .insert(egui::FontFamily::Name("strong".into()), strong);
        ctx.set_fonts(fonts);
        ctx.style_mut(|s| {
            s.visuals.window_fill = art::PANEL;
            s.visuals.override_text_color = Some(art::INK);
            s.visuals.selection.bg_fill = egui::Color32::from_rgb(63, 55, 121);
            s.spacing.item_spacing = egui::vec2(8., 7.);
            s.spacing.interact_size.y = 26.;
        });
        let state = egui_winit::State::new(
            ctx.clone(),
            egui::ViewportId::ROOT,
            &window,
            Some(window.scale_factor() as f32),
            Some(Theme::Dark),
            None,
        );
        let app = App::new(&ctx, proxy, hwnd, gpu.software);
        window.set_visible(true);
        window.set_maximized(true);
        Ok(Self {
            window,
            gpu: Some(gpu),
            state,
            ctx,
            app,
            hwnd,
            profile: std::env::args_os().any(|a| a == "--profile"),
            started: Instant::now(),
            samples: vec![],
            idle: 0,
        })
    }
    fn frame(&mut self, events: &ActiveEventLoop) -> Option<Instant> {
        let size = self.window.inner_size();
        if size.width == 0 || size.height == 0 {
            return None;
        }
        let begin = Instant::now();
        let elapsed = self.started.elapsed().as_secs_f64();
        if self.profile && elapsed < 10. {
            self.app.cam.rotate(elapsed as f32 * 0.68)
        }
        if self.profile && elapsed >= 10. {
            self.app.cam.live = false;
        }
        let input = self.state.take_egui_input(&self.window);
        let out = self.ctx.run(input, |ctx| self.app.draw(ctx));
        let (paint, platform_out, views) = egui_directx11::split_output(out);
        self.state
            .handle_platform_output(&self.window, platform_out);
        let mut delay = views
            .get(&egui::ViewportId::ROOT)
            .map_or(Duration::MAX, |view| view.repaint_delay);
        if let Err(e) =
            self.gpu
                .as_mut()
                .unwrap()
                .paint(&self.ctx, size.into(), paint, &self.app.space)
        {
            // DXGI permits only one flip swap chain per window.
            let failed = self.gpu.take().unwrap();
            let software = failed.software;
            drop(failed);
            if !software && let Ok(new) = Gpu::create(self.hwnd, true) {
                self.gpu = Some(new);
                self.app.cam.reduced = true;
                self.app.cam.interrupt();
                self.app.software = true;
                self.app.cam.mode = 0;
                self.app.fps = 30;
                self.ctx
                    .set_pixels_per_point(self.ctx.pixels_per_point() * 1.001);
                self.app.cam.live = false;
                return Some(Instant::now());
            }
            platform::fatal(&e.to_string());
            events.exit();
            return None;
        }
        let cost = begin.elapsed().as_secs_f64() * 1000.;
        self.app.frame_ms = cost as f32;
        if self.profile {
            if elapsed < 10. {
                if elapsed > 2. {
                    self.samples.push((elapsed, cost))
                }
                delay = Duration::ZERO;
            } else if elapsed < 15. {
                self.idle += 1;
                delay = delay.min(Duration::from_secs_f64(15. - elapsed))
            } else {
                let mut report = format!(
                    "{}x{} WARP={} cap={} idle_draws={}\nseconds,submit_ms\n",
                    size.width, size.height, self.app.software, self.app.fps, self.idle
                );
                for (t, c) in &self.samples {
                    report += &format!("{t:.6},{c:.5}\n")
                }
                let path = format!("galaxy-frames-{}.csv", std::process::id());
                use std::io::Write;
                if let Ok(mut f) = std::fs::File::create_new(path) {
                    let _ = f.write_all(report.as_bytes());
                }
                events.exit();
            }
        }
        begin.checked_add(delay)
    }
}
impl ApplicationHandler<()> for Desktop {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.live.is_none() {
            match Live::create(events, self.proxy.clone()) {
                Ok(live) => {
                    self.live = Some(live);
                    self.next = Some(Instant::now())
                }
                Err(e) => {
                    platform::fatal(&format!("Startup failed. {e}"));
                    events.exit()
                }
            }
        }
    }
    fn user_event(&mut self, _: &ActiveEventLoop, _: ()) {
        self.next = Some(Instant::now())
    }
    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        let Some(live) = self.live.as_mut() else {
            return;
        };
        if live.state.on_window_event(&live.window, &e).repaint {
            self.next = Some(Instant::now())
        }
        match e {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                if now < self.limit {
                    self.next = Some(self.limit);
                    return;
                }
                self.next = live.frame(events);
                self.limit = now + Duration::from_secs_f64(1. / live.app.fps as f64);
            }
            _ => {}
        }
    }
    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        let mut flow = ControlFlow::Wait;
        if let (Some(next), Some(live)) = (self.next, &self.live) {
            let deadline = next.max(self.limit);
            if deadline <= Instant::now() {
                live.window.request_redraw();
                self.next = None
            } else {
                flow = ControlFlow::WaitUntil(deadline)
            }
        }
        events.set_control_flow(flow)
    }
}
fn app_icon() -> winit::window::Icon {
    let mut pixels = Vec::new();
    for y in 0..64 {
        for x in 0..64 {
            let x = (x as f32 - 31.5) / 32.;
            let y = (y as f32 - 31.5) / 32.;
            let r = x.hypot(y);
            let orbit = ((0.87 * x - 0.49 * y).hypot(3.2 * (0.49 * x + 0.87 * y)) - 0.95).abs();
            let pixel = if orbit < 0.064 && (r > 0.63 || y > -0.5 * x) {
                [211, 204, 255, 255]
            } else if r < 0.63 {
                [(143. - x * 65.) as u8, (111. - y * 87.) as u8, 251, 255]
            } else {
                [0, 0, 0, 0]
            };
            pixels.extend(pixel)
        }
    }
    winit::window::Icon::from_rgba(pixels, 64, 64).unwrap()
}
fn main() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    let events = EventLoop::new().unwrap();
    let mut desktop = Desktop {
        proxy: events.create_proxy(),
        live: None,
        next: None,
        limit: Instant::now(),
    };
    if let Err(e) = events.run_app(&mut desktop) {
        platform::fatal(&e.to_string())
    }
}
