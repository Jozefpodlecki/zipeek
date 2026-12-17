# Personal repository lifecycle and recovery

## Ownership and storage identity

`zipeek-db` owns SQL, shared plans and native/WASM execution. `zipeek-browser` supplies private storage and browser locks; `zipeek-services` supplies runtime dispatch; Application owns portable backup validation and Web coordinates UI and cross-store changes. The packaged dictionary is not a writable learner store. See [physical learning schema](personal-data.md) and [Sentence Bank schema](sentence-bank-storage.md).

Browser `PersonalDatabase` (`crates/zipeek-db/src/wasm/personal_storage/database.rs`) opens `opfs://zipeek-personal-learning.duckdb` in read-write mode. Clones share an initialization mutex and cached module/bundle, not a permanently open connection. `HistoryLock` (`wasm/personal_history/history_lock.rs` within that crate) uses exclusive browser lock `zipeek-personal-learning-v1`. Storage or lock capability failures propagate; the lock is not a database filename or a guarantee against uncoordinated external writers.

## Operation boundaries

- Learning event commit (`wasm/personal_history/repository/commit.rs`): build and sort recording plan, acquire lock, initialize schema, begin transaction, check event identity, insert evidence and update recognition, complete transaction, checkpoint, close, reopen and compare exact evidence. Identical existing evidence is idempotent; conflicting evidence fails. Arrow import failure alone triggers prepared-write recovery; recovery failure preserves both errors.
- Word Set replacement (`wasm/personal_history/repository/word_sets.rs`): validate replacement and dictionary membership before lock acquisition, then compare expected prior state inside the transaction, execute replacement and verify exact readback. Checkpoint, close and reopen for a second comparison. Inactive and active-empty states differ.
- Sentence Bank (`wasm/sentence_bank.rs`): allocate identity inside transaction, apply shared guards and writes, verify postconditions, checkpoint, close and reopen for verification. Native `native/sentence_bank/repository.rs` uses the supplied connection and verifies within and after the transaction; it does not independently reopen a file. Native initialization is a separate method.
- History erasure (`wasm/personal_history/repository/reset.rs`): shared erase SQL, transaction, checkpoint and cleanup. `ERASE_PROGRESS` retains study-set events and rows; `ERASE` removes them. Both retain Word Sets, acquisitions and Sentence Bank; neither names the separate `recognition_evidence` table. Verify intended deletion scope before acceptance.

## Cleanup and failure semantics

`wasm/personal_storage/session.rs` combines operation and close results: success requires both; a cleanup failure after success is typed separately; simultaneous failures preserve both causes. `wasm/session.rs` closes the connection and flushes persistent writable backing files before terminating the worker. An unusable connection skips further SQL and terminates; Drop also terminates an unclosed worker. A checkpoint or cleanup error after commit does not prove rollback. Reconcile persisted state before retrying non-idempotent mutations. These are source contracts, not measured durability guarantees.

## Backup and deletion boundary

`crates/zipeek-application/src/personal_data/backup.rs` defines `zipeek-personal-backup`, version 1, maximum encoded input 2 MiB, categories `word_sets` and `exclusions`. Unknown categories and unknown top-level fields fail; exclusions must be unique positive signed 32-bit IDs, at most 100,000. Word Sets use the shared decoder. No learning history, Sentence Bank, preferences or temporary Practice records are included.

`crates/zipeek-web/src/platform/storage/personal_data/mod.rs` exports Word Sets from the repository and exclusions from localStorage. Import validates before mutation; repository replacement precedes local key changes. On local failure it attempts a guarded reverse replacement and reports rollback outcome. This is compensation, not a cross-store atomic transaction. Selected-category deletion also attempts snapshot deletion after category changes; failure can therefore follow successful category deletion. The browser snapshot `zipeek-learning-snapshot-v1.json` uses the same JSON format and limit. The OPFS diagnostic writes, reopens, compares and removes a unique temporary file; it does not establish DuckDB durability. Keep downloaded backups for device loss; do not describe the JSON format as full database recovery.

## Verification and outstanding gates

Source tests in `wasm/personal_storage/session.rs` cover combined cleanup errors; `wasm/session.rs` covers flush classification; `native/transaction.rs` covers rollback and commit; `native/sentence_bank/tests.rs` covers repository integrity. Browser contention coverage exists in `crates/zipeek-e2e/tests/personal_storage/navigation_contention.rs`. None was executed for this documentation checkpoint. [Storage acceptance](../../todo/08-storage-acceptance.md) retains concurrent allocation, stale revision, rollback, reopen, deletion scope and native/browser acceptance gates. No automatic reset, migration or physical foreign-key change is authorized by this article.
