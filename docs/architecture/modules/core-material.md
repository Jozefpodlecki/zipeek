# Core linguistic material

The portable domain contract is exported by `crates/zipeek-core/src/material/mod.rs`. It owns values and structural validation, not database execution, provider dispatch or UI state. See [core module](zipeek-core.md) and [Sentence Bank storage](../../dictionary-data/schema/sentence-bank-storage.md). This describes source implementation, not runtime acceptance.

## Identity and written forms

- `canonical_identity.rs`: lexical entry, sense, example, category and source identities use positive `u32` values; `GrammarPatternId` is a separate unrestricted `u32` wrapper. `LexicalReference` requires an entry and optionally a sense. These types alone do not guarantee stable identity across rebuilds.
- `material/identity.rs`: personal sentence and set IDs are positive signed 64-bit values, serialized as canonical decimal strings. `Revision` is a nonzero unsigned 64-bit value, serialized as a decimal string, initially one, with checked increment.
- `written_form.rs`: language codes are three lowercase ASCII letters. Orthography codes are bounded lowercase identifiers with digits and hyphens. Written text rejects blank values and control characters. Mandarin uses its own normalized sentence key; other languages preserve text for that key.
- `sentence.rs`: `SentenceDraft` requires at least one form; position zero is primary. All forms share a language and must be unique by orthography and normalized text. Optional intended meaning is trimmed, blank becomes absent, and the limit is 1,000 Unicode scalars without controls.

## Evidence and validation

`analysis.rs` owns ordered pronunciation, translation, proficiency, vocabulary, grammar and annotation collections. Pronunciation references a zero-based form position and includes notation and optional variety. Translation kinds are natural, literal and intended. A framework may appear only once in an analysis. Lookup helpers return the first matching translation language/kind or pronunciation form/notation; do not infer uniqueness from those helpers.

`span.rs` defines nonempty half-open Unicode scalar offsets, not byte or UTF-16 offsets. Vocabulary and grammar spans must match the exact owning form text. Duplicate vocabulary form/span pairs are rejected. Optional vocabulary meaning is localized; optional dictionary reference carries an entry, optional sense and a 64-character lowercase hexadecimal dictionary fingerprint. Structural fingerprint validation is not dictionary lookup or ownership verification.

Analysis limits in `SentenceAnalysis::validate`: rationale 600 scalars; vocabulary 256 rows; grammar 128; alternatives 16; notes, features and nuance 32 each. Translation, transcription and annotation text limits are 4,000 scalars; vocabulary meaning and grammar explanation 1,000; grammar pattern 120. The meaningful-text check rejects blank and control-containing values.

`DictionaryWritingProfile::admits` checks language and registered orthography. `validate_analysis` checks registered notation, variety and framework/level pairs. The profile's `validate` checks nonblank language metadata, nonempty uniquely coded labelled orthographies, and unique labelled notation, variety, framework and framework-owned level registries. `validate_draft` admits all written forms; `validate_assessment` combines structural evidence and registry ownership checks without dictionary execution.

## Assessment lifecycle boundary

`validated.rs` defines `LinguisticAssessment` with revision, optional natural/acceptable verdict, localized explanation, optional provider/model provenance, optional methodology and analysis. Explanation is limited to 600 scalars, provider 2,000, model 256 and methodology 96. `ValidatedSentence::new` validates supplied evidence against the draft; absence of evidence is allowed. `SentenceMaterial` combines identity, revision, origin (manual/generated/translation) and content. Its constructor does not itself enforce assessment revision equality; persistence and application guards must not be inferred from this constructor.

## Verification and remaining work

Inline source tests include scalar-span matching with a supplementary-plane character. Registry completeness, revision lifecycle, canonical rebuild reconciliation and independent capability composition remain governed by the [active queue](../../todo/README.md). No test execution is asserted here.
