# Market Bargain

Listen to a Mandarin price and choose its corresponding amount. This activity reinforces number recognition rather than assessing general vocabulary mastery. Use playback to hear the prompt, choose an answer, review feedback and continue.

The Web page under `games/catalogue/mini_games/market_page/` owns setup and view state; `zipeek-exercises/src/mini_games/market.rs` owns the authored price questions and portable scoring logic. Shared speech, game shell and summary are reused instead of implementing separate providers or Practice hosts.

Verify the authored `mini_game_scenarios/market.rs` journey, including incorrect and correct answers, replay, mistakes, completion and restart. Inspect actual service failure and accessibility before acceptance.
