@group(0) @binding(0) var fontTexture: texture_2d<f32>;
@group(0) @binding(1) var linearSampler: sampler;

var<immediate> transform: mat4x4f;

@vertex
fn vertexMain() -> @builtin(position) vec4f {
    return vec4f(0.0, 0.0, 0.0, 1.0);
}

@fragment
fn fragmentMain() -> @location(0) vec4f {
    return vec4f(0.0);
}
