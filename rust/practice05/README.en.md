[← Gallery](../../README.en.md) · [Rust setup](../README.en.md) · [Assignment (RU) ↗](https://github.com/lisyarus/realtime-graphics-course-v2-slides/blob/main/pdf/practice05.pdf) · [Русский](README.md)

# 05 · Textures and motion

The cow steps in place and bobs its head. As the camera pulls back, patches of red, green, and blue show where the GPU switches between texture mip levels.

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="../../docs/gallery/practice05.png">
    <img src="../../docs/gallery/motion/practice05.gif" alt="The cow steps in place and turns as the camera pulls back">
  </picture>
</p>

## Run from `rust/`

```sh
cargo run -p practice05
```

Use `←` and `→` to rotate the model. Hold `↑` to pull the camera back and watch the colors change, then hold `↓` to see the original texture up close.

| Close-up | From a distance |
| :---: | :---: |
| ![A textured cow with colored patches marking different mip levels](../../docs/gallery/practice05.png) | ![Side view of the cow with red stripes](../../docs/gallery/practice05-mipmaps.png) |

*From a distance, the red mip level covers large patches of the cow’s back and sides.*

## How it works

- The [texture loader](src/main.rs) puts the [cow texture](cow.png) at mip level zero. It fills the next three levels with solid red, green, and blue, respectively.
- The [bind group](src/main.rs) contains the matrix buffer, the texture, and the sampler. The sampler picks the nearest mip level, making the color changes easy to spot.
- The [vertex shader](shader.wgsl) lifts the legs in turn and moves them back and forth. The fragment shader multiplies the texture color by the combined lighting from two directional lights and ambient light.

[← 04 · Three bunnies, three axes](../practice04/README.en.md) · [06 · Four views of a dragon →](../practice06/README.en.md)
