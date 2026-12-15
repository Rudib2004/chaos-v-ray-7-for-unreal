<h1 align="center">Chaos V Ray 7 For Unreal - Path Tracing Plugin for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-23a5d5?style=flat" alt="Version 2026"></p>

<p align="center"><i>Chaos V Ray 7 For Unreal - path tracing plugin, GPU ray tracing, V-Ray material library, Unreal Engine renderer</i></p>

<p align="center"><img src="./assets/cover.png" alt="Chaos V Ray 7 For Unreal on Windows, reference page banner" width="100%"></p>

<h2 align="center">Download for Windows 10/11</h2>

<p align="center">
  <a href="https://rudib2004.github.io/chaos-v-ray-7-for-unreal/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added progressive light caching for multi-bounce global illumination, cutting first-frame noise in interior scenes by roughly half at 512 samples.
* Fixed a crash when switching between DX12 and DX11 RHI backends while the V-Ray Frame Buffer was docked.
* Improved denoiser startup time on large landscapes by deferring tile allocation until the first render pass completes.
* Added V-Ray material library filtering by category and surface type in the Unreal Content Browser context menu.
* Removed the legacy CPU fallback path, so path tracing now requires a DX12-capable GPU at plugin startup.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 7.4.1 | 2026-02-10 | Light cache tuning, DX11 crash fix, denoiser startup |
| 7.4.0 | 2026-01-14 | Progressive light caching, material library filters |
| 7.3.2 | 2025-11-19 | GPU memory defragmentation, shader compile cache |
| 7.3.1 | 2025-10-02 | Frame Buffer dock fix, EXR export repair |
| 7.3.0 | 2025-09-08 | Material library v2, RTX shader updates |

## Core features

* Real-time path tracing inside the Unreal Engine editor viewport and Movie Render Queue.
* GPU-accelerated ray tracing with hardware RT core support on DX12.
* Progressive light caching that refines global illumination across frames.
* V-Ray material library with surface presets importable through the Material Editor.
* V-Ray Frame Buffer with exposure, white balance, and light mix controls.
* Denoising integrated into the render pipeline for stills and animation sequences.
* EXR and PNG output with per-pass channel routing for compositing.
* Commandlet support for headless batch renders on Windows.

## Migration from previous versions

Version 7 replaces the legacy light cache with the progressive caching pipeline, so scenes authored under 6.x will resample their indirect lighting on first load. Materials saved with the older V-Ray shader node set are converted automatically on open, and the old CPU fallback setting is gone from the Project Settings panel. Render elements renamed in 6.x keep their assignments, but any custom pass names need to be re-mapped by hand.
​
Before upgrading, copy your `%APPDATA%\Chaos\VRayForUnreal` folder to a backup location. Install version 7 over the existing plugin, then open the V-Ray Settings menu and run Import Configuration to pull forward exposure presets and light cache size values. Scenes that fail to convert can be reopened after restoring the backup folder and re-saving assets without the plugin enabled.

## FAQ
​
### Does version 7 keep support for DX11 machines?

No. Path tracing now starts only on DX12-capable GPUs, and the plugin reports a clear message in the Output Log if the active RHI does not qualify.

### Can I keep rendering with scenes saved in version 6?

Yes. Scenes open normally and their V-Ray materials are converted on load; only custom render pass names require manual re-mapping.

### Where do V-Ray material library presets live after install?
​
Presets install into the plugin content folder and appear in the Material Editor context menu under V-Ray Materials, with an option to export them to a project folder.

### Does the progressive light cache work in Movie Render Queue jobs?

Yes. It runs per frame in MRQ sequences and keeps cached data between frames when the camera and lights stay static.

## Notes

Chaos V-Ray is a trademark of Chaos Software. Unreal Engine is a trademark of Epic Games. GPU ray tracing and path tracing features depend on the installed graphics driver and DX12 support on Windows 10 and Windows 11.

<!-- m:04acdee6fe -->
