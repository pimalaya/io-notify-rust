---
cairn: tasks
change: two-level-tests
---

# Tasks

- [ ] Owner rulings on Q1 (catalogue check), Q2 (a real send on the CI runners) and Q3 (readme, family-wide): open.
- [ ] a_catalogue_takes_notify_rust as ruled in Q1. Left as is.
- [ ] Move readme_shows_the_hello_example as ruled in Q3, CRLF folding kept; delete tests/readme.rs. Left as is.
- [ ] Integration: a send on the macOS and Windows runners, if ruled in Q2.
- [x] The `app!` of the src/lib.rs doc example imported rather than written inline (GUIDELINES crate-004).
- [x] Gate on Linux (the macOS and Windows legs run in CI after the push): `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` default and all features, `cargo test` default and all features, `cargo deny check`, cairn/verify.sh; counts per binary before and after on Linux: lib 0, notify 0 (macOS and Windows only, 1 there), readme 1, unchanged.
- [x] Log 2026-12-14-two-level-tests.md.
- [ ] Archive the change once Q1 to Q3 are ruled and carried out.
