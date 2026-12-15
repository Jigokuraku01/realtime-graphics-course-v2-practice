@group(0) @binding(0)
var source: texture_2d<f32>;

@vertex
fn fullscreen(@builtin(vertex_index) index: u32) -> @builtin(position) vec4f {
    let corners = array(
            vec2f(-1, -1),
            vec2f(1, -1),
            vec2f(1, 1),
            vec2f(-1, -1),
            vec2f(1, 1),
            vec2f(-1, 1),
        );
    return vec4f(corners[index], 0.0, 1.0);
}

@fragment
fn ambient(@builtin(position) pixel: vec4f) -> @location(0) vec4f {
    let albedo = textureLoad(source, vec2i(pixel.xy), 0).rgb;
    return vec4f(albedo * 0.12, 1.0);
}

@fragment
fn tone_mapping(@builtin(position) pixel: vec4f) -> @location(0) vec4f {
    let x = textureLoad(source, vec2i(pixel.xy), 0).rgb;
    let aces = (x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14);
    return vec4f(saturate(aces), 1.0);
}
