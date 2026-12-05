# Elevator parity audit

**Parity: 69%** (37 of 54 features the same). Audited 2026-12-05.

Original: Elevator 1.16.6 by VsnGamer (Fabric, Minecraft 26.3). Port: release v1.16.12-alpha.1, Sunrise Dev 814d486.
Statuses describe that release. In-game evidence dated 2026-12-05 was taken on the current source on a Linux machine;
apart from the rows marked as fixed or added in source, the code behind them is the release's.

The original has no JEI, Jade or guide integration, no commands and no world generation. The port's own GuideME pages
and `/elevatorid` menu are extras and are not counted.

Same: 37 | Differs: 6 | Missing: 0 | Engine-blocked: 4 | Untested: 7

| Area | Feature | Status | Evidence or difference |
|---|---|---|---|
| Blocks | 16 coloured elevator blocks and items: names, textures, models | Same | in game 2026-11-27 to 2026-12-03 |
| Blocks | Map colour of each dye | Differs | all 16 show white on maps; fixed in source, not released or seen in game |
| Blocks | Hardness, blast resistance and wool sounds | Untested | declared as in Java |
| Blocks | Creative tab | Untested | declared |
| Blocks | A destroyed elevator drops itself | Same | in game 2026-12-05 |
| Recipes | 16 crafting recipes (wool and ender pearl) | Same | the jar's own files; all load, in game 2026-12-05 |
| Recipes | 16 redye recipes (any elevator and a dye) | Same | the jar's own files; all load, in game 2026-12-05 |
| Recipes | `elevatorid:elevators` item tag | Same | in game 2026-12-05 |
| Recipes | `elevatorid:elevators` block tag | Untested | the jar's own file |
| Sounds | Teleport sound and its subtitle | Untested | tests run muted |
| Sounds | Camouflage sound and its subtitle | Untested | tests run muted |
| Riding | Jump rides up to the next elevator | Same | in game 2026-12-05 |
| Riding | Sneak rides down | Same | in game 2026-12-05 |
| Riding | A solid block on top bars an elevator, glass does not | Same | in game 2026-12-05 |
| Riding | Ice, and a glass or leaf camouflaged elevator, on top bar it | Differs | the release lets the ride through; fixed in source, in game 2026-12-05 |
| Riding | Arrival on top of the camouflage's shape (slab) | Same | in game 2026-12-05 |
| Riding | Spectators do not ride | Same | in game 2026-12-05 |
| Riding | Arriving stops the fall | Untested |  |
| Riding | Directional elevator turns you and levels the view | Same | in game 2026-12-05 |
| Riding | Plain elevator keeps your view | Same | in game 2026-12-05 |
| Config | `config/elevatorid-common.toml` with the Java keys | Same | in game 2026-12-05 |
| Config | `sameColor` | Same | in game 2026-12-05 |
| Config | `range` | Same | in game 2026-12-05 |
| Config | `activationRange` | Same | in game 2026-12-05 |
| Config | `precisionTarget` | Same | in game 2026-12-05 |
| Config | `resetPitchNormal` | Same | in game 2026-12-05 |
| Config | `resetPitchDirectional` | Same | in game 2026-12-05 |
| Config | `useXP`, with its message | Same | in game 2026-12-05 |
| Config | `XPPointsAmount` | Same | in game 2026-12-05 |
| Config | `mobSpawn`, and the camouflage's own spawn rule | Untested | no spawning observed |
| Camouflage | Right-click with a block applies it | Same | in game 2026-12-05 |
| Camouflage | Blocks without collision and other elevators are refused | Same | in game 2026-12-05 |
| Camouflage | Blocks with a block entity (furnace, barrel and so on) | Differs | all are refused; Java takes those drawn as a plain model |
| Camouflage | Placed state follows the held block's rule (log axis, stairs) | Same | in game 2026-12-05 |
| Camouflage | Outline and collision are the camouflage's | Same | in game 2026-12-05 |
| Camouflage | Light of the camouflage | Same | in game 2026-12-05 |
| Camouflage | Redstone signal of a redstone block camouflage | Same | in game 2026-12-05 |
| Camouflage | Redstone wire joins only where the camouflage would | Same | in game 2026-12-05 |
| Camouflage | Fence, wall or pane camouflage follows its neighbours | Differs | one tick after the change; the update hook cannot write (in game 2026-12-05) |
| Camouflage | Sneak-click with an empty hand removes it | Same | in game 2026-12-05 |
| Camouflage | Saved with the world | Same | in game 2026-12-05 |
| Rendering | Shows the held block's model | Same | in game 2026-12-05 |
| Rendering | Smooth lighting and shade brightness | Engine-blocked | drawn by a block entity renderer, not in the chunk: [sunrise#961](https://github.com/sunrise-org/sunrise/issues/961), [sunrise#5081](https://github.com/sunrise-org/sunrise/issues/5081) |
| Rendering | Faces hidden against neighbours | Engine-blocked | [sunrise#961](https://github.com/sunrise-org/sunrise/issues/961), [sunrise#5081](https://github.com/sunrise-org/sunrise/issues/5081) |
| Rendering | Biome tint on grass and leaves | Engine-blocked | the draw calls cannot replace the default tint: [sunrise#961](https://github.com/sunrise-org/sunrise/issues/961), [sunrise#5081](https://github.com/sunrise-org/sunrise/issues/5081) |
| Rendering | Mining cracks on a camouflage | Differs | none in the release; added in source, not seen in game |
| Rendering | Break and step particles use the camouflage | Differs | they do not (from the code) |
| Rendering | Other mods' connected textures see the camouflage (`getAppearance`) | Engine-blocked | [sunrise#5081](https://github.com/sunrise-org/sunrise/issues/5081) |
| Options screen | Opens on a right-click with an empty hand | Same | in game 2026-12-05 |
| Options screen | Directional checkbox | Same | in game 2026-12-05 |
| Options screen | Facing buttons | Same | in game 2026-12-05 |
| Options screen | Hide arrow | Same | in game 2026-12-05 |
| Options screen | Remove camouflage button | Same | in game 2026-12-05 |
| Options screen | Arrow drawn on a directional elevator | Same | in game 2026-11-27 to 2026-12-03 |
