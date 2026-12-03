# Changelog

## 1.16.12-alpha.1

- Targets Sunrise Dev `814d486` and its matching SDK.
- Mob spawning on a camouflaged elevator asks `BlockStates::is_valid_spawn` for the mob's type, as the game does.
- Reduces shared-state locking, skips unnecessary idle level lookups and avoids allocating block IDs during ride searches.
- Standalone gameplay passed 19 of 19 checks. One matched benchmark met the average frame and tick budgets.
  The first ride coincided with an 11.800 ms server wall tick, mostly in LAN packet handling. Hitch attribution is unresolved.
- The combined W-guide check remains unverified because Windows launcher dependency verification rejected the build.

## 1.16.11 (2026-11-27)

First Sunrise release, from the Horizon port (1.16.10).

- Pinned to Sunrise Dev 2026-11-26 (`ba1f24e`).
- A camouflaged elevator takes its camouflage's shape again, as on Horizon and in Java: a slab makes a half-height
  elevator you stand and arrive on, and the outline is the camouflage's (published on the block entity).
- A camouflage's light is the game's own value for that block, not a fixed list.
- A camouflage is placed by the held block's own placement rule (stairs, logs, slabs, any mod block), as Java's
  `getStateForPlacement`.
- A camouflage follows its neighbours (Java's `updateShape`): a fence, wall or pane camouflage connects to the blocks
  beside it, and again when they change.
- Riding with `useXP` checks the XP within the current level as Java does, and takes it with
  `giveExperiencePoints`; arriving stops the fall (`setDeltaMovement` y = 0).
- With `mobSpawn` on, a camouflaged elevator lets mobs spawn as its camouflage would.
- Crouching with an empty hand on an elevator without camouflage opens its options, as in Java.
- Using an elevator with a block no longer predicts placing it on the client.
- The blocks' loot tables use 26.3's format (no pool `name`, vanilla's `random_sequence`); an elevator still drops itself.
- The W guide has German and Spanish pages and a directional-arrow scene.
