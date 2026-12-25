[← Gallery](../../README.en.md) · [Rust setup](../README.en.md) · [Assignment (RU) ↗](https://github.com/lisyarus/realtime-graphics-course-v2-slides/blob/main/pdf/practice03.pdf) · [Русский](README.md)

# 03 · Bézier curve

Click to draw a purple polyline. The program uses its vertices as control points for a Bézier curve and draws golden dashes that travel along the curve.

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="../../docs/gallery/practice03.png">
    <img src="../../docs/gallery/motion/practice03.gif" alt="A dashed curve changes shape as control points are added and removed">
  </picture>
</p>

## Run from `rust/`

```sh
cargo run -p practice03
```

The window starts out empty. Left-click three times to place points at the corners of a triangle. The curve passes through the first and last points and bends toward the middle one.

- Left-click to add a point. Right-click to remove the last one.
- Press `←` to decrease the number of line segments or `→` to increase it. With fewer segments, the bends between them become easier to see.

| Six control points | Three control points |
| :---: | :---: |
| ![A purple polyline and a dashed golden Bézier curve share the same endpoints](../../docs/gallery/practice03.png) | ![Three control points and a golden arc below the peak of the polyline](../../docs/gallery/practice03-quadratic.png) |

*Three points define a quadratic Bézier curve. Here, the middle point pulls the arc upward but lies above the curve.*

## How it works

- The [`bezier` function](src/main.rs) implements de Casteljau’s algorithm. For each parameter value, it repeatedly interpolates between adjacent points until a single point on the curve remains.
- The [`redraw` function](src/main.rs) keeps the polyline and the curve in separate vertex buffers. Changing the segment count only requires recalculating the curve.
- The [fragment shader](shader.wgsl) uses the distance along the curve to alternate between dashes and gaps. Shifting the pattern over time makes the dashes move.

[← 02 · Orbiting hexagon](../practice02/README.en.md) · [04 · Three bunnies, three axes →](../practice04/README.en.md)
