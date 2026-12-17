# Listening Navigator

Follow spoken Mandarin directions through an authored city route. Starter uses `NAVIGATION_ROUTE`; an explicitly selected vocabulary source filters available steps with `navigator_rounds`. A source with no compatible steps has no playable session.

`zipeek-web/src/games/catalogue/mini_games/navigator_page.rs` coordinates vocabulary selection and session identity, `navigator.rs` provides round presentation, and Exercises owns `NavigatorState` and actions. Shared speech plays directions. Answer feedback, mistakes and progress belong to the domain reducer, not to the pronunciation service. Changing the source returns to setup. Completion can be recorded through the optional game history adapter.

Verify `mini_game_scenarios/navigator.rs`, including correct/wrong direction choices, filtering, playback, restart and summary. Current-service failure and lifecycle checks remain separate from fixture journeys.
