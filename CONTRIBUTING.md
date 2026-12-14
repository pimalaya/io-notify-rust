# Contributing guide

Thank you for investing your time in contributing to io-notify-rust.

Whether you are a human or an AI agent, read these in order before touching the code:

1. the [Pimalaya README](https://github.com/pimalaya) for what the project is and how its repositories stack;
2. the [Pimalaya CONTRIBUTING](https://github.com/pimalaya/.github/blob/master/CONTRIBUTING.md) guide, which chains to the shared architecture and guidelines;
3. the inline header documentation, starting with src/lib.rs: it is the architecture document of this crate, io-notify's src/lib.rs the one of the request it answers, and io-free's src/lib.rs the one of the core they plug into;
4. the [cairn/](./cairn) folder for the development history and living plans (the Cairn convention: spec/, changes/, log/).

Everything below documents only what differs from the Pimalaya standards.

## Cairn

This repository follows [Cairn](https://github.com/pimalaya/cairn): a living spec, reviewable change proposals and a dated log, kept next to the code. Non-trivial work starts with a change folder under cairn/changes, and nothing behavioural is done until its delta is folded into cairn/spec and an entry is appended to cairn/log. The activation stanza is [AGENTS.md](./AGENTS.md).

Every application whose catalogue holds a notify module on macOS or Windows uses this crate: name the consumers a change moves in the proposal.

## macOS and Windows only

The host exists on macOS and Windows alone, and notify-rust is pulled there alone: on Linux the crate builds and holds nothing, so a Linux build checks nothing of the host. Its code is checked on CI's macOS and Windows runners, or locally on those platforms:

```sh
cargo clippy --all-targets -- -D warnings
cargo test
```

The crate has no cargo feature. Its suite takes the module into a catalogue but never asks a notification: macOS and Windows have no session bus to point nowhere, so a notification sent by a test would reach the desktop running it.

## Coverage

The suite aims at full line coverage of what it can run without notifying a desktop, measured with tarpaulin from the devshell on a supported platform; .tarpaulin.toml keeps cairn/ out of the figure:

```sh
cargo tarpaulin --all-features --engine llvm --out Stdout
```
