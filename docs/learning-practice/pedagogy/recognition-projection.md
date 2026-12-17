# Recognition evidence and recorded statistics

This article describes the source implementation, not acceptance or replacement of approved [proficiency policy](../practice/learning-evidence.md), [Knowledge Points](knowledge-points.md) or [difficulty](difficulty-framework.md).

## Recognition projection

`zipeek-pedagogy/src/recognition/{model,policy,evidence,projection}.rs` owns the portable replay contract. `RecognitionEvent<I>` carries attempt and session identity, UTC timestamp, local date, timezone label and offset, policy, mistake allowance, evaluator/version, correctness, assistance and assessment format. The generic learning-item identity admits valid Hanzi and vocabulary, not all competencies.

Default policy is seven days, 24 hours between qualifications, ten daily successes and three minimum sessions. Valid policy ranges are 1–365 days, 0–24 interval hours, and 1–1000 successes and sessions. Mistake allowance is zero, one or two. Eligibility requires a completed session, no assistance, nonblank evaluator/version and independent recall or a validated-choice format with nonblank validation ID. This checks metadata presence, not the external validity of an evaluator or choice certification.

Replay validates identities, calendar dates and offsets (−840 to +840 minutes), and rejects future evidence, conflicting duplicate attempt IDs and inconsistent mistake allowances for an item/day. The timezone label must be nonblank; the date is checked against the supplied offset, not an IANA timezone database. Identical duplicate attempts are collapsed. Events sort by UTC timestamp then attempt ID. Ineligible events count as supporting evidence rather than qualifying credit.

For each item, eligible events group by local day. A successful session identity is credited once across the replay, including across days and policy changes. Correct credit must meet both daily-success and minimum-session thresholds, so the default requires ten distinct successful sessions per qualifying day, not merely three. A correct event can qualify only after the interval from the prior qualification. Exceeding mistake allowance fails the day; a terminal day record ignores subsequent events until a policy change resets the record. Before acquisition, a missing qualifying day, failed day or changed recognition policy resets the streak. After acquisition the award is retained; later eligible correctness updates `needs_review` (latest eligible event strictly after acquisition wins). `current_day` denotes the last eligible recorded day, not necessarily today's date. The as-of gap check uses the latest recorded offset for that item.

This is recognition, not the approved broader four-competency proficiency model. In particular the consecutive-day requirement and per-day quota differ from that model. Do not infer listening, production, sentence use or KP mastery from recognition acquisition.

## Separate Knowledge Points engine

`zipeek-pedagogy/src/knowledge/` exports `KnowledgeEngine`, `KnowledgeLedger`, manifest evidence validation and catalogue/entity scoring. Its `ScoringPolicy` defaults to seven days, ten base successes and debt eligibility after three chunks; eligibility must be 2–5 and no greater than required days. Debt is capped at five units and adds two successes per unit. Validation checks quota overflow. This is a separate state machine, not the recognition streak projection or a ZDF score. See the owning [KP policy](knowledge-points.md) for intended debt, relapse and Comeback rules. The existence of this engine and simulator does not establish live Practice integration.

## Recorded statistics boundary

`zipeek-web/src/statistics/dashboard/source.rs` implements `RecordedStatisticsSource` over `zipeek-services::learning::LearningHistoryRepository`, using typed `zipeek-db::learning::queries::LearningQuery` and application statistics records. Section loads capture a UTC reporting instant, query overview totals except on History, and use page offsets. Full pages probe for a next page. History detail requires exactly one event row and validates it through `HistoryEntry::decode_detail`; calendar queries clear the selected-day filter. This is not the historical demo-only source. See [dashboard architecture](../../architecture/modules/statistics-dashboard.md) for presentation policy.

`zipeek-application/src/statistics/evidence.rs` validates unique manifest identities, groups missing checkpoints into batches by item and observation count, and validates committed evidence against expected identity, fingerprint and count. The batch row threshold is not an absolute bound: a single oversized item is admitted to an empty batch. Analysis result checkpoints reject duplicate, missing, unexpected or revision-mismatched results. `analysis_from_manifest` requires a checkpoint for every entry. `schedule.rs` admits automatic requests only when enabled and manual requests also when disabled; overlapping requests coalesce, with generation/revision fencing. This is not proof of cancellation or persistence durability.

## Existing tests and remaining acceptance

Recognition tests cover duplicate replay/conflict, missed days, session reuse across days and policy changes, mistake allowance, interval, assistance, validated choice, retention and deterministic ordering. Knowledge tests cover dimensions, exact full-entity scoring, debt, relapse, Comeback, evidence authorization and atomic ledger batches. These are authored tests, not results from this checkpoint. Native/WASM builds, repository and worker integration, live statistics and calendar acceptance remain required. No policy conflict is resolved by this article.
