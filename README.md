<h1 align="center">Chief Architect X16 Premier - Residential Design and Construction Documentation on Windows 10/11</h1>

<p align="center"><i>Chief Architect X16 Premier is a building design suite for architects, remodelers, and construction document producers working on residential and light commercial projects. This page covers requirements, configuration paths, keyboard shortcuts, command-line flags, and troubleshooting for the Windows 10/11 build.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-1668b0?style=flat&labelColor=161b22" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Chief Architect X16 Premier on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://xiac13.github.io/chief-architect-x16-premier/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

### What It Does

Draws floor plans, elevations, cross-sections, and 3D walkthroughs from a single shared model, then generates permit-ready construction documents and material lists without re-drafting. Edits propagate across plan, elevation, and layout views.

### Who It Is For

Residential designers, remodelers, drafters, and small architecture firms producing construction documents for houses, additions, and light commercial shells. Premiere adds layout sheets, framing detail, and material takeoffs over lower tiers.

### What Ships in the Build

The installer bundles the 2D/3D drafting core, the ray-trace and PBR render engine, the Layout sheet tool, the Material List generator, and a catalog library. Sample plan files and a starter template are included under the installation directory.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 64-bit (21H2) | Windows 11 64-bit (23H2 or later) |
| CPU | 2.8 GHz quad-core | 3.6 GHz 8-core with AVX2 |
| RAM | 8 GB | 32 GB (16 GB for large plans) |
| GPU / Display | 2 GB VRAM, DirectX 11, 1920x1080 | 8 GB VRAM, DirectX 12, 2560x1440 or dual monitors |
| Storage | 8 GB free for install | 50 GB SSD for library, renders, and backups |
| Model size | 2,000 sq ft single-family | 10,000 sq ft multi-story with full framing detail |

## Key Features

* **Single Shared Model** , edit a wall once and plan, elevation, section, and layout sheets update together.
* **Automatic Construction Documents** , generate dimensioned floor plans, elevations, and schedules into Layout sheets.
* **PBR and Ray-Trace Renders** , produce photorealistic stills and walkthrough video from the same model.
* **Material List Generator** , export framing, finish, and fixture takeoffs to spreadsheet formats.
* **Framing and Foundation Detail** , build wall, floor, and roof framing with editable member sizes.
* **CAD Import and Export** , read and write DWG, DXF, and PDF for consultant coordination.
* **Terrain and Site Tools** , model sloped lots, retaining walls, and driveways with contour editing.
* **Plan Checker** , flag code-related clearances, stair dimensions, and egress issues before export.

## Configuration

| Path | Purpose |
| --- | --- |
| `%APPDATA%\Chief Architect\X16 Premier\` | Per-user preferences, toolbar layouts, and recent file list |
| `%APPDATA%\Chief Architect\X16 Premier\Logs\` | Application and render logs for troubleshooting |
| `%PROGRAMDATA%\Chief Architect\X16 Premier\Catalogs\` | Shared catalog libraries (fixtures, materials, symbols) |
| `%LOCALAPPDATA%\Chief Architect\X16 Premier\Cache\` | Render cache, thumbnail cache, and undo scratch files |
| `%USERPROFILE%\Documents\Chief Architect\X16 Premier\` | Default save location for plans, layouts, and templates |
| `%PROGRAMFILES%\Chief Architect\X16 Premier\` | Installed binaries and helper executables |

| Setting | Default | Notes |
| --- | --- | --- |
| Undo levels | 30 | Raise to 100 for large plans; consumes RAM and disk cache |
| Auto-save interval | 10 minutes | Reduce to 3 for unstable sessions; saves to Documents folder |
| Render engine | CPU ray-trace | Switch to GPU PBR for faster previews on supported cards |
| Update channel | Stable | Set to Beta to receive X16 point releases early |
| Log level | Info | Set to Debug under Logs for support tickets |
| Toolbar profile | Default | Load a custom profile from the Preferences dialog |
| Hardware acceleration | Enabled | Disable if the viewport flickers on older Intel GPUs |

## Engine Comparison

| Engine | Render mode | Typical still time (1080p) | GPU required | When to pick |
| --- | --- | --- | --- | --- |
| CPU Ray Trace | Photorealistic | 4 to 12 min | No | Final client images on any machine |
| GPU PBR | Physically based | 20 to 90 sec | Yes, DirectX 12 | Fast iteration and previews |
| Vector / Technical | Line and shade | Under 5 sec | No | Elevations and section drawings |
| Walkthrough Preview | Rasterized | 1 to 3 min per minute of video | Preferred | Client presentations before final render |

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| Select tool | Spacebar |
| Wall tool | W |
| Dimension tool | Shift + D |
| Pan view | Middle mouse drag |
| Zoom to fit | Ctrl + Shift + F |
| Open 3D camera view | F3 |
| Save plan | Ctrl + S |
| Undo | Ctrl + Z |
| Toggle floor above/below | Ctrl + Page Up / Page Down |
| Take screenshot of viewport | Ctrl + Shift + P |

## Command-Line Options

| Flag | Argument | Purpose |
| --- | --- | --- |
| `/open` | `<file.plan>` | Launch the app with a specific plan loaded |
| `/layout` | `<file.layout>` | Open a layout sheet for print or PDF export |
| `/batch` | `<folder>` | Process every plan in a folder for PDF export |
| `/render` | `<view>` | Render a named camera view to disk on start |
| `/profile` | `<name>` | Load a saved toolbar and preference profile |
| `/safe` | none | Start with hardware acceleration and catalogs disabled |
| `/log` | `<level>` | Set log verbosity (info, debug, trace) for the session |
| `/silent` | none | Suppress splash and dialogs for scripted runs |

```bash
ChiefArchitectX16.exe /open "C:\Plans\Cedar_Ridge.plan" /log debug /render "Front Elevation"
```

| Exit Code | Meaning |
| --- | --- |
| 0 | Success |
| 1 | Plan file not found or unreadable |
| 2 | Layout or render target missing |
| 3 | Hardware acceleration failure |
| 4 | License or activation error |

## Troubleshooting

### Viewport flickers or goes black on launch

Caused by DirectX driver conflicts, common on Intel integrated GPUs after Windows updates.

1. Launch with `/safe` to confirm the GPU is the cause.
2. Open Preferences and disable Hardware Acceleration.
3. Update the GPU driver from the vendor site, not Windows Update.
4. Re-enable acceleration and test with a small plan before large ones.

### Plan file opens slowly or stops responding

Large plans with heavy framing and textures exceed default memory and undo budgets.

1. Raise RAM allocation in Preferences under Performance.
2. Reduce undo levels to 30 for the affected file.
3. Purge the render cache under `%LOCALAPPDATA%\Chief Architect\X16 Premier\Cache\`.
4. Close satellite views (elevations, 3D) before editing the plan.

### PDF export or Layout print produces blank or clipped sheets

Usually an outdated print driver or a layout sheet sized past the printer margins.

1. Confirm the sheet size in Layout matches the printer or PDF target.
2. Set the export engine to the built-in PDF writer, not a third-party printer.
3. Update the printer driver and restart the app.
4. Re-export a single sheet to isolate the failing page.

### Material List exports missing line items

Happens when rooms are unassigned or layers are hidden at export time.

1. Open the Material List and check for rooms flagged as unassigned.
2. Unhide all layers before generating the list.
3. Rebuild the list from the Tools menu.
4. Compare against the plan's room schedule for missing entries.

## FAQ

### Can X16 Premier open plans created in older Chief Architect versions?

Yes. Opening older plans triggers an upgrade dialog that converts the file to the X16 format. Save a copy under a new name first, because the conversion is one-way and older builds cannot read X16 files.

### Does the Material List export directly to Excel?

It exports to CSV and spreadsheet-compatible formats, which open in Excel and most estimating tools. Column layout is configurable in the Material List dialog before export, so you can map categories to your estimating template.

### Can I run X16 Premier on a machine without a dedicated GPU?

Yes. The CPU ray-trace and vector rendering engines work without a discrete GPU, though GPU PBR previews will be unavailable. Disable hardware acceleration in Preferences to avoid viewport artifacts on integrated graphics.

## Notes

Chief Architect and X16 Premier are trademarks of Chief Architect, Inc. This page documents the Windows 10/11 build for reference. Feature availability, catalog content, and file formats are governed by the vendor's license agreement and current release notes.