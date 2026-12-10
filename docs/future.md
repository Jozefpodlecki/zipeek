# Zipeek — Future Exercise and Game Catalogue

The separate [approved AI Tutor feature](learning-practice/ai-tutor/README.md) has its own [implementation roadmap](learning-practice/ai-tutor/implementation-roadmap.md). It is deferred until curated dictionary, difficulty and foundational UI/UX readiness; it does not replace this exercise catalogue or authorize immediate implementation.

## 1. Overview

This document proposes 20 additional Mandarin learning activities for Zipeek, expanding coverage across phonetics, Hanzi structure, grammar, vocabulary acquisition, listening comprehension and practical language usage.

The proposed activities are classified into three categories:

| Category | Count | Purpose |
|---|---:|---|
| Practice | 12 | Structured learning and assessment |
| Games | 5 | Interactive challenges and skill reinforcement |
| Dual use | 3 | Shared learning mechanics with distinct Practice and Game experiences |
| **Total** | **20** | |

Implementation should follow the ongoing Yew component, state management and lifecycle refactoring. Where possible, activities should reuse existing domain logic, interaction components and infrastructure.

## 2. Design principles

- Maintain separation between Practice sessions and Game sessions.
- Keep linguistic rules, question generation and evaluation in pure Rust domain modules.
- Extract reusable Yew activity components independently of page-level orchestration.
- Prefer deterministic question generation and evaluation where practical.
- Use curated linguistic datasets for exercises requiring contextual accuracy.
- Avoid unnecessary dependencies on AI services.
- Preserve session recovery, accessibility and lifecycle guarantees.
- Distinguish learning evidence from game scores.
- Reuse existing game implementations rather than introducing competing activities with equivalent mechanics.

## 3. Proposed Practice exercises

### EX-01 — Pinyin Minimal Pairs

**Proposed ID:** `pinyin-minimal-pairs`

**Objective:** Improve auditory discrimination between commonly confused Mandarin phonemes.

**Mechanics:**
- Play a syllable or word.
- Present phonetically similar Pinyin alternatives.
- Require the learner to identify the correct pronunciation.
- Provide contrastive pronunciation feedback.

**Examples:** z/zh, c/ch, s/sh, n/l, in/ing, en/eng.

**Reuse:** Listening Choice, audio playback, Pinyin utilities.

**Complexity:** Medium.

### EX-02 — Aspect Particle Selection

**Proposed ID:** `aspect-particle-choice`

**Objective:** Develop understanding of Mandarin aspect markers.

**Mechanics:**
- Present a sentence with a missing aspect particle.
- Supply sufficient semantic context.
- Select the appropriate particle.
- Explain the grammatical distinction.

**Examples:** 了、过、着.

**Reuse:** Fill Blank and shared choice components.

**Requirements:** Curated contextual sentences and accepted answer alternatives.

**Complexity:** Medium.

### EX-03 — Structural Particle Selection

**Proposed ID:** `de-particle-choice`

**Objective:** Distinguish the grammatical functions of 的、地 and 得.

**Mechanics:**
- Display an incomplete sentence.
- Select the correct structural particle.
- Provide a grammatical explanation.

**Example:** 他跑 ___ 很快。 → 得

**Reuse:** Fill Blank and Multiple Choice.

**Complexity:** Low.

### EX-04 — Question Formation

**Proposed ID:** `question-formation`

**Objective:** Develop the ability to construct Mandarin interrogative sentences.

**Mechanics:**
- Present a declarative sentence and transformation instruction.
- Construct the corresponding question using tokens or text input.
- Validate grammatically acceptable alternatives.

**Example:** 你喜欢喝茶。 → 你喜欢喝什么？

**Coverage:** 吗、什么、谁、哪里、怎么、为什么 and A-not-A constructions.

**Reuse:** Sentence Builder and Sentence Transformation.

**Complexity:** Medium.

### EX-05 — Time and Place Word Order

**Proposed ID:** `time-place-order`

**Objective:** Reinforce Mandarin sentence structure involving temporal and locative expressions.

**Mechanics:**
- Present shuffled sentence constituents.
- Arrange them into a natural Mandarin sentence.
- Explain the positioning of time, place, subject and verb phrases.

**Example:** 我昨天在家学习中文。

**Reuse:** Sentence Builder and tile-bank interactions.

**Requirements:** Support multiple valid word orders.

**Complexity:** Low–Medium.

### EX-06 — Collocation Builder

**Proposed ID:** `collocation-builder`

**Objective:** Teach natural combinations of Mandarin words.

**Mechanics:**
- Match compatible lexical items.
- Construct common verb-object or adjective-noun combinations.
- Provide contextual examples.

**Examples:** 做作业、开会、打电话.

**Reuse:** Matching and Character Builder.

**Requirements:** Curated collocation dataset.

**Complexity:** Medium.

### EX-07 — Synonym Discrimination

**Proposed ID:** `synonym-discrimination`

**Objective:** Distinguish semantically related vocabulary according to context and usage.

**Mechanics:**
- Present a contextual sentence.
- Offer words with similar meanings.
- Select the most appropriate word.
- Explain semantic and grammatical differences.

**Examples:** 知道/认识、觉得/以为、还是/或者.

**Reuse:** Fill Blank and Multiple Choice.

**Requirements:** Reviewed contrastive vocabulary datasets.

**Complexity:** Medium.

### EX-08 — Contextual Reading

**Proposed ID:** `contextual-reading`

**Objective:** Identify the correct pronunciation of polyphonic Chinese characters in context.

**Mechanics:**
- Display a word or sentence containing a polyphonic character.
- Select or enter the correct Pinyin.
- Explain pronunciation differences across contexts.

**Example:** 银行 — yínháng; 行走 — xíngzǒu.

**Reuse:** Type Pinyin, Multiple Choice and dictionary pronunciation data.

**Complexity:** Low–Medium.

### EX-09 — Free Vocabulary Recall

**Proposed ID:** `vocabulary-recall`

**Objective:** Develop independent vocabulary retrieval without recognition-based assistance.

**Mechanics:**
- Present a meaning, definition or contextual prompt.
- Require the learner to enter the corresponding Hanzi.
- Validate accepted vocabulary alternatives.
- Optionally provide progressive hints.

**Example:** Library → 图书馆.

**Reuse:** Dictionary lookup, text input and answer normalization.

**Requirements:** Chinese IME compatibility and sense-aware answer validation.

**Complexity:** Medium.

### EX-10 — Sentence Listening Comprehension

**Proposed ID:** `listening-comprehension`

**Objective:** Assess understanding of spoken Mandarin rather than exact transcription.

**Mechanics:**
- Play a sentence or short passage.
- Present a comprehension question.
- Require an answer based on the spoken content.
- Reveal the transcript after submission.

**Reuse:** Listening Choice, Audio Dictation and Reading Comprehension.

**Requirements:** Audio availability and reviewed comprehension questions.

**Complexity:** Medium.

### EX-11 — Complete the Chat (implementation WIP)

**ID:** `dialogue-response`

Implementation and deterministic E2E scenarios are authored; native/WASM compilation and browser acceptance remain outstanding. See [sentence exercises](architecture/modules/sentence-exercises.md).

**Objective:** Develop pragmatic competence and conversational appropriateness.

**Mechanics:**
- Present a conversational utterance.
- Offer several possible responses.
- Select an appropriate reply.
- Explain contextual suitability.

**Example:**

Prompt: 请问，洗手间在哪儿？

Response: 在那边，往左走。

**Reuse:** Multiple Choice, Conversation Practice and existing dialogue data.

**Complexity:** Medium.

### EX-12 — Handwriting From Memory

**Proposed ID:** `handwriting-recall`

**Objective:** Assess independent handwritten character production without visible tracing guides.

**Mechanics:**
- Present a meaning, pronunciation or other identifying prompt.
- Capture handwritten strokes on a blank grid.
- Compare the result against canonical character data.
- Provide feedback on structure and stroke execution.

**Reuse:** Existing Hanzi handwriting engine and Write Hanzi components.

**Requirements:** Validation of unconstrained handwriting evaluation.

**Assessment:** Practice-only or self-assessed until evaluator reliability is established.

**Complexity:** Medium–High.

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

## 5. Dual-use activities

Dual-use activities should share domain models, generation logic, evaluators and reusable components, while maintaining distinct Practice and Game session orchestration.

### DU-01 — Tone Identification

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

## 6. Shared architecture

### 6.1 Architectural separation

The proposed architecture distinguishes four responsibilities:

| Layer | Responsibility |
|---|---|
| Practice host | Session configuration, sequencing, assessment, feedback and persistence |
| Game host | Rounds, timers, lives, scores, difficulty and progression |
| Activity components | Learner interaction, input capture and local presentation state |
| Domain logic | Question generation, linguistic validation and deterministic evaluation |

Practice and Games should consume shared activity components without importing each other's page-level implementations.

### 6.2 Reusable interaction components

The proposed catalogue can be implemented using a relatively small collection of reusable interaction primitives:

| Interaction | Consumers |
|---|---|
| Choice selection | Tone Identification, Minimal Pairs, Contextual Reading, Dialogue Response |
| Cloze selection | Aspect Particles, Structural Particles, Measure Words, Synonym Discrimination |
| Tile composition | Hanzi Decomposition, Question Formation, Word Order |
| Pair matching | Collocations, Antonyms |
| Text recall | Free Vocabulary Recall, Antonyms, Number Master |
| Character grid | Hanzi Impostor, Character Hunt |
| Sequence ordering | Dialogue Puzzle, sentence ordering |
| Audio playback | Tone Identification, Minimal Pairs, Listening Comprehension |
| Stroke capture | Write Hanzi, Handwriting Recall |

Components should remain narrowly scoped and should not contain unrelated host-level responsibilities.

### 6.3 State ownership

| State | Owner |
|---|---|
| Local answer selection | Activity component |
| Selected tiles and drag state | Activity component |
| Question and configuration | Session host |
| Answer evaluation | Domain evaluator |
| Practice progress | Practice host |
| Game score, lives and timer | Game host |
| Session persistence | Session service |
| Learning evidence | Evidence service |
| Browser resources | Lifecycle-aware component or hook |

The activity reports learner actions and outcomes. The host determines progression and persistence.

## 7. Existing catalogue adjustments

The existing Practice catalogue contains activities whose presentation and interaction mechanics are strongly game-oriented.

| Activity | Proposed action |
|---|---|
| Word Mosaics | Relocate to Games |
| Character Hunt | Relocate to Games and extract reusable activity components |
| Matching | Retain in Practice |
| Character Builder | Retain in Practice |
| Story Builder | Retain in Practice; consider a separate game mode |
| Sentence Builder | Retain in Practice |
| Write Hanzi | Retain in Practice |

Relocation should preserve compatibility with existing exercise identifiers, persisted sessions and historical results.

A game-oriented activity may remain eligible for structured learning sessions where it provides valid pedagogical evidence.

## 8. Implementation priorities

### Phase A — Architectural preparation

1. Complete the ongoing Yew state and lifecycle refactoring.
2. Establish activity ownership boundaries.
3. Remove cross-page component dependencies.
4. Use Character Hunt as the initial shared-component vertical slice.
5. Establish catalogue registration and lifecycle consistency tests.

### Phase B — Next ten Practice activities

| Order | Activity | Complexity |
|---:|---|---|
| 1 | Free Vocabulary Recall | Medium |
| 2 | Tone Identification | Low |
| 3 | Pinyin Minimal Pairs | Medium |
| 4 | Contextual Reading | Low–Medium |
| 5 | Measure Word Selection | Low |
| 6 | Structural Particle Selection | Low |
| 7 | Aspect Particle Selection | Medium |
| 8 | Collocation Builder | Medium |
| 9 | Synonym Discrimination | Medium |
| 10 | Sentence Listening Comprehension | Medium |

### Phase C — Additional Practice activities

- Question Formation.
- Time and Place Word Order.
- Dialogue Response Selection.
- Handwriting From Memory.
- Antonym Challenge.

### Phase D — Games expansion

- Radical Detective.
- Hanzi Decomposition.
- Hanzi Impostor.
- Dialogue Puzzle.
- Number Master.
- Game variants of dual-use activities.

## 9. Pedagogical considerations

Activities should contribute to existing broad learning skills where their evaluation provides sufficient evidence.

| Skill | Relevant activities |
|---|---|
| Recognition | Radical Detective, Hanzi Impostor, Antonyms, Hanzi Decomposition |
| Listening | Tone Identification, Minimal Pairs, Listening Comprehension |
| Pronunciation knowledge | Contextual Reading, Tone Identification |
| Recall | Free Vocabulary Recall, Antonyms |
| Writing | Handwriting From Memory |
| Usage | Measure Words, Particles, Collocations, Synonyms, Questions, Word Order, Dialogue |
| Applied comprehension | Number Master, Dialogue Puzzle |

Pronunciation knowledge must not be treated as verified pronunciation production.

Game scores must not directly become acquisition scores. Validated individual learning outcomes may contribute evidence independently of recreational scoring.

## 10. Acceptance criteria

Every new activity should satisfy the applicable requirements before being considered complete.

- [ ] Stable activity or exercise identifier.
- [ ] Versioned question and configuration contracts.
- [ ] Validated question generation.
- [ ] Deterministic generation where applicable.
- [ ] Correct and unambiguous distractors.
- [ ] Support for legitimate answer alternatives.
- [ ] Correct, incorrect and assisted outcomes where applicable.
- [ ] Clear educational feedback.
- [ ] Defined state ownership.
- [ ] Session interruption and recovery support where applicable.
- [ ] Protection against stale asynchronous callbacks.
- [ ] Browser resource cleanup.
- [ ] Keyboard and mobile accessibility.
- [ ] Domain-level unit tests.
- [ ] Catalogue and registry consistency tests.
- [ ] Complete browser E2E coverage.
- [ ] Appropriate persistence and evidence authority.

Additional requirements for Games:

- [ ] Round lifecycle.
- [ ] Pause and resume behaviour.
- [ ] Difficulty progression.
- [ ] Score calculation.
- [ ] Timer cleanup where applicable.
- [ ] Restart behaviour.
- [ ] Completion summary.

## 11. Open design decisions

The following decisions should be resolved incrementally during implementation:

- Whether specialised grammar activities require independent exercise definitions or configurable variants of existing exercise engines.
- Whether Radical Detective and Number Master should become standalone games or extensions of existing games.
- Which game outcomes qualify as durable learning evidence.
- How curated linguistic datasets should be stored, versioned and validated.
- How handwriting recall should be evaluated reliably.
- Which activities require persisted local interaction state.
- How relocated activities remain compatible with existing sessions and historical results.

## 12. Summary

The proposed catalogue expands Zipeek across 20 additional learning activities without requiring 20 independent interaction engines.

The intended architectural direction is:

**Practice:** Learn, assess and consolidate.

**Games:** Play, challenge and reinforce.

**Activities:** Reusable interaction components and linguistic domain logic powering both.

The immediate priority is completing the Yew component refactoring and establishing these ownership boundaries before substantially expanding the catalogue.
