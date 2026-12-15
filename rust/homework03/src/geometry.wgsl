struct Camera {
    view_projection: mat4x4f,
    inverse_view_projection: mat4x4f,
    position: vec3f,
}

@group(0) @binding(0)
var<uniform> camera: Camera;

struct Material {
    base_color: vec4f,
    metallic: f32,
    roughness: f32,
}

@group(1) @binding(0)
var<uniform> material: Material;
@group(1) @binding(1)
var base_color: texture_2d<f32>;
@group(1) @binding(2)
var linear_sampler: sampler;

struct VertexOut {
    @builtin(position) position: vec4f,
    @location(0) normal: vec3f,
    @location(1) uv: vec2f,
}

@vertex
fn geometry_vertex(
    @location(0) position: vec3f,
    @location(1) normal: vec3f,
    @location(2) uv: vec2f,
) -> VertexOut {
    return VertexOut(camera.view_projection * vec4f(position, 1.0), normal, uv);
}

struct GBuffer {
    @location(0) albedo: vec4f,
    @location(1) normal: vec4f,
    @location(2) material: vec2f,
}

@fragment
fn geometry(in: VertexOut) -> GBuffer {
    let albedo = textureSample(base_color, linear_sampler, in.uv) * material.base_color;
    let normal = normalize(in.normal) * 0.5 + 0.5;
    return GBuffer(albedo, vec4f(normal, 1.0), vec2f(material.metallic, material.roughness));
}
