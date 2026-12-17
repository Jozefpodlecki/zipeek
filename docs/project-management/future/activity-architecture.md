# Future activity architecture and catalogue adjustments

Part of the [Zipeek — Future Exercise and Game Catalogue](../../future.md) contract.

## 1. Overview

This catalogue records 20 originally proposed Mandarin learning activities for Zipeek, expanding coverage across phonetics, Hanzi structure, grammar, vocabulary acquisition, listening comprehension and practical language usage.

The proposed activities are classified into three categories:

| Category | Count | Purpose |
|---|---:|---|
| Practice | 12 | Structured learning and assessment |
| Games | 5 | Interactive challenges and skill reinforcement |
| Dual use | 3 | Shared learning mechanics with distinct Practice and Game experiences |
| **Total** | **20** | |

Complete the Chat now has source implementation and authored tests. Tone Detective and Classifier Market already cover related game forms; new work must be separately scoped. Implementation should follow the ongoing Yew component, state management and lifecycle refactoring. Where possible, activities should reuse existing domain logic, interaction components and infrastructure.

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
