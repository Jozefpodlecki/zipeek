# Adaptive material selection

This is the shared policy for Practice and future AI Tutor material selection. It describes approved behavior; the task queue and source handoff distinguish implemented behavior from remaining work.

## Ownership and evidence

Pedagogy owns portable priorities and evidence interpretation. Exercises owns suitability, distinctness and deterministic construction. Application owns session ordering, pending reinforcement and presentation fences. Services owns retrieval. Web renders the result.

Use typed learning-item and capability identities. Language, source, modality, representation and configuration remain eligibility constraints. A matching confusion implicates both endpoints ambiguously; it does not prove two independent failures. Recovered success with mistakes still merits reinforcement. Assistance and independent success remain distinct. Selection priorities never assert mastery.

Only committed assessments change assessment priority. Preparing a round does not expose it; skipping does not fail it. Timestamps alone are not presentation evidence. Deduplicate assessment events by identity and use session step order for current-session evidence. Cross-session assessment ranking may use existing recorded assessments; it must not infer exposure from them. This iteration adds no presentation-history persistence and performs no personal-data reset.

## Allocation and fairness

Initial multi-item allocation is 50% pending reinforcement, 25% unseen and 25% due material. Four items allocate 2/1/1 when categories are available. For other widths use largest remainders, rotating tied residual allocations by eligible-round order. Widths of at least two reserve one reinforcement and one alternative when both exist. Width one alternates reinforcement and alternatives when both exist. Reinforcement takes category precedence, followed by unseen, due and fallback; each identity occurs once. Missing categories return their slots to available categories.

After two consecutive reinforcement presentations, allow one eligible alternative round before reinforcing that target again, unless insufficient alternatives exist. Unresolved targets remain pending through cooldown and ineligible rounds. Within a category prefer the least recently selected identity, then deterministic full-width seed rank and stable identity. Clean independent reassessment resolves pending reinforcement; a repeated error renews it. These are tunable engineering defaults, not empirically validated learning thresholds.

## Retrieval and lifecycle

The approved candidate cache holds 128 eligible candidates per session/configuration. Refill batches contain 64 eligible candidates. Suitability and distinctness precede limits. Retrieve pending reinforcement targets explicitly and independently of the candidate-cache limit, while enforcing the identical source and exercise constraints. Never broaden an explicit selection to conceal a shortage. Cache keys include session, source, configuration, language and modality.

Select or revalidate against the latest committed evidence just before presentation. Lookahead may prefetch candidates and assets but must not freeze adaptive material. Fence asynchronous results by session, step, configuration and evidence snapshot; never replace already presented material. A fixed session retains its planned length. Endless sessions use bounded lookahead and history without a fictitious percentage. Current-format resume reconstructs committed assessment priorities; ephemeral presentation state cannot be recovered as if persisted. Replays need an explicit evidence snapshot or are fresh runs.

## Verification

Test deterministic selection with reordered inputs and all 64 seed bits, quota rounding, ambiguous recovered errors, duplicate evidence, missing categories, width-one fairness, cooldown, source exclusions and reinforcement outside the cache. Exercise presentation and resume require integration coverage. Measure actual query count, retrieved volume, memory and latency against the previous path; final-vector truncation alone establishes no retrieval bound. Until those gates pass, adaptive retrieval remains partial.
