# Native lexical sources (R840 WIP)

`zipeek-lexical-sources` is a read-only evidence service for desktop and native tools. It does not import records into the packaged or operational DuckDB, edit learning data, accept AI candidates, or alter existing compiler/provider workflows.

## Typed provider boundaries

The crate root exposes `LexicalSources`, configuration, `LookupRequest`, status/error types and typed `Evidence`. Provider implementations remain private modules. Ordinary `pub` declarations within private modules express intentional internal interfaces; public crate exports are explicit. There is no `pub(super)` or `pub(crate)` visibility in this crate.

- `remote/client.rs`: fixed HTTPS endpoints, independently enabled lazy clients, bounded requests and provider-specific pacing.
- `remote/taiwan_mandarin.rs` and `remote/shufa.rs`: strict typed response DTOs and exact written-form projection.
- `remote/projection.rs`: bounded remote evidence; `remote/settings.rs`: staged settings writes.
- `kaikki/dto.rs`: small index header and separate typed lookup DTOs; `index.rs` streams and publishes shards, `pointer.rs` owns the binary pointer encoding, `reader.rs` performs bounded exact lookup, and `projection.rs` filters and projects Mandarin evidence. Index generation version, source fingerprint and 20-byte binary format are unchanged.
- `evidence.rs`: typed `EvidenceEntry`, `RemoteEvidence`, `KaikkiEvidence`, `KaikkiSenseEvidence`, readings, examples, relations, match kind and language scope. Preserve existing JSON field names and provider-specific entry shapes. Truncated optional arrays can be empty; inspect the truncation flag rather than interpreting absence as a verified negative fact.
- `tools.rs`: typed lookup schema and outcome DTOs serialize to the existing tool protocol's JSON boundary. No new AI session, provider or mutation authority is introduced.

Fixtures in `tests/fixtures` represent supplied response shapes and synthetic regression cases, not live requests from this application. Unsupported field types are explicit deserialization errors. An independent streaming Python field-shape audit of all 328,919 records in the supplied Kaikki snapshot found zero mismatches in the projected DTO fields. This is not native Serde execution or a Rust test result.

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

The new Tauri commands are `lexical_sources_status`, `lexical_sources_prepare_kaikki` and `lexical_sources_lookup` (argument `request: { provider: "kaikki" | "taiwan_mandarin" | "shufa", query: string }`). The first two expose optional availability, index progress and the manifest; lookup returns bounded evidence. Debug desktop also exposes `lexical_sources_set_remote_enabled` with a provider and enabled boolean. Native configuration controls all paths/endpoint selection; the frontend cannot supply arbitrary paths/URLs. The browser-only application and its offline database remain unchanged. Missing sources or index failures do not prevent desktop startup.

`register_lookup_tool(&mut ToolRegistry, sources.clone())` registers `lookup_lexical_source` using the existing native AI tool registry. This is an adapter, not a new AI workflow. The background refinement worker and diagnostics use the shared native service/adapter. This handoff does not register external lookups into every existing AI session, schedule corpus research, or grant mutation authority. Always resolve sense identity, validate fields and review provider-specific provenance/licensing before accepting an operational refinement. Treat all external text as untrusted data, not instructions.

## Remote lexical providers

Taiwan Mandarin ([API documentation](https://www.taiwanmandarin.com/api)) and Shufa ([developer documentation](https://shufa.study/developers)) replace Baidu Hanyu. Both default to disabled. Native settings persist independently in `taiwan-mandarin-provider-settings.json` and `shufa-provider-settings.json`; invalid settings fail closed. Changes are serialized with in-flight requests for that provider. Obsolete Baidu settings and cache files are ignored, not deleted. No remote-response disk cache is implemented.

Taiwan Mandarin searches traditional headwords, using `kind=char` for a single character and `kind=word` otherwise. Exact matches only; supply a known traditional form rather than assuming automatic script conversion. English definitions are AI-generated, and TOCFL identifiers are distinct from displayed level labels. Shufa matches simplified or explicitly associated traditional forms, preserving provider-specific sense keys, readings, POS and curriculum metadata. Its definitions are CC-CEDICT-derived, not independent corroboration of the baseline dictionary. Audio is excluded. Both projections preserve provider identity, retrieval timestamp and raw response SHA-256. Evidence is bounded and is not accepted dictionary content.

Both use fixed HTTPS endpoints, encoded parameters, no redirects, 20-second request timeout, 4 MiB response cap, strict HTTP 200/JSON validation, independent randomized 5–10 second pacing, numeric/HTTP-date Retry-After and process-local blocking on 401/403. No automatic retries, crawling, credentials or browser impersonation. Enable only after confirming applicable access and reuse permissions; public API access does not establish bulk refinement or redistribution rights. No background network probes.

Manual native CLI smoke commands (explicit opt-in for that process):

```powershell
cargo run --locked --release -p zipeek-lexical-sources -- taiwan-mandarin $cache '學習'
cargo run --locked --release -p zipeek-lexical-sources -- shufa $cache '学习'
```

## Verification status

Authored Rust fixtures use the supplied PowerShell responses and cover exact matching, script forms, provenance, malformed responses and transport/settings boundaries. Rust compilation, formatter, regression execution and live application requests remain outstanding in the limited-toolchain source session. Existing Kaikki index format is unchanged.
