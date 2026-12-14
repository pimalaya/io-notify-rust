---
cairn: log
change: bootstrap
landed: 2026-12-14
---

# Bootstrap

Carved out of io-free-hosts' `notify::rust` module (io-free-hosts 94a82b2, master), whose history holds this code's past. io-free's change the-core-knows-no-request (rulings of 2026-12-13) leaves the core naming no request: each domain becomes a crate of its own, `io-<id>`, and each host one more, `io-<id>-<host>`, a host that is a backend rather than a runtime named after it. This is the notify domain's host over notify-rust, for macOS and Windows, answering io-notify; io-free's change the-rest-of-the-family-follows (2026-12-14) builds it.

The host came over unchanged in behaviour. What changed is the shape around it:

- paths: `io_free_hosts::notify::rust` became the crate root, `io_notify_rust`, exporting `Module<'a>` and `Slot`; the request is io-notify's (`io_notify::*` for `io_free::notify::*`);
- `Slot` names io-notify's `NotifySlot`, where it named `io_free::slot::Notify`;
- `NotifyRust` keeps its name;
- no cargo feature: the `notify-rust` feature of io-free-hosts is the crate itself; notify-rust stays a dependency of macOS and Windows alone, and the host's items are gated on those targets one by one, so the crate builds and holds nothing elsewhere, as the feature did;
- docs.rs builds the macOS and Windows targets, where the host exists.

io-free-hosts' tests/notify_rust.rs came over as tests/notify.rs (1 test, run on macOS and Windows only). The devshell has no macOS nor Windows target: only CI's macOS and Windows runners build the host itself.

Capabilities recorded: notify.
