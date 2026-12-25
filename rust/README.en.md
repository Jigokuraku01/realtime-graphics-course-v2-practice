[← Gallery](../README.en.md) · [Русский](readme.md)

# Running the Rust projects

[Install Rust and Cargo](https://rust-lang.org/tools/install/). If you already have a copy of the repository, open a terminal in `rust/` and skip to [First run](#first-run). Otherwise, clone the repository and enter the Rust workspace.

```sh
git clone https://github.com/Jigokuraku01/realtime-graphics-course-v2-practice.git
cd realtime-graphics-course-v2-practice/rust
```

## First run

```sh
cargo run -p practice01
```

You should see a black-and-white checkerboard triangle on a green background. Resize the window. The triangle changes shape, but the squares stay the same size.

Each project has its own package in the [Cargo workspace](Cargo.toml). Use its directory name after `-p`. The repository includes the models, textures and shaders for each project.

## Homework

| Scene | Command |
| --- | --- |
| [Procedural planetary system](homework01/README.en.md) | `cargo run -p homework01` |
| [Light and shadows in Sponza](homework02/README.en.md) | `cargo run -p homework02` |
| [100 lights and a mirrored bunny](homework03/README.en.md) | `cargo run -p homework03` |

## Labs

| Lab | Command |
| --- | --- |
| [01 · Checkerboard triangle](practice01/README.en.md) | `cargo run -p practice01` |
| [02 · Orbiting hexagon](practice02/README.en.md) | `cargo run -p practice02` |
| [03 · Bézier curve](practice03/README.en.md) | `cargo run -p practice03` |
| [04 · Three bunnies, three axes](practice04/README.en.md) | `cargo run -p practice04` |
| [05 · Textures and motion](practice05/README.en.md) | `cargo run -p practice05` |
| [06 · Four views of a dragon](practice06/README.en.md) | `cargo run -p practice06` |
| [07 · Lighting and roughness](practice07/README.en.md) | `cargo run -p practice07` |
| [08 · Shadows on a Buddha statue](practice08/README.en.md) | `cargo run -p practice08` |
| [09 · Soft shadows on a teapot](practice09/README.en.md) | `cargo run -p practice09` |
| [10 · Surface detail and reflections](practice10/README.en.md) | `cargo run -p practice10` |
| [11 · Fountain of sparks](practice11/README.en.md) | `cargo run -p practice11` |
| [12 · Volumetric cloud](practice12/README.en.md) | `cargo run -p practice12` |
| [13 · Skeletal animation](practice13/README.en.md) | `cargo run -p practice13` |
| [14 · 1,024 bunnies and six levels of detail](practice14/README.en.md) | `cargo run -p practice14` |
| [15 · Outlined text with MSDF](practice15/README.en.md) | `cargo run -p practice15` |

## Building the projects and checking GPU support

Run `cargo build --workspace` to build all projects without launching them. To run a scene with optimizations enabled, use a command such as `cargo run --release -p homework02`.

All projects use [wgpu_app](wgpu_app/src/lib.rs) to create the window and set up the graphics device. If a program stops at `request_device`, check whether the selected adapter supports `IMMEDIATES` (128 bytes), `FLOAT32_FILTERABLE` and `TIMESTAMP_QUERY`. Even the first lab requests all three features.
