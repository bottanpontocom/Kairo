# Kairo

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
