# Future activity sequencing and acceptance

Part of the [Zipeek — Future Exercise and Game Catalogue](../../future.md) contract.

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
- Dialogue Response Selection: source implementation exists as Complete the Chat (dialogue-response); verification remains, not a second implementation.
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
