# Game of Life

A simple implementation of Conway's Game of Life using Rust and Macroquad.

## Usage

```bash
cargo run <x> <y> <offset_in_ms>
```

Where:
- `x` - Grid width (number of cells)
- `y` - Grid height (number of cells)
- `offset_in_ms` - Update interval in milliseconds

Example:
```bash
cargo run 48 48 100
```

## Controls

- **Space** - Pause/Resume simulation
- **Left Click** - Toggle cell state (when paused)
