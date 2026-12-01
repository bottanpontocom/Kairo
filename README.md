# Kairo

Kairo is a local-first desktop priority list built with Rust and egui. Its
tall, narrow window keeps your daily tasks alongside your workspace.

## Install on Windows

Download `Kairo-Setup-<version>.exe` from the
[Releases page](https://github.com/bottanpontocom/kairo/releases) and run it.
The installer installs for the current user without administrator privileges,
adds a Start Menu shortcut, and offers an optional desktop shortcut and
post-install launch.

## Use

Create a new JSON list or open an existing one, then switch between lists using
tabs. Enter a task and press Enter or click `+`. Click task text to edit it,
check it off, or delete it. Drag the handle to reorder tasks, use Alt+Up/Down,
or right-click a task for priority and recurring-task actions. The first task
has the highest priority; completed tasks remain visible for the rest of the
day.

When the local date advances, unfinished non-recurring tasks become suggestions
that can be added back or dismissed, and completed non-recurring tasks are
removed. Recurring tasks remain in the list and become unchecked for the new
day. Suggestions persist until added back or dismissed.

Settings control the accent color, language (automatic, English, or Brazilian
Portuguese), default folder, and linked files. Automatic language selection uses
Brazilian Portuguese for Portuguese system locales and English otherwise.

## Storage

Each list is stored in one JSON file, updated atomically without daily
archives. The default folder for new lists is `Kairo` in the OS Documents
directory; list files can also be opened from other locations. Settings,
including open tabs, are stored in the OS configuration directory under
`Kairo/config.json` (`%APPDATA%\Kairo\config.json` on Windows).

## Build from source

Install Rust and the platform build prerequisites for
[eframe](https://github.com/emilk/egui/tree/master/crates/eframe), then run:

```shell
cargo run --release --locked
```

To build the standalone executable and run tests:

```shell
cargo build --release --locked
cargo test --locked
```

On Windows the executable is `target\release\kairo.exe`. Use `--open PATH`
to open a list at launch; the option can be repeated. The legacy `--stream1`
and `--stream2` options are also supported. Run with `--help` for the
available options.

### Build the Windows installer

After building the release executable, install Inno Setup 6 and run:

```powershell
& "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" installer\kairo.iss
```

The installer is written to `installer\Output`. Pass
`/DAppVersion=1.2.3` before the script path to set its version; otherwise it
defaults to `0.1.0`. Pushing a `v*` tag runs the release workflow, which tests
and builds Kairo, creates the installer using the tag version without `v`,
and uploads it to the GitHub Release.

JetBrains Mono and IBM Plex Sans are embedded in the executable and distributed
under their respective SIL Open Font Licenses in `assets`.
