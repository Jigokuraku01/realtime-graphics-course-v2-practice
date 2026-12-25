[← Gallery](../../README.en.md) · [Rust setup](../README.en.md) · [Assignment (RU) ↗](https://github.com/lisyarus/realtime-graphics-course-v2-slides/blob/main/pdf/practice04.pdf) · [Русский](README.md)

# 04 · Three bunnies, three axes

Three copies of the same OBJ model rotate at the same speed around different axes. Warm and cool lights on opposite sides bring out the contours of each bunny’s face and ears.

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="../../docs/gallery/practice04.png">
    <img src="../../docs/gallery/motion/practice04.gif" alt="Three bunnies rotate simultaneously around the Z, Y, and X axes">
  </picture>
</p>

## Run from `rust/`

```sh
cargo run -p practice04
```

Use the arrow keys to move all three bunnies together. Watch their ears. The bunny on the left spins in the plane of the screen around the Z axis, the middle one turns around the Y axis, and the one on the right tumbles around the X axis.

| Three axes | A quarter turn later |
| :---: | :---: |
| ![Three bunnies at different angles under warm and cool light](../../docs/gallery/practice04.png) | ![The three bunnies after roughly a quarter turn](../../docs/gallery/practice04-rotation.png) |

*After a 90° turn, the left bunny lies on its side, the middle one faces away from you, and you see the right one from above.*

## How it works

- The [OBJ loader](../wgpu_app/src/obj_loader.rs) builds vertex and index arrays from the [bunny model](bunny.obj). All three copies share one pair of buffers.
- I defined the transformation matrices and wrote the multiplication code in [`Mat4`](src/main.rs). Each `draw_indexed` call uses a different model matrix. All three calls share the same view and perspective projection.
- The [shader](shader.wgsl) rotates the normals with the model and computes the lighting. The depth buffer keeps the surface closest to the camera visible.

[← 03 · Bézier curve](../practice03/README.en.md) · [05 · Textures and motion →](../practice05/README.en.md)
