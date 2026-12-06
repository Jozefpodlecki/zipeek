# Dictionary Browse

Browse is the dictionary workspace for finding, hearing, inspecting and collecting vocabulary. Search accepts written Chinese, pinyin and English. HSK, grammar-class and semantic-category filters narrow the result set.

## Results and navigation

The current interface uses compact rows, with pinyin below Hanzi and differing traditional forms alongside simplified forms and audio and collection controls on the right. Pagination uses an exact matching-result count and five entries per page, with first, previous, next and last controls. Selecting an entry opens `/browse/<id>`. The application uses hash routing under the configured base path.

The reducer retains previous results during asynchronous searches and uses natural page scrolling. Filter suggestions use the current theme. Keyboard, focus, reduced-motion and restoration behavior remain browser acceptance requirements.

## Search and data quality

The database builds English full-text search documents and normalized written-form and pinyin keys. Canonical and alternative forms share the same entry ID. Results are derived from curated entries rather than raw CC-CEDICT rows. The corpus is incomplete; absence from results does not imply that a Chinese word is invalid. The normalized schema distinguishes idioms and proverbs from ordinary words; Browse provides word, idiom, proverb and expression-subtype filters. The complete active category taxonomy and POS catalogue are fetched from DuckDB; category labels include ancestry paths. Suggestions are ranked exact, prefix, substring, exclude selected filters, and are bounded at ten through FilterChoices. Multiple POS and category selections use OR within a group and AND across groups on the same sense. Category matching includes descendants. The database boundary owns one query service per opened dictionary instance. Its shared initialization future retains the existing FilterCatalogue across Browse mounts, coalesces pending requests and caches ready or failed results. Failure exposes an explicit retry; successful navigation does not repeat metadata queries or reconstruct the catalogue. A newly opened database receives a distinct session identity and query service, so obsolete responses cannot populate its cache. The form cancels stale presentation updates on unmount or service replacement.

See [database schema](schema/schema.md), [editorial workflow](editorial-workflow.md) and [Current state](../project-management/current.md).

Default browsing ranks numeric-leading and all-numeric headwords after Chinese headwords; explicit searches retain relevance. Expression subtypes are discovered from existing entries and use English presentation labels. The detail route reads normalized senses, glosses, examples, qualifiers, regions, classifiers and forms independently of the practice Word projection. Grammar links retain pattern identity, sense order, role and note, and navigate through the existing authored or expanded lesson route. Batched lexical relationship retrieval preserves type, incoming/outgoing direction, source and target sense IDs and sense order. Sense-specific references appear with their own meaning; entry-wide references appear once below the meanings. Related entries navigate by dictionary ID. Empty metadata sections are omitted.

## Discovery filters

Discover uses the shared lexical criteria and session catalogue; random selection applies database predicates before selecting an entry. Discovery history is session-local. The `/discover` route is the entry point.

## Entry presentation and stroke previews

The detail card contains its Back action and a responsive large headword. Simplified is the initial script; entries with a different traditional form expose a local script switch. There is currently no application-wide script preference. The switch changes the headword, pronunciation text, alternative forms and preview characters while preserving the entry's numeric pronunciation identity. Alternative-form and example Pinyin use the shared numeric-to-tone-mark display conversion.

The Hanzi domain owns read-only miniature previews for the first twelve Hanzi, skipping other characters. Previews load packaged geometry sequentially, reuse repeated-character results within the mounted preview, and indicate missing geometry without substituting strokes. Each available character can replay; Play all waits for loading and plays available characters in order once. Timers and pending presentation updates are disposed on unmount. A changed script remounts the preview; speed or reduced-motion changes stop playback. Reduced motion immediately reveals strokes. The same SVG median-mask renderer serves handwriting demonstration and previews; previews do not create handwriting sessions, attempts or history.

Stored examples appear together in one section, with at most three examples, audio and meaning numbers where relevant. The current nested example storage remains in use; a shared canonical sentence store and example backfill are still outstanding. No stored examples produces an explicit empty state. One More sentences action opens the existing Generate workspace using a stable `entry_id`; optional `sense_id` links validate ownership against stable sense identities. Invalid or missing entries produce an error and retry control. Long targets outside the existing generation limits are rejected without truncating the word. Lookup results cannot update an abandoned page. Navigation does not start generation. Existing text-based sentence links retain their current behavior.
