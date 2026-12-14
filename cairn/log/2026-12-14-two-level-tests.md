---
cairn: log
change: two-level-tests
landed: 2026-12-14
---

# Tests on two levels

GUIDELINES tests-002 and the family rulings of 2026-12-14 (io-free cairn/changes/family-two-level-tests) reviewed against the inventory: every row of this crate waits on an owner question (Q1 the catalogue check, Q2 a real send on the CI runners, Q3 the readme), so no test moved and the change stays active.

The `app!` of the src/lib.rs doc example is imported rather than written inline (GUIDELINES crate-004). Counts per binary unchanged: lib 0, notify 1 on macOS and Windows (0 on Linux), readme 1.
