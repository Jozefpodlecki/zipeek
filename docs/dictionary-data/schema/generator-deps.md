# Dictionary generator dependencies

The generator's direct dependencies are declared in `crates/zipeek-db-gen/Cargo.toml`; shared pins and resolved versions are in the root Cargo manifest and lockfile. The generator uses `zipeek-db` with its `native` feature, not a direct DuckDB driver dependency. `zipeek-data-protocol` owns lexical decoding and validation. The editorial compiler is a separate command, not a generator dependency.

The Unicode archive reader uses `async_zip` and the `io` feature of `futures-util`. Source manifests and SHA-256 verification use Serde, TOML, SHA-256 and hex encoding. Git object acquisition uses the installed Git executable. No per-character stroke files or Cargo build-script code generation are needed.

Native engine and storage compatibility are enforced by the generator's policy. Browser compatibility is a separate contract: see [runtime](runtime.md). Do not add or change dependencies without approval. Do not infer successful compilation from a manifest or an earlier build.
