# Getting started with Zipeek

Zipeek provides a searchable Chinese dictionary, vocabulary collections, grammar learning, writing activities and practice exercises. The current dictionary is under manual editorial refinement, so vocabulary coverage is incomplete.

## Using the application

On the official hosted app (`https://jozefpodlecki.dev/zipeek/`), the landing page offers **Download Zipeek**, which opens the project's GitHub Releases page. Select the appropriate published release and installer for your computer. Local and desktop installations omit this action. This source checkpoint has not yet been verified in a running browser.

- Open Browse to search simplified or traditional Chinese, pinyin or English. Filter by available HSK levels, parts of speech and categories. Select an entry to inspect its meanings.
- Save useful vocabulary in Word Sets. Select a set when preparing a Practice session.
- Open Practice to select the exercises and vocabulary you want to work on. Available exercises depend on the selected vocabulary and required services.
- Use Settings for appearance, speech and optional AI services. Your browser's speech voices and service configuration affect audio availability.

The packaged dictionary is read-only. Personal preferences and collections are stored separately. See [personal data](../dictionary-data/personal/personal-data-storage.md) for backup and storage guidance.

## Running locally

If you are using a deployed application, you do not need to install the developer tools. To build or run a source checkout, follow [local development](local-development.md). A source archive does not include every generated asset; the setup guide explains how to prepare them.

See [personal data storage](../dictionary-data/personal/personal-data-storage.md) before transferring learning data or switching browser origins. The [documentation index](../README.md) is the complete starting point, and the [command reference](../build-deployment/commands.md) is intended for developers, not learners.
