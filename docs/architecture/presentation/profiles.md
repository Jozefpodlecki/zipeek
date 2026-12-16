# Presentation profiles

## Resolution and persistence

A presentation context identifies a particular use of linguistic data, not a route alias or a concrete Rust component name. A compact Browse result, detailed dictionary entry, Word Set member, lookup suggestion and non-assessed learning preview have different information needs and should eventually have independently configurable contexts. A single change must not silently affect all of them. Current implementation exposes only lexical Browse.

The product declares the applicable field capabilities and ordered default settings. Application's `LexicalPresentationProfile` resolves that ordered list against `PresentationPreferences` stored in the existing `Preferences` document (`zipeek.preferences.v1`). The profile has a closed typed field vocabulary for the first implementation, with stable snake-case field keys. It is not a free-form dictionary of database column names. `LexicalFieldSetting` stores field identity and visibility together so order and visibility cannot diverge. The default product list is the supported-field allowlist for Browse.

Resolution is deterministic: the primary written form is mandatory and first; admit the first occurrence of each supported override field in its stored order; ignore duplicate or unsupported known field identities; append unmentioned supported fields using product defaults. A move exchanges neighboring optional fields, including disabled fields, and cannot move a field before the primary form. Visibility never changes order. Reset clears only the context override, so the effective profile again follows current product defaults. Unknown field enum values are not silently converted to a different field. The existing preferences document parsing and storage error policy applies; there is no new legacy compatibility reader.

The Settings editor writes through `PreferencesStore::update` with the existing storage-generation guard and latest persisted preferences. The write mutates only presentation preferences; the preview and controls commit the new profile only after persistence succeeds. On failure, retain the last displayed profile and present a recoverable typed failure through the technical-error boundary. Other preferences are not replaced by an old editor snapshot. Defaults are used for a missing context override. Browse reads the effective profile at render/mount through the existing store; it does not add a provider or query for each entry. Live concurrent editing across windows is not a new synchronization contract in this checkpoint.

All user presentation settings are personal data. The generated dictionary remains read-only. Keep the existing personal storage version and keys; dictionary regeneration never resets personal choices. The existing Settings reset scope still applies. Do not add data migration or destructive reset solely for this feature.

## Supported Browse settings

| Field identity | Meaning | Mandarin default |
| --- | --- | --- |
| `primary_form` | Representative written form | On, fixed first |
| `alternative_form` | Differing alternative written form | On |
| `pronunciation` | Selected available reading | On |
| `meaning` | Compact first available meaning summary | On |
| `entry_type` | Lexical entry type and available subtype | On |
| `part_of_speech` | Existing grammatical classifications | On |
| `proficiency` | Available framework-specific level labels | Off |

This order is the product default, not hardcoded render order. Missing optional values produce no empty field, separator, placeholder definition or invented classification. The Settings preview is a product sample with the same renderer; it demonstrates available fields without asserting that a sample is an installed dictionary record.

Browse supports a persistent horizontal or vertical layout, with vertical as the Mandarin product default. The layout override is independent of field order and visibility; reset clears both overrides. The existing serialized field array is preserved. Settings and Browse share the same Tailwind flex renderer; horizontal fields wrap in available width. The editor places the preview alongside the controls on wide screens and stacks them on smaller screens.

## Future profile capabilities

Add form/orthography and transcription-system selection when their canonical identities and available data are defined by E5/E7. Other choices may include explanation language, preferred meaning/definition style, context-appropriate properties, bounded lists, labels, layout slots and approved conditional visibility. Represent each concrete behavior with typed, validated settings and renderer capabilities, not unrestricted expressions. A profile only controls presentation of admitted data; it does not change the lexical query's eligibility, relevance ranking, result count, stable IDs, speech target, saved-set membership or assessed exercise behavior.

The eventual resolver should distinguish a supported capability (compiled product and registered implementation), actual source coverage (data may be absent), and permitted user choice (context/pedagogical constraints). Context-specific required fields must not be removable. Missing optional contributions do not render, and an unregistered renderer must not cause a direct import or arbitrary dynamic execution. Define extensible field identities with the [contribution contract](capabilities.md) only when the first real extension is integrated. The currently implemented enum is intentionally limited to core lexical Browse fields.
