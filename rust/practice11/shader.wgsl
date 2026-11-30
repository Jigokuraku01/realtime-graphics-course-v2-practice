struct VertexIn {
    @builtin(vertex_index) vertexIndex: u32,
    @location(0) position: vec3f,
    @location(1) size: f32,
    @location(2) rotation: f32,
    @location(3) life: f32,
    @location(4) maxLife: f32,
}

struct VertexOut {
    @builtin(position) position: vec4f,
    @location(0) texcoord: vec2f,
    @location(1) fade: f32,
}

struct Camera {
    viewProjection: mat4x4f,
    position: vec3f,
}

@group(0) @binding(0) var<uniform> camera: Camera;
@group(0) @binding(1) var particleTexture: texture_2d<f32>;
@group(0) @binding(2) var particleSampler: sampler;
@group(0) @binding(3) var paletteTexture: texture_1d<f32>;

const QUAD_VERTICES = array<vec2f, 6>(
    vec2f(-1.0, -1.0),
    vec2f( 1.0, -1.0),
    vec2f(-1.0,  1.0),
    vec2f(-1.0,  1.0),
    vec2f( 1.0, -1.0),
    vec2f( 1.0,  1.0),
);

@vertex
fn vertexMain(in: VertexIn) -> VertexOut {
    let vertex = QUAD_VERTICES[in.vertexIndex];
    let direction = normalize(camera.position - in.position);
    let right = normalize(cross(vec3f(0.0, 1.0, 0.0), direction));
    let up = cross(direction, right);
    let sine = sin(in.rotation);
    let cosine = cos(in.rotation);
    let rotated = vec2f(
        vertex.x * cosine - vertex.y * sine,
        vertex.x * sine + vertex.y * cosine
    ) * in.size;
    let position = in.position + right * rotated.x + up * rotated.y;
    let fade = clamp(1.0 - in.life / max(in.maxLife, 0.001), 0.0, 1.0);
    return VertexOut(
        camera.viewProjection * vec4f(position, 1.0),
        vertex * 0.5 + vec2f(0.5),
        fade
    );
}

@fragment
fn fragmentMain(in: VertexOut) -> @location(0) vec4f {
    let mask = textureSample(particleTexture, particleSampler, in.texcoord).r;
    let alpha = mask * in.fade;
    let color = textureSample(paletteTexture, particleSampler, alpha);
    return vec4f(color.rgb, alpha);
}
