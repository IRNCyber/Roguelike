# Milestones

| Milestone | Scope | Status |
|---|---|---|
| M1 | Window, rendered tile grid, player movement, turn counter | Implemented prototype |
| M2 | BSP rooms, caves, connectivity, FOV, explored memory | Implemented core + renderer |
| M3 | Monsters, AI, combat, death | Implemented playable systems |
| M4 | Items, inventory, identification, loot | Implemented potions, upgrades, gold; identification deferred |
| M5 | Full HUD, targeting, auto-explore | Implemented HUD, nearest-target Ember, safe auto-explore/rest, examine, minimap |
| M6 | Status effects, environmental interaction, abilities | Implemented burning and Ember; terrain simulation deferred |
| M7 | Progression, save/load, meta-progression | Implemented levels, ten floors, three biomes, bosses, compressed versioned saves, hall of fame |
| M8 | Polish, audio, accessibility, WASM, balance pass | Implemented controls/settings panels and high contrast; audio, controller, WASM verification, and balance pass remain |

## M1/M2 usage

Run the graphical prototype with `cargo run -p game --release`. Move with WASD or arrow keys. Press F1 to switch between BSP rooms and cave generation. The core and content tests run with `cargo test --workspace`. Preview a deterministic map with `cargo run -p roguelike-tools -- [bsp|cave] [seed]`.

## M3–M8 playable run

The prototype now has a ten-floor run: crypt, mire, and ashen biomes; boss encounters on floors 3, 6, and 10; two classes; enemy pursuit/combat; Ember and burning; potions and permanent upgrades; XP and leveling; minimap, bestiary, pack screen, safe auto-explore and rest; keyboard and mouse path movement; settings; death/victory recaps; compressed versioned save/load; and a persistent hall of fame.

Run with `cargo run -p game --release`. Save data is written to `saves/` in the launch directory. See the on-screen controls for play.
