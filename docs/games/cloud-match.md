# Cloud Match

## Purpose and interaction

Cloud Match is a Chinese vocabulary matching game. Its presentation uses legible moving cloud tiles and consistent controls in the established Zipeek visual language. The game starts through its own setup route and makes gameplay, feedback and results distinct; the learner should not have to infer whether a match was accepted solely from the disappearance of a tile.

## Behavior contract

- Present readable Hanzi, corresponding meanings or other explicitly selected variants. Keep labels legible over the background and during movement.
- Show selection, accepted and rejected match states with accessible textual equivalents, not color alone.
- Keep motion and crossing paths stable. Controls remain keyboard-operable, and reduced-motion users get an equivalent non-moving path to complete the game.
- On exit, distinguish leaving a running game from discarding progress. Do not attribute successful learning evidence simply to game completion.
- Do not use content-specific progress or scoring as a substitute for the shared pedagogical evidence policy.

## Implementation boundary

`zipeek-exercises::cloud_match` is now a domain folder. Its runtime owns game start/failure, pause/resume (including a hidden-document pause action), ticks, finish, matching and revision-tagged feedback clearing. Web delegates these actions through a reducer adapter; visibility events, intervals, feedback timers, tile movement, animations, vocabulary loading and recording stay in the host. Game rules and existing timing inputs are unchanged at source level. Actual movement algorithms, match semantics and selected game settings must be verified in the game source before further refactoring. See [Current specification](round-generation.md), [learning evidence](../learning-practice/practice/learning-evidence.md), and [testing](../testing-quality/acceptance/testing.md).

Historical source observations and prior visual experiments are preserved in Cloud Match implementation history.


## Celebration resource ownership

The field retains its direct-DOM motion controller. Exit ghosts remain body-mounted, inaccessible and noninteractive, with the same fade/transform and reduced-motion classes. A field-owned collection retains each ghost's DOM node, animation-frame handle and cleanup timer. Field cleanup or a replacement seed removes all ghosts and cancels their pending work; subsequent matches prune completed entries. This avoids detached callbacks and body nodes outliving their activity without replacing the high-frequency DOM implementation with reactive components.
