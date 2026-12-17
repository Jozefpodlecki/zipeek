# Radical Forge

Identify the building blocks of Chinese characters using authored questions. Answer each item, review feedback and proceed to the summary. This is a radical-recognition activity, not free-form character drawing or a complete decomposition engine.

The Web `games/catalogue/mini_games/radical_page.rs` controller delegates answer/progression state to the Exercises radical model in `mini_games/radical.rs`. The shared setup, shell and summary provide navigation and mistakes/progress presentation. Optional history must remain separate from mastery projection.

Verify the radical mini-game scenario module, actual available questions, feedback, restart and presentation. The outstanding inventory and presentation requirement is [ISS-026](../issues/games/ISS-026-radical-forge-presentation-and-inventory.md). Proposed Radical Detective should be considered an extension before adding a competing game.
