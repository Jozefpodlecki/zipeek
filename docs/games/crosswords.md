# Hanzi Crosswords

Build connected Chinese words using clues and character tiles. The game uses vocabulary selection to prepare a playable board; an empty or insufficient source must not silently turn into an unrelated puzzle.

## Ownership

The Web crossword domain (`crates/zipeek-web/src/games/crossword/`) separates setup, gameplay, state, rotation, Pinyin, results and storage. Reusable board presentation is under `games/components/crossword/`. Portable generation belongs to the exercise domain; render the generated crossing identities instead of deriving correctness from DOM positions.

Saved puzzle snapshots use `zipeek.crosswords.v5.<session-id>`. Optional rotation history (`zipeek.crosswords.rotation.v1`) influences future puzzle selection, not the solution of an already restored game. See [personal data](../dictionary-data/personal/personal-data-storage.md#existing-browser-storage). Neither key is a Practice session or mastery record.

## Acceptance

[Crossword E2E](../testing-quality/e2e/crossword.md) owns detailed verification. The game interactions suite checks setup selection and playable board generation. Verify crossing consistency, tile input, clues, correction, resume, result integrity and insufficient-population handling on the current installed dictionary.
