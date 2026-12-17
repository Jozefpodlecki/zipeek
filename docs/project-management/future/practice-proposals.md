# Future Practice activities

Part of the [Zipeek — Future Exercise and Game Catalogue](../../future.md) contract.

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

Implementation and deterministic E2E scenarios are authored; native/WASM compilation and browser acceptance remain outstanding. See [sentence exercises](../../architecture/modules/sentence-exercises.md).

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
