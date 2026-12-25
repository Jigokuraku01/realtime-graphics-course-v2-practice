[← Gallery](../../README.en.md) · [Rust setup](../README.en.md) · [Assignment (RU) ↗](https://github.com/lisyarus/realtime-graphics-course-v2-slides/blob/main/pdf/practice10.pdf) · [Русский](README.md)

# 10 · Surface detail and reflections

The metallic parts of the sphere reflect the same panorama you see behind it. Small bumps change the direction of the reflections, yet the sphere’s silhouette stays smooth.

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="../../docs/gallery/practice10.jpg">
    <img width="624" src="../../docs/gallery/motion/practice10.gif" alt="The camera moves in and orbits a bumpy sphere whose metallic surface reflects the panorama">
  </picture>
</p>

## Run from `rust/`

```sh
cargo run -p practice10
```

Use `←` and `→` to orbit the sphere. Watch the reflection slide across its surface. Press `↓` to move closer or `↑` to move back.

| Full view | Surface detail up close |
| :---: | :---: |
| ![A textured sphere reflecting the surrounding panorama](../../docs/gallery/practice10.jpg) | ![A close-up of the bumpy surface reflecting the sky and trees](../../docs/gallery/practice10-closeup.jpg) |

*Adjacent patches of the sphere reflect different parts of the sky and trees. The outline stays perfectly round.*

## How it works

- [`generate_sphere`](src/main.rs) builds a mesh with texture coordinates, normals, and tangents.
- The [sphere shader](shader.wgsl) samples the [normal map](textures/normal.jpg) and transforms each normal from tangent space to world space. The [metalness map](textures/metalness.jpg) controls the strength of the reflection at each point.
- The [background shader](environment_shader.wgsl) reconstructs the view direction using the inverse camera matrix and samples the [panorama](textures/environment_map.jpg) in that direction.

[← 09 · Soft shadows on a teapot](../practice09/README.en.md) · [11 · Fountain of sparks →](../practice11/README.en.md)
