# 3D Tic-Tac-Toe

> A modern implementation of 3D Tic-Tac-Toe with Rust backend and interactive web visualization

<div align="center">

[![Rust](https://img.shields.io/badge/Rust-1.70+-orange.svg)](https://www.rust-lang.org/)
[![WebAssembly](https://img.shields.io/badge/WebAssembly-enabled-blue.svg)](https://webassembly.org/)
[![Three.js](https://img.shields.io/badge/Three.js-r128-green.svg)](https://threejs.org/)

</div>

## Overview

A **3D Tic-Tac-Toe** game with two interfaces:
- **🎮 WebAssembly UI**: Interactive 3D visualization in browser with Three.js
- **💻 CLI version**: Terminal-based interface

The game is played on a **3×3×3 cube** (27 cells) with the **center position marked as invalid**, resulting in 26 playable positions.

## Features

### Core Gameplay
- **3D Board Structure**: Three layers (`X`, `Y`, `Z`) stacked vertically, each 3×3
- **Invalid Center**: Middle cell of middle layer (`YB2`) is unplayable
- **49 Possible Winning Lines**: Traditional rows, columns, diagonals, plus 3D diagonals
- **Optimized Win Detection**: O(1) win checking using HashMap-based potential win tracking

### Game Modes
| Mode | Description |
|------|-------------|
| **vs AI** | Play against an AI opponent (2 players) |
| **2 Players** | Local multiplayer with optional auto-blocking |
| **3 Players** | Three players with △ controlled by AI |
| **4 Players** | Four players with △ and □ controlled by AI |

### Interactive Features (Web UI)
- 🖱️ **Mouse Controls**: Rotate, zoom, and pan the 3D board
- 🎯 **Click-to-Move**: Click cells directly or enter coordinates
- 🏆 **Win Animation**: Highlighted winning line with visual effects
- ⚡ **Real-time Updates**: Instant game state synchronization
- 🎨 **Color-coded Players**: Distinct colors for each player

### Technical Features
- **Rust Core**: High-performance game logic
- **WebAssembly**: Near-native speed in the browser
- **Zero-copy Communication**: Efficient JS ↔ WASM data transfer
- **Modular Architecture**: Clean separation of concerns

## Table of Contents

- [Requirements](#requirements)
- [Quick Start](#quick-start)
- [WebAssembly UI Version](#webassembly-ui-version)
- [CLI Version](#cli-version)
- [Project Structure](#project-structure)
- [Architecture](#architecture)
- [Development](#development)
- [Future Enhancements](#future-enhancements)

## Requirements

### Essential
- **Rust 1.70+** (stable) and **Cargo**  
  Install via [rustup.rs](https://rustup.rs)
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```

### For WebAssembly Build
- **wasm-pack**: WASM build tool
  ```bash
  cargo install wasm-pack
  ```
- **WASM target**: 
  ```bash
  rustup target add wasm32-unknown-unknown
  ```

### For Web Server (Optional)
Choose one:
- **Node.js** (recommended)
- **Python 3** (built-in http.server)
- **PowerShell** (Windows)

## Quick Start

```bash
# 1. Clone and navigate to project
cd tic_tac_toe_with_WASM_rust_backend

# 2. Build WASM package
wasm-pack build --target web

# 3. Start web server (choose one):
node server.js                    # Node.js
# or
python -m http.server 8080       # Python
# or
powershell -File server.ps1      # PowerShell (Windows)

# 4. Open browser to http://localhost:8080

# For CLI version:
cargo run --bin cli
```

---

## WebAssembly UI Version

### Build Process

```bash
wasm-pack build --target web
```

This generates the `pkg/` directory with:

| File | Purpose |
|------|---------|
| `xkaitest.js` | JavaScript bindings and glue code |
| `xkaitest_bg.wasm` | Compiled WebAssembly binary |
| `*.d.ts` | TypeScript type definitions |
| `package.json` | NPM package metadata |

### Running the Web UI

Choose your preferred method:

#### 🟢 Node.js (Recommended)
```bash
node server.js
# Open http://localhost:8080
```

#### 🔵 PowerShell (Windows)
```powershell
powershell -File server.ps1
# Open http://localhost:8080
```

#### 🟡 Python
```bash
python -m http.server 8080
# Open http://localhost:8080/3d_tic_tac_toe.html
```

### How to Play

#### Mouse Controls
| Action | Control |
|--------|---------|
| **Rotate Board** | Left-click + drag |
| **Zoom** | Scroll wheel |
| **Pan View** | Right-click + drag |
| **Make Move** | Click on empty cell |

#### Keyboard Input
Enter coordinates in format: `LayerRowCol`

**Examples:**
- `XA1` → Layer X, Row A, Column 1 (top-left of top layer)
- `YB2` → **Invalid** (center position)
- `ZC3` → Layer Z, Row C, Column 3 (bottom-right of bottom layer)

**Coordinate System:**
```
Layers: X (top) → Y (middle) → Z (bottom)
Rows:   A (top) → B (middle) → C (bottom)
Cols:   1 (left) → 2 (center) → 3 (right)
```

#### UI Features
- **Game Mode Selector**: Switch between AI, 2/3/4 player modes
- **Auto-block Toggle**: Enable automatic blocking in 2-player mode
- **Reset Game**: Start new game with same mode
- **Reset View**: Return camera to default position

---

## CLI Version

### ✨ Now with Full Feature Parity!

The CLI version now uses the **same game engine** as the Web UI, giving you:
- ✅ **Win Detection**: All 49 possible winning lines
- ✅ **Draw Detection**: Automatic game-over when board is full
- ✅ **Winning Line Display**: Shows which positions won
- ✅ **Same Rules**: Identical behavior to Web version

### Running

```bash
cargo run --bin cli
```

### Terminal Interface

The CLI displays all three layers horizontally:

```
3D Tic-Tac-Toe Board (Layers displayed horizontally)
=====================================================
     Layer 1 (X)        Layer 2 (Y)        Layer 3 (Z)
       1 | 2 | 3          1 | 2 | 3          1 | 2 | 3

A      X |   |            |   |            O |   |
       ---+---+---        ---+---+---        ---+---+---
B        | O |              | * |            |   | X
       ---+---+---        ---+---+---        ---+---+---
C        |   |            |   |   |          |   |   

* = Invalid position (center of middle board)

🎉 Player X WINS! 🎉
Winning line: XA1  YB2  ZC3
```

### Gameplay

**Input Format:** `LayerRowCol` (3 characters, no spaces)

**Valid Examples:**
```
XA1  →  Layer X (top), Row A (top), Col 1 (left)
YC3  →  Layer Y (middle), Row C (bottom), Col 3 (right)
ZB1  →  Layer Z (bottom), Row B (middle), Col 1 (left)
```

**Coordinate System:**
```
Layers: X (top) → Y (middle) → Z (bottom)
Rows:   A (top) → B (middle) → C (bottom)
Cols:   1 (left) → 2 (center) → 3 (right)
```

**Invalid Moves:**
- Out of bounds coordinates
- Center position (`YB2`) - marked with `*`
- Already occupied cells

**Exit:** Type `quit` or `q` at any prompt

**Game End Conditions:**
- ✓ A player forms a winning line (instant victory)
- ✓ Board is completely full (draw)
- ✓ Player quits manually

> Note: This version does **not** yet check for a “winner” line; it’s focused on the 3D board representation and move handling.

## Project Structure

```
tic_tac_toe_with_WASM_rust_backend/
│
├── src/
│   ├── lib.rs              # ⭐ SHARED game engine (used by both CLI & Web)
│   │   │
│   │   ├── Core Logic (available to both CLI and Web):
│   │   │   ├── Player          # Player enum (X, O)
│   │   │   ├── CellState       # Cell states (Empty, Occupied, Invalid)
│   │   │   ├── Position        # 3D coordinate system
│   │   │   ├── Move            # Move representation
│   │   │   └── GameState       # Game logic and state management
│   │   │       ├── Win detection (49 possible lines)
│   │   │       ├── Potential wins tracking (O(1) lookup)
│   │   │       ├── Move validation
│   │   │       └── Board state management
│   │   │
│   │   └── WASM Bindings (only for Web):
│   │       └── Game            # JavaScript-compatible wrapper
│   │
│   └── main.rs             # CLI implementation (imports from lib.rs)
│       ├── display_board() # Terminal rendering
│       ├── get_input()     # User input parsing
│       └── main()          # Game loop using GameState
│
├── 3d_tic_tac_toe.html     # Web UI (HTML + CSS + JavaScript)
│   ├── HTML                # UI structure and controls
│   ├── CSS                 # Styling and layout
│   └── JavaScript          # Three.js rendering + WASM integration
│
├── Cargo.toml              # Rust dependencies (cdylib + rlib)
├── server.js               # Node.js HTTP server
├── server.ps1              # PowerShell HTTP server
├── pkg/                    # Generated WASM artifacts (gitignored)
└── target/                 # Rust build artifacts (gitignored)
```

### ⭐ Key Architecture Feature: Shared Logic

Both the CLI and Web UI now use **the exact same game engine** from `src/lib.rs`:

```rust
// CLI (src/main.rs) imports from lib:
use xkaitest::{GameState, Player, Position};

// Web UI uses WASM-compiled version:
import init, { Game } from './pkg/xkaitest.js';
```

This ensures:
- ✅ **Consistent behavior** across both interfaces
- ✅ **Single source of truth** for game rules
- ✅ **No code duplication** for game logic
- ✅ **Same features everywhere** (win detection, validation, etc.)

## Architecture

### System Overview

```
                    ┌─────────────────────────┐
                    │   src/lib.rs            │
                    │   SHARED GAME ENGINE    │
                    │                         │
                    │ • GameState             │
                    │ • Win Detection         │
                    │ • Move Validation       │
                    │ • Board Management      │
                    └───────────┬─────────────┘
                                │
                    ┌───────────┴───────────┐
                    │                       │
        ┌───────────▼──────────┐ ┌─────────▼──────────┐
        │   CLI Version        │ │   Web Version      │
        │   (src/main.rs)      │ │   (WASM + HTML)    │
        │                      │ │                    │
        │ • Terminal Display   │ │ • Three.js 3D      │
        │ • Text Input         │ │ • Mouse Controls   │
        │ • Native Binary      │ │ • Browser-based    │
        └──────────────────────┘ └────────────────────┘
                    
              Same Logic, Different UI
```

#### Web UI Data Flow
```
┌─────────────────────────────────────────────────────────┐
│                    Browser (Web UI)                     │
│  ┌───────────────────────────────────────────────────┐ │
│  │              JavaScript Layer                     │ │
│  │  • Three.js 3D Rendering                         │ │
│  │  • UI Event Handling                             │ │
│  │  • Game State Visualization                      │ │
│  └─────────────────────┬─────────────────────────────┘ │
│                        ↕                                │
│  ┌─────────────────────▼─────────────────────────────┐ │
│  │           WebAssembly (WASM) Module              │ │
│  │  Compiled from src/lib.rs                        │ │
│  │  • Game::new()                                   │ │
│  │  • Game::make_move()                             │ │
│  │  • Game::get_winner()                            │ │
│  └───────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────┘
```

#### CLI Data Flow
```
┌─────────────────────────────────────────────────────────┐
│                  Terminal (CLI Version)                 │
│  ┌───────────────────────────────────────────────────┐ │
│  │            Display Layer (main.rs)                │ │
│  │  • display_board()                                │ │
│  │  • get_player_input()                             │ │
│  │  • parse_coordinates()                            │ │
│  └─────────────────────┬─────────────────────────────┘ │
│                        ↕                                │
│  ┌─────────────────────▼─────────────────────────────┐ │
│  │         Native Rust Library (lib.rs)             │ │
│  │  • GameState::new()                              │ │
│  │  • GameState::make_move()                        │ │
│  │  • GameState::check_winner()                     │ │
│  └───────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────┘
```

### Core Components

#### 1. **Shared Game Engine** (`src/lib.rs`)
The core logic used by **both CLI and Web UI**:

- **GameState**: Manages board state, turn order, win conditions
- **Position Tracking**: 3D coordinate system (layer, row, col)
- **Win Detection**: O(1) lookup using potential wins HashMap
- **Move Validation**: Bounds checking, center position exclusion
- **Public API**: Available to both native Rust and WASM

**Compilation Targets:**
```rust
// For CLI (native):
cargo build --bin cli

// For Web (WASM):
wasm-pack build --target web
```

#### 2. **WASM Bindings** (Web UI only)
Thin wrapper around GameState for JavaScript:

- **Zero-copy serialization** for board state
- **JavaScript-compatible** return types (JsValue, js_sys::Object)
- **Error handling** with Result<T, JsValue>
- **Conditional compilation**: Only included when targeting WASM

```rust
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub struct Game { ... }
```

#### 3. **CLI Interface** (`src/main.rs`)
Terminal UI that imports from lib.rs:

```rust
use xkaitest::{GameState, Player, Position};

fn main() {
    let mut game = GameState::new();
    // Display logic only, game logic is shared
}
```

- **Display Functions**: Terminal rendering
- **Input Parsing**: Coordinate conversion
- **Game Loop**: User interaction

#### 4. **Web Frontend** (`3d_tic_tac_toe.html`)
Browser UI that uses WASM:

- **Three.js Scene**: 3D rendering engine
- **OrbitControls**: Camera manipulation
- **Raycasting**: Mouse interaction detection
- **State Synchronization**: Bidirectional JS ↔ WASM communication

### Key Algorithms

#### Win Detection Strategy

**Traditional Approach:** O(49) - Check all possible lines
**Our Approach:** O(1) - Pre-compute potential wins

```rust
// HashMap structure:
// Player → Position → [(Pos1, Pos2), ...]
potential_wins: HashMap<Player, HashMap<Position, Vec<(Position, Position)>>>

// When player makes move at position P:
// 1. Find adjacent positions with same player
// 2. Calculate completing position C
// 3. Store: potential_wins[player][C].push((P, adjacent))

// On next move at position Q:
// 4. Check if potential_wins[player][Q] exists
// 5. If yes → Instant win detection!
```

**Benefits:**
- O(1) win checking per move
- Supports all 49 winning lines automatically
- Memory-efficient (only stores potential wins)

## Development

### Building from Source

```bash
# Debug build
cargo build

# Release build (optimized)
cargo build --release

# WASM build
wasm-pack build --target web

# Run tests
cargo test

# Check code without building
cargo check

# Format code
cargo fmt

# Lint code
cargo clippy
```

### Code Organization

The codebase follows clean architecture principles:

1. **Core Logic** (`src/lib.rs`): Pure Rust, no external dependencies
2. **WASM Bindings**: Thin wrapper around core logic
3. **UI Layer**: Consumes WASM API, handles rendering

### Adding New Features

**Example: Adding a new game mode**

1. Update `src/lib.rs`:
   ```rust
   impl GameState {
       pub fn my_new_feature(&mut self) {
           // Core logic here
       }
   }
   ```

2. Expose via WASM (`src/lib.rs`):
   ```rust
   #[wasm_bindgen]
   impl Game {
       pub fn my_new_feature(&mut self) {
           self.state.my_new_feature()
       }
   }
   ```

3. Rebuild WASM:
   ```bash
   wasm-pack build --target web
   ```

4. Use in JavaScript:
   ```javascript
   window.wasmGame.my_new_feature();
   ```

## Future Enhancements

### Planned Features
- [ ] **AI Difficulty Levels**: Easy, Medium, Hard, Expert
- [ ] **Undo/Redo**: Move history with backtracking
- [ ] **Game Replay**: Save and replay completed games
- [ ] **Move Hints**: Suggest optimal moves
- [ ] **Statistics**: Win/loss/draw tracking
- [ ] **Themes**: Light/dark mode, color schemes

### Possible Additions
- [ ] **Network Multiplayer**: WebSocket-based online play
- [ ] **Save/Load**: Persistent game state
- [ ] **Tournament Mode**: Best-of-N series
- [ ] **Spectator Mode**: Watch ongoing games
- [ ] **Mobile Support**: Touch controls
- [ ] **Sound Effects**: Audio feedback
- [ ] **Achievements**: Unlock milestones

### Technical Improvements
- [ ] **Unit Tests**: Comprehensive test coverage
- [ ] **Benchmarks**: Performance profiling
- [ ] **CI/CD**: Automated builds and deployment
- [ ] **Documentation**: API docs with rustdoc
- [ ] **Accessibility**: Screen reader support

## Contributing

Contributions welcome! Please:
1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Run `cargo fmt` and `cargo clippy`
5. Submit a pull request

## License

This project is open source. Feel free to use, modify, and distribute.

---

**Made with ❤️ using Rust, WebAssembly, and Three.js**

