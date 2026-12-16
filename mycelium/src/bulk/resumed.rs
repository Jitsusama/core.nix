//! A send carried on over one stream after another: dialled again
//! where a stream ended with parts still to land, until each lies
//! landed or one is given up in words.

use std::future::Future;
use std::pin::Pin;

use tokio::io::{AsyncRead, AsyncWrite};

use super::sending::Sending;
use crate::link::dial::bulk::Unborne;

/// A stream dialled for a send.
pub struct Dialled {
    /// What the landing end answers.
    pub reading: Box<dyn AsyncRead + Unpin + Send>,
    /// What this end sends.
    pub writing: Box<dyn AsyncWrite + Unpin + Send>,
    /// Told of each answer, so what dialled the stream knows from
    /// the first that it reached a landing end, and kept until the
    /// stream is over.
    pub answered: Box<dyn FnMut() + Send>,
    /// Whether the far machine's node refused the ask as one it
    /// doesn't know, read once the stream is over.
    pub unasked: Pin<Box<dyn Future<Output = bool> + Send>>,
}

/// Why no stream was dialled.
#[derive(Debug)]
pub enum Undialled {
    /// The node keeps no way to the machine.
    NoWay,
    /// The way it keeps carries none.
    Unborne(Unborne),
    /// The stream's program couldn't be started, for these words:
    /// counted as a stream that ended.
    Failed(String),
}

/// What dials a send's streams to its machine: its node's ways, and
/// the turn each dial waits among the node's dials.
pub trait Dials {
    /// A stream to the machine, once this dial's turn has come.
    fn dial(&self) -> impl Future<Output = Result<Dialled, Undialled>> + Send;
}

/// Sends `sending`'s parts over the streams `dials` dials, one after
/// another, until each part lies landed or one is given up, which
/// what it keeps of each part says ([`Sending::fared`]).
pub async fn sent(sending: &mut Sending, dials: &impl Dials) {
    let _ = (sending, dials);
    todo!("the parts are sent over one stream after another")
}
