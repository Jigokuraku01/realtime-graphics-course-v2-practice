[← Gallery](../../README.en.md) · [Rust setup](../README.en.md) · [Assignment (RU) ↗](https://github.com/lisyarus/realtime-graphics-course-v2-slides/blob/main/pdf/practice15.pdf) · [Русский](README.md)

# 15 · Outlined text with MSDF

As you type `CG in Rust with wgpu`, the letters shrink to fit the window. Delete everything after `CG` and the letters grow again. The white outline stands out at the sharp corners of `MWAV`.

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="../../docs/gallery/practice15.png">
    <img src="../../docs/gallery/motion/practice15.gif" alt="The text grows from CG to CG in Rust with wgpu and shrinks back to CG as the letters resize to fit">
  </picture>
</p>

## Run from `rust/`

```sh
cargo run -p practice15
```

Use `Backspace` to erase the greeting. Type `CG`, add ` in Rust with wgpu`, then delete a few words. Next, try `MWAV` and change the width of the window. The [font](font/font-msdf.json) supports all 95 printable ASCII characters, including the space character.

| Hello, world! | MWAV |
| :---: | :---: |
| ![Hello, world! with a white outline on a pale lavender background](../../docs/gallery/practice15.png) | ![Large letters spelling MWAV with a white outline around the sharp corners](../../docs/gallery/practice15-corners.png) |

*Notice the sharp corners of the W and V. Inside the A, the white outline traces a small triangle.*

## How it works

- [`update_text`](src/main.rs) builds two triangles for each visible glyph and selects its region in the [font atlas](font/font.png). The geometry updates only when the text changes.
- The [transformation matrix](src/main.rs) centers the line in the window and scales it up to five times its original size, keeping the entire line in view.
- The [fragment shader](shader.wgsl) recovers the signed distance to the glyph edge from the median of the RGB channels. Screen-space derivatives determine the width of the antialiasing transition, and a shift in the distance threshold creates the white outline.

[← 14 · 1,024 bunnies and six levels of detail](../practice14/README.en.md)
