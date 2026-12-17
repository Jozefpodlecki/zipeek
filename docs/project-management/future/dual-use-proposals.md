# Future dual-use activities

Part of the [Zipeek — Future Exercise and Game Catalogue](../../future.md) contract.

## 5. Dual-use activities

Dual-use activities should share domain models, generation logic, evaluators and reusable components, while maintaining distinct Practice and Game session orchestration.

### DU-01 — Tone Identification

Existing [Tone Detective](../../games/tone-detective.md) covers the game form. A separately admitted Practice definition is proposed; do not duplicate the existing game.

**Proposed ID:** `tone-identification`

**Objective:** Improve Mandarin auditory tone discrimination.

**Core mechanics:**
- Play an isolated syllable or word.
- Identify the corresponding tone.
- Provide corrective pronunciation feedback.

**Practice mode:**
- Controlled tone distribution.
- Accuracy-based evaluation.
- Repeatable auditory assessment.

**Game mode:**
- Timed identification rounds.
- Streaks and score multipliers.
- Progressive difficulty through Tone Detective.

**Reuse:** Tone Detective, Listening Choice and audio infrastructure.

**Requirements:** Reliable tone-specific audio.

**Complexity:** Low.

### DU-02 — Measure Word Selection

Existing [Classifier Market](../../games/classifier-market.md) covers an authored game form. The proposed Practice contract is distinct.

**Proposed ID:** `measure-word-choice`

**Objective:** Develop correct Mandarin classifier usage.

**Core mechanics:**
- Present a noun or noun phrase.
- Select the appropriate measure word.
- Explain classifier usage.

**Example:** 三 ___ 书 → 本.

**Practice mode:**
- Targeted classifier assessment.
- Contextual examples.
- Acceptance of valid alternatives.

**Game mode:**
- Shopping or classification challenges.
- Timed rounds.
- Progressive difficulty through Classifier Market.

**Reuse:** Existing classifier domain and Fill Blank.

**Complexity:** Low.

### DU-03 — Antonym Challenge

**Proposed ID:** `antonym-challenge`

**Objective:** Strengthen semantic relationships and vocabulary retrieval.

**Core mechanics:**
- Present a target word.
- Identify or retrieve an appropriate antonym.

**Example:** 容易 → 困难.

**Practice mode:**
- Multiple-choice discrimination.
- Independent typed recall.
- Context-aware evaluation.

**Game mode:**
- Opposite-pair matching.
- Timed challenges.
- Combo-based scoring.

**Reuse:** Matching, Multiple Choice and text recall components.

**Requirements:** Curated antonym relationships.

**Complexity:** Low.
