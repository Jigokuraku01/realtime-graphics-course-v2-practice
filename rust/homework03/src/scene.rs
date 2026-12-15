use std::collections::BTreeMap;
use std::error::Error;
use std::mem;
use std::ops::Range;
use std::path::Path;

use glam::{Mat3, Mat4, Vec2, Vec3};
use gltf::buffer::Data as BufferData;
use gltf::camera::Projection;
use gltf::image::{Data as ImageData, Format};
use gltf::{Material, Node, Primitive};
use image::imageops;
use image::{DynamicImage, RgbImage, Rgba, RgbaImage};
use wgpu::util::BufferInitDescriptor;
use wgpu::{
    BindGroup, BindGroupLayout, BindingResource, Buffer, BufferUsages, Device, Queue, RenderPass,
    Sampler, TextureView, VertexBufferLayout,
};

use crate::camera::Camera;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Vertex {
    position: Vec3,
    normal: Vec3,
    uv: Vec2,
}

impl Vertex {
    pub(crate) const LAYOUT: VertexBufferLayout<'static> = VertexBufferLayout {
        array_stride: mem::size_of::<Self>() as u64,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2],
    };
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct MaterialUniform {
    base_color: [f32; 4],
    metallic: f32,
    roughness: f32,
    padding: [f32; 2],
}

struct MaterialBatch<'document> {
    material: Material<'document>,
    indices: Vec<u32>,
}

#[derive(Default)]
struct Geometry<'document> {
    camera: Option<Camera>,
    vertices: Vec<Vertex>,
    batches: BTreeMap<Option<usize>, MaterialBatch<'document>>,
}

impl<'document> Geometry<'document> {
    fn visit(
        &mut self,
        node: Node<'document>,
        parent: Mat4,
        buffers: &[BufferData],
    ) -> Result<(), Box<dyn Error>> {
        let world = parent * Mat4::from_cols_array_2d(&node.transform().matrix());
        if let Some(camera) = node.camera()
            && let Projection::Perspective(projection) = camera.projection()
        {
            self.camera = Some(Camera::new(world, projection));
        }

        if let Some(mesh) = node.mesh() {
            let normal_matrix = Mat3::from_mat4(world).inverse().transpose();
            for primitive in mesh.primitives() {
                self.add_primitive(primitive, world, normal_matrix, buffers)?;
            }
        }

        for child in node.children() {
            self.visit(child, world, buffers)?;
        }
        Ok(())
    }

    fn add_primitive(
        &mut self,
        primitive: Primitive<'document>,
        world: Mat4,
        normal_matrix: Mat3,
        buffers: &[BufferData],
    ) -> Result<(), Box<dyn Error>> {
        let reader = primitive.reader(|buffer| Some(&buffers[buffer.index()]));
        let positions = reader.read_positions().ok_or("missing vertex positions")?;
        let normals = reader.read_normals().ok_or("missing vertex normals")?;
        let mut texture_coordinates = reader
            .read_tex_coords(0)
            .into_iter()
            .flat_map(|coords| coords.into_f32());

        let base = self.vertices.len() as u32;
        let vertices = positions.zip(normals);
        for (position, normal) in vertices {
            self.vertices.push(Vertex {
                position: world.transform_point3(Vec3::from(position)),
                normal: (normal_matrix * Vec3::from(normal)).normalize(),
                uv: texture_coordinates.next().map_or(Vec2::ZERO, Vec2::from),
            });
        }

        let material = primitive.material();
        let batch = self
            .batches
            .entry(material.index())
            .or_insert_with(|| MaterialBatch {
                material,
                indices: Vec::new(),
            });
        if let Some(indices) = reader.read_indices() {
            batch
                .indices
                .extend(indices.into_u32().map(|index| base + index));
        } else {
            batch.indices.extend(base..self.vertices.len() as u32);
        }
        Ok(())
    }
}

struct DrawBatch {
    indices: Range<u32>,
    material: BindGroup,
}

pub(crate) struct Scene {
    pub(crate) camera: Option<Camera>,
    pub(crate) min: Vec3,
    pub(crate) max: Vec3,
    vertices: Buffer,
    indices: Buffer,
    index_count: u32,
    batches: Vec<DrawBatch>,
}

impl Scene {
    pub(crate) fn load(
        device: &Device,
        queue: &Queue,
        path: &Path,
        material_layout: &BindGroupLayout,
    ) -> Result<Self, Box<dyn Error>> {
        use wgpu::util::DeviceExt;

        let (document, buffers, images) = gltf::import(path)?;
        let scene = document
            .default_scene()
            .or_else(|| document.scenes().next())
            .ok_or("no scene in glTF document")?;
        let mut geometry = Geometry::default();
        for root in scene.nodes() {
            geometry.visit(root, Mat4::IDENTITY, &buffers)?;
        }

        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = Vec3::splat(f32::NEG_INFINITY);
        for vertex in &geometry.vertices {
            min = min.min(vertex.position);
            max = max.max(vertex.position);
        }

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        let mut textures = Vec::with_capacity(images.len());
        for image in images {
            textures.push(upload_texture(device, queue, into_rgba(image)?));
        }
        let white = upload_texture(device, queue, RgbaImage::from_pixel(1, 1, Rgba([255; 4])));

        let mut batches = Vec::with_capacity(geometry.batches.len());
        let mut indices = Vec::new();
        for batch in geometry.batches.into_values() {
            let material = create_material_group(
                device,
                material_layout,
                &batch.material,
                &textures,
                &white,
                &sampler,
            );
            let start = indices.len() as u32;
            indices.extend(batch.indices);
            batches.push(DrawBatch {
                indices: start..indices.len() as u32,
                material,
            });
        }

        Ok(Self {
            camera: geometry.camera,
            min,
            max,
            vertices: device.create_buffer_init(&BufferInitDescriptor {
                label: Some("scene vertices"),
                contents: bytemuck::cast_slice(&geometry.vertices),
                usage: BufferUsages::VERTEX,
            }),
            indices: device.create_buffer_init(&BufferInitDescriptor {
                label: Some("scene indices"),
                contents: bytemuck::cast_slice(&indices),
                usage: BufferUsages::INDEX,
            }),
            index_count: indices.len() as u32,
            batches,
        })
    }

    fn bind(&self, pass: &mut RenderPass<'_>) {
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
    }

    pub(crate) fn draw(&self, pass: &mut RenderPass<'_>) {
        self.bind(pass);
        for batch in &self.batches {
            pass.set_bind_group(1, &batch.material, &[]);
            pass.draw_indexed(batch.indices.clone(), 0, 0..1);
        }
    }

    pub(crate) fn draw_geometry(&self, pass: &mut RenderPass<'_>) {
        self.bind(pass);
        pass.draw_indexed(0..self.index_count, 0, 0..1);
    }
}

fn create_material_group(
    device: &Device,
    layout: &BindGroupLayout,
    material: &Material<'_>,
    textures: &[TextureView],
    white: &TextureView,
    sampler: &Sampler,
) -> BindGroup {
    use wgpu::util::DeviceExt;

    let pbr = material.pbr_metallic_roughness();
    let texture = match pbr.base_color_texture() {
        Some(info) => &textures[info.texture().source().index()],
        None => white,
    };
    let uniform = MaterialUniform {
        base_color: pbr.base_color_factor(),
        metallic: pbr.metallic_factor(),
        roughness: pbr.roughness_factor(),
        padding: [0.0; 2],
    };
    let buffer = device.create_buffer_init(&BufferInitDescriptor {
        label: material.name(),
        contents: bytemuck::bytes_of(&uniform),
        usage: BufferUsages::UNIFORM,
    });
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: material.name(),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: BindingResource::TextureView(texture),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: BindingResource::Sampler(sampler),
            },
        ],
    })
}

fn into_rgba(image: ImageData) -> Result<RgbaImage, Box<dyn Error>> {
    let ImageData {
        pixels,
        width,
        height,
        format,
    } = image;
    match format {
        Format::R8G8B8 => {
            let rgb = RgbImage::from_raw(width, height, pixels).ok_or("invalid RGB albedo data")?;
            Ok(DynamicImage::ImageRgb8(rgb).into_rgba8())
        }
        Format::R8G8B8A8 => RgbaImage::from_raw(width, height, pixels)
            .ok_or_else(|| "invalid RGBA albedo data".into()),
        _ => Err(format!("unsupported albedo format: {format:?}").into()),
    }
}

fn upload_texture(device: &Device, queue: &Queue, mut image: RgbaImage) -> TextureView {
    use wgpu::util::DeviceExt;

    let size = wgpu::Extent3d {
        width: image.width(),
        height: image.height(),
        depth_or_array_layers: 1,
    };
    let mip_level_count = size.max_mips(wgpu::TextureDimension::D2);
    let mut pixels = Vec::with_capacity(image.as_raw().len() * 4 / 3);
    pixels.extend_from_slice(image.as_raw());
    for level in 1..mip_level_count {
        let width = (size.width >> level).max(1);
        let height = (size.height >> level).max(1);
        image = imageops::thumbnail(&image, width, height);
        pixels.extend_from_slice(image.as_raw());
    }

    let texture = device.create_texture_with_data(
        queue,
        &wgpu::TextureDescriptor {
            label: Some("albedo"),
            size,
            mip_level_count,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
        wgpu::util::TextureDataOrder::MipMajor,
        &pixels,
    );
    texture.create_view(&Default::default())
}
