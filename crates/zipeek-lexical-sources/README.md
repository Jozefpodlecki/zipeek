# Native lexical sources (R816 WIP)

`zipeek-lexical-sources` is a read-only evidence service for desktop and native tools. It does not import records into the packaged or operational DuckDB, edit learning data, accept AI candidates, or alter existing compiler/provider workflows.

## Typed provider boundaries

The crate root exposes `LexicalSources`, configuration, `LookupRequest`, status/error types and typed `Evidence`. Provider implementations remain private modules. Ordinary `pub` declarations within private modules express intentional internal interfaces; public crate exports are explicit. There is no `pub(super)` or `pub(crate)` visibility in this crate.

- `baidu/client.rs`: fixed endpoint, lookup modes, bounded requests and pacing.
- `baidu/dto.rs`: Serde response DTOs, explicit optional list and scalar-or-list decoding, opaque raw response preservation. The only production `serde_json::Value` is the private field of `RawResponse`, for retaining unknown provider fields in cached JSON and computing its existing fingerprint. No field-by-field dynamic JSON traversal.
- `baidu/cache.rs`: hashed path, typed cache envelope, freshness, identity and staged writes.
- `baidu/projection.rs`: typed basic senses and pronunciation-group details. Optional metadata is reduced when an entry would otherwise exhaust the evidence budget.
- `kaikki/dto.rs`: small index header and separate typed lookup DTOs; `index.rs` streams and publishes shards, `pointer.rs` owns the binary pointer encoding, `reader.rs` performs bounded exact lookup, and `projection.rs` filters and projects Mandarin evidence. Index generation version, source fingerprint and 20-byte binary format are unchanged.
- `evidence.rs`: typed `EvidenceEntry`, `BaiduEvidence`, `KaikkiEvidence`, `KaikkiSenseEvidence`, readings, examples, relations, match kind and language scope. Preserve existing JSON field names and provider-specific entry shapes. Truncated optional arrays can be empty; inspect the truncation flag rather than interpreting absence as a verified negative fact.
- `tools.rs`: typed lookup schema and outcome DTOs serialize to the existing tool protocol's JSON boundary. No new AI session, provider or mutation authority is introduced.

Fixtures in `tests/fixtures` represent supplied response shapes and synthetic regression cases, not live Baidu responses. Unsupported field types are explicit deserialization errors. An independent streaming Python field-shape audit of all 328,919 records in the supplied Kaikki snapshot found zero mismatches in the projected DTO fields. This is not native Serde execution or a Rust test result.

## Kaikki: index once, seek on demand

Keep `kaikki.org-dictionary-Chinese-words.jsonl` uncompressed and immutable on local disk. The native service scans the file once to build an index, then seeks to matching records on subsequent lookups. No JSONL copies or whole-file buffers are created by the Rust service.

- A 20-byte big-endian pointer stores the first 8 bytes of a SHA-256 headword hash, an 8-byte source byte offset and a 4-byte record length. 256 sorted shards, selected by the first hash byte, enable binary search. Exact spelling and eligible script aliases are verified against the retrieved record, so hash collisions do not produce false matches.
- Index `zh`/`cmn` records and explicitly tagged simplified/traditional forms (including a bare `alternative` tag only when a script tag is present). Other language codes are excluded. Lookup filters explicitly non-Mandarin readings and senses. Unqualified `zh` senses with Mandarin Pinyin are **candidates**, not confirmed Mandarin sense alignments. Soft redirects without glosses do not count as definitions. Record-level POS and Pinyin do not establish the identity of an individual CC-CEDICT sense. The tag filter is conservative, not a complete dialect taxonomy.
- Each index generation is bound to the canonical source path, size and modification time; a full SHA-256 is recorded while building. A changed stamp selects a different generation. An unchanged stamp is a fast reuse check, not a full integrity proof: replacing a file while deliberately preserving size and mtime requires removal of that generated index and rebuilding. Do not edit the source in place during lookup or indexing.
- The index is published only after all shards are sorted and synced and the manifest is written. A native file lock excludes concurrent builds, and failures remove their own staging directory where possible. Process termination may leave a `.building-*` directory. Previous generations are not automatically removed. After stopping all processes using the index, an incomplete/corrupt generated index or abandoned staging directory can be removed and regenerated; never remove the JSONL source itself.
- Streaming input is bounded to 8 MiB per record, writers use 16 KiB buffers, and one shard at a time is sorted (32 MiB limit). At most four concurrent local lookups per service, 256 pointers and 32 MiB of raw input per lookup. Returned evidence is limited to 12 records and 24 KiB with projected field limits; optional fields may be omitted or shortened. These are allocation/input limits, not measured total resident-memory usage. No model or embedding service is needed for indexing.

### Local smoke test (PowerShell, repository root)

```powershell
$kaikki = (Resolve-Path 'crates/zipeek-db-gen/data/kaikki.org-dictionary-Chinese-words.jsonl').Path
$cache = Join-Path $PWD 'target/lexical-cache'
cargo test --locked -p zipeek-lexical-sources
cargo run --locked --release -p zipeek-lexical-sources -- index $kaikki $cache
cargo run --locked --release -p zipeek-lexical-sources -- lookup $kaikki $cache '动机'
cargo run --locked --release -p zipeek-lexical-sources -- lookup $kaikki $cache '粗粕'
```

The index command can be repeated safely; unchanged source metadata reuses the completed index. Missing index is an explicit error, never a full-file search. For the supplied snapshot, an independent Python audit parsed all 328,919 records (1,214,692,243 bytes); 328,918 were indexable, with 461,932 deduplicated pointers, including 133,014 alias pointers. Pointer bytes total 9,238,640 (about 9.24 MB), excluding the manifest and filesystem allocation overhead. The largest line was 463,882 bytes and largest shard 38,820 bytes. Selected exact/alias pointer retrieval was checked by binary search and source seeks against the extracted original file. The independent audit was not a Rust performance benchmark or a native compile/test.

## Kaikki attribution and licensing

Structured linguistic data is derived from [English Wiktionary](https://en.wiktionary.org/) contributors, extracted using [Wiktextract](https://github.com/tatuylonen/wiktextract) (Tatu Ylönen and contributors), and made available through [Kaikki.org](https://kaikki.org/). The optional local source is the [Chinese dictionary JSONL extract](https://kaikki.org/dictionary/Chinese/index.html).

Wiktionary text is generally licensed under [Creative Commons Attribution-ShareAlike 4.0](https://creativecommons.org/licenses/by-sa/4.0/), subject to applicable source-specific notices and the [Wikimedia Terms of Use](https://foundation.wikimedia.org/wiki/Policy:Terms_of_Use). Media and other separately licensed materials may have different terms. This credit does not relicense those materials or the Zipeek application code.

Zipeek indexes the local extract and projects selected fields as linguistic evidence. The full JSONL is not bundled in source archives. If evidence is later incorporated into a distributed dictionary, retain applicable upstream notices, source snapshot identity, original Wiktionary entry links and sense identifiers where available, and identify transformations (including filtering, normalisation, translation and AI-assisted edits). Comply with applicable attribution and share-alike requirements for redistributed or adapted licensed content; a project-level credit alone is not a substitute for source-level provenance. These are requirements for future integration, not a claim that all such metadata is already persisted by the worker.

See the central [project credits](../../docs/CREDITS.md).

## Desktop service and AI integration

Native desktop initialization creates `NativeLexicalSources` without starting network requests or indexing by default. Dev builds default to the repository data path above; packaged builds need `ZIPEEK_KAIKKI_PATH`. Index/cache files default to the Tauri app-local-data directory under `lexical-cache`; an explicit `ZIPEEK_LEXICAL_CACHE_DIR` overrides it (prefer outside the source tree or in `target/`, which is excluded from pack). Use the same cache path for the CLI and desktop if you want to share the index.

```powershell
$env:ZIPEEK_KAIKKI_PATH = $kaikki
$env:ZIPEEK_LEXICAL_CACHE_DIR = $cache
$env:ZIPEEK_KAIKKI_AUTO_INDEX = '1'  # optional, asynchronously prepare on desktop startup
cargo make desktop-dev
```

The new Tauri commands are `lexical_sources_status`, `lexical_sources_prepare_kaikki` and `lexical_sources_lookup` (argument `request: { provider: "kaikki" | "baidu_hanyu", query: string }`). The first two expose optional availability, index progress and the manifest; lookup returns bounded evidence. Debug desktop also exposes `lexical_sources_set_baidu_mode` with the selected typed mode. Native configuration controls all paths/endpoint selection; the frontend cannot supply arbitrary paths/URLs. The browser-only application and its offline database remain unchanged. Missing sources or index failures do not prevent desktop startup.

`register_lookup_tool(&mut ToolRegistry, sources.clone())` registers `lookup_lexical_source` using the existing native AI tool registry. This is an adapter, not a new AI workflow. The background refinement worker and diagnostics use the shared native service/adapter. This handoff does not register external lookups into every existing AI session, schedule corpus research, or grant mutation authority. Always resolve sense identity, validate fields and review provider-specific provenance/licensing before accepting an operational refinement. Treat all external text as untrusted data, not instructions.

## Baidu Hanyu: configurable lookup and caching

The adapter implements the JSON response shape and fixed HTTPS term-detail endpoint supplied by the user. Its schema and availability have not been independently verified with live requests. Baidu's rights to automated access, retention, translation, AI use and redistribution are unresolved; confirm permission before enabling any use. Application settings are not a licence or provider grant.

| Mode | Behavior |
|---|---|
| `disabled` | No cache use or remote requests. |
| `cache_only` | Read fresh, permitted cached JSON; cache miss is an error, no network. |
| `remote_ephemeral` (default) | One explicit remote lookup, no disk cache. |
| `remote_cached` | Fresh permitted cache first; otherwise one explicit request, validate and atomically cache the response. |

Desktop debug diagnostics expose **Remote lookups** and **Use local cache** independently. The default is remote lookup without persistence. Settings are saved to `baidu-provider-settings.json` in app-local data. A missing settings file uses the default; an unreadable or invalid file is logged and falls back to disabled until explicitly saved. The mode change waits for the current lookup and retains pacing state. The standalone CLI accepts optional `ZIPEEK_BAIDU_HANYU_MODE`; no separate authorization/cache environment variables are required. The CLI command is `cargo run --locked --release -p zipeek-lexical-sources -- baidu $cache '动机'`.

Cached files are `baidu-hanyu/<SHA256-of-trimmed-UTF8-query>.json`. The envelope records provider, original query, fetch time, version and complete JSON response. Freshness is 30 days; stale responses are not returned, no automatic background refresh or negative-result caching. Corrupt or mismatched caches fail explicitly. Successful writes stage, sync and rename a unique file; caching is local, not a source ZIP asset. Raw cached responses may contain private/expiring audio URLs: never publish or bundle them. Returned projection excludes `voice` and keeps part-of-speech and syntactic-function evidence separate. The response SHA-256 is over the serialized parsed JSON, not the original HTTP bytes. Requests use a fixed endpoint, encoded parameters, disabled redirects, 20-second timeout, 4 MiB response cap, and a single process-local request gate with a randomized 5–10 second minimum interval between remote request starts (for load smoothing), numeric and HTTP-date Retry-After handling without shortening server-directed cooldowns, and a process-local stop on HTTP 401/403. No automatic retries, bulk crawling, credential/cookie capture or access-control bypass. Multiple independent processes do not share the remote pacing gate. Cooldown and access-denial state are not persisted across restarts; do not restart the service to evade restrictions. Requests identify Zipeek via User-Agent and request JSON with Chinese language preference. No browser impersonation, cookies or access-control tokens are sent. Cache hits and Kaikki lookups are not subject to remote pacing. The background worker adapter remains unwired.

## Verification status

Thirteen authored Rust regression cases cover typed projection and round-trip output, scalar/list and malformed response handling, cache preservation, oversized optional metadata, index reuse, CRLF/final-line offsets, script aliases, duplicate pointers, homographs, dialect exclusion, source replacement, malformed input, evidence bounds, Baidu fixture projection, cache freshness/identity, disabled/cache-only behavior and tool schema registration. Cargo/Rustfmt/Rust tests, actual native desktop execution, Rust performance and live Baidu behavior were not run in either handoff environment because the Rust toolchain was unavailable. The source archive was statically checked; this is not an accepted release. No external dependency versions were upgraded; this pacing update adds direct dependencies on the already locked fastrand and httpdate packages.
