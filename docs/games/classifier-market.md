# Classifier Market

Choose the correct Chinese measure word for each authored question. Starter mode uses the authored `CLASSIFIER_QUESTIONS` list; a selected vocabulary population filters eligible questions through `classifier_rounds`. A vocabulary selection with zero compatible questions cannot start. Available question count therefore is not the size of the dictionary or Word Set.

The Web `games/catalogue/mini_games/classifier_page.rs` page controls setup and session identity, and `classifier.rs` presents the round. The portable `zipeek-exercises::mini_games::ClassifierState` handles answers, progress, notices, mistakes and restart. Changing vocabulary/eligible rounds resets setup and creates a new session rather than altering an in-flight round. Completion records question indices and mistake count subject to recording consent.

Verify the authored classifier mini-game scenarios, starter/filtered inventory, disabled empty sources, error/retry, mistakes, summary and restart. The approved presentation and inventory issue [ISS-025](../issues/games/ISS-025-classifier-market-presentation-and-inventory.md) remains open until current browser evidence is available.
