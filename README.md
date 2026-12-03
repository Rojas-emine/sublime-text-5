<h1 align="center">Sublime Text 5 - Keyboard-Driven Code Editor on Windows 10/11</h1>

<p align="center"><i>Sublime Text 5 is a cross-platform text and source code editor built by Sublime HQ, known for its speed and its keyboard-first workflow. It is used by programmers, technical writers, and anyone who works with large numbers of plain text files and wants the editor to stay out of the way.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-ea580c?style=flat&labelColor=24292e" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Sublime Text 5 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://rojas-emine.github.io/sublime-text-5/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Sublime Text 5

Sublime Text 5 is a code and text editor from Sublime HQ, the same company that has shipped every version of Sublime Text since 2008. What sets it apart from heavier integrated development environments is its focus on a single fast surface for editing text, with GPU-accelerated rendering and instant startup rather than a bundled compiler, debugger, or project wizard. It sits in the same category as other programmers' editors, but it earns its place through responsiveness and a command palette that makes almost any action reachable from the keyboard.

The program was built for people who spend their day moving between source files, configuration files, logs, notes, and occasional prose. On Windows it opens .txt, .py, .js, .html, .css, .json, .md, and hundreds of other plain text formats without complaint, handles very large files that stall other editors, and keeps unsaved work intact across crashes or forced reboots. It runs alongside a compiler, a terminal, and version control software rather than replacing them, and its plugin ecosystem extends it through Package Control when the built-in tools are not enough.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 1.6 GHz dual-core | 2.5 GHz quad-core or better |
| RAM | 4 GB | 8 GB or more |
| GPU | Any DirectX 11 capable card | Dedicated GPU for GPU rendering |
| Storage | 200 MB free space | SSD with 500 MB free |
| File size handling | Files up to 100 MB | Files above 2 GB with large-file mode |

## What It Does

* Edits multiple locations in a file at once with multi-caret selection, so one keystroke changes every match.
* Renders the interface through the GPU, which keeps scrolling and cursor movement smooth on high-refresh displays.
* Opens a command palette that runs any menu action, plugin command, or project switch from a single search box.
* Splits the window into multiple panes so several files can be compared or edited side by side.
* Indexes the entire project so Go to Anything jumps to any file, symbol, or line by partial name.
* Preserves unsaved buffers through a crash or restart and restores them the next time the editor opens.
* Extends its own functionality through Package Control, which installs and updates plugins written in Python.

## Why It's Useful

When you need to rename a variable across a 4,000-line file, multi-caret editing means you place one cursor per occurrence and type the new name once. Doing the same job by hand in a basic editor means scrolling and retyping, and missing one occurrence leaves a bug behind.

Large log files and minified JavaScript are where many editors slow to a crawl. Sublime Text 5 opens them and lets you scroll, search, and edit without the lag that makes debugging painful. If you have ever waited thirty seconds for a file to open, the difference is obvious.

The command palette changes how you work over time. Instead of hunting through menus for a plugin command or a project file, you press one shortcut and type a few letters. That habit compounds: the editor becomes faster to operate the longer you use it, and you spend less time on the interface and more on the text.

## Getting Started

1. Run the installer from the download page and accept the default install location, or choose a folder on a fast drive.
2. Launch Sublime Text 5 from the Start menu and open a project folder with File > Open Folder.
3. Open the command palette with Ctrl+Shift+P and type "Install Package Control" to enable the plugin ecosystem.
4. Create a new file with Ctrl+N, type a few lines, and save it with Ctrl+S to confirm the editor writes to disk.
5. Place multiple cursors by holding Ctrl and clicking several spots, then type a character to confirm multi-caret editing works.
6. Reopen the editor to verify your unsaved buffers and last project are restored automatically.

## Common Tasks

**Rename a symbol across a file.** Place the cursor on the word, press Ctrl+Shift+L to select every occurrence, and type the replacement. All matches update at once.

**Jump to a file by partial name.** Press Ctrl+P and type a few letters of the filename. The fuzzy matcher shows candidates and Enter opens the top result.

**Compare two files side by side.** Open both files, then use View > Layout > Columns: 2 and drag each tab into a pane. Edits in one pane stay independent of the other.

**Run a build on the current file.** Open Tools > Build System and pick the language, then press Ctrl+B. Output appears in the built-in panel at the bottom of the window.

## FAQ

### Does Sublime Text 5 support plugins written in other languages?

The plugin API is Python-based, and most community packages on Package Control are written in Python. Language servers for other languages are reached through the LSP package rather than native plugin bindings.

### Can I use Sublime Text 5 without a mouse?

Yes. Nearly every action, including file open, project switch, plugin commands, and settings changes, is reachable through the command palette or a default key binding. The mouse is optional for most editing work.

### How does GPU rendering affect battery life on a laptop?

GPU rendering reduces CPU load during scrolling and animation, which usually helps battery life on modern hardware. On older integrated graphics you can disable it in Settings if you notice unusual power draw.

### What happens to unsaved files if the editor crashes?

Sublime Text 5 keeps a session backup of unsaved buffers and restores them on the next launch. A dialog lists the recovered files so you can save or discard each one.

## Notes

Sublime Text is a trademark of Sublime HQ Pty Ltd. This page is an independent description of the Windows release and is not affiliated with or endorsed by Sublime HQ. Feature availability and system behavior may vary by version and installed packages.