//! The sending end of a bulk stream: the parts a done file of this
//! machine's own names, sent over one stream after another until
//! each lies landed or one is given up.

use tokio::io::{AsyncRead, AsyncWrite};

use super::ground::Ground;

/// How one part fared, as its sender tells whoever asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fared {
    /// The part's file.
    pub file: String,
    /// How many bytes it holds.
    pub bytes: u64,
    /// How many of them the landing end last said it holds.
    pub sent: u64,
    /// The sum the landing end hashed from its own disk, once the
    /// part lies whole there.
    pub landed: Option<String>,
    /// The words it was given up in, the landing end's or this
    /// end's own.
    pub refused: Option<String>,
}

/// What one stream came to.
#[derive(Debug, PartialEq, Eq)]
pub enum Over {
    /// Every part lies landed.
    Landed,
    /// A part was given up in words, which [`Fared::refused`] holds:
    /// no stream after this one sends more.
    Refused,
    /// The stream ended with parts still to land: the next goes on
    /// from what is staged.
    Ended {
        /// Whether the landing end said it holds more than it did as
        /// the stream began.
        more: bool,
        /// Why, as the stream's read or write said it.
        why: String,
    },
}

/// How each part of a session fares, read by whoever asks while its
/// sender sends.
#[derive(Debug, Clone, Default)]
pub struct Faring(());

impl Faring {
    /// How each part fared so far, in the done file's order.
    #[must_use]
    pub fn now(&self) -> Vec<Fared> {
        todo!("how each part fares")
    }
}

/// A session's parts being sent from this machine to another.
#[derive(Debug)]
pub struct Sending(());

impl Sending {
    /// The parts of `session`'s scratch to send to `to`, as the done
    /// file `ground`'s machine holds in its own handover of `quest`
    /// names them.
    ///
    /// # Errors
    ///
    /// The words nothing is sent in, where this machine holds no
    /// such done file or it names a part that is shaped as none.
    pub fn of(ground: &impl Ground, to: &str, quest: &str, session: &str) -> Result<Self, String> {
        todo!(
            "{} sends {to} the parts of {session} of {quest}",
            ground.here()
        )
    }

    /// The machine sent to.
    #[must_use]
    pub fn to(&self) -> &str {
        todo!("the machine sent to")
    }

    /// How each part fared so far, in the done file's order.
    #[must_use]
    pub fn fared(&self) -> Vec<Fared> {
        todo!("how each part fared")
    }

    /// How each part fares, for whoever asks while this sends.
    #[must_use]
    pub fn faring(&self) -> Faring {
        todo!("how each part fares")
    }

    /// Gives the part in hand up in `words`: the first that neither
    /// landed nor was refused, where a stream could not so much as
    /// be dialled or ended too often.
    pub fn given_up(&mut self, words: impl FnOnce(&str) -> String) {
        let _ = words;
        todo!("the part in hand is given up")
    }

    /// Sends over one stream, `writing` its lines and `reading` the
    /// landing end's answers, each part that hasn't landed, in turn,
    /// until all have, one is given up, or the stream ends. `heard`
    /// is told of each answer as it is read, so whoever dialled the
    /// stream knows from the first that it reached a landing end.
    pub async fn over(
        &mut self,
        reading: impl AsyncRead + Unpin,
        writing: impl AsyncWrite + Unpin,
        heard: impl FnMut(),
    ) -> Over {
        let _ = (reading, writing, heard);
        todo!("the parts are sent over one stream")
    }
}
