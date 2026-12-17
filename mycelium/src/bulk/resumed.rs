//! A send or a fetch carried on over one stream after another:
//! dialled again where a stream ended with parts still to land,
//! until each lies landed or one is given up in words.
//!
//! A stream that ends costs the chunk in flight and no more, since
//! the next goes on from what the landing end holds staged. So an
//! ended stream is dialled again, each dial waiting its turn among
//! its node's dials ([`Dials`]), after a wait that doubles from
//! [`REDIAL_FIRST`]; a stream that staged more than the one before
//! it begins the count again, and [`ENDED_MOST`] running that staged
//! nothing end it. Whatever says a stream can never be (no way to
//! the machine, a way that carries none, a provider's program that
//! ended with none of one said, a node from before the ask, a
//! refusal) ends it at once, in words. The end that dialled sends ([`sent`]) or lands
//! what it asked the far end to send ([`fetched`]): the one loop
//! carries either on.

use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncWrite};

use super::dialled::{How, Stream};
use super::fetching::Fetching;
use super::ground::Ground;
use super::sending::{Over, Sending};
use super::{ENDED_MOST, unsent};
use crate::link::dial::bulk::Unborne;

/// How long the first stream that ended is waited after before the
/// next is dialled; each wait after is twice the last.
pub const REDIAL_FIRST: Duration = Duration::from_secs(5);

/// The longest such wait.
pub const REDIAL_MOST: Duration = Duration::from_secs(60);

/// What the far end of a dialled stream says.
type Reading = Box<dyn AsyncRead + Unpin + Send>;

/// What this end says on a dialled stream.
type Writing = Box<dyn AsyncWrite + Unpin + Send>;

/// Who is told of each line the far end says.
type Answered = Box<dyn FnMut() + Send>;

/// A stream dialled for a send or a fetch.
pub struct Dialled {
    /// What the far end says.
    pub reading: Reading,
    /// What this end says.
    pub writing: Writing,
    /// Told of each line the far end says, so what dialled the
    /// stream knows from the first that it reached that end, and
    /// kept until the stream is over.
    pub answered: Answered,
    /// How the stream's process ended, read once the stream is over:
    /// whether the far machine's node refused the ask as one it
    /// doesn't know, or a provider's program ended with none of it
    /// said.
    pub ended: Pin<Box<dyn Future<Output = How> + Send>>,
}

impl Dialled {
    /// `stream` as one dialled for a send or a fetch, `answered`
    /// told of each line the far end says on it.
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

/// What dials the streams of a send or a fetch to its machine: its
/// node's ways, and the turn each dial waits among the node's dials.
pub trait Dials {
    /// A stream to the machine, once this dial's turn has come.
    fn dial(&self) -> impl Future<Output = Result<Dialled, Undialled>> + Send;
}

/// The end that dialled, as it is carried on over one stream after
/// another: sending, or landing what it fetches.
trait Carried {
    /// The machine at the far end.
    fn far(&self) -> &str;

    /// Carries on over one stream, and gives what it came to.
    async fn over(&mut self, reading: Reading, writing: Writing, answered: Answered) -> Over;

    /// Gives the part in hand up in `words`, which are told its
    /// file.
    fn given_up(&mut self, words: impl FnOnce(&str) -> String);
}

impl Carried for Sending {
    fn far(&self) -> &str {
        self.to()
    }

    async fn over(&mut self, reading: Reading, writing: Writing, answered: Answered) -> Over {
        Self::over(self, reading, writing, answered).await
    }

    fn given_up(&mut self, words: impl FnOnce(&str) -> String) {
        Self::given_up(self, words);
    }
}

impl<G: Ground + Sync> Carried for Fetching<G> {
    fn far(&self) -> &str {
        self.from()
    }

    async fn over(&mut self, reading: Reading, writing: Writing, answered: Answered) -> Over {
        Self::over(self, reading, writing, answered).await
    }

    fn given_up(&mut self, words: impl FnOnce(&str) -> String) {
        Self::given_up(self, words);
    }
}

/// How long the `ended`th stream running that staged nothing is
/// waited after.
fn wait(ended: u32) -> Duration {
    let doubled = 1u32
        .checked_shl(ended.saturating_sub(1))
        .unwrap_or(u32::MAX);
    REDIAL_FIRST.saturating_mul(doubled).min(REDIAL_MOST)
}

/// Sends `sending`'s parts over the streams `dials` dials, one after
/// another, until each part lies landed or one is given up, which
/// what it keeps of each part says ([`Sending::fared`]).
pub async fn sent(sending: &mut Sending, dials: &impl Dials) {
    carried_on(sending, dials).await;
}

/// Lands the parts `fetching` asks its far machine for, over the
/// streams `dials` dials there, one after another, until each part
/// lies landed or one is given up, which what it keeps of each part
/// says as a send's does ([`Fetching::fared`]).
pub async fn fetched<G: Ground + Sync>(fetching: &mut Fetching<G>, dials: &impl Dials) {
    carried_on(fetching, dials).await;
}

/// Carries `end` on over the streams `dials` dials, one after
/// another, until it says each part lies landed or one is given up.
async fn carried_on(end: &mut impl Carried, dials: &impl Dials) {
    let to = end.far().to_owned();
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
                match end.over(reading, writing, answered).await {
                    Over::Landed | Over::Refused => return,
                    Over::Ended { more, why } => {
                        match ended.await {
                            How::Unasked => return end.given_up(|_| unsent::old_node(&to)),
                            How::Unheard { program, code } => {
                                return end.given_up(|_| unsent::by_program(&to, &program, code));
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
                return end.given_up(|_| unsent::no_way(&to));
            }
            Err(Undialled::Unborne(Unborne::Unproved)) => {
                return end.given_up(|_| unsent::unproved(&to));
            }
            Err(Undialled::Unborne(Unborne::Unnamed)) => {
                return end.given_up(|_| unsent::unnamed(&to));
            }
            Err(Undialled::Failed(why)) => why,
        };
        running += 1;
        if running >= ENDED_MOST {
            return end.given_up(|file| unsent::ended_often(&to, file));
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
