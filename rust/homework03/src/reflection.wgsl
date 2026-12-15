struct Camera {
    view_projection: mat4x4f,
    inverse_view_projection: mat4x4f,
    position: vec3f,
}

@group(0) @binding(0)
var<uniform> camera: Camera;

@group(1) @binding(0)
var<uniform> model: mat4x4f;
@group(1) @binding(1)
var environment: texture_cube<f32>;
@group(1) @binding(2)
var linear_sampler: sampler;

struct VertexOut {
    @builtin(position) position: vec4f,
    @location(0) world: vec3f,
    @location(1) normal: vec3f,
}

@vertex
fn reflection_vertex(@location(0) position: vec3f, @location(1) normal: vec3f) -> VertexOut {
    let world = model * vec4f(position, 1.0);
    return VertexOut(camera.view_projection * world, world.xyz, (model * vec4f(normal, 0.0)).xyz);
}

@fragment
fn reflection(in: VertexOut) -> @location(0) vec4f {
    let direction = reflect(in.world - camera.position, normalize(in.normal));
    return textureSample(environment, linear_sampler, vec3f(direction.xy, -direction.z));
}
