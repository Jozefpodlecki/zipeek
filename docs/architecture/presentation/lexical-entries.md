# Lexical entry descriptors

## Current read model

`zipeek-application::dictionary::LexicalEntryDescriptor` is the portable compact display contract. It contains a primary `WrittenFormDescriptor` (text and language tag), optional alternative written form and pronunciation/meaning summary, entry type and optional expression subtype, grammatical classification codes, and framework/level `ProficiencyDescriptor` values. It does not contain Hanzi, Pinyin, HSK, simplified/traditional column names, SQL, HTML or settings. Entry identity remains the owning `DictionaryEntrySummary.word.id`; the descriptor cannot be used to retarget a link, bookmark or speech request.

Services owns `DictionaryEntrySummary::presentation_descriptor()`, the transitional adapter from the current Mandarin summary. It maps the representative and differing traditional forms to their language tags, displays the existing reading, preserves existing subtype labels and classifications, and maps each available HSK framework membership separately, including the HSK 3.0 7-9 band. It uses the first nonempty sense summary in existing sense order from the materialized word summary. The summary projection combines imported glosses with available definition fallback; its historical `english` field can therefore include a Chinese-only explanation. The adapter does not falsely tag that text as English. Empty values are omitted; an absent or identical traditional form does not produce a duplicate. The full detail route still shows normalized senses and associated evidence. No AI content is synthesized to fill missing data.

The existing Browse query already hydrates a bounded result page with the materialized word summary and proficiency projection. Descriptor construction uses that page, with no extra SQL, per-entry lookup, schema change or new materialization. The existing search order and eligibility are unaffected. `LexicalEntryFields` in Web's dictionary domain renders the admitted fields in effective profile order for the Browse row and Settings preview. Speech and bookmark actions, entry identity, stable diagnostic markers and detail navigation stay outside the field renderer. The product supplies the defaults and sample. Generic `zipeek-ui` controls do not depend on linguistic descriptors.

## Target E5/E7 model

The compact adapter is a bridge while E5 normalizes lexical forms and meanings. Do not persist the transitional read model as an `entry_descriptors` table. The long-term projection must return typed identities and relationships where needed for selection, linking and rendering:

| Concern | Canonical source/identity | Presentation requirement |
| --- | --- | --- |
| Written representation | Entry, form, orthography and representation identity | Deterministic primary selection, optional alternatives, language/script tags and text direction |
| Reading | Form-associated pronunciation, transcription system and representation | Preferred supported reading or explicit absence; do not confuse IPA, transliteration and phonological identity |
| Meaning | Sense, ordered gloss and explanation-language identity | Preserve sense order, language, authored definition versus gloss, and absence |
| Classification | Entry/sense class, typed linguistic properties and qualifiers | Select relevant facts such as part of speech, gender, register or conjugation class without flattening their ownership |
| Proficiency | Framework and independently assigned level for the correct target | Display actual assignments, never infer equivalence between frameworks |
| Morphology | Form, paradigm, root or realized expression and evidence | Display only available and supported information, with explicit target ownership |

The future shared projection may expose multiple forms/readings and explanation languages. The effective profile selects the relevant representations and fields; the renderer does not know Mandarin-specific field names. Do not treat an unavailable field as evidence that a language lacks the property. The current descriptor is compact, not a complete lexical ontology or an assertion of cross-language runtime support. The [linguistic blueprint](../../dictionary-data/schema/linguistic-blueprint.md) and [linguistic roadmap](../../project-management/linguistic-architecture-roadmap.md) remain the owners of canonical identities and normalization.

## Coverage and search

Distinguish the complete lexical catalogue from the learner-facing presentation. Rare, source-placeholder or incomplete entries are data/coverage and relevance issues, not reasons to fabricate facts or silently delete records. The current Browse ordering is unchanged. A future search profile may select supported representations and filter types, with product-specific ranking defaults and data coverage. Search selection is separate from field visibility; hiding a meaning must not remove it from search or grading. A future language-neutral search must preserve bounded page retrieval, exact totals, parameterized queries, identity links and cancellation semantics. See [Dictionary Browse](../../dictionary-data/dictionary-browse.md).
