# Tectonic (Rust Fork) (`terrain`)

Horizon native mod that adds a **Tectonic-Style** world type (`terrain:tectonic_style`) with a Tectonic-style **Customize** editor screen, presets including **Default** and **Scaled Up** (wide continents, mountain ranges, plateaus, and large biomes up to max Y 1007), and full terrain/cave/biome configuration (`-2032` to `2031`, in steps of 16).

- **Expanding `min_y` lower** carves 3D cheese caverns and spaghetti tunnels all the way down to `min_y + 4` and increases cavern vertical stretch.
- **Expanding `max_y` higher** scales mountain peaks and terrain elevation proportionally taller.

## Build & Install

Run the install script from this repository:

```bash
./install.sh
```

By default it builds the mod and installs it into the `horizon` instance using that instance's current Horizon version. To target another instance or a specific installed Horizon version:

```bash
./install.sh --instance horizon --version snapshot-2026-11-15-db7638b
```

Use `./install.sh --help` for all options. The equivalent manual command is:

```bash
horizon-launcher native-build "$PWD" \
  --instance horizon \
  --version snapshot-2026-11-15-db7638b \
  --trust-native-code
```

Or build the portable `.hmod` package with:

```bash
cargo horizon-mod build
```

The resulting package is written to `target/horizon-mod/terrain.hmod`.
