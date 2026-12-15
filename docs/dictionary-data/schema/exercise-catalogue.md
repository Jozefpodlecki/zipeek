# Canonical Practice exercise catalogue

The generated dictionary contains a normalized descriptive catalogue for the production Mandarin Practice activities. The target is a single authoritative, admitted database catalogue rather than a second metadata registry in Rust. This checkpoint defines the physical contracts and shared reads; the existing compiled catalogue remains authoritative until the coordinated runtime cutover. No exercise implementation, grading authority, session behaviour or personal storage is changed. See [shared Practice foundation](../../learning-practice/practice/shared-exercise-foundation.md).

## Definition and execution identity

| Table | Identity and responsibility |
| --- | --- |
| `exercise_categories` | Numeric private key, stable code, title, display order |
| `exercise_implementations` | Numeric private key, unique compiled implementation code and existing execution contract version |
| `exercise_definitions` | Stable exercise code, implementation, category, title, description, icon, configuration tab, quick availability, enabled state, display orders, material planner and assessment authority, simulator contracts |
| `exercise_material_capabilities` | Existing typed material planner classification |
| `exercise_verdict_authorities` | Existing deterministic, translation-evaluator and practice-only assessment authority |
| `exercise_session_hosts` | Fixed and endless host identities |
| `exercise_hosts` | Exercise-to-host compatibility |

One definition owns its current metadata. There is no definition history, active-version indirection, historical lookup, migration or compatibility fallback. Several definitions may reference a single compiled implementation. Preserve stable existing exercise codes in saved sessions and do not reassign them to different activities. The physical dictionary schema is always 1 during development. The independent compiled execution contract version is retained because it belongs to existing simulator and session contracts; it is not a catalogue revision. The generator seeds the existing 22 production definitions; debug-only Test and separate game catalogues are excluded.

## Stimulus, presentation, interaction and response

| Table | Identity and responsibility |
| --- | --- |
| `exercise_stimulus_types` | Content shapes: text, lexical cue, audio, image, choice bank, character grid, spatial layout, stroke reference |
| `exercise_stimuli` | Named stimulus roles and their type, ordinal, optional/repeated flags |
| `exercise_presentation_types` | Reusable presentation capabilities, such as choice list, matching columns, tile bank, audio player or stroke canvas |
| `exercise_presentations` | Named presentation roles, type, ordinal and optional/repeated flags |
| `exercise_interaction_types` | Existing eleven learner interaction shapes |
| `exercise_response_types` | Result shapes: selected ID, selected IDs, ordered IDs, ID pairs, text, span index, audio, stroke sequences |
| `exercise_responses` | Named learner response roles, type, ordinal and optional/repeated flags |
| `exercise_interactions` | Named and ordered interaction roles with a response-role foreign key and optional alternative-group label |
| `exercise_modalities` | Existing Hanzi, meaning, Pinyin, audio and image modalities |
| `exercise_variants` | Stable existing modality variant seed tokens and within-exercise canonical order |
| `exercise_variant_stimuli` | Exact role-to-modality assignments for a variant |

Role identities are scoped to their owning exercise. An interaction may bind only a response of that exercise; a variant may bind only its own exercise's stimulus. Ordinals are unique within an exercise's role collection, not global; they describe the contract, not an executable workflow. Optional roles can be absent and repeated roles may occur more than once in a prepared activity; an array-valued response is a single response shape, not automatically a repeated role. The flags are descriptive until implementation admission and must not change runtime required answers or evidence. An alternative group describes interchangeable interaction modes emitting the same response role, not additional mandatory steps.

Spot the Mistake has an error-span response and a replacement-text response, bound to separate interaction roles. Picture Vocabulary uses either single-selection or multiple-selection interaction modes in the same alternative group, submitting one selection collection. Speaking retains an optional recording and practice-only authority. Write Hanzi retains local geometric admission and practice-only authority. These descriptions do not change any exercise's grading or mastery evidence.

The five Matching and twenty Multiple Choice variants preserve the existing Core seed tokens, order and exact directional modality pairs. For example, an audio-to-image question binds `prompt` to audio and `options` to image; it does not imply all combinations of available modalities are admitted. Multiple Choice and Matching may use optional media presentations when the selected variant requires them. Actual availability, media generation, answer disclosure, accessibility, per-round transitions and accepted payload validation remain with existing typed implementations. The catalogue does not contain component trees, executable expressions or hidden question answers.

## Material preparation, services and feedback

| Table | Identity and responsibility |
| --- | --- |
| `exercise_capability_types` | Intrinsic content or platform capabilities, such as lexical content, sentence content, audio playback or character geometry |
| `exercise_capability_requirements` | Exercise-level required capabilities, independent of the material planner discriminator |
| `exercise_preparation_kinds` | Existing vocabulary, authored, saved builder, saved translation and saved transformation routes |
| `exercise_preparations` | Supported preparation routes and one default per exercise |
| `exercise_external_services` | Existing AI text and image-generation service identities |
| `exercise_preparation_services` | Route-specific preparation dependencies |
| `exercise_assessment_services` | Assessment-time service requirements, separate from preparation |
| `exercise_feedback_types` | Correction, self-comparison and geometric-feedback categories |
| `exercise_feedback` | Descriptive feedback associations |

A prepared exercise consumes content, not necessarily its original source. A translation requires sentence content, but vocabulary-generated and saved-sentence routes have different preparation requirements. Saved translation has no AI preparation requirement; the existing translation-evaluator authority requires AI text for assessment. The material planner remains the existing typed implementation. Variant-dependent media requirements must not become unconditional exercise-level service gates. Feedback types describe supported feedback and do not confer scoring authority. No new evaluator, evidence policy or progression model is introduced.

## Import, read and authority boundaries

`zipeek-db-gen/src/reference_data/exercise_catalogue.sql` is the source-owned seed. It is imported in the existing reference-data transaction, not during empty-schema creation. The generator checks the expected production catalogue and variant counts, complete role collections, response bindings, fixed-host compatibility, one default preparation, complete current variant stimulus bindings and coherent alternative interaction groups. The source parity regressions compare the seed with the existing compiled metadata, interactions, preparation routes, categories and variant taxonomy. Until cutover the seed is a checked projection; edit both representations together and retain the regression. No runtime dependency from DB to Exercises is introduced.

All catalogue tables participate in structural verification and dependency-ordered deterministic dictionary snapshots. `zipeek-db::practice` owns the typed database projection records. Native `DatabaseSession` and WASM `DuckDb` expose `exercise_catalogue()` for enabled definitions in playlist order and `exercise_definition(code)` for one stable identity, using the same SQL contract. The latter may retrieve a disabled definition explicitly. No historical-version reader remains.

## Remaining implementation

- Derive typed configuration parameters, permitted values, defaults, constraints and presets from the concrete Mandarin configuration types. Preserve personal settings ownership; do not store arbitrary executable configuration or create a competing settings model.
- Implement admission of the immutable catalogue against the compiled implementation, existing protocol identity, supported stimuli, presentations, interactions, response shapes, capabilities and assessment contracts. Use one validated shared catalogue at runtime rather than repeated SQL lookups, independent frontend stores or a fallback static metadata catalogue.
- Replace static metadata consumers in Practice, material planning, simulation, diagnostics and statistics; remove the duplicated metadata catalogue only after coordinated cutover. Keep executable dispatch, typed preparation, reducers, evaluators and Yew presentation in their existing owners.
- Map existing learning objectives, evidence and authored material through typed relations where applicable. Do not introduce a parallel mastery model. Preserve the actual prepared content and configuration identity in existing session snapshots.

The work remains Mandarin-focused. Other language products, additional exercise mechanisms and new grading semantics are outside this checkpoint. Regenerate and install the dictionary after backing up local editorial work. Older dictionary artifacts lacking these tables are structurally incompatible despite physical version 1. No personal schema or interchange changes. Compiler, real DuckDB execution, native/WASM parity, Docs generation and application acceptance remain pending under the limited-toolchain handoff.
