# Presentation settings

Presentation is a production category in global Settings, alongside Appearance. Appearance controls how the interface looks; Presentation controls which linguistic information is displayed and in which order. The user may adjust it on the browser or desktop through the existing Settings navigation and responsive layout. Development Diagnostics is not the editor.

## Current implementation

Open Settings, then Presentation. The Lexical entries section currently configures Browse results. The primary written form is always first and visible. Use the existing checkboxes to show or hide other supported fields, and labelled up/down controls to reorder them. Controls that cannot perform a valid move are disabled. Fields missing from an individual entry are omitted. The sample preview updates after each successful preference save, using exactly the Browse field renderer. It is explicitly an illustration, not a record from the dictionary. Restore product defaults resets only the Browse profile. Save failures leave the previous profile visible and expose the existing accessible technical error presentation.

The current Mandarin default shows primary and differing alternative form, pronunciation, first meaning summary, entry type and part of speech. Proficiency labels are optional and disabled by default. The Browse row still opens the detailed entry and provides the existing pronunciation and Word Set controls. Hiding a field does not change search or speech; it does not remove the underlying linguistic information. The detail page and exercises are not governed by this profile. No database regeneration is required.

## Future contexts

Expose independently editable contexts for detailed lexical entries, personal collections, suggestions and appropriate non-assessed previews only when those contexts implement the contract. Graphic, grammar, phonology and morphology presentation will be added when supported by typed data and renderers. Additional fields, representation selectors, explanation languages and formatting must be applicable to the current product, with an accurate preview and restore-default action. Do not add inert toggles or allow learners to reveal hidden answers through presentation preferences. Configuration must remain keyboard-operable, responsive to narrow settings panes, accessible and consistent with shared UI controls and theme surfaces.

See [architecture](../../architecture/presentation/README.md) and [implementation roadmap](../../project-management/presentation-roadmap.md).
