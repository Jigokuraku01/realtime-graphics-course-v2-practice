use std::time::Instant;

use wgpu_app::{KeyCode, MouseButton, WgpuApp, WgpuState};

use crate::renderer::Renderer;

pub(crate) struct App {
    renderer: Renderer,
    last_frame: Instant,
    mouse_captured: bool,
}

impl App {
    fn release_mouse(&mut self, gpu: &mut WgpuState) {
        gpu.grab_mouse(false);
        self.mouse_captured = false;
    }
}

impl WgpuApp for App {
    fn new(gpu: &WgpuState) -> Self {
        let renderer = Renderer::try_new(
            &gpu.device,
            &gpu.queue,
            gpu.surface_format(),
            gpu.width(),
            gpu.height(),
        )
        .expect("failed to initialize the staircase renderer");

        Self {
            renderer,
            last_frame: Instant::now(),
            mouse_captured: false,
        }
    }

    fn redraw(&mut self, gpu: &mut WgpuState) {
        let now = Instant::now();
        let elapsed_seconds = (now - self.last_frame).as_secs_f32().min(0.1);
        self.last_frame = now;
        self.renderer
            .camera
            .move_with_keys(&gpu.keydown, elapsed_seconds);

        let Some(frame) = gpu.begin_frame() else {
            return;
        };
        self.renderer
            .render(&gpu.device, &gpu.queue, &frame.texture);
        gpu.queue.present(frame);
    }

    fn on_mousemove(&mut self, _gpu: &mut WgpuState, dx: f32, dy: f32) {
        if self.mouse_captured {
            self.renderer.camera.rotate(dx, dy);
        }
    }

    fn on_mousedown(&mut self, gpu: &mut WgpuState, button: MouseButton) {
        match button {
            MouseButton::Left if !self.mouse_captured => self.mouse_captured = gpu.grab_mouse(true),
            MouseButton::Right => self.release_mouse(gpu),
            _ => {}
        }
    }

    fn on_keydown(&mut self, gpu: &mut WgpuState, key: KeyCode) {
        if key == KeyCode::Escape {
            self.release_mouse(gpu);
        }
    }

    fn on_focus_lost(&mut self, gpu: &mut WgpuState) {
        self.release_mouse(gpu);
    }
}
