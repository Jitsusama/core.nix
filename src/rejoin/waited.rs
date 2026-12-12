//! A wait at a window that waits on a carry: what ends it before
//! what was waited for comes ([`Wait`], [`heard_or`]), and what the
//! command ends with where a key or a hang-up did ([`came`]).

use tokio::sync::oneshot;

use super::hung::terminal_hung_up;
use super::keys::Key;
use super::windows::Windows;
use super::{HUNG_UP, INTERRUPTED};

/// How a wait at a window that waits on a carry ended.
pub(super) enum Wait<T> {
    /// The terminal this process reads hung up.
    HungUp,
    /// A key was heard.
    Pressed(Key),
    /// The last window on the hold went.
    Closed,
    /// What was waited for came.
    Came(T),
}

/// Waits for `what` at the hold `windows` are on, until a key is
/// `pressed`, the last window goes or this process's terminal hangs
/// up, each read before `what` where they come together: what the
/// person chose is not lost to what the node says.
pub(super) async fn heard_or<T>(
    pressed: &mut oneshot::Receiver<Key>,
    windows: &mut Windows,
    what: impl Future<Output = T>,
) -> Wait<T> {
    tokio::select! {
        biased;
        () = terminal_hung_up() => Wait::HungUp,
        key = pressed => Wait::Pressed(key.unwrap_or(Key::Gone)),
        () = windows.turns(false) => Wait::Closed,
        came = what => Wait::Came(came),
    }
}

/// What `waited` came to; or what the command ends with where a
/// key ([`closed_at`]) or a hang-up ([`HUNG_UP`]) ended a wait at a
/// window whose join's words ended with `code`, none where the
/// last window's going did.
pub(super) fn came<T>(waited: Wait<T>, code: i32) -> Result<T, Option<i32>> {
    match waited {
        Wait::Came(came) => Ok(came),
        Wait::HungUp => Err(Some(HUNG_UP)),
        Wait::Pressed(key) => Err(Some(closed_at(key, code))),
        Wait::Closed => Err(None),
    }
}

/// What a key heard at a window that waits on a carry, its join's
/// words ended with `code`, ends the command with: 130 at Ctrl+C and
/// at Ctrl+D, each the person's own close; [`HUNG_UP`] where the
/// terminal has gone; and `code` at any other.
fn closed_at(key: Key, code: i32) -> i32 {
    match key {
        Key::CtrlC | Key::Ended => i32::from(INTERRUPTED),
        Key::Gone => HUNG_UP,
        Key::Return => code,
    }
}
