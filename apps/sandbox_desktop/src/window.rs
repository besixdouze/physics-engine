//! The window: its events, the keys and the mouse, and the frame time, which it gives to the
//! viewer in whole nanoseconds. How many ticks that is, `phys_world::FixedStep` says.

use crate::render::{Painter, open_device};
use crate::screen::Screen;
use crate::viewer::{Action, COMMANDS, Viewer};
use std::error::Error;
use std::sync::Arc;
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use winit::event::{ElementState, KeyEvent, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

/// A frame is never counted as longer than this many seconds for the camera.
const LONGEST_FRAME: f64 = 0.1;

struct Open {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    screen: Screen,
    input: egui_winit::State,
}

struct App {
    instance: wgpu::Instance,
    viewer: Viewer,
    open: Option<Open>,
    failed: Option<Box<dyn Error>>,
    last_frame: Instant,
    minimised: bool,
    mouse: PhysicalPosition<f64>,
    turning: bool,
    shifting: bool,
    /// The keys that fly, as they are held: right, left, up, down, forward, back.
    flying: [bool; 6],
    fast: bool,
}

/// Opens the window and returns when it is closed.
pub fn run(viewer: Viewer) -> Result<(), Box<dyn Error>> {
    let event_loop = EventLoop::new()?;
    let display = Box::new(event_loop.owned_display_handle());
    let descriptor = wgpu::InstanceDescriptor::new_with_display_handle_from_env(display);
    let mut app = App {
        instance: wgpu::Instance::new(descriptor),
        viewer,
        open: None,
        failed: None,
        last_frame: Instant::now(),
        minimised: false,
        mouse: PhysicalPosition::new(0.0, 0.0),
        turning: false,
        shifting: false,
        flying: [false; 6],
        fast: false,
    };
    event_loop.run_app(&mut app)?;
    app.failed.map_or(Ok(()), Err)
}

/// The name of a key as [`COMMANDS`] has it.
fn name_of(key: KeyCode) -> Option<&'static str> {
    Some(match key {
        KeyCode::Space => "SPACE",
        KeyCode::Enter | KeyCode::NumpadEnter => "ENTER",
        KeyCode::KeyN => "N",
        KeyCode::KeyR => "R",
        KeyCode::KeyB => "B",
        KeyCode::KeyP => "P",
        KeyCode::KeyF => "F",
        KeyCode::KeyM => "M",
        KeyCode::KeyZ => "Z",
        KeyCode::KeyC => "C",
        KeyCode::KeyV => "V",
        KeyCode::KeyK => "K",
        KeyCode::KeyL => "L",
        KeyCode::KeyI => "I",
        KeyCode::KeyT => "T",
        KeyCode::KeyY => "Y",
        KeyCode::KeyX => "X",
        KeyCode::Digit1 => "1",
        KeyCode::Digit2 => "2",
        KeyCode::Digit3 => "3",
        KeyCode::Digit4 => "4",
        KeyCode::F1 => "F1",
        KeyCode::F2 => "F2",
        KeyCode::F3 => "F3",
        KeyCode::F4 => "F4",
        KeyCode::F5 => "F5",
        KeyCode::F6 => "F6",
        KeyCode::F7 => "F7",
        KeyCode::F8 => "F8",
        KeyCode::F9 => "F9",
        KeyCode::F10 => "F10",
        KeyCode::F11 => "F11",
        KeyCode::F12 => "F12",
        KeyCode::KeyG => "G",
        KeyCode::ArrowLeft => "LEFT",
        KeyCode::ArrowRight => "RIGHT",
        KeyCode::ArrowUp => "UP",
        KeyCode::ArrowDown => "DOWN",
        _ => return None,
    })
}

/// Which place of `App::flying` a key is.
fn way_of(key: KeyCode) -> Option<usize> {
    [
        KeyCode::KeyD,
        KeyCode::KeyA,
        KeyCode::KeyE,
        KeyCode::KeyQ,
        KeyCode::KeyW,
        KeyCode::KeyS,
    ]
    .iter()
    .position(|one| *one == key)
}

impl Open {
    fn new(
        event_loop: &ActiveEventLoop,
        instance: &wgpu::Instance,
        viewer: &Viewer,
    ) -> Result<Open, Box<dyn Error>> {
        let attributes = Window::default_attributes()
            .with_title("Physics sandbox")
            .with_inner_size(LogicalSize::new(1440.0, 860.0));
        let window = Arc::new(event_loop.create_window(attributes)?);
        let surface = instance.create_surface(window.clone())?;
        let (adapter, device, queue) = open_device(instance, Some(&surface))?;
        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .ok_or("this graphics device cannot draw into the window")?;
        // egui wants a format that is not sRGB.
        let formats = surface.get_capabilities(&adapter).formats;
        if let Some(format) = formats.iter().find(|format| !format.is_srgb()) {
            config.format = *format;
        }
        config.present_mode = wgpu::PresentMode::AutoVsync;
        surface.configure(&device, &config);
        let side = device.limits().max_texture_dimension_2d as usize;
        let painter = Painter::new(device, queue, config.format, &viewer.stage.hulls);
        let screen = Screen::new(painter);
        let input = egui_winit::State::new(
            screen.context.clone(),
            egui::ViewportId::ROOT,
            event_loop,
            Some(window.scale_factor() as f32),
            None,
            Some(side),
        );
        Ok(Open {
            window,
            surface,
            config,
            screen,
            input,
        })
    }

    fn resize(&mut self, size: PhysicalSize<u32>) {
        if size.width > 0 && size.height > 0 {
            (self.config.width, self.config.height) = (size.width, size.height);
            self.surface
                .configure(&self.screen.painter.device, &self.config);
        }
    }

    /// Where a place in the window is in the picture, from -1 to 1, or `None` outside it.
    fn in_picture(&self, mouse: PhysicalPosition<f64>) -> Option<[f64; 2]> {
        let scale = f64::from(self.screen.context.pixels_per_point());
        let at = egui::pos2((mouse.x / scale) as f32, (mouse.y / scale) as f32);
        let picture = self.screen.picture;
        picture.contains(at).then(|| {
            let from_middle = at - picture.center();
            [
                f64::from(2.0 * from_middle.x / picture.width()),
                f64::from(-2.0 * from_middle.y / picture.height()),
            ]
        })
    }

    fn draw(&mut self, viewer: &mut Viewer) -> Result<(), Box<dyn Error>> {
        use wgpu::CurrentSurfaceTexture as Got;
        let size = self.window.inner_size();
        let texture = match self.surface.get_current_texture() {
            Got::Success(texture) => texture,
            Got::Suboptimal(texture) => {
                drop(texture);
                self.resize(size);
                return Ok(());
            }
            Got::Outdated | Got::Lost => {
                self.resize(size);
                return Ok(());
            }
            Got::Timeout | Got::Occluded => return Ok(()),
            Got::Validation => return Err("the window's surface is not valid".into()),
        };
        let view = texture.texture.create_view(&Default::default());
        let input = self.input.take_egui_input(&self.window);
        let pixels = [self.config.width, self.config.height];
        let output = self.screen.draw(viewer, input, &view, pixels);
        self.input.handle_platform_output(&self.window, output);
        self.window.pre_present_notify();
        self.screen.painter.queue.present(texture);
        Ok(())
    }
}

impl App {
    fn key(&mut self, event: &KeyEvent) {
        let PhysicalKey::Code(key) = event.physical_key else {
            return;
        };
        let down = event.state == ElementState::Pressed;
        if let Some(way) = way_of(key) {
            self.flying[way] = down;
        }
        if matches!(key, KeyCode::ShiftLeft | KeyCode::ShiftRight) {
            self.fast = down;
        }
        let command = name_of(key)
            .filter(|_| down)
            .and_then(|name| COMMANDS.iter().find(|command| command.key == name));
        if let Some(command) = command {
            // Only the single step and the arrow go on while their key is held.
            if !event.repeat || matches!(command.action, Action::Step | Action::Move(_)) {
                self.viewer.perform(command.action);
            }
        }
    }

    fn mouse_moved(&mut self, to: PhysicalPosition<f64>) {
        let Some(open) = &self.open else { return };
        let scale = f64::from(open.screen.context.pixels_per_point());
        let (dx, dy) = ((to.x - self.mouse.x) / scale, (to.y - self.mouse.y) / scale);
        self.mouse = to;
        self.viewer.mouse = open.in_picture(to);
        if self.turning {
            self.viewer.camera.orbit(dx, dy);
        }
        if self.shifting {
            let height = f64::from(open.screen.picture.height());
            self.viewer.camera.pan(dx, dy, height);
        }
    }

    fn mouse_button(&mut self, button: MouseButton, down: bool) {
        // A drag may end anywhere, and begins only in the picture.
        let begins = down && self.viewer.mouse.is_some();
        match button {
            MouseButton::Left if begins => self.viewer.click(),
            MouseButton::Right => self.turning = begins,
            MouseButton::Middle => self.shifting = begins,
            _ => {}
        }
    }

    fn frame(&mut self) -> Result<(), Box<dyn Error>> {
        let Some(open) = &self.open else {
            return Ok(());
        };
        let size = open.window.inner_size();
        let was_minimised = self.minimised;
        self.minimised = size.width == 0 || size.height == 0;
        if was_minimised || self.minimised {
            // The world stands still meanwhile, and that time is not made up for.
            self.last_frame = Instant::now();
        }
        if self.minimised {
            return Ok(());
        }
        let length = self.last_frame.elapsed();
        self.last_frame = Instant::now();
        let [right, left, up, down, forward, back] = self.flying.map(|on| f64::from(u8::from(on)));
        let way = [right - left, up - down, forward - back];
        if way != [0.0; 3] {
            let seconds = length.as_secs_f64().min(LONGEST_FRAME);
            self.viewer.camera.fly(way, self.fast, seconds);
        }
        let nanos = u64::try_from(length.as_nanos()).unwrap_or(u64::MAX);
        self.viewer.frame(nanos);
        match &mut self.open {
            Some(open) => open.draw(&mut self.viewer),
            None => Ok(()),
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.open.is_some() {
            return;
        }
        match Open::new(event_loop, &self.instance, &self.viewer) {
            Ok(open) => {
                open.window.request_redraw();
                self.open = Some(open);
                self.last_frame = Instant::now();
            }
            Err(error) => {
                self.failed = Some(error);
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(open) = &mut self.open else { return };
        let taken = open.input.on_window_event(&open.window, &event).consumed;
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                open.resize(size);
                open.window.request_redraw();
            }
            WindowEvent::RedrawRequested => {
                if let Err(error) = self.frame() {
                    self.failed = Some(error);
                    event_loop.exit();
                }
            }
            WindowEvent::Focused(false) => {
                // The release of a key or a button that is held now goes to another window.
                self.flying = [false; 6];
                (self.turning, self.shifting, self.fast) = (false, false, false);
            }
            WindowEvent::CursorMoved { position, .. } => self.mouse_moved(position),
            WindowEvent::CursorLeft { .. } => self.viewer.mouse = None,
            WindowEvent::MouseInput { state, button, .. } => {
                let down = state == ElementState::Pressed && !taken;
                self.mouse_button(button, down);
            }
            WindowEvent::MouseWheel { delta, .. } if self.viewer.mouse.is_some() => {
                let steps = match delta {
                    MouseScrollDelta::LineDelta(_, lines) => f64::from(lines),
                    MouseScrollDelta::PixelDelta(pixels) => pixels.y / 40.0,
                };
                self.viewer.camera.zoom(steps);
            }
            WindowEvent::KeyboardInput { event, .. } if !taken || !event.state.is_pressed() => {
                self.key(&event);
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _: &ActiveEventLoop) {
        // With no picture to wait for, frames would follow each other without a pause.
        if let Some(open) = self.open.as_ref().filter(|_| !self.minimised) {
            open.window.request_redraw();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_command_has_a_key_that_is_not_one_that_flies() {
        let letters = [
            KeyCode::KeyA,
            KeyCode::KeyB,
            KeyCode::KeyC,
            KeyCode::KeyD,
            KeyCode::KeyE,
            KeyCode::KeyF,
            KeyCode::KeyI,
            KeyCode::KeyK,
            KeyCode::KeyL,
            KeyCode::KeyM,
            KeyCode::KeyN,
            KeyCode::KeyP,
            KeyCode::KeyQ,
            KeyCode::KeyR,
            KeyCode::KeyS,
            KeyCode::KeyT,
            KeyCode::KeyV,
            KeyCode::KeyW,
            KeyCode::KeyX,
            KeyCode::KeyY,
            KeyCode::KeyZ,
            KeyCode::Space,
            KeyCode::Enter,
            KeyCode::Digit1,
            KeyCode::Digit2,
            KeyCode::Digit3,
            KeyCode::Digit4,
            KeyCode::F1,
            KeyCode::F2,
            KeyCode::F3,
            KeyCode::F4,
            KeyCode::F5,
            KeyCode::F6,
            KeyCode::F7,
            KeyCode::F8,
            KeyCode::F9,
            KeyCode::F10,
            KeyCode::F11,
            KeyCode::F12,
            KeyCode::KeyG,
            KeyCode::ArrowLeft,
            KeyCode::ArrowRight,
            KeyCode::ArrowUp,
            KeyCode::ArrowDown,
        ];
        for command in &COMMANDS {
            let keys = letters
                .iter()
                .filter(|key| name_of(**key) == Some(command.key));
            assert_eq!(keys.count(), 1, "{}", command.word);
        }
        for key in letters {
            assert!(name_of(key).is_none() || way_of(key).is_none());
        }
    }
}
