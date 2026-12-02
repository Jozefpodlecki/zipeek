# Dictionary Browse

Browse is the dictionary workspace for finding, hearing, inspecting and collecting vocabulary. Search accepts written Chinese, pinyin and English. HSK, grammar-class and semantic-category filters narrow the result set.

## Results and navigation

The current interface uses compact rows, with pinyin below Hanzi and audio and collection controls on the right. Pagination uses an exact matching-result count and ten entries per page, with first, previous, next and last controls. Selecting an entry opens `/browse/<id>`. The application uses hash routing under the configured base path.

The reducer retains previous results during asynchronous searches and uses a fixed results viewport. Filter suggestions use the current theme. Keyboard, focus, reduced-motion and restoration behavior remain browser acceptance requirements.

## Search and data quality

The database builds English full-text search documents and normalized written-form and pinyin keys. Canonical and alternative forms share the same entry ID. Results are derived from curated entries rather than raw CC-CEDICT rows. The corpus is incomplete; absence from results does not imply that a Chinese word is invalid. The normalized schema distinguishes idioms and proverbs from ordinary words; not every classification is exposed as a Browse filter.

See [database schema](schema/schema.md), [editorial workflow](editorial-workflow.md) and [Current state](../project-management/current.md).
