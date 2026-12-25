[← Gallery](../../README.en.md) · [Rust setup](../README.en.md) · [Assignment (RU) ↗](https://github.com/lisyarus/realtime-graphics-course-v2-slides/blob/main/pdf/homework03.pdf) · [Русский](README.md)

# Homework 03 · 100 lights and a mirrored bunny

The camera circles the bunny a full 360°, rising as it approaches the archway. Watch the bunny’s back as the reflection of the staircase gives way to patterned wallpaper and colored lights. All 100 lights stay in place.

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="../../docs/gallery/homework03.jpg">
    <img width="624" src="../../docs/gallery/motion/homework03.gif" alt="The camera circles a mirrored bunny that reflects the lights, staircase and archway">
  </picture>
</p>

## Run from `rust/`

```sh
cargo run -p homework03
```

The repository includes both glTF models and their textures. The [camera](src/camera.rs) starts at the position specified in the scene. The lights appear in the same places on every run.

**Try the same camera move.** Use `W` to approach the bunny. Hold `A` and slowly move the mouse to the right to keep the bunny centered. At the archway, press `E` to rise, then look down. See if you can spot the reflection of a light that’s now outside the frame.

| Action | Controls |
| --- | --- |
| Capture the cursor and look around | Left-click, then move the mouse |
| Fly forward / backward and left / right | `W` / `S` and `A` / `D` |
| Move down / up | `Q` / `E` |
| Move at triple speed | Hold `Shift` |
| Release the cursor | Press `Esc`, right-click or switch windows |

| Close-up | From the entrance | From the stairs |
| :---: | :---: | :---: |
| ![Colored lights on the wooden staircase and their reflections on the mirrored bunny](../../docs/gallery/homework03.jpg) | ![The staircase beyond the archway with the bunny in the foreground](../../docs/gallery/homework03-staircase.jpg) | ![Overhead view of the bunny and pools of colored light on the floor beyond the archway](../../docs/gallery/homework03-reverse.jpg) |

## How it works

1. **Geometry.** The [glTF loader](src/scene.rs) reads the scene, materials and textures. The [geometry pass](src/geometry.wgsl) writes albedo, normals, metalness and roughness to the G-buffer. A separate buffer stores depth.
2. **Lighting.** A sphere bounds the region where the renderer evaluates each of the [100 lights](src/lights.rs). The [lighting shader](src/lighting.wgsl) reconstructs the world position from depth and computes specular highlights using the Blinn–Phong model. An `Rgba16Float` HDR buffer accumulates the contributions of all the lights and the ambient term. Small spheres mark the lights themselves.
3. **Reflections.** At startup, the [renderer](src/renderer.rs) captures the room from the center of the bunny in a cubemap with six 256 × 256 faces. The renderer skips the bunny during this pass. As the camera moves, the [reflection shader](src/reflection.wgsl) recalculates the reflected ray’s direction and samples the cubemap in that direction.
4. **Display.** The [full-screen shader](src/fullscreen.wgsl) compresses the brightness range with an approximation of the ACES tone mapping curve. Writing to an sRGB surface completes the color conversion.

## Models

Wig42 created [The Wooden Staircase](assets/staircase/). Both the [smoothed bunny](assets/bunny_smooth/) and the staircase come from the [course materials](https://github.com/lisyarus/realtime-graphics-course-v2-slides/tree/main/scenes).

---

[← Homework 02 · Light and shadows in Sponza](../homework02/README.en.md)
