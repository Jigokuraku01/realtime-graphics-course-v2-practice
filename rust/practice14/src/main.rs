use std::f32::consts::PI;
use std::fs;
use std::mem;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use glam::{Mat4, Vec3, Vec4};
use gltf::Semantic;
use gltf::accessor::{DataType, Dimensions};
use gltf::mesh::util::ReadIndices;
use wgpu::util::DeviceExt;
use wgpu_app::{AppConfig, KeyCode, WgpuApp, WgpuState, downsample, run};

const PROJECT_ROOT: &str = env!("CARGO_MANIFEST_DIR");
const LOD_COUNT: usize = 6;
const LOD_STEP: f32 = 1.0;
const QUERY_SIZE: u64 = mem::size_of::<[u64; 2]>() as u64;

#[derive(Clone, Copy)]
enum QueryState {
    Free,
    Rendering,
    ReadyToResolve([usize; LOD_COUNT]),
    Mapping,
}

struct QueryData {
    query_set: wgpu::QuerySet,
    resolve_buffer: wgpu::Buffer,
    map_buffer: wgpu::Buffer,
    state: Arc<Mutex<QueryState>>,
}

impl QueryData {
    fn new(device: &wgpu::Device) -> Self {
        let query_set = device.create_query_set(&wgpu::QuerySetDescriptor {
            label: None,
            ty: wgpu::QueryType::Timestamp,
            count: 2,
        });
        let resolve_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: QUERY_SIZE,
            usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let map_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: QUERY_SIZE,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        Self {
            query_set,
            resolve_buffer,
            map_buffer,
            state: Arc::new(Mutex::new(QueryState::Free)),
        }
    }

    fn submitted(&self, queue: &wgpu::Queue, counts: [usize; LOD_COUNT]) {
        let state = Arc::clone(&self.state);
        queue.on_submitted_work_done(move || {
            *state.lock().unwrap() = QueryState::ReadyToResolve(counts);
        });
    }

    fn resolve(&self, device: &wgpu::Device, queue: &wgpu::Queue, counts: [usize; LOD_COUNT]) {
        let mut encoder = device.create_command_encoder(&Default::default());
        encoder.resolve_query_set(&self.query_set, 0..2, &self.resolve_buffer, 0);
        encoder.copy_buffer_to_buffer(&self.resolve_buffer, 0, &self.map_buffer, 0, QUERY_SIZE);
        queue.submit([encoder.finish()]);

        *self.state.lock().unwrap() = QueryState::Mapping;
        let state = Arc::clone(&self.state);
        let buffer = self.map_buffer.clone();
        let period = f64::from(queue.get_timestamp_period());
        self.map_buffer
            .map_async(wgpu::MapMode::Read, .., move |result| {
                if let Err(error) = result {
                    eprintln!("failed to map timestamp buffer: {error}");
                    *state.lock().unwrap() = QueryState::Free;
                    return;
                }
                let [start, end] = {
                    let data = buffer.get_mapped_range(..).unwrap();
                    bytemuck::pod_read_unaligned::<[u64; 2]>(&data)
                };
                let visible: usize = counts.iter().sum();
                if let Some(ticks) = end.checked_sub(start) {
                    let milliseconds = ticks as f64 * period / 1_000_000.0;
                    println!("GPU: {milliseconds:.3} ms, visible: {visible}, LOD: {counts:?}");
                } else {
                    println!("GPU: n/a, visible: {visible}, LOD: {counts:?}");
                }
                buffer.unmap();
                *state.lock().unwrap() = QueryState::Free;
            });
    }
}

struct QueryPool {
    device: wgpu::Device,
    queue: wgpu::Queue,
    queries: Vec<QueryData>,
}

impl QueryPool {
    fn new(app: &WgpuState) -> Self {
        Self {
            device: app.device.clone(),
            queue: app.queue.clone(),
            queries: Vec::new(),
        }
    }

    fn acquire(&mut self) -> &QueryData {
        let free = self
            .queries
            .iter()
            .position(|query| matches!(*query.state.lock().unwrap(), QueryState::Free));
        let query = match free {
            Some(index) => &self.queries[index],
            None => self.queries.push_mut(QueryData::new(&self.device)),
        };
        *query.state.lock().unwrap() = QueryState::Rendering;
        query
    }

    fn process_completed(&self, poll_type: wgpu::PollType) -> Result<(), wgpu::PollError> {
        self.device.poll(poll_type)?;
        for query in &self.queries {
            let state = *query.state.lock().unwrap();
            if let QueryState::ReadyToResolve(counts) = state {
                query.resolve(&self.device, &self.queue, counts);
            }
        }
        Ok(())
    }

    fn finish(&self) -> Result<(), wgpu::PollError> {
        self.process_completed(wgpu::PollType::wait_indefinitely())?;
        self.device.poll(wgpu::PollType::wait_indefinitely())?;
        Ok(())
    }
}

impl Drop for QueryPool {
    fn drop(&mut self) {
        if !std::thread::panicking()
            && let Err(error) = self.finish()
        {
            eprintln!("failed to finish GPU queries: {error}");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct CameraUniforms {
    view_projection: Mat4,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct LightsUniforms {
    light_direction: Vec3,
    padding: f32,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    position: [f32; 3],
    normal: [f32; 3],
    texcoord: [f32; 2],
}

struct Model {
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    index_format: wgpu::IndexFormat,
    index_count: u32,
    radius: f32,
}

fn frustum_planes(view_projection: Mat4) -> [Vec4; 6] {
    let mut planes = [
        Vec4::new(-1.0, 0.0, 0.0, -1.0), // left:   -x <= w
        Vec4::new(1.0, 0.0, 0.0, -1.0),  // right:   x <= w
        Vec4::new(0.0, -1.0, 0.0, -1.0), // bottom: -y <= w
        Vec4::new(0.0, 1.0, 0.0, -1.0),  // top:     y <= w
        Vec4::new(0.0, 0.0, -1.0, 0.0),  // near:    0 <= z
        Vec4::new(0.0, 0.0, 1.0, -1.0),  // far:     z <= w
    ];
    let transpose = view_projection.transpose();
    for plane in &mut planes {
        *plane = transpose * *plane;
        *plane /= plane.truncate().length();
    }
    planes
}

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

fn load_buffer<T: bytemuck::Pod>(
    device: &wgpu::Device,
    data: &[T],
    usage: wgpu::BufferUsages,
) -> wgpu::Buffer {
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: None,
        contents: bytemuck::cast_slice(data),
        usage: wgpu::BufferUsages::COPY_DST | usage,
    })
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
        label: Some("albedo texture"),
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

fn albedo_texture_path(material: gltf::Material<'_>) -> Option<&str> {
    let texture = material
        .pbr_metallic_roughness()
        .base_color_texture()?
        .texture();
    match texture.source().source() {
        gltf::image::Source::Uri { uri, .. } => Some(uri),
        gltf::image::Source::View { .. } => panic!("expected an external albedo texture"),
    }
}

fn read_attribute<'a, T: gltf::accessor::Item>(
    primitive: &gltf::Primitive,
    buffers: &'a [gltf::buffer::Data],
    semantic: Semantic,
    data_type: DataType,
    dimensions: Dimensions,
) -> gltf::accessor::Iter<'a, T> {
    let accessor = primitive.get(&semantic).expect("missing vertex attribute");
    assert_eq!(accessor.data_type(), data_type);
    assert_eq!(accessor.dimensions(), dimensions);
    gltf::accessor::Iter::new(accessor, |buffer| Some(&buffers[buffer.index()]))
        .expect("failed to read vertex attribute")
}

fn create_model(
    device: &wgpu::Device,
    primitive: &gltf::Primitive,
    buffers: &[gltf::buffer::Data],
) -> Model {
    let positions = read_attribute(
        primitive,
        buffers,
        Semantic::Positions,
        DataType::F32,
        Dimensions::Vec3,
    );
    let mut normals = read_attribute(
        primitive,
        buffers,
        Semantic::Normals,
        DataType::F32,
        Dimensions::Vec3,
    );
    let mut texcoords = read_attribute(
        primitive,
        buffers,
        Semantic::TexCoords(0),
        DataType::F32,
        Dimensions::Vec2,
    );
    for count in [normals.len(), texcoords.len()] {
        assert_eq!(count, positions.len());
    }

    let vertices: Vec<_> = positions
        .map(|position| Vertex {
            position,
            normal: normals.next().unwrap(),
            texcoord: texcoords.next().unwrap(),
        })
        .collect();
    let vertex_buffer = load_buffer(device, &vertices, wgpu::BufferUsages::VERTEX);
    let radius = vertices
        .iter()
        .map(|vertex| Vec3::from_array(vertex.position).length())
        .fold(0.0, f32::max);

    let reader = primitive.reader(|buffer| Some(&buffers[buffer.index()]));
    let indices = reader.read_indices().expect("missing indices");
    let (index_buffer, index_format, index_count) = match indices {
        ReadIndices::U16(indices) => {
            let indices: Vec<_> = indices.collect();
            (
                load_buffer(device, &indices, wgpu::BufferUsages::INDEX),
                wgpu::IndexFormat::Uint16,
                indices.len() as u32,
            )
        }
        ReadIndices::U32(indices) => {
            let indices: Vec<_> = indices.collect();
            (
                load_buffer(device, &indices, wgpu::BufferUsages::INDEX),
                wgpu::IndexFormat::Uint32,
                indices.len() as u32,
            )
        }
        ReadIndices::U8(_) => panic!("unsupported glTF index format"),
    };

    Model {
        vertex_buffer,
        index_buffer,
        index_format,
        index_count,
        radius,
    }
}

struct Practice14 {
    models: Vec<Model>,
    query_pool: QueryPool,
    positions: Vec<Vec3>,
    visible: [Vec<Vec3>; LOD_COUNT],
    instance_buffer: wgpu::Buffer,
    depth_buffer: Option<wgpu::Texture>,
    depth_buffer_view: Option<wgpu::TextureView>,
    camera_uniform_buffer: wgpu::Buffer,
    uniform_bind_group: wgpu::BindGroup,
    texture_bind_group: wgpu::BindGroup,
    pipeline: wgpu::RenderPipeline,
    last_frame_start: Instant,
    camera_position: Vec3,
    camera_rotation: f32,
}

impl Practice14 {
    fn update_instances(&mut self, queue: &wgpu::Queue, view_projection: Mat4) {
        let planes = frustum_planes(view_projection);
        let radius = self.models[0].radius;
        for instances in &mut self.visible {
            instances.clear();
        }

        for &position in &self.positions {
            let center = position.extend(1.0);
            if planes.iter().any(|plane| plane.dot(center) > radius) {
                continue;
            }

            let distance = self.camera_position.distance(position);
            let lod = (distance / LOD_STEP) as usize;
            self.visible[lod.min(LOD_COUNT - 1)].push(position);
        }

        let mut offset = 0;
        for instances in &self.visible {
            if instances.is_empty() {
                continue;
            }
            let data = bytemuck::cast_slice(instances);
            queue.write_buffer(&self.instance_buffer, offset, data);
            offset += data.len() as u64;
        }
    }
}

impl WgpuApp for Practice14 {
    fn new(app: &WgpuState) -> Self {
        let shader = load_shader_module(&app.device, Path::new(PROJECT_ROOT).join("shader.wgsl"))
            .expect("failed to load shader");

        let uniform_bind_group_layout =
            app.device
                .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: None,
                    entries: &[
                        wgpu::BindGroupLayoutEntry {
                            binding: 0,
                            visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                            ty: wgpu::BindingType::Buffer {
                                ty: wgpu::BufferBindingType::Uniform,
                                has_dynamic_offset: false,
                                min_binding_size: None,
                            },
                            count: None,
                        },
                        wgpu::BindGroupLayoutEntry {
                            binding: 1,
                            visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                            ty: wgpu::BindingType::Buffer {
                                ty: wgpu::BufferBindingType::Uniform,
                                has_dynamic_offset: false,
                                min_binding_size: None,
                            },
                            count: None,
                        },
                    ],
                });

        let camera_uniform_buffer = app.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: mem::size_of::<CameraUniforms>() as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::UNIFORM,
            mapped_at_creation: false,
        });

        let lights_uniform_buffer = app.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: mem::size_of::<LightsUniforms>() as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::UNIFORM,
            mapped_at_creation: false,
        });

        let lights_uniforms = LightsUniforms {
            light_direction: Vec3::new(1.0, 2.0, 3.0).normalize(),
            padding: 0.0,
        };
        app.queue.write_buffer(
            &lights_uniform_buffer,
            0,
            bytemuck::bytes_of(&lights_uniforms),
        );

        let uniform_bind_group = app.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &uniform_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: camera_uniform_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: lights_uniform_buffer.as_entire_binding(),
                },
            ],
        });

        let texture_bind_group_layout =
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
                bind_group_layouts: &[
                    Some(&uniform_bind_group_layout),
                    Some(&texture_bind_group_layout),
                ],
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
                    buffers: &[
                        Some(wgpu::VertexBufferLayout {
                            array_stride: mem::size_of::<Vertex>() as u64,
                            step_mode: wgpu::VertexStepMode::Vertex,
                            attributes: &wgpu::vertex_attr_array![
                                0 => Float32x3, 1 => Float32x3, 2 => Float32x2
                            ],
                        }),
                        Some(wgpu::VertexBufferLayout {
                            array_stride: mem::size_of::<Vec3>() as u64,
                            step_mode: wgpu::VertexStepMode::Instance,
                            attributes: &wgpu::vertex_attr_array![3 => Float32x3],
                        }),
                    ],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fragmentMain"),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: app.surface_format(),
                        blend: None,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    cull_mode: None,
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth24Plus,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::Less),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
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

        let model_path = Path::new(PROJECT_ROOT).join("bunny/bunny.gltf");
        let model_root = model_path.parent().unwrap();
        let gltf::Gltf { document, blob } =
            gltf::Gltf::open(&model_path).expect("failed to load glTF");
        let buffers = gltf::import_buffers(&document, Some(model_root), blob)
            .expect("failed to load glTF buffers");

        let mesh = document.meshes().next().expect("missing glTF mesh");
        let primitive = mesh.primitives().next().expect("missing glTF primitive");
        let path = albedo_texture_path(primitive.material()).expect("missing albedo texture");
        let texture = load_texture(&app.device, &app.queue, model_root.join(path));
        let texture_view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let texture_bind_group = app.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &texture_bind_group_layout,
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

        let mut models = Vec::new();
        for mesh in document.meshes() {
            assert_eq!(mesh.primitives().len(), 1);
            let primitive = mesh.primitives().next().unwrap();
            models.push(create_model(&app.device, &primitive, &buffers));
        }
        assert_eq!(models.len(), LOD_COUNT);

        let mut positions = Vec::new();
        for z in -16..16 {
            for x in -16..16 {
                positions.push(Vec3::new(x as f32, 0.0, z as f32));
            }
        }
        let instance_buffer = load_buffer(&app.device, &positions, wgpu::BufferUsages::VERTEX);

        Self {
            models,
            query_pool: QueryPool::new(app),
            positions,
            visible: std::array::from_fn(|_| Vec::new()),
            instance_buffer,
            depth_buffer: None,
            depth_buffer_view: None,
            camera_uniform_buffer,
            uniform_bind_group,
            texture_bind_group,
            pipeline,
            last_frame_start: Instant::now(),
            camera_position: Vec3::new(0.0, 1.5, 3.0),
            camera_rotation: 0.0,
        }
    }

    fn redraw(&mut self, app: &mut WgpuState) {
        self.query_pool
            .process_completed(wgpu::PollType::Poll)
            .expect("failed to poll GPU queries");

        let Some(surface_texture) = app.begin_frame() else {
            return;
        };

        if self.depth_buffer.as_ref().is_none_or(|depth_buffer| {
            depth_buffer.width() != app.width() || depth_buffer.height() != app.height()
        }) {
            let depth_buffer = app.device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d {
                    width: app.width(),
                    height: app.height(),
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Depth24Plus,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TRANSIENT_ATTACHMENT,
                view_formats: &[],
            });
            let depth_buffer_view =
                depth_buffer.create_view(&wgpu::TextureViewDescriptor::default());
            self.depth_buffer = Some(depth_buffer);
            self.depth_buffer_view = Some(depth_buffer_view);
        }

        let now = Instant::now();
        let dt = (now - self.last_frame_start).as_secs_f32();
        self.last_frame_start = now;

        if app.keydown.contains(&KeyCode::ArrowLeft) {
            self.camera_rotation -= 3.0 * dt;
        }
        if app.keydown.contains(&KeyCode::ArrowRight) {
            self.camera_rotation += 3.0 * dt;
        }
        let rotation = Mat4::from_rotation_y(-self.camera_rotation);
        let movement = Vec3::new(
            f32::from(app.keydown.contains(&KeyCode::KeyD))
                - f32::from(app.keydown.contains(&KeyCode::KeyA)),
            f32::from(app.keydown.contains(&KeyCode::ArrowUp))
                - f32::from(app.keydown.contains(&KeyCode::ArrowDown)),
            f32::from(app.keydown.contains(&KeyCode::KeyS))
                - f32::from(app.keydown.contains(&KeyCode::KeyW)),
        );
        self.camera_position += rotation.transform_vector3(movement) * (3.0 * dt);

        let view_matrix = rotation.transpose() * Mat4::from_translation(-self.camera_position);
        let projection_matrix = Mat4::perspective_rh(
            PI / 2.0,
            app.width() as f32 / app.height() as f32,
            0.1,
            100.0,
        );
        let camera_uniforms = CameraUniforms {
            view_projection: projection_matrix * view_matrix,
        };
        app.queue.write_buffer(
            &self.camera_uniform_buffer,
            0,
            bytemuck::bytes_of(&camera_uniforms),
        );

        self.update_instances(&app.queue, camera_uniforms.view_projection);
        let counts = self.visible.each_ref().map(Vec::len);
        let query = self.query_pool.acquire();

        let target_view = surface_texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = app.device.create_command_encoder(&Default::default());
        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                timestamp_writes: Some(wgpu::RenderPassTimestampWrites {
                    query_set: &query.query_set,
                    beginning_of_pass_write_index: Some(0),
                    end_of_pass_write_index: Some(1),
                }),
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
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: self.depth_buffer_view.as_ref().unwrap(),
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            render_pass.set_pipeline(&self.pipeline);
            render_pass.set_bind_group(0, &self.uniform_bind_group, &[]);
            render_pass.set_bind_group(1, &self.texture_bind_group, &[]);
            render_pass.set_vertex_buffer(1, self.instance_buffer.slice(..));
            let mut first = 0;
            for (model, count) in self.models.iter().zip(counts) {
                if count == 0 {
                    continue;
                }
                let end = first + count as u32;
                render_pass.set_vertex_buffer(0, model.vertex_buffer.slice(..));
                render_pass.set_index_buffer(model.index_buffer.slice(..), model.index_format);
                render_pass.draw_indexed(0..model.index_count, 0, first..end);
                first = end;
            }
        }

        app.queue.submit(std::iter::once(encoder.finish()));
        query.submitted(&app.queue, counts);
        app.queue.present(surface_texture);
    }
}

fn main() {
    run::<Practice14>(AppConfig {
        title: "Practice14",
        width: 1280,
        height: 720,
        srgb: false,
    });
}
