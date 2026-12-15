use std::error::Error;
use std::f32::consts::FRAC_PI_2;
use std::mem;
use std::path::Path;

use glam::{Mat4, Vec3, Vec4};
use wgpu::util::BufferInitDescriptor;
use wgpu::{
    BindGroup, BindingResource, Buffer, BufferUsages, Color, CommandEncoder, Device, Extent3d,
    LoadOp, Operations, Queue, RenderPassColorAttachment, RenderPassDepthStencilAttachment,
    RenderPipeline, StoreOp, Texture, TextureFormat, TextureView, TextureViewDimension,
};

use crate::camera::Camera;
use crate::lights::Lights;
use crate::pipelines::{ALBEDO, DEPTH, HDR, MATERIAL, NORMAL, Pipelines};
use crate::scene::Scene;

const CUBE_SIZE: u32 = 256;

#[derive(Clone, Copy, PartialEq, Eq)]
enum SceneView {
    Environment,
    Screen,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct CameraUniform {
    view_projection: Mat4,
    inverse_view_projection: Mat4,
    position: Vec4,
}

fn create_texture(device: &Device, label: &str, format: TextureFormat, size: Extent3d) -> Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
}

fn bind_group<'resource>(
    device: &Device,
    pipeline: &RenderPipeline,
    group_index: u32,
    resources: impl IntoIterator<Item = BindingResource<'resource>>,
) -> BindGroup {
    let entries: Vec<wgpu::BindGroupEntry<'_>> = resources
        .into_iter()
        .enumerate()
        .map(|(index, resource)| wgpu::BindGroupEntry {
            binding: index as u32,
            resource,
        })
        .collect();
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(group_index),
        entries: &entries,
    })
}

fn color_attachment(view: &TextureView, load: LoadOp<Color>) -> RenderPassColorAttachment<'_> {
    RenderPassColorAttachment {
        view,
        depth_slice: None,
        resolve_target: None,
        ops: Operations {
            load,
            store: StoreOp::Store,
        },
    }
}

struct GBuffer {
    albedo: TextureView,
    normal: TextureView,
    material: TextureView,
    depth: TextureView,
    ambient_group: BindGroup,
    light_group: BindGroup,
}

impl GBuffer {
    fn new(device: &Device, pipelines: &Pipelines, size: Extent3d) -> Self {
        let view = |label, format| {
            create_texture(device, label, format, size).create_view(&Default::default())
        };
        let albedo = view("albedo", ALBEDO);
        let normal = view("normal", NORMAL);
        let material = view("material", MATERIAL);
        let depth = view("depth", DEPTH);

        let ambient_group = bind_group(
            device,
            &pipelines.ambient,
            0,
            [BindingResource::TextureView(&albedo)],
        );
        let light_group = bind_group(
            device,
            &pipelines.point_light,
            1,
            [
                BindingResource::TextureView(&albedo),
                BindingResource::TextureView(&normal),
                BindingResource::TextureView(&material),
                BindingResource::TextureView(&depth),
            ],
        );
        Self {
            albedo,
            normal,
            material,
            depth,
            ambient_group,
            light_group,
        }
    }

    fn depth_attachment(&self, load: Option<LoadOp<f32>>) -> RenderPassDepthStencilAttachment<'_> {
        RenderPassDepthStencilAttachment {
            view: &self.depth,
            depth_ops: load.map(|load| Operations {
                load,
                store: StoreOp::Store,
            }),
            stencil_ops: None,
        }
    }
}

struct Screen {
    size: Extent3d,
    g_buffer: GBuffer,
    hdr: TextureView,
    tone_group: BindGroup,
}

impl Screen {
    fn new(device: &Device, pipelines: &Pipelines, size: Extent3d) -> Self {
        let g_buffer = GBuffer::new(device, pipelines, size);
        let hdr = create_texture(device, "HDR", HDR, size).create_view(&Default::default());
        let tone_group = bind_group(
            device,
            &pipelines.tone_mapping,
            0,
            [BindingResource::TextureView(&hdr)],
        );
        Self {
            size,
            g_buffer,
            hdr,
            tone_group,
        }
    }
}

struct Reflection {
    bunny: Scene,
    center: Vec3,
    cube: Texture,
    group: BindGroup,
}

impl Reflection {
    fn new(device: &Device, pipelines: &Pipelines, bunny: Scene) -> Self {
        use wgpu::util::DeviceExt;

        const BUNNY_HEIGHT: f32 = 1.28;
        const FLOOR_Y: f32 = 0.025;

        let center = Vec3::new(0.0, FLOOR_Y + BUNNY_HEIGHT * 0.5, 1.35);
        let scale = BUNNY_HEIGHT / (bunny.max.y - bunny.min.y);
        let model = Mat4::from_translation(center)
            * Mat4::from_scale(Vec3::splat(scale))
            * Mat4::from_translation(-(bunny.min + bunny.max) * 0.5);
        let model_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("bunny model"),
            contents: bytemuck::bytes_of(&model),
            usage: BufferUsages::UNIFORM,
        });

        let cube = create_texture(
            device,
            "environment",
            HDR,
            Extent3d {
                width: CUBE_SIZE,
                height: CUBE_SIZE,
                depth_or_array_layers: 6,
            },
        );
        let cube_view = cube.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(TextureViewDimension::Cube),
            ..Default::default()
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let group = bind_group(
            device,
            &pipelines.reflection,
            1,
            [
                model_buffer.as_entire_binding(),
                BindingResource::TextureView(&cube_view),
                BindingResource::Sampler(&sampler),
            ],
        );

        Self {
            bunny,
            center,
            cube,
            group,
        }
    }
}

pub(crate) struct Renderer {
    pub(crate) camera: Camera,
    scene: Scene,
    reflection: Reflection,
    lights: Lights,
    pipelines: Pipelines,
    camera_buffer: Buffer,
    camera_group: BindGroup,
    screen: Screen,
}

impl Renderer {
    pub(crate) fn try_new(
        device: &Device,
        queue: &Queue,
        surface_format: TextureFormat,
        width: u32,
        height: u32,
    ) -> Result<Self, Box<dyn Error>> {
        let pipelines = Pipelines::new(device, surface_format);
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let material_layout = pipelines.geometry.get_bind_group_layout(1);
        let load_scene = |relative_path: &str| {
            let path = assets.join(relative_path);
            Scene::load(device, queue, &path, &material_layout)
                .map_err(|error| format!("{}: {error}", path.display()))
        };

        let mut scene = load_scene("staircase/staircase.gltf")?;
        let camera = scene.camera.take().ok_or("missing staircase camera")?;
        let bunny = load_scene("bunny_smooth/bunny_smooth.gltf")?;

        let reflection = Reflection::new(device, &pipelines, bunny);
        let lights = Lights::new(device);
        let size = Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let screen = Screen::new(device, &pipelines, size);

        let camera_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("camera"),
            size: mem::size_of::<CameraUniform>() as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let camera_group = bind_group(
            device,
            &pipelines.geometry,
            0,
            [camera_buffer.as_entire_binding()],
        );

        let renderer = Self {
            camera,
            scene,
            reflection,
            lights,
            pipelines,
            camera_buffer,
            camera_group,
            screen,
        };
        renderer.render_cubemap(device, queue);
        Ok(renderer)
    }

    fn write_camera_uniform(&self, queue: &Queue, view_projection: Mat4, position: Vec3) {
        let uniform = CameraUniform {
            view_projection,
            inverse_view_projection: view_projection.inverse(),
            position: position.extend(1.0),
        };
        queue.write_buffer(&self.camera_buffer, 0, bytemuck::bytes_of(&uniform));
    }

    fn render_cubemap(&self, device: &Device, queue: &Queue) {
        let cube = &self.reflection.cube;
        let center = self.reflection.center;
        let face_size = Extent3d {
            depth_or_array_layers: 1,
            ..cube.size()
        };
        let buffers = GBuffer::new(device, &self.pipelines, face_size);
        let projection = Mat4::perspective_rh(FRAC_PI_2, 1.0, 0.01, 100.0);
        let faces = [
            (Vec3::X, Vec3::Y),
            (-Vec3::X, Vec3::Y),
            (Vec3::Y, Vec3::Z),
            (-Vec3::Y, -Vec3::Z),
            (-Vec3::Z, Vec3::Y),
            (Vec3::Z, Vec3::Y),
        ];

        let indexed_faces = faces.into_iter().enumerate();
        for (face, (direction, up)) in indexed_faces {
            let view = Mat4::look_to_rh(center, direction, up);
            self.write_camera_uniform(queue, projection * view, center);

            let target = cube.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(TextureViewDimension::D2),
                base_array_layer: face as u32,
                array_layer_count: Some(1),
                ..Default::default()
            });
            let mut encoder = device.create_command_encoder(&Default::default());
            self.render_scene(&mut encoder, &buffers, &target, SceneView::Environment);
            queue.submit([encoder.finish()]);
        }
    }

    fn render_scene(
        &self,
        encoder: &mut CommandEncoder,
        buffers: &GBuffer,
        hdr: &TextureView,
        view: SceneView,
    ) {
        self.fill_g_buffer(encoder, buffers);
        self.apply_lighting(encoder, buffers, hdr);
        self.draw_markers_and_reflection(encoder, buffers, hdr, view);
    }

    fn fill_g_buffer(&self, encoder: &mut CommandEncoder, buffers: &GBuffer) {
        let clear = LoadOp::Clear(Color::BLACK);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("G-buffer"),
            color_attachments: &[
                Some(color_attachment(&buffers.albedo, clear)),
                Some(color_attachment(&buffers.normal, clear)),
                Some(color_attachment(&buffers.material, clear)),
            ],
            depth_stencil_attachment: Some(buffers.depth_attachment(Some(LoadOp::Clear(1.0)))),
            ..Default::default()
        });
        pass.set_pipeline(&self.pipelines.geometry);
        pass.set_bind_group(0, &self.camera_group, &[]);
        self.scene.draw(&mut pass);
    }

    fn apply_lighting(&self, encoder: &mut CommandEncoder, buffers: &GBuffer, hdr: &TextureView) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("deferred lighting"),
            color_attachments: &[Some(color_attachment(hdr, LoadOp::Clear(Color::BLACK)))],
            depth_stencil_attachment: Some(buffers.depth_attachment(None)),
            ..Default::default()
        });
        pass.set_pipeline(&self.pipelines.ambient);
        pass.set_bind_group(0, &buffers.ambient_group, &[]);
        pass.draw(0..6, 0..1);

        pass.set_pipeline(&self.pipelines.point_light);
        pass.set_bind_group(0, &self.camera_group, &[]);
        pass.set_bind_group(1, &buffers.light_group, &[]);
        self.lights.draw_volumes(&mut pass);
    }

    fn draw_markers_and_reflection(
        &self,
        encoder: &mut CommandEncoder,
        buffers: &GBuffer,
        hdr: &TextureView,
        view: SceneView,
    ) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("light markers and reflections"),
            color_attachments: &[Some(color_attachment(hdr, LoadOp::Load))],
            depth_stencil_attachment: Some(buffers.depth_attachment(Some(LoadOp::Load))),
            ..Default::default()
        });
        pass.set_pipeline(&self.pipelines.marker);
        pass.set_bind_group(0, &self.camera_group, &[]);
        self.lights.draw_markers(&mut pass);

        if view == SceneView::Screen {
            pass.set_pipeline(&self.pipelines.reflection);
            pass.set_bind_group(1, &self.reflection.group, &[]);
            self.reflection.bunny.draw_geometry(&mut pass);
        }
    }

    pub(crate) fn render(&mut self, device: &Device, queue: &Queue, output: &Texture) {
        let size = output.size();
        if self.screen.size != size {
            self.screen = Screen::new(device, &self.pipelines, size);
        }

        let view_projection = self.camera.view_projection(size.width, size.height);
        self.write_camera_uniform(queue, view_projection, self.camera.position);
        let mut encoder = device.create_command_encoder(&Default::default());
        self.render_scene(
            &mut encoder,
            &self.screen.g_buffer,
            &self.screen.hdr,
            SceneView::Screen,
        );

        self.tone_map(&mut encoder, output);
        queue.submit([encoder.finish()]);
    }

    fn tone_map(&self, encoder: &mut CommandEncoder, output: &Texture) {
        let target = output.create_view(&Default::default());
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("tone mapping"),
            color_attachments: &[Some(color_attachment(&target, LoadOp::Clear(Color::BLACK)))],
            ..Default::default()
        });
        pass.set_pipeline(&self.pipelines.tone_mapping);
        pass.set_bind_group(0, &self.screen.tone_group, &[]);
        pass.draw(0..6, 0..1);
    }
}
