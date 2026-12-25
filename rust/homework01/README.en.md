[← Gallery](../../README.en.md) · [Rust setup](../README.en.md) · [Assignment (RU) ↗](https://github.com/lisyarus/realtime-graphics-course-v2-slides/blob/main/pdf/homework01.pdf) · [Русский](README.md)

# Homework 01 · Procedural planetary system

Each run generates four to eight planets around the Sun, with different orbits, moons and surface patterns. Two or three of the planets cast shadows on their own tilted rings.

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="../../docs/gallery/homework01.png">
    <img src="../../docs/gallery/motion/homework01.gif" alt="A ringed planet passes in front of the Sun against a backdrop of stars">
  </picture>
</p>

## Run from `rust/`

```sh
cargo run -p homework01
```

The window captures the cursor at startup. **Press the spacebar and fly toward a ringed planet.** With the orbits paused, circle the planet and look for the edge of its shadow on the sunlit side of the rings.

| Action | Controls |
| --- | --- |
| Look around | Move the mouse |
| Fly forward or backward | `W` / `S` |
| Move left or right | `A` / `D` |
| Pause or resume the animation | `Space` |
| Release or recapture the cursor | `Esc` / left-click |

Switching to another window clears the pressed keys and releases the cursor. When you return, left-click the scene to recapture it.

| Planetary system | Rings against the Sun |
| :---: | :---: |
| ![The Sun, its halo and the planets against a starry sky](../../docs/gallery/homework01.png) | ![A ringed planet silhouetted against the solar disk](../../docs/gallery/homework01-rings.png) |

*On the right, the planet passes directly in front of the Sun. You can see the Sun’s surface through the gaps between the rings.*

## How it works

- **Generation.** The [system generator](src/system_generator.rs) sets the sizes of the bodies, their orbital inclinations and their spin rates. Each planet has zero to three moons. Given the same `seed`, `generate_system` reproduces the same orbits and surface patterns. The program picks a random seed at startup. The scale and speeds make the motion easy to follow.
- **Orbits.** The [planetary system](src/solar_system.rs) computes each moon’s position relative to its moving planet. Each body’s model matrix combines translation, axial tilt, rotation and scale.
- **Surfaces.** The bodies share a single [indexed icosphere](src/mesh.rs), but each has its own color buffer. The [surface patterns](src/colors.rs) combine bands with fine ripples. The CPU updates the Sun’s vertex colors every frame. The [body shader](src/body.wgsl) lights the planets from the center of the scene and preserves the Sun’s own color.
- **Rings and halo.** The [ring shader](src/ring.wgsl) casts a ray toward the Sun. Where the ray intersects the planet’s sphere, the ring falls into shadow. In the same file, `fs_glow` creates the Sun’s translucent halo.
- **Star field.** The [star generator](src/starfield.rs) uses `rand::rng()` to distribute 10,000 points over a unit sphere. The [shader](src/stars.wgsl) uses only the camera’s rotation, so the stars stay in place as you fly forward. A single draw call renders all the stars before the planets, with depth testing disabled.

The [entry point](src/main.rs) sets the window size. The shared [wgpu_app](../wgpu_app/src/lib.rs) module creates the window, device, queue and rendering surface. The [renderer](src/renderer.rs) handles input and coordinates the render passes for each frame. Resizing the window updates the [camera projection](src/camera.rs) and depth buffer.

---

[Homework 02 · Light and shadows in Sponza →](../homework02/README.en.md)
