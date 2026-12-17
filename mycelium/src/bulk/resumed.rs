//! A send carried on over one stream after another: dialled again
//! where a stream ended with parts still to land, until each lies
//! landed or one is given up in words.
//!
//! A stream that ends costs the chunk in flight and no more, since
//! the next sends from what the landing end holds staged. So an
//! ended stream is dialled again, each dial waiting its turn among
//! its node's dials ([`Dials`]), after a wait that doubles from
//! [`REDIAL_FIRST`]; a stream that staged more than the one before
//! it begins the count again, and [`ENDED_MOST`] running that staged
//! nothing end the send. Whatever says a stream can never be (no way
//! to the machine, a way that carries none, a node from before the
//! ask, a refusal) ends it at once, in words.

use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncWrite};

use super::dialled::{How, Stream};
use super::fetching::Fetching;
use super::sending::{Over, Sending};
use super::{ENDED_MOST, unsent};
use crate::link::dial::bulk::Unborne;

/// How long the first stream that ended is waited after before the
/// next is dialled; each wait after is twice the last.
pub const REDIAL_FIRST: Duration = Duration::from_secs(5);

/// The longest such wait.
pub const REDIAL_MOST: Duration = Duration::from_secs(60);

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
    /// How the stream's process ended, read once the stream is over:
    /// whether the far machine's node refused the ask as one it
    /// doesn't know, or a provider's program had no word for it.
    pub ended: Pin<Box<dyn Future<Output = How> + Send>>,
}

impl Dialled {
    /// `stream` as one dialled for a send, `answered` told of each
    /// answer on it.
    #[must_use]
    pub fn over(stream: Stream, answered: impl FnMut() + Send + 'static) -> Self {
        Self {
            reading: Box::new(stream.reading),
            writing: Box::new(stream.writing),
            answered: Box::new(answered),
            ended: Box::pin(stream.ended.how()),
        }
    }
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

/// How long the `ended`th stream running that staged nothing is
/// waited after.
fn wait(ended: u32) -> Duration {
    let doubled = 1u32
        .checked_shl(ended.saturating_sub(1))
        .unwrap_or(u32::MAX);
    REDIAL_FIRST.saturating_mul(doubled).min(REDIAL_MOST)
}

/// Lands the parts `fetching` asks its far machine for, over the
/// streams `dials` dials there, one after another, until each part
/// lies landed or one is given up, which what it keeps of each part
/// says as a send's does ([`Fetching::fared`]).
pub async fn fetched<G>(fetching: &mut Fetching<G>, dials: &impl Dials) {
    let _ = (fetching, dials);
    todo!("a fetch is carried on over one stream after another")
}

/// Sends `sending`'s parts over the streams `dials` dials, one after
/// another, until each part lies landed or one is given up, which
/// what it keeps of each part says ([`Sending::fared`]).
pub async fn sent(sending: &mut Sending, dials: &impl Dials) {
    let to = sending.to().to_owned();
    let mut running = 0;
    loop {
        let why = match dials.dial().await {
            Ok(stream) => {
                let Dialled {
                    reading,
                    writing,
                    answered,
                    ended,
                } = stream;
                match sending.over(reading, writing, answered).await {
                    Over::Landed | Over::Refused => return,
                    Over::Ended { more, why } => {
                        match ended.await {
                            How::Unasked => return sending.given_up(|_| unsent::old_node(&to)),
                            How::Unheard { .. } => {
                                todo!("a program that said none of a stream ends the send")
                            }
                            How::Otherwise => {}
                        }
                        if more {
                            running = 0;
                        }
                        why
                    }
                }
            }
            Err(Undialled::NoWay | Undialled::Unborne(Unborne::KeepsCopies)) => {
                return sending.given_up(|_| unsent::no_way(&to));
            }
            Err(Undialled::Unborne(Unborne::Unproved)) => {
                return sending.given_up(|_| unsent::unproved(&to));
            }
            Err(Undialled::Unborne(Unborne::ByProgram)) => {
                return sending.given_up(|_| unsent::by_program(&to, "", 0));
            }
            Err(Undialled::Unborne(Unborne::Unnamed)) => {
                todo!("a program that carries no stream ends the send")
            }
            Err(Undialled::Failed(why)) => why,
        };
        running += 1;
        if running >= ENDED_MOST {
            return sending.given_up(|file| unsent::ended_often(&to, file));
        }
        let wait = wait(running);
        said!(
            "a bulk stream to {to} ended ({why}), {running} running with no more staged: it is \
             dialled again in {} seconds, and its parts given up at {ENDED_MOST}",
            wait.as_secs()
        );
        tokio::time::sleep(wait).await;
    }
}
