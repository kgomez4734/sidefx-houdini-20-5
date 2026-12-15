<h1 align="center">Sidefx Houdini 20 5 - Procedural 3D VFX and Simulation Suite for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-6f42c1?style=flat&labelColor=161b22" alt="Release v1.0"></p>
​
<p align="center"><i>Sidefx Houdini 20 5 - procedural 3D modeling, VFX pipeline tools, node-based simulation, Pyro FX</i></p>

<p align="center"><img src="./assets/cover.png" alt="Sidefx Houdini 20 5 on Windows, reference page banner" width="100%"></p>

<h2 align="center">🚀 Quick Setup for Windows</h2>

<p align="center">
  <a href="https://kgomez4734.github.io/sidefx-houdini-20-5/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added the Karma XPU denoiser toggle to the Render Properties shelf so CPU and GPU passes can be mixed per output driver.
* Improved Vellum cloth solve times by roughly 18 percent on multi-core Windows workstations through a revised constraint ordering pass.
* Fixed a crash in the DOP Network when resizing a Pyro solver cache above 64 GB while a simulation was still cooking.
* Updated the bundled USD libraries to 24.08, which resolves stage reload failures on paths containing non-ASCII characters.
* Removed the legacy Game Development Toolset from the default shelf set; it now ships as a separate optional package in the launcher.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 20.5.3 | 2026-02-11 | Karma XPU denoiser toggle, Vellum solve speedup, USD 24.08 bump |
| 20.5.2 | 2026-01-14 | Pyro cache resize crash fix, Solaris layer reload fixes |
| 20.5.1 | 2025-12-03 | CHOP export stability, Houdini Engine plugin updates |
| 20.5.0 | 2025-11-19 | New Vellum constraint options, redesigned Render Gallery |
| 20.1.6 | 2025-10-08 | Bug fixes for RBD fracture caching and viewport picking |

## Core features

* Build procedural geometry with the SOP network in the Geometry context, including a full set of modeling and topology nodes.
* Run dynamics simulations through DOP Networks for Pyro, FLIP fluids, Vellum cloth and soft bodies, and RBD fracturing.
* Compose USD-based scene assembly and lighting in Solaris with the LOP network and Karma renderers.
* Animate characters and objects using CHOP channels, keyframes, and the dope sheet timeline.
* Author particle and crowd systems with POP nodes and the Crowd Solver, then export with the Houdini Engine.
* Render with Mantra, Karma CPU, and Karma XPU, with the Render Gallery for comparing takes and output drivers.
* Extend pipelines through Python, VEX, and the Houdini Development Kit, plus a MaterialX and OpenColorIO color pipeline.
* Transfer assets to Unreal Engine, Unity, and Maya through the bundled Houdini Engine for Windows.

## Migration from previous versions

Version 20.5 moves the user preferences from the Documents folder into the AppData Roaming directory, and the older `houdini20.1` preferences folder is no longer read automatically. The legacy Game Development Toolset is no longer installed by default, and the `.hipnc` non-commercial file format is retired in favor of `.hiplc`. Existing `.hip` and `.hiplc` scenes open directly, though LOP networks saved before 20.5 may need a stage re-save to pick up the new USD layer paths.

Before upgrading, back up your `%USERPROFILE%\Documents\houdini20.1` folder and export any custom shelf tools or hotkeys. Installer setup copies your previous preferences into the new AppData location on first launch and offers a one-time import dialog; confirm it, then reinstall the Game Development Toolset package separately from the launcher if your pipeline depends on it. Keep the previous installation available until your `.hip` files have been re-saved in 20.5.

## FAQ

### Do older .hip files open in 20.5 without changes?

Scenes saved in 20.1 and 20.0 open in 20.5, but LOP networks and Pyro solver nodes may prompt a re-cook or a stage re-save. Back up the file before saving it in the new version.

### Where did the Game Development Toolset go?

It was unbundled from the default shelf set in 20.5.3 to shorten startup time. Install it as an optional package from the Houdini launcher, then reload shelves from the Shelf Tools menu.

### Can I run Karma XPU on a machine without a dedicated GPU?
​
Yes, Karma XPU falls back to CPU mode when no supported GPU is present, though render times increase substantially. The new denoiser toggle still applies in CPU mode.

### How do I move my Houdini Engine licenses to the new build?

Re-run the Houdini Engine installer for your host application after upgrading, then point it at the 20.5 `hapi` directory. The license server configuration in `hserver.ini` carries over without edits.

## Notes

Sidefx, Houdini, Karma, Vellum, Mantra, and Solaris are trademarks of SideFX Software. Windows is a trademark of Microsoft Corporation. This page documents the Windows 10/11 release; feature availability may vary by license tier and build.

<!-- m:4bafd3251f -->
