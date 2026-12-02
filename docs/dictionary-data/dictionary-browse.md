# Dictionary Browse - design and implementation status

Approved 2026-11-04. The design reference is the dark-theme Dictionary mockup.

## Responsibilities

Browse is for **finding, hearing, inspecting and collecting words**, not for
choosing quiz types or launching an ambiguous one-word quiz. Any selected Word
Set can be handed off to Practice with its identity preserved. Practice then
chooses exercise types, mode and any relevant specialized configuration.

## Results presentation

- Five visible rows per page; issue the database query with one lookahead row
  so Next is enabled only if another page exists. Keep Previous/Next inside
  the result panel and show the current page number. No synthetic total count.
- Each list row places simplified hanzi and pinyin **on the same line** when
  horizontal space allows; traditional characters remain supplemental.
  Meanings wrap. Long definitions do not force horizontal page overflow.
- Each row has an accessible **Listen** icon using the existing `ListenButton`
  and Web Speech synthesis `zh-CN`, plus Add/Remove from the chosen Word Set.
  Do not imply TTS provides authoritative tone/reading validation for
  heteronyms; speech synthesis uses simplified word text and device voices.
- No generic per-word Practice action, and no bottom-of-Browse “Translate
  selected vocabulary” button that might mean either word translation or
  exercise generation. The selected Word Set panel offers a named, disabled-
  when-empty “Use <name> in Practice” action instead.
- Search is automatic with a short debounce for text; filters change
  immediately. Refresh uses a Lucide icon with an accessible name. Clear
  resets filters. The underlying reducer/query contract is retained.

## Later (not yet implemented)

- Row details disclosure with sense/reading provenance, usage examples,
  full meanings and an explicit pronunciation target if disambiguated.
- Optional bulk selection and Save selected rows, with clear scope semantics
  (current page versus complete filtered result set). No implicit “all”
  operation across undisplayed pages.
- A full URL-authoritative Browse state codec and history handling remain
  separate work. Current route-local reducer does not implement that design.
- Additional numbered page navigation only after a trustworthy total-count
  query exists; do not invent “Page N of M”.

## Dictionary Word Set destination

The current Word Set selection is the default destination for Dictionary Add/Remove actions, as clarified by the user. Selecting a set in Word Sets or Dictionary updates a separate browser-local preference. On reload the selection is validated against existing Word Set IDs; if the set no longer exists, the first available set is selected. The preference does not change the Word Set backup format and does not override Practice vocabulary selection.

## E2E acceptance

Verify 5 rows per page, independent next/previous, query lookahead,
state-cancelled searches, keyboard search/refresh, row Listen accessibility,
selected-set Add/Remove, empty saved-set start disabled, and route handoff with
saved-set preselection. Run at 320, 768 and 1440 px in both themes. Speech
synthesis calls may be mocked at the browser boundary for deterministic CI;
voice quality is a device test, not an automated correctness assertion.

## Structured filter suggestions

Browse separates free-text search from structured filter suggestions for HSK system and level, category and part of speech. Active chips can be removed independently, and Clear returns to the unfiltered query. The result list is capped at five visible rows with lookahead pagination. Do not resurrect the obsolete release-specific autocomplete contract or infer unverified AI categories from text.

## Source provenance

A full pre-reconciliation copy is retained in [historical source evidence](../archive-history/audits/maintained-source-snapshots/dictionary-data-dictionary-browse.md). Dated implementation claims in that snapshot are not current build or browser verification.


## R734 query contract

Browse returns a typed page containing the matching words and exact total. The total is computed from the identical parameterized membership and text predicates, without the display projection or page limit. The runtime uses ten records per page. No lexical schema, source content, classification, or generated database is changed. Verify SQL and the current generated database locally before acceptance.
