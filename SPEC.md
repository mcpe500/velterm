# Velterm — Technical Specification

**Version:** 0.1.0  
**Target:** ~40MB RAM class SSH terminal, no xterm.js  
**Stack:** Tauri v2 + Rust + alacritty_terminal + russh  

---

## 1. Overview

Velterm is a lightweight native-rendered SSH terminal built with Tauri v2 and Rust. It avoids "chromium poison" by having NO xterm.js, NO JS terminal emulation, and NO DOM-based text rendering. The frontend only paints RGBA bitmap frames from Rust to a canvas element.

**Key principle:** All terminal logic (ANSI parsing, grid state, SSH, rendering) lives in Rust. The frontend is a "dumb display" that captures input and renders pixels.

---

## 2. Architecture

```
+------------------------------------------------------------+
|                    FRONTEND (Tauri WebView)                 |
|  Canvas only receives RGBA bitmap frames from Rust          |
|  Frontend captures keyboard/mouse → sends to Rust           |
+---------------------------+--------------------------------+
                            | Tauri IPC (JSON + Binary)
+---------------------------v--------------------------------+
|                    RUST BACKEND                             |
|                                                            |
|  +-------------+    +----------------+    +-------------+  |
|  | russh SSH   | -> | alacritty_     | -> | RGBA        |  |
|  | Client      |    | terminal       |    | Renderer    |  |
|  | (async)     |    | (grid/parser)  |    | (dirty rect)|  |
|  +-------------+    +----------------+    +-------------+  |
|        |                   |                    |          |
|        +-------------------+--------------------+          |
|                        Session Manager                      |
+------------------------------------------------------------+
```

### Key constraints

- NO xterm.js or any JS terminal emulator
- NO DOM cell rendering
- NO ANSI parsing in frontend
- NO framework JS (React/Vue/Svelte banned for MVP)
- Frontend JS budget: < 20 KB

---

## 3. Tech Stack

| Component | Technology | Reason |
|-----------|------------|--------|
| App shell | Tauri v2 | Native WebView, mobile support, small binary |
| SSH engine | `russh` 0.45+ | Pure Rust async SSH |
| Terminal engine | `alacritty_terminal` 0.23+ | Battle-tested VTE parser |
| Renderer | crossfont + custom RGBA | Native font rasterization |
| Async runtime | tokio 1.36+ | Required by russh |
| Frontend | Vanilla HTML/JS/CSS | No framework bloat |

---

## 4. Memory Budget — 40MB Target

| Component | Budget | Notes |
|-----------|--------|-------|
| WebView baseline | 20-25 MB | OS-dependent, unavoidable |
| Rust core + SSH | 3-5 MB | Target |
| alacritty grid + scrollback | 2-4 MB | 2000 lines default |
| Glyph cache (LRU, 2000 entries) | 2-3 MB | ASCII + common symbols |
| RGBA framebuffer (1080p) | ~8 MB | Full HD |
| SSH buffers | < 1 MB | Normal use |

**Target: 30-40 MB single-session idle on desktop.**

Rules:
- Scrollback default: 2000 lines (configurable)
- Glyph cache hard cap: 2000 entries
- Frame queue max: 1
- No base64 in hot path

---

## 5. Module Structure

### src-tauri/src/terminal/

| File | Responsibility |
|------|----------------|
| `mod.rs` | `Terminal` struct wrapping alacritty_terminal |
| `damage.rs` | `DamageTracker`, dirty row tracking |
| `selection.rs` | `SelectionState`, anchor/focus, modes |
| `scrollback.rs` | Ring buffer for history lines |
| `modes.rs` | Input mode, mouse mode enums |

### src-tauri/src/ssh/

| File | Responsibility |
|------|----------------|
| `mod.rs` | `Session`, `SshConfig`, `SshError` |
| `session.rs` | russh Handle, async connect/disconnect |
| `auth.rs` | `AuthMethod`, password/key auth |
| `channel.rs` | Channel management, PTY request |
| `known_hosts.rs` | Host key verification |

### src-tauri/src/renderer/

| File | Responsibility |
|------|----------------|
| `mod.rs` | `Renderer` struct |
| `framebuffer.rs` | RGBA buffer management |
| `font.rs` | Font loading, cell metrics |
| `glyph_cache.rs` | LRU glyph cache |
| `color.rs` | Color palette, true color |
| `frame_transport.rs` | Frame encoding (raw RGBA, dirty rects) |

### src-tauri/src/input/

| File | Responsibility |
|------|----------------|
| `mod.rs` | Input router |
| `key_translate.rs` | KeyEvent → ANSI escape sequences |
| `mouse_translate.rs` | Mouse events → X10/SGR sequences |
| `paste.rs` | Bracketed paste handling |

### src-tauri/src/commands/

Tauri IPC command handlers.

### src-tauri/src/platform/

Platform-specific: clipboard, mobile helpers.

---

## 6. Frontend Specification

### HTML (index.html)

- Single canvas element
- Hidden input for mobile keyboard
- Connect form sidebar
- Mobile toolbar

### JavaScript (app.js)

**ONLY does:**
- Receives `terminal:frame` event with RGBA data → paints to canvas
- Captures keydown → invokes `input_key`
- Captures pointer events → invokes `input_mouse`
- Clipboard read/write → invokes `input_paste` / `copy_selection`

**NEVER does:**
- ANSI parsing
- Terminal emulation
- Text layout
- Grid management

### CSS (styles.css)

- Dark terminal theme
- Mobile-friendly toolbar
- Minimal sidebar

---

## 7. Tauri Command Contract

```rust
// SSH
ssh_connect(host, port, username, auth: AuthRequest, cols, rows, widthPx, heightPx) -> SessionId
ssh_disconnect(sessionId) -> ()

// Input
input_key(sessionId, key, code, ctrl, alt, shift, meta, repeat) -> ()
input_text(sessionId, text) -> ()
input_mouse(sessionId, event, button, xPx, yPx, ctrl, shift, alt) -> ()
input_scroll(sessionId, deltaX, deltaY) -> ()
input_paste(sessionId, text) -> ()

// Selection
copy_selection(sessionId) -> String

// Resize
resize_terminal(sessionId, cols, rows, widthPx, heightPx) -> ()

// Info
host_info() -> HostInfo
get_cell_metrics() -> CellMetrics
```

---

## 8. Event Contract

Rust emits:

```rust
terminal:frame    // { seq, width, height, data: Uint8Array }
terminal:status   // { connected, host }
terminal:connected // { success, error, id }
terminal:disconnected
terminal:title    // String
terminal:bell
terminal:error    // String
```

---

## 9. Rendering Pipeline

1. SSH data → russh channel
2. Bytes → alacritty_terminal (VTE parse, grid update)
3. Grid damage tracked → dirty rows marked
4. Renderer reads only dirty rows
5. crossfont rasterizes glyphs to atlas
6. RGBA framebuffer updated for dirty rows
7. Frame emitted via Tauri event (raw RGBA, no base64)
8. Frontend canvas paints via `putImageData`

**Optimization:** Only dirty rows rendered per frame. Full frame only on resize.

---

## 10. Selection & Copy

1. Mouse drag: frontend sends `pointermove` coordinates
2. Rust converts pixel → cell coordinate
3. Rust tracks selection state (anchor, focus, mode)
4. Selection rendered as inverted colors in RGBA buffer
5. On copy: Rust extracts text from grid → returns String
6. Frontend writes to OS clipboard

---

## 11. MVP Roadmap

| Phase | Goal |
|-------|------|
| 0.1 | Rust bitmap render proof-of-concept |
| 0.2 | alacritty_terminal with test ANSI bytes |
| 0.3 | russh SSH interactive shell |
| 0.4 | Full xterm-like UX (copy/paste/selection/scrollback) |
| 0.5 | 40MB performance pass |
| 0.6 | Mobile support |

---

## 12. File Structure

```
velterm/
├── src/
│   ├── index.html       # Main HTML
│   ├── styles.css       # Styles
│   └── app.js           # Minimal canvas + input handler
├── src-tauri/
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   └── src/
│       ├── main.rs
│       ├── lib.rs
│       ├── terminal/
│       ├── ssh/
│       ├── renderer/
│       ├── input/
│       ├── commands/
│       └── platform/
├── SPEC.md
├── README.md
└── AGENTS.md
```

---

## 13. Dependencies

```toml
tauri = "2"
alacritty_terminal = "0.23"
russh = "0.45"
russh-keys = "0.45"
tokio = { version = "1.36", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
thiserror = "1.0"
parking_lot = "0.12"
```

---

## 14. Risks & Mitigations

| Risk | Mitigation |
|------|------------|
| WebView baseline > 25MB | Target 40MB class, not guaranteed |
| RGBA transfer cost | Dirty rect, frame dropping, raw binary |
| Font complexity | MVP: monospace only, no ligatures |
| No xterm.js = complex reimplementation | Use alacritty_terminal for core semantics |