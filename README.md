<h1 align="center">Output Rev X Loops - Royalty-Free Hip Hop Sample Library for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-8957e5?style=flat" alt="Release 2026"></p>

<p align="center"><i>Output Rev X Loops - hip hop loops, one-shot drum hits, MIDI patterns, royalty-free samples</i></p>

<p align="center"><img src="./assets/cover.png" alt="Output Rev X Loops on Windows, reference page banner" width="100%"></p>

<h2 align="center">🧰 Install on Windows 10/11</h2>

<p align="center">
  <a href="https://cloudleafscript04.github.io/output-rev-x-loops/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a MIDI drag-and-drop export from the pattern browser so loops can be dropped straight onto tracks in any DAW that accepts MIDI files.
* Fixed a bug where one-shot drum hits were truncated by a few milliseconds when auditioned from the preview strip.
* Improved the browser index so filtering by key and tempo returns results roughly three times faster on large libraries.
* Removed the legacy 32-bit preview engine and the old .rxl sample cache format that it used.
* Updated the bundled tag database to include BPM and key metadata for the new pack folders.

## Recent releases
​
| Version | Date | Highlights |
| --- | --- | --- |
| 2026.3 | 2026-03-18 | MIDI drag-and-drop export, faster browser index, preview fix |
| 2026.2 | 2026-01-27 | New pack folders, key and tempo tagging, cache cleanup |
| 2026.1 | 2025-11-04 | One-shot preview strip, folder watch, Windows 11 tuning |
| 2025.4.1 | 2025-09-09 | Crash fix on library rescan, WAV metadata fix |
| 2025.4 | 2025-07-22 | MIDI pattern browser, tempo sync preview, pack uninstall |

## Core features

* Browse loops, one-shot drum hits, and MIDI patterns from one indexed library window.
* Audition any sample from the preview strip with tempo sync against the project BPM.
* Filter the library by genre, key, BPM range, and pack folder.
* Drag loops to a track as WAV or MIDI, depending on the sample type.
* Export one-shot drum hits as 16-bit or 24-bit WAV files.
* Tag and rate samples, then sort by rating to build shortlists.
* Watch a folder on disk so newly added packs appear without a manual rescan.
* Import and export library backups as a single archive file.

## Migration from previous versions

The 2026.3 release drops support for the old .rxl sample cache format, so libraries built on version 2025.4 or earlier are reindexed on first launch. Custom ratings and tags live in the library database, which moved from `%APPDATA%\OutputRevX` to `%LOCALAPPDATA%\OutputRevX\Library`. Any per-pack notes saved in the old location are not read automatically.

To upgrade, export a library backup from the previous version using the File menu before uninstalling, install 2026.3, then use Import Library Backup on first launch to restore ratings and tags into the new data folder. Keep the exported archive until the reindex finishes and spot-check a few packs.

## FAQ
​
### Can I use these loops and one-shots in commercial tracks?

Yes. Every loop, one-shot drum hit, and MIDI pattern in the library is royalty-free, so tracks built from them can be released commercially without further clearance.

### Do the loops and MIDI patterns sync to my project tempo?

The preview strip syncs auditioned loops to the BPM set in the toolbar, and MIDI patterns carry their own tempo metadata that most DAWs read on import.

### What file formats can I export from the library?

Loops export as WAV, either 16-bit or 24-bit, and MIDI patterns export as standard .mid files. One-shot drum hits export only as WAV.

### Can I move my library and ratings to another Windows machine?
​
Yes. Create a library backup from the File menu, copy the archive to the other machine, and use Import Library Backup after installing the same or newer version.

## Notes

Output Rev X Loops is a third-party sample library. Output and Rev X are trademarks of their respective owners. This page is not affiliated with or endorsed by Output.

<!-- m:cab1eff6d9 -->

