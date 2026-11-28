<h1 align="center">Xplorer2 Ultimate - Dual-Pane File Manager on Windows 10/11</h1>

<p align="center"><i>Xplorer2 Ultimate is a dual-pane file manager built for administrators, developers, and power users who move large volumes of files across Windows 10/11. This page documents its requirements, configuration paths, shortcut map, and command-line flags.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-06b6d4?style=flat&labelColor=24292e" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Xplorer2 Ultimate on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://rainstackworks.github.io/xplorer2-ultimate/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Xplorer2 Ultimate pairs two folder panes with a search engine, document tagging, and batch processing so that large directory trees can be sorted, renamed, and synchronized without leaving one window.

### What It Does

The application opens two folder views side by side, runs content and filename searches across indexed or unindexed drives, applies color-coded tags to files and folders, and executes queued rename or mirror operations on whole folder sets. Windows shell integration is retained, so drag-drop, context menus, and clipboard transfers behave as expected.

### Who It Is For

System administrators managing file servers, developers maintaining asset trees, and users who organize terabytes of mixed content use the dual-pane model to reduce navigation time. The tagging layer suits researchers and archivists who need persistent, searchable labels outside the filesystem hierarchy.

### What Ships in the Build

The Ultimate edition includes the portable and installer variants, the `xplorer2_64.exe` main binary, the `x2cmd.exe` command helper, an optional shell namespace extension, and the `Editor2` text editor component. License activation is handled offline via a key file or online through the vendor.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 version 1809 (x64) | Windows 11 23H2 or later |
| CPU | 1 GHz dual-core | 2 GHz quad-core or better |
| RAM | 2 GB | 8 GB or more |
| Display | 1024 x 768, 100% scaling | 1920 x 1080 or higher, 125-150% scaling |
| Storage | 120 MB free | 500 MB free for caches and logs |
| Shell | Windows Explorer intact | Explorer plus optional namespace extension |

## Key Features

* **Dual-Pane Navigation** , opens two synchronized folder trees in a single window with tab support per pane.
* **Content Search** , scans filenames, sizes, dates, and text content across local, network, and removable drives.
* **Document Tagging** , assigns persistent color labels and custom tags that survive renames and moves.
* **Batch Rename** , runs multi-rule rename jobs with counters, regex, and metadata substitution across selected sets.
* **Folder Sync** , mirrors or updates directory pairs with preview and conflict reporting before execution.
* **Flat and Filtered Views** , flattens deep trees or filters listings through search masks and size thresholds.
* **Portable Mode** , runs from removable media with settings stored beside the binary instead of the user profile.
* **Shell Integration** , adds context-menu entries and replaces Explorer windows on demand from the settings dialog.

## Configuration

| Path | Purpose |
|------|---------|
| `%APPDATA%\zabkat\xplorer2\` | Per-user settings, layout, history, and saved searches |
| `%APPDATA%\zabkat\xplorer2\user.dat` | Main configuration store for panes, tabs, and options |
| `%LOCALAPPDATA%\zabkat\xplorer2\caches\` | Thumbnail, search, and folder-size caches |
| `%PROGRAMDATA%\zabkat\xplorer2\` | Machine-wide defaults applied before user overrides |
| `%APPDATA%\zabkat\xplorer2\customize\` | Custom keyboard map and toolbar layout files |

| Setting | Default | Notes |
|---------|---------|-------|
| Startup pane layout | Two-pane, equal split | Change under Window, Layout, Save Current Layout |
| Recycle bin on delete | Enabled | Disable under Tools, Options, Delete for permanent removal |
| Folder size calculation | On demand | Switch to automatic under Tools, Options, View for slower networks |
| Search index | Filesystem scan | Enable indexing under Tools, Options, Search to cut repeated search time |
| Update check | Manual | Set the interval under Help, Check for Updates, Schedule |
| Logging verbosity | Errors only | Raise to Verbose under Tools, Options, Advanced for diagnostics |
| Auto-run on login | Disabled | Toggle under Tools, Options, General, Startup |

## Mode Comparison

| Mode | View style | Typical RAM footprint | Search scope | Best for |
|------|-----------|-----------------------|--------------|----------|
| Dual-pane | Two full trees, tabs | 120-180 MB | Active panes | General file management |
| Flat view | All files from one root, no folders | 100-140 MB | Root subtree | Finding misplaced files |
| Filtered view | Dual-pane with mask filters | 110-160 MB | Mask plus search | Reviewing subsets by type or size |
| Search results view | Virtual folder of hits | 200-400 MB | Index or full scan | Bulk operations on distant matches |
| Sync preview | Side-by-side comparison | 150-250 MB | Pair of trees | Deciding what to mirror |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Open new tab in active pane | `Ctrl + T` |
| Close active tab | `Ctrl + W` |
| Toggle active pane | `Tab` |
| Copy selected to other pane | `F5` |
| Move selected to other pane | `F6` |
| Refresh active pane | `Ctrl + R` |
| Open search dialog | `Ctrl + F` |
| Batch rename dialog | `Ctrl + M` |
| Toggle flat view | `Ctrl + Shift + F` |
| Quick filter current folder | `Ctrl + Shift + Q` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `/L` | Folder path | Opens the named folder in the left pane at launch |
| `/R` | Folder path | Opens the named folder in the right pane at launch |
| `/T` | none | Starts in a new tab of the current instance instead of a new window |
| `/P` | none | Uses portable mode, reading settings beside the binary |
| `/F` | Folder path | Runs a find operation rooted at the given folder |
| `/S` | none | Launches into synchronous comparison mode for the two panes |
| `/RENAME` | Target path | Applies the saved batch rename rule to the specified folder |
| `/NOREG` | none | Skips registry and shell extension registration |

```bash
xplorer2_64.exe /L "D:\Archive" /R "E:\Archive" /F "D:\Archive\2024"
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Normal shutdown, no pending operations |
| 1 | Invalid argument or missing folder path |
| 2 | License validation failed |
| 3 | Batch job aborted by user |

## Troubleshooting

### Shell extension missing after install

The right-click context entries for Xplorer2 do not appear on folders.

1. Close all Explorer windows and the Xplorer2 process.
2. Run the installer with administrator rights and choose the Shell Integration component.
3. Open Tools, Options, Global and recheck "Enable shell context menu entries".
4. Restart `explorer.exe` through Task Manager, then verify the entries return.

### Search returns stale results

Queries miss files that were added or renamed since the last index pass.

1. Confirm the drive is listed under Tools, Options, Search, Indexed locations.
2. Delete the contents of `%LOCALAPPDATA%\zabkat\xplorer2\caches\` while the app is closed.
3. Launch Xplorer2 and trigger a rebuild from the search dialog advanced panel.
4. Re-run the query with the Filesystem scan mode to confirm whether the index is at fault.

### Sync preview shows phantom conflicts

The comparison marks identical files as differing during a mirror job.

1. Check whether either side uses a filesystem with coarse timestamp resolution, such as FAT32.
2. Disable "Compare timestamps exactly" under Tools, Options, Sync.
3. Rerun the comparison and confirm the conflict count drops.
4. If differences persist, compare hashes on a sample of files to detect real divergence.

### Portable instance ignores changes

Settings do not persist after closing the portable build.

1. Verify the binary was launched with the `/P` flag or from a `portable.ini` marker folder.
2. Confirm write access to the folder containing the binary; read-only media will silently discard changes.
3. Move the portable folder out of `Program Files` and into a writable location.
4. Restart the app and check that `user.dat` updates on modification.

## FAQ

### Can Xplorer2 Ultimate replace Explorer as the default folder handler?

Yes, the settings dialog under Tools, Options, Global offers an option to intercept folder opens. The substitution is user-scope and reversible, and Explorer remains available for system dialogs that require it.

### How does document tagging survive file moves?

Tags are stored against the file identity, not the path, in `user.dat` alongside the per-user settings. Renaming within Xplorer2 keeps tags attached; moves performed outside the application may require a rescan from the Tags maintenance dialog.

### Can the two panes point at network shares with different credentials?

Each pane connects through the credentials of the current Windows session, so mixed-credential access requires mapping the shares beforehand or launching Xplorer2 under a different user account. Stored credentials in Windows Credential Manager are honored.

## Notes

Xplorer2 and Xplorer2 Ultimate are products of ZabKat Software. Windows, Windows 10, and Windows 11 are trademarks of Microsoft Corporation. Refer to the vendor for licensing, activation, and current release notes.