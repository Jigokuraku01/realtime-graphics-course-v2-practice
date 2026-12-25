[← Gallery](../../README.en.md) · [Rust setup](../README.en.md) · [Assignment (RU) ↗](https://github.com/lisyarus/realtime-graphics-course-v2-slides/blob/main/pdf/practice07.pdf) · [Русский](README.md)

# 07 · Lighting and roughness

As the camera moves past nine copies of Suzanne, a white cross marks the position of the point light. Watch the highlight on each model’s forehead. Surface roughness increases from top to bottom, and specular reflections grow stronger from left to right.

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="../../docs/gallery/practice07.png">
    <img src="../../docs/gallery/motion/practice07.gif" alt="Highlights follow the point light as the camera moves past nine models">
  </picture>
</p>

## Run from `rust/`

```sh
cargo run -p practice07
```

Press `Space` to turn off the moving point light and compare the highlights under the directional light alone. Press it again to turn the point light back on. Use `←` and `→` to orbit the camera around the scene, `↑` to move farther away, and `↓` to move closer.

| Both lights | Directional light only |
| :---: | :---: |
| ![Nine turquoise Suzanne heads in a three-by-three grid with different highlights](../../docs/gallery/practice07.png) | ![Nine models under a single directional light](../../docs/gallery/practice07-directional.png) |

*The point light is off in the image on the right. The white cross still marks its position, but the bright highlights on the foreheads are gone.*

## How it works

- Two nested loops in the [scene code](src/main.rs) pair three roughness values with three specular reflection coefficients. All nine models share the same surface color.
- The [fragment shader](shader.wgsl) uses the Blinn–Phong model to compute highlights. Smooth surfaces produce narrow highlights, while rougher surfaces spread them out. The intensity of the point light falls off with distance.
- The [marker shader](light_shader.wgsl) draws three white line segments that intersect at the position of the point light. The marker keeps moving even when the light is off.

[← 06 · Four views of a dragon](../practice06/README.en.md) · [08 · Shadows on a Buddha statue →](../practice08/README.en.md)
