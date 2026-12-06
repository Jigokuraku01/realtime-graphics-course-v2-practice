struct CameraUniforms {
    viewProjection: mat4x4f,
    position: vec3f,
}

struct VolumeUniforms {
    bboxMin: vec3f,
    bboxMax: vec3f,
    lightDirection: vec3f,
    lightIntensity: vec3f,
}

struct VertexIn {
    @location(0) position: vec3f,
}

struct VertexOut {
    @builtin(position) clipPosition: vec4f,
    @location(0) position: vec3f,
}

@group(0) @binding(0) var<uniform> camera: CameraUniforms;
@group(0) @binding(1) var<uniform> volume: VolumeUniforms;
@group(0) @binding(2) var cloudTexture: texture_3d<f32>;
@group(0) @binding(3) var cloudSampler: sampler;
@group(0) @binding(4) var blueNoise: texture_2d<f32>;

@vertex
fn vertexMain(in: VertexIn) -> VertexOut {
    let position = volume.bboxMin + in.position * (volume.bboxMax - volume.bboxMin);
    return VertexOut(
        camera.viewProjection * vec4f(position, 1.0),
        position
    );
}

fn min3(value: vec3f) -> f32 {
    return min(value.x, min(value.y, value.z));
}

fn max3(value: vec3f) -> f32 {
    return max(value.x, max(value.y, value.z));
}

fn intersectBBox(origin: vec3f, direction: vec3f) -> vec2f {
    let t0 = (volume.bboxMin - origin) / direction;
    let t1 = (volume.bboxMax - origin) / direction;

    let tmin = min(t0, t1);
    let tmax = max(t0, t1);

    return vec2f(max3(tmin), min3(tmax));
}

const PI = 3.141592653589793;
const VIEW_STEPS = 64u;
const LIGHT_STEPS = 16u;

fn density(position: vec3f) -> f32 {
    let texcoord = (position - volume.bboxMin) / (volume.bboxMax - volume.bboxMin);
    return textureSampleLevel(cloudTexture, cloudSampler, texcoord, 0.0).r;
}

@fragment
fn fragmentMain(in: VertexOut) -> @location(0) vec4f {
    let skyColor = vec3f(0.6, 0.8, 1.0);
    let direction = normalize(in.position - camera.position);
    let intersection = intersectBBox(camera.position, direction);
    let tmin = max(intersection.x, 0.0);
    let tmax = intersection.y;
    if (tmax <= tmin) {
        return vec4f(skyColor, 1.0);
    }

    let absorption = vec3f(0.0);
    let scattering = vec3f(20.0, 5.0, 2.0);
    let extinction = absorption + scattering;
    let dt = (tmax - tmin) / f32(VIEW_STEPS);
    let pixel = vec2i(in.clipPosition.xy) % vec2i(256, 256);
    let noise = textureLoad(blueNoise, pixel, 0).r;
    var opticalDepth = vec3f(0.0);
    var scatteredLight = vec3f(0.0);

    for (var i = 0u; i < VIEW_STEPS; i++) {
        let t = tmin + (f32(i) + noise) * dt;
        let position = camera.position + t * direction;
        let currentDensity = density(position);
        opticalDepth += extinction * currentDensity * dt;

        if (currentDensity == 0.0) {
            continue;
        }

        let lightIntersection = intersectBBox(position, volume.lightDirection);
        let lightTmin = max(lightIntersection.x, 0.0);
        let lightDt = (lightIntersection.y - lightTmin) / f32(LIGHT_STEPS);
        var lightOpticalDepth = vec3f(0.0);
        for (var j = 0u; j < LIGHT_STEPS; j++) {
            let lightT = lightTmin + (f32(j) + 0.5) * lightDt;
            let lightPosition = position + lightT * volume.lightDirection;
            lightOpticalDepth += extinction * density(lightPosition) * lightDt;
        }

        scatteredLight += volume.lightIntensity * exp(-opticalDepth)
            * exp(-lightOpticalDepth) * currentDensity * scattering * dt / (4.0 * PI);
    }

    let opacity = 1.0 - exp(-opticalDepth);
    return vec4f(mix(skyColor, scatteredLight, opacity), 1.0);
}
