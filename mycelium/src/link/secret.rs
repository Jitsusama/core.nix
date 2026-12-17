//! A secret's value on its way to the one command the person
//! approved for it: the other end's frame, handed to this machine's
//! node, and what this end holds a frame of its own node's to.
//!
//! On the person's own machine a session never reaches a secret: it
//! asks, he says yes, and the one command he was shown runs with the
//! value. A room's session asked the same way had its command run at
//! home, where none of the room's work is. So the value crosses,
//! once, from the machine that made the room to the room's node,
//! which runs that command where no session reads the value
//! ([`super::Frame::Secret`]).
//!
//! What an end holds it to. No end of this build sends one; an end
//! says in its hello that it takes one (`secrets`), for the build
//! that does to send it to no end older. It is handed to a node only
//! by an end whose link something proved, never from a worker, and
//! only where what it names is within its bounds
//! ([`crate::wire::Secret::amiss`]); the node judges again. A line
//! that names one and doesn't read is refused in fixed words and
//! never quoted, and each line that held one is overwritten
//! ([`read`], [`crate::hidden`]).

use std::io;

use super::{End, Frame, starts};
use crate::store::Store;
use crate::wire::Secret;

/// Why an end refuses a secret's value the other end sent, each a
/// bit of those it has said in its log while its link stands
/// (`End::said_refused`): the other end is a worker.
const A_WORKERS: u8 = 1;

/// Nothing proved the other end.
const UNPROVED: u8 = 2;

/// What it names is past a bound or can't be what it says.
const AMISS: u8 = 4;

/// This end runs beside no node to hand it to.
const NO_NODE: u8 = 8;

/// The name a line says a secret's value by, as a frame's kind or a
/// handed ask's.
const NAME: &[u8] = b"\"Secret\"";

/// How far into a line its kind is said: a frame opens with it, and
/// an ask handed over a socket says its number first.
const NAMED_WITHIN: usize = 64;

/// Whether `line` names a secret's value where a line says its
/// kind. It errs toward yes: a line taken for one costs an
/// overwrite and, where it doesn't read, its parser's words.
pub(crate) fn named_in(line: &str) -> bool {
    let opens = line.as_bytes();
    let opens = opens.get(..NAMED_WITHIN).unwrap_or(opens);
    opens.windows(NAME.len()).any(|bytes| bytes == NAME)
}

/// What is said of a line that named a secret's value and didn't
/// read: fixed words, since the parser's own may quote the line.
pub(super) fn unread() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "a line that named a secret's value didn't read as one, and is quoted nowhere",
    )
}

/// The frame `line` says, which names a secret's value
/// ([`named_in`]), with the line overwritten whether it read or not.
///
/// # Errors
///
/// Where it doesn't read, in fixed words ([`unread`]).
pub(super) fn read(line: String) -> io::Result<Frame> {
    let frame = serde_json::from_str(&line).map_err(|_| unread());
    crate::hidden::scrub_text(line);
    frame
}

impl<S: Store> End<S> {
    /// Hands the value the other end sent as its ask numbered `ask`,
    /// with the command the person approved for it, to this
    /// machine's node, and answers what the node says.
    ///
    /// It is handed on only from an end that is no worker, since a
    /// value comes from where the person sits; only where something
    /// proved which machine the other end is ([`Self::proved`]), and
    /// more than the name this node dialled did
    /// ([`Self::by_the_word_alone`]): the value runs the one command
    /// the person approved, which is more than a fenced agent's run;
    /// and only where what it names is within its bounds
    /// ([`Secret::amiss`]). The node judges again who hands it the
    /// value and whether that machine made this one. What it gives:
    /// no end that only says a name has this machine run a command,
    /// and the node keeps and runs nothing unbounded. A refusal is
    /// said in this end's own fixed words, the value is let go
    /// overwritten, and the log says each reason once while the link
    /// stands, never anything of what was sent.
    pub(super) fn secret(&mut self, ask: u64, secret: Secret) {
        let here = &self.here;
        let node = if self.worker {
            Err((
                A_WORKERS,
                format!(
                    "{here} takes a secret's value from no worker, only from the machine \
                     that made it"
                ),
            ))
        } else if !self.proved() {
            Err((
                UNPROVED,
                self.unproved(format!(
                    "{here} takes a secret's value only over a link something proved the \
                     other end of, which this one isn't"
                )),
            ))
        } else if self.by_the_word_alone() {
            Err((
                UNPROVED,
                format!(
                    "{here} takes a secret's value only over a link a key or a line of its \
                     SSH file proved the other end of, and the name it dialled is all that \
                     proved this one"
                ),
            ))
        } else if let Some(amiss) = secret.amiss() {
            Err((
                AMISS,
                format!("{here} takes no secret's value sent so: {amiss}"),
            ))
        } else {
            (self.node.clone()).ok_or_else(|| {
                (
                    NO_NODE,
                    format!("{here} is handed a secret's value over no link"),
                )
            })
        };
        let node = match node {
            Ok(node) => node,
            Err((reason, why)) => {
                if self.said_refused.secret & reason == 0 {
                    self.said_refused.secret |= reason;
                    said!(
                        "{} sent a secret's value, refused: {why}; said once a reason while \
                         this link stands",
                        self.other
                    );
                }
                // The link outlives this call, so its loop is there to send it.
                let _ = self.answering.send((ask, Err(why)));
                return;
            }
        };
        let answering = self.answering.clone();
        let from = self.other.clone();
        tokio::spawn(async move {
            let reply = starts::secret(node, from, secret).await;
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }
}
