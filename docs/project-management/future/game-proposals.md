# Future game activities

Part of the [Zipeek — Future Exercise and Game Catalogue](../../future.md) contract.

## 4. Proposed Games

### GM-01 — Radical Detective

**Proposed ID:** `radical-detective`

**Objective:** Reinforce radical recognition and character classification.

**Gameplay:**
- Identify the dictionary radical of a character.
- Progress through increasingly difficult character sets.
- Introduce radical families, timed rounds and streak bonuses.

**Example:** 河 → 氵.

**Reuse:** Radical Forge and shared choice interactions.

**Recommendation:** Implement initially as an extension or mode of Radical Forge rather than a separate competing game.

**Complexity:** Low.

### GM-02 — Hanzi Decomposition

**Proposed ID:** `hanzi-decomposition`

**Objective:** Develop understanding of Chinese character components and spatial structures.

**Gameplay:**
- Assemble characters from component tiles.
- Place components into appropriate spatial positions.
- Unlock increasingly complex character structures.

**Example:** 日 + 月 → 明.

**Coverage:** Left-right, top-bottom and enclosure structures.

**Reuse:** Character Builder, tile interactions and character rendering.

**Requirements:** Curated character decomposition data.

**Complexity:** Medium.

### GM-03 — Hanzi Impostor

**Proposed ID:** `hanzi-impostor`

**Objective:** Improve visual discrimination between similar Chinese characters.

**Gameplay:**
- Display a grid containing visually similar characters.
- Identify the target or mismatching character.
- Increase grid size and visual similarity across levels.
- Reward accuracy, speed and consecutive correct answers.

**Examples:** 未/末、本/木、土/士、人/入.

**Reuse:** Character Hunt and shared character-grid components.

**Requirements:** Confusable-character dataset.

**Complexity:** Low–Medium.

### GM-04 — Dialogue Puzzle

**Proposed ID:** `dialogue-sequencing`

**Objective:** Reinforce conversational sequencing and discourse comprehension.

**Gameplay:**
- Present shuffled conversational turns.
- Reconstruct a coherent dialogue.
- Progress towards longer and more complex conversations.
- Introduce contextual clues and branching scenarios.

**Scenarios:** Restaurants, shopping, transport, hotels and everyday interactions.

**Reuse:** Sentence Builder, ordering components and dialogue domain models.

**Requirements:** Reviewed dialogue sequences and alternative valid orderings.

**Complexity:** Medium.

### GM-05 — Number Master

**Proposed ID:** `number-quantities`

**Objective:** Develop fluency with Mandarin numerical expressions.

**Gameplay:**
- Convert spoken or written Chinese numbers into digits.
- Interpret prices, dates, quantities and telephone numbers.
- Complete timed numerical challenges.
- Progress towards larger numerical units and contextual calculations.

**Example:** 三万五千二百 → 35,200.

**Coverage:** 万、亿、currency, decimals, dates and quantities.

**Reuse:** Market Bargain and Time Weaver.

**Recommendation:** Explore implementation as additional modes within existing numerical games before introducing a separate game.

**Complexity:** Low–Medium.
