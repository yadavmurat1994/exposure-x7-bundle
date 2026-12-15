<h1 align="center">Exposure X7 Bundle - Film Emulation Photo Editor on Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-1f6feb?style=flat" alt="Version 2026"></p>

<p align="center"><i>Exposure X7 Bundle - film emulation, RAW photo editor, nondestructive editing, creative effects</i></p>

<p align="center"><img src="./assets/cover.png" alt="Exposure X7 Bundle on Windows, reference page banner" width="100%"></p>

<h2 align="center">🖱️ Install Wizard for Windows</h2>

<p align="center">
  <a href="https://yadavmurat1994.github.io/exposure-x7-bundle/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a batch preset application command to the File menu that applies a saved look to selected RAW and JPEG files without opening each one.
* Improved preview rendering speed by roughly 30 percent when editing 45 megapixel RAW files at 100 percent zoom.
* Fixed a crash that occurred when exporting TIFF files with embedded color profiles larger than 4 MB from the Export dialog.
* Updated the bundled camera profile database to recognize RAW files from 14 additional camera bodies released this year.
* Removed the legacy 32 bit histogram overlay option from Preferences, since the 64 bit build now covers all supported Windows versions.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 7.6.2 | 2026-02-18 | Batch preset command, faster previews, TIFF export crash fix |
| 7.6.1 | 2026-01-27 | Camera profile database update, histogram overlay removed |
| 7.6.0 | 2025-12-09 | New film grain engine, snapshots panel redesign |
| 7.5.4 | 2025-11-14 | Lens correction fixes, catalog backup stability |
| 7.5.3 | 2025-10-21 | Keyboard shortcut editor, DNG import corrections |

## Core features

* Apply film emulation looks to RAW, DNG, TIFF, and JPEG files with nondestructive editing that stores adjustments separately from the original.
* Stack creative effects including grain, light leaks, vignettes, and color shifts inside a single editable effect stack.
* Browse and cull large photo libraries with a catalog that tracks folders, keywords, and ratings across sessions.
* Export finished images to JPEG, TIFF, PSD, and DNG with per-export resizing, sharpening, and color profile settings.
* Retouch locally with spot removal, brush based adjustments, and masking tools that write to the nondestructive stack.
* Work with camera specific color profiles and automatic lens corrections pulled from the bundled profile database.
* Run batch exports and preset applications across whole folders from the File menu without opening individual files.
​
## Migration from previous versions

Version 7 changes the catalog format from the version 6 layout, so existing catalogs must be converted before they can be opened. Converted catalogs keep ratings, keywords, and edit history, but the legacy 32 bit histogram overlay and a small set of deprecated presets are dropped. Saved workspaces and keyboard shortcuts from version 6 are not read automatically and must be recreated in the new Preferences panels.

Back up your existing catalog folder, which defaults to Documents\Exposure Software\Catalog, before starting the upgrade. Run the version 7.6 installer over the old installation, then launch the app and confirm the catalog conversion prompt; the conversion runs on a copy, and the original version 6 catalog remains untouched on disk.

## FAQ

### Can I open a version 6 catalog without converting it?

No. Version 7.6 reads only the converted catalog format. The conversion prompt appears the first time you open a version 6 catalog, and it writes a new catalog alongside the original so nothing is overwritten.

### Where are my presets and snapshots stored after the upgrade?

Presets and snapshots live in Documents\Exposure Software\Presets and Documents\Exposure Software\Snapshots. Files copied there from a version 6 backup are picked up the next time the app starts, including user created film looks.

### Does the bundle include both the editor and the standalone bundle tools?

Yes. The Bundle installer deploys the Exposure X7 editor along with the bundled companions in the same program directory, and each tool appears under its own entry in the Start menu.

### How do I roll back to version 6 after installing 7.6?

Uninstall version 7.6 from Programs and Features, then reinstall your version 6 installer. The untouched original catalog folder and the converted copy remain on disk, so version 6 opens the original without any extra steps.

## Notes

Exposure X7 is a trademark of Exposure Software. Windows is a trademark of Microsoft Corporation. All other product names, camera brand names, and file format designations mentioned are the property of their respective owners and are referenced for compatibility purposes only.

<!-- m:7a3f02b049 -->
