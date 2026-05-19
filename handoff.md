# Handoff — Velterm Initial Setup

**Date:** 2026-05-19  
**Project:** mcpe500/velterm  
**Session:** Initial project creation and spec implementation  

---

## Summary

Created Velterm project — a lightweight native-rendered SSH terminal using Tauri v2 + Rust. Key principle: NO xterm.js, NO JS terminal emulation, NO DOM text rendering. Frontend only receives RGBA bitmap frames from Rust and paints to canvas.

---

## Specs Created

| ID | Status |
|----|--------|
| SPEC.md | Complete — Full technical specification |

---

## Files Created

### Root
- `SPEC.md` — Technical specification (8.4 KB)
- `README.md` — User documentation (3.2 KB)
- `AGENTS.md` — Agent instructions

### src-tauri/
- `Cargo.toml` — Tauri v2, alacritty_terminal 0.23, russh 0.45, tokio 1.36
- `tauri.conf.json` — Tauri v2 config
- `src/main.rs` — Entry point
- `src/lib.rs` — App setup, VeltermState, command handlers

### src-tauri/src/terminal/
- `mod.rs` — Terminal struct wrapping alacritty_terminal
- `damage.rs` — DamageTracker, dirty row tracking
- `selection.rs` — SelectionState, SelectionMode
- `scrollback.rs` — Ring buffer, 2000 lines default
- `modes.rs` — InputMode, MouseMode

### src-tauri/src/ssh/
- `mod.rs` — Session, SshConfig, SshError
- `session.rs` — russh Handle, async connect/disconnect
- `auth.rs` — AuthMethod (password/key)
- `channel.rs` — Channel management, PTY
- `known_hosts.rs` — Host key verification

### src-tauri/src/renderer/
- `mod.rs` — Renderer struct
- `framebuffer.rs` — RGBA buffer
- `font.rs` — Font loading, metrics
- `glyph_cache.rs` — LRU cache, 2000 entry cap
- `color.rs` — Color palette
- `frame_transport.rs` — Frame encoding

### src-tauri/src/input/
- `mod.rs` — Input router
- `key_translate.rs` — KeyEvent → ANSI escape
- `mouse_translate.rs` — Mouse → X10/SGR sequences
- `paste.rs` — Bracketed paste

### src-tauri/src/commands/
- `mod.rs` — Command exports
- `ssh.rs` — ssh_connect, ssh_disconnect
- `input.rs` — input_key, input_text, input_mouse, input_scroll, input_paste
- `selection.rs` — copy_selection
- `resize.rs` — resize_terminal
- `host.rs` — host_info, get_cell_metrics

### src-tauri/src/platform/
- `mod.rs`
- `clipboard.rs`
- `mobile.rs`

### src/ (Frontend)
- `index.html` — Canvas + connect form + mobile toolbar
- `styles.css` — Dark theme, terminal styling
- `app.js` — Minimal JS: receive frame → paint canvas, capture input → invoke Rust

---

## Architecture Notes

**Frontend is intentionally minimal:**
- ~400 lines of JS total
- NO terminal emulation logic
- Only: canvas paint, keyboard/mouse capture, clipboard

**Rust backend handles:**
- alacritty_terminal (VTE parsing, grid state, scrollback)
- russh (SSH connection, auth, PTY)
- crossfont (font rasterization)
- RGBA frame rendering with dirty rect tracking

---

## Validation

```bash
cargo check  # Type checking (TIMEOUT on Termux — too slow)
```

Note: `cargo check` times out on Termux/Android due to compilation limits. Build on desktop.

---

## Open Questions

1. Tauri v2 mobile API changes — may need updates to `lib.rs` for mobile builds
2. russh async API — session.rs has placeholder connection code
3. crossfont integration — renderer needs implementation
4. Frame transport — raw RGBA vs LZ4 compression TBD

---

## Next Steps

1. Implement crossfont glyph cache and RGBA renderer
2. Wire up russh → alacritty_terminal pipeline
3. Test SSH connection end-to-end
4. Implement mobile toolbar and touch selection
5. Memory profiling and 40MB optimization pass