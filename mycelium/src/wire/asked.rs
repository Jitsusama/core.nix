//! Who asked a start, as the node that counted it says it to the
//! machine it relays the start to and keeps it on the start's line,
//! with whether that node kept a carry the start is the arrival of,
//! and how those words are read.

use serde::{Deserialize, Serialize};

use super::typed::SaidTyped;
use super::typed::is_a_hash;
use super::words::Word;
use super::{Keys, Maker, OrNone, Typed, once, text};

/// Who asked a [`super::Start`], as the node that counted it at its
/// own socket read its asker there: `{"by": "person" | {"cell":
/// ADDRESS}, "at": MILLISECONDS, "words": HASH}`. `by` is the person,
/// or the cell whose session claims the asking process; `at` is when
/// that node counted it; `words` is the SHA-256, in 64 lowercase hex
/// digits, of the words and the link its seed carried as that node
/// received it ([`crate::sprout::seed_hash`]), so a session told who
/// asked can tell whether the seed it was handed is the one that was
/// asked. `words` is left out where the start's command handed its
/// session no seed, which is said only of a cell's start whose asker
/// said the person is behind it; it is never said empty. Where a
/// cell's session asked it as a sprout, or as such a start at the
/// node's own socket, it says beside them how that session's hold
/// stood ([`Asker`]). Where the person's sprout named the surface
/// that asked it and that node proved the word, it says
/// `"surface": WORD` ([`super::Sprout::surface`]). Where a cell's
/// session asked it and that node proved which session that is, it
/// says `"asker": ID`, that session's id. Where that node is a worker
/// machine's from before this, the start a lane it sprouted on a
/// worker machine beside it, and it gave that machine the quest the
/// lane works on its own word, it said `"gives": QUEST`, that quest's
/// id: no node says it now, and it is read of such a node still.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Asked {
    /// Who asked, as the counting node read the asking process.
    pub by: Maker,
    /// When that node counted it, in milliseconds since the epoch.
    pub at: i64,
    /// The hash of its seed's words and link, where its command
    /// handed its session a seed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
    /// Which of the person's surfaces asked it, where the node that
    /// counted the start proved the word its sprout said.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surface: Option<String>,
    /// The asking session's id, as the node that counted the start
    /// proved it, where it proved one: on the wire, `asker`.
    #[serde(rename = "asker", skip_serializing_if = "Option::is_none")]
    pub asking_session: Option<String>,
    /// The quest the node that counted the start gave, on its own
    /// word, to the worker machine beside it that it relays the start
    /// to, where it gave one: the quest the lane works. A node from
    /// before this says it and no node does now; that node's word
    /// and never its asker's, read by the end of a link that hears
    /// a worker machine beside it and by nothing else.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gives: Option<String>,
    /// How the asking session's hold stood as that node counted it,
    /// written among the words above, where that node read it.
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub asker: Option<Box<Asker>>,
}

/// How the hold a start's asker ran in stood as its node counted the
/// start: `"joined": COUNT`, how many terminals were joined to it;
/// `"unjoined_since": TIME`, since when none was, as that hold's
/// record says both ([`crate::hold::Held`]); `"typed"`, what the
/// asking session said the person typed there ([`Typed`]); and
/// `"behind": true`, where that session said the person is behind
/// it. The first two are the node's own reading of a hold it keeps,
/// so a session started by the ask can tell whether a terminal was on
/// its asker when the line it is said to come of was typed. The last
/// two are the asker's word alone and prove nothing by themselves.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Asker {
    /// How many terminals were joined to the asking hold.
    pub joined: u32,
    /// Since when none was, as an RFC 3339 time, where it says one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unjoined_since: Option<String>,
    /// What the asking session said the person typed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub typed: Option<Typed>,
    /// Whether the asking session said the person is behind it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub behind: bool,
}

impl Asker {
    /// It where it could be so: a time that reads as one where it
    /// says one, and what was typed only where that could be so
    /// ([`Typed::fit`]), which costs it that word alone.
    #[must_use]
    pub fn fit(self) -> Option<Self> {
        let timed = |since: &String| since.parse::<jiff::Timestamp>().is_ok();
        let Self {
            joined,
            unjoined_since,
            typed,
            behind,
        } = self;
        unjoined_since.as_ref().is_none_or(timed).then(|| Self {
            joined,
            unjoined_since,
            typed: typed.and_then(Typed::fit),
            behind,
        })
    }
}

impl Asked {
    /// The longest id a session is said by on the wire, in characters.
    pub const SESSION_LONGEST: usize = 64;

    /// Whether `id` is one a session is said by on the wire: lowercase
    /// letters, digits and `-`, [`Self::SESSION_LONGEST`] at most and
    /// never none. Whether a session goes by it is a node's to judge.
    #[must_use]
    pub fn is_a_session(id: &str) -> bool {
        let plain = |each: u8| matches!(each, b'a'..=b'z' | b'0'..=b'9' | b'-');
        (1..=Self::SESSION_LONGEST).contains(&id.len()) && id.bytes().all(plain)
    }

    /// It where it could be so: asked by a cell whose address could be
    /// one or by the person ([`Maker::fit`]), at no time before the
    /// epoch, of words hashed to 64 lowercase hex digits where it
    /// says any, and of none only where its asker said the person is
    /// behind it. A surface is kept only of the person's ask and as
    /// a word one is named by ([`super::Sprout::is_a_surface`]),
    /// which costs it that word alone; so does an asking session,
    /// kept only of a cell's ask and as an id one is said by
    /// ([`Self::is_a_session`]), and a quest given, kept only of a
    /// cell's ask and as a quest's id
    /// ([`crate::share::ledger::is_quest`]).
    #[must_use]
    pub fn fit(self) -> Option<Self> {
        let Self {
            by,
            at,
            words,
            surface,
            asking_session,
            gives,
            asker,
        } = self;
        let by = by.fit()?;
        // How a hold stood is said only of a cell's ask, and which
        // surface asked only of the person's.
        let asker = asker.filter(|_| matches!(by, Maker::Cell(_)));
        let asker = asker.and_then(|asker| asker.fit()).map(Box::new);
        let persons = matches!(by, Maker::Person);
        let surface = surface.filter(|word| persons && super::Sprout::is_a_surface(word));
        let asking_session = asking_session.filter(|id| !persons && Self::is_a_session(id));
        let gives = gives.filter(|id| !persons && crate::share::ledger::is_quest(id));
        let hashed = match &words {
            Some(words) => is_a_hash(words),
            None => asker.as_ref().is_some_and(|asker| asker.behind),
        };
        (hashed && at >= 0).then_some(Self {
            by,
            at,
            words,
            surface,
            asking_session,
            gives,
            asker,
        })
    }

    /// Whether the node that counted it keeps it on its own line of
    /// the start: where it says how a cell's hold stood, which
    /// surface it proved asked or which session it proved asked, so
    /// whoever reads the line can tell which session began another;
    /// and never for who asked alone, which the line says without it.
    #[must_use]
    pub fn kept_by_its_counter(&self) -> bool {
        self.asker.is_some() || self.surface.is_some() || self.asking_session.is_some()
    }

    /// What a start or its line says of who asked it: none where it
    /// says nothing, and none too where what it says isn't one as this
    /// build writes it ([`Self::fit`]), as a later build may write
    /// another, so that costs the start or the line this word alone. A
    /// key this build doesn't know is passed over, and one of its own
    /// said twice makes it none, since two readers would keep either.
    /// How its asker's hold stood ([`Asker`]) is read only where
    /// `joined` is a count said once, and otherwise costs it that
    /// alone, as a surface said twice or as no text costs it that.
    ///
    /// # Errors
    ///
    /// Only where what is said is held by no read at all, as
    /// [`Maker::or_none`] says.
    pub fn or_none<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<Self>, D::Error> {
        Ok(said
            .deserialize_any(OrNone::<AskedSaid>::default())?
            .and_then(Self::fit))
    }
}

/// Who a start's `asked` says asked it, read as [`Maker::or_none`]
/// reads one.
struct SaidBy(Option<Maker>);

impl<'de> Deserialize<'de> for SaidBy {
    fn deserialize<D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        Maker::or_none(said).map(Self)
    }
}

/// What is said of who asked a start ([`Asked::or_none`]): one where
/// `by` and `at` are each said once, as who asks and a whole number,
/// and `words` once, as text, or not at all; with them which
/// surface asked where `surface` is said once, as text; which session
/// asked where `asker` is said once, as text; which quest its node
/// gives where `gives` is said once, as text; and how the asker's
/// hold stood where `joined` is said once, as a count.
#[derive(Default)]
struct AskedSaid {
    by: Vec<Option<Maker>>,
    at: Vec<Option<i64>>,
    words: Vec<Option<String>>,
    surface: Vec<Option<String>>,
    asking_session: Vec<Option<String>>,
    gives: Vec<Option<String>>,
    joined: Vec<Option<u32>>,
    unjoined_since: Vec<Option<String>>,
    typed: Vec<Option<Typed>>,
    behind: Vec<Option<bool>>,
}

impl Keys for AskedSaid {
    type Made = Asked;
    const WHAT: &'static str = "who asked a start";

    fn key<'de, A: serde::de::MapAccess<'de>>(
        &mut self,
        key: &str,
        said: &mut A,
    ) -> Result<(), A::Error> {
        let value = |said: &mut A| said.next_value().map(|Word(word)| word);
        match key {
            "by" => self.by.push(said.next_value::<SaidBy>()?.0),
            "at" => self.at.push(value(said)?.as_i64()),
            "words" => self.words.push(text(value(said)?)),
            "surface" => self.surface.push(text(value(said)?)),
            "asker" => self.asking_session.push(text(value(said)?)),
            "gives" => self.gives.push(text(value(said)?)),
            "joined" => {
                let count = value(said)?.as_u64();
                self.joined
                    .push(count.and_then(|count| u32::try_from(count).ok()));
            }
            "unjoined_since" => self.unjoined_since.push(text(value(said)?)),
            "typed" => self.typed.push(said.next_value::<SaidTyped>()?.0),
            "behind" => self.behind.push(value(said)?.as_bool()),
            _ => drop(value(said)?),
        }
        Ok(())
    }

    fn made(self) -> Option<Asked> {
        let asker = || {
            // Since when none was joined may go unsaid, and costs the
            // hold's standing where it is said twice or as no text.
            let since = self.unjoined_since;
            let unjoined_since = if since.is_empty() {
                None
            } else {
                Some(once(since)?)
            };
            Some(Box::new(Asker {
                joined: once(self.joined)?,
                unjoined_since,
                // Said twice or unfit, it is none and the rest stands.
                typed: once(self.typed),
                behind: once(self.behind).unwrap_or(false),
            }))
        };
        // The seed's hash may go unsaid, and costs the whole where
        // it is said twice or as no text.
        let words = if self.words.is_empty() {
            None
        } else {
            Some(once(self.words)?)
        };
        Some(Asked {
            by: once(self.by)?,
            at: once(self.at)?,
            words,
            // Either said twice or as no text is none and the rest stands.
            surface: once(self.surface),
            asking_session: once(self.asking_session),
            gives: once(self.gives),
            asker: asker(),
        })
    }
}

/// What a [`super::Start`] says of who is behind the session that
/// asks it (`behind`): on the wire `true` where it says the person
/// is, and left out where it says nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "bool", into = "bool")]
pub enum Behind {
    /// Nothing is said, so nobody is known to be behind the asker.
    #[default]
    Nobody,
    /// The person is, by the asking session's own word.
    Person,
}

impl Behind {
    /// Whether it says nothing, so is left off the wire and has no
    /// hold read for it.
    #[must_use]
    pub fn nobody(&self) -> bool {
        *self == Self::Nobody
    }
}

impl From<bool> for Behind {
    fn from(person: bool) -> Self {
        if person { Self::Person } else { Self::Nobody }
    }
}

impl From<Behind> for bool {
    fn from(behind: Behind) -> Self {
        !behind.nobody()
    }
}

/// What a [`super::Start`] says of the carry it is the arrival of
/// (`arrival_kept`), the word of the node that relays it and never
/// its asker's: on the wire `true` where that node kept the carry,
/// and left out where it says nothing. A word of any shape but a
/// boolean is no start at all.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "bool", into = "bool")]
pub enum ArrivalKept {
    /// Nothing is said, so no node is known to have kept a carry
    /// the start is the arrival of.
    #[default]
    Unsaid,
    /// The node relaying the start kept the carry.
    Kept,
}

impl ArrivalKept {
    /// Whether it says the relaying node kept the carry.
    #[must_use]
    pub fn said(self) -> bool {
        self == Self::Kept
    }

    /// Whether it says nothing, so is left off the wire and off the
    /// line a node keeps of the start.
    #[must_use]
    pub fn unsaid(&self) -> bool {
        !self.said()
    }
}

impl From<bool> for ArrivalKept {
    fn from(kept: bool) -> Self {
        if kept { Self::Kept } else { Self::Unsaid }
    }
}

impl From<ArrivalKept> for bool {
    fn from(word: ArrivalKept) -> Self {
        word.said()
    }
}
