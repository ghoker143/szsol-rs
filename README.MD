# 🀄 SZSOL-RS

[![AUR version](https://img.shields.io/aur/version/szsol-rs)](https://aur.archlinux.org/packages/szsol-rs/)

A **SHENZHEN I/O Solitaire** clone written in Rust.

Inspired by [usrshare/szsol](https://github.com/usrshare/szsol).

## ✨ Features

- 🖥️ **TUI** — default mode, supports keyboard *and* mouse
- 🃏 Full solitaire gameplay matching the original SHENZHEN I/O rules
- ⏪ Undo support (up to 64 steps)
- 🎲 Reproducible games via optional seed (`szsol <seed>`)
- 🧠 **Built-in A\* Solver** — finds a winning line, or confirms a stuck board
- 💾 Auto-save & resume — picks up right where you left off
- 🏆 Persistent win counter with escalating job titles

[![asciicast](https://asciinema.org/a/LuC3KwworFvC2nm4.svg)](https://asciinema.org/a/LuC3KwworFvC2nm4)

## 🚀 Getting Started

### Build & Run

```bash
cargo build --release
cargo run                  # random game (TUI, default)
cargo run -- 42            # seeded game
cargo run -- --cli         # interactive CLI, also accepts piped commands
```

## 🎮 Controls (TUI)

### Keyboard

| Key | Action |
|-----|--------|
| `q w e r t y u i` | Select a tableau column |
| Same key again | Grow selection up the ordered stack |
| `1 2 3` | Select / target a free cell |
| Destination key | Move selected card(s) |
| `Enter` | Send selected card to foundation |
| `Esc` | Cancel selection |
| `D` → `r`/`g`/`b` | Merge dragons by suit |
| `Z` | Undo |
| `N` | New game |
| `?` | Toggle help overlay |
| `Ctrl-C` | Quit |

### Mouse

Click a column, free cell, or foundation to select and move cards. The help overlay (`?`) has the full reference.

## 🖨️ CLI Mode

Type a source and destination, then press Enter. Columns are `0` through `7`, free cells are `a`, `b`, `c`, and `f` sends a card to its foundation. The flower slot is labeled `FL`.

| Input | Action |
|---|---|
| `35` or `3 5` | Move the exposed card from column 3 to column 5 |
| `3a`, `a5` | Store a card in A or move it back to a column |
| `3f`, `af` | Send a card to its foundation |
| `3+2 5`, `3*5` | Move two cards or the longest legal stack to column 5 |
| `d` | Preview dragon progress. Completed sets appear as `[R+]`, `[G+]` or `[B+]` in a locked cell |
| `dr`, `dg`, `db` | Merge red, green or black dragons |
| `u`, `s`, `n`, `q`, `?` | Undo, solve, new game, quit, help |

Tab and Shift-Tab cycle through completions. Enter accepts a unique move for a selected source. Type a column number such as `3` or `3+`, then press Up/Down to grow or shrink the stack. Only the uppermost selected card blinks. On an empty prompt, Up/Down browse history and Left/Right select a pile. When navigating with arrows, press Space to choose a destination, then Left/Right and Enter to move. Esc cancels a completion or selection.

The solver prints the same short moves you can type at the prompt. Pipes, dumb terminals and windows too small for the board use line input without live previews. The CLI adapts to 256-color and basic terminals. Set `NO_COLOR=1` to disable the palette.

## 🗺️ Roadmap

| Version | Milestone |
| ------- | --------- |
| **0.1.0** | ✅ Playable CLI game |
| **0.2.0** | 📂 Save files & win counter |
| **0.3.0** | 🧠 Solver |
| **0.7.0** | 🖥️ TUI |
| **1.0.0** | 🖥️ Animation in TUI |
| **1.5.0** | 🏎️ Multiplayer speed race *(maybe )* |

## 📜 License

This project is licensed under the **GNU General Public License v3.0 (GPLv3)**.

**Relicensing Notice:** As the sole developer and copyright holder of this project, I have officially transitioned the licensing from MIT to **GPLv3** effective [March 6, 2026]. 

I hereby re-license all previous contributions and the entire git history of this repository under the terms of GPLv3. Any further distribution, modification, or use of this codebase must comply with the GPLv3 requirements.
