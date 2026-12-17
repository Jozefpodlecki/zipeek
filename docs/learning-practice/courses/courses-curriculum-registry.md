# Material curriculum inventory

Runtime Courses curriculum is owned by the generated dictionary. Authored material sets, typed membership and teaching content live in verified CSV sources, with stable identities independent of geographical placement.

The previous frontend course registry and lesson-route ownership have been removed. Existing draft grammar teaching examples remain database content; they do not establish verified HSK coverage, independent assessment validity or mastery.

See [Courses world](unified-world.md) and [authoring](../../engineering/courses-authoring.md).

## Current repository boundary

`zipeek-web/src/courses/repository.rs` obtains a ready dictionary database and constructs `zipeek-services::materials::MaterialRepository`. `materials/world.rs` exposes region, inventory, feature, set, member, preview, Pinyin and grammar teaching reads, plus separate acquisition operations. `materials/progress.rs` refreshes personal material progress from the dictionary manifest, saved rows and dirty identities. It rejects duplicate set identities and zero-sized sets, removes obsolete projections, uses a wide rebuild path above 32 changed sets, and retries revision conflicts up to three times before reporting failure. Acquisition and projected learning counts are distinct from mastery.

`zipeek-pedagogy/src/grammar/curriculum.rs` still exports five authored grammar regions with reversible slugs, generated teaching content and guided questions. These helpers do not establish frontend route ownership or verified HSK coverage. Existing slug and content tests are authored coverage, not executed acceptance.
