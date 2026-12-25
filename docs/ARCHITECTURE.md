# NumberGame Architecture

NumberGame is a Rust 2024 workspace with six crates modeled after [SkyClock](https://github.com/zxwild/skyclock). Pure arithmetic rules, profiles, persistence, and localization live in `number-core` with zero dependency on Bevy, a window, or an audio device.

## Crate Dependency Graph

```mermaid
graph TD
    APP[number-app] --> ENGINE[number-engine]
    APP --> UI[number-ui]
    APP --> AUDIO[number-audio]
    APP --> SCENES[number-scenes]
    APP --> CORE[number-core]
    UI --> ENGINE
    UI --> CORE
    AUDIO --> ENGINE
    AUDIO --> CORE
    SCENES --> ENGINE
    SCENES --> CORE
    ENGINE --> CORE
```

## Round State Machine

Each arithmetic round is separated by a full-window pleated theatrical curtain (`GlobalZIndex(1000)`):

```mermaid
stateDiagram-v2
    [*] --> CurtainHold
    CurtainHold --> CurtainOpening : Spawn scene & fresh problem behind curtain
    CurtainOpening --> AwaitingAnswer : Reveal plates & items
    AwaitingAnswer --> AwaitingAnswer : Wrong guess (sad motif, apples stay put, retry)
    AwaitingAnswer --> AutoCollecting : Correct guess with unmoved source apples
    AwaitingAnswer --> Celebrating : Correct guess with all apples already in Plate 3
    AutoCollecting --> Celebrating : All remaining apples land in Plate 3
    Celebrating --> CurtainClosing : Finish victory jingle & sparkles
    CurtainClosing --> CurtainHold : Curtain fully lowered
```

## Extensible 3-Group Model

Every problem defines three `ItemGroupSpec` entries with roles (`Source`, `Target`, `Discard`):

- **Addition (MVP):** Plate 1 (`Source`, `left`), Plate 2 (`Source`, `right`), Plate 3 (`Target`, `0`, capacity `10`). Moving items from source plates to Plate 3 is one-way to keep counting predictable for young learners.
- **Subtraction (Next Milestone):** Plate 1 (`Source`, `left`), Plate 2 (`Discard`, `0`), Plate 3 (`Target`, `0`) — reusing the same scenes, triangular layout, and pointer/flight physics.

## Adding a New Scene

1. Create a plugin module in `crates/number-scenes/src/` implementing `Plugin`.
2. Register metadata via `app.register_number_scene(SceneMeta { ... })`.
3. Listen for `SpawnSceneMessage` (spawn static scenery tagged with `SceneRoot` on `RenderLayers::layer(SCENE_2D_LAYER)`) and `RoundPreparedMessage` (spawn countable items tagged with `RoundItemRoot` + `InteractiveItem`).
4. Optionally register a custom procedural music profile via `AppNumberAudioExt::register_music_profile`.
5. Add localized scene names in `locales/*.ftl` under `scene-<id>`.
