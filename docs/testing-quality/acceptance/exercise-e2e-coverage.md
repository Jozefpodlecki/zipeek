# Exercise E2E acceptance

The [Practice exercise browser coverage matrix](../e2e/practice-exercise-matrix.md) is the single inventory of registry IDs, authored test journeys and missing depth. The previous sixteen-exercise inventory no longer matches the 22 release definitions. The [game catalogue](../../games/README.md) identifies game-specific source and tests.

## Evidence required for acceptance

- Registry and catalogue identity, version and renderer agreement; setup admission and explicit service/material errors.
- Representative complete learner actions, correction or unscored feedback, progression and results. A selector or smoke check is insufficient.
- Reload, navigation, abort, resource disposal and persistence through the actual host. Inspect optional recording consent, assistance and learning evidence independently of score.
- Relevant root and Pages runs, accessible controls and narrow layouts. Device and provider integration are separate from deterministic fixtures.

See [approved behavior acceptance](approved-behavior-acceptance.md) and [testing](testing.md). Authored regression tests are not passed tests.

## AI and image integration

The browser translation fixture in `crates/zipeek-e2e/tests/translation_fixture.rs` is a deterministic external HTTP peer; the narrative fixture journeys exercise generated content without requiring model weights. Native AI-server HTTP tests use deterministic backend behavior independently of model inference. The native server supports explicit loopback-only fixture mode; verify the real executable, streaming, failure/cancellation and browser-to-server integration before claiming operational acceptance. Live LM Studio or managed model inference requires explicit provider readiness. See [AI server](../../architecture/modules/ai-server.md).

Image fixture reachability is not proof of generated scene composition, loaded image approval, grading and regeneration. Speaking microphone tests do not prove physical input or calibrated pronunciation assessment. Keep the source matrix current with explicit test assertions rather than counting placeholder files or historical scenario descriptions.
