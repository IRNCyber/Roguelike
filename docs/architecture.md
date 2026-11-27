# Architecture

## Crates

- `crates/core`: deterministic simulation, grid and FOV, world generation, actions, combat, AI movement, progression, and replay input.
- `crates/content`: RON schemas and validation. The sample monster definition establishes the current content format.
- `crates/game`: Bevy rendering, keyboard/mouse input, menus, HUD, save/load, and hall of fame.
- `crates/tools`: headless seeded map preview; a balance simulator and broader validator are future additions.
- `assets/`: source content, fonts, tiles, and audio.
- `docs/`: design, architecture, milestones, and modding notes.

## ECS shape

**Components:** `MapTile(Point)`, `FloorEntity`, `ActorGlyph(ActorType)`, `HudText`, and `HudPanel`.

**Resources:** `GameSession` (authoritative `GameRun`, screen, selected class, options, and automation state), `RenderedFloor`, and `HoveredTile`.

**Core state:** `GameRun` owns the seed, class, floor, player stats, terrain, stairs, FOV memory, enemies, items, messages, replay actions, and run outcome. It contains no Bevy types. Each accepted player action runs through `GameRun::act`; monsters accumulate speed energy and act when they reach the action threshold.

**Events and logs:** The simulation records typed `LogEntry` values and a serializable player action stream. A separate general event bus for damage/death/item/level events is still a useful follow-up as presentation effects grow.

## Scheduling

```mermaid
flowchart TD
    A[Read keyboard and mouse] --> B[Validate player command]
    B --> C[Apply action in GameRun]
    C --> D[Resolve melee, Ember, pickup, or descent]
    D --> E[Tick burning and monster energy]
    E --> F[Monster pathfinding and attacks]
    F --> G[Update FOV and explored memory]
    G --> H[Check death, victory, and floor change]
    H --> I[Record replay and log entries]
    I --> J[Autosave floor or hall record]
    J --> K[Sync Bevy map and actor glyphs]
    K --> L[Draw HUD and menus]
```

The simulation decides outcomes; Bevy displays the committed state. Replays call `GameRun::replay(seed, class, actions)` and repeat the same deterministic rules.

## Persistence

The game serializes a version-tagged `GameRun` with bincode, compresses it with zstd, and stores one run at `saves/current.run` under the launch directory. Descending autosaves the new floor; F5 writes a manual save and F9 loads it. Completed run summaries are kept in `saves/hall_of_fame.ron`. The save version is checked on load; migration functions are not implemented yet.
