# Browser dictionary acceptance

Generate and install the current curated dictionary using [regeneration](../../dictionary-data/schema/regeneration.md). Use the installed artifact manifest for expected counts and hashes; do not hard-code counts from older databases.

The browser adapter opens a read-only dictionary. Verify startup, worker and artifact loading, typed query errors and retry behavior. Browse must find simplified/traditional forms, alternative spellings, numeric and tone-marked pinyin and English glosses; check FTS, nested categories, exact pagination and entry details. A small curated dataset may yield legitimately empty practice pools.

Run focused Rust and browser checks, including `browse_interactions`, `stroke_database` and `practice_profile_vocabulary`, then the appropriate root and `/zipeek/` suites. See [E2E architecture](e2e-architecture.md). Native artifact verification is not browser acceptance.
