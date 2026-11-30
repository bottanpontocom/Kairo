# Kairo

<<<<<<< HEAD
A small, local-first desktop priority list with two independent streams.

## Run

Install Rust and the platform build prerequisites for [eframe](https://github.com/emilk/egui/tree/master/crates/eframe), then:

```shell
cargo run --release
```

Or build the standalone executable with `cargo build --release`. Override either stream for the current launch with:

```shell
cargo run --release -- --stream1 "C:\Kairo\first.json" --stream2 "C:\Kairo\second.json"
```

Paths can also be edited in Settings, along with the accent color. Saving settings persists the displayed paths, including any CLI overrides. By default, data is stored in the OS local data directory under `Kairo`, and settings in the OS configuration directory under `Kairo/config.json`. On Windows these are normally `%LOCALAPPDATA%\Kairo` and `%APPDATA%\Kairo\config.json`.

## Use

Enter a task and press Enter; click its text to edit it, check it off, or delete it. Drag the handle to reorder, or select a task and press Alt+Up/Down. The first task has the highest priority. Completed tasks remain visible for the rest of the day.

When the local date advances, unfinished tasks become suggestions; completed tasks are removed. Suggestions persist until added back or dismissed. Each stream has exactly one JSON state file, updated atomically; there are no daily archives. Load and save errors appear in the app, and unreadable files are not overwritten. If a save fails, use Retry before changing stream paths.

The interface selects Brazilian Portuguese for Portuguese system locales and English otherwise. JetBrains Mono and IBM Plex Sans are bundled under their respective SIL Open Font Licenses in `assets`.

## Test

```shell
cargo test
```
=======
A lightweight, minimalist, tall-and-narrow desktop application for daily priority task execution backed by two independent JSON state files. Built around focused daily planning: start each morning with a clean slate ordered from highest (top) to lowest (bottom) priority, while unfinished tasks from yesterday appear as ghostly suggestions you can promote or dismiss.

## Features

- **Tall-Strip Desktop UI:** Narrow vertical layout designed to sit cleanly beside your workspace without visual clutter.
- **Two Independent JSON Streams:** Switch effortlessly between two separate daily lists (for example, `work` and `personal`), each stored in its own JSON file with no daily snapshot archives.
- **Today-Only Priority & Drag-and-Drop:** Order tasks manually from highest (top) to lowest (bottom) priority using pointer drag-and-drop with a visual drop indicator (plus `Alt+Up` / `Alt+Down` keyboard support). Completed tasks stay visible throughout the day.
- **Daily Rollover & Ghostly Suggestions:** When the local date advances, unchecked tasks from the previous day become ghostly suggestions (`+ Add` to promote into today's list, or `×` to dismiss), while checked tasks are dropped and today's active list starts fresh.
- **System Locale (`pt-BR` & `en`):** Automatically detects the system locale on startup (`pt-BR` or `en`), with centralized translations.
- **Graphite + Configurable Accent Theme:** Dark graphite surfaces with crisp white/off-white text and icons, paired with a configurable accent color.
- **Typography:** **JetBrains Mono** for UI and task items, paired with **IBM Plex Sans** for prominent headings.
- **Atomic File Persistence:** Saves changes safely using temp-file write + flush + rename so state files stay intact.
- **Thin Bottom Bar:** Features a GitHub button on the left (`https://github.com/bottanpontocom`) and `bottanpontocom` on the right.

## Storage Format

Each stream maintains a single JSON file updated in place (no historical daily archive files):

```json
{
  "date": "2026-11-30",
  "tasks": [
    { "text": "Ship Kairo MVP", "done": false },
    { "text": "Morning coffee", "done": true }
  ],
  "ghosts": [
    "Refactor config loader"
  ]
}
>>>>>>> 40a9cfb992a72b38f60fbed9d5c4b8138aa36395
