[← Gallery](../../README.en.md) · [Rust setup](../README.en.md) · [Assignment (RU) ↗](https://github.com/lisyarus/realtime-graphics-course-v2-slides/blob/main/pdf/homework02.pdf) · [Русский](README.md)

# Homework 02 · Light and shadows in Sponza

Two moving lights illuminate the Sponza atrium. In the first view, follow the glowing sphere past the columns. In the second, watch the patch of sunlight near the far wall. As it moves across the floor, you can see how the direction of the sunlight changes. The animation runs at a higher speed to make the movement easier to see.

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="../../docs/gallery/homework02.jpg">
    <img width="624" src="../../docs/gallery/motion/homework02.gif" alt="A glowing sphere flies past the columns as a patch of sunlight moves across the atrium floor">
  </picture>
</p>

## Run from `rust/`

```sh
cargo run -p homework02
```

The repository includes the [Crytek Sponza scene](assets/sponza/) with its materials and textures. To view another scene, pass the path to its OBJ file after `--`. Keep the relative paths from the OBJ file to the MTL file and from the MTL file to the textures intact.

```sh
cargo run -p homework02 -- /path/to/scene.obj
```

**Press the spacebar and walk around a column.** The lights stop moving, but you can still move the camera. The column’s shadow stays in place while the highlight on the stone floor shifts with your viewpoint.

| Action | Controls |
| --- | --- |
| Capture the cursor and look around | Left-click, then move the mouse |
| Fly forward / backward and left / right | `W` / `S` and `A` / `D` |
| Move down / up | `Q` / `E` |
| Move at triple speed | Hold `Shift` |
| Pause or resume the motion of the lights | `Space` |
| Release the cursor | Press `Esc`, right-click or switch windows |

| Atrium | Side gallery |
| :---: | :---: |
| ![Stone arches, columns and colorful drapes in the Sponza atrium](../../docs/gallery/homework02.jpg) | ![A row of stone arches and colorful drapes in Sponza’s side gallery](../../docs/gallery/homework02-arcade.jpg) |

*It’s darker under the gallery arches than in the open courtyard.*

## How it works

- **Materials.** The [OBJ and MTL loader](src/scene.rs) reads albedo from `map_Ka` and falls back to `map_Kd` if the first map is missing. The `map_d` mask cuts out transparent areas in both the main pass and the shadow passes. The [GPU upload code](src/gpu_scene.rs) pairs geometry with materials.
- **Seven views for shadow mapping.** The [light projections](src/shadow_math.rs) define one 1024 × 1024 shadow map for the directional light and six 512 × 512 cube faces for the point light. The [renderer](src/renderer.rs) updates the maps as the lights move.
- **Variance shadow maps.** The [shadow shader](src/shadow.wgsl) stores the depth and its second moment. A [Gaussian blur](src/blur.wgsl) filters [each map](src/shadow_map.rs) horizontally, then vertically. The `visibility` function uses the filtered values to estimate how much light reaches the surface.
- **Lighting.** The [main shader](src/main.wgsl) adds the contributions of both lights to the ambient light. In the normalized Phong model, `Ks` controls the color of the specular highlight and `Ns` controls its sharpness. A [glowing sphere](src/light_marker.wgsl) marks the position of the point light.

## Model

Marko Dabrovic created the original Sponza model. Frank Meinl created the Crytek version. This project uses the version from [Morgan McGuire’s archive](https://casual-effects.com/data/). The [credits and modification history](assets/sponza/copyright.txt) are in the model directory.

---

[← Homework 01 · Procedural planetary system](../homework01/README.en.md) · [Homework 03 · 100 lights and a mirrored bunny →](../homework03/README.en.md)
