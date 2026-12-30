#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod engine;
mod icon;

use engine::Engine;
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId},
};

#[derive(Default)]
struct App {
    // Drop the embedded engine before destroying the native window.
    engine: Option<Engine>,
    window: Option<Window>,
    error: Option<String>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() { return; }
        let attrs = Window::default_attributes()
            .with_title("YouTube Music — Desktop")
            .with_inner_size(LogicalSize::new(1200.0, 800.0))
            .with_min_inner_size(LogicalSize::new(600.0, 400.0))
            .with_visible(false)
            .with_window_icon(winit::window::Icon::from_rgba(icon::rgba(32), 32, 32).ok());
        #[cfg(windows)]
        let attrs = {
            use winit::platform::windows::WindowAttributesExtWindows;
            attrs.with_taskbar_icon(winit::window::Icon::from_rgba(icon::rgba(256), 256, 256).ok())
        };
        let window = match event_loop.create_window(attrs) {
            Ok(window) => window,
            Err(err) => {
                self.error = Some(format!("Window creation failed: {err}"));
                event_loop.exit();
                return;
            }
        };
        match Engine::new(&window) {
            Ok(engine) => {
                window.set_visible(true);
                engine.focus();
                self.engine = Some(engine);
                self.window = Some(window);
            }
            Err(err) => {
                self.error = Some(format!("Не удалось запустить WebView2. Установите или обновите Microsoft Edge WebView2 Runtime.\n\n{err}"));
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if self.window.as_ref().map(Window::id) != Some(id) { return; }
        if matches!(event, WindowEvent::CloseRequested) {
            self.engine.take();
            self.window.take();
            event_loop.exit();
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Wait);
    let mut app = App::default();
    event_loop.run_app(&mut app)?;
    if let Some(error) = app.error.take() { return Err(error.into()); }
    Ok(())
}

#[cfg(windows)]
fn show_error(message: &str) {
    use std::ffi::c_void;
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(hwnd: *mut c_void, text: *const u16, caption: *const u16, flags: u32) -> i32;
    }
    let text: Vec<u16> = message.encode_utf16().chain([0]).collect();
    let caption: Vec<u16> = "YouTube Music".encode_utf16().chain([0]).collect();
    // Both UTF-16 buffers are NUL-terminated and live throughout the call.
    unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), caption.as_ptr(), 0x10); }
}

#[cfg(not(windows))]
fn show_error(message: &str) { eprintln!("{message}"); }

fn main() {
    if let Err(err) = run() {
        show_error(&err.to_string());
        std::process::exit(1);
    }
}
