struct Immediates {
    transform: mat4x4f,
    sdfScale: f32,
}

struct VertexIn {
    @location(0) position: vec2f,
    @location(1) texcoord: vec2f,
}

struct VertexOut {
    @builtin(position) clipPosition: vec4f,
    @location(0) texcoord: vec2f,
}

@group(0) @binding(0) var fontTexture: texture_2d<f32>;
@group(0) @binding(1) var linearSampler: sampler;

var<immediate> immediates: Immediates;

@vertex
fn vertexMain(in: VertexIn) -> VertexOut {
    return VertexOut(immediates.transform * vec4f(in.position, 0.0, 1.0), in.texcoord);
}

fn median(v: vec3f) -> f32 {
    return max(min(v.r, v.g), min(max(v.r, v.g), v.b));
}

@fragment
fn fragmentMain(in: VertexOut) -> @location(0) vec4f {
    let msdf = textureSample(fontTexture, linearSampler, in.texcoord).rgb;
    let sdfValue = immediates.sdfScale * (median(msdf) - 0.5);
    let gradient = vec2f(dpdx(sdfValue), dpdy(sdfValue));
    let width = max(length(gradient) / sqrt(2.0), 0.0001);
    let fill = smoothstep(-width, width, sdfValue);
    let outline = smoothstep(-width, width, sdfValue + 1.0);
    let white = outline * (1.0 - fill);
    return vec4f(vec3f(white), fill + white);
}
