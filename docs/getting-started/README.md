# Getting started with Zipeek

Zipeek provides a searchable Chinese dictionary, vocabulary collections, grammar learning, writing activities and practice exercises. The current dictionary is under manual editorial refinement, so vocabulary coverage is incomplete.

## Using the application

- Open Browse to search simplified or traditional Chinese, pinyin or English. Filter by available HSK levels, parts of speech and categories. Select an entry to inspect its meanings.
- Save useful vocabulary in Word Sets. Select a set when preparing a Practice session.
- Open Practice to select the exercises and vocabulary you want to work on. Available exercises depend on the selected vocabulary and required services.
- Use Settings for appearance, speech and optional AI services. Your browser's speech voices and service configuration affect audio availability.

The packaged dictionary is read-only. Personal preferences and collections are stored separately. See [personal data](../dictionary-data/personal/personal-data-storage.md) for backup and storage guidance.

## Running locally

Follow the root repository README for prerequisites. A source archive does not contain every generated asset. Compile the curated lexical data and generate the database using [regeneration](../dictionary-data/schema/regeneration.md), then complete the web setup and start the application with `cargo make web-dev`.

For development see [architecture](../architecture/architecture.md), [testing](../testing-quality/acceptance/testing.md) and [Current state](../project-management/current.md).
