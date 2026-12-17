# Documentation coding standards

## Documentation

Code carries no doc comments and no explanatory inline comments. The code
should be self-explanatory through naming and structure; if a reader needs a
comment to follow it, the fix is clearer names, smaller functions, or an entry
in the relevant `docs/` file.

- No `///` doc comments on functions, types, or modules.
- No `//` explanatory comments above or inside code.
- `// TODO:` and `// FIXME:` comments are also forbidden. If work is needed,
  record it through the [active queue](../../todo/README.md) under the [documentation maintenance policy](../../project-management/documentation-quality.md); do not create an extra active task outside the bounded queue.
- Rationale and design decisions live in `docs/architecture/architecture.md`,
  `docs/games/round-generation.md`, `docs/dictionary-data/schema/db.md`, or the
  relevant decision record - not in the source tree.
- No comment exceptions apply to lint suppressions or unreachable branches. When a lint allowance is necessary, record rationale in maintained technical documentation and obtain approval for the change.


## Documentation ownership

Maintain the root agent guide as a concise mandatory contract and keep specialist implementation details in their owning documents. Keep the root README beginner-oriented; the [local development guide](../../getting-started/local-development.md) owns setup, and the [command reference](../../build-deployment/commands.md) owns the Makefile task catalogue. Follow [documentation maintenance](../../project-management/documentation-quality.md) for in-app relative links, topic entry guides, current state and catalogue regeneration.
