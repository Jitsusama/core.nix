//! A window joined back, as this node is asked it at its own socket
//! ([`crate::wire::Request::JoinBack`]). It stands in until it is
//! written: each such ask is refused, and no stream is started.

use std::io;

use tokio::process::Child;

use super::super::Shared;
use super::super::ended::asked_there::uses;
use crate::link::dial::bulk::Asked;
use crate::store::Store;
use crate::wire::{Reply, Request};

/// Whether `asked` is an ask this file answers, each made of another
/// machine over the link that reaches it now: what sessions use
/// there, or a window to join back.
pub(in crate::node) const fn is_one(asked: &Request) -> bool {
    matches!(asked, Request::UsesOn(_) | Request::JoinBack(_))
}

/// What says `asked`, one of this file's ([`is_one`]), is answered
/// apart from every ask answered without waiting.
pub(in crate::node) const fn by(asked: &Request) -> &'static str {
    match asked {
        Request::JoinBack(_) => "a window is joined back by `joined_or_used`",
        _ => uses::ANSWERED_BY,
    }
}

/// A command to run: its program, and the words it is run with.
type Words = (String, Vec<String>);

/// The command that asks the machine `asked` reaches to run its
/// `mycelium` in `realm` as `attach` with `word` and `value`.
pub(in crate::node) fn asked_as(
    asked: Asked,
    realm: &str,
    [word, value]: [&str; 2],
    keyed: bool,
) -> Option<Words> {
    let _ = (asked, realm, word, value, keyed);
    None
}

/// Starts `near` and `far` with what each says the other's input.
pub(in crate::node) fn piped_together(near: Words, far: Words) -> io::Result<(Child, Child)> {
    let _ = (near, far);
    Err(io::Error::other("a window's stream isn't written yet"))
}

/// Waits out the stream `near` and `far` carry and answers what
/// `near` said on its error output.
pub(in crate::node) async fn carried(stream: (Child, Child)) -> String {
    drop(stream);
    String::new()
}

impl<S: Store> Shared<S> {
    /// Answers `asked`, one of this file's asks ([`is_one`]).
    pub(in crate::node) async fn joined_or_used(&self, asked: Request) -> Reply {
        match asked {
            Request::UsesOn(on) => self.uses_on(&on).await,
            Request::JoinBack(_) => Err("a window joined back isn't written yet".to_owned()),
            _ => Err(by(&asked).to_owned()),
        }
    }
}
