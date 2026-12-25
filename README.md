# NumberGame

An interactive **Rust / Bevy 0.20** game that teaches young children arithmetic (`0–10`) through hands-on visual scenes, animated objects, and 100% procedural music — built on the same modular crate architecture as [SkyClock](https://github.com/zxwild/skyclock).

## Features (MVP)

- **Visual Addition (`0–10` inclusive):**
  - Three plates arranged in a balanced triangle on a warm kitchen table: two upper source plates holding up to 10 small apples in total, and one larger lower target plate.
  - **Two ways to solve every problem:**
    1. Move apples manually into the third plate via **drag-and-drop** or a simple **click/tap** (each apple flies along a smooth arc and lands with a rising musical marimba note), then choose the sum on the drum selector.
    2. Select the answer directly on the cylindrical drum (`?`, `0–10`) and press **Check** — any remaining apples automatically fly into the third plate with staggered animations.
  - Wrong answers play a gentle descending motif and leave the apples in place so the child can move and recount them before trying again.
- **First Scene — Kitchen Table (`kitchen_table`):**
  - Procedural 2D/2.5D WGSL shaders for the honey-oak tabletop, woven linen table runner, glazed ceramic plates (with interactive target glow), and glossy red apples with highlights, stems, leaves, and contact shadows.
  - Celebration sparkles orbit the target plate on correct answers.
- **Sidebar-Free Floating Interface:**
  - Full-width scene with minimal floating HUD pills at the top (player profile & level badge, live equation banner `3 + 2 = ?`, quick mute, settings, fullscreen) and a compact floating 3D cylindrical roller + **Check** button at the bottom center.
  - Pleated theatrical curtain lowers and raises between rounds.
- **Child Profiles & Adaptive Difficulty:**
  - Instant start with a default profile; add, switch, and delete child profiles with animal avatars (`fox`, `owl`, `lion`, `rabbit`, `cat`, `panda`) and per-stage accuracy tracking.
  - 6 adaptive addition stages configurable in [`config/default_config.toml`](config/default_config.toml) (progressing from sums `2–3` up to all pairs `0–10` including `0 + 0 = 0`), plus manual level selection in Settings.
- **100% Procedural Audio (Zero External Audio Files):**
  - Real-time 64-voice polyphonic synthesizer with Schroeder reverb and soft limiter (`cpal` on desktop, `AudioWorklet` on WebAssembly).
  - Calm cozy kitchen waltz background music (ducked automatically during answer cues), joyful victory fanfare, gentle sad retry motif, rising-scale apple pops, roller ticks, and fabric curtain swishes.
- **Localization:**
  - Fluent `.ftl` localization with **English** as the default language and built-in **Russian** support (`locales/en.ftl`, `locales/ru.ftl`).

## Workspace Layout

See [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) for a full overview of the 6-crate workspace:

| Crate | Purpose |
| --- | --- |
| `number-core` | Pure headless arithmetic logic, generalized 3-group model (ready for subtraction), adaptive difficulty, profiles, persistence, TOML config, Fluent i18n, and scene registry |
| `number-engine` | Bevy runtime: 2D scene & UI overlay cameras, theatrical curtain, drag-and-drop / tap-to-fly physics, and round state machine |
| `number-audio` | Real-time procedural synthesizer, cozy kitchen music, SFX cues, and `cpal` / Web `AudioWorklet` backends |
| `number-scenes` | Modular scene plugins and custom WGSL shaders (starting with `kitchen_table`) |
| `number-ui` | Sidebar-free floating HUD, 3D cylindrical number roller, embedded Nunito font, and Settings / Profiles / Progress modals |
| `number-app` | Shared `build_app` assembly and platform bootstraps for desktop native and WebAssembly / WebGPU |

## Getting Started

### Prerequisites

- Rust 1.85+ (Rust 2024 edition)
- On Linux desktop: ALSA, udev, and X11/Wayland dev packages (`libasound2-dev`, `libudev-dev`, `libx11-dev`, `libwayland-dev`, `libxkbcommon-dev`)
- For WebAssembly builds: `rustup target add wasm32-unknown-unknown` and [Trunk](https://trunkrs.dev/)

### Run & Test

```bash
# Run all unit, headless ECS integration, procedural audio, and WGSL shader tests
cargo test --workspace

# Run Clippy across all targets
cargo clippy --workspace --all-targets -- -D warnings

# Launch the native desktop application
cargo run -p number-app

# Build and serve the WebAssembly / WebGPU version locally
cd web && trunk serve
```

## License

MIT — see [`LICENSE`](LICENSE). Embedded Nunito font is licensed under the SIL Open Font License (`crates/number-ui/assets/fonts/OFL-Nunito.txt`).
