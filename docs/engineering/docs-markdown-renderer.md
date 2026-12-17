# Docs Markdown renderer

The `zipeek-docs` crate uses `pulldown-cmark` with manifest version requirement `0.13.0` with the `html` feature and no default CLI features. The existing Yew application calls it through Rust/WASM directly; there is no separate browser JS parser or WASM module.

## Syntax and security

CommonMark nested lists, fenced code, links and references, GFM tables, task lists, strikethrough and footnotes are supported. Rust emits deterministic unique heading IDs and exposes the same headings to the Docs TOC. Raw HTML becomes escaped text. Links are checked against a safe external-scheme and docs-root policy, including reference-style destinations. Invalid image targets render a placeholder.

All files in `docs/` remain published. `#/docs/` links and `/zipeek/` asset base behavior are preserved. Links to headings in another Markdown document use `#/docs/<tilde-separated-path>?heading=<heading-id>` so the hash router receives one valid route; the renderer replaces path slashes with `~`. The Docs page scrolls to the heading after rendering, including direct links and reloads. Same-document `#heading-id` anchors remain local to the article.

## Acceptance

```powershell
cargo test -p zipeek-docs
cargo check --target wasm32-unknown-unknown -p zipeek-web
cargo run -p zipeek-cli -- build docs
cargo make web-dev
```

In Chrome, verify nested Markdown, footnotes, checkboxes, tables, raw/source toggle, duplicate headings, CJK heading IDs, internal links, relative images and browser security under `/zipeek/`. These checks have not run here. Keep browser acceptance open until route/scroll behavior passes WASM and real-browser checks.

## Static publication

Trunk copies `../../docs` directly into the published `docs/` directory via the
`copy-dir` entry in `crates/zipeek-web/index.html`. No duplicate Markdown tree
is maintained in `static/docs`. `cargo make docs` generates two assets:

- `static/docs/index.json` is the lightweight catalogue of paths, titles and Markdown flags.
- `static/docs/search.json` is a compact inverted index of normalized words, with document paths stored once and weighted term postings referencing local numeric IDs.

The Docs explorer loads the catalogue immediately and the search index only after a nonempty query. Markdown is fetched separately when opening an article. The index uses the existing Markdown parser and prefers title, heading and path matches over body matches. Search matches case-insensitive Unicode word prefixes and requires every query term to match; it does not promise arbitrary infix or exact phrase matching in article bodies. Titles and paths retain substring matching. Search results are a flat ranked list, rather than a fully expanded navigation tree. The explorer reducer owns the query, expansion state, mobile navigation and retry requests; the catalogue and search loaders own network results. Opening an article restores its category and topic in the navigation tree. Clearing search returns to the tree without downloading the search index again. If the search asset cannot load, title matching remains available and the user can retry or clear the query to browse. The catalogue also has a retry state.

Regenerate both assets after editing documentation. `cargo make docs-validate` compares both generated assets with the source documents. `cargo make setup-all` and `cargo make web-dev` include Docs generation. CI and deployment generate both before building. GitHub Pages uses the same relative `docs/` assets under `/zipeek/`. No dictionary database is needed for documentation search.

## Document transport

`DocumentService` owns the resolved Docs asset base and HTTP transport for catalogue, search and Markdown requests. The `use_document_service()` hook resolves it from the browser document base URI; it does not require a separate provider. Resource hooks retain lazy search loading, retry state and stale-response protection. `DocumentError` distinguishes invalid paths, request failures, not-found responses, other HTTP statuses and decoding failures. Document responses are limited to 16 MiB and index responses to 64 MiB; retrieval uses browser caching. Components choose concise user-facing messages and log diagnostic details.

## Entry guides and topic navigation

The Docs landing page links directly to the learner guide and local development guide; the index, development command reference and crate responsibility register are separate quick links. Each major domain has a Markdown entry guide. The explorer classifies local development, command reference, crate ownership and pedagogy separately from general articles. The source catalogue discovers these documents without a duplicate publication tree. Root repository entry/handoff files are outside the published route.
