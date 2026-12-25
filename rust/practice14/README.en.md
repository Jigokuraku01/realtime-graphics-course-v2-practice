[← Gallery](../../README.en.md) · [Rust setup](../README.en.md) · [Assignment (RU) ↗](https://github.com/lisyarus/realtime-graphics-course-v2-slides/blob/main/pdf/practice14.pdf) · [Русский](README.md)

# 14 · 1,024 bunnies and six levels of detail

Identical bunnies stand in a 32 × 32 grid. As the camera moves between the rows, the program culls objects outside the view and switches to simpler meshes for distant bunnies.

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="../../docs/gallery/practice14.jpg">
    <img width="624" src="../../docs/gallery/motion/practice14.gif" alt="The camera flies over rows of bunnies, dips down to the front row, and climbs again">
  </picture>
</p>

## Run from `rust/`

```sh
cargo run -p practice14
```

Use `W` and `S` to move forward and back, and `A` and `D` to move sideways. Use `←` and `→` to turn the camera and `↑` and `↓` to change its height.

Move past the edge of the grid and turn around. Watch the terminal for changes in GPU render time, the number of visible bunnies, and the number at each level of detail (LOD).

| Looking down the rows | Front row |
| :---: | :---: |
| ![Rows of bunnies with progressively less detail stretching into the distance](../../docs/gallery/practice14.jpg) | ![A close-up of the front row with more bunnies visible through the gaps](../../docs/gallery/practice14-front-row.jpg) |

*You can pick out individual ears and paws in the front row. Through the gaps, you can see the simpler silhouettes of distant bunnies.*

## How it works

- [`update_instances`](src/main.rs) tests each bunny’s bounding sphere against the six planes of the view frustum. The distance to the camera determines which of the [six versions of the model](bunny/bunny.gltf) to use.
- The [vertex shader](shader.wgsl) receives each instance’s position as a separate attribute. The renderer makes one `draw_indexed` call for each level of detail with visible bunnies.
- [`QueryPool`](src/main.rs) records GPU timestamps before and after the render pass. The program reads the results asynchronously and prints them alongside the counters for the same frame.

[← 13 · Skeletal animation](../practice13/README.en.md) · [15 · Outlined text with MSDF →](../practice15/README.en.md)
