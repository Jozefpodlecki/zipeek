# Game guides

The Games gallery comes from `crates/zipeek-web/src/games/catalogue/gallery.rs::available_games`, which defines twelve cards. Game pages are separate from the Practice registry; Character Hunt is also a Practice activity and is not a current gallery card. Use the linked feature article for rules, settings, ownership and verification.

| Gallery game | Guide | Authored browser suite |
| --- | --- | --- |
| China Map Challenge | [Province Quest](province-quest-spec.md) | province_quest_gallery.rs, province_quest_setup.rs, province_quest_gameplay.rs |
| Icon Pairs | [Icon Pairs](icon-pairs.md) | icon_pairs_journey.rs |
| Time Weaver | [Time Weaver](time-weaver.md) | time_weaver_options.rs, time_weaver_gameplay.rs |
| Tone Detective | [Tone Detective](tone-detective.md) | game_interactions.rs |
| Cloud Match | [Cloud Match](cloud-match.md) | game_interactions.rs, cloud_match_scripts.rs |
| Hanzi Crosswords | [Hanzi Crosswords](crosswords.md) | game_interactions.rs |
| Classifier Market | [Classifier Market](classifier-market.md) | mini_game_scenarios/classifier.rs |
| Listening Navigator | [Listening Navigator](listening-navigator.md) | mini_game_scenarios/navigator.rs |
| Sentence Relay | [Sentence Relay](sentence-relay.md) | ai_game_journeys.rs, mini_game_scenarios/sentence.rs |
| Market Bargain | [Market Bargain](market-bargain.md) | mini_game_scenarios/market.rs |
| Radical Forge | [Radical Forge](radical-forge.md) | mini_game_scenarios/radical.rs |
| Dialogue Quest | [Dialogue Quest](dialogue-quest.md) | ai_game_journeys.rs, mini_game_scenarios/dialogue.rs |

Other related activities: [Character Hunt](character-hunt.md), [deterministic round generation](round-generation.md).

## Shared ownership and evidence

Gallery navigation and browser page composition belong to Web; reusable game logic is in Exercises and Games (Icon Pairs). The shared mini-game setup, shell, summary, vocabulary selection and recording adapter are under `zipeek-web/src/games/`. Local page state is not a durable Practice session. A game can record a typed completed result through the optional history service; recording does not grant mastery. See [learning evidence](../learning-practice/practice/learning-evidence.md) and [personal storage](../dictionary-data/personal/personal-data-storage.md).

All test filenames above are under `crates/zipeek-e2e/tests/`. Some are scenario modules rather than independently runnable suites. Authored journeys are not passing results; verify availability, start, answer, retry, completion, restart, navigation and accessibility under the [testing contract](../testing-quality/acceptance/testing.md).
