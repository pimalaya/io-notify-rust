---
cairn: change
id: two-level-tests
status: active
created: 2026-12-14
---

# Tests on two levels (GUIDELINES tests-002)

## Why

GUIDELINES tests-002 and the owner's rulings of 2026-12-14 (io-free cairn/changes/family-two-level-tests) leave a crate two levels of tests: unit tests in src/, no network, a coroutine driven by hand; integration tests in tests/, production code through the public interface against real implementations, the OS included. This proposal is the inventory; it changes no code.

io-notify-rust is a host over notify-rust, built on macOS and Windows only. Its one test builds a catalogue holding the module and never sends: macOS and Windows have no bus to point nowhere, so a send would reach the desktop of whoever runs the tests. It runs nothing against a real implementation, so it is a type check, and `NotifyRust::send` has no test at all.

## Summary

Pure unit tests in src/: 0.

Classified: 2 tests, both in tests/.

| Category | Count | Where |
| --- | --- | --- |
| D, duplicate | 0 | |
| U, unit | 2 | notify.rs 1, readme.rs 1 |
| H, F, C, O, P, G | 0 | |
| I, integration | 0 | |
| K, keep otherwise | 0 | |

Per test binary today (test attributes counted, no build): lib 0, notify 1 (macOS and Windows only), readme 1. After: lib 2 (one macOS and Windows only), the notify and readme binaries gone, unless Q2 adds the send.

## Tables

### tests/notify.rs (macOS and Windows)

| Test | Cat. | Reason | Target |
| --- | --- | --- | --- |
| a_catalogue_takes_notify_rust | U | Builds an `App` holding the module, asks nothing: a compile-time property of `Module`, `Slot` and `Serve`. | src/lib.rs test module, a bound check that `NotifyRust` is an `app::Module` serving `NotifySend` with `Slot` `NotifySlot`; question Q1 |

### tests/readme.rs

| Test | Cat. | Reason | Target |
| --- | --- | --- | --- |
| readme_shows_the_hello_example | U | A text check of README.md against examples/hello.rs, CRLF folded for Windows, no I/O. | src/lib.rs test module, the CRLF folding kept; family question Q3 |

## Test-only code

Production code: none. No `#[cfg(test)]` item; the `cfg_attr` on rustdoc links (src/lib.rs lines 2-5) is for the docs of other targets, not tests.

Fakes in tests/: none.

## Integration gaps

| Behaviour | Real thing | Note |
| --- | --- | --- |
| A notification reaches the platform's notification centre, its sound named | the macOS and Windows CI runners, where no one watches the desktop | the test would run only on a CI runner (the `CI` variable GitHub sets), never on a developer machine; question Q2. On macOS notify-rust keeps the error to itself, so only Windows can show a failure. |

## Questions for the owner

- Q1: the catalogue check becomes a bound check in src/lib.rs, or stays in tests/ because the `app!` line itself is what a user writes (an `app!` naming the crate from inside it is not possible)?
- Q2: a real send on the macOS and Windows runners, gated on `CI` in the test file, is acceptable as integration, or `send` stays untested by machine? AGENTS.md says today that no test asks a notification; a yes amends that convention to "no test asks one outside CI".
- Q3 (family-wide, the 12 io-free crates): tests/readme.rs becomes a unit test closing src/lib.rs, or is deleted as a lint rather than a test.
