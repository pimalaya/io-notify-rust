# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Added the blocking notify-rust host of the io-notify request for the native notification centres of macOS and Windows, carved out of io-free-hosts' `notify::rust` module: `NotifyRust`, serving `NotifySend`, passing `NotifySendParams::sound_name` to notify-rust's `sound_name`; every notify-rust error is `NotifySendError::Failed`. On any other target the crate builds and holds nothing.

  Paths `io_free_hosts::notify::rust` become `io_notify_rust`: the crate root exports `Module<'a>` and `Slot` (`io_notify::NotifySlot`), so a catalogue reads `notify: io_notify_rust;`. The crate has no cargo feature: the `notify-rust` feature of io-free-hosts is the crate itself, pulling notify-rust on macOS and Windows only.
