# Dictionary assignment coverage and overlap audit

Status: open (approved outstanding taxonomy audit, refinement diagnostics header simplification and evidence/timeout efficiency audit; routine taxonomy expansion remains closed).

The shared protocol now exposes deterministic category-assignment review diagnostics for uncategorized senses and ancestor/descendant co-assignments, including entry/sense identities, entry review status and canonical source-record references. Compiler audit prints totals and a bounded finding preview. Neither finding is labelled a proven omission/redundancy, and no taxonomy or assignment data changed. Live linguistic review, query measurements, visual settlement/cutover and runtime acceptance remain open.

## Objective and dependencies

Audit assignment quality against the existing 700 definitions and 66 roots. Preserve category identities and source evidence. Coordinate canonical entry/sense ownership with task 09 before changing reconciliation.

## Source entry points

`crates/zipeek-data-compiler/src/editorial.rs`, `crates/zipeek-data-protocol/src/coverage.rs`, `crates/zipeek-data-compiler/src/refinement/generation/inference/mod.rs`, `crates/zipeek-db-gen/data/categories.csv`, and the editorial workflow specification.

## Implementation

Inspect the existing classification audit and category frequencies. Distinguish missing assignments, justified uncategorized senses and overlapping or redundant assignments without classifying by gloss keywords. Extend the existing audit with concrete diagnostics where supported by canonical evidence. Correct only evidence-backed assignments through existing compiler workflows. Preserve taxonomy count, IDs, licensing, provenance and dependency pins. Do not invent categories to improve coverage percentages.

## Compilation and acceptance

Check data protocol, compiler and generator. Run directly relevant existing audit tests. Regenerate/install the dictionary if canonical data changes; physical schema version stays 1. Validate actual category references and representative Browse/filter results. Report remaining linguistic review separately from structural coverage.

## Detailed remaining-work contract

**Objective:** Audit assignment quality without expanding the approved taxonomy.

### Owning specifications

- [editorial-workflow.md](../dictionary-data/editorial-workflow.md)
- [linguistic-blueprint.md](../dictionary-data/schema/linguistic-blueprint.md)

### Verified source entry paths

- `crates/zipeek-data-compiler/src/editorial.rs`
- `crates/zipeek-data-protocol/src/coverage.rs`
- `crates/zipeek-db-gen/data/categories.csv`

### Implementation sequence and requirements

1. Inventory existing audit diagnostics and assignment frequency by category and sense; distinguish missing, justified uncategorized, overlapping and redundant assignments.
2. Trace representative cases to canonical source evidence; do not infer category from gloss keywords.
3. Extend existing diagnostics where evidence supports them; correct only evidence-backed assignments through compiler workflow and coordinate ownership with E5.

### Independent UI subtask: compact dictionary refinement header

Source implemented: explicit Header/Report summary layouts, aggregate counters in the main header and retained detailed report. WASM compilation passed; native database-only compilation passed. Browser, responsive and assistive-technology acceptance remain outstanding; no tests added or run at user request.

The user approved replacing the prominent book icon and "Dictionary refinement" heading with the aggregate queue totals, without the extra summary information currently shown below it. This is a presentation-only change, independent of taxonomy corrections and assessment scheduling.

Source entry points:
- `crates/zipeek-web/src/platform/diagnostics/refinement/mod.rs`: page header, worker phase, report, Start/Stop actions, queue snapshot and tabs.
- `crates/zipeek-web/src/platform/diagnostics/refinement/summary.rs`: `QueueSummary`, aggregate state counts, per-capability totals, difficulty coverage and visual score coverage.
- `crates/zipeek-web/src/platform/diagnostics/refinement/report.rs`: reuses `QueueSummary` with progress; do not accidentally remove detailed report information.
- [Editorial workflow: development desktop refinement diagnostics](../dictionary-data/editorial-workflow.md#development-desktop-refinement-diagnostics).

Implementation:
1. Replace the icon/title region with a compact row of the existing aggregate persistent queue totals: Pending, Running, Completed, Deferred, Blocked, Failed and Retry scheduled. Preserve other actually returned states if present; use grouped numeric counts and the existing semantic state indicators.
2. Remove the separate summary card from the main page, including its duplicate "Queue totals" heading, per-capability breakdown, vocabulary difficulty coverage and sense visual score line. Keep the detailed execution report and existing capability-filtered tabs functional; do not remove backend coverage queries or stored metadata as a side effect. If a shared summary component is reused, give main-header and report layouts explicit distinct presentation modes.
3. Retain the worker phase, report icon button, Start/Stop controls and their accessible names, disabled states, focus and existing lifecycle behavior. No new status polling, queue aggregation algorithm, scheduler, database mutation or dependency change.
4. Preserve meaningful stale/unavailable/uninitialized states and source notices or command failures where actionable; never replace an unknown count with zero. Allow wrapping at narrow widths and keep counts visible without overlapping actions. The container must retain an accessible queue-totals label even without a large visible title.
5. Keep the existing tab row directly below the compact header and preserve selected tab, inline job target, report lifecycle, and live worker continuity.

### Independent refinement subtask: evidence sufficiency, retrieval and timeout diagnostics

Implementation checkpoint: native lexical contract `native-lexical-refinement-3` removes unconditional Kaikki retrieval. Initial inference receives canonical content, attached primary evidence, category candidates and bounded provider availability. The model owns linguistic sufficiency assessment; supplementary tool calls require a bounded `evidence_gap`. Successful normalized requests are cached within the session against provider/source availability; dispatch, cache hit and completion are distinct events. Unavailable tool outcomes remain retryable within bounded session limits. `TransportTimeout` is distinct from session `Deadline`. Live-model sufficiency and provider-selection acceptance remains open.

Native visual execution and the assessed-image consumer cutover are now approved scope, and remain incomplete. Same-outcome stale pending replacement avoids rewriting the unchanged indexed outcome column. Changing representability still fails against the pinned DuckDB runtime: deleting associations and updating their referenced assessment's indexed `outcome_id` in the same transaction raises a foreign-key constraint error. `visual_reassessment_can_change_representability` is an explicit failing acceptance gate. Preserve schemas, reviewed records and atomic rollback; do not commit association deletion separately.

Remaining coordinated implementation:

1. Resolve outcome-changing replacement under the existing schema and atomic transaction contract, or obtain an explicit decision on conflicting constraints. Verify both outcome transitions and rollback before native capability activation.
2. Connect sense-level visual queue preparation, missing/stale reconciliation, methodology loading, bounded discovery, existing AI proposal validation and revision/fingerprint-safe settlement through native/database owning layers. Preserve independent capabilities and reviewed records.
3. Expose missing, current pending/reviewed, stale, protected and representable/non-representable coverage and reassessment state in the existing report. ZDF visual scores are separate from representability assessments.
4. Complete pre-limit assessed-image selection, exact sense/representation transport, reviewed dependency and individual ZDF visual admission, family compatibility, contextual interpretation and representation-bound cache identity. Actual image generation remains independent. Keep the heuristic path until coordinated cutover acceptance.
5. Complete deterministic and live provider fixtures and the visual lifecycle/consumer acceptance scenarios in the owning visual specification. No task is accepted or removed.

User-reported fixtures: `责备` (責備) and `负有`. Existing CC-CEDICT evidence may already establish the relevant meaning. For `责备`, category prefetch returned zero candidates for blame/criticize/condemnation/reproach; two apparently identical Kaikki provenance events were shown, followed by tool round 2 response-body timeout at 317630 ms against a 600 s session budget. Provenance metadata is not the full tool result; duplicate events do not prove duplicate provider requests. Do not assume either entry needs a lexical change.

Source entry points: `crates/zipeek-native/src/refinement/session.rs` (prompt, registry, tool limits, provenance publication), `crates/zipeek-native/src/refinement/tools.rs` (category queries and tool registration), `crates/zipeek-native/src/refinement/scheduler.rs` (failure reporting/retry), `crates/zipeek-ai-client/src/error.rs` (transport timeout classification), and the existing AI tool executor and provider adapters. The current client maps transport timeouts to `AiFailureClass::Deadline`; the scheduler formats that class as a session deadline error. Trace actual timeout settings and consumers before changing shared failure contracts.

Requirements:

1. Assess existing canonical content and attached primary CC-CEDICT/HSK evidence first. Admit supplementary retrieval only for a concrete unresolved sense, ambiguity, conflicting evidence, missing grammatical information or another material evidence gap. Do not require Kaikki for every entry; preserve provider availability for justified requests. Inspect actual prompts and tool admission, not merely diagnostic events.
2. Permit completion without changes and without supplementary calls when evidence is sufficient. Stop retrieval when the gap is resolved or additional evidence adds nothing; do not fabricate evidence or force an edit. Preserve existing validation, review and provenance requirements.
3. Keep lexical correctness, evidence completeness and taxonomy assignment independent. Investigate zero-result category retrieval against the existing taxonomy and query implementation; improve candidate discovery only where supported. No category invention, gloss-keyword classification, or mandatory supplementary dictionary lookup solely because category search is empty.
4. Reuse equivalent successful supplementary results within the assessment session using provider, operation, normalized query and relevant source identity/options. Prevent redundant calls and duplicate provenance publication while retaining distinct legitimate evidence; do not cache transient failures as successful results. Trace whether the reported duplicate events originate from repeated requests or publication. Keep bounded tool/session limits and cancellation behavior.
5. Distinguish actual session deadline exhaustion from request/response-body transport timeout, provider failures and cancellation. Preserve retry eligibility, bounded attempts/backoff and truthful queue state; inspect fresh attempt budgets and remaining-time handling. Do not simply increase timeout values. Record effective request timeout where known, elapsed/remaining session budget, round, failure cause and retry disposition without exposing credentials or raw sensitive payloads.
6. Record bounded per-attempt inference requests, tool calls, cache hits, rejected/redundant calls and elapsed times, including failures. Compare representative sufficient-evidence and genuine-gap fixtures before/after; report measured efficiency without inventing performance thresholds. Keep detailed diagnostics in existing report/events rather than expanding the compact header.

Acceptance:
- [ ] Sufficient primary evidence for `责备` and `负有` fixtures completes without unnecessary supplementary lookup or forced changes; fixture evidence must actually support the decision.
- [ ] Missing/conflicting evidence admits appropriate supplementary retrieval; unsupported or unhelpful results do not force edits.
- [ ] Empty category candidates do not imply lexical insufficiency; representative supported categories remain discoverable and taxonomy identities/counts remain unchanged.
- [ ] Repeated equivalent tool calls reuse results; distinct queries/providers remain distinct; provenance is accurate on success and failure.
- [ ] Simulated response-body timeout before session deadline is reported as transport timeout; actual deadline, cancellation and provider failure remain distinguishable; retry/backoff and terminal states are verified.
- [ ] Diagnostics report actual inference/tool counts and timing, including failed attempts, with no credential leakage; no unbounded context or cache growth.

### Acceptance test matrix

- [ ] Missing assignment.
- [ ] justified uncategorized sense.
- [ ] overlapping assignment.
- [ ] invalid category reference.
- [ ] unchanged 700 definitions and 66 roots.
- [ ] representative Browse/filter results after regeneration if data changes.
- [ ] Main refinement header contains aggregate state counters once, without the book icon, visible title or separate expanded summary card.
- [ ] Counters reflect the same queue snapshot while stopped, starting, running and stopping; stale/unavailable/empty state stays truthful.
- [ ] Capability breakdown, difficulty coverage and visual-score detail no longer clutter the main header; detailed report still has its existing progress and data.
- [ ] Report opens/closes and Start/Stop behavior remains unchanged; changing tabs or opening History details does not reset the worker or queue.
- [ ] Verify 320px/390px widths, desktop width, keyboard focus and screen-reader names with no overlapping controls.

### Scope, decisions and closure

Report unresolved linguistic review separately from structural coverage; no invented categories or coverage target. Record changed paths, requirement-to-test evidence, actual commands/results and unresolved gates in the root handoff. Existing fixtures are not passing results. Apply the owning execution profile; no task closes until applicable acceptance is demonstrated.
