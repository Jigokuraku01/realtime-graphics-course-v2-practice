[← Gallery](../../README.en.md) · [Rust setup](../README.en.md) · [Assignment (RU) ↗](https://github.com/lisyarus/realtime-graphics-course-v2-slides/blob/main/pdf/practice08.pdf) · [Русский](README.md)

# 08 · Shadows on a Buddha statue

As the light circles the statue, watch the shadow on the ground. Then look for smaller shadows in the folds of the robe. The bottom-left corner shows the depth map from the light’s point of view.

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="../../docs/gallery/practice08.png">
    <img src="../../docs/gallery/motion/practice08.gif" alt="The camera orbits the statue as its shadow sweeps across the ground and the depth map changes in the corner">
  </picture>
</p>

## Run from `rust/`

```sh
cargo run -p practice08
```

Use `←` and `→` to orbit the statue. Press `↓` to move closer or `↑` to move back. Up close, follow the edge of the shadow across the folds of the robe.

| Shadow to one side | Shadow behind the statue |
| :---: | :---: |
| ![A Buddha statue casting shadows on itself, with a grayscale depth map in the corner](../../docs/gallery/practice08.png) | ![The statue with only a short stretch of shadow visible and an updated depth map](../../docs/gallery/practice08-shadow.png) |

*As the shadow moves behind the statue, the statue’s silhouette also changes on the depth map.*

## How it works

- The first pass builds a 1024 × 1024 [depth map](shadow_shader.wgsl). Each texel stores the depth of the surface closest to the light.
- In the second pass, [`shadowVisibility`](shader.wgsl) compares each fragment’s depth with the value in the map. A small depth bias reduces false shadows, and linear filtering smooths the edges.
- The [inset](debug_depth_texture_shader.wgsl) shows depth in shades of gray. Darker areas are closer to the light in shadow map coordinates.

[← 07 · Lighting and roughness](../practice07/README.en.md) · [09 · Soft shadows on a teapot →](../practice09/README.en.md)
