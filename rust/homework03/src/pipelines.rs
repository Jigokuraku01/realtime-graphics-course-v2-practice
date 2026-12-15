use wgpu::{
    BindGroupLayout, BindingType, ColorTargetState, CompareFunction, DepthStencilState, Device,
    Face, RenderPipeline, ShaderModule, TextureFormat, TextureSampleType, TextureViewDimension,
    VertexBufferLayout,
};

use crate::lights::Lights;
use crate::scene::Vertex;

pub(crate) const ALBEDO: TextureFormat = TextureFormat::Rgba8Unorm;
pub(crate) const NORMAL: TextureFormat = TextureFormat::Rgba8Unorm;
pub(crate) const MATERIAL: TextureFormat = TextureFormat::Rg8Unorm;
pub(crate) const DEPTH: TextureFormat = TextureFormat::Depth32Float;
pub(crate) const HDR: TextureFormat = TextureFormat::Rgba16Float;

pub(crate) struct Pipelines {
    pub(crate) geometry: RenderPipeline,
    pub(crate) ambient: RenderPipeline,
    pub(crate) point_light: RenderPipeline,
    pub(crate) marker: RenderPipeline,
    pub(crate) reflection: RenderPipeline,
    pub(crate) tone_mapping: RenderPipeline,
}

enum DepthMode {
    Disabled,
    ReadOnly(CompareFunction),
    ReadWrite(CompareFunction),
}

impl DepthMode {
    fn state(self) -> Option<DepthStencilState> {
        let (compare, write) = match self {
            Self::Disabled => return None,
            Self::ReadOnly(compare) => (compare, false),
            Self::ReadWrite(compare) => (compare, true),
        };

        Some(DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(write),
            depth_compare: Some(compare),
            stencil: Default::default(),
            bias: Default::default(),
        })
    }
}

struct PipelineDescriptor<'resources> {
    shader: &'resources ShaderModule,
    vertex: &'resources str,
    fragment: &'resources str,
    layouts: &'resources [Option<&'resources BindGroupLayout>],
    buffers: &'resources [Option<VertexBufferLayout<'resources>>],
    targets: &'resources [Option<ColorTargetState>],
    depth: DepthMode,
    cull_mode: Option<Face>,
}

impl PipelineDescriptor<'_> {
    fn create(self, device: &Device) -> RenderPipeline {
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(self.fragment),
            bind_group_layouts: self.layouts,
            ..Default::default()
        });

        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(self.fragment),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: self.shader,
                entry_point: Some(self.vertex),
                buffers: self.buffers,
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: self.shader,
                entry_point: Some(self.fragment),
                targets: self.targets,
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                cull_mode: self.cull_mode,
                ..Default::default()
            },
            depth_stencil: self.depth.state(),
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        })
    }
}

fn bind_group_layout(device: &Device, label: &str, bindings: &[BindingType]) -> BindGroupLayout {
    let entries: Vec<wgpu::BindGroupLayoutEntry> = bindings
        .iter()
        .enumerate()
        .map(|(index, &ty)| wgpu::BindGroupLayoutEntry {
            binding: index as u32,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty,
            count: None,
        })
        .collect();

    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some(label),
        entries: &entries,
    })
}

fn additive_light_target() -> ColorTargetState {
    let additive = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    };
    ColorTargetState {
        format: HDR,
        blend: Some(wgpu::BlendState {
            color: additive,
            alpha: additive,
        }),
        write_mask: wgpu::ColorWrites::COLOR,
    }
}

impl Pipelines {
    #[must_use]
    pub(crate) fn new(device: &Device, surface_format: TextureFormat) -> Self {
        let uniform = BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        };
        let sampler = BindingType::Sampler(wgpu::SamplerBindingType::Filtering);
        let texture = |view_dimension, sample_type| BindingType::Texture {
            sample_type,
            view_dimension,
            multisampled: false,
        };
        let float = TextureSampleType::Float { filterable: true };
        let color = texture(TextureViewDimension::D2, float);
        let depth_buffer = texture(TextureViewDimension::D2, TextureSampleType::Depth);
        let cube = texture(TextureViewDimension::Cube, float);

        let camera = bind_group_layout(device, "camera", &[uniform]);
        let material = bind_group_layout(device, "material", &[uniform, color, sampler]);
        let g_buffer = bind_group_layout(device, "G-buffer", &[color, color, color, depth_buffer]);
        let environment = bind_group_layout(device, "reflection", &[uniform, cube, sampler]);
        let fullscreen = bind_group_layout(device, "fullscreen", &[color]);

        let geometry_shader = device.create_shader_module(wgpu::include_wgsl!("geometry.wgsl"));
        let light_shader = device.create_shader_module(wgpu::include_wgsl!("lighting.wgsl"));
        let reflection_shader = device.create_shader_module(wgpu::include_wgsl!("reflection.wgsl"));
        let fullscreen_shader = device.create_shader_module(wgpu::include_wgsl!("fullscreen.wgsl"));

        Self {
            geometry: PipelineDescriptor {
                shader: &geometry_shader,
                vertex: "geometry_vertex",
                fragment: "geometry",
                layouts: &[Some(&camera), Some(&material)],
                buffers: &[Some(Vertex::LAYOUT)],
                targets: &[
                    Some(ALBEDO.into()),
                    Some(NORMAL.into()),
                    Some(MATERIAL.into()),
                ],
                depth: DepthMode::ReadWrite(CompareFunction::Less),
                cull_mode: None,
            }
            .create(device),
            ambient: PipelineDescriptor {
                shader: &fullscreen_shader,
                vertex: "fullscreen",
                fragment: "ambient",
                layouts: &[Some(&fullscreen)],
                buffers: &[],
                targets: &[Some(HDR.into())],
                depth: DepthMode::ReadOnly(CompareFunction::Always),
                cull_mode: None,
            }
            .create(device),
            point_light: PipelineDescriptor {
                shader: &light_shader,
                vertex: "volume_vertex",
                fragment: "point_light",
                layouts: &[Some(&camera), Some(&g_buffer)],
                buffers: &Lights::LAYOUTS,
                targets: &[Some(additive_light_target())],
                depth: DepthMode::ReadOnly(CompareFunction::GreaterEqual),
                cull_mode: Some(Face::Front),
            }
            .create(device),
            marker: PipelineDescriptor {
                shader: &light_shader,
                vertex: "marker_vertex",
                fragment: "marker",
                layouts: &[Some(&camera)],
                buffers: &Lights::LAYOUTS,
                targets: &[Some(HDR.into())],
                depth: DepthMode::ReadWrite(CompareFunction::Less),
                cull_mode: Some(Face::Back),
            }
            .create(device),
            reflection: PipelineDescriptor {
                shader: &reflection_shader,
                vertex: "reflection_vertex",
                fragment: "reflection",
                layouts: &[Some(&camera), Some(&environment)],
                buffers: &[Some(Vertex::LAYOUT)],
                targets: &[Some(HDR.into())],
                depth: DepthMode::ReadWrite(CompareFunction::Less),
                cull_mode: Some(Face::Back),
            }
            .create(device),
            tone_mapping: PipelineDescriptor {
                shader: &fullscreen_shader,
                vertex: "fullscreen",
                fragment: "tone_mapping",
                layouts: &[Some(&fullscreen)],
                buffers: &[],
                targets: &[Some(surface_format.into())],
                depth: DepthMode::Disabled,
                cull_mode: None,
            }
            .create(device),
        }
    }
}
