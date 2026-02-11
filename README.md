## 3D Tic‑Tac‑Toe

A **3D Tic‑Tac‑Toe** game written in Rust, available in two versions:
- **WebAssembly UI**: Interactive 3D visualization in the browser with Three.js
- **CLI version**: Terminal-based interface

The game is played on three 3×3 layers stacked in 3D, with one **invalid center position** on the middle board.

### Features

- **3D board**: Three 3×3 layers (`X`, `Y`, `Z`) arranged in 3D space
- **Multiple game modes**:
  - vs AI (2 players with smart AI opponent)
  - 2 Players (local multiplayer with optional auto-blocking)
  - 3 Players (△ controlled by AI)
  - 4 Players (△ and □ controlled by AI)
- **Invalid center**: The middle cell of the middle board (`YB2`) is not playable
- **Interactive 3D visualization** (WebAssembly version):
  - Rotate and zoom the board with mouse controls
  - Click cells to make moves
  - Visual win detection with highlighted winning lines
  - Real-time game state management
- **Smart AI**: Uses Rust-powered game logic compiled to WebAssembly
- **Terminal UI** (CLI version): Prints the full board each turn

### Requirements

- **Rust** (stable) and **Cargo** installed.  
  You can get them via [`https://rustup.rs`](https://rustup.rs).
- **wasm-pack** for building the WebAssembly version:
  ```bash
  cargo install wasm-pack
  ```
- **Node.js** (optional, for running the local web server)
- **rustup target** for WebAssembly:
  ```bash
  rustup target add wasm32-unknown-unknown
  ```

---

## WebAssembly UI Version

### Building the WASM Package

First, build the Rust code to WebAssembly:

```bash
wasm-pack build --target web
```

This creates a `pkg/` directory containing:
- `xkaitest.js` - JavaScript bindings
- `xkaitest_bg.wasm` - The compiled WebAssembly module
- Type definitions and other support files

### Running the HTML UI

#### Option 1: Using Node.js (Recommended)

```bash
node server.js
```

Then open your browser to `http://localhost:8080/`

#### Option 2: Using PowerShell (Windows)

```powershell
powershell -File server.ps1
```

Then open your browser to `http://localhost:8080/`

#### Option 3: Using Python

```bash
python -m http.server 8080
```

Then open your browser to `http://localhost:8080/3d_tic_tac_toe.html`

### Playing the Game

**Mouse Controls:**
- **Left-click and drag** to rotate the board
- **Scroll wheel** to zoom in/out
- **Click on a cell** to make a move
- **Pan** by right-click and drag

**Game Controls:**
- Select game mode (vs AI, 2/3/4 players)
- Enter coordinates manually (e.g., `XA1`) or click cells
- Reset game or view with the buttons
- Enable/disable auto-blocking in 2-player mode

---

## CLI Version

### Building and Running

From the project root:

```bash
cargo run --bin cli
```

On Windows PowerShell:

```powershell
cargo run --bin cli
```

This will compile the project (if needed) and launch the interactive game in your terminal.

### How to Play

- Players take turns entering **coordinates** in the format:  
  `LayerRowCol` (3 characters, no spaces).
- Valid examples:
  - `XA1` → Layer `X`, Row `A`, Column `1`
  - `YB3` → Layer `Y`, Row `B`, Column `3`
  - `ZC2` → Layer `Z`, Row `C`, Column `2`

#### Coordinate System

- **Layers**:
  - `X` → top board
  - `Y` → middle board
  - `Z` → bottom board
- **Rows**:
  - `A`, `B`, `C` (top to bottom)
- **Columns**:
  - `1`, `2`, `3` (left to right)

The game:

- Rejects moves that are:
  - Out of bounds
  - On the invalid center cell (`YB2`, shown as `*`)
  - On an already‑occupied cell
- Ends when:
  - You type `quit` or `q`, or
  - The board becomes completely full (no more empty cells).

> Note: This version does **not** yet check for a “winner” line; it’s focused on the 3D board representation and move handling.

### Project Structure

```
├── src/
│   ├── lib.rs           # Core game logic with WASM bindings
│   │   ├── GameState    # Game state management
│   │   ├── Player       # Player enum (X, O, △, □)
│   │   ├── CellState    # Cell state (Empty/Occupied/Invalid)
│   │   ├── Position     # 3D position tracking
│   │   └── Game         # WASM-exposed game interface
│   └── main.rs          # CLI version
├── 3d_tic_tac_toe.html  # WebAssembly UI with Three.js
├── server.js            # Node.js development server
├── server.ps1           # PowerShell development server
├── pkg/                 # Generated WASM files (after build)
└── Cargo.toml           # Rust dependencies
```

### Architecture

The game uses a hybrid architecture:
- **Rust backend** (`src/lib.rs`): Core game logic, win detection, AI moves
- **WebAssembly**: Compiles Rust to WASM for browser execution
- **JavaScript frontend**: Three.js for 3D rendering, event handling
- **Zero-copy communication**: Efficient data transfer between JS and WASM

### Game Logic Features

- ✅ **Win detection**: 49 possible winning lines in 3D space
- ✅ **Potential win tracking**: HashMap-based strategy for O(1) win checks
- ✅ **Smart AI**: Uses potential win analysis for strategic moves
- ✅ **Auto-blocking**: Optional feature in 2-player mode
- ✅ **Multi-player support**: 2, 3, or 4 players with AI assistance

### Future Ideas

- Add different difficulty levels for AI
- Implement undo/redo functionality
- Add game replay and move history
- Network multiplayer support
- Save/load game state

