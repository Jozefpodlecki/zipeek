# Practice profile portability

## Product contract

Saved Practice profiles are local-first. Provide **Export JSON** on each profile and **Import JSON** in the saved-profile workspace. Export produces a readable, versioned configuration document; import validates before presenting a preview and saving a new profile. This is configuration portability, not a means of copying an active session or sending a seeded session URL.

The export includes the profile name, exercise types, exercise-specific configuration, eligible vocabulary source and relevant selection settings. It must **not** include progress, session results, attempts, mastery, global exclusions, visitation history, AI service credentials or unrelated personal settings.

Use an explicit export envelope with a schema version independent from the internal local-storage shape. Validate file type, size, parsed structure, exercise options, identifiers, source references and unexpected fields before importing. Imported profiles receive a new local identifier and should permit renaming to resolve duplicates. Never execute or trust user-supplied file content.

A reference to a personal Word Set is not itself a copy of that Word Set. If the destination does not contain the referenced set, show a clear missing-source error and require explicit replacement or cancellation. Do not silently switch to a public HSK source. AI-dependent options must respect the recipient's configured provider availability and cannot carry credentials.

Profile actions belong in the **Saved Practice profiles** workspace: Rename, Duplicate, Export JSON and Delete on the profile menu; Import JSON next to Create profile. Preserve accessible labels, focus order, useful errors, and confirmation before destructive operations. See [Practice outcomes](practice-outcomes.md) and [acceptance](../../testing-quality/acceptance/approved-behavior-acceptance.md).

R818 WIP: `PracticeExerciseOptions.selection_counts` and the saved `MultipleChoiceConfiguration.counts` carry the same validated modality-specific count policy. Omitted fields use the defaults (text four, image/audio two or three). Existing format tokens are unchanged; additional directional tokens identify the new media combinations. Invalid empty/out-of-range count masks are rejected on launch and saved-session validation.

## Current Material persistence

Saved profiles store one portable `PracticeMaterial` separately from exercise behaviour options. Material contains vocabulary composition, dictionary filters, collection references, individual identities, sentence sources/Sentence Sets and independent transformation/narrative grammar. It contains no learner results or credentials. Existing local profiles are restored at the established decode boundary through Application's shared Material restoration module, without writing or deleting the original records. Ordinary saves emit the current representation under the existing storage key. Missing referenced collections remain explicit errors; restoration never substitutes an unrelated dictionary source. This internal representation does not implement the export/import product contract above.
