# Documentation index

Zipeek is a Mandarin Chinese dictionary and learning application. These pages describe current behavior, operating instructions, and engineering contracts. Features that still need implementation or acceptance are identified as such.

## For learners

| Topic | Guide |
| --- | --- |
| First steps | [Getting started](getting-started/README.md) |
| Icon Pairs | [Icon Pairs](games/icon-pairs.md) |
| Find and hear words | [Dictionary Browse](dictionary-data/dictionary-browse.md) |
| Build a practice session | [Practice overview](learning-practice/practice/practice-overview.md) |
| Study grammar and vocabulary | [Themes and courses](learning-practice/courses/themes-and-courses.md) |
| Write characters | [Write Hanzi](learning-practice/hanzi/write-hanzi-activity.md) |
| Save or export learning data | [Personal data](dictionary-data/personal/personal-data-storage.md) |
| Sources and credits | [Credits](CREDITS.md) |

## For developers and agents

| Topic | Guide |
| --- | --- |
| Crate boundaries | [Architecture](architecture/architecture.md) |
| Living Panorama | [Header artwork and Knowledge Profile](product-ux/foundation/living-panorama.md) |
| Canonical difficulty | [Zipeek Difficulty Framework](learning-practice/pedagogy/difficulty-framework.md) |
| AI tool execution | [AI tools](architecture/modules/ai-tools.md) |
| Compiler acquisition, enrichment and recovery | [Data compiler](architecture/modules/data-compiler.md) |
| Code conventions | [Coding standards](engineering/coding-standards.md) |
| Agent approvals, verification and delivery | [Agent workflow](engineering/agent-workflow.md) |
| Curate vocabulary | [Editorial workflow](dictionary-data/editorial-workflow.md) |
| Chinese classifier associations | [Classifier CSV workflow](dictionary-data/vocabulary/classifiers.md) |
| Compile and generate | [Lexical protocol](dictionary-data/schema/lexical-protocol.md), [Regeneration](dictionary-data/schema/regeneration.md) |
| Database tables and indexes | [Schema](dictionary-data/schema/schema.md) |
| Browser database | [Runtime](dictionary-data/schema/runtime.md) |
| Build and test | [CI](build-deployment/ci.md), [Testing](testing-quality/acceptance/testing.md), [E2E architecture](testing-quality/e2e/e2e-architecture.md) |
| Active work | [Current state](project-management/current.md), [Open issues](issues/OPEN.md) |
| Approved policy | [Decisions](project-management/decisions/index.md) |

## Documentation rules

Maintain current descriptions rather than dated implementation reports. Inspect code, manifests and tests before changing a specification. Separate approved behavior from implementation and actual test evidence. Preserve source licensing and unresolved work. Agent instructions live in the repository root `AGENTS.md`. The current source handoff lives in root `RELEASE_NOTES.md`, outside the Docs route.

After editing documents, run `cargo make docs` and `cargo make docs-validate`. The generated catalogue lists the current document tree, and a separate lazy-loaded inverted index supports term search. The web build copies the source docs tree. Use relative links for internal articles and assets.
