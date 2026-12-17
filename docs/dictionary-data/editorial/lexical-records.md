# Canonical records, identities and linguistic content

Part of the [Zipeek — Canonical lexical dataset refinement](../../DATASET_REFINEMENT.md) contract.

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
