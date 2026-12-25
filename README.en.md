![Computer graphics with Rust, wgpu and WGSL. 15 labs and 3 homework assignments](docs/gallery/cover-en.png)

<p align="center">
  <a href="#homework"><strong>Homework</strong></a> ·
  <a href="#labs"><strong>Labs</strong></a> ·
  <a href="#quick-start"><strong>Quick start</strong></a> ·
  <a href="README.md"><strong>Русский</strong></a>
</p>

These are my solutions for the [real-time computer graphics course](https://github.com/lisyarus/realtime-graphics-course-v2-slides/tree/main/pdf) (in Russian). Click any scene to see the full animation, controls and source code.

## Homework

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <a href="rust/homework01/README.en.md"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/gallery/homework01.png"><img width="320" src="docs/gallery/motion/previews/homework01.gif" alt="A ringed planet crosses the Sun against a starry sky"></picture><br><strong>01 · Planetary system</strong></a><br>
      <sub>Orbits, rings and moons</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="rust/homework02/README.en.md"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/gallery/homework02.jpg"><img width="320" src="docs/gallery/motion/previews/homework02.gif" alt="A glowing sphere flies past the columns as a patch of sunlight moves across the atrium floor"></picture><br><strong>02 · Sponza Palace</strong></a><br>
      <sub>Two lights and seven shadow maps</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="rust/homework03/README.en.md"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/gallery/homework03.jpg"><img width="320" src="docs/gallery/motion/previews/homework03.gif" alt="The camera circles a mirrored bunny, revealing reflections of lights, a staircase and an archway"></picture><br><strong>03 · Mirrored bunny</strong></a><br>
      <sub>100 lights and an environment map</sub>
    </td>
  </tr>
</table>

## Labs

In [Lab 04](rust/practice04/README.en.md), I rotate three bunnies around different axes. By [Lab 14](rust/practice14/README.en.md), there are 1,024 of them. For each bunny, the renderer has to decide whether it’s visible and how many triangles to draw.

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <a href="rust/practice01/README.en.md"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/gallery/practice01.png"><img width="320" src="docs/gallery/motion/previews/practice01.gif" alt="The triangle gets shorter as the window shrinks, but the checkerboard squares keep their shape"></picture><br><strong>01 · Triangle</strong></a><br>
      <sub>Drawing pixel by pixel</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="rust/practice02/README.en.md"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/gallery/practice02.png"><img width="320" src="docs/gallery/motion/previews/practice02.gif" alt="A multicolored hexagon spins as it travels in a circle"></picture><br><strong>02 · Orbit</strong></a><br>
      <sub>Matrices and gradients</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="rust/practice03/README.en.md"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/gallery/practice03.png"><img width="320" src="docs/gallery/motion/previews/practice03.gif" alt="A dashed curve changes shape as control points are added and removed"></picture><br><strong>03 · Bézier curve</strong></a><br>
      <sub>De Casteljau’s algorithm</sub>
    </td>
  </tr>
  <tr>
    <td align="center" valign="top">
      <a href="rust/practice04/README.en.md"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/gallery/practice04.png"><img width="320" src="docs/gallery/motion/previews/practice04.gif" alt="Three bunnies rotate around the Z, Y and X axes at the same time"></picture><br><strong>04 · Three axes</strong></a><br>
      <sub>OBJ loading and perspective</sub>
    </td>
    <td align="center" valign="top">
      <a href="rust/practice05/README.en.md"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/gallery/practice05.png"><img width="320" src="docs/gallery/motion/previews/practice05.gif" alt="A cow shifts its weight and turns as the camera pulls back"></picture><br><strong>05 · Textures</strong></a><br>
      <sub>Mipmaps and vertex animation</sub>
    </td>
    <td align="center" valign="top">
      <a href="rust/practice06/README.en.md"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/gallery/practice06.png"><img width="320" src="docs/gallery/motion/previews/practice06.gif" alt="A dragon turns in four views, one unfiltered and three with different effects"></picture><br><strong>06 · Filters</strong></a><br>
      <sub>Waves, blur and posterization</sub>
    </td>
  </tr>
  <tr>
    <td align="center" valign="top">
      <a href="rust/practice07/README.en.md"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/gallery/practice07.png"><img width="320" src="docs/gallery/motion/previews/practice07.gif" alt="The camera moves past nine models as highlights follow a moving point light"></picture><br><strong>07 · Materials</strong></a><br>
      <sub>Highlight shape and intensity</sub>
    </td>
    <td align="center" valign="top">
      <a href="rust/practice08/README.en.md"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/gallery/practice08.png"><img width="320" src="docs/gallery/motion/previews/practice08.gif" alt="The camera circles a statue as its shadow sweeps across the ground and a depth map updates in the corner"></picture><br><strong>08 · Shadow map</strong></a><br>
      <sub>Depth from the light’s viewpoint</sub>
    </td>
    <td align="center" valign="top">
      <a href="rust/practice09/README.en.md"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/gallery/practice09.png"><img width="320" src="docs/gallery/motion/previews/practice09.gif" alt="A soft shadow changes shape as a light circles a teapot"></picture><br><strong>09 · Soft shadows</strong></a><br>
      <sub>Variance shadow mapping</sub>
    </td>
  </tr>
  <tr>
    <td align="center" valign="top">
      <a href="rust/practice10/README.en.md"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/gallery/practice10.jpg"><img width="320" src="docs/gallery/motion/previews/practice10.gif" alt="The camera moves closer to a textured metal sphere and circles it as the panorama shifts in the reflection"></picture><br><strong>10 · Reflections</strong></a><br>
      <sub>Normal mapping and panoramas</sub>
    </td>
    <td align="center" valign="top">
      <a href="rust/practice11/README.en.md"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/gallery/practice11.png"><img width="320" src="docs/gallery/motion/previews/practice11.gif" alt="Sparks rise from a fountain, turn red and fade away"></picture><br><strong>11 · Sparks</strong></a><br>
      <sub>256 particles simulated on the GPU</sub>
    </td>
    <td align="center" valign="top">
      <a href="rust/practice12/README.en.md"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/gallery/practice12.png"><img width="320" src="docs/gallery/motion/previews/practice12.gif" alt="The camera circles a cloud as light shines through its edges"></picture><br><strong>12 · Volumetric cloud</strong></a><br>
      <sub>Ray marching through a 3D texture</sub>
    </td>
  </tr>
  <tr>
    <td align="center" valign="top">
      <a href="rust/practice13/README.en.md"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/gallery/practice13.png"><img width="320" src="docs/gallery/motion/previews/practice13.gif" alt="A dancer switches from hip-hop to rumba, then to flair and back to hip-hop"></picture><br><strong>13 · Animation</strong></a><br>
      <sub>Skeletons and pose blending</sub>
    </td>
    <td align="center" valign="top">
      <a href="rust/practice14/README.en.md"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/gallery/practice14.jpg"><img width="320" src="docs/gallery/motion/previews/practice14.gif" alt="The camera flies above rows of bunnies, dips down to the front row and climbs again"></picture><br><strong>14 · 1,024 bunnies</strong></a><br>
      <sub>Culling and level of detail</sub>
    </td>
    <td align="center" valign="top">
      <a href="rust/practice15/README.en.md"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/gallery/practice15.png"><img width="320" src="docs/gallery/motion/previews/practice15.gif" alt="The letters shrink as CG expands to CG in Rust with wgpu, then grow as words are deleted"></picture><br><strong>15 · Outlined text</strong></a><br>
      <sub>MSDF and antialiasing</sub>
    </td>
  </tr>
</table>

## Quick start

Run these commands from the repository root to open the scene with the mirrored bunny.

```sh
cd rust
cargo run -p homework03
```

Click inside the window. Use the mouse to point the camera at the bunny and press `W` to move closer. Press `Esc` to release the cursor.

To explore another scene, replace `homework03` with its package name. Try `practice12` to see the cloud.

[Rust setup and all run commands →](rust/README.en.md)

---

My solutions are in [rust/](rust/). The [cpp/](cpp/) directory contains the starter projects from the [original course repository](https://github.com/lisyarus/realtime-graphics-course-v2-practice). See the [C++ setup guide](cpp/README.en.md) to build them. The cover uses the bunny mesh from [Lab 14](rust/practice14/bunny/bunny.gltf).
