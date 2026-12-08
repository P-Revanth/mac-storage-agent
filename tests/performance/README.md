# Performance tests

**No tests yet** — this suite starts with the scanner (roadmap milestone 2).

Purpose: catch regressions in scan throughput and memory on large synthetic trees
(e.g. 100k files, deep nesting, wide directories, many hard links). Trees are
generated under a temp dir at test time; nothing large is committed.

These tests will be `#[ignore]`d by default and run explicitly
(`cargo test -p macagent-integration-tests --test performance -- --ignored`)
so the normal test suite stays fast. Add the `[[test]]` target in
`tests/Cargo.toml` with the first test.
