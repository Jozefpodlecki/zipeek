# Sentence Bank relational storage

Current DDL authority: `crates/zipeek-db/src/sentence_bank/schema.sql`. The owning module also contains `model.rs`, `plan.rs`, `query.rs` and `sql.rs`. This article describes physical constraints, not a claim of successful runtime persistence. See [core material](../../architecture/modules/core-material.md) for domain validation and [personal data](personal-data.md) for broader storage policy.

| Table | Physical contract |
| --- | --- |
| `sentences` | Positive BIGINT ID, positive UBIGINT revision, language, optional intended meaning, origin and timestamps. |
| `sentence_forms` | Primary key sentence/position; globally unique language/orthography/normalized text. |
| `sentence_sets` | Positive ID and revision, unique name of length 1–64, timestamps. |
| `sentence_set_members` | Unique set/sentence membership and unique position within set. |
| `sentence_analyses` | One row per sentence, revision binding, optional verdict, localized explanation, methodology, paired provider/model and rationale. |
| `sentence_pronunciations` | Ordered rows with form position, notation, optional variety and transcription. |
| `sentence_translations` | Ordered rows with language, natural/literal/intended kind and text. |
| `sentence_proficiency` | Ordered rows, unique framework per sentence. |
| `sentence_vocabulary` | Ordered rows, unique form/span occurrence, optional paired transcription/notation and meaning/language, optional entry/sense/fingerprint. |
| `sentence_grammar` | Ordered form/span rows with pattern, localized explanation and exact fragment. |
| `sentence_annotations` | Key sentence/kind/position; alternative, feature, nuance or note. |

Separate sequences allocate sentence and set IDs starting at one. Positions are nonnegative; spans require end greater than start. Vocabulary constraints require an entry when a sense exists and pair entry presence with fingerprint presence. The DDL does not declare foreign keys; cross-row ownership, exact text matching, registry admission and revision fencing require repository/domain enforcement. Do not interpret a CHECK constraint as proof of those higher-level guarantees.

The packaged dictionary remains separate. No schema change is proposed by this description. Transaction rollback, concurrent writes, OPFS durability and deletion integrity remain acceptance gates in the [active queue](../../todo/README.md).

## Mutation and presentation admission

`SentenceBankMutation::validate_registry` shares writing-profile, pronunciation and proficiency admission. The browser service performs this check before personal mutation; native request handling independently calls `admit_sentence_change` against the installed dictionary and checks fingerprint-scoped lexical ownership before writing. The low-level personal repository retains structural/revision validation and shared transaction plans; it does not own the packaged dictionary.

The editor supports ordered form lists and existing sentence replacement. Replacement preserves sentence identity and origin, assesses the next revision and checks the original revision during mutation. Changing form order requires reassessment rather than moving old spans. Provider corrections preserve the full supplied form list and require reassessment. Read-only details group pronunciation, vocabulary and grammar with the owning form. These source changes do not establish browser/native runtime acceptance.
