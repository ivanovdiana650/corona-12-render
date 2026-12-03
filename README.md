<h1 align="center">Corona 12 Render - Photorealistic Architectural Rendering Engine for Windows 10/11</h1>

<p align="center"><i>Corona 12 Render is a CPU-based rendering engine built by Chaos for architectural visualization and product imagery. It is used by archviz studios, interior designers, and visualization artists who need physically plausible light and materials without the setup overhead of traditional renderers.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-0a7ea4?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Corona 12 Render on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://ivanovdiana650.github.io/corona-12-render/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Corona 12 Render

Corona 12 Render is a photorealistic rendering engine for Windows that integrates with 3ds Max and Cinema 4D to produce still images and animations of architectural and product scenes. Unlike GPU-first renderers that push users toward specific hardware, Corona renders on the CPU and focuses on an interactive workflow where lighting and materials can be adjusted while the image refines. It is developed by Chaos, the same company behind V-Ray, but takes a deliberately simpler approach to scene setup.

The program is built for visualization work that arrives as 3D scene files from modeling software, typically .max or .c4d projects populated with furniture, materials, and camera rigs. It handles the rendering pass itself, including global illumination, procedural sky and cloud systems, layered material blending, and denoising, and it sits alongside modeling tools and image editors rather than replacing them. Studios usually run it on workstations that also hold their asset libraries and post-processing software.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 4-core Intel or AMD processor with SSE 4.2 | 16-core or higher Intel or AMD processor |
| RAM | 16 GB | 64 GB or more for large scenes |
| GPU | Any DirectX 11 capable card for viewport display | Dedicated GPU with 8 GB VRAM for viewport and denoiser acceleration |
| Storage | 20 GB free for installation and assets | SSD with 100 GB free for scene files, caches, and render output |
| Host application | 3ds Max 2018 or Cinema 4D R20 | 3ds Max 2024 or Cinema 4D 2024 |

## What It Does

* Renders architectural and product scenes with physically based global illumination computed on the CPU.
* Mixes lights interactively so that brightness, color, and intensity can be adjusted while the render updates in the viewport.
* Builds materials through a layered editor that stacks base layers, bump, displacement, and masking without leaving the material dialog.
* Generates procedural clouds and sky conditions that respond to sun position and time of day.
* Denoises render output on the fly, removing grain from previews and final frames without a separate post pass.
* Distributes frames across multiple machines on a network through the Corona DR server for animation work.
* Exports final images and animation sequences to common formats including EXR, PNG, and JPEG.

## Why It's Useful

The hardest part of architectural rendering is usually not the final image but the iterations before it. A client asks for warmer light, a different wall material, or a shifted camera angle, and each change can mean a long wait. Corona 12 Render keeps the render live while these adjustments happen, so a lighting tweak that would otherwise cost an hour can be judged in seconds. For studios billing by the project rather than the hour, that difference adds up across a week.

Many visualization teams work with scenes assembled by someone else, sometimes a freelancer or an overseas modeling partner. Those files arrive with unfamiliar material setups and light rigs that may not translate cleanly to a new renderer. Corona's material conversion tools and its forgiving defaults reduce the number of scenes that need to be rebuilt from scratch, which matters when a deadline is already tight.

Product visualization has its own demands: accurate reflections, clean shadows on small objects, and backgrounds that do not distract. The procedural sky and cloud system removes the need to source HDRI backplates for every shot, and the denoiser means low-sample previews are presentable enough to send to a client for approval. That shortens the loop between a draft and a sign-off.

## Getting Started

1. Download the Corona 12 Render installer from the Chaos website and run it, choosing your host application (3ds Max or Cinema 4D) when prompted.
2. Open your host application and confirm that Corona appears in the renderer dropdown in Render Setup; select it as the active render engine.
3. Open the Corona Render Setup dialog and set the output resolution and the GI/AA balance to a mid-range value such as 16 so previews stay responsive.
4. Load a test scene and press the Start Interactive Rendering button to confirm that the viewport updates as you move lights and cameras.
5. Set the output path in Render Setup > Common to a folder on a fast drive, render a single frame, and open the saved file to verify the pipeline end to end.

## Common Tasks

**Render a still for client review.** Open Render Setup, set the output size and a sample limit around 200, then press Render. Save the result as an EXR if the client may want to adjust exposure later.

**Adjust lighting without restarting the render.** Start Interactive Rendering from the Corona toolbar, then select any Corona Light and change its intensity or color. The viewport refines the change in place.

**Add procedural clouds to an exterior shot.** Open the Corona Sky map in the Material Editor and enable the clouds checkbox, then set coverage and altitude. The sky updates in the viewport as the sun position changes.

**Distribute an animation across the studio.** Install the Corona DR Server on each render node, add the node IPs in the DR settings of the master machine, and submit the animation. Frames are assigned to nodes automatically.

## FAQ

### Does Corona 12 Render work without 3ds Max or Cinema 4D installed?
No. Corona is a render engine that runs inside a host application. It requires either 3ds Max or Cinema 4D to load scenes and launch renders.

### Can Corona scenes be rendered on a machine with no dedicated GPU?
Yes. Rendering itself is CPU-based, so a workstation with a strong processor and enough RAM can produce final images without a discrete graphics card. A GPU only helps with viewport display.

### How does the interactive light mixing differ from a standard preview render?
Corona keeps the render running while you edit lights, materials, and cameras, and it refines the image incrementally rather than restarting from zero. Changes appear in the viewport within seconds.

### Does Corona 12 Render support network rendering out of the box?
Yes. The installer includes the Corona DR Server, which can be deployed to other Windows machines on the same network and added to the render farm from the master workstation.

## Notes

Corona and Chaos are trademarks of Chaos Software Group. Windows is a trademark of Microsoft Corporation. Product names and host application versions referenced here belong to their respective owners.