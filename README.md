# Velterm

**A lightweight native-rendered SSH terminal built with Tauri and Rust.**

Tagline: *"No xterm.js. No chromium poison. Just pixels."*

Target: **~40MB RAM class** terminal emulator, built on native Rust terminal engine.

---

## Features

- **Native Rendering** — Terminal rendered in Rust as RGBA bitmaps. Frontend only paints pixels.
- **No xterm.js** — Zero JavaScript terminal emulation. All ANSI parsing in Rust via alacritty_terminal.
- **SSH via russh** — Pure Rust async SSH2 client. Password and key authentication.
- **Dirty Rect Rendering** — Only changed regions are re-rendered. Efficient partial updates.
- **~40MB RAM** — Optimized for minimal memory footprint.
- **Multiplatform** — Windows, macOS, Linux, Android, iOS (via Tauri v2).

---

## Architecture

```
[Keyboard/Mouse Input] → Rust Input Translator → russh SSH → alacritty_terminal
                                                                  ↓
Frontend Canvas ← RGBA Frame ← Rust Renderer ← Grid Damage Tracking
```

**Frontend is a "dumb display":**
- Receives RGBA bitmap frames from Rust
- Captures keyboard/mouse and sends to Rust
- NO ANSI parsing, NO terminal emulation, NO DOM text rendering

---

## Quick Start

### Prerequisites

- Rust 1.70+
- Node.js 18+ (for building with tauri-cli)

### Build

```bash
git clone https://github.com/mcpe500/velterm.git
cd velterm/src-tauri
cargo build --release
```

### Run

```bash
# Development
cargo tauri dev

# Production build
cargo tauri build
```

---

## Keyboard Shortcuts

| Action | Keys |
|--------|------|
| Copy selection | `Ctrl+Shift+C` or right-click |
| Paste | `Ctrl+Shift+V` |
| Scroll up/down | Mouse wheel |
| Mobile toolbar | Auto-shows on touch devices |

---

## Configuration

Connection settings stored locally. Future releases will support config file.

---

## Memory Usage

Target class: **30-40 MB** single-session idle on desktop.

| Component | Typical |
|-----------|---------|
| WebView (OS) | 20-25 MB |
| Rust core | 3-5 MB |
| Terminal grid + scrollback | 2-4 MB |
| Glyph cache | 2-3 MB |
| Framebuffer | ~4-8 MB |

Actual usage varies by platform and WebView implementation.

---

## Tech Stack

| Layer | Technology |
|-------|------------|
| App shell | Tauri v2 |
| SSH | russh 0.45 |
| Terminal | alacritty_terminal 0.23 |
| Font rasterization | crossfont |
| Renderer | Custom Rust RGBA |
| Frontend | Vanilla HTML/JS/CSS |

---

## Why Velterm?

Most terminal emulators rely on xterm.js or similar JS libraries, which bring significant overhead:

- Large JS bundle (~1MB+ minified)
- DOM-based text rendering
- Memory-heavy terminal state in JS

Velterm takes a different approach: **everything happens in Rust**. The frontend is just a canvas that paints pre-rendered pixels.

---

## Status

Early development. MVP phases:

- [x] Rust bitmap render proof-of-concept
- [x] alacritty_terminal integration  
- [x] SSH session management
- [ ] Full UX parity with xterm.js
- [ ] Mobile toolbar and touch support
- [ ] 40MB performance optimization
- [ ] Mobile builds (Android/iOS)

---

## License

MIT

---

**Repo:** https://github.com/mcpe500/velterm  
**Author:** Ivan Santoso