# Tone Detective

Listen to a single Mandarin syllable and identify its tone. The welcome page describes 12 questions across the four tones. Start, listen, select a tone, review feedback and progress to the results.

The page is `zipeek-web/src/games/catalogue/tone_detective.rs`; it owns transient UI state and delegates question, score and progression state to `zipeek-exercises::tone_detective::ToneGame`. New game uses a time-derived seed. The page invokes the shared speech service with Hanzi and the matching reading, and cancels speech on restart, exit and question advancement. Its welcome copy mentions browser speech, but the actual code calls the configured speech capability; voice availability depends on the current provider.

The completed result records question count, correct answers and missed Hanzi/selected tones through the game recording adapter. This does not measure pronunciation production or calibrated acoustic discrimination.

In `game_interactions.rs`, the tone score and restart scenario is authored. Verify all four answer options, playback failure, score, next/restart, cancellation and provider selection before acceptance.
