# PowerShell

New cross-platform orchestration belongs in the native CLI and cargo-make rather than a parallel script framework. Existing Windows-specific scripts remain where needed by platform tooling, including `crates/zipeek-app/installer/` artwork, bundling and MSI inspection helpers.

- Use explicit parameters and existing project-root resolution. Quote paths (including spaces), avoid shell command construction from untrusted values, and test literal path handling.
- Preserve nonzero exit status of failed native commands. Do not silently continue after build, packaging or verification failure; report the failing operation. Do not claim native verification from script presence alone.
- Separate preparation, inspection and destructive installation; report candidate paths and avoid removing unrelated user data. Preserve backups and approved dependency pins.
- Use the current native archive parser/packer/unpacker for numbered source handoffs; older date-only PowerShell discovery is not authoritative.
- Keep environment-variable and temporary-directory boundaries explicit. Do not embed credentials or machine-specific private paths in source scripts or logs.

See [development commands](../../build-deployment/commands.md), [release naming](../../build-deployment/release-naming.md), and [Cargo configuration](toml.md). Validate affected scripts and native Windows behavior with the configured platform tooling; static inspection is not MSI acceptance.
