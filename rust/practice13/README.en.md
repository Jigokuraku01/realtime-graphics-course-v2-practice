[← Gallery](../../README.en.md) · [Rust setup](../README.en.md) · [Assignment (RU) ↗](https://github.com/lisyarus/realtime-graphics-course-v2-slides/blob/main/pdf/practice13.pdf) · [Русский](README.md)

# 13 · Skeletal animation

In this nine-second clip, the character switches from hip-hop to rumba, then to flair and back to hip-hop. Each transition takes half a second.

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="../../docs/gallery/practice13.png">
    <img src="../../docs/gallery/motion/practice13.gif" alt="The character switches from hip-hop to rumba, then to flair and back to hip-hop">
  </picture>
</p>

## Run from `rust/`

```sh
cargo run -p practice13
```

Press `1` for hip-hop, `2` for rumba, or `3` for flair. Try pressing `2` and then `3` in quick succession to interrupt the first transition. The character continues moving from the current pose. Press `Space` to pause the animation.

Use `A` and `D` to orbit the character and `W` and `S` to tilt the camera. Press `↑` to move closer or `↓` to move back.

| Hip-hop | Flair |
| :---: | :---: |
| ![The vampire from the glTF model striking a hip-hop pose](../../docs/gallery/practice13.png) | ![The character balances on one hand and lifts a leg overhead](../../docs/gallery/practice13-flair.png) |

*During the flair, the character balances on one hand. The hand stays close to the floor as the legs sweep in a circle.*

## How it works

- The [glTF model](vampire/vampire.gltf) contains a skeleton and three sets of keyframes. Each dance has its own loop duration.
- [`bone_pose`](src/main.rs) blends poses over half a second. It interpolates positions and scales linearly and uses spherical linear interpolation (`slerp`) for rotations.
- [`update_bones`](src/main.rs) accounts for the bone hierarchy and inverse bind matrices. The [vertex shader](shader.wgsl) blends four bone matrices using the weights assigned to each vertex.

[← 12 · Volumetric cloud](../practice12/README.en.md) · [14 · 1,024 bunnies and six levels of detail →](../practice14/README.en.md)
