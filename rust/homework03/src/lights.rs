use std::f32::consts::{PI, TAU};
use std::mem;

use glam::Vec3;
use rand::rngs::StdRng;
use wgpu::util::BufferInitDescriptor;
use wgpu::{
    Buffer, BufferUsages, Device, IndexFormat, RenderPass, VertexBufferLayout, VertexStepMode,
};

const LIGHT_COUNT: u32 = 100;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct PointLight {
    position: [f32; 3],
    radius: f32,
    color: [f32; 3],
}

fn generate_lights() -> Vec<PointLight> {
    use rand::seq::SliceRandom;
    use rand::{RngExt, SeedableRng};

    let mut rng = StdRng::seed_from_u64(42);
    let mut lights = Vec::with_capacity(LIGHT_COUNT as usize);
    for index in 0..LIGHT_COUNT {
        let x = rng.random_range(-3.9..2.3);
        let (y, z) = if index < LIGHT_COUNT / 4 {
            (rng.random_range(0.2..3.8), rng.random_range(1.2..4.7))
        } else {
            (rng.random_range(0.2..6.9), rng.random_range(-5.0..0.7))
        };

        let intensity = rng.random_range(0.9..2.2);
        let mut color = [0.0, rng.random_range(0.0..intensity), intensity];
        color.shuffle(&mut rng);
        lights.push(PointLight {
            position: [x, y, z],
            radius: rng.random_range(0.95..1.65),
            color,
        });
    }
    lights
}

struct SphereMesh {
    vertices: Vec<[f32; 3]>,
    indices: Vec<u16>,
}

fn generate_sphere() -> SphereMesh {
    const RINGS: u16 = 16;
    const SLICES: u16 = 24;

    let ring_step = PI / f32::from(RINGS);
    let slice_step = TAU / f32::from(SLICES);
    let inscribed_radius = (0.5 * ring_step).cos() * (0.5 * slice_step).cos();

    let mut vertices = Vec::new();
    for ring in 0..=RINGS {
        let theta = f32::from(ring) * ring_step;
        let y = theta.cos();
        let ring_radius = (1.0 - y * y).sqrt();
        for slice in 0..SLICES {
            let phi = f32::from(slice) * slice_step;
            let point = Vec3::new(ring_radius * phi.cos(), y, ring_radius * phi.sin());
            vertices.push((point / inscribed_radius).to_array());
        }
    }

    let mut indices = Vec::new();
    for ring in 0..RINGS {
        for slice in 0..SLICES {
            let current = ring * SLICES + slice;
            let next = ring * SLICES + (slice + 1) % SLICES;
            if ring > 0 {
                indices.extend_from_slice(&[current, next, current + SLICES]);
            }
            if ring + 1 < RINGS {
                indices.extend_from_slice(&[next, next + SLICES, current + SLICES]);
            }
        }
    }
    SphereMesh { vertices, indices }
}

pub(crate) struct Lights {
    vertices: Buffer,
    indices: Buffer,
    instances: Buffer,
    index_count: u32,
}

impl Lights {
    pub(crate) const LAYOUTS: [Option<VertexBufferLayout<'static>>; 2] = [
        Some(VertexBufferLayout {
            array_stride: mem::size_of::<[f32; 3]>() as u64,
            step_mode: VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![0 => Float32x3],
        }),
        Some(VertexBufferLayout {
            array_stride: mem::size_of::<PointLight>() as u64,
            step_mode: VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![1 => Float32x4, 2 => Float32x3],
        }),
    ];

    #[must_use]
    pub(crate) fn new(device: &Device) -> Self {
        use wgpu::util::DeviceExt;

        let sphere = generate_sphere();
        let lights = generate_lights();
        Self {
            vertices: device.create_buffer_init(&BufferInitDescriptor {
                label: Some("sphere vertices"),
                contents: bytemuck::cast_slice(&sphere.vertices),
                usage: BufferUsages::VERTEX,
            }),
            indices: device.create_buffer_init(&BufferInitDescriptor {
                label: Some("sphere indices"),
                contents: bytemuck::cast_slice(&sphere.indices),
                usage: BufferUsages::INDEX,
            }),
            instances: device.create_buffer_init(&BufferInitDescriptor {
                label: Some("point lights"),
                contents: bytemuck::cast_slice(&lights),
                usage: BufferUsages::VERTEX,
            }),
            index_count: sphere.indices.len() as u32,
        }
    }

    fn bind(&self, pass: &mut RenderPass<'_>) {
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_vertex_buffer(1, self.instances.slice(..));
        pass.set_index_buffer(self.indices.slice(..), IndexFormat::Uint16);
    }

    pub(crate) fn draw_volumes(&self, pass: &mut RenderPass<'_>) {
        self.bind(pass);
        for index in 0..LIGHT_COUNT {
            pass.draw_indexed(0..self.index_count, 0, index..index + 1);
        }
    }

    pub(crate) fn draw_markers(&self, pass: &mut RenderPass<'_>) {
        self.bind(pass);
        pass.draw_indexed(0..self.index_count, 0, 0..LIGHT_COUNT);
    }
}
