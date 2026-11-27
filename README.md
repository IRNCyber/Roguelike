# The Hollow Below

A deterministic, turn-based roguelike in Rust. The ten-floor run has three biomes, three player classes, pursuing monsters, telegraphed attacks, guardian fights, leveling, hidden caches, fog of war, saves, and a hall of fame. Simulation code lives in `roguelike-core` and does not depend on Bevy.

## Run

- Start the game: `cargo run -p game --release`
- Move: WASD or arrow keys; left-click a tile to path toward it.
- Fight: move into an enemy to attack; press `2` to cast Ember and `F` for your class skill. Enemies warn before striking at close range.
- Search: press `Q` beside suspicious stonework to uncover a hidden floor cache.
- Use supplies: `1` drinks a healing draught; walk over `!`, `*`, `]`, or `$` to collect items.
- Explore: `X` starts safe auto-explore; it stops when an enemy appears. `Z` safely rests to recover.
- Descend: stand on the `>` stairs and press `E`; defeat each guardian to unlock the descent.
- Screens: `I` pack, `B` bestiary, `M` minimap, `Esc` pause. `F5` saves and `F9` loads.
- Title: `Enter` new run, `DAILY` for a shared seed, `C` switch class, `L` load, `H` hall of fame, `S` settings. Defeat eight foes to unlock the Ranger.
- Trader: buy healing, weapon, or armor upgrades; deeper-floor prices scale up. Complete the bounty after three kills for 25 gold.
- Optional ambience: enable with `cargo run -p game --features audio`; the WAV soundtrack is in `assets/audio/ambient.wav`.
- Rewards and enemies stay hidden until explored. Preview maps with `cargo run -p roguelike-tools -- [bsp|cave|drunkard|vault] [seed]`
- Test the workspace: `cargo test --workspace`
- Build a Windows game and offline installer: run `scripts/build-windows.ps1` in PowerShell. The installer is written to `dist/TheHollowBelowSetup.exe`.

Save data is written under `saves/` in the launch directory. See [design](docs/design.md), [architecture](docs/architecture.md), [milestones](docs/milestones.md), and [modding](docs/modding.md).
