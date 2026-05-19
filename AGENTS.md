# Velterm - Agent Instructions

This directory contains the Velterm project. Agents should treat this file as the canonical operating contract for development tasks.

## Project Overview

Velterm is a Tauri-based terminal emulator with SSH client support. It uses alacritty_terminal for VT100/xterm emulation and russh for SSH connections.

## Core Principle

Every non-trivial task follows the spec-driven workflow:

```text
task -> research -> numbered spec -> implementation plan -> code changes -> validation -> handoff
```

## Directory Structure

```
velterm/
├── src/                      # Web frontend
│   ├── index.html            # Main HTML entry
│   ├── styles.css            # Terminal styling
│   ├── font-metrics.js       # Font measurement
│   └── parser.js             # Escape sequence parsing
├── src-tauri/
│   ├── Cargo.toml            # Rust dependencies
│   └── src/
│       ├── lib.rs            # Main app setup, state management
│       ├── terminal/         # Terminal emulation (alacritty wrapper)
│       │   ├── mod.rs        # Terminal, Cell, Size, DamageRegion
│       │   ├── damage.rs     # Damage tracking
│       │   ├── selection.rs  # Selection handling
│       │   ├── scrollback.rs # Scrollback buffer
│       │   └── modes.rs      # Input modes
│       ├── ssh/              # SSH client (russh-based)
│       ├── renderer/        # Framebuffer rendering
│       ├── input/           # Key/mouse handling
│       ├── commands/        # Tauri command handlers
│       └── platform/        # Platform-specific code
├── SPEC.md                   # Full technical specification
├── README.md                # User documentation
└── AGENTS.md                # This file
```

## Language Rule

Use the user's prompt language for specs and documentation. If the user mixes languages, preserve that mix.

## SPEC Workflow

Triggered by: `spec <task>`, `create spec`, or task descriptions.

1. Read SPEC.md and relevant source files
2. Search existing specs, wiki pages, and handoffs
3. Identify affected components and patterns
4. Allocate next spec number
5. Write spec with sections:
   - Task/Prompt
   - Codebase Overview
   - Logic Changes
   - Code Changes
   - Pseudocode
   - Test Plan
   - Graph Plan
   - Review Checklist
6. Update component pages if needed
7. Run validation
8. Append to log

## IMPLEMENT Workflow

Triggered by: `implement <spec-id>`

1. Read target spec fully
2. Read related source files
3. Apply only changes traceable to spec
4. Validate with tests
5. Update spec status
6. Rebuild graph if relationships changed
7. Write handoff if session changed materially

## Validation Commands

```bash
cargo check              # Rust type checking
cargo test               # Unit tests
cargo tauri build        # Build release binary
cargo clippy             # Linting
```

## Code Patterns

### Terminal Usage

```rust
use velterm::terminal::{Terminal, Size};

let mut term = Terminal::new(80, 24);
term.write(b"hello world\n");
let damage = term.take_damage();
```

### SSH Session

```rust
use velterm::ssh::{Session, Config};

let config = Config {
    host: "example.com".into(),
    port: 22,
    user: "user".into(),
    auth: Auth::None,
};
let session = Session::connect(config).await?;
```

### State Management

```rust
pub struct VeltermState {
    pub terminal: Arc<Mutex<Option<Terminal>>>,
    pub ssh_session: Arc<Mutex<Option<ssh::Session>>>,
}
```

## Artifact Policy

- Do not commit secrets or credentials
- Do not auto-renumber existing specs
- Generated files may be regenerated
- SSH keys must have correct permissions (600)

## Handoff Rules

Write handoff when:
- Session ends materially
- Work spans multiple sessions
- Context must transfer to another agent

Include:
- Specs created/changed
- Files modified
- Validation performed
- Open questions
- Next steps