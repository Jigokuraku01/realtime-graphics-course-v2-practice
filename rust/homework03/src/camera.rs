use std::collections::HashSet;
use std::f32::consts::FRAC_PI_2;

use glam::{Mat4, Vec3};
use gltf::camera::Perspective;
use wgpu_app::KeyCode;

const MOUSE_SENSITIVITY: f32 = 0.0015;
const MAX_PITCH: f32 = FRAC_PI_2 - 0.01;
const WALK_SPEED: f32 = 1.8;
const SPRINT_SPEED: f32 = 5.4;

pub(crate) struct Camera {
    pub(crate) position: Vec3,
    yaw: f32,
    pitch: f32,
    vertical_fov: f32,
    near: f32,
    far: f32,
}

impl Camera {
    #[must_use]
    pub(crate) fn new(world: Mat4, projection: Perspective<'_>) -> Self {
        let forward = -world.z_axis.truncate().normalize();
        Self {
            position: world.w_axis.truncate(),
            yaw: forward.x.atan2(-forward.z),
            pitch: forward.y.asin(),
            vertical_fov: projection.yfov(),
            near: projection.znear(),
            far: projection.zfar().unwrap_or(100.0),
        }
    }

    fn forward(&self) -> Vec3 {
        Vec3::new(
            self.yaw.sin() * self.pitch.cos(),
            self.pitch.sin(),
            -self.yaw.cos() * self.pitch.cos(),
        )
    }

    pub(crate) fn rotate(&mut self, dx: f32, dy: f32) {
        self.yaw += dx * MOUSE_SENSITIVITY;
        self.pitch = (self.pitch - dy * MOUSE_SENSITIVITY).clamp(-MAX_PITCH, MAX_PITCH);
    }

    pub(crate) fn move_with_keys(&mut self, keys: &HashSet<KeyCode>, elapsed_seconds: f32) {
        let pressed = |key| if keys.contains(&key) { 1.0 } else { 0.0 };
        let forward = pressed(KeyCode::KeyW) - pressed(KeyCode::KeyS);
        let sideways = pressed(KeyCode::KeyD) - pressed(KeyCode::KeyA);
        let vertical = pressed(KeyCode::KeyE) - pressed(KeyCode::KeyQ);

        let right = Vec3::new(self.yaw.cos(), 0.0, self.yaw.sin());
        let direction = self.forward() * forward + right * sideways + Vec3::Y * vertical;
        let sprint = keys.contains(&KeyCode::ShiftLeft) || keys.contains(&KeyCode::ShiftRight);
        let speed = if sprint { SPRINT_SPEED } else { WALK_SPEED };
        self.position += direction.normalize_or_zero() * speed * elapsed_seconds;
    }

    #[must_use]
    pub(crate) fn view_projection(&self, width: u32, height: u32) -> Mat4 {
        let aspect_ratio = width as f32 / height as f32;
        let projection = Mat4::perspective_rh(self.vertical_fov, aspect_ratio, self.near, self.far);
        let view = Mat4::look_to_rh(self.position, self.forward(), Vec3::Y);
        projection * view
    }
}
