use std::fs;
use std::mem;
use std::path::Path;

use glam::{Mat4, Vec2};
use wgpu_app::{AppConfig, KeyCode, MsdfFont, WgpuApp, WgpuState, downsample, load_msdf_font, run};

const PROJECT_ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn load_shader_module(
    device: &wgpu::Device,
    path: impl AsRef<Path>,
) -> std::io::Result<wgpu::ShaderModule> {
    let source = fs::read_to_string(path)?;
    Ok(device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(source.into()),
    }))
}

fn load_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    path: impl AsRef<Path>,
) -> wgpu::Texture {
    let image = image::open(path)
        .expect("failed to load texture")
        .into_rgba8();
    let mut mipmaps = vec![image];

    while mipmaps.last().unwrap().width() > 1 && mipmaps.last().unwrap().height() > 1 {
        let next = downsample(mipmaps.last().unwrap(), false);
        mipmaps.push(next);
    }

    let image = &mipmaps[0];
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("font texture"),
        size: wgpu::Extent3d {
            width: image.width(),
            height: image.height(),
            depth_or_array_layers: 1,
        },
        mip_level_count: mipmaps.len() as u32,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });

    for (level, mipmap) in mipmaps.iter().enumerate() {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: level as u32,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            mipmap.as_raw(),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * mipmap.width()),
                rows_per_image: Some(mipmap.height()),
            },
            wgpu::Extent3d {
                width: mipmap.width(),
                height: mipmap.height(),
                depth_or_array_layers: 1,
            },
        );
    }

    texture
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Immediates {
    transform: Mat4,
    sdf_scale: f32,
    padding: [f32; 3],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    position: Vec2,
    texcoord: Vec2,
}

struct Practice15 {
    font: MsdfFont,
    font_texture: wgpu::Texture,
    bind_group: wgpu::BindGroup,
    pipeline: wgpu::RenderPipeline,
    vertex_buffer: Option<wgpu::Buffer>,
    vertex_count: u32,
    text_center: Vec2,
    text_size: Vec2,
    text: String,
    text_changed: bool,
}

impl Practice15 {
    fn update_text(&mut self, app: &WgpuState) {
        let texture_size = Vec2::new(
            self.font_texture.width() as f32,
            self.font_texture.height() as f32,
        );
        let mut vertices = Vec::with_capacity(self.text.len() * 6);
        let mut pen = Vec2::ZERO;
        let mut min = Vec2::INFINITY;
        let mut max = Vec2::NEG_INFINITY;

        for ch in self.text.chars() {
            let glyph = &self.font.glyphs[&ch];
            let position = pen + Vec2::new(glyph.x_offset as f32, glyph.y_offset as f32);
            pen.x += glyph.advance as f32;
            if glyph.width == 0 || glyph.height == 0 {
                continue;
            }

            let size = Vec2::new(glyph.width as f32, glyph.height as f32);
            min = min.min(position);
            max = max.max(position + size);

            let texel = Vec2::new(glyph.x as f32, glyph.y as f32);
            let corners = [Vec2::ZERO, Vec2::X, Vec2::Y, Vec2::Y, Vec2::X, Vec2::ONE];
            vertices.extend(corners.map(|corner| Vertex {
                position: position + corner * size,
                texcoord: (texel + corner * size) / texture_size,
            }));
        }

        self.text_changed = false;
        self.vertex_count = vertices.len() as u32;
        if vertices.is_empty() {
            return;
        }

        self.text_center = (min + max) * 0.5;
        self.text_size = max - min;

        let bytes = bytemuck::cast_slice(&vertices);
        let size = bytes.len() as u64;
        let buffer = match &self.vertex_buffer {
            Some(buffer) if buffer.size() >= size => buffer,
            _ => {
                let buffer = app.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("glyph vertices"),
                    size: size.next_power_of_two(),
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                self.vertex_buffer.insert(buffer)
            }
        };
        app.queue.write_buffer(buffer, 0, bytes);
    }
}

impl WgpuApp for Practice15 {
    fn new(app: &WgpuState) -> Self {
        let shader = load_shader_module(&app.device, Path::new(PROJECT_ROOT).join("shader.wgsl"))
            .expect("failed to load shader");

        let bind_group_layout =
            app.device
                .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: None,
                    entries: &[
                        wgpu::BindGroupLayoutEntry {
                            binding: 0,
                            visibility: wgpu::ShaderStages::FRAGMENT,
                            ty: wgpu::BindingType::Texture {
                                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                                view_dimension: wgpu::TextureViewDimension::D2,
                                multisampled: false,
                            },
                            count: None,
                        },
                        wgpu::BindGroupLayoutEntry {
                            binding: 1,
                            visibility: wgpu::ShaderStages::FRAGMENT,
                            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                            count: None,
                        },
                    ],
                });

        let pipeline_layout = app
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                bind_group_layouts: &[Some(&bind_group_layout)],
                immediate_size: mem::size_of::<Immediates>() as u32,
                ..Default::default()
            });

        let pipeline = app
            .device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: None,
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vertexMain"),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: mem::size_of::<Vertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2],
                    })],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fragmentMain"),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: app.surface_format(),
                        blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    ..Default::default()
                },
                depth_stencil: None,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            });

        let linear_sampler = app.device.create_sampler(&wgpu::SamplerDescriptor {
            label: None,
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });

        let font = load_msdf_font(Path::new(PROJECT_ROOT).join("font/font-msdf.json"))
            .expect("failed to load MSDF font");
        let font_texture = load_texture(&app.device, &app.queue, &font.texture_path);
        let texture_view = font_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = app.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&texture_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&linear_sampler),
                },
            ],
        });

        app.window.set_ime_allowed(true);
        Self {
            font,
            font_texture,
            bind_group,
            pipeline,
            vertex_buffer: None,
            vertex_count: 0,
            text_center: Vec2::ZERO,
            text_size: Vec2::ZERO,
            text: String::from("Hello, world!"),
            text_changed: true,
        }
    }

    fn redraw(&mut self, app: &mut WgpuState) {
        let Some(surface_texture) = app.begin_frame() else {
            return;
        };

        if self.text_changed {
            self.update_text(app);
        }

        let target_view = surface_texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = app.device.create_command_encoder(&Default::default());
        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.8,
                            g: 0.8,
                            b: 1.0,
                            a: 0.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            if let Some(buffer) = &self.vertex_buffer
                && self.vertex_count > 0
            {
                let window_size = Vec2::new(app.width() as f32, app.height() as f32);
                let scale = (window_size / self.text_size).min_element().min(5.0);
                let half = window_size * 0.5 / scale;
                let transform = Mat4::orthographic_rh(-half.x, half.x, half.y, -half.y, 0.0, 1.0)
                    * Mat4::from_translation(-self.text_center.extend(0.0));
                let immediates = Immediates {
                    transform,
                    sdf_scale: self.font.sdf_scale,
                    padding: [0.0; 3],
                };

                render_pass.set_pipeline(&self.pipeline);
                render_pass.set_bind_group(0, &self.bind_group, &[]);
                render_pass.set_immediates(0, bytemuck::bytes_of(&immediates));
                render_pass.set_vertex_buffer(0, buffer.slice(..));
                render_pass.draw(0..self.vertex_count, 0..1);
            }
        }

        app.queue.submit(std::iter::once(encoder.finish()));
        app.queue.present(surface_texture);
    }

    fn on_keydown(&mut self, _app: &mut WgpuState, key: KeyCode) {
        if key == KeyCode::Backspace && self.text.pop().is_some() {
            self.text_changed = true;
        }
    }

    fn on_text_input(&mut self, _app: &mut WgpuState, text: &str) {
        for ch in text.chars() {
            if self.font.glyphs.contains_key(&ch) {
                self.text.push(ch);
                self.text_changed = true;
            }
        }
    }
}

fn main() {
    run::<Practice15>(AppConfig {
        title: "Practice15",
        width: 1280,
        height: 720,
        srgb: true,
    });
}
