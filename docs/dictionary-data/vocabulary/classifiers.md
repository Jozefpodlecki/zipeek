# Chinese classifiers and editable association CSV

The compiler owns classifier evidence, sense resolution and review. The existing `LexicalSense::classifiers: Vec<LexicalReference>` remains the canonical runtime representation; no second dictionary or new permanent classifier identities are introduced. The existing Protobuf codec and DuckDB `lexical_classifiers` relation consume these references. A classifier's written form alone is insufficient to identify its reading or classifier sense.

## Source evidence

The checked-in tables live in `crates/zipeek-data-compiler/data/classifiers/`. `classifiers.csv` lists distinct simplified/traditional/reading triples; `associations.csv` contains every explicit standalone `CL:` item and parenthesized `(CL:...)` item from the pinned `cedict_ts.u8`. This extraction has 147 distinct triples and 2,074 annotation items from 1,538 source records (1,681 standalone and 393 inline items). A count is not a count of approved associations. The source may include quantification of non-nominal senses. A gloss-local annotation does not establish applicability to every sense of the same word; even a standalone annotation requires editorial sense selection.

The compiler retains source ordinal, zero-based gloss/annotation/item position, original annotation and source gloss. Numbered readings are normalized using the same lookup convention as lexical reconciliation. Malformed annotations are typed errors, never silently skipped. CC-CEDICT-derived CSV evidence remains CC BY-SA 4.0 with the source notice and attribution; see the catalogue README and [source inventory](../schema/sources.md).

```powershell
cargo make db-classifiers-check
cargo make db-classifiers-export
```

The check reconstructs the evidence from the pinned source and compares both tracked CSV tables. It also reports whether the stored raw-source digest matches the current file; line-ending normalization is permitted when the extracted rows match. Export creates a new `target/classifier-source/` directory by default. To export again, choose a different `ZIPEEK_CLASSIFIER_SOURCE_OUTPUT`; existing files are not overwritten.

## Resolve and edit a review CSV

```powershell
cargo make db-classifiers-review
```

This creates `target/classifier-review/` containing `review.csv`, a baseline manifest, source notice, and the current dictionary's forward/reverse CSV indexes. All new evidence rows start `pending`, including unambiguous suggestions. Candidate identity pairs are listed as `entry_id:sense_id` separated by semicolons. A uniquely resolved pair is prefilled; missing or ambiguous pairs remain blank until resolved. The resolver matches both scripts and normalized reading against the preferred form or exact alternative form and respects form-specific sense IDs. A source-attested target also needs source ownership. A proposed classifier sense must carry the classifier POS. No inference or automatic editorial acceptance is required for this stage.

`review.csv` is the editable association source. Keep its header and UTF-8 encoding. For each accepted row, select both the target entry/sense and classifier entry/sense, set `decision=accepted` and choose the supported `usage` (`unspecified`, `standard`, `alternative`, `colloquial`, `context_dependent`). Use a note for context-dependent/colloquial usage. Examples and notes are review context, not automatically generated canonical example-sentence objects. Pending and rejected rows do not compile into links.

For additional editorial evidence, append a row using `origin=editorial`, the target and classifier form/reading triples and exact IDs, `decision=pending` initially, and a provenance/review note. Leave CC-CEDICT coordinates, source gloss and annotation blank for editorial or AI additions. Do not fabricate pinned source provenance. The compiler rechecks all actual selections; the candidate-list columns are display hints, not trusted identifiers. Separate source assertions for one sense pair can be retained; exact duplicate accepted evidence rows are rejected and resulting canonical references are deduplicated.

The review manifest binds the exact dictionary and raw source baseline. If the corpus changes, create a new review workspace and explicitly re-evaluate or transfer suitable rows; stable IDs alone do not establish that sense meanings are unchanged. A review directory is created once; use `ZIPEEK_CLASSIFIER_REVIEW_WORKSPACE` to choose a new directory. Use `ZIPEEK_CLASSIFIER_DATA` to select a complete detached dictionary directory after corpus export. Do not point this command to the incomplete candidate journal or change the active corpus during review. The raw evidence catalogue can be used at any time without a completed corpus.

## Independent AI suggestions

AI suggestions are optional and operate on a selected dictionary entry, not the primary acquisition pipeline. For example, entry 31 is 菜 in the existing editorial dictionary; verify the ID in the selected dictionary before requesting it.

```powershell
$env:ZIPEEK_CLASSIFIER_ENTRY_ID = "31"
cargo make db-classifiers-suggest
```

This uses the configured OpenAI-compatible provider and the existing context budget (20,000 tokens by default), strict structured schema, typed semantic validation and bounded repair. The request contains only existing nominal sense IDs, a maximum of 48 existing classifier senses, and up to 16 exact source-attestation hints. Direct evidence ranks first, then source annotation frequency, then stable identities. The shortlist is not exhaustive when more than 48 classifier senses exist. The model may return no suggestions. It cannot allocate IDs, combine unrelated classifier entry/sense IDs, mark a suggestion accepted, or claim source provenance.

The task saves a manifest and immutable, checksummed validated draft per entry under `target/classifier-suggestions/entry-NNNNNNNN/`. A compatible rerun restores the draft and can recreate an interrupted CSV publication; changed baseline, prompt, schema, model or endpoint requires a separate output root (`ZIPEEK_CLASSIFIER_SUGGESTIONS`). A failed inference leaves no completed draft and can be retried independently. Copy appropriate data rows (not the header) from `suggestions.csv` into the compatible `review.csv`; they have the same schema and `origin=ai_proposal`, `decision=pending` and model provenance in the note. Do not edit the immutable suggestion artifact. Review all linguistic claims and examples. No AI proposal is auto-promoted. Native log: `target/classifier-suggestions.log`.

This command covers one entry at a time and only noun/proper-noun senses. Automatic whole-corpus classifier scheduling and a dedicated enrichment progress ledger are not implemented. The main refinement checkpoints and publication journal are unaffected by a failed suggestion.

## Validate and export

```powershell
cargo make db-classifiers-validate
$env:ZIPEEK_CLASSIFIER_REVIEWED_SHA256 = "<review_sha256 returned by validation>"
cargo make db-classifiers-accept
```

Validate checks accepted rows, exact source evidence, spelling/reading and sense ownership, classifier POS, duplication and the canonical dictionary validator. The digest binds the manifest and exact CSV bytes. Acceptance refuses an unmatched digest or zero accepted rows, writes a **new detached** dictionary under `target/dictionary-classifiers-candidate/`, preserves existing lexical IDs and adds validated sense-level `LexicalReference` values only. It does not modify the active JSONL, learning data, candidate journal or installed database. Existing identity review information is retained when present; the previous corpus review is copied as historical evidence, not current installation authority.

`classifiers/review.csv` in the detached dictionary preserves the review decisions, usage context, provenance and example notes. `forward.csv` and `reverse.csv` expose noun-to-classifier and classifier-to-noun links using exact entry/sense IDs. They are sorted projections of the resulting dictionary, not a separate identity store. Existing links are retained; prior entry-wide references without sense selection are not silently narrowed. The current runtime protocol does not encode all association-specific CSV notes/provenance; those remain in the sidecar. The export round-trips the dictionary and writes `classifiers/acceptance.json` last. Ordinary write failures clean only the newly created output; abrupt process interruption may leave an incomplete directory without the completion marker. Choose a new output path after diagnosing that state. Never install an incomplete output.

The current Classifier Market game still uses its authored question deck. Dynamic game questions, richer runtime association metadata and browser-side reverse lookup UI remain separate work. Compiler/Rustfmt/tests and live inference require local acceptance; these commands and regressions are authored, not execution evidence.
