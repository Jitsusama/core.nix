//! A document too long for one answer, read a piece an ask and given
//! whole or not at all: half a plan reads as a whole one, so nothing
//! of a read that didn't reach the text's end is printed. Each piece
//! is asked only once the one before it came, never two at once, so
//! one read takes one turn of its node at a time.
//!
//! The node keeps nothing between pieces. Each ask past the first
//! says the hash the first piece gave, and a node that finds the text
//! hashes otherwise sends no piece and says so, ending on the ask that
//! begins again ([`FROM_ITS_START`]); the read then begins again from
//! the text's start by itself, [`BEGUN_AGAIN`] times at the most. An
//! ask told to ask again is asked again after a wait that doubles and
//! is drawn from the process's id and how long the read has run, so
//! readers told so together don't come back together. Every bound
//! here is this command's own, and RETRIES.md says each in its row.

use std::io;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::wire::FROM_ITS_START;

/// The most pieces one beginning of a read takes. The longest text a
/// node sends in pieces comes to ninety-six where every letter of it
/// is written as six, and to twice that at the most, under two
/// hundred, where each second piece ends at a line's end a letter in.
const PIECES_MOST: usize = 256;

/// How long one read has, its waits and its beginnings again among
/// them: looked at before each ask, so a read ends at the most one
/// ask's own wait past it.
const READ_WITHIN: Duration = Duration::from_secs(300);

/// The least an ask told to ask again waits before it is asked again
/// the first time; each time after, for that piece, twice the time
/// before. Each wait is from its least to twice it ([`Pace::waits`]).
const AGAIN_FIRST: Duration = Duration::from_secs(2);

/// How often one piece is asked again after it was told to.
const AGAIN_A_PIECE: u32 = 3;

/// How often a read's asks are asked again in all.
const AGAIN_A_READ: u32 = 12;

/// How often a read begins again from the text's start, told the text
/// was written under it.
const BEGUN_AGAIN: u32 = 2;

/// How a read waits and tells the time: this process's own
/// ([`Clock`]), or a test's.
pub(super) trait Pace {
    /// Waits some time from `least` to twice it, chosen at random.
    fn waits(&mut self, least: Duration);
    /// How long ago the read began.
    fn spent(&self) -> Duration;
}

/// This process's clock, from when a read began.
pub(super) struct Clock(Instant);

impl Clock {
    /// A clock that begins now.
    pub(super) fn now() -> Self {
        Self(Instant::now())
    }
}

impl Pace for Clock {
    fn waits(&mut self, least: Duration) {
        let nanos = self.0.elapsed().as_nanos();
        std::thread::sleep(drawn(least, std::process::id(), nanos));
    }

    fn spent(&self) -> Duration {
        self.0.elapsed()
    }
}

/// How long the process numbered `process` waits where it is to wait
/// `least` at the least, `nanos` nanoseconds into its read: from
/// `least` to twice it and never twice it. No two processes draw
/// alike: the number and the nanoseconds are hashed, and the first
/// four bytes are how many thousandths of `least` are added.
pub(super) fn drawn(least: Duration, process: u32, nanos: u128) -> Duration {
    let both = [u128::from(process).to_le_bytes(), nanos.to_le_bytes()];
    let hashed = blake3::hash(&both.concat());
    let first = hashed.as_bytes().first_chunk::<4>().copied();
    let thousandths = u32::from_le_bytes(first.unwrap_or_default()) % 1000;
    least + least * thousandths / 1000
}

/// The document `name` of the quest `quest` whole, read a piece an
/// ask of `ask`, which is given where the piece begins and the hash
/// the first piece gave, none for the first. The answer is the first
/// piece's, with the text whole where its piece stood, so whoever
/// reads it reads what a document sent whole is answered as. Where
/// the first ask is answered with no piece (the document is short
/// enough by now, or kept), that answer is given as it came.
///
/// # Errors
///
/// When the node asked knows no ask for a piece, in this command's
/// words; when an ask is refused otherwise than to ask again, in the
/// words it came in; when it was told to ask again past
/// [`AGAIN_A_PIECE`] times a piece or [`AGAIN_A_READ`] a read; when
/// the text was written under the read past [`BEGUN_AGAIN`]
/// beginnings again; when the read is not whole within
/// [`READ_WITHIN`]; and when a piece doesn't follow the one before
/// it, or more than [`PIECES_MOST`] come.
pub(super) fn read(
    (quest, name): (&str, &str),
    mut ask: impl FnMut(u64, Option<&str>) -> io::Result<Value>,
    pace: &mut impl Pace,
) -> io::Result<Value> {
    let call = format!("`mycelium hyphae show {quest} {name}` reads it again from its start");
    let no_ask = "no ask mends that: tell your orchestrator, as a finding";
    // How long the text is, as the last piece that came said, through
    // every beginning: what a read that ran out of time says it came to.
    let (mut again, mut begun, mut of) = (0, 0, 0);
    'begun: loop {
        let (mut text, mut first, mut hash) = (String::new(), None, None::<String>);
        for _ in 0..PIECES_MOST {
            let begins = u64::try_from(text.len()).unwrap_or(u64::MAX);
            let mut waited = 0;
            let mut answer = loop {
                if pace.spent() >= READ_WITHIN {
                    return Err(io::Error::other(format!(
                        "{name} of {quest} came to {begins} of {of} bytes in five minutes, so \
                         none of it is printed: {call}"
                    )));
                }
                let error = match ask(begins, hash.as_deref()) {
                    Ok(answer) => break answer,
                    Err(error) => error,
                };
                let why = error.to_string();
                if why.ends_with(FROM_ITS_START) {
                    if begun == BEGUN_AGAIN {
                        return Err(io::Error::other(format!(
                            "{name} of {quest} was written three times while it was read, so \
                             none of it is printed: {call}"
                        )));
                    }
                    begun += 1;
                    continue 'begun;
                }
                if from_before(&why) && first.is_none() {
                    return Err(io::Error::other(older(quest, name)));
                }
                let asks_again = why.trim_end().ends_with("ask again");
                if !asks_again || waited == AGAIN_A_PIECE || again == AGAIN_A_READ {
                    return Err(error);
                }
                pace.waits(AGAIN_FIRST * 2_u32.pow(waited));
                (waited, again) = (waited + 1, again + 1);
            };
            let Some(piece) = follows(&answer, begins, hash.as_deref(), of) else {
                if begins == 0 && answer["document"].get("Piece").is_none() {
                    return Ok(answer);
                }
                return Err(io::Error::other(format!(
                    "the node answered a piece of {name} of {quest} that doesn't follow the one \
                     before it, so none of it is printed, and {no_ask}"
                )));
            };
            text.push_str(piece.text);
            of = piece.of;
            hash.get_or_insert_with(|| piece.hash.to_owned());
            if u64::try_from(text.len()).is_ok_and(|read| read == of) {
                let mut whole = first.unwrap_or_else(|| answer.take());
                whole["document"] = json!({"Said": text});
                return Ok(whole);
            }
            first.get_or_insert_with(|| answer.take());
        }
        return Err(io::Error::other(format!(
            "{name} of {quest} came in more than {PIECES_MOST} pieces, which no document a \
             node sends runs to, so none of it is printed, and {no_ask}"
        )));
    }
}

/// One piece as an answer says it.
struct Said<'a> {
    /// Its text.
    text: &'a str,
    /// How many bytes the whole text is.
    of: u64,
    /// The whole text's hash.
    hash: &'a str,
}

/// The piece `answer` holds, where it holds one that follows what was
/// read: it begins at `begins`, where the piece before ended; it holds
/// some text and none past the text's end; and past the first it says
/// the `hash` and the length `of` the first said.
fn follows<'a>(answer: &'a Value, begins: u64, hash: Option<&str>, of: u64) -> Option<Said<'a>> {
    let piece = answer["document"].get("Piece")?;
    let said = Said {
        text: piece["text"].as_str()?,
        of: piece["of"].as_u64()?,
        hash: piece["hash"].as_str()?,
    };
    let ends = begins.checked_add(u64::try_from(said.text.len()).ok()?)?;
    let follows = piece["begins"].as_u64() == Some(begins)
        && !said.text.is_empty()
        && ends <= said.of
        && hash.is_none_or(|first| first == said.hash && of == said.of);
    follows.then_some(said)
}

/// Whether `why`, a refusal, is that of a node from before a piece
/// was asked for: a node's socket reads the ask as no request, and a
/// worker socket as no ask of its own that says where a piece begins.
fn from_before(why: &str) -> bool {
    why.starts_with("not a request") || why.starts_with(crate::wire::NO_SUCH_ASK)
}

/// What a reader is told where the node asked is from before a
/// document is read in pieces: in this command's words, ending on a
/// read that node answers.
fn older(quest: &str, name: &str) -> String {
    format!(
        "{name} of {quest} is longer than one answer holds, and the node asked is from before \
         a long document was read in pieces, so none of it is printed: `mycelium hyphae show \
         {quest} --open` reads what the quest leaves open"
    )
}
