# Dialogue Quest

Make conversational choices in AI-generated Mandarin dialogues. Configure the game, generate a set of rounds through the configured AI service and select a response for each dialogue prompt. The learner should see generation failures rather than silently switching to unrelated starter content.

The Web `games/catalogue/mini_games/dialogue_page.rs` owns generation lifecycle and display; the portable `zipeek-exercises/src/mini_games/dialogue.rs` state owns dialogue answers, progression and mistakes. The AI protocol validates generated material before it becomes playable. The game's generated content and own score are not the Practice Dialogue Response activity or proof of mastery.

`ai_game_journeys.rs` authors a complete fixture journey and service failure scenario; `mini_game_scenarios/dialogue.rs` provides related game coverage. Verify provider readiness, bounded/valid generated rounds, failure/retry, wrong and correct choices, completion, abandon and restart. Real-provider acceptance remains separate from deterministic fixtures.
