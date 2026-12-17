# Information density and icon-first controls

This is the normative presentation standard for new and changed UI, not a claim of existing compliance. Apply with [accessibility](ux-accessibility.md), [appearance](ux-appearance.md) and the [UI architecture](../../architecture/ui-architecture.md).

## Prefer compact, meaningful presentation

Remove titles that repeat route or panel identity, descriptions that merely restate a control, duplicate summaries and decorative icons without informational value. Place related counters, status and actions in a single compact header when practical. Use progressive disclosure for provenance, technical diagnostics and secondary configuration; retain direct access to errors and required actions. Preserve meaningful exercise names, learning instructions, Chinese content and disambiguating labels. Compactness must not sacrifice comprehension, touch targets or focus visibility.

| Control or content | Default presentation |
| --- | --- |
| Familiar contextual action (Back, Refresh, Play, Stop, pronunciation) | Icon-only when meaning is clear. |
| Settings or export | Icon-only when unambiguous; short format or destination label when needed. |
| Unfamiliar, ambiguous or consequential action | Concise visible label, optionally with icon. |
| Destructive action | Recognizable action and explicit confirmation identifying consequence and target. |
| Progress and counts | Compact numbers and semantic indicators; retain short labels when needed to distinguish metrics. |
| Error or unavailable capability | Concise visible reason and relevant recovery action. |
| Learning content and exercise names | Preserve meaningful text; never replace instructional content with ambiguous icons. |

## Interaction and accessibility

Use existing `zipeek-ui` controls and semantic theme tokens. Icon-only buttons and links require accessible names, keyboard operation, visible focus and appropriate disabled/pressed/expanded semantics. Provide tooltips where helpful; they are not the accessible name or the sole explanation for a disabled action. Do not rely on color alone. Preserve native control semantics and existing target-size and contrast requirements. Use visible text whenever icon meaning is uncertain, especially on touch devices. Avoid repeated headings and icon-plus-label combinations that add no information.

## State and responsive presentation

Keep loading, empty, unavailable, failed and completed states distinct. Preserve layout during loading where practical; do not fabricate counts. Errors remain visible and actionable, with optional expandable diagnostics. Derive capability admission from authoritative service and exercise requirements, not a separate UI guess. For dependent activities, follow the approved [Practice catalogue task](../../todo/10-practice-catalogue.md) and its admission policy; do not disable unrelated activities. This standard does not assert that service-dependent tiles are already implemented. Wrap controls and preserve access at narrow widths; avoid unnecessary scrolling without clipping content.

## Review criteria

Inspect light/dark themes, keyboard and touch use, narrow and ordinary desktop widths, loading/empty/error states and disabled-action explanations. Check accessible names on actual native nodes and ensure icon-only controls remain discoverable. Compare changed layouts with the shared gallery and feature acceptance scenarios. Record screenshots and runtime evidence when tooling permits. The compact refinement header remains an approved pending requirement in [task 11](../../todo/11-dictionary-assignment-coverage.md), not an implemented example.
