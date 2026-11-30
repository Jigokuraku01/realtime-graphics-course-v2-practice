struct Particle {
    position: vec3f,
    size: f32,
    velocity: vec3f,
    rotation: f32,
    life: f32,
    maxLife: f32,
    seed: u32,
    padding: u32,
}

struct Simulation {
    dt: f32,
    activeCount: u32,
    frameIndex: u32,
    padding: u32,
}

@group(0) @binding(0) var<storage, read_write> particles: array<Particle>;
@group(0) @binding(1) var<uniform> simulation: Simulation;

fn random(state: ptr<function, u32>) -> f32 {
    var value = *state;
    value = value ^ (value << 13u);
    value = value ^ (value >> 17u);
    value = value ^ (value << 5u);
    *state = value;
    return f32(value) / 4294967295.0;
}

@compute @workgroup_size(64)
fn computeMain(@builtin(global_invocation_id) id: vec3u) {
    if (id.x >= simulation.activeCount || id.x >= arrayLength(&particles)) {
        return;
    }

    var particle = particles[id.x];
    if (particle.maxLife < 0.0 || particle.life >= particle.maxLife) {
        var state = particle.seed ^ (simulation.frameIndex * 747796405u) ^ ((id.x + 1u) * 2891336453u);
        particle.position = vec3f(
            (random(&state) - 0.5) * 1.1,
            -0.8 + random(&state) * 0.15,
            (random(&state) - 0.5) * 1.1
        );
        particle.size = 0.04 + random(&state) * 0.07;
        particle.velocity = vec3f(
            (random(&state) - 0.5) * 0.5,
            0.9 + random(&state) * 0.9,
            (random(&state) - 0.5) * 0.5
        );
        particle.rotation = random(&state) * 6.2831853;
        particle.life = 0.0;
        particle.maxLife = 1.0 + random(&state) * 1.4;
        particle.seed = state;
    }

    particle.position += particle.velocity * simulation.dt;
    particle.velocity.y -= 0.45 * simulation.dt;
    particle.rotation += (f32(particle.seed & 1u) * 2.0 - 1.0) * simulation.dt;
    particle.size = max(particle.size - 0.018 * simulation.dt, 0.01);
    particle.life += simulation.dt;
    particles[id.x] = particle;
}
