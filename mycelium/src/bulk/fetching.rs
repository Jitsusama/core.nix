//! The end that dialled, fetching: it asks the end it reached to
//! send a session's parts and lands them as a landing end does.

use tokio::io::{AsyncRead, AsyncWrite};

use super::sending::{Fared, Faring, Over};

/// A session's parts being fetched to this machine from another.
#[derive(Debug)]
pub struct Fetching<G> {
    ground: G,
}

impl<G> Fetching<G> {
    /// The parts of `session`'s scratch to fetch from `from` to
    /// `ground`'s machine, as the done file it holds in `from`'s
    /// handover of `quest` names them.
    ///
    /// # Errors
    ///
    /// The words nothing is fetched in: where this machine holds no
    /// such done file, or lands as many streams as it may.
    pub fn of(ground: G, from: &str, quest: &str, session: &str) -> Result<Self, String> {
        let _ = Self { ground };
        todo!("the parts a done file from {from} names of {session} of {quest} are to be fetched")
    }

    /// The machine fetched from.
    #[must_use]
    pub fn from(&self) -> &str {
        let _ = &self.ground;
        todo!("the machine fetched from")
    }

    /// How each part fared so far, in the done file's order.
    #[must_use]
    pub fn fared(&self) -> Vec<Fared> {
        todo!("how each part fared")
    }

    /// How each part fares, for whoever asks while this fetches.
    #[must_use]
    pub fn faring(&self) -> Faring {
        todo!("how each part fares")
    }

    /// Gives the part in hand up in `words`: the first that neither
    /// landed nor was refused.
    pub fn given_up(&mut self, words: impl FnOnce(&str) -> String) {
        let _ = words;
        todo!("the part in hand is given up")
    }

    /// Fetches over one stream: asks on `writing` for the session's
    /// parts and lands what the far end says on `reading`, until
    /// every part lies landed, one is given up, or the stream ends.
    /// `heard` is told of each line the far end says.
    pub async fn over(
        &mut self,
        reading: impl AsyncRead + Unpin,
        writing: impl AsyncWrite + Unpin,
        heard: impl FnMut(),
    ) -> Over {
        let _ = (reading, writing, heard);
        todo!("the parts are fetched over one stream")
    }
}
