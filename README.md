# Kairo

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
