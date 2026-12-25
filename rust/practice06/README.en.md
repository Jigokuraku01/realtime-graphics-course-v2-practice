[← Gallery](../../README.en.md) · [Rust setup](../README.en.md) · [Assignment (RU) ↗](https://github.com/lisyarus/realtime-graphics-course-v2-slides/blob/main/pdf/practice06.pdf) · [Русский](README.md)

# 06 · Four views of a dragon

Four cameras point at the same dragon. A shader combines four texture layers into a single frame and processes each view differently.

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="../../docs/gallery/practice06.png">
    <img src="../../docs/gallery/motion/practice06.gif" alt="One unfiltered view and three filtered views of the rotating dragon as the cameras move closer">
  </picture>
</p>

## Run from `rust/`

```sh
cargo run -p practice06
```

Use `←` and `→` to rotate the dragon in all four views at once. Press `↑` to move the camera farther away or `↓` to move closer.

| Row | Left | Right |
|---|---|---|
| Top | Horizontal wave | Gaussian blur |
| Bottom | Unfiltered perspective view | Posterization |

| Initial views | After rotation |
| :---: | :---: |
| ![Four views of the dragon showing a wave, a blur, the original lighting, and posterization](../../docs/gallery/practice06.png) | ![The dragon after rotation, with different effects in the four quadrants](../../docs/gallery/practice06-rotation.png) |

*After the dragon turns, it’s easier to see how the wave in the upper left distorts its neck and legs.*

## How it works

- The [rendering code](src/main.rs) creates four texture layers, each half the width and height of the window. One view uses a perspective projection and the other three use orthographic projections.
- The [model shader](shader_main.wgsl) computes the color from the surface normal and adds highlights. Each render pass writes one view to its own layer.
- The [post-processing shader](shader_texture.wgsl) displays the layers on four rectangles. It shifts the sampling coordinates for the wave, reduces the number of color levels for posterization, and applies Gaussian weights to average colors over a 21 × 21 neighborhood for the blur.

[← 05 · Textures and motion](../practice05/README.en.md) · [07 · Lighting and roughness →](../practice07/README.en.md)
