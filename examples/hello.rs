//! # Hello
//!
//! A coroutine greeting the user with a desktop notification, run on an
//! application whose notify module is io-notify-rust's, on macOS and
//! Windows only. README.md shows this file as is, from its imports.

#![cfg_attr(
    not(any(target_os = "macos", target_os = "windows")),
    allow(dead_code, unused_imports)
)]

use io_free::{app, io::Io, run::Run, vocab::Yields};
use io_notify::{NotifyAsk, NotifySend, NotifySendError, NotifySendParams};

/// The protocol: no notification centre of its own, only requests.
async fn greet<V: Yields<NotifySend>>(io: Io<V>) -> Result<(), NotifySendError> {
    let params = NotifySendParams {
        summary: String::from("Hello"),
        body: String::from("from a coroutine"),
        sound_name: None,
    };

    io.notify_send(params).await
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
app! {
    notify: io_notify_rust;
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
fn main() {
    let mut app = App::new(&());

    match app.run(greet) {
        Ok(()) => println!("notified"),
        Err(err) => println!("{err}"),
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn main() {
    println!("io-notify-rust serves macOS and Windows only");
}
