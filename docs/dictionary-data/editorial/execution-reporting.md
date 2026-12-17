# Editorial execution, reporting and difficulty enrichment

Part of the [Zipeek — Canonical lexical dataset refinement](../../DATASET_REFINEMENT.md) contract.

## 19. Documentation and metadata

Update `metadata.json` according to its existing schema.

Update the current editorial checkpoint in:

`docs/project-management/current.md`

The checkpoint must reflect actual compiler audit results.

Update:

`docs/dictionary-data/editorial-workflow.md`

Ensure the persistent workflow explicitly includes:

- Mandatory semantic classification review.
- Mandatory part-of-speech review.
- Sense-specific category assignment.
- Appropriate handling of uncategorizable senses.
- Classification coverage auditing.
- Reviewed-status requirements.
- Manual editorial restrictions.
- Resumability across agent sessions.

Future agents must be able to continue without access to the original conversation or this complete prompt.

Maintain documentation for both application users and developers.

Do not create:

- Historical release documents.
- Dated progress reports.
- Completed-task archives.
- Redundant editorial logs.
- Duplicate architectural explanations.
- Agent-oriented progress dumps in the root README.

Keep the root README focused on developer onboarding.

Update existing maintained documentation instead of accumulating historical documents.

Generated documentation assets should follow the current repository generation workflow and source-control conventions.

Do not manually embed complete Markdown documents into documentation navigation indexes.

## 20. Scope control

The primary task is lexical refinement.

Authorized secondary work includes:

- Semantic classification backfill.
- Part-of-speech correction.
- Classification coverage auditing.
- Relevant compiler validation improvements.
- Editorial workflow documentation.
- Current metadata and checkpoint maintenance.

Do not introduce unrelated changes to:

- Rust application architecture.
- UI components.
- Database schema.
- Course architecture.
- Dependencies.
- Cargo manifests.
- Build workflows.
- Original source datasets.
- Documentation unrelated to lexical refinement.

If an existing implementation issue prevents validation, investigate and report it explicitly.

Do not silently redesign unrelated systems.

Respect the existing repository conventions and user-authored changes.

## 21. Execution expectations

Begin actual repository work immediately.

Do not return merely a proposed plan.

Do not repeatedly ask for permission to continue an already authorized editorial task.

Do not stop after a handful of entries solely to provide a progress report.

Perform substantial, productive editorial work during each session.

Aim for at least ten minutes of productive work per substantial increment where the execution environment permits.

Check the execution time when available.

Do not artificially wait to satisfy a duration target.

Do not sacrifice linguistic accuracy to increase entry counts.

Do not introduce automated semantic classification or automated conversion scripts to increase throughput.

Progress reports must not terminate the work unnecessarily.

When approaching execution or context limits:

1. Complete the current lexical entry or classification correction.
2. Validate accumulated changes.
3. Update metadata.
4. Update the current editorial checkpoint.
5. Leave the repository in a clean, resumable state.

Do not claim to have edited files that have not actually been modified.

## 22. Final report

After completing a substantial increment, report actual results.

### Lexical progress

- Newly authored canonical entries.
- Newly authored senses.
- Total canonical entries.
- Total senses.
- Reviewed entries.
- Pending entries.
- Corrections to existing entries.
- Corrections to existing senses.
- Remaining capacity in the current JSONL batch.

### Classification progress

- Category coverage before and after.
- Number of newly categorized senses.
- Number of corrected category assignments.
- Number of removed incorrect category assignments.
- Number of remaining uncategorized senses.
- Number of reviewed senses for which no category applies, where determinable.
- Number of unresolved classification cases.
- Part-of-speech coverage before and after.
- Number of corrected grammatical classifications.
- Number of semantic categories currently represented.

Do not present classification coverage percentages as evidence of quality without examining whether the assignments are meaningful.

### Source coverage

- Additional distinct source records accounted for.
- Source-specific coverage statistics.
- First unaccounted CC-CEDICT record.
- First pending CC-CEDICT record.
- Next unaccounted headword.

### Continuation checkpoint

- Current JSONL batch.
- Next lexical ID.
- Next sense ID.
- Remaining batch capacity.
- Outstanding linguistic uncertainties.

### Verification

- Commands executed.
- Validation results.
- Compiler audit results.
- WIP Protobuf compilation result.
- Source checksum verification.
- Files modified.
- Compiler tests executed, if applicable.
- Checks that could not be performed.

Clearly distinguish completed work from recommendations, outstanding tasks and unverified assumptions.

## 23. Execution order

Follow this order:

1. Inspect the repository and establish the actual checkpoint.
2. Audit existing semantic and grammatical classification coverage.
3. Manually correct existing category assignments and missing categories.
4. Manually correct existing parts of speech.
5. Review affected editorial statuses.
6. Extend compiler classification auditing where required.
7. Validate the corrected existing dataset.
8. Update the persistent editorial workflow documentation.
9. Resume sequential CC-CEDICT processing.
10. Manually reconcile all relevant source evidence.
11. Explicitly classify each new lexical sense.
12. Append canonical JSONL entries.
13. Validate and compile the WIP artifact.
14. Update metadata and the current checkpoint.
15. Report actual completed work.

If the existing classification backfill cannot be completed within a single session, leave a precise, resumable classification checkpoint.

Do not skip the remaining backfill and resume bulk lexical acquisition prematurely.

**Begin now. Inspect the actual repository, correct the existing classification deficiencies, and continue manual canonical lexical refinement. Make real changes to the JSONL and validate them. Do not return merely an implementation proposal.**
## Canonical difficulty enrichment (next stage)

Use the [Zipeek Difficulty Framework](../../learning-practice/pedagogy/difficulty-framework.md) for Hanzi, vocabulary and grammar profiles. Consult versioned rubric definitions and preserve unknown values. AI-authored subjective assessments remain staged proposals with provenance; deterministic source data and score arithmetic remain compiler-owned. No canonical difficulty values are accepted by the methodology-only checkpoint.


### R816 continuation

The compiler now has authored indexed lookup, a resumable `refine` command, `proposal-validate`, and explicit detached `proposal-accept`. See [editorial workflow](../editorial-workflow.md) for command syntax and safety boundaries. Two staged batches cover records 2941–2960 and 2961–2975; neither has been promoted. The active continuation point remains 2940 with earlier gaps. Real-model refinement, local compilation and editorial review remain required.
