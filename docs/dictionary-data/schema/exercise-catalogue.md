# Canonical Practice exercise catalogue

R845-P18 WIP: the service-owned ExerciseCatalogueRepository now loads and validates one enabled catalogue snapshot, rejects duplicate identities, and separates optional discovery from required lookup. Native and WASM direct lookups expose find_exercise_definition for discovery and exercise_definition for required records; missing required records are typed errors. Setup panels use required repository lookup. Translation Setup now renders all five scalar bindings through shared catalogue controls: labels, descriptions, order, selected options, visibility and candidate admission derive from the installed catalogue and existing typed configuration adapter. Edits dispatch ApplyCatalogueConfiguration; no direction mapping or Boolean labels remain in TranslationSettings. The existing direction diagnostic attributes remain; the translation E2E selector now targets pressed choice buttons instead of obsolete radio inputs. Other panels, collection controls, group presentation, exact material suitability, live admission and aliases remain pending. Mandarin execution and catalogue data remain unchanged. No schema, dependency or storage changes. Added source regression assertions for required lookup and scalar Boolean edits. Compiler, rustfmt, tests, Docs generation and runtime acceptance deferred under limited-toolchain profile.

Fixed supplied WASM E0382 ownership errors in preset and translation component properties by cloning owned strings at both use sites. Writing character policy, mode, prefill, guidance and assistance now consume catalogue options and validate typed candidates. Matching column-order visibility uses catalogue relations and selected format codes. Build Hanzi assembly mode, distractors and complexity, Word Mosaics length and pairs, and narrative counts and story pinyin choices consume catalogue options through shared controls. Existing typed numeric bounds and story gap constraint remain. Boolean switches, remaining authored/phrase controls, global option admission, exact material suitability, presentation metadata, live recovery admission and aliases remain pending. No schema, dependency or storage changes. Cargo/rustc unavailable; compiler and runtime acceptance deferred.

The generated dictionary contains a normalized descriptive catalogue for the production Mandarin Practice activities. The target is a single authoritative, admitted database catalogue rather than a second metadata registry in Rust. This checkpoint defines the physical contracts, shared reads and typed configuration resolution; the installed enabled catalogue is authoritative for runtime exercise identity, ownership, execution contract version and Quick eligibility. Compiled execution contracts, configuration forms, presentation metadata and typed material planning remain transitional; runtime preflight reads catalogue preparation, assessment, capability and variant requirements. Grading authority and personal storage are unchanged. See [shared Practice foundation](../../learning-practice/practice/shared-exercise-foundation.md).

## Definition and execution identity

| Table | Identity and responsibility |
| --- | --- |
| `exercise_categories` | Numeric private key, stable code, title, display order |
| `exercise_implementations` | Numeric private key, unique compiled implementation code and existing execution contract version |
| `product_plugins` | Stable plugin code and display name; identity only, not installed state |
| `exercise_implementation_plugins` | Optional single owning plugin per compiled implementation |
| `exercise_definitions` | Stable exercise code, implementation, category, title, description, icon, configuration tab, quick availability, enabled state, display orders, material planner and assessment authority, simulator contracts |
| `exercise_material_capabilities` | Existing typed material planner classification |
| `exercise_verdict_authorities` | Existing deterministic, translation-evaluator and practice-only assessment authority |
| `exercise_session_hosts` | Fixed and endless host identities |
| `exercise_hosts` | Exercise-to-host compatibility |

One definition owns its current metadata. There is no definition history, active-version indirection, historical lookup, migration or compatibility fallback. Several definitions may reference a single compiled implementation. Preserve stable existing exercise codes in saved sessions and do not reassign them to different activities. The physical dictionary schema is always 1 during development. The independent compiled execution contract version is retained because it belongs to existing simulator and session contracts; it is not a catalogue revision. The generator seeds the existing 22 production definitions; debug-only Test and separate game catalogues are excluded.

## Product plugin availability

The Hanzi plugin owns the `write-hanzi` and `build-hanzi` implementations. An implementation without an ownership association is shared. Plugins must never depend on other plugins; exercises require functional capabilities, not additional plugins. The dictionary may describe plugins not compiled into the current product; structural admission must not reject it on that basis. The shared catalogue projection exposes `implementation_plugin`. `zipeek-plugin-core` resolves the owner gate against actual registered codes, independently of drawer visibility. Missing owner means hidden; catalogue-disabled means hidden; dataset/service/material availability is a separate gate which may disable an otherwise admitted exercise. The ready dictionary loads and validates the enabled catalogue once per session. Practice Setup, launch, preparation, renderer resolution, profile use, unfinished-session recovery, replay and simulation check actual registered implementation and version against it. Current typed configuration contracts require matching exercise and implementation codes. Registering an identity alone does not supply an executable implementation. See [plugin architecture](../../architecture/plugins/README.md).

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

Spot the Mistake has an error-span response and a replacement-text response, bound to separate interaction roles. Picture Vocabulary uses either single-selection or multiple-selection interaction modes in the same alternative group, submitting one selection collection. Speaking uses a required recording for completion, local synthesized reference audio and practice-only authority, with fixed and endless hosts. The local_speech_reference capability is admitted through the existing local waveform readiness check. Write Hanzi retains local geometric admission and practice-only authority. These descriptions do not change any exercise's grading or mastery evidence.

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

## Typed configuration and reusable presets

| Table | Identity and responsibility |
| --- | --- |
| `exercise_parameter_types` | Boolean, integer and choice primitive kinds |
| `exercise_parameters` | Reusable stable parameter identity, type, label and description |
| `exercise_parameter_groups` | Exercise-scoped presentation groups and ordering |
| `exercise_parameter_bindings` | Exercise-to-parameter association, execution field, cardinality, scalar/collection shape and optional presentation overrides |
| `exercise_parameter_options` | Exercise-scoped admissible values, option ordering, labels, optional descriptions, default selection and optional exact modality variant |
| `exercise_parameter_exclusions` | Forbidden pairs of selected options across different bindings within an exercise |
| `exercise_parameter_visibility` | Conditional presentation based on another binding's selected options |
| `exercise_presets` | Optional named exercise-scoped configurations |
| `exercise_preset_values` | Ordered preset selections referencing admitted binding options |

The current 22 production definitions have 58 reusable parameters, 76 bindings, 24 groups and 241 finite options. Each option contains exactly one typed primitive column; the shared decoder checks it matches the parameter kind. Numeric ranges and non-contiguous domains use explicit finite admitted options for the existing Mandarin controls, rather than arbitrary expressions or unchecked integer bounds. A scalar selects exactly one option. A collection selects a nonempty ordered set within its binding cardinality. Multiple Choice answer-count sets expose integers 2–6 rather than the internal Rust bitmask. The formats bindings reference the actual 25 scoped modality variants; learner-selected format order is preserved because it affects seeded round scheduling.

Defaults are marked on admissible option rows. Resolution applies defaults, then an optional preset's selected parameters, then learner overrides; an override replaces a whole parameter selection. Presets can override only selected bindings and leave other defaults intact. Stable ordered preset value rows preserve explicit collection ordering. Three opt-in seed presets use already supported modes: match characters and readings, listening recognition, and type Hanzi from Pinyin. They are not automatically selected. No personal presets are stored in the dictionary.

Cross-binding exclusions encode the existing Type prompt/answer compatibility, image grid/correct-count and story-length/gap-count rules. Visibility encodes writing prefill when Remaining or Mixed mode is selected, and Matching column reversal when any non-audio format is selected. Values allowed for the same controller are alternatives; different controllers must all match. Hidden fields retain their values; visibility is not an assessment rule. Existing setup reducers may still adjust related values when a learner edits a field; the resolver rejects an invalid final selection rather than silently changing it. Runtime admission now checks the final typed selection against the catalogue; remaining specialized Setup controls retain compiled presentation metadata.

`zipeek-db::practice` owns the storage projection, typed value decoding and relational default/preset/override resolution. `ExerciseConfiguration::from_catalogue` in Application checks the compiled implementation identity and execution contract, requires all relevant execution fields, applies resolved primitives to the existing typed configuration contract, converts choice-count sets through the Exercise-owned bitmask constructor, and shares the current session validation rules. The typed configuration template retains defaults only for inactive fields of the existing shared narrative/authored structs. Setup initializes admitted exercise defaults from the catalogue. The generic Catalogue presets panel was removed; underlying preset rows/resolution and separately saved Practice configurations remain available to their owning contracts. The reverse adapter resolves typed settings to stable option codes and validates selected values, cardinality and exclusions before material preview, launch, profile save/load, ready-step preparation and unfinished-session recovery. Shared narrative and authored fields must have consistent defaults where they overlap. Matching, Multiple Choice, Character Hunt and translation direction finite choices consume catalogue options. Image Vocabulary grid and correct-count choices, Listening hint visibility choices, and Type answer/prompt choices now consume catalogue order and titles. Candidate choices are checked through the existing typed catalogue validator, including the existing grid clamp and answer-kind prompt adjustment. Stable diagnostic selectors and shared controls are preserved. Boolean switches and other specialized controls, including Matching visibility, remain outstanding. Writing prefill visibility uses the resolved catalogue configuration; remaining specialized controls and Matching visibility remain compiled. No arbitrary SQL, scripts, JSON configuration storage, new runtime registry, scoring changes or personal storage changes are introduced.

## Import, read and authority boundaries

`zipeek-db-gen/src/reference_data/reference_data.sql` contains the source-owned seeds. It is executed as a batch without an explicit seed transaction, not during empty-schema creation. The generator checks the expected production catalogue and variant counts, complete role collections, response bindings, fixed-host compatibility, one default preparation, complete current variant stimulus bindings and coherent alternative interaction groups, production parameter coverage and exact format links. It decodes and validates the complete enabled catalogue, including defaults and presets, before completing generation. The source parity regressions compare the seed with the existing compiled metadata, interactions, preparation routes, categories and variant taxonomy. Runtime admission uses the database projection; until the remaining metadata/configuration cutover, edit both representations together and retain the regression. No runtime dependency from DB to Exercises is introduced.

All catalogue tables participate in structural verification and dependency-ordered deterministic dictionary snapshots. `zipeek-db::practice` owns the typed database projection records. Native `DatabaseSession` and WASM `DuckDb` expose `exercise_catalogue()` for enabled definitions in playlist order and `exercise_definition(code)` for one stable identity, using the same SQL contract. The latter may retrieve a disabled definition explicitly. No historical-version reader remains.

## Remaining implementation

Profile save/load and unfinished-session recovery (including cross-tab observations) resolve the same structural catalogue requirements as launch/replay before admitting the draft or session. This does not probe live services or candidate coverage. Completed history remains readable.

- Complete catalogue-wide binding and option admission against compiled implementations and migrate remaining specialized Setup controls and visibility rules. The typed resolver is connected to defaults, presets, launch, material preview and profile handling. Remove duplicate metadata/default ownership only at coordinated cutover. Session-wide material/length/recognition policies and personal profile storage remain separate.
- Implement admission of the immutable catalogue against the compiled implementation, existing protocol identity, supported stimuli, presentations, interactions, response shapes, capabilities and assessment contracts. Use one validated shared catalogue at runtime rather than repeated SQL lookups, independent frontend stores or a fallback static metadata catalogue.
- Replace static metadata consumers in Practice, material planning, simulation, diagnostics and statistics; remove the duplicated metadata catalogue only after coordinated cutover. Keep executable dispatch, typed preparation, reducers, evaluators and Yew presentation in their existing owners.
- Map existing learning objectives, evidence and authored material through typed relations where applicable. Do not introduce a parallel mastery model. Preserve the actual prepared content and configuration identity in existing session snapshots.

The work remains Mandarin-focused. Other language products, additional exercise mechanisms and new grading semantics are outside this checkpoint. Regenerate and install the dictionary after backing up local editorial work. Older dictionary artifacts lacking these tables are structurally incompatible despite physical version 1. No personal schema or interchange changes. Compiler, real DuckDB execution, native/WASM parity, Docs generation and application acceptance remain pending under the limited-toolchain handoff.
