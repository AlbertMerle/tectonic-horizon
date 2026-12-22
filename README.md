# Tectonic (Rust Fork) (`terrain`)

Horizon native mod that adds a **Tectonic-Style** world type (`terrain:tectonic_style`) with a Tectonic-style **Customize** editor screen, presets including **Default** and **Scaled Up** (wide continents, mountain ranges, plateaus, and large biomes up to max Y 1007), and full terrain/cave/biome configuration (`-2032` to `2031`, in steps of 16).

- **Expanding `min_y` lower** carves 3D cheese caverns and spaghetti tunnels all the way down to `min_y + 4` and increases cavern vertical stretch.
- **Expanding `max_y` higher** scales mountain peaks and terrain elevation proportionally taller.

## Build & Install

```bash
horizon-launcher native-build /home/albert/HRZ/terrain \
  --instance horizon \
  --version snapshot-2026-11-15-db7638b \
  --trust-native-code
```

Or build the portable `.hmod` package with:

```bash
cargo horizon-mod build
```
