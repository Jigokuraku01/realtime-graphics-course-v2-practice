[← Gallery](../../README.en.md) · [Rust setup](../README.en.md) · [Assignment (RU) ↗](https://github.com/lisyarus/realtime-graphics-course-v2-slides/blob/main/pdf/practice11.pdf) · [Русский](README.md)

# 11 · Fountain of sparks

Sparks rise, spin, and gradually fade. Where particles overlap, their light adds up to form the bright core of the fountain.

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="../../docs/gallery/practice11.png">
    <img src="../../docs/gallery/motion/practice11.gif" alt="Fresh sparks rise from the fountain, turn red, and fade away">
  </picture>
</p>

## Run from `rust/`

```sh
cargo run -p practice11
```

Wait for the fountain to fill out, then press `Space`. You can still orbit the particles with `←` and `→` while the simulation is paused. Press `↓` to move closer or `↑` to move back.

| 256 particles | The first 74 particles |
| :---: | :---: |
| ![Yellow and red sparks scattered against a black background](../../docs/gallery/practice11.png) | ![The first sparks rising from the base of the fountain](../../docs/gallery/practice11-startup.png) |

*At frame 74, 74 particles are active. The fountain is still growing taller.*

## How it works

- The [compute shader](simulate.wgsl) updates each spark’s velocity, position, size, and age. When a spark expires, a new particle takes its place in the buffer.
- The [Rust program](src/main.rs) activates one particle per frame until it reaches 256. It uses the same buffer for simulation and rendering.
- The [particle shader](shader.wgsl) turns each quad to face the camera. It computes opacity from the particle mask and the spark’s age, then uses that value to look up a color in a one-dimensional palette.

[← 10 · Surface detail and reflections](../practice10/README.en.md) · [12 · Volumetric cloud →](../practice12/README.en.md)
