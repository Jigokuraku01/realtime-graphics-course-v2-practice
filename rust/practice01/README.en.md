[← Gallery](../../README.en.md) · [Rust setup](../README.en.md) · [Assignment (RU) ↗](https://github.com/lisyarus/realtime-graphics-course-v2-slides/blob/main/pdf/practice01.pdf) · [Русский](README.md)

# 01 · Checkerboard triangle

The shader fills a triangle with a black-and-white checkerboard. The color of each square depends only on its position on the screen.

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="../../docs/gallery/practice01.png">
    <img src="../../docs/gallery/motion/practice01.gif" alt="The triangle gets shorter as the window height decreases, but the squares keep their shape">
  </picture>
</p>

## Run from `rust/`

```sh
cargo run -p practice01
```

Drag the bottom edge of the window upward. The triangle gets shorter, but the squares keep their size and shape. The dark band in the animation shows the area outside the window.

| 1280 × 720 window | 1280 × 360 window |
| :---: | :---: |
| ![A black-and-white checkerboard triangle on a green background](../../docs/gallery/practice01.png) | ![The checkerboard triangle in a wide window](../../docs/gallery/practice01-wide.png) |

*The second window is half as tall and just as wide. Each square still measures 30 × 30 pixels.*

## How it works

- The [rendering code](src/main.rs) clears the frame to green and calls `draw(0..3, 0..1)` without a vertex buffer.
- In the [shader](src/shader.wgsl), `vertexMain` uses the vertex index to select one of three positions. The `fragmentMain` function divides the pixel coordinates by 30 to find the row and column. If their indices add up to an even number, the pixel is black. Otherwise, it’s white.

[02 · Orbiting hexagon →](../practice02/README.en.md)
