# R816 WIP: Native tool-calling integration

Archive: `zipeek-R816-WIP-native-tool-integration-20261207-102113.zip`. Baseline: the current checkout including the user's staged Living Panorama, Difficulty Framework and earlier application work. This is a tool-transport implementation checkpoint, not full AI/pedagogy/refinement acceptance.

## Changes

- Added transport-neutral tool definitions, selection, assistant calls, correlated results and backend capability status to AI Core, retaining its zero-dependency manifest. Core checks message sequences, identities and bounds.
- Connected the pinned mistralrs native tool APIs to the local adapter. The server validates the shared wire contracts and returns actual SDK-parsed calls as JSON or UTF-8-safe SSE fragments with `tool_calls` completion. Tool-only assistant messages are valid. Unknown/prohibited/malformed calls, duplicate or reused IDs, missing required calls and incomplete/late events fail explicitly. Application handlers remain in `zipeek-ai-tools`; the inference server does not execute tools or enable SDK autonomous rounds.
- `/v1/models` reports backend tool status. Unsupported backends reject tool requests/history before generation. Local SDK support remains advertised as `unverified` at runtime because the adapter cannot infer arbitrary GGUF/template support; the tested configuration below passed. Tool use and constrained final output require separate turns; correlated evidence history can precede a constrained final request without tool definitions. Binary realtime rejects unexpected tool events.
- Gated the native executable lifecycle test to its required inference feature, preventing no-inference tests from accidentally using a stale executable. Resolved focused lint findings in the affected AI Core/realtime code without suppressions.
- Preserved existing user work, canonical dictionary data, private learning data and dependency pins. No manifests or lockfile changes in this increment. No runtime dictionary/personal handlers or personalised exercise flows have been enabled.

## Verification

- Five AI Core tests, 64 no-inference Server unit tests and seven HTTP exercise contract tests pass. New tests cover JSON/SSE calls, correlated history, malformed/duplicate/unknown/prohibited calls, required choice, orphan input, separate constrained-output policy and exact reassembly of an 18 KB Mandarin argument across SSE events.
- Client: 13 unit plus 10 HTTP tests pass; Protocol: 81 unit plus three analysis tests pass; Tools: two schema plus four HTTP/session tests pass. Provider/model tests remain ignored in this deterministic run.
- Strict Clippy for AI Core, Server, Client and Tools passes with `--no-default-features --all-targets --no-deps -- -D warnings`. Standalone AI Core/Tools `wasm32-unknown-unknown` check passes.
- `cargo fmt --all` runs successfully; focused AI Core/Server Rustfmt check passes. Sixteen unrelated files with existing formatting differences were preserved, so whole-workspace formatting acceptance is not claimed.
- Docs generation and source asset validation pass for 208 maintained documents. No frontend code changed; browser tests were not rerun.
- Full native server `cargo check`, `cargo check --tests`, 70 native Server unit tests and strict native AI Core/Server Clippy (`--all-targets --no-deps -- -D warnings`) pass against the pinned CUDA SDK. This includes the SDK tool-selection/history mapper test. Initial sandboxed compilation failed because the SDK build script needed Cargo-cache write access; the authorized elevated retry passed.
- Real model acceptance: `cargo test -p zipeek-ai-server --lib --offline native_tools_round_trip_with_real_gguf -- --ignored --nocapture` passes (one test, 26.01 seconds). It loads the configured local GGUF, requests a native function call, checks its parsed JSON arguments and ID, returns a correlated synthetic test marker and verifies that the final answer uses it. This is a backend tool/result test; HTTP JSON/SSE and application executor checks remain deterministic fixtures, not a complete live personalised-exercise acceptance.
- Tested model: `Qwen3.5-9B-Uncensored-HauhauCS-Aggressive-Q4_K_M.gguf`, 5,627,044,224 bytes, SHA-256 `2ca636d9e81d3d23ca9b60c234fe185d30ec082eeba69ce770fdb0c76559a4f5`. Configuration: 32 GPU layers, 4,096 context tokens, NVIDIA RTX 5080 Laptop GPU. No model download or modification; weights are excluded from this source ZIP.
- Native linking retains warning LNK4098 (`LIBCMT` conflicts with other CRT libraries). The native executable tests and real-model test run successfully; the warning has not been suppressed or resolved. Whole-workspace/browser and broader provider acceptance are not claimed.

## Remaining work

Application-owned dictionary, grammar, difficulty and compiler-source lookup handlers, consent-gated personal evidence, tool-aware exercise generation, editorial refinement/acceptance and broader live-provider acceptance remain outstanding. Earlier unrelated UI, methodology and dataset checks retain their separately documented status.

## Included earlier checkpoint notes

# R816 WIP: Living Panorama and Zipeek Difficulty Framework

Archive: `zipeek-R816-WIP-panorama-difficulty-framework-20261207-010007.zip`. Baseline: `zipeek-source-0.1.0-20261207-003326.zip` (Codex's tool-calling and shared example checkpoint). This is a methodology/design implementation increment, not a compiler-verified or accepted release.

## This handoff

- Documented approved Living Panorama/Knowledge Profile concept in `docs/product-ux/foundation/living-panorama.md`; all six existing presets, 20 independent discoveries per theme, a 120-detail JSON design inventory, non-spatial random unlocks, persistent theme-independent discovery count, accessible hover/tap/keyboard and radar/category profile. Linked owning product, appearance, header and KP docs. Actual SVG production assets, component, durable KP projections and unlock persistence are not implemented. Exact thresholds and reward retention/reset policy remain open; design preview numbers are not actual scores.
- Added `data/difficulty/` to the compiler with six authoritative v1 JSON definitions: framework, scale, Hanzi, vocabulary, grammar and calibration. Ten levels, 19 metrics, 190 rubric anchors, four clearly illustrative profiles. Weights are provisional; 100% known weight required for overall score; unknown is not easy. Frequency and stroke bands have explicit criteria; no corpus data or accepted assessment was fabricated.
- Added typed Rust methodology validation, integer weighted scoring/half-up levels and pure objective frequency/stroke helpers in `zipeek-data-protocol/src/difficulty.rs`; `zipeek-data-compiler difficulty-validate [DIRECTORY]` loads and validates the six files. Three authored Rust unit tests cover canonical validation, partial/malformed scores, rounding, invalid definitions and objective boundaries. No ordinary dictionary compile/export or binary/schema behavior changed. Protobuf and DuckDB projection, actual entity-level assessment storage, reviewed corpus profiles, tool registrations and cold-start integration remain pending, documented in `docs/learning-practice/pedagogy/difficulty-framework.md`.
- Preserved Codex's AI executor, shared example schema and all existing app features. No dependency changes or canonical numbered JSONL edits. No personal-data writes, source licensing changes or generated database changes.

## Verification this handoff

- Python static checks passed: six valid JSON methodology documents, 10 scale anchors, 19 distinct metrics across three entities, 190 rubric anchors, weights total 100 per entity, four calibration profiles with valid metric keys/ranges/coverage, six valid appearance keys × 20 unique detail IDs, changed-doc relative link targets, unchanged baseline corpus JSONL, Cargo.toml, Cargo.lock and Protobuf bytes.
- `cargo run -p zipeek-data-compiler -- difficulty-validate`, `cargo test -p zipeek-data-compiler`, `cargo test -p zipeek-data-protocol`, `cargo make docs`, `cargo make docs-validate`: each attempted, failed at command lookup (`cargo: command not found`). Rustfmt, native/WASM, E2E and real-model tests not executed here. Generated Docs index not rebuilt. Do not treat these tests as passing.
- Source ZIP CRC, root layout, file inventory and UTF-8 non-ASCII filenames checked after packaging. Native unpack parser inspected; native CLI cannot be executed here.

## Next steps

Connect typed assessments/provenance and deterministic source extraction to canonical serialization and DB generation; then rubric/difficulty and personal evidence lookup tools, tool-aware generation/cold-start, and reviewed refinement pilot. Native mistralrs tool support remains outstanding from Codex. Implement the six SVG assets and actual Knowledge Profile only with authoritative live KP and approved reward policy; keep current header and catalogue access until ready. Existing E2E and historical acceptance limitations remain in project state.

## Previous checkpoint verification (Codex; not rerun here)

# R816 WIP: AI tools crate and shared dictionary examples

Archive: `zipeek-R816-WIP-ai-tools-examples-20261207-002617.zip`. Baseline: the current working checkout, including the user's Complete the Chat, Conversation Practice, Speech, Icon Pairs and previous Browse work. This is a partial implementation of the expanded AI/pedagogy/refinement request, not full acceptance.

- Introduced `zipeek-ai-tools` as a workspace/default member. It owns registered async handlers, supported JSON Schema argument validation, bounded multi-step execution, correlated results, duplicate/repeated-call prevention, cancellation/deadlines and caller-owned final response validation. Dependency direction is tools → client → protocol. It contains no dictionary, personal-data, filesystem, shell or privileged model handlers. Web/compiler data tools are not yet connected.
- Protocol owns typed OpenAI-compatible tool definitions, auto/none/required/specific selection, calls, nullable assistant messages, result correlation and bounded sequence checks. Client owns JSON/SSE transport and fragmented function-name/argument assembly by call index/ID. Ordinary text APIs reject unexpected tool responses. Native and WASM share the transport; deadlines are supplied by the caller's runtime, with no production Tokio dependency in tools.
- The local server recognizes tool requests but explicitly returns HTTP 501 unsupported capability until AI core/mistralrs integration is connected. The exact pinned SDK source exposes native tool APIs; no model/template support or real inference acceptance is claimed. No prose/JSON extraction emulates tool calling.
- Shared canonical example storage is implemented across protocol version 2, strict JSONL sentence/association sidecars, Protobuf and physical dictionary schema version 3. Stable sentence IDs and retirement/high-water checks, many-to-many links, optional sense ownership, null-safe association uniqueness, source/model provenance separation and review status are validated. Reviewed sentences require both scripts, numeric reading and translation. Pending examples do not appear in Browse. Joins deduplicate by identity and display at most three without a storage quota.
- Corpus remains unchanged: 2,854 entries, 3,808 senses, zero canonical sentences/associations, 108 pending entries. Only required schema/high-water metadata changed; numbered JSONL bytes were preserved. Example fixtures are explicitly synthetic and were not accepted as editorial work. Source snapshot identities, existing licensing restrictions and source coverage remain intact.
- User approved disabling unused OS/thread RNG defaults in Core's existing Rand dependency. Pinned version and seeded ChaCha behavior are retained. No dependency version upgrades; Cargo.lock adds the internal tools package. Client's existing Protocol dependency moved from development-only to runtime for shared wire contracts.
- Corrected one Complete the Chat fixture JSON-macro expression, two stale Matching test expectations that still included forbidden generated Pinyin, and one pre-existing client test lint. Exercise contracts and scoring were not changed.

Verification actually run:

- `cargo test -p zipeek-ai-tools --offline`: six integration tests passed, including real loopback HTTP tool requests/results and final SSE, schema/limit rejection, repeated-call prevention, oversized results, cancellation and deadlines.
- Client: 13 library tests and 10 HTTP integration tests passed; its live-model test remained ignored. Protocol: 81 library tests and 3 analysis-contract tests passed. Data Protocol: 17 passed. Data Compiler: 13 passed. The combined native test invocation passed.
- `cargo test -p zipeek-ai-server --no-default-features --offline --lib`: 60 passed, including explicit unsupported tool capability and ordinary HTTP/SSE/realtime regressions. No GPU/model was loaded.
- `cargo test -p zipeek-core --offline --lib`: 52 passed, including seeded/golden round behavior after the approved feature change.
- Generator: all 34 library tests passed, including sentence sharing, FK/key rejection, exact Browse projection, artifact copying and read-only reopening. `cargo make db-full` regenerated, validated, compressed and installed the schema-3 dictionary; `cargo make db-browse-check` passed. Generated bundles and their backups remain local and are excluded from this source ZIP.
- Focused root and `/zipeek/` Chrome scenarios passed for Browse Back/search context, stroke replay, reduced motion, script switching, mobile light/dark, stable-ID sentence navigation, and synthetic stored examples (0/1/3) with traditional text/audio and zero inference requests. An initial permission-review attempt did not execute due to a usage-limit review failure; a later authorized run reached Chrome and passed. These are fixture/UI checks, not canonical linguistic review.
- Standalone `zipeek-ai-tools` WASM check passed. Combined tools/web WASM check passed (211 existing web warnings).
- Strict tools/client Clippy with all targets and `--no-deps -- -D warnings` passed. `cargo fmt --all` ran; unrelated baseline formatting differences were restored to preserve user work, and explicit changed-file Rustfmt checks passed. Whole-workspace strict lint/format acceptance remains open.
- Docs generation/validation passed for 205 documents; `git diff --check` passed. Prior handwriting matcher failures and broader grammar-route acceptance remain unresolved; they were not represented as passing here.

Remaining: AI-core/native mistralrs tool transport and capability reporting; actual GGUF/external-provider acceptance; task-specific runtime vocabulary/grammar/teaching/example tools; consent-gated personal evidence and attributable assessment integration; tool-aware Complete the Chat and other exercises; source indexes, resumable refinement/proposals/acceptance and a reviewed pilot; canonical example generation/backfill. Provider-enforced structured final requests and transient retry policy are also unfinished. No private learner records or credentials were sent to a model, and no AI-authored proficiency writes were enabled.

Prior user-provided Complete the Chat checkpoint notes are preserved below as source context.

---

# R816 WIP: Complete the Chat and E2E coverage

Archive: `zipeek-R816-WIP-complete-the-chat-e2e-20261206-234907.zip`. Baseline: `zipeek-source-0.1.0-20261206-233513.zip`.

Separate EX-11 exercise, two or three AI-generated choices, vocabulary and grammar inputs, contextual feedback, existing session scoring and speech integration. Conversation Practice remains separate. Deterministic narrative HTTP fixture and browser scenarios cover both counts, correct/incorrect review, reply order after reload, audio-control presence and continuation at root and Pages base paths.

Attempted `cargo test --release -p zipeek-e2e --test narrative_practice -- --test-threads=1 --nocapture`: blocked before compilation (`cargo: command not found`). Rustfmt, native/WASM compilation, live-model acceptance and Docs regeneration remain outstanding. No dependency pins, canonical dictionary or Icon Pairs changes.

---

# R816 WIP: Icon Pairs mapping pass 32

Baseline: zipeek-R816-WIP-icon-mapping-pass-31-20261206-232016.zip

Pass 32 activates 30 previously empty icons, adds 9 distinct spellings and 30 associations (11 direct, 19 conceptual). 18 candidates deferred; 741 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 31

Baseline: zipeek-R816-WIP-icon-mapping-pass-30-20261206-224842.zip

Pass 31 activates 30 previously empty icons, adds 5 distinct spellings and 30 associations (18 direct, 12 conceptual). 16 candidates deferred; 452 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Timestamped WIP checkpoint; static checks only. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 30

Baseline: zipeek-R816-WIP-icon-mapping-pass-29.zip

Pass 30 activates 28 previously empty icons, adds 10 distinct spellings and 28 associations (6 direct, 22 conceptual). 12 candidates deferred; 1057 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 29

Baseline: zipeek-R816-WIP-icon-mapping-pass-28.zip

Pass 29 activates 32 previously empty icons, adds 10 distinct spellings and 32 associations (3 direct, 29 conceptual). 10 candidates deferred; 808 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 28

Baseline: zipeek-R816-WIP-icon-mapping-pass-27.zip

Pass 28 activates 5 previously empty icons, adds 2 distinct spellings and 5 associations (1 direct, 4 conceptual). 37 candidates deferred; 165 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 27

Baseline: zipeek-R816-WIP-icon-mapping-pass-26.zip

Pass 27 activates 28 previously empty icons, adds 7 distinct spellings and 28 associations (6 direct, 22 conceptual). 22 candidates deferred; 440 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 26

Baseline: zipeek-R816-WIP-icon-mapping-pass-25.zip

Pass 26 activates 28 previously empty icons, adds 12 distinct spellings and 28 associations (3 direct, 25 conceptual). 16 candidates deferred; 242 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 25

Baseline: zipeek-R816-WIP-icon-mapping-pass-24.zip

Pass 25 activates 18 previously empty icons, adds 3 distinct spellings and 18 associations (6 direct, 12 conceptual). 38 candidates deferred; 396 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 24

Baseline: zipeek-R816-WIP-icon-mapping-pass-23.zip

Pass 24 activates 16 previously empty icons, adds 8 distinct spellings and 16 associations (5 direct, 11 conceptual). 34 candidates deferred; 62 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 23

Baseline: zipeek-R816-WIP-icon-mapping-pass-22.zip

Pass 23 activates 26 previously empty icons, adds 8 distinct spellings and 26 associations (10 direct, 16 conceptual). 24 candidates deferred; 140 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 22

Baseline: zipeek-R816-WIP-icon-mapping-pass-21.zip

Pass 22 activates 26 previously empty icons, adds 5 distinct spellings and 26 associations (13 direct, 13 conceptual). 24 candidates deferred; 259 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 21

Baseline: zipeek-R816-WIP-icon-mapping-pass-20.zip

Pass 21 activates 20 previously empty icons, adds 3 distinct spellings and 20 associations (2 direct, 18 conceptual). 41 candidates deferred; 110 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 20

Baseline: zipeek-R816-WIP-icon-mapping-pass-19.zip

Pass 20 activates 28 previously empty icons, adds 2 distinct spellings and 28 associations (20 direct, 8 conceptual). 21 candidates deferred; 222 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 19

Baseline: zipeek-R816-WIP-icon-mapping-pass-18.zip

Pass 19 activates 26 previously empty icons, adds 0 distinct spellings and 26 associations (22 direct, 4 conceptual). 24 candidates deferred; 275 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 18

Baseline: zipeek-R816-WIP-icon-mapping-pass-17.zip

Pass 18 activates 28 previously empty icons, adds 2 distinct spellings and 28 associations (17 direct, 11 conceptual). 22 candidates deferred; 172 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 17

Baseline: zipeek-R816-WIP-icon-mapping-pass-16.zip

Pass 17 activates 18 previously empty icons, adds 1 distinct spellings and 18 associations (11 direct, 7 conceptual). 25 candidates deferred; 113 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 16

Baseline: zipeek-R816-WIP-icon-mapping-pass-15.zip

Pass 16 activates 29 previously empty icons, adds 4 distinct spellings and 29 associations (13 direct, 16 conceptual). 25 candidates deferred; 172 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 15

Baseline: zipeek-R816-WIP-icon-mapping-pass-14.zip

Pass 15 activates 23 previously empty icons, adds 4 distinct spellings and 23 associations (13 direct, 10 conceptual). 34 candidates deferred; 68 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 14

Baseline: zipeek-R816-WIP-icon-mapping-pass-13.zip

Pass 14 activates 34 previously empty icons, adds 5 distinct spellings and 34 associations (19 direct, 15 conceptual). 23 candidates deferred; 199 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 13

Baseline: zipeek-R816-WIP-icon-mapping-pass-12.zip

Pass 13 activates 20 previously empty icons, adds 7 distinct spellings and 20 associations (7 direct, 13 conceptual). 25 candidates deferred; 89 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 12

Baseline: zipeek-R816-WIP-icon-mapping-pass-11.zip

Pass 12 activates 24 previously empty icons, adds 1 distinct spellings and 24 associations (16 direct, 8 conceptual). 35 candidates deferred; 196 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 11

Baseline: zipeek-R816-WIP-icon-mapping-pass-10.zip

Pass 11 activates 38 previously empty icons, adds 2 distinct spellings and 38 associations (27 direct, 11 conceptual). 18 candidates deferred; 169 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 10

Baseline: zipeek-R816-WIP-icon-mapping-pass-09.zip

Pass 10 activates 39 previously empty icons, adds 11 distinct spellings and 39 associations (17 direct, 22 conceptual). 34 candidates deferred; 241 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 09

Baseline: zipeek-R816-WIP-icon-mapping-pass-08.zip

Pass 09 activates 36 previously empty icons, adds 10 distinct spellings and 36 associations (11 direct, 25 conceptual). 44 candidates deferred; 163 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 08

Baseline: zipeek-R816-WIP-icon-mapping-pass-07-20261206-200033.zip

Pass 08 activates 40 previously empty icons, adds 6 distinct spellings and 40 associations (22 direct, 18 conceptual). 71 candidates deferred; 144 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 06

Baseline: zipeek-R816-WIP-icon-mapping-pass-06.zip

Pass 07 activates 91 previously empty icons, adds 1 distinct spellings and 91 associations (86 direct, 5 conceptual). 59 candidates deferred; 342 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 06

Baseline: zipeek-R816-WIP-icon-mapping-pass-05-20261206-193932.zip

Pass 06 activates 158 previously empty icons, adds 17 distinct spellings and 158 associations (133 direct, 25 conceptual). 21 candidates deferred; 404 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 05

Archive: `zipeek-R816-WIP-icon-mapping-pass-05-20261206-193932.zip`. Baseline: user-supplied `zipeek-source-0.1.0-20261206-193201.zip`, including Codex Browse detail work.

- General pass 05 adds 70 distinct dictionary-attested spellings (46 direct, 24 conceptual), activates 3 previously empty icons and extends 67 existing representatives. 29 specific deferred decisions and 5 confusion groups are recorded. Actual vendor contact sheets reviewed; 240 full, direct-only and pass-only analogue boards passed. No runtime eligibility or compiler verification.
- Registry remains 8,970; mapped 1,217, empty 7,753, spellings 2,373, associations 2,389. Prior icon keys, constants, associations and order retained; newly active entries moved to owning domains.
- Static checks: exact original keys/constants and prior per-icon word sequences retained; all new words and numeric readings attested in CC-CEDICT; unique spelling per new word and unique icon/word pairs; Python selection analogue passed 240 boards. Added Rust assertions for new associations and symmetric confusion pairs. Not native Rust execution.
- Not run: Rustfmt, native/WASM builds, Clippy, Rust tests, browser tests, Docs generation/validation, runtime dictionary/HSK and WASM size checks (toolchain unavailable). Local checks: `cargo fmt --all -- --check`, `cargo test -p zipeek-games`, `cargo check -p zipeek-web --target wasm32-unknown-unknown`, `cargo make docs`, `cargo make docs-validate`.
- Codex Browse, AI and compiler source, canonical data, dependency pins and personal data unchanged. Prior Codex verification below is reported historical evidence, not repeated in this environment.

---

# R816 WIP: Browse dictionary detail

Archive: `zipeek-R816-WIP-browse-detail-20261206-191525.zip`. Baseline: the user's working checkout with staged R816 Speech providers, Icon Pairs Pass 04 and Simulator work. This is the first functional increment of `zipeek-codex-dictionary-ai-refinement-prompt.md`, not completion or acceptance of the full prompt.

- Browse has large responsive headwords, Back inside the entry card, a local simplified/traditional switch, numeric pronunciation identity, and consistent tone-mark display for alternate forms and stored examples. No global script preference existed in the inspected settings.
- Read-only miniature stroke previews use packaged validated geometry, bounded sequential acquisition (first twelve Hanzi), repeated-character lookup reuse, individual replay and sequential Play all. Shared SVG masks and timing are extracted from handwriting replay. Unmount, script changes and motion/speed changes cancel visual playback; previews do not create practice sessions or attempts.
- One Example sentences section displays at most three existing stored examples with audio and meaning context, including an honest empty state. One More sentences action navigates to the existing Generate workspace by stable dictionary entry ID. Optional stable sense IDs validate ownership; invalid/missing IDs, unsupported long targets and stale responses are handled. Navigation makes no inference request. Existing text query links continue to work.
- The existing numeric Pinyin display conversion and its regression moved from the generator into Core. No dependencies, pins, SQL schema, generated database, canonical data or personal learning data changed. Speech and Icon Pairs worktree files still match the user's staged baseline.

Passed checks:

- `cargo check -p zipeek-web --target wasm32-unknown-unknown --offline`; E2E Trunk builds for both base paths also passed (211 existing web warnings).
- `cargo check -p zipeek-db-gen --offline`.
- `cargo test -p zipeek-core --offline --lib pinyin`: six passed.
- `cargo test -p zipeek-e2e --offline --test browse_interactions --no-run`.
- `ZIPEEK_E2E_OFFLINE=1 cargo test -p zipeek-e2e --offline --test browse_interactions browse_detail_ -- --nocapture --test-threads=1`: both root and Pages cases passed in Chrome outside the sandbox. Verified search-context restoration through Back, actual sourced stroke replay, reduced-motion cancellation, traditional switching, mobile light/dark width, stable-ID prefill, invalid entry/sense handling and zero inference requests on navigation. Screenshots and recordings remain in local `target/e2e`, excluded from this source archive.
- Compiler `validate`, `audit` and `compile target/browse-dictionary-wip.pb --wip`, with source verification. Corpus remains 2,854 entries, 3,808 senses and zero examples, with 108 entries pending. No editorial records accepted or changed. Source 1's first unaccounted ordinal remains 2941. Existing unverified idiom/historical-source rights remain publication blockers.
- `cargo make docs` and `cargo make docs-validate`: 204 documents. `git diff --check` passed.
- `cargo fmt --all` ran successfully. Pre-existing formatting differences in 23 unrelated files were restored byte-for-byte to preserve user work; all changed Rust files pass a focused Rustfmt check. The whole-repository formatting gate remains open.

Failures and limits:

- Initial sandboxed Chrome setup crashed before assertions; the subsequent outside-sandbox runs reached the app. Early test-selector ambiguities were corrected and the focused final flows passed.
- Broader `browse_metadata_pages`: the new Browse flow and both catalogue cases passed; grammar navigation to `/courses/grammar/topic/30` failed with the application startup error. The grammar runtime was not modified; the existing grammar selector now targets the unique fourth-sense link. This broader suite does not pass.
- `cargo test -p zipeek-hanzi-writing --offline`: 42 passed, two failed in unchanged matching code (`extra_hook_in_candidate_is_rejected`, `short_hook_is_not_lost_between_uniform_samples`). No matching thresholds were altered.
- Strict WASM Clippy fails in existing Exercises/Pedagogy code, including unnecessary-map-or and checked-division lints. No global warning suppression was added.
- The shared canonical sentence protocol/store, traditional example texts, generated example backfill, genuine AI tool transport/loop, indexed source tools, compiler refinement/acceptance operations and live/mocked pilot remain unimplemented. The current example section still reads the original nested example table. No real-model or linguistic acceptance is claimed. Comprehensive release acceptance and the original full prompt remain open.

The prior user-provided Speech checkpoint notes are preserved below for source context.

---

# R816 WIP: Speech provider selection

Archive: `zipeek-R816-WIP-speech-providers-20261206-183324.zip`. Baseline: `zipeek-R816-WIP-icon-mapping-pass-04-20261206-182218.zip`.

- Speech Settings uses responsive icon cards with a single descriptive label: Browser synthesis, Local speech engine, Recorded Mandarin audio, Browser speech recognition and Local transcription engine. Existing browser/local preferences retain their serialized values; recorded is a new pronunciation preference only.
- Pronunciation fallback priorities: Browser → Recorded → Local; Local → Recorded → Browser; Recorded → Local → Browser. Sources are filtered for language and availability; existing cancellation and pre-start-only fallback lifecycle retained. Playback sample reports the actual successful source with ticket-scoped lookup, and includes an authored numeric reading for recorded syllables.
- Explicit Check assets validates the existing audio index and full shared archive length and reports lookup counts, size, revision or failure. Opening Settings/selecting Recorded does not fetch the archive. A requested check may continue loading into the shared cache after leaving the panel; obsolete UI updates are suppressed. The existing `cargo make audio-install` pipeline and generated assets remain unchanged and recordings are not distributed here. Individual MP3 decode and upstream licensing acceptance remain outstanding.
- Specialized local Matching audio, recording-reference and transcription requirements retained. STT remains independent. No new dependencies, schema changes, migrations or personal-data changes. All Icon Pairs Pass 04 catalogue and review files preserved (8,970 registered icons, 1,214 mapped, 2,303 spellings).
- Regression cases authored for explicit fallback orders, recorded preference serialization/reload, missing assets, icon presence and actual browser fallback source. Static checks verified labels, fallback order declarations, vendor icon constants, unchanged manifests/lockfile and game files, source archive inventory and UTF-8 filename encoding. These checks do not substitute for Rust or browser execution.
- Not run: Rustfmt, Clippy, native tests, WASM compilation, browser E2E, Docs generation/validation, real recorded-audio installation/playback and actual visual rendering. Toolchain unavailable. This is a WIP source checkpoint, not an accepted release. Local checks: `cargo fmt --all`, `cargo test -p zipeek-e2e --test speech_provider_selection`, `cargo check -p zipeek-web --target wasm32-unknown-unknown`, `cargo clippy -p zipeek-web --target wasm32-unknown-unknown -- -D warnings`, relevant speech Settings browser E2E and `cargo make docs-validate`.
