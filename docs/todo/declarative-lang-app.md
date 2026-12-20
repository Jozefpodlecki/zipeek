# Declarative, language-agnostic application architecture

## Objective

Transform Zipeek into a single declarative, capability-driven language-learning engine whose content, presentation and available functionality are determined by database configuration and registered Rust implementations.

Mandarin must become the first complete configuration of the engine, rather than an implicit dependency of the application.

Zipeek must not evolve into a collection of separate language-learning products sharing a common frontend.

## Architectural principles

- Data defines content, presentation, configuration and capability requirements.
- Rust crates implement executable behaviour and reusable capabilities.
- Generic frontend components render registered definitions.
- Language-specific implementations remain isolated from generic application layers.
- The configured database determines the intended learning environment.
- Adding declarative content must not require changes to Rust enums, frontend components or CSS.
- Existing registries, contracts and extension mechanisms must be reused wherever possible.
- Configuration validation must be structural and semantic rather than dependent on fixed record counts.
- No silent fallback to Mandarin-specific behaviour.

## 1. Existing architecture audit

Perform a repository-wide audit covering:

- Core domain models.
- Dictionary schema, repositories and projections.
- Application services and preferences.
- Frontend components, routes and navigation.
- Appearance, typography and themes.
- Exercise configuration and execution.
- AI protocols, prompts and linguistic validation.
- Speech synthesis, recognition and pronunciation.
- Pedagogy, proficiency and learning evidence.
- Games, courses and specialized features.
- Plugin registration and product composition.
- Database generation and validation.
- Static resources and asset resolution.

Classify each language-specific dependency as:

1. Declarative content requiring migration into database configuration.
2. Generic behaviour requiring a language-neutral contract.
3. Specialized behaviour requiring a registered capability implementation.
4. Legitimate language-specific ingestion or content processing.
5. Obsolete compatibility code requiring removal or migration.

Do not mechanically rename language-specific identifiers without resolving their underlying architectural dependencies.

## 2. Declarative application configuration

Establish a typed application configuration contract resolved from database metadata.

The configuration must describe, where applicable:

- Learning language and supported varieties.
- Orthographies, scripts and transcription systems.
- Definition and explanation languages.
- Proficiency frameworks.
- Available application features.
- Navigation entries and ordering.
- Settings sections and presentation metadata.
- Exercise definitions and execution bindings.
- Themes and appearance defaults.
- Typography and preview samples.
- Required and optional capabilities.
- Asset references.

Reuse existing dictionary metadata, writing profiles, exercise catalogues and plugin registries before introducing additional structures.

Avoid duplicating metadata across configuration tables.

The configuration must describe a single configured application environment, not a collection of language-specific products.

## 3. Declarative themes and appearance

Remove hardcoded theme catalogues, language-specific theme selection logic and fixed theme enumerations from generic appearance infrastructure.

Theme definitions must be supplied through declarative configuration.

Each theme must support:

- Stable identifier.
- Display title.
- Presentation order.
- Light and dark variants.
- Semantic colour tokens.
- Background asset.
- Preview asset.
- Optional decorative assets.
- Background positioning and sizing.
- Overlay configuration.
- Default selection metadata.

The engine must define the supported semantic design-token contract. Configuration supplies the values.

The existing appearance page must render all configured themes dynamically.

### Requirements

- No fixed number of themes.
- No mandatory language-specific theme collections.
- No language-to-theme dispatch in Rust.
- No theme-specific frontend components.
- No theme-specific CSS required when adding a theme using existing tokens.
- No mandatory cultural imagery.
- No hardcoded Chinese title-bar ornament.
- Optional decorative assets resolved through configuration.
- Stable theme identifiers persisted in personal preferences.
- Validated fallback when a previously selected theme becomes unavailable.

Migrate all six existing themes without introducing visual regressions.

A configuration containing three themes and another containing four themes must work with the same generic appearance implementation.

## 4. Asset management

Establish a shared declarative asset-resolution contract for application content.

Supported resources may include:

- Theme backgrounds and previews.
- Decorative graphics.
- Fonts.
- Illustrations.
- Audio.
- Course resources.
- Game resources.
- Other non-executable presentation assets.

Database records should describe asset identity, resource location, media type and relevant integrity metadata.

Determine whether existing resource storage and packaging mechanisms can be extended before introducing additional infrastructure.

Large binary assets should not be duplicated unnecessarily inside database records.

Asset resolution must support offline operation, validated resource locations and predictable failure handling.

Do not introduce a marketplace, remote content distribution system or dynamic executable plugin loader as part of this task.

## 5. Typography and writing presentation

Replace the hardcoded Chinese Characters settings implementation with a generic typography renderer.

Resolve the following from configured writing metadata:

- Settings section title.
- Available typefaces.
- Supported scripts.
- Orthography labels.
- Font fallback chains.
- Preview samples.
- Writing direction.
- Text size options.
- Text spacing options.
- Relevant writing capabilities.

The Mandarin configuration may continue displaying the title “Chinese Characters”. An Arabic configuration may supply “Arabic Script”.

Neither title should be embedded in the generic typography component.

Migrate generic appearance preferences away from Mandarin-specific names, including Hanzi-specific size and spacing preferences.

Specialized stroke animation and writing-system preferences must remain owned by their respective capabilities.

Support bidirectional text and script-appropriate rendering without language-specific branching in generic components.

Preserve existing user preferences through explicit compatibility migration.

## 6. Generic lexical and linguistic models

Remove Mandarin-specific assumptions from generic vocabulary contracts.

Replace fixed fields representing:

- Simplified Chinese.
- Traditional Chinese.
- Pinyin.
- Numeric Pinyin.
- English definitions.
- HSK 2.0 levels.
- HSK 3.0 levels.

With typed representations of:

- Registered written forms.
- Orthography assignments.
- Transcriptions and transcription systems.
- Language-tagged definitions.
- Proficiency framework assignments.
- Linguistic properties.
- Graphic units and their relationships.

Reuse the existing `DictionaryWritingProfile` and associated registry structures.

Migrate dictionary queries, repository projections, search, filtering and presentation consumers to the generic contracts.

Avoid retaining parallel Mandarin-specific and generic vocabulary models indefinitely.

## 7. Capability architecture

Introduce or extend typed capability contracts for executable linguistic behaviour.

Potential capabilities include:

- Sentence segmentation.
- Word segmentation.
- Orthographic normalization.
- Answer normalization.
- Transcription processing.
- Lexical-tone processing.
- Morphological analysis.
- Grammar validation.
- Sentence assessment.
- Pronunciation assessment.
- Graphic decomposition.
- Stroke-order processing.
- Writing-system interaction.

Organize implementations around reusable capabilities wherever practical.

Language-specific crates are appropriate when behaviour genuinely requires language-specific algorithms.

Writing-system implementations must be reusable across languages where applicable.

The generic engine must resolve configured capability requirements against registered implementations.

### Dependency requirements

- Generic crates must not import concrete language implementations.
- Concrete implementations must depend on generic capability contracts.
- Application composition must register available implementations.
- Configuration must determine which registered implementations are required.
- Missing required implementations must produce actionable configuration errors.
- Missing optional implementations must disable only the dependent functionality.
- No silent substitution with an unrelated language implementation.
- No dynamic executable plugin loading unless separately approved.

Review the existing product composition architecture and remove unnecessary language-product abstractions.

## 8. Declarative settings and navigation

Extend existing registration infrastructure so configurable settings sections and navigation entries can be resolved from application configuration.

Declarative definitions should support:

- Stable identifiers.
- Display labels.
- Descriptions.
- Icons.
- Ordering.
- Capability requirements.
- Visibility conditions.
- Registered renderer or route identifiers.

Provide reusable controls for standard configuration types.

Specialized settings and interactive features may use registered Rust components.

Do not attempt to encode arbitrary frontend behaviour or executable logic in SQL.

Core operational settings, diagnostics, recovery and application management must remain accessible when optional learning capabilities are unavailable.

## 9. Exercise catalogue and execution

Extend the existing database-driven exercise catalogue rather than replacing it.

Generic exercise implementations must operate on registered learning representations rather than assuming Hanzi, Pinyin or English.

Migrate:

- Question and answer modalities.
- Exercise format definitions.
- Transcription visibility.
- Pronunciation playback.
- Vocabulary selection.
- Proficiency filters.
- Material selection.
- Answer validation.
- Learning evidence.

Language-specific presentation labels may remain in declarative exercise definitions.

Specialized exercises must declare their required capabilities.

For example, stroke tracing requires an appropriate stroke-order and writing capability; it must not appear as an unsupported generic exercise.

Preserve existing exercise identifiers and persisted configuration compatibility where practical.

## 10. AI and speech

Extend the existing language capability migration to cover all AI and speech functionality.

Remove hardcoded Mandarin–English language pairs and implicit Mandarin defaults from generic execution paths.

Use explicit typed language information for:

- Source language.
- Target language.
- Analysis language.
- Explanation language.
- Requested orthography.
- Transcription system.
- Proficiency framework.

Resolve linguistic processing through registered capabilities.

Keep generic AI transport, provider management, response validation, operation tracking and error handling independent of language-specific algorithms.

Speech providers must advertise supported languages and relevant capabilities.

Pronunciation requests, downloads, synthesis, recognition and verification must use the configured language rather than hardcoded language tags.

## 11. Pedagogy, profile and statistics

Replace hardcoded HSK and Hanzi learning assumptions with registered learning subjects, proficiency frameworks and evidence types.

Generic learning progression must support:

- Vocabulary recognition.
- Written-form recognition.
- Graphic-unit recognition.
- Pronunciation.
- Grammar.
- Listening comprehension.
- Reading comprehension.
- Written production.
- Spoken production.

Expose only the metrics and learning subjects supported by the configured environment.

Migrate profile pages, statistics, dashboards, review filters and learning targets accordingly.

HSK and Hanzi-specific metrics may remain available through Mandarin configuration and registered capabilities.

## 12. Specialized features and cultural content

Preserve legitimate specialized functionality without making it a mandatory dependency of the generic engine.

Examples include:

- Hanzi Studio.
- Han character decomposition.
- Stroke-order exercises.
- Pinyin processing.
- Lexical-tone games.
- Chinese geography games.
- Language-specific grammar processing.
- Cultural illustrations and ambient decorations.

Register specialized functionality through existing plugin or capability mechanisms.

Cultural presentation assets and content must be configurable independently of executable behaviour.

Do not force specialized implementations into artificial universal abstractions.

## 13. Database ownership and compatibility

Maintain clear logical ownership between:

- Declarative application configuration.
- Dictionary and learning content.
- Personal preferences and learning progress.
- External resource assets.

Review the existing database architecture before deciding whether additional physical storage is necessary.

Do not introduce another database merely to separate logical configuration domains.

Preserve dictionary schema version 1 unless a schema version change is separately approved.

Document any required dictionary regeneration, preference migration or compatibility handling.

## 14. Configuration validation

Replace fixed reference-data cardinality assertions with meaningful structural and semantic validation.

Validation must cover:

- Unique identifiers.
- Referential integrity.
- Required configuration records.
- Supported schema and contract versions.
- Valid execution bindings.
- Missing, duplicate and unsupported execution fields.
- Required capability availability.
- Compatible representation types.
- Valid theme tokens and values.
- Asset availability.
- Valid default selections.
- Valid renderer and route registrations.
- Unsupported configuration combinations.

Diagnostics must identify the affected configuration entity and the specific invalid, missing or unsupported values.

Do not weaken execution-contract validation to accommodate incomplete configuration.

Configuration failures must use existing styled error presentation and diagnostics infrastructure rather than unstyled error labels.

## 15. Repository governance

Update `AGENTS.md` with the architectural rules established by this task.

Require future implementations to:

- Prefer declarative content over hardcoded catalogues.
- Reuse existing registries and capability contracts.
- Avoid language-specific dependencies in generic layers.
- Avoid fixed catalogue cardinalities.
- Preserve configuration and preference compatibility.
- Validate new configuration against executable contracts.
- Format all SQL INSERT column declarations using one column per line.
- Document architectural exceptions and their justification.

Integrate this work into the existing active TODO structure without exceeding the established ten-task limit.

## Implementation sequence

1. Audit existing configuration, registries and dependency boundaries.
2. Establish the declarative application configuration contract.
3. Migrate generic lexical models and dictionary projections.
4. Establish capability resolution and implementation ownership.
5. Migrate themes, assets and typography.
6. Migrate settings, navigation and application presentation.
7. Migrate exercise configuration and execution.
8. Migrate AI and speech.
9. Migrate pedagogy, statistics and specialized features.
10. Remove obsolete language-specific compatibility paths and verify the architecture.

Each implementation stage must preserve a functioning Mandarin configuration.

## Acceptance criteria

- [ ] Zipeek remains one application with one generic application shell.
- [ ] The configured database determines learning content and presentation.
- [ ] Generic application layers do not depend on concrete Mandarin implementations.
- [ ] Theme count and appearance content are resolved dynamically.
- [ ] Adding a theme requires only configuration records and assets.
- [ ] Typography settings are resolved from configured writing metadata.
- [ ] Generic vocabulary contracts support non-Mandarin written forms and transcriptions.
- [ ] Exercise availability and execution are capability-driven.
- [ ] AI and speech requests carry explicit language information.
- [ ] Navigation and specialized features respect configured capabilities.
- [ ] Existing Mandarin functionality and visual presentation are preserved.
- [ ] Existing personal preferences and learning progress remain compatible.
- [ ] Invalid configuration produces specific, styled and actionable diagnostics.
- [ ] No fixed catalogue row counts remain as content validation requirements.
- [ ] A minimal non-Mandarin configuration can initialize the same application without frontend modifications.
- [ ] Configurations containing different numbers of themes render correctly.
- [ ] Unsupported optional capabilities do not prevent unrelated functionality from operating.
- [ ] Missing required capabilities produce explicit initialization failures.
- [ ] Dependency boundaries are verified.
- [ ] Database generation, formatting, compilation and applicable tests pass.
- [ ] Documentation and release notes accurately describe the completed migration.

## Non-goals

- Building separate Mandarin, Arabic or Japanese applications.
- Introducing language-specific application shells.
- Implementing complete additional language dictionaries.
- Building a theme marketplace.
- Supporting arbitrary executable configuration.
- Introducing dynamic binary plugins.
- Rewriting existing infrastructure without demonstrated necessity.
- Removing legitimate language-specific algorithms or cultural content.

## Definition of done

A developer can tailor Zipeek to a different learning language by supplying declarative database content, resource assets and any genuinely required capability implementations.

Generic application components, appearance rendering, navigation, settings, exercise infrastructure and operational services do not require language-specific modifications.

Mandarin is a configuration of Zipeek, not an architectural prerequisite.