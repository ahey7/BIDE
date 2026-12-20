# BIDE — Batch Integrated Development Environment (Rust)

A Rust rewrite of the original Python/Tkinter BIDE, with a fully redesigned icon set.
Built with [egui/eframe](https://github.com/emilk/egui) — one self-contained `BIDE.exe`, no Python needed.

## Features
Same as the original: New / Open / Save / Save As / Print, Cut/Copy/Paste, Undo/Redo,
Find & Replace (with highlight + match case), Run (F5), Terminal (Ctrl+R), Clear All,
Delete File, Zoom (Ctrl +/-/0), Light & Dark themes, Commands + Shortcut Keys + About windows.
Settings are stored in `BIDE.ini` next to the exe (same format as before).

## Build the .exe on GitHub (no local setup)
1. Create a new GitHub repo and push this folder to it.
2. Open the **Actions** tab → **Build BIDE.exe** runs automatically on every push.
3. Download `BIDE-windows-x64` from the finished run's **Artifacts**.
4. For a public download: `git tag v1.0.0 && git push origin v1.0.0` — a Release with `BIDE-windows-x64.zip` is created.

## Build locally (Windows)
```
cargo build --release
```
Output: `target/release/BIDE.exe` (keep `BIDE.ini` beside it).

## Icons
`make_icons.py` (Python + Pillow) regenerates every icon in `assets/icons/` and the app icon
`assets/BIDE.ico`. Edit colours/shapes there and re-run `python make_icons.py`.
