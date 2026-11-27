# The Hollow Below — Design Summary

## Game pillars

1. **Every turn matters.** Movement, spells, and combat advance enemy energy, so fights reward positioning and recovery timing.
2. **A fragile explorer adapts.** Warden and Arcanist have distinct health, armor, and mana budgets; supplies and upgrades shape each run.
3. **The dungeon tells the story.** Ten seeded floors across three biomes lead through guardian fights to a final escape.
4. **The rules stay legible.** FOV, remembered terrain, enemy health, the minimap, and text log report danger beyond color alone.

## Core loop

Explore a floor and reveal routes → avoid or fight pursuing enemies → collect healing and permanent upgrades → recover mana and health → find stairs → defeat each biome guardian → defeat the Ashen Tyrant on floor ten or die. Completed runs are recorded in the hall of fame; the seed and action stream support deterministic replay.

## Scope delivered

The current playable game includes BSP-style room/corridor, cellular cave, wandering-carved, and temple-vault floors with connectivity repair; recursive shadowcasting and exploration memory; two classes; rats, skeletons, wisps, and bosses; melee, Ember, burning, armor, potions, upgrades, XP, levels, floors, and victory/death states; keyboard and mouse path movement; HUD, minimap, examine text, pack, bestiary, settings, and pause screens; safe auto-explore/rest; compressed versioned saves and a hall of fame; and a headless map preview CLI.

## Remaining expansion

Audio and adaptive music, gamepad and rebinding screens, additional combat/status types, doors and environmental hazards, unidentified items, more generation types and prefab vaults, content hot reload, save migrations, ironman mode, daily challenges, deeper accessibility, browser support, and balance simulation remain future work. The prototype uses geometric tiles and 2D text glyphs in place of an art set. It prioritizes a complete playable run over the prompt's full stretch feature list.

