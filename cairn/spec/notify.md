---
cairn: spec
capability: notify
status: current
---

# Notify

The blocking notify module of an application's catalogue on macOS and Windows, answering io-notify's `NotifySend` through notify-rust, which reaches the platform's own notification centre. The other desktops take io-notify-dbus or io-notify-zbus; a platform with neither supplies its own module (the Android app's answers through the platform's notification manager).

### Requirement: Native notification centres

`NotifyRust` SHALL exist on macOS and Windows only, the crate pulling notify-rust there alone and with no feature (its native backends; neither D-Bus library nor image support); on any other target the crate SHALL build and hold nothing. The host SHALL be built from nothing and serve blocking catalogues (`Serve`), showing the notification's summary and body through notify-rust's `Notification::show` under the platform's default application, with notify-rust's `sound_name` when `NotifySendParams::sound_name` names a sound. notify-rust's error telling no kind, every failure SHALL be `NotifySendError::Failed`, the error whole as its source, and the host SHALL never answer `Unavailable`. On macOS notify-rust sends as its handle drops, keeping the error to itself, so the host answers success there.

### Requirement: A catalogue module

On macOS and Windows, the crate root SHALL export `Module<'a>`, naming `NotifyRust`, and `Slot`, naming io-notify's `NotifySlot`, so a catalogue reads `notify: io_notify_rust;`. The crate SHALL have no cargo feature.

#### Scenario: A catalogue on macOS or Windows
- GIVEN a build for macOS or Windows
- WHEN an application names `io_notify_rust` in its `app!`
- THEN its `App` builds, no notification sent until a coroutine asks one
