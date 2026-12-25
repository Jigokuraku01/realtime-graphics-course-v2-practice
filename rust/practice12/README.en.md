[← Gallery](../../README.en.md) · [Rust setup](../README.en.md) · [Assignment (RU) ↗](https://github.com/lisyarus/realtime-graphics-course-v2-slides/blob/main/pdf/practice12.pdf) · [Русский](README.md)

# 12 · Volumetric cloud

As the light moves, it shines through the thin edges of the cloud while denser regions cast shadows on one another. The renderer traces rays through a 3D density field to determine the cloud’s shape and color.

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="../../docs/gallery/practice12.png">
    <img src="../../docs/gallery/motion/practice12.gif" alt="The camera orbits the cloud as light passes through its edges">
  </picture>
</p>

## Run from `rust/`

```sh
cargo run -p practice12
```

Press `Space` to stop the light and examine the cloud from different angles. Use `A` and `D` to orbit the cloud and `W` and `S` to tilt the camera. Press `↑` to move closer or `↓` to move back.

| Full view | Shadow inside the cloud |
| :---: | :---: |
| ![A cloud with bright edges and deep, colorful shadows against the sky](../../docs/gallery/practice12.png) | ![A deep blue shadow inside the cloud with light shining through the edges](../../docs/gallery/practice12-shadow.png) |

*Up close, you can see where the dense blue core gives way to thin edges that let light through.*

## How it works

- The [Rust loader](src/main.rs) uploads the density field from `disney_cloud.data` to a 126 × 86 × 154 3D texture.
- The [fragment shader](shader.wgsl) takes 64 steps along each camera ray. At every sample with nonzero density, it takes another 16 steps toward the light to estimate how much light reaches that point.
- [Blue noise](blue_noise.png) shifts the sample positions along each camera ray. Neighboring pixels sample different depths, making banding less visible in the cloud.

[← 11 · Fountain of sparks](../practice11/README.en.md) · [13 · Skeletal animation →](../practice13/README.en.md)
