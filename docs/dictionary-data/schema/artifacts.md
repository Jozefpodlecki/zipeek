# Dictionary artifacts

The generator builds an in-memory dictionary and publishes a verified DuckDB bundle. `artifact/writer.rs` defines table-copy ordering, FTS preparation and logical verification; `artifact/report.rs` defines the report and manifest. The manifest records the actual generated dataset, not a fixed historical entry count.

The final artifact is reopened read-only and compared with the generated logical snapshot. Compression and installation are separate native operations. The browser opens the packaged dictionary read-only; personal storage is not part of the bundle.

See [regeneration](regeneration.md), [runtime](runtime.md), [source notices](sources.md) and [reproducibility](reproducibility.md).
