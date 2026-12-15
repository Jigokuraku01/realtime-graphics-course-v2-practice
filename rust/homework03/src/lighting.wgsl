struct Camera {
    view_projection: mat4x4f,
    inverse_view_projection: mat4x4f,
    position: vec3f,
}

@group(0) @binding(0)
var<uniform> camera: Camera;

@group(1) @binding(0)
var albedo_buffer: texture_2d<f32>;
@group(1) @binding(1)
var normal_buffer: texture_2d<f32>;
@group(1) @binding(2)
var material_buffer: texture_2d<f32>;
@group(1) @binding(3)
var depth_buffer: texture_depth_2d;

struct VertexIn {
    @location(0) vertex: vec3f,
    @location(1) position_radius: vec4f,
    @location(2) color: vec3f,
}

struct Light {
    @builtin(position) position: vec4f,
    @interpolate(flat)
    @location(0) position_radius: vec4f,
    @interpolate(flat)
    @location(1) color: vec3f,
}

@vertex
fn volume_vertex(in: VertexIn) -> Light {
    let world = in.position_radius.xyz + in.vertex * in.position_radius.w;
    return Light(camera.view_projection * vec4f(world, 1.0), in.position_radius, in.color);
}

@fragment
fn point_light(in: Light) -> @location(0) vec4f {
    let pixel = vec2i(in.position.xy);
    let uv = in.position.xy / vec2f(textureDimensions(depth_buffer));
    let depth = textureLoad(depth_buffer, pixel, 0);
    let ndc = vec4f(2.0 * uv.x - 1.0, 1.0 - 2.0 * uv.y, depth, 1.0);
    let world = camera.inverse_view_projection * ndc;
    let position = world.xyz / world.w;

    let to_light = in.position_radius.xyz - position;
    let radius = in.position_radius.w;
    let d2 = dot(to_light, to_light);
    let ratio2 = d2 / (radius * radius);
    let attenuation = max(0.0, 1.0 - ratio2 * ratio2) / (1.0 + d2);

    let albedo = textureLoad(albedo_buffer, pixel, 0).rgb;
    let normal = normalize(textureLoad(normal_buffer, pixel, 0).xyz * 2.0 - 1.0);
    let material = textureLoad(material_buffer, pixel, 0).rg;
    let metallic = material.r;
    let roughness = max(material.g, 0.05);

    let light_dir = to_light * inverseSqrt(max(d2, 1e-8));
    let view_dir = normalize(camera.position - position);
    let diffuse = max(dot(normal, light_dir), 0.0);

    let direction_sum = light_dir + view_dir;
    let halfway = direction_sum / max(length(direction_sum), 1e-4);
    let power = 1.0 / (roughness * roughness) - 1.0;
    let specular = metallic * (power + 2.0) / (2.0 * 3.14159265)
        * pow(max(dot(normal, halfway), 1e-6), power);

    let color = in.color * attenuation * diffuse * (albedo + specular);
    return vec4f(color, 0.0);
}

struct Marker {
    @builtin(position) position: vec4f,
    @location(0) color: vec3f,
}

@vertex
fn marker_vertex(in: VertexIn) -> Marker {
    let world = in.position_radius.xyz + in.vertex * 0.04;
    return Marker(camera.view_projection * vec4f(world, 1.0), in.color);
}

@fragment
fn marker(in: Marker) -> @location(0) vec4f {
    return vec4f(in.color, 1.0);
}
