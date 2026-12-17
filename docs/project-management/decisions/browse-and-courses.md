# Browse, course and notification decisions

Part of the [Web and UI](web-and-ui.md) contract. See [current product policy](current-product-policy.md) for superseding current requirements; dated entries are approval provenance, not implementation or acceptance claims.

## D45 Hybrid Browse layout with URL-driven search

**Status:** Approved 2026-11-04 by explicit user selection.
**Owner:** UX,
[UI_ARCHITECTURE](../../architecture/ui-architecture.md),
[Current state](../current.md).
**Index row:** [D45](index.md#current-approved-policies).

The user selected the hybrid Browse direction: retain the modern mockup's
search bar, vocabulary result cards, and separate personal Word Set management
panel, while implementing URL-authoritative search and removable filter chips.
The formerly mandated smart-combobox and desktop-table presentation in
UX-BROWSE01 is superseded. The existing A37 filter tokens and two-layer URL
codec, global search strategy, canonical `q`/`strategy`/`f`/`page`/`page_size`
parameters, replace-state navigation, pagination semantics, and keyboard
requirements remain binding unless separately revised.

Result cards use the five previously approved fields. The sidebar is responsive
and does not require an always-visible second column on small screens. Invalid
saved-set selection never silently widens a query. No change to practice URL
encoding or deterministic round replay is authorized by this decision.

This decision changes the **target UX**; it does not claim URL synchronization
or chips are implemented in the existing source. Implement and validate them
under A13 before marking Browse complete. No new dependencies or DB schema
changes are approved here.

---

## D54 - Locked pedagogical course tiles
**Status:** Approved product behavior, implementation and evidence-store verification pending.

With pedagogical mode enabled, a grammar course without qualifying evidence remains visible as a dimmed locked tile with no lesson details exposed by the tile. A locked tile does not imply a mastered or attempted topic. Evidence is local and must be validated before visual unlocking; do not infer acquisition merely from enabling pedagogy. Existing authored learning experiences and persisted mastery must be reconciled before gating their routes.

## D55 - Rolling grammar-pattern evidence window
**Status:** Approved product direction, scoring design and implementation pending.

The grammar reveal proposal uses seven qualifying days within the previous fourteen local calendar days, tracked separately for each stable grammar-pattern identity. Each qualifying day requires ten successful, independently assessed exercises containing that pattern. Only appropriately verified Translate Sentence, Sentence Builder, and Sentence Transformation observations can contribute. Attempts requiring hints, duplicate answers or unverified AI judgment must not silently count. Timezone, repeated attempts, partial opacity and durable evidence retention remain design/acceptance gates. This policy is independent of D52's consecutive-date Hanzi recognition acquisition contract.

## Notifications and query exports
Approved a shared typed notification queue, palette-derived presentation, reduced-motion-aware entry/exit transitions, separate saved-practice placement, and CSV/JSON export actions with actual native file receipts and restricted reveal. Browser-only downloads must not claim a known filesystem destination.


## Browse redesign
Approved: compact iconographic search/filter controls, opaque suggestions, stable results viewport, ten compact entries with pinyin under Hanzi, right-side controls, exact first/last navigation, Animato transitions, and dedicated entry route using existing data. No new dependency, schema migration or corpus changes. Source implementation is a WIP pending WASM and browser verification. Full lexical curation and URL-authoritative state remain separate work.
