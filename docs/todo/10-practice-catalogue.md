# Practice catalogue admission and settings

Status: open (source and acceptance pending).

## Dependencies

Sentence Bank material contracts settled; inspect P18/P19

## Source entry points

Paths below are relative to `crates/` unless prefixed with `docs/`. Inspect actual consumers and tests before editing.

`zipeek-services/src/practice/`, `zipeek-web/src/practice/components/setup/`, catalogue definitions and presentation roadmap.

## Implementation

Complete exact material suitability and live admission checks; align catalogue-driven settings with typed bindings. Preserve dependent Matching/Type/Multiple Choice transitions until declarative equivalents are proven. Audit aliases and presentation metadata; reuse shared UI.

## Acceptance criteria

Invalid material/modality cannot launch; valid configurations survive setup and launch; dependent options update coherently; browser E2E and no frontend unit tests in zipeek-web.

Follow the approved scope, execution profile and data safety rules. Record deferred checks without claiming acceptance.
