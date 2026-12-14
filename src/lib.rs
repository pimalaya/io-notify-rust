#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(
    not(any(target_os = "macos", target_os = "windows")),
    allow(rustdoc::broken_intra_doc_links)
)]

//! # io-notify-rust
//!
//! The notify-rust host of the [io-notify] request: [`NotifyRust`],
//! the blocking notify module of an [io-free] application's catalogue,
//! answering [`NotifySend`] through the native notification centres of
//! macOS and Windows. Elsewhere notify-rust is a D-Bus client whose error
//! tells no kind, so the host exists on macOS and Windows only,
//! io-notify-dbus and io-notify-zbus serving the other desktops: on any
//! other target the crate builds and holds nothing.
//!
//! The crate root is the module an application names in its catalogue: it
//! exports [`Module`] and [`Slot`], so a line reads
//!
//! ```rust,ignore
//! use io_free::app;
//!
//! app! {
//!     notify: io_notify_rust;
//! }
//! ```
//!
//! ## Failures
//!
//! notify-rust's error tells no kind, so no absence can be told: any
//! failure is [`NotifySendError::Failed`], never
//! [`NotifySendError::Unavailable`].
//!
//! [io-free]: https://docs.rs/io-free
//! [io-notify]: https://docs.rs/io-notify

#[cfg(any(target_os = "macos", target_os = "windows"))]
use io_free::{
    app::{self, Serve},
    buffer::HostBuffers,
    pump::Answer,
    vocab::Yields,
};
#[cfg(any(target_os = "macos", target_os = "windows"))]
use io_notify::{NotifySend, NotifySendError, NotifySendParams, NotifySlot};
#[cfg(any(target_os = "macos", target_os = "windows"))]
use log::{debug, trace};
#[cfg(any(target_os = "macos", target_os = "windows"))]
use notify_rust::Notification;

/// Shows notifications through the platform's notification centre.
#[cfg(any(target_os = "macos", target_os = "windows"))]
#[derive(Debug, Default)]
pub struct NotifyRust;

#[cfg(any(target_os = "macos", target_os = "windows"))]
impl NotifyRust {
    /// Shows a notification of `summary` over `body`, under the
    /// platform's default application, playing the sound it names, as
    /// notify-rust passes it to the platform.
    ///
    /// notify-rust's error tells no kind, so no absence can be told: any
    /// failure is [`NotifySendError::Failed`]. On macOS notify-rust sends
    /// as its handle drops and keeps the error to itself.
    pub fn send(&mut self, params: NotifySendParams) -> Result<(), NotifySendError> {
        debug!("send desktop notification");
        trace!("summary: {}", params.summary);

        let mut notification = Notification::new();
        notification.summary(&params.summary).body(&params.body);

        if let Some(sound) = &params.sound_name {
            notification.sound_name(sound);
        }

        notification
            .show()
            .map(drop)
            .map_err(NotifySendError::failed)
    }
}

/// Built from nothing.
#[cfg(any(target_os = "macos", target_os = "windows"))]
impl app::Module<'_> for NotifyRust {
    type Vocab = NotifySend;
    type View = ();

    fn new((): ()) -> Self {
        Self
    }
}

/// Serves [`NotifySend`] with [`NotifyRust::send`].
#[cfg(any(target_os = "macos", target_os = "windows"))]
impl<V: Yields<NotifySend>> Serve<NotifySend, V> for NotifyRust {
    fn serve<B: HostBuffers>(&mut self, ask: NotifySendParams, answer: Answer<'_, V, B>) {
        answer.reply(V::reply(self.send(ask)));
    }
}

/// The module `app!` reads.
#[cfg(any(target_os = "macos", target_os = "windows"))]
pub type Module<'a> = NotifyRust;

/// Its slot.
#[cfg(any(target_os = "macos", target_os = "windows"))]
pub type Slot = NotifySlot;
