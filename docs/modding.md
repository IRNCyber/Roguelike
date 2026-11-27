# Modding guide (initial)

Monster content is stored as RON in `crates/content/data/monsters`. Each monster requires a stable `id`, display `name`, positive `health`, and positive `speed` (100 is the scheduler baseline). Example:

```ron
(id: "cave_rat", name: "Cave Rat", health: 4, speed: 110)
```

The content crate exposes a parser and validator. Items, abilities, loot tables, hot reload, and compatibility guarantees are planned after the initial schema settles.
