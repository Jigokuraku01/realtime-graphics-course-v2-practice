[← Gallery](../../README.en.md) · [Rust setup](../README.en.md) · [Assignment (RU) ↗](https://github.com/lisyarus/realtime-graphics-course-v2-slides/blob/main/pdf/practice09.pdf) · [Русский](README.md)

# 09 · Soft shadows on a teapot

Watch how the shadow of the Utah teapot’s handle changes as the light moves around it. Variance Shadow Mapping softens the edges of the shadow while keeping the teapot’s silhouette sharp.

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="../../docs/gallery/practice09.png">
    <img src="../../docs/gallery/motion/practice09.gif" alt="The soft shadow changes shape as the light circles the teapot">
  </picture>
</p>

## Run from `rust/`

```sh
cargo run -p practice09
```

Press `Space` to stop the light. Use `←` and `→` to orbit the teapot and compare the stationary map in the corner with the shadows on the model. Press `↓` to move closer or `↑` to move back.

| Handle shadow | Spout shadow |
| :---: | :---: |
| ![The lit teapot with a color map of depth moments in the bottom-left corner](../../docs/gallery/practice09.png) | ![The teapot’s spout casts a shadow on a light-colored plane](../../docs/gallery/practice09-spout.png) |

*On the right, the shadow of the spout extends beyond the rounded shadow of the body.*

## How it works

- The [light’s projection](src/main.rs) fits the teapot’s bounds. As the light rotates, the program recalculates the projection from the eight corners of the bounding box.
- The [shadow shader](shadow_shader.wgsl) stores depth and its square, with a correction for surface slope. The [color inset](debug_depth_texture_shader.wgsl) shows both channels.
- [`sampleShadowMoments`](shader.wgsl) averages both channels over a 5 × 5 neighborhood using Gaussian weights. The shader uses the mean and variance to estimate how much of the light is visible and reduces light bleeding in shadowed areas.

[← 08 · Shadows on a Buddha statue](../practice08/README.en.md) · [10 · Surface detail and reflections →](../practice10/README.en.md)
