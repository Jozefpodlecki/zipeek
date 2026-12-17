# Provenance, uncertainty and compiler validation

Part of the [Zipeek — Canonical lexical dataset refinement](../../DATASET_REFINEMENT.md) contract.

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
