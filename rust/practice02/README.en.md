[← Gallery](../../README.en.md) · [Rust setup](../README.en.md) · [Assignment (RU) ↗](https://github.com/lisyarus/realtime-graphics-course-v2-slides/blob/main/pdf/practice02.pdf) · [Русский](README.md)

# 02 · Orbiting hexagon

A colorful hexagon spins on its axis as its center traces a circle. The gradients from red to turquoise and yellow make both motions easy to follow.

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="../../docs/gallery/practice02.png">
    <img src="../../docs/gallery/motion/practice02.gif" alt="A multicolored hexagon spins as it travels in a circle">
  </picture>
</p>

## Run from `rust/`

```sh
cargo run -p practice02
```

Use the arrow keys to move the center of the orbit. Hold `Space` with an arrow key to move it twice as fast.

| Top of the orbit | Bottom of the orbit |
| :---: | :---: |
| ![A hexagon with smooth color gradients on a dark blue background](../../docs/gallery/practice02.png) | ![The hexagon at the lower left with its red edge at the top](../../docs/gallery/practice02-orbit.png) |

*The hexagon has moved down and to the left. Its red edge has rotated from the bottom to the top.*

## How it works

- The [shader](shader.wgsl) defines six triangles that meet at the center. Each of the 18 vertices has a color, and the GPU interpolates the colors across each triangle.
- The [`redraw` function](src/main.rs) combines rotation, scaling, and translation in a single matrix. The sine and cosine of elapsed time determine the path of the center.
- The [vertex shader](shader.wgsl) receives two matrices through `var<immediate>`. The second corrects for the window’s aspect ratio so the orbit stays circular when you resize the window.

[← 01 · Checkerboard triangle](../practice01/README.en.md) · [03 · Bézier curve →](../practice03/README.en.md)
