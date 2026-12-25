# Documentation index

Zipeek is a Mandarin Chinese dictionary and learning application. These are the maintained guides for learners, contributors and operators. In the app, open **Docs** to browse the topic tree or search the same articles. Source implementation, approved behavior and verified acceptance are distinct.

## Find your starting point

| I want to… | Start here |
| --- | --- |
| Learn how to use Zipeek | [Learner guide](getting-started/README.md) |
| Run a local source checkout | [Local development](getting-started/local-development.md) |
| Diagnose a local runtime or installation failure | [Troubleshooting](getting-started/troubleshooting.md) |
| Find a build or maintenance command | [Development commands](build-deployment/commands.md) |
| Port the desktop application to Linux | [Linux desktop porting plan](build-deployment/linux-desktop.md) |
| Understand where code belongs | [Crate responsibility register](architecture/crate-responsibilities.md) |
| Contribute code or documentation | [Engineering guide](engineering/README.md) |
| Start an agent session or receive a handoff | [Agent execution profiles](engineering/agent-execution-profiles.md) |
| Review active work or a problem | [Project management](project-management/README.md), [open issues](issues/OPEN.md) |

## For learners

- [Learning and Practice](learning-practice/README.md): vocabulary, courses, handwriting, pedagogy and translation.
- [AI Tutor — approved future feature](learning-practice/ai-tutor/README.md): adaptive learning specification; not yet available in the app.
- [Game guides](games/README.md): learning games and rules.
- [Dictionary Browse](dictionary-data/dictionary-browse.md): find and hear words.
- [Personal data](dictionary-data/personal/personal-data-storage.md): backup, privacy and storage boundaries.
- [Product and UX](product-ux/README.md): intended behavior and presentation.
- [Credits](CREDITS.md): third-party sources and licensing.

## For developers and agents

- [Active implementation queue](todo/README.md): ten scoped work packages with dependencies and acceptance criteria.

- [Architecture](architecture/README.md): system, crate and module boundaries.
- [Engineering](engineering/README.md): code, agent workflow and Docs publication.
- [Build and deployment](build-deployment/README.md): local setup, CI, services, packaging and commands.
- [Dictionary and data](dictionary-data/README.md): lexical source, schema, refinement and regeneration.
- [Testing and quality](testing-quality/README.md): verification, acceptance and E2E.
- [Project management](project-management/README.md): current work, decisions and future plans.
- [Issue library](issues/README.md): issue provenance, reports and status.

- [Adaptive material selection](learning-practice/practice/material-selection.md): shared Practice and AI Tutor priorities, evidence and retrieval policy.

## Documentation rules

Follow [documentation maintenance](project-management/documentation-quality.md). Each domain has an entry guide; specialist articles retain their own canonical contracts. Existing document paths are stable. Root `README.md`, `AGENTS.md` and `RELEASE_NOTES.md` are repository entry/handoff files, not in-app articles; their detailed policies and instructions live here.
