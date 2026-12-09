# dune2-ng

An original, deterministic 3D real-time strategy game built with Rust and Bevy. This is a working-name project; the game world, factions, units, art, and story are intentionally independent of Dune and Dune II.

## Requirements

- A Rust toolchain managed by [rustup](https://rustup.rs/)
- A desktop platform supported by Bevy/wgpu (Linux, Windows, or macOS)
- Vulkan, Metal, or DirectX-capable graphics support

The repository's `rust-toolchain.toml` selects stable Rust and installs `rustfmt` and `clippy`.

### Linux system packages

For an Ubuntu/Debian environment, install the packages used by the CI build:

```bash
sudo apt-get update
sudo apt-get install -y --no-install-recommends pkg-config libudev-dev libwayland-dev libxkbcommon-dev
```

## Download

```bash
git clone https://github.com/rixxster/dune2-ng.git
cd dune2-ng
git checkout feature/main-menu-seed
```

## Compile and run

Run the playable release build:

```bash
cargo run --release -p game-client
```

Run in a normal resizable window instead of borderless fullscreen:

```bash
cargo run --release -p game-client -- --windowed
```

The first build may take several minutes because Bevy and rendering dependencies are compiled. Later builds are much faster.

## Main menu

The game opens on the main menu:

- **Start Game** begins the skirmish.
- **Seed -1** and **Seed +1** select adjacent seed numbers.
- **Randomize Map** chooses a new deterministic seed.
- **Quit** closes the game.

The displayed seed produces the same map and starting layout every time. Press **R** during play to advance to another generated map.

Seed 0 is used unless a generated map is selected or a seed is supplied through the command line.

## Command-line options

Show all supported options:

```bash
cargo run --release -p game-client -- --help
```

Common examples:

```bash
cargo run --release -p game-client -- --windowed
cargo run --release -p game-client -- --no-ai
cargo run --release -p game-client -- --no-fog
cargo run --release -p game-client -- --zoom 60 --center 64,64
cargo run --release -p game-client -- --screenshot screenshot.png
```

## Controls

- **Mouse left/right**: select units and issue orders
- **WASD / arrow keys**: move the camera
- **Mouse wheel**: zoom
- **Q / E**: rotate the camera
- **P**: pause/resume
- **R**: generate a new map
- **F11 / Alt+Enter**: toggle fullscreen
- **Esc**: close placement/rally mode or quit

See `--help` for the complete control and screenshot-mode reference.

## Tests and checks

Run the full release test suite:

```bash
cargo test --workspace --release
```

Run deterministic core tests in a debug build, including arithmetic overflow checks:

```bash
cargo test -p game-core
```

Format and lint before submitting changes:

```bash
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
```

## Project structure

- `crates/game-core` - engine-independent deterministic simulation
- `crates/game-data` - data loading and serializable definitions
- `crates/game-client` - Bevy executable, rendering, input, and UI
- `assets/data` - shipped units, buildings, weapons, and AI configuration
- `docs` - architecture, plan, and backlog

See `docs/ARCHITECTURE.md` for the system design and `docs/PLAN.md` for the development roadmap.
