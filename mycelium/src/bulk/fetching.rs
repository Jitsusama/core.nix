//! The end that dialled, fetching: it asks the end it reached to
//! send a session's parts and lands them as a landing end does.
//!
//! A machine that nothing can dial takes no stream another opens, so
//! it opens one itself and says, as its first line, which session's
//! parts it is to be sent ([`Fetch`]). From there the stream is a
//! send turned about: the far end says a part and its chunks
//! ([`Served`]) and this end answers each, by the same done file,
//! the same lines of the disk and the same folders as the landing
//! end a key starts ([`landed`]). It is counted among the streams
//! its machine lands for as long as it fetches. What it keeps of
//! each part is what a send keeps ([`Fared`]), so whoever asks how
//! a fetch fares reads the same.

use tokio::io::{AsyncRead, AsyncWrite, BufReader};

use super::done::parts_said;
use super::ground::{Folder, Ground, Lock};
use super::landing::{Closed, landed, left_taken_away, served};
use super::lines::{self, Answered, Fetch, Sent, Served, is_name};
use super::refusals::NO_SUCH_LINE;
use super::sending::{Fared, Faring, Over};
use super::unsent;
use crate::carry::through::short_host;

/// A session's parts being fetched to this machine from another.
#[derive(Debug)]
pub struct Fetching<G> {
    ground: G,
    /// The machine fetched from, as its handover here is named.
    from: String,
    /// What the far end is asked.
    fetch: Fetch,
    fared: Faring,
    /// This fetch counted among the streams its machine lands.
    _served: (Lock, Lock),
}

impl<G: Ground> Fetching<G> {
    /// The parts of `session`'s scratch to fetch from `from` to
    /// `ground`'s machine, as the done file it holds in `from`'s
    /// handover of `quest` names them.
    ///
    /// # Errors
    ///
    /// The words nothing is fetched in: where this machine holds no
    /// such done file, or lands as many streams as it may.
    pub fn of(ground: G, from: &str, quest: &str, session: &str) -> Result<Self, String> {
        let from = short_host(from).to_owned();
        let unsaid = || unsent::no_parts_held(ground.here(), &from, session);
        if !is_name(quest) || !is_name(session) || !is_name(&from) {
            return Err(unsaid());
        }
        let named = Folder::at(ground.scratch())
            .ok()
            .and_then(|scratch| scratch.within(quest).ok())
            .and_then(|quest| parts_said(&quest, &from, session))
            .filter(|named| !named.is_empty())
            .ok_or_else(unsaid)?;
        let served = served(&ground, &from)?;
        left_taken_away(&ground, &from);
        let fared = Faring::of(named.iter().map(|one| (one.file.as_str(), one.bytes)));
        Ok(Self {
            ground,
            from,
            fetch: Fetch {
                quest: quest.to_owned(),
                session: session.to_owned(),
            },
            fared,
            _served: served,
        })
    }

    /// The machine fetched from.
    #[must_use]
    pub fn from(&self) -> &str {
        &self.from
    }

    /// How each part fared so far, in the done file's order: `sent`
    /// the bytes this machine holds of it, `landed` the sum it
    /// hashed once the part lay whole here.
    #[must_use]
    pub fn fared(&self) -> Vec<Fared> {
        self.fared.now()
    }

    /// How each part fares, for whoever asks while this fetches.
    #[must_use]
    pub fn faring(&self) -> Faring {
        self.fared.clone()
    }

    /// Gives up in `words` the part in hand, the first that neither
    /// landed nor was refused, as the sending end gives up its own.
    pub fn given_up(&mut self, words: impl FnOnce(&str) -> String) {
        self.fared.given_up(words);
    }

    /// Fetches over one stream: asks on `writing` for the session's
    /// parts and lands what the far end says on `reading`, until
    /// every part lies landed, one is given up, or the stream ends.
    /// `heard` is told of each line the far end says.
    pub async fn over(
        &mut self,
        reading: impl AsyncRead + Unpin,
        mut writing: impl AsyncWrite + Unpin,
        mut heard: impl FnMut(),
    ) -> Over {
        let ended = |more: bool, why: String| Over::Ended { more, why };
        if let Err(error) = lines::write(&mut writing, &Sent::Fetch(self.fetch.clone())).await {
            return ended(false, error.to_string());
        }
        let mut reading = BufReader::with_capacity(64 * 1024, reading);
        let fared = self.fared.clone();
        // Whether this end holds more than it did as the stream
        // began, and whether the far end said a line of a sender.
        let (mut more, mut sent) = (false, false);
        let told = |file: Option<&str>, answer: &Answered| {
            heard();
            sent = true;
            let Some(file) = file else {
                return;
            };
            let grew = fared.note_of(file, |one| match answer {
                Answered::Staged(staged) => std::mem::replace(&mut one.sent, *staged) < *staged,
                Answered::Landed(landed) => {
                    one.landed = Some(landed.sha256.clone());
                    std::mem::replace(&mut one.sent, one.bytes) < one.bytes
                }
                Answered::Refused(why) => {
                    one.refused = Some(why.clone());
                    false
                }
            });
            more |= grew.unwrap_or(false);
        };
        let closed = landed::<Served>(
            &self.ground,
            &self.from,
            None,
            &mut reading,
            &mut writing,
            told,
        )
        .await;
        if matches!(closed, Ok(Closed::GivenUp(_))) {
            heard();
        }
        let why = match closed {
            Ok(Closed::Ended) if self.landed() => return Over::Landed,
            Ok(Closed::Ended) => {
                return ended(more, "the stream ended with parts still to come".to_owned());
            }
            Err(error) => return ended(more, error.to_string()),
            // A node from before a fetch reads the ask as no line of
            // a stream and refuses it so, ahead of any line of a
            // sender.
            Ok(Closed::GivenUp(why)) if !sent && why.contains(NO_SUCH_LINE) => {
                unsent::old_fetch_node(&self.from)
            }
            Ok(Closed::Refused(why) | Closed::GivenUp(why)) => why,
        };
        if self.fared.now().iter().all(|one| one.refused.is_none()) {
            self.fared.given_up(|_| why);
        }
        Over::Refused
    }

    /// Whether every part lies landed.
    fn landed(&self) -> bool {
        self.fared.now().iter().all(|one| one.landed.is_some())
    }
}
