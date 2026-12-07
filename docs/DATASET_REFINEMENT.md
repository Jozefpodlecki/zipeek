# Zipeek — Canonical lexical dataset refinement

## 1. Objective

Continue building Zipeek's canonical Chinese lexical dataset through manual linguistic refinement, reconciliation and enrichment of the original dictionary sources.

The objective is not simply to convert CC-CEDICT into JSONL. The objective is to create a comprehensive, semantically classified, linguistically accurate and structurally normalized lexical dataset suitable for:

- Dictionary browsing and search.
- Thematic vocabulary exploration.
- HSK preparation.
- Vocabulary acquisition.
- Grammar learning.
- Course content.
- Contextual exercises.
- Reading and writing exercises.
- Semantic vocabulary relationships.
- Targeted learning activities.

The canonical data pipeline is:

JSONL → Protobuf → DuckDB → Application

JSONL is the authoritative authored lexical representation. Protobuf and DuckDB are generated artifacts.

Accuracy, semantic completeness and consistency take precedence over throughput.

## 2. Establish the current state

Before making changes:

- Read `AGENTS.md`.
- Read `docs/project-management/current.md`.
- Read `docs/dictionary-data/editorial-workflow.md`.
- Read the current lexical protocol documentation.
- Inspect `crates/zipeek-data-compiler/data/metadata.json`.
- Inspect the existing numbered JSONL batches.
- Inspect the Rust lexical protocol definitions.
- Inspect the Protobuf schema.
- Inspect the compiler validation and auditing implementation.
- Inspect the semantic category taxonomy.
- Inspect the part-of-speech taxonomy.
- Inspect the available grammar pattern identities.
- Inspect the existing source snapshot registry.

Run:

```powershell
cargo run --release -p zipeek-data-compiler -- audit
```

Use the actual repository state and audit output to determine:

- Existing canonical entry count.
- Existing sense count.
- Reviewed and pending entry counts.
- Lexical identity high-water mark.
- Sense identity high-water mark.
- Current JSONL batch.
- Remaining batch capacity.
- First unaccounted CC-CEDICT record.
- Outstanding source coverage.
- Existing classification coverage.

Do not assume that previously documented checkpoints are accurate.

The canonical JSONL, metadata and compiler audit are authoritative.

## 3. Original source datasets

Cross-reference the following five pinned source datasets under `crates/zipeek-db-gen/data/`:

1. `cedict_ts.u8`
2. `chinese_proverbs.csv`
3. `成语及俗语词典.json`
4. `classifications/cc-cedict-2026-10-26-classified.json`
5. `hsk-complete-a66fd30.json`

Use the snapshot identities, checksums and record identity conventions defined in `metadata.json`.

These datasets are reference evidence, not the canonical application dataset.

Do not modify, relocate, regenerate, reformat or delete the original source files.

Verify source checksums and record counts before commencing editorial work.

Do not silently replace a pinned source with a newer version.

Do not change source licensing status without verified licensing evidence.

## 4. Immediate priority: correct existing classification coverage

Before appending additional lexical entries, manually audit the existing canonical dataset.

A previous audit of the R764 dataset reported:

- 481 canonical entries.
- 810 lexical senses.
- 217 entries with at least one semantic category.
- 264 entries without any semantic categories.
- 245 categorized senses.
- 565 uncategorized senses.
- 229 reviewed entries without semantic categories.
- 59 senses without part-of-speech assignments.

These figures are historical reference points. Recalculate them against the actual current repository.

The insufficient classification coverage is an editorial defect that must be addressed before continuing large-scale lexical acquisition.

Do not assume that an existing `reviewed` status guarantees complete semantic or grammatical classification.

### Classification backfill requirements

Individually examine every existing lexical sense, including senses that already have categories.

For each sense:

1. Understand its actual semantic meaning.
2. Determine its grammatical function.
3. Inspect the authoritative category taxonomy.
4. Examine relevant inclusion and exclusion criteria.
5. Assign all genuinely applicable semantic categories.
6. Prefer specific, meaningful categories over excessively broad categories.
7. Review existing category assignments for accuracy.
8. Remove incorrect or redundant assignments.
9. Assign or correct applicable parts of speech.
10. Review qualifiers, regional restrictions and lexical kind.
11. Verify associated source evidence.
12. Record unresolved uncertainty using the existing editorial status mechanism.

Preserve all existing lexical and sense identities.

Do not rewrite unrelated fields unnecessarily.

Perform the corrections directly in the canonical JSONL.

Do not merely generate an audit report or propose a future correction.

## 5. Semantic category taxonomy

Use the existing `categories.csv` as the authoritative semantic taxonomy.

Resolve its actual location from the repository.

The taxonomy contains stable numeric category identities. Do not invent, renumber or repurpose these identities.

Read the category definitions, inclusion criteria and exclusion criteria rather than relying solely on category labels.

Semantic categories must describe the meaning of an individual lexical sense.

Categories are not substitutes for:

- Parts of speech.
- Lexical kinds.
- Usage qualifiers.
- Regional restrictions.
- Historical status.
- Formality.
- HSK levels.
- Grammar pattern identities.
- Pronunciation characteristics.

Categories must be assigned at the sense level using the existing `category_ids` representation.

Do not flatten sense-specific categories into an entry-wide classification.

A polysemous word may have different semantic categories for different senses.

Assign multiple categories where the meaning genuinely belongs to multiple semantic domains.

Do not assign multiple categories merely to increase coverage.

Avoid redundant parent and child category assignments unless the existing taxonomy and query semantics explicitly require them.

### Example

The following sense was previously left uncategorized:

```json
{
  "id": 810,
  "glosses": [
    "happy on the one hand and worried on the other"
  ]
}
```

It belongs to entry 481:

`一则以喜，一则以忧`

The applicable category previously identified was:

`28 — Emotions and feelings`

The corrected sense is:

```json
{
  "id": 810,
  "glosses": [
    "happy on the one hand and worried on the other"
  ],
  "category_ids": [28]
}
```

Verify the category identity against the current taxonomy before applying this correction.

This demonstrates the intended semantic classification process.

Do not turn this example into a keyword-based classification rule.

## 6. Mandatory classification review

Every lexical sense must undergo explicit semantic classification review.

However, not every sense necessarily requires a semantic category.

Some grammatical particles, structural markers, bound morphemes, function words and other grammatical expressions may not correspond to an appropriate semantic domain.

Distinguish between:

- A correctly categorized sense.
- A sense reviewed against the taxonomy for which no category applies.
- A sense whose classification remains unresolved.
- A sense that has not yet undergone classification review.

Do not treat these states as equivalent.

Where the existing protocol cannot represent these distinctions explicitly, document the limitation and use the existing editorial mechanisms appropriately.

Do not introduce unsupported JSONL fields.

Do not force meaningless categories onto grammatical expressions merely to achieve 100% statistical coverage.

A sense that clearly belongs to an existing semantic category must not remain uncategorized because classification was overlooked.

An entry must not be marked reviewed merely because its English gloss has been checked.

Reviewed status implies that all applicable lexical attributes, including semantic classification and parts of speech, have undergone editorial assessment.

If meaningful classification remains unresolved, use pending status and record the reason according to the existing protocol.

## 7. Manual editorial methodology

**This is a linguistic editorial task, not an automated dataset conversion task.**

After correcting the existing classification coverage, process CC-CEDICT sequentially from the first unaccounted source record.

Search across all relevant sources for related evidence.

For each candidate lexical entry:

1. Inspect simplified and traditional forms.
2. Inspect pronunciations and alternative readings.
3. Search for duplicate entries.
4. Search for historical variants and alternative spellings.
5. Search for related source records elsewhere in the datasets.
6. Cross-reference the classified dictionary.
7. Cross-reference HSK 2.0 and HSK 3.0.
8. Cross-reference the idiom and proverb sources where applicable.
9. Determine the correct canonical lexical identity.
10. Separate genuinely distinct lexical senses.
11. Write accurate, natural and concise English glosses.
12. Assign sense-specific parts of speech.
13. Assign sense-specific semantic categories.
14. Review usage qualifiers and regional restrictions.
15. Resolve applicable HSK memberships.
16. Resolve classifier relationships.
17. Resolve grammar pattern associations.
18. Resolve lexical form and variant relationships.
19. Record accurate provenance.
20. Verify that all applicable attributes have been considered.
21. Determine reviewed or pending editorial status.

Use linguistic reasoning for every individual entry and sense.

Do not blindly trust the classifications supplied by the classified CC-CEDICT dataset.

Its classifications are supporting evidence and may contain inaccuracies, excessive generalization or incorrect relationships.

Do not blindly trust any single source when other sources provide relevant contradictory evidence.

## 8. Automation restrictions

Automation is encouraged for deterministic mechanical operations.

You may use scripts and tools for:

- Searching source datasets.
- Retrieving individual source records.
- Creating temporary lookup indexes.
- Finding candidate duplicates.
- Finding candidate historical variants.
- Looking up category definitions.
- Looking up grammar identities.
- Looking up HSK records.
- Verifying source checksums.
- Checking record identity bounds.
- Validating JSON syntax.
- Allocating sequential numeric identities.
- Serializing manually authored entries.
- Verifying references.
- Calculating coverage.
- Detecting inconsistencies.
- Finding senses with missing classifications.
- Producing diagnostic reports.
- Comparing previous and current JSONL records.

You must not delegate linguistic editorial decisions to automated heuristics.

Specifically prohibited:

- Automatically converting CC-CEDICT records into canonical entries.
- Inferring parts of speech from English gloss keywords.
- Inferring semantic categories using regular expressions.
- Assigning categories using keyword lists.
- Automatically copying source classifications.
- Automatically merging entries based on matching headwords.
- Automatically merging entries based on matching English glosses.
- Automatically assigning HSK membership based solely on simplified spelling.
- Bulk-generating senses using templates.
- Automatically marking imported records as reviewed.
- Inventing unsupported definitions.
- Inventing unsupported semantic relationships.
- Assigning a generic fallback category to every uncategorized sense.
- Generating a bulk conversion program as a substitute for manual editorial work.

Automated candidate retrieval is permitted.

Automated final linguistic decisions are not.

Every new or corrected canonical sense must be individually assessed by the agent.

## 9. Canonical JSONL requirements

Continue the existing JSONL dataset under:

`crates/zipeek-data-compiler/data/`

Each numbered JSONL batch must contain at most 10,000 canonical lexical entries.

Continue appending to the current batch until capacity is reached.

Then create the next sequential numbered batch:

- `001.jsonl`
- `002.jsonl`
- `003.jsonl`

Continue the established naming convention.

Follow the actual protocol and serialization structure.

Do not invent fields, modify serialization conventions or introduce unrelated schema changes.

Preserve:

- Stable lexical IDs.
- Stable sense IDs.
- Stable semantic category IDs.
- Stable part-of-speech IDs.
- Stable grammar pattern IDs.
- Source snapshot IDs.
- Source record IDs.
- Lexical form relationships.
- Classifier relationships.
- Existing HSK associations.
- Existing editorial decisions unless evidence justifies correction.

Previously curated records should remain byte-identical unless an actual editorial correction or newly discovered relationship requires modification.

The classification backfill explicitly authorizes changes to existing category assignments, parts of speech and relevant editorial status.

Do not reserialize every unchanged record merely for formatting consistency.

Never renumber existing lexical entries or senses.

Never recycle previously allocated identities without explicit support from the existing protocol.

## 10. Lexical identity

Distinguish between:

- Independent lexical entries.
- Alternative orthographic forms.
- Historical character variants.
- Alternative pronunciations.
- Reading-specific meanings.
- Bound morphemes.
- Proper nouns.
- Surnames.
- Abbreviations.
- Idioms.
- Proverbs.
- Fixed phrases.
- Ordinary words and expressions.

Do not create separate canonical entries for historical variants when they represent the same lexical identity and the protocol supports representing them as forms.

Conversely, do not merge genuinely distinct lexical items merely because they share simplified characters.

Pay particular attention to:

- Different traditional forms.
- Different pronunciations.
- Surname readings.
- Historical meanings.
- Regional forms.
- Taiwan-specific pronunciations.
- Erhua variants.
- Abbreviations.
- Variant-specific meanings.

Preserve relationships using the existing lexical protocol.

Do not conflate orthographic composition with semantic decomposition.

## 11. Sense separation and gloss quality

Separate senses when meanings differ materially in semantics, grammatical function or usage.

Avoid artificially splitting synonymous English glosses into redundant senses.

Conversely, avoid combining unrelated meanings into a single sense.

Every sense must represent a coherent lexical meaning.

English glosses should be:

- Accurate.
- Natural.
- Concise.
- Suitable for dictionary presentation.
- Consistent in terminology.
- Faithful to the supported Chinese meaning.

Do not copy source formatting artifacts into canonical glosses.

Do not embed structured metadata in English glosses when the protocol provides dedicated fields.

For example:

- Classifiers belong in classifier relationships.
- Parts of speech belong in grammatical classification fields.
- Semantic categories belong in `category_ids`.
- Regional restrictions belong in regional metadata.
- Alternative readings belong in lexical form or reading representations.
- HSK levels belong in HSK metadata.

Usage qualifiers must preserve distinctions that affect actual meaning or usage.

Do not invent nuance that the available evidence cannot support.

## 12. Parts of speech

Review the existing part-of-speech taxonomy and use its stable identities.

Parts of speech must be assigned according to the grammatical function of an individual sense.

Do not infer the grammatical function of a Chinese word solely from the grammatical form of its English translation.

A word translated using an English noun may have a different grammatical function in Chinese.

Polysemous lexical entries may require different parts of speech for different senses.

Do not assign an arbitrary grammatical category to fixed expressions or proper names merely to populate a field.

Where an applicable part of speech exists, assign it.

Where the correct assignment remains genuinely uncertain, mark the uncertainty according to the existing editorial mechanism.

Do not automatically consider a missing part of speech acceptable simply because the compiler permits it.

## 13. HSK classification

Cross-reference both HSK 2.0 and HSK 3.0 using the pinned HSK dataset.

Preserve:

- Version-specific membership.
- Correct HSK level.
- Reading-specific membership.
- Form-specific membership.
- Applicable lexical identity.

Do not automatically propagate an HSK level across every homograph, reading or historical variant.

Do not assign HSK membership solely because simplified spelling matches.

Examine the available source evidence and resolve the actual lexical item represented by the HSK record.

If the evidence does not support a confident assignment, preserve the uncertainty.

## 14. Classifiers and grammar associations

Represent classifier relationships using the existing relational protocol.

Do not leave classifier annotations embedded in English glosses when they can be represented structurally.

Resolve classifier identities carefully.

Where a classifier relationship requires an existing lexical identity, follow the protocol's supported reference mechanism.

Do not create dangling references.

Grammar associations must reference actual grammar pattern identities.

Inspect the grammar pattern definitions before linking them.

Do not assign a grammar association solely because a word occurs within a grammar pattern title.

Distinguish between:

- Lexical usage.
- Grammatical construction.
- Fixed expression.
- Semantic relationship.

Add grammar associations when they are linguistically supported and useful.

## 15. Provenance and source coverage

Every source reference must identify an actual record in the pinned source snapshot.

Use the existing `snapshot_id` and `record_id` conventions.

Do not fabricate source references.

Do not derive source record IDs from physical line numbers without verifying the source indexing convention.

A canonical entry may account for multiple original source records, including records located far beyond the current sequential editorial position.

When encountering a source record already represented by an existing canonical entry:

1. Inspect the existing entry.
2. Determine whether it represents the same lexical identity.
3. Extend provenance where justified.
4. Extend forms or senses where justified.
5. Preserve stable identities.

Do not create duplicate canonical entries simply to advance sequential processing.

Do not attach provenance for a source record that was merely encountered but does not support the canonical entry.

Use the existing omission mechanism only when a source record genuinely warrants omission.

Document the reason according to the protocol.

Never omit a difficult entry solely to advance the editorial cursor.

The compiler audit determines the next unaccounted source record.

Do not introduce a redundant manually maintained source cursor.

## 16. Uncertainty and editorial status

Accuracy takes precedence over throughput.

If available evidence is insufficient to resolve:

- A specialist meaning.
- A semantic category.
- A part of speech.
- Historical usage.
- Reading-specific HSK membership.
- A questionable variant relationship.
- A conflicting source definition.
- A regional distinction.
- A classifier relationship.
- A grammar association.
- A lexical identity.

Preserve the supported information.

Use the existing pending editorial status.

Record a meaningful reason for uncertainty using the supported protocol representation.

Do not invent a resolution to increase the reviewed-entry count.

Do not use pending status as an excuse to omit editorial work that can reasonably be completed.

Reviewed status requires explicit assessment of all applicable fields.

A valid JSONL record is not necessarily an editorially complete record.

A structurally valid Protobuf artifact is not necessarily a semantically complete dictionary.

## 17. Compiler audit improvements

Inspect the existing compiler audit implementation.

Extend it, where necessary, to provide meaningful semantic classification diagnostics.

The audit should report independently:

### Entry-level statistics

- Total canonical entries.
- Reviewed entries.
- Pending entries.
- Entries with at least one categorized sense.
- Entries without categorized senses.
- Reviewed entries without categorized senses.

### Sense-level statistics

- Total lexical senses.
- Senses with semantic categories.
- Senses without semantic categories.
- Semantic category coverage percentage.
- Senses with parts of speech.
- Senses without parts of speech.
- Part-of-speech coverage percentage.

### Taxonomy statistics

- Number of distinct semantic categories used.
- Number of valid categories not currently represented.
- Category frequency distribution where useful.
- Invalid category references.
- Duplicate category references.
- Invalid part-of-speech references.

### Source statistics

Preserve the existing source coverage diagnostics:

- Total source records.
- Reviewed source records.
- Pending source records.
- Omitted source records.
- Remaining source records.
- First unaccounted record.
- First pending record.
- Source licensing status.

Do not conflate source coverage with semantic classification coverage.

Do not describe every uncategorized sense as invalid.

Where the existing schema cannot distinguish justified absence from incomplete classification, report that limitation explicitly.

Do not make semantic categories universally mandatory at the protocol level.

Keep compiler changes narrowly scoped to classification auditing and relevant validation.

Do not introduce additional dependencies unnecessarily.

## 18. Validation

After each substantial editorial increment, run:

```powershell
cargo run --release -p zipeek-data-compiler -- validate
cargo run --release -p zipeek-data-compiler -- audit
cargo run --release -p zipeek-data-compiler -- compile target/dictionary-wip.pb --wip
```

Inspect the actual CLI implementation if command arguments have changed.

If the compiler audit was modified, run its relevant Rust tests.

Do not use `--locked`.

The compiler should safely replace the existing WIP Protobuf artifact using its existing replacement implementation.

Do not manually edit the generated Protobuf artifact.

Verify:

- JSONL syntax.
- Protocol conformance.
- Unique lexical identities.
- Unique sense identities.
- Stable existing identities.
- Correct metadata high-water marks.
- Source reference integrity.
- Original source checksum preservation.
- Source record bounds.
- Category identity validity.
- Part-of-speech identity validity.
- Classifier relationship integrity.
- Lexical relationship integrity.
- Grammar pattern reference integrity.
- HSK membership validity.
- Batch capacity.
- Duplicate lexical identities.
- Preservation of unaffected records.
- Reviewed and pending entry counts.
- Source coverage.
- Semantic classification coverage.
- Part-of-speech coverage.

Fix validation failures before finishing the increment.

WIP compilation is explicitly permitted.

Do not bypass publication restrictions.

Do not claim that incomplete or unlicensed data is publishable.

Do not claim successful validation when the relevant commands were not executed.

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

Use the [Zipeek Difficulty Framework](learning-practice/pedagogy/difficulty-framework.md) for Hanzi, vocabulary and grammar profiles. Consult versioned rubric definitions and preserve unknown values. AI-authored subjective assessments remain staged proposals with provenance; deterministic source data and score arithmetic remain compiler-owned. No canonical difficulty values are accepted by the methodology-only checkpoint.


### R816 continuation

The compiler now has authored indexed lookup, a resumable `refine` command, `proposal-validate`, and explicit detached `proposal-accept`. See [editorial workflow](dictionary-data/editorial-workflow.md) for command syntax and safety boundaries. Two staged batches cover records 2941–2960 and 2961–2975; neither has been promoted. The active continuation point remains 2940 with earlier gaps. Real-model refinement, local compilation and editorial review remain required.
