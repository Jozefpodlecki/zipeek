# Classification review and editorial methodology

Part of the [Zipeek — Canonical lexical dataset refinement](../../DATASET_REFINEMENT.md) contract.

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
