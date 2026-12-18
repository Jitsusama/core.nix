//! The passing of ways over one link, as each end keeps it for its
//! own machine. Two machines that link say the ways they hold to each
//! other ([`Passing`]), so one made while its maker's machine is out
//! of reach of the others is told to them by whichever it does reach. A
//! machine's own word of its way, said over its own link, replaces
//! what is held, but for the very way the machine that made this
//! one said within three hours, which stays that maker's word
//! ([`MAKERS_WORD_STANDS`]), and only where something held that
//! end to its name before it said one: over a link nothing held,
//! its word keeps alive the very way already held as its own or
//! its maker's, and writes and changes no other
//! ([`Passing::named_ahead`]); a maker kept on an end's own first
//! word is none for this, and a way heard from it stands as it
//! said it ([`Maker::OnItsWord`]). A way passed on is kept only from the machine that
//! made this one or from one that has said its own, only where none
//! is held for its name, and never for that maker's name from
//! another, so no machine's way is written over by another's word.
//! An end let in by a key pinned from a way passed on has said its
//! own only while the way kept is the one that key was pinned from
//! ([`Passing::let_in_by_a_way`]).
//! The time of a way held moves on the word of the end it was heard
//! from alone, so no end keeps another's name on a way
//! ([`Passing::moved`]).
//! A way under the maker's name is let go unsaid, past each refusal
//! said of any name that is judged before a place is found for a
//! way. An end other than the maker's that hasn't said its own way
//! is refused before the name is weighed, so it reads nothing of
//! which machine this one's record names; the silence spares an end
//! that has said its own the one line that would say the name
//! outright, and no more.
//!
//! Long because its tests, over half of it, each stand in for an
//! end that says a way under a name, the maker's among them.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use jiff::{SignedDuration, Timestamp};

use super::ways::{
    AHEAD_AT_MOST, Heard, KEPT_IN, LAPSES_AFTER, MOST_HELD, MOST_SAID, Said, Unkept, Way, fits,
    held_in, keep_one, kept, now,
};
use crate::share::exchange::Places;

/// How much later a way must have been said for it to be said again
/// over a link, and how often a link reads the ways held though
/// nothing seems to have moved: a way's day is kept alive by its own
/// machine saying it, and an hour is small beside a day.
const SAID_AGAIN: SignedDuration = SignedDuration::from_hours(1);

/// How long since the folder of ways last changed before a read of it
/// is taken to have seen all that change, here and where a far end
/// the ways spoke against is judged again: a file's time is told
/// apart no finer than the clock that stamps it ticks.
pub(super) const SETTLES_IN: Duration = Duration::from_secs(2);

/// How many refusals one link keeps, so each is said once: past them a
/// refusal is let go unsaid, since whoever says ways chooses how many
/// differ.
const MOST_REFUSED: usize = 64;

/// How long the time said with a way may be for it to wait as said:
/// no time is written as long, so a longer one waits as none.
const TIME_AT_MOST: usize = 64;

/// How long the maker's name stands on a way it passed on, past the
/// time it last said: three of its hourly sayings ([`SAID_AGAIN`]).
/// The maker says a way on again each hour its machine says it to
/// the maker, so a name older than this stands on no word the maker
/// still says, as where it let the machine go; the way is then its
/// machine's own word, or that of an end that says it as of later
/// ([`Passing::moved`]), and the maker's word of it takes the
/// record back.
const MAKERS_WORD_STANDS: SignedDuration = SignedDuration::from_hours(3);

/// Whether what the machine that made this one says of a way,
/// `since` ago by the time it says, takes the record `held` back:
/// `maker` is the other end, `other` by name, the one end trusted
/// for every name, the record was heard from another, its machine
/// or an end that passed it on, and the maker's word is within
/// [`MAKERS_WORD_STANDS`]. The record is then the maker's at the
/// time it says, though the time held was later.
fn takes_back(maker: &Maker, held: &Heard, other: &str, since: SignedDuration) -> bool {
    matches!(maker, Maker::TheOther) && held.from != other && since < MAKERS_WORD_STANDS
}

/// What a link says where a way to `name` it heard can't be written.
fn cant_be_kept(name: &str, error: &io::Error) -> String {
    format!("its way to {name} can't be kept: {error}")
}

/// Which machine made this one, as a link that hears ways knows it.
#[derive(Debug)]
pub enum Maker {
    /// The other end's machine.
    TheOther,
    /// Another machine, by the name kept of it in a record laid as
    /// this machine was made.
    Another(String),
    /// Another machine, by the name kept of it on an end's own first
    /// word that it made this one, or by a record whose mark of that
    /// couldn't be looked for ([`Places::maker_said_first`]): a machine
    /// beside this one may say that word before its maker does. It
    /// is the maker wherever [`Self::Another`] is, but that an end
    /// nothing held to its name makes no way heard from it its own,
    /// and one the key of a way passed on let in passes no way on
    /// by its word of that end's way ([`Passing::hear`]).
    OnItsWord(String),
    /// None any end has said, or this node keeps no record of one.
    Unknown,
    /// The record of it can't be read, for the reason given.
    Unread(String),
}

impl Maker {
    /// Which machine made this one: the other end's where `made`,
    /// else as the one record of it under `places` says, and whether
    /// that record was laid as this machine was made. A record that
    /// is there and names no machine is one that can't be read.
    #[must_use]
    pub fn kept(made: bool, places: Option<&Places>) -> Self {
        match places.map(Places::maker) {
            _ if made => Self::TheOther,
            _ if places.is_some_and(Places::maker_unfit) => {
                Self::Unread("it names no machine".to_owned())
            }
            Some(Ok(Some(maker))) => {
                let laid =
                    places.is_some_and(|places| matches!(places.maker_said_first(), Ok(false)));
                if laid {
                    Self::Another(maker)
                } else {
                    Self::OnItsWord(maker)
                }
            }
            Some(Ok(None)) | None => Self::Unknown,
            Some(Err(error)) => Self::Unread(error.to_string()),
        }
    }

    /// The name kept of another machine as the one that made this
    /// one, however its record was kept.
    fn another(&self) -> Option<&str> {
        match self {
            Self::Another(made) | Self::OnItsWord(made) => Some(made),
            Self::TheOther | Self::Unknown | Self::Unread(_) => None,
        }
    }
}

/// What the key that let a link's other end in was pinned from, as
/// the passing of ways over that link holds it
/// ([`Passing::let_in_by_a_way`]).
#[derive(Debug)]
enum Pinned {
    /// No way: a hand's key, or this machine's own dial of a line
    /// a hand wrote or of a provider's program.
    ByNone,
    /// A way passed on by a machine the line that let it in doesn't
    /// name ([`Passing::let_in_by_a_way_naming_none`]): no way kept
    /// is known to be the key's, and none is looked for. So is the
    /// place this machine's own dial reached by a line of the file
    /// written from the ways it holds
    /// ([`Passing::dialled_by_a_ways_line`]).
    ByAWay,
    /// A way this machine passed on, which is yet to be found among
    /// the ways kept.
    PassedOn(String),
    /// This way.
    To(Way),
    /// A way no longer kept as that machine's word once the link
    /// could look, that machine being neither the end's own nor
    /// the one that made this one: no way kept is known to be the
    /// key's.
    Gone,
}

/// One link's passing of ways between this machine and the other end's.
#[derive(Debug)]
pub struct Passing {
    /// The folder this machine's ways are kept in.
    folder: PathBuf,
    /// This machine's name.
    machine: String,
    /// The other end's machine, by the link's own name for it.
    other: String,
    /// Whether this machine made the other end's.
    made_it: bool,
    /// Whether something held the other end to the name it goes by
    /// before it said one, as its link's end last told
    /// ([`Self::named_ahead`]): only then does its word of its own
    /// way write a record anew or change the way held.
    named_ahead: bool,
    /// What the key that let the other end in was pinned from,
    /// where the line that let it in says a way passed on, naming
    /// the machine that passed it ([`Self::let_in_by_a_way`]) or
    /// none ([`Self::let_in_by_a_way_naming_none`]).
    pinned: Pinned,
    /// Whether the link's log was told that ways are let go over it.
    let_go: bool,
    /// The way last said to the other end or heard from it for each
    /// machine, with its time, so none is said back or said twice.
    told: BTreeMap<String, (Way, Timestamp)>,
    /// When the folder had last changed as it was last read, and when
    /// that was.
    read: Option<(Option<SystemTime>, Timestamp)>,
    /// What the log was told of ways let go, each once.
    refused: BTreeSet<String>,
    /// What the other end said that waits to be heard
    /// ([`Self::wait`]): while this machine had yet to say what it
    /// declares, where that decides whether they are kept, or while
    /// the ways kept spoke against the other end. Each machine's way
    /// under its name, as last said, the other end's own first, no
    /// more than a node holds.
    waiting: Vec<(String, Said)>,
}

impl Passing {
    /// The passing of ways over a link between `machine`, this one, and
    /// `other`, which this one made where `made_it`; none where this
    /// process's links were told no folder to keep ways in.
    #[must_use]
    pub fn over(machine: &str, other: &str, made_it: bool) -> Option<Self> {
        Some(Self {
            folder: KEPT_IN.get()?.clone(),
            machine: machine.to_owned(),
            other: other.to_owned(),
            made_it,
            named_ahead: false,
            pinned: Pinned::ByNone,
            let_go: false,
            told: BTreeMap::new(),
            read: None,
            refused: BTreeSet::new(),
            waiting: Vec::new(),
        })
    }

    /// Whether this machine made the other end's.
    #[must_use]
    pub const fn made_it(&self) -> bool {
        self.made_it
    }

    /// Tells whether something held the other end to the name it
    /// goes by before it said one, which its link's end knows and
    /// says ahead of each hearing, of ways said or of ways that
    /// waited, since what holds an end may be read anew while its
    /// link stands. Until it is told so, none did.
    pub const fn named_ahead(&mut self, held: bool) {
        self.named_ahead = held;
    }

    /// Tells that the key which let the other end in was pinned
    /// from a way `passer` passed on to this machine, as the line
    /// that let it in says. The key is that way's, so the way kept
    /// under the end's name vouches for it only while it is that
    /// very way ([`Self::vouched`]), whichever machine it is held
    /// as heard from by then: that name moves under a link that
    /// stands, as the maker's word takes a record back or a
    /// machine's own takes it past its maker's silence, and the
    /// way does not. Told once, as the link begins: a key lets a
    /// link in the once, and the way is looked for then
    /// ([`Self::pin`]). A line that names no machine tells of none
    /// ([`Self::let_in_by_a_way_naming_none`]).
    pub fn let_in_by_a_way(&mut self, passer: &str) {
        self.pinned = Pinned::PassedOn(passer.to_owned());
        self.pin(now(), None);
    }

    /// Tells that the key which let the other end in was pinned
    /// from a way passed on to this machine, by a line that names
    /// no machine as having passed it: what wrote such lines before
    /// they named one says the word `1`. No way kept is known to be
    /// that key's, so its end is vouched for by whatever record
    /// stands, as one a hand's key let in is: rooms whose keys were
    /// written so still pass ways on among themselves. It is a
    /// way's key all the same, some machine's word and no hand's,
    /// so a maker kept on an end's own first word vouches for it no
    /// more than for one whose line names its passer
    /// ([`Self::vouched`]): read as no way's key, it was the one
    /// such key that maker's saying of a way still bore out (our
    /// council on the cut, 000067: F56, F67, F71).
    pub fn let_in_by_a_way_naming_none(&mut self) {
        self.pinned = Pinned::ByAWay;
    }

    /// Tells that this machine's own dial reached the other end by
    /// a line of the file written from the ways it holds: the place
    /// dialled is one a way kept gave, so the end is there on the
    /// word of whichever machine said that way and on no hand's,
    /// as one a way's key let in is. A maker kept on an end's own
    /// first word vouches for it no more than for that one
    /// ([`Self::vouched`]), unless something held it to its name
    /// ahead ([`Self::named_ahead`]), which a name no such maker's
    /// way bears out never does: held as a hand's line, the far end
    /// of a line written from such a maker's way had its saying of
    /// that very way borne out by the maker's word (our council on
    /// the cut, 000067: F55, F62, F66, F72; the security desk's row
    /// on a line passed on, 295c125e).
    pub fn dialled_by_a_ways_line(&mut self) {
        self.pinned = Pinned::ByAWay;
    }

    /// Finds the way the other end's key was pinned from, where a
    /// line named its passer and it isn't found yet: the way kept
    /// under the end's name as of `now`, where it is held as heard
    /// from that passer. A key whose line names the end's own
    /// machine, or `maker`, the one that made this one, was pinned
    /// from a word of one of those two, and the record may be the
    /// other's by now with the way as it was, so the way held as
    /// heard from either is that key's. A line naming any other
    /// machine has its way only in a record heard from that
    /// machine: one heard from another since, the machine's own
    /// once something held it, is no way this key was pinned from
    /// (our council 000034: F1, F6, F12). As the link begins no
    /// maker is known, so a way not found then is looked for once
    /// more, as the end first says ways and before any is judged;
    /// not found then either, none is the key's while this link
    /// stands, where the line names such another machine. Where it
    /// names the end's own or its maker, the way is looked for at
    /// each ways said until one is found: a room beside this one
    /// may hold the name on the record as a room long gone links
    /// anew, until the maker's word or the room's own takes it
    /// back, and that key is no less the word of one of those two
    /// for it (our council 000043: F60). A record that is there
    /// and isn't taken, for its reading failed or this machine's
    /// clock is hours behind it, settles nothing: it is looked for
    /// again at the next ways said, as the fault may be gone by
    /// then (our council 000042: F44).
    fn pin(&mut self, now: Timestamp, maker: Option<&Maker>) {
        let Pinned::PassedOn(passer) = &self.pinned else {
            return;
        };
        let near = |name: &str| {
            name == self.other || matches!(maker, Some(Maker::Another(made)) if made == name)
        };
        let held = match kept(&self.folder.join(&self.other), &self.other, now) {
            Ok(held) => held,
            Err(Unkept::Refused(_)) => return,
            Err(Unkept::None | Unkept::Empty | Unkept::NoWay(_) | Unkept::Lapsed(_)) => None,
        };
        let way = held
            .filter(|held| held.from == *passer || (near(passer) && near(&held.from)))
            .map(|held| held.way);
        match way {
            Some(way) => self.pinned = Pinned::To(way),
            None if maker.is_some() && !near(passer) => self.pinned = Pinned::Gone,
            None => {}
        }
    }

    /// Whether the link's log is yet to be told that ways are let go
    /// over it, which it then is; those that waited go with them.
    pub fn lets_go(&mut self) -> bool {
        self.waiting.clear();
        !std::mem::replace(&mut self.let_go, true)
    }

    /// Keeps `said` until this machine says what it declares, or until
    /// the other end is held where the ways kept spoke against it, to
    /// be heard then ([`Self::hear`]) or let go. What waits is what a
    /// saying anew would hold: each machine's way as last said, the
    /// other end's own first, since its own word is what lets those it
    /// passes on be kept, and no more than a node holds, the longest
    /// waiting of the others let go past that. One that is no way, or
    /// is longer than a way's file is read within, is let go here as
    /// it would be once heard, which the log is told, so what waits is
    /// no larger than as many ways are. Answers whether they are the
    /// first that wait, so the link's log is told once of those that
    /// do.
    pub fn wait(&mut self, said: Vec<Said>) -> bool {
        let first = self.waiting.is_empty();
        for Said { way, at } in said {
            let read = if u64::try_from(way.len()).is_ok_and(|bytes| bytes <= MOST_SAID) {
                way.parse::<Way>()
            } else {
                Err(format!(
                    "it is longer than the {MOST_SAID} bytes a way's file is read within"
                ))
            };
            let way = match read {
                Ok(way) => way,
                Err(why) => {
                    self.tell(format!("a way {} said is let go: {why}", self.other));
                    continue;
                }
            };
            let at = if at.len() <= TIME_AT_MOST {
                at
            } else {
                String::new()
            };
            let name = way.machine.clone();
            self.waiting.retain(|(waits, _)| *waits != name);
            let waits = Said {
                way: way.to_string(),
                at,
            };
            if name == self.other {
                self.waiting.insert(0, (name, waits));
            } else {
                self.waiting.push((name, waits));
            }
            if self.waiting.len() > MOST_HELD {
                let longest = usize::from(self.waiting[0].0 == self.other);
                self.waiting.remove(longest);
            }
        }
        first && !self.waiting.is_empty()
    }

    /// Whether any the other end said wait, on what this machine
    /// declares or on the other end being held.
    #[must_use]
    pub const fn waits(&self) -> bool {
        !self.waiting.is_empty()
    }

    /// The ways to say to the other end as of `now`: each this machine
    /// holds, its own first, that the other end neither said nor is the
    /// machine of, and that differs from what was last said or was said
    /// by its machine an hour or more after. To a machine this one
    /// made, only a way held as its own machine's word: that machine
    /// keeps what its maker says as the maker's word, the one end it
    /// trusts for every name, and a way another end passed on to the
    /// maker is that end's word and no more. The folder is read only
    /// where it changed since, or an hour on.
    pub fn say(&mut self, now: Timestamp) -> Vec<Said> {
        let changed = fs::metadata(&self.folder)
            .and_then(|folder| folder.modified())
            .ok();
        if let Some((read, at)) = self.read
            && read == changed
            && now.duration_since(at) < SAID_AGAIN
        {
            return Vec::new();
        }
        // One changed this very moment may change again within what
        // its time can tell apart, so it is read at the next look too.
        let settled = changed
            .is_none_or(|changed| (changed.elapsed()).is_ok_and(|since| since >= SETTLES_IN));
        self.read = settled.then_some((changed, now));
        // What can't be held is the node's to say, and to let go,
        // which keeps them all: a link's lines may go to the log of
        // the machine that dialled it.
        let Ok(mut held) = held_in(&self.folder, None, now, &mut BTreeMap::new()) else {
            return Vec::new();
        };
        held.sort_by_key(|heard| heard.way.machine != self.machine);
        let mut says = Vec::new();
        for heard in held {
            let name = &heard.way.machine;
            let passed_on = heard.from != *name;
            if *name == self.other || heard.from == self.other || (self.made_it && passed_on) {
                continue;
            }
            let said = self.told.get(name).is_some_and(|(way, at)| {
                *way == heard.way && heard.at.duration_since(*at) < SAID_AGAIN
            });
            if !said {
                says.push(Said {
                    way: heard.way.to_string(),
                    at: heard.at.to_string(),
                });
                self.told.insert(name.clone(), (heard.way, heard.at));
            }
        }
        says
    }

    /// Keeps what the other end `said` as of `now`, this machine made
    /// by `maker`, the first as many as a node holds, after what it
    /// said that waited ([`Self::wait`]), and tells the log once of
    /// each way let go.
    pub fn hear(&mut self, said: Vec<Said>, now: Timestamp, maker: &Maker) {
        // Before any word is judged: the end's own may move whom
        // its way is held as heard from. A maker's record that
        // can't be read finds nothing and settles nothing. Nor
        // does a look at which nothing was said and nothing waits:
        // the link reads no record of its maker for one, so what
        // it says of the maker then is no word that there is none,
        // and a way the maker holds would be settled as gone by
        // whichever came first, the look or the end's first ways
        // (our council 000042: F25, F38 and F43).
        if !(said.is_empty() && self.waiting.is_empty()) {
            self.pin(
                now,
                Some(maker).filter(|maker| !matches!(maker, Maker::Unread(_))),
            );
        }
        let waited = std::mem::take(&mut self.waiting);
        let waited = waited.into_iter().map(|(_, said)| said);
        for said in waited.chain(said.into_iter().take(MOST_HELD)) {
            if let Err(why) = self.hear_one(&said, now, maker) {
                self.tell(format!("a way {} said is let go: {why}", self.other));
            }
        }
    }

    /// Tells the log `line` where it wasn't told it over this link,
    /// the first [`MOST_REFUSED`] such lines.
    fn tell(&mut self, line: String) {
        if self.refused.len() < MOST_REFUSED && !self.refused.contains(&line) {
            said!("{line}");
            self.refused.insert(line);
        }
    }

    /// Keeps the one way `said`, or says why it is let go.
    fn hear_one(&mut self, said: &Said, now: Timestamp, maker: &Maker) -> Result<(), String> {
        let way: Way = said.way.parse()?;
        let name = way.machine.clone();
        // This machine's own way is the one it is told, never one heard.
        if name == self.machine {
            return Ok(());
        }
        let file = self.folder.join(&name);
        let written = |error: io::Error| cant_be_kept(&name, &error);
        if name == self.other {
            return self.hear_its_own(way, now, maker);
        }
        if let Maker::Unread(why) = maker {
            return Err(format!(
                "it is a way to {name}, passed on while the maker's record can't be read: {why}"
            ));
        }
        if !matches!(maker, Maker::TheOther) && !self.vouched(now, maker) {
            return Err(format!(
                "it is a way to {name}, and one passed on is kept only from the machine that \
                 made this one or from one that has said its own way over its own link"
            ));
        }
        // The maker's way is its own word alone: what lets keys in by
        // these ways would let in, as the maker, a key said under it.
        // One passed on under its name is let go unsaid, past each
        // refusal said of any name that is judged before a place is
        // found for a way: this end's lines go to the log of the
        // machine that dialled it, and one for this name alone told
        // that machine which the record holds, by the names it tried.
        // An end other than the maker's that isn't vouched is
        // refused before this whatever other machine's name it says.
        // One that is still reads which name it is, by what is kept,
        // counted and dated under every other, and by a way too long
        // to keep, refused by name under every other but where its
        // line alone ran past the bound as it waited (PROTOCOL.md,
        // `Ways`).
        let makers = (maker.another()).is_some_and(|by| by.eq_ignore_ascii_case(&name));
        if matches!(maker, Maker::Unknown) {
            self.tell(format!(
                "{} passes ways on while no machine is kept as the one that made this one",
                self.other
            ));
        }
        let at: Timestamp = (said.at.parse())
            .map_err(|_| format!("its way to {name} says no time its machine said it"))?;
        if at.duration_since(now) > AHEAD_AT_MOST {
            return Err(format!(
                "its way to {name} is said from more than an hour to come"
            ));
        }
        if now.duration_since(at) > LAPSES_AFTER {
            return Ok(());
        }
        let held = match kept(&file, &name, now) {
            Ok(held) => held,
            // A file of no bytes is no record, and bytes that are no
            // way lapse a day after they were written: what is said
            // is kept over either as over none, whether or not a
            // node is there to remove it.
            Err(Unkept::None | Unkept::Empty | Unkept::Lapsed(_)) => None,
            Err(Unkept::NoWay(why) | Unkept::Refused(why)) => {
                return Err(format!("the way held to {name} stands unread: {why}"));
            }
        };
        match held {
            Some(held) if held.way != way => Err(format!(
                "its way to {name} differs from the one held, heard from {}",
                held.from
            )),
            // Under the maker's name nothing is kept, held or not, its
            // time least of all. It is noted as told all the same
            // where one is held, at the later of the time said and
            // the time held. Where none is held, the note already
            // made under the name stands where a file would under
            // another's: with none, or one a day old, the way is
            // noted under the record's own letters with a place
            // left, where it is one a file would hold, as one too
            // long to keep is refused under another's and leaves
            // neither file nor note; one for another way is left as
            // it is. And a note for the same way keeps the later of
            // its time and this one, held or not. Where the folder
            // can't be written the two part: another's way is
            // refused and no note laid, and this one is noted,
            // nothing being written for it.
            held if makers => {
                let own = maker.another().is_some_and(|by| by == name);
                let before = (self.told.get(&name))
                    .filter(|(_, noted)| now.duration_since(*noted) <= LAPSES_AFTER);
                let noted = match (held, before) {
                    (Some(held), _) => Some(at.max(held.at)),
                    (None, Some((told, _))) => (*told == way).then_some(at),
                    (None, None) => (own && self.has_place() && self.fits(&way, at)).then_some(at),
                };
                let same = before.and_then(|(told, noted)| (*told == way).then_some(*noted));
                if let Some(at) = noted {
                    let at = same.map_or(at, |noted| at.max(noted));
                    self.told.insert(name.clone(), (way, at));
                }
                Ok(())
            }
            // The maker's word of the very way held as heard from
            // another takes the record back ([`MAKERS_WORD_STANDS`]).
            Some(held) if takes_back(maker, &held, &self.other, now.duration_since(at)) => {
                self.told.insert(name.clone(), (way.clone(), at));
                let from = self.other.clone();
                keep_one(&file, &Heard { way, from, at }).map_err(written)
            }
            Some(held) => {
                self.told.insert(name.clone(), (way, at.max(held.at)));
                if let Some(moved) = self.moved(held, at, now) {
                    keep_one(&file, &moved).map_err(written)?;
                }
                Ok(())
            }
            None => {
                if !self.has_place() {
                    return Err(format!(
                        "its way to {name} is one more than the {MOST_HELD} a node holds"
                    ));
                }
                let heard = Heard {
                    way: way.clone(),
                    from: self.other.clone(),
                    at,
                };
                // Noted once it is kept, so one that isn't leaves
                // no note. A way not kept here and kept later from
                // another end is then said to this one as any it
                // never said.
                keep_one(&file, &heard).map_err(written)?;
                self.told.insert(name, (way, at));
                Ok(())
            }
        }
    }

    /// The record to keep in place of `held` once this link's end
    /// has said the same way as of `at`, heard as of `now`; none
    /// where the record stands as it is. A later time moves the time
    /// of a way heard from this very end. Of a way heard from
    /// another it moves nothing while the time held is under
    /// [`MAKERS_WORD_STANDS`] old, so no end keeps another's name on
    /// a way by saying it as of later: a name stands on its own
    /// end's sayings alone. Past that the record is this end's, at
    /// the time it says, so no way lapses for the silence of the
    /// end it was first heard from.
    fn moved(&self, held: Heard, at: Timestamp, now: Timestamp) -> Option<Heard> {
        let its_own = held.from == self.other;
        let aged = now.duration_since(held.at) >= MAKERS_WORD_STANDS;
        let from = self.other.clone();
        (at > held.at && (its_own || aged)).then_some(Heard { from, at, ..held })
    }

    /// Keeps `way`, the other end's machine's own word of its own
    /// way, as of `now`, when it was heard: under its own name,
    /// unless the record stands as its maker's
    /// ([`Self::stands_as_its_makers`]), which is left as it is. It
    /// is noted as said over this link either way. Where nothing
    /// held the other end to its name before it said one
    /// ([`Self::named_ahead`]) that name is its hello's word and no
    /// more, so its word writes no record anew and changes no way
    /// held: it is kept only where the very way already stands as
    /// its machine's own word or its maker's
    /// ([`Self::stands_already`]), and else let go, the log told
    /// why ([`Self::let_go`]). A way kept as
    /// heard from its own machine is one a maker says on to each
    /// machine it made, which keeps it as its maker's word
    /// ([`Self::say`]), so an end first to say a name, or let in by
    /// a key from a way it passed on itself, had that name's way
    /// said on as the maker's (the owner's ruling on our council
    /// 000027, 10 December 2026).
    fn hear_its_own(&mut self, way: Way, now: Timestamp, maker: &Maker) -> Result<(), String> {
        let name = self.other.clone();
        self.told.insert(name.clone(), (way.clone(), now));
        if self.stands_as_its_makers(&way, now, maker) {
            return Ok(());
        }
        let file = self.folder.join(&name);
        if !self.named_ahead && !self.stands_already(&way, now, maker) {
            return Err(self.let_go());
        }
        let heard = Heard {
            way,
            from: name.clone(),
            at: now,
        };
        keep_one(&file, &heard).map_err(|error| cant_be_kept(&name, &error))
    }

    /// Why the other end's own word of its way, said over a link
    /// nothing held to its name, is let go
    /// ([`Self::hear_its_own`]). The words say which maker's word
    /// such a way is kept as, one a record laid as this machine was
    /// made names: said as «its maker's», they read false beside a
    /// way held as heard from a maker kept on an end's own first
    /// word (our council on the first-word maker, 000052: F2, F14,
    /// F18). They name neither the machine the record holds nor its
    /// mark, whatever the way is held as: an end's lines go to the
    /// log of the machine that dialled it, so over a link dialled
    /// in the end let go reads them, and words that named either
    /// told an end nothing held to its name which machine this one
    /// keeps as its maker and on what, which no other line says to
    /// it (our council on these words, 000054: F1, F13, F18).
    fn let_go(&self) -> String {
        let name = &self.other;
        format!(
            "it is {name}'s own, and a machine's own word of its way, said over a link \
             nothing held to its name before it said one, keeps only the very way already \
             held as its own word, or as the word of the maker a record laid as this \
             machine was made names"
        )
    }

    /// Whether the folder of ways lists fewer entries than the ways a
    /// node may hold, one that can't be listed counting as none, so
    /// one more may be kept.
    fn has_place(&self) -> bool {
        fs::read_dir(&self.folder).map_or(0, Iterator::count) < MOST_HELD
    }

    /// Whether `way`, said by this link's end as of `at`, is one a file
    /// would hold: no longer, as heard, than a way's file is read within.
    fn fits(&self, way: &Way, at: Timestamp) -> bool {
        let heard = Heard {
            way: way.clone(),
            from: self.other.clone(),
            at,
        };
        fits(&heard.to_string())
    }

    /// Whether the way kept for the other end's machine as of `now`
    /// stands as the word of `maker`, the machine that made this
    /// one: it is `way`, the very one that machine says now, it was
    /// heard from that maker, by the record's letters as they are,
    /// and the maker said it less than [`MAKERS_WORD_STANDS`] ago.
    /// Such a record is left as it is, name and time, by its
    /// machine's own word: what reads whom a way was heard from, as
    /// what lets its key in does, goes on reading the maker, and
    /// only the maker's saying keeps its name there. Past that, or
    /// where the machine says another way, the record is its
    /// machine's own as of now, so a way never lapses for the
    /// maker's silence, but over a link nothing held to its name
    /// where that maker was kept on an end's own first word
    /// ([`Self::stands_already`]).
    fn stands_as_its_makers(&self, way: &Way, now: Timestamp, maker: &Maker) -> bool {
        let Some(made) = maker.another() else {
            return false;
        };
        let file = self.folder.join(&self.other);
        kept(&file, &self.other, now).is_ok_and(|held| {
            held.is_some_and(|held| {
                held.way == *way
                    && held.from == *made
                    && now.duration_since(held.at) < MAKERS_WORD_STANDS
            })
        })
    }

    /// Whether `way`, the other end's own, is the very one held for
    /// its machine as of `now`, as heard from that machine or from
    /// `maker`, the machine that made this one by a record laid as
    /// it was made: what the word of an end nothing held to its name
    /// may still keep alive ([`Self::hear_its_own`]). A way heard
    /// from a maker kept on an end's own first word
    /// ([`Maker::OnItsWord`]) is not: a room first to say that word
    /// passed a way on under another's name, and the far end of the
    /// line written from it, by saying that very way, had it stand
    /// as the named machine's own, which bore out the name its file
    /// gave the line (our council on the weighing again, 000050: F2,
    /// F7, F18). It then takes no name and changes
    /// no way, so no two machines that kept each other by their own
    /// word lapse for their maker's silence (the owner's order,
    /// 81ea86fd, 10 December 2026). A way held as heard from any
    /// other end is that end's word, and stands as it was heard.
    /// The file is read here and written after, by a caller that
    /// trusts it to stand still between the two: another link's
    /// word that lands between them is written over, as any two
    /// links' words of one name are, the later standing.
    fn stands_already(&self, way: &Way, now: Timestamp, maker: &Maker) -> bool {
        let Ok(Some(held)) = kept(&self.folder.join(&self.other), &self.other, now) else {
            return false;
        };
        let makers = matches!(maker, Maker::Another(made) if *made == held.from);
        held.way == *way && (held.from == self.other || makers)
    }

    /// Whether the other end's machine has said its own way over its own
    /// link with this machine, and that way stands as of `now`: the
    /// way kept for it was heard from it, or from `maker`, the
    /// machine that made this one by a record laid as it was made,
    /// and is the one it said over this link
    /// ([`Self::stands_as_its_makers`]). A way heard from a maker
    /// kept on an end's own first word ([`Maker::OnItsWord`])
    /// vouches for no end that the key of a way passed on let in
    /// ([`Self::let_in_by_a_way`]), unless something held it to
    /// its name before it said a way ([`Self::named_ahead`]): a
    /// room first to say that word passed a way on under another's
    /// name, and the end its key let in, by saying that very way,
    /// passed on ways under any name not held (our council 000054:
    /// F11; the owner's ruling, bf130797, 10 December 2026). So it
    /// is for an end this machine's own dial reached by a line of
    /// the file written from the ways it holds, at a place a way
    /// kept gave ([`Self::dialled_by_a_ways_line`]). Any other end
    /// is reached by a hand's key or by this machine's own dial of
    /// a hand's line, at a place whoever wrote that line chose,
    /// whatever such a maker says of its way: cut too, it passed
    /// nothing on for as long as that maker kept saying its way,
    /// and a room that dials its siblings kept nothing they said
    /// of others (our council 000062: F1, F8, F14, F19; the gate
    /// of each wider cut, red by two cases of a dialled room).
    /// Where the key that let the end in was pinned from a way its
    /// line names the passer of, and nothing else held it to its name
    /// ([`Self::named_ahead`]), the way kept vouches for it only
    /// while it is the very way that key was pinned from
    /// ([`Self::pin`]): a link the key let in outlives the record,
    /// and a way kept since under the name, the machine's own once
    /// something held it, is no word of the end this key let in
    /// (our council 000034: F1, F6, F12). Whom that way is held as
    /// heard from may move meanwhile, and the end is the same
    /// machine through it (our council 000039: F1, F8, F16, F20).
    fn vouched(&self, now: Timestamp, maker: &Maker) -> bool {
        let Ok(Some(held)) = kept(&self.folder.join(&self.other), &self.other, now) else {
            return false;
        };
        let its_keys = match &self.pinned {
            Pinned::ByNone | Pinned::ByAWay => true,
            Pinned::To(way) => *way == held.way,
            Pinned::PassedOn(_) | Pinned::Gone => false,
        };
        if !self.named_ahead && !its_keys {
            return false;
        }
        let by_a_ways_key = !self.named_ahead && !matches!(self.pinned, Pinned::ByNone);
        if held.from == self.other {
            return true;
        }
        let said = (self.told.get(&self.other)).is_some_and(|(way, _)| *way == held.way);
        let makers = match maker {
            Maker::Another(made) => *made == held.from,
            Maker::OnItsWord(made) => !by_a_ways_key && *made == held.from,
            Maker::TheOther | Maker::Unknown | Maker::Unread(_) => false,
        };
        said && makers
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A way to `machine`, as its one line reads.
    fn way(machine: &str) -> Way {
        format!("{machine} 192.0.2.7 ssh-ed25519 AAAA ssh-ed25519 BBBB")
            .parse()
            .expect("a way")
    }

    /// Keeps `name`'s way in `folder` as heard from `from` at `at`.
    fn holds(folder: &std::path::Path, name: &str, from: &str, at: Timestamp) {
        let heard = Heard {
            way: way(name),
            from: from.to_owned(),
            at,
        };
        keep_one(&folder.join(name), &heard).expect("the way is kept");
    }

    /// Kestrel's passing of the ways kept in `folder` over a link
    /// with osprey, one held to that name before it said one,
    /// nothing said over it yet.
    fn with_osprey(folder: &std::path::Path) -> Passing {
        Passing {
            folder: folder.to_owned(),
            machine: "kestrel".to_owned(),
            other: "osprey".to_owned(),
            made_it: false,
            named_ahead: true,
            pinned: Pinned::ByNone,
            let_go: false,
            told: BTreeMap::new(),
            read: None,
            refused: BTreeSet::new(),
            waiting: Vec::new(),
        }
    }

    /// `name`'s way as an end says it, dated `at`.
    fn says(name: &str, at: Timestamp) -> Said {
        Said {
            way: way(name).to_string(),
            at: at.to_string(),
        }
    }

    // Council 000047 (F2, F6, F10, F15), 8 December 2026: the
    // maker's name in other letters is judged as the maker's. Where
    // no file is held under such letters, as here, a note of what
    // was told under each would grow with what an end says and be
    // read by nothing. None is made: the way is let go, noted
    // nowhere.
    #[test]
    fn a_way_under_the_makers_name_in_other_letters_none_is_held_under_is_noted_nowhere() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let said = now - SignedDuration::from_mins(1);
        holds(dir.path(), "osprey", "osprey", said);
        let mut passing = with_osprey(dir.path());
        passing.hear(
            vec![says("SKIFF", said), says("Skiff", said), says("tern", said)],
            now,
            &Maker::Another("skiff".to_owned()),
        );
        assert_eq!(
            passing.told.keys().collect::<Vec<_>>(),
            vec!["tern"],
            "tern's is noted as told, and nothing under the maker's name in other letters"
        );
    }

    // Council 000047 (F3, F5, F14, F17): where a node holds all it
    // may, a way none is held for, said first then, is kept under
    // no name, and noted as told under none, the maker's among
    // them: each is said to the end that said it once its own
    // machine says it, where its name is among those a passing
    // reads.
    #[test]
    fn a_way_said_first_that_none_is_held_for_is_noted_under_no_name_where_no_more_are_held() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let said = now - SignedDuration::from_mins(1);
        // Osprey's own way, and as many more as fill the folder, each
        // heard from osprey, so none of them is said to it, and named
        // to be read after skiff's and tern's.
        holds(dir.path(), "osprey", "osprey", said);
        for wren in 1..MOST_HELD {
            holds(dir.path(), &format!("wren{wren}"), "osprey", said);
        }
        let mut passing = with_osprey(dir.path());
        passing.hear(
            vec![says("skiff", said), says("tern", said)],
            now,
            &Maker::Another("skiff".to_owned()),
        );
        assert!(passing.told.is_empty(), "neither is noted as told");
        // Skiff and tern then say those ways as their own word, each
        // over its own link, which keeps them whatever is held.
        for name in ["skiff", "tern"] {
            holds(dir.path(), name, name, said);
        }
        let mut said_back = passing.say(now);
        said_back.sort_by(|one, other| one.way.cmp(&other.way));
        assert_eq!(
            said_back,
            vec![says("skiff", said), says("tern", said)],
            "both are said to the end that said them"
        );
    }

    // Council 000018 (F7), 8 December 2026: a way an end said back as
    // it is held was said to it again where its name is the maker's
    // and, this machine's own aside, under no other, so the frame
    // that answered an end that had said back every way it learnt,
    // before this end said any, told it which name the record holds.
    #[test]
    fn a_way_said_back_under_the_makers_name_is_said_again_no_more_than_any_other() {
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let said = now - SignedDuration::from_mins(1);
        let maker = Maker::Another("skiff".to_owned());
        // Said back as of the time it is held, and as of two hours
        // before, which is noted as told at the time held.
        for before in [SignedDuration::ZERO, SignedDuration::from_hours(2)] {
            let dir = tempfile::tempdir().expect("a temporary folder");
            // Kestrel holds skiff's way by skiff's own word, tern's as
            // skiff passed it on and osprey's by osprey's own word.
            for (name, from) in [("skiff", "skiff"), ("tern", "skiff"), ("osprey", "osprey")] {
                holds(dir.path(), name, from, said);
            }
            assert_eq!(
                with_osprey(dir.path()).say(now).len(),
                2,
                "skiff's and tern's are said to an end that said neither back"
            );
            let mut passing = with_osprey(dir.path());
            passing.hear(
                vec![
                    says("osprey", said),
                    says("skiff", said - before),
                    says("tern", said - before),
                ],
                now,
                &maker,
            );
            assert_eq!(
                passing.say(now),
                Vec::new(),
                "none said back as of {before:?} before is said again, the maker's among them"
            );
        }
    }

    /// What `passing` says as of `now`, in the order of its lines.
    fn said_by(passing: &mut Passing, now: Timestamp) -> Vec<Said> {
        let mut said = passing.say(now);
        said.sort_by(|one, other| one.way.cmp(&other.way));
        said
    }

    // Council 000047 (F1, F7, F8, F11): and it is noted as of the
    // later of the time said and the time held, as any other is, so
    // it is said to that end again by the one rule: not while its
    // machine has said it less than an hour after the time noted,
    // and once it has said it an hour after.
    #[test]
    fn a_way_said_back_under_the_makers_name_is_said_again_an_hour_after_the_time_said() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let held = now - SignedDuration::from_hours(3);
        for (name, from) in [("skiff", "skiff"), ("tern", "skiff"), ("osprey", "osprey")] {
            holds(dir.path(), name, from, held);
        }
        // Osprey says each back as of an hour after the time held.
        let said = held + SignedDuration::from_hours(1);
        let mut passing = with_osprey(dir.path());
        passing.hear(
            vec![
                says("osprey", held),
                says("skiff", said),
                says("tern", said),
            ],
            now,
            &Maker::Another("skiff".to_owned()),
        );
        // Skiff and tern each say their own way half an hour after
        // that, over their own links, and then half an hour on.
        let sooner = said + SignedDuration::from_mins(30);
        for name in ["skiff", "tern"] {
            holds(dir.path(), name, name, sooner);
        }
        assert_eq!(
            said_by(&mut passing, now),
            Vec::new(),
            "neither is said again half an hour after the time it was said back"
        );
        let an_hour_on = said + SignedDuration::from_hours(1);
        for name in ["skiff", "tern"] {
            holds(dir.path(), name, name, an_hour_on);
        }
        assert_eq!(
            said_by(&mut passing, now),
            vec![says("skiff", an_hour_on), says("tern", an_hour_on)],
            "and both are an hour after it, the maker's among them"
        );
    }

    // Council 000048 (F1, F8), 8 December 2026: said back a second
    // time, as of before the time held, each stays noted at the
    // later time it was said back, the maker's as another's, whose
    // file holds that time.
    #[test]
    fn a_makers_way_said_back_twice_stays_noted_at_the_later_time() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let held = now - SignedDuration::from_hours(3);
        for (name, from) in [("skiff", "skiff"), ("tern", "skiff"), ("osprey", "osprey")] {
            holds(dir.path(), name, from, held);
        }
        let maker = Maker::Another("skiff".to_owned());
        let said = held + SignedDuration::from_hours(1);
        let mut passing = with_osprey(dir.path());
        passing.hear(
            vec![
                says("osprey", held),
                says("skiff", said),
                says("tern", said),
            ],
            now,
            &maker,
        );
        let earlier = held - SignedDuration::from_hours(1);
        passing.hear(
            vec![says("skiff", earlier), says("tern", earlier)],
            now,
            &maker,
        );
        let sooner = said + SignedDuration::from_mins(30);
        for name in ["skiff", "tern"] {
            holds(dir.path(), name, name, sooner);
        }
        assert_eq!(
            said_by(&mut passing, now),
            Vec::new(),
            "neither is said again half an hour after the later time it was said back"
        );
    }

    /// Another way to `name` than [`way`] gives, as an end says it,
    /// dated `at`.
    fn says_another(name: &str, at: Timestamp) -> Said {
        let another: Way = format!("{name} 192.0.2.9 ssh-ed25519 AAAA ssh-ed25519 BBBB")
            .parse()
            .expect("a way");
        Said {
            way: another.to_string(),
            at: at.to_string(),
        }
    }

    // Council 000048 (F1): where none is held, a second way said
    // under a name leaves the note of the first as it is: under
    // another's name it is refused as one that differs from the way
    // just kept, and under the maker's it is let go.
    #[test]
    fn a_second_way_under_the_makers_name_while_none_is_held_leaves_the_firsts_note() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let said = now - SignedDuration::from_hours(2);
        holds(dir.path(), "osprey", "osprey", said);
        let mut passing = with_osprey(dir.path());
        passing.hear(
            vec![
                says("skiff", said),
                says_another("skiff", said),
                says("tern", said),
                says_another("tern", said),
            ],
            now,
            &Maker::Another("skiff".to_owned()),
        );
        // Skiff and tern then say the first of those ways as their
        // own word, each over its own link.
        for name in ["skiff", "tern"] {
            holds(dir.path(), name, name, said);
        }
        assert_eq!(
            passing.say(now),
            Vec::new(),
            "neither is said back to the end that said it first, the maker's among them"
        );
    }

    // And a note a day old, as a way kept that long would have
    // lapsed, stands in the way of no other way said after it.
    #[test]
    fn a_note_under_the_makers_name_a_day_old_gives_way_to_another_way_said() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let maker = Maker::Another("skiff".to_owned());
        holds(dir.path(), "osprey", "osprey", now);
        let mut passing = with_osprey(dir.path());
        passing.hear(vec![says("skiff", now), says("tern", now)], now, &maker);
        // A day and an hour on, tern's file has lapsed, and osprey,
        // its own way said anew, says another way under each name.
        let later = now + SignedDuration::from_hours(25);
        holds(dir.path(), "osprey", "osprey", later);
        passing.hear(
            vec![says_another("skiff", later), says_another("tern", later)],
            later,
            &maker,
        );
        // Skiff and tern then say that other way as their own word.
        for name in ["skiff", "tern"] {
            let heard = Heard {
                way: says_another(name, later).way.parse().expect("a way"),
                from: name.to_owned(),
                at: later,
            };
            keep_one(&dir.path().join(name), &heard).expect("the way is kept");
        }
        assert_eq!(
            passing.say(later),
            Vec::new(),
            "neither is said back to the end that said it, the maker's among them"
        );
    }

    /// A folder nothing can be written in, for as long as this stands.
    struct Unwritable(PathBuf);

    impl Unwritable {
        fn new(folder: &std::path::Path) -> Self {
            use std::os::unix::fs::PermissionsExt as _;
            let mode = fs::Permissions::from_mode(0o500);
            fs::set_permissions(folder, mode).expect("the folder's mode");
            assert!(
                fs::File::create(folder.join("probe")).is_err(),
                "the folder takes a file all the same, as it does of root"
            );
            Self(folder.to_owned())
        }
    }

    impl Drop for Unwritable {
        fn drop(&mut self) {
            use std::os::unix::fs::PermissionsExt as _;
            let mode = fs::Permissions::from_mode(0o700);
            let _ = fs::set_permissions(&self.0, mode);
        }
    }

    // Council 000055 (F2, F9, F14), 8 December 2026: a way under
    // the maker's name is noted and nothing written for it, so it
    // is noted where the folder of ways can't be written too.
    #[test]
    fn a_way_under_the_makers_name_is_noted_where_the_folder_cannot_be_written() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let said = now - SignedDuration::from_hours(2);
        holds(dir.path(), "osprey", "osprey", said);
        let mut passing = with_osprey(dir.path());
        let unwritable = Unwritable::new(dir.path());
        passing.hear(
            vec![says("skiff", said)],
            now,
            &Maker::Another("skiff".to_owned()),
        );
        drop(unwritable);
        let noted: Vec<_> = passing.told.keys().collect();
        assert_eq!(noted, ["skiff"], "noted as told under the maker's name");
    }

    /// A way to `name` that reads as one and is, as its file would
    /// hold it heard from osprey at `at`, `past` bytes longer than a
    /// way's file is read within, as an end says it, dated `at`.
    fn says_one_past(name: &str, at: Timestamp, past: usize) -> Said {
        let kind = format!("k{}", "a".repeat(1023));
        let one = |last: usize| -> Way {
            let (key, last) = ("A".repeat(1024), "A".repeat(last));
            format!("{name} 192.0.2.7 {kind} {key} {kind} {last}")
                .parse()
                .expect("a way")
        };
        let held = |way: Way| {
            let heard = Heard {
                way,
                from: "osprey".to_owned(),
                at,
            };
            heard.to_string().len()
        };
        let most = usize::try_from(MOST_SAID).expect("a length");
        let way = one(1 + most + past - held(one(1)));
        Said {
            way: way.to_string(),
            at: at.to_string(),
        }
    }

    // Council 000053 (F2, F5, F10, F12), 8 December 2026: the bound
    // is on a way as its file holds it, with who it was heard from
    // and when. One as long as that to the byte, said first under a
    // name none is held for, is kept under another's name and noted
    // under the maker's, so a way said next that differs is left
    // under both, and each is said to that end once its own machine
    // says the other way.
    #[test]
    fn a_way_as_long_as_a_file_holds_stands_before_a_later_way_under_every_name() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let said = now - SignedDuration::from_hours(2);
        holds(dir.path(), "osprey", "osprey", said);
        let mut passing = with_osprey(dir.path());
        passing.hear(
            vec![
                says_one_past("skiff", said, 0),
                says("skiff", said),
                says_one_past("tern", said, 0),
                says("tern", said),
            ],
            now,
            &Maker::Another("skiff".to_owned()),
        );
        // Skiff and tern then say the second of those ways as their
        // own word, each over its own link.
        for name in ["skiff", "tern"] {
            holds(dir.path(), name, name, said);
        }
        assert_eq!(
            said_by(&mut passing, now),
            vec![says("skiff", said), says("tern", said)],
            "each is said back to the end that said another way first, the maker's among them"
        );
    }

    // Council 000050 (F1), 8 December 2026: a way one byte too long
    // to keep, said first while none is held, stands in the way of
    // no way said after it. Under another's name it is refused and
    // no file stands, so the way said next is kept and noted; under
    // the maker's its note stood, and the way said next was left as
    // one that differs, so the maker's alone was said back.
    #[test]
    fn a_way_too_long_to_keep_stands_in_no_later_ways_way_under_the_makers_name() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let said = now - SignedDuration::from_hours(2);
        holds(dir.path(), "osprey", "osprey", said);
        let mut passing = with_osprey(dir.path());
        passing.hear(
            vec![
                says_one_past("skiff", said, 1),
                says("skiff", said),
                says_one_past("tern", said, 1),
                says("tern", said),
            ],
            now,
            &Maker::Another("skiff".to_owned()),
        );
        // Skiff and tern then say the second of those ways as their
        // own word, each over its own link.
        for name in ["skiff", "tern"] {
            holds(dir.path(), name, name, said);
        }
        assert_eq!(
            passing.say(now),
            Vec::new(),
            "neither is said back to the end that said it, the maker's among them"
        );
    }

    // Council 000053 (F1, F4, F8, F9, F11): nor is a note left for
    // it under any name. Under another's one was laid before the
    // way was found too long: one more for each name an end made
    // up, held as long as the link and read by nothing.
    #[test]
    fn a_way_too_long_to_keep_is_noted_under_no_name() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let said = now - SignedDuration::from_hours(2);
        holds(dir.path(), "osprey", "osprey", said);
        let mut passing = with_osprey(dir.path());
        passing.hear(
            vec![
                says_one_past("skiff", said, 1),
                says_one_past("tern", said, 1),
            ],
            now,
            &Maker::Another("skiff".to_owned()),
        );
        let noted: Vec<_> = passing.told.keys().collect();
        assert!(noted.is_empty(), "noted as told under {noted:?}");
    }

    // Council 000055 (F3, F8, F10, F15), 8 December 2026: a way is
    // measured as its file would hold it, with the time its end
    // said, which an end may say to a part of a second. One too
    // long by that part alone is noted under no name either.
    #[test]
    fn a_way_too_long_by_the_length_of_its_time_is_noted_under_no_name() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let said = now - SignedDuration::from_hours(2);
        holds(dir.path(), "osprey", "osprey", said);
        let at = said + SignedDuration::from_nanos(1);
        assert!(
            at.to_string().len() > now.to_string().len(),
            "a time longer as it is written than a whole second's"
        );
        let mut passing = with_osprey(dir.path());
        passing.hear(
            vec![says_one_past("skiff", at, 1), says_one_past("tern", at, 1)],
            now,
            &Maker::Another("skiff".to_owned()),
        );
        let noted: Vec<_> = passing.told.keys().collect();
        assert!(noted.is_empty(), "noted as told under {noted:?}");
    }

    // Council 000055 (F2, F9, F14): nor is a note left under
    // another's name for a way the folder couldn't keep, whatever
    // kept it from being written: here, a folder nothing can be
    // written in.
    #[test]
    fn a_way_the_folder_cannot_keep_is_noted_under_no_other_name() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let said = now - SignedDuration::from_hours(2);
        holds(dir.path(), "osprey", "osprey", said);
        let mut passing = with_osprey(dir.path());
        let unwritable = Unwritable::new(dir.path());
        passing.hear(
            vec![says("tern", said)],
            now,
            &Maker::Another("skiff".to_owned()),
        );
        drop(unwritable);
        let noted: Vec<_> = passing.told.keys().collect();
        assert!(noted.is_empty(), "noted as told under {noted:?}");
    }

    // Council 000045 (F3), 8 December 2026: the same where none was
    // held under the maker's name as the end said it.
    #[test]
    fn a_way_said_under_the_makers_name_while_none_is_held_is_said_back_no_more_than_any_other() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let said = now - SignedDuration::from_hours(2);
        holds(dir.path(), "osprey", "osprey", said);
        let mut passing = with_osprey(dir.path());
        passing.hear(
            vec![says("skiff", said), says("tern", said)],
            now,
            &Maker::Another("skiff".to_owned()),
        );
        // Skiff and tern then say those ways as their own word, each
        // over its own link.
        for name in ["skiff", "tern"] {
            holds(dir.path(), name, name, said);
        }
        assert_eq!(
            with_osprey(dir.path()).say(now).len(),
            2,
            "both are said to an end that said neither"
        );
        assert_eq!(
            passing.say(now),
            Vec::new(),
            "neither is said back to the end that said it, the maker's among them"
        );
        // And each says it again an hour after.
        let an_hour_on = said + SignedDuration::from_hours(1);
        for name in ["skiff", "tern"] {
            holds(dir.path(), name, name, an_hour_on);
        }
        assert_eq!(
            said_by(&mut passing, now),
            vec![says("skiff", an_hour_on), says("tern", an_hour_on)],
            "and both are, an hour after the time each was said"
        );
    }

    /// Whom the way kept for `name` in `folder` was heard from, and
    /// the way, as of `now`.
    fn passer(folder: &std::path::Path, name: &str, now: Timestamp) -> (String, Way) {
        let held = kept(&folder.join(name), name, now);
        let held = held.ok().flatten().expect("a way is kept");
        (held.from, held.way)
    }

    // The owner's seat, 10 December 2026 (448f2113): what lets a
    // room beside this one in by the way kept for it names the
    // machine that way was heard from, and a room's node is heard
    // in its own voice only where that machine is the one that made
    // this one. A room said its own way over its own link as soon
    // as it linked, and that word wrote the maker's out as whom the
    // way was heard from, though the way was the very one the maker
    // passed on.
    #[test]
    fn a_way_the_maker_passed_on_is_still_the_makers_word_once_its_machine_says_it_too() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let said = now - SignedDuration::from_hours(2);
        holds(dir.path(), "osprey", "heron", said);
        let mut passing = with_osprey(dir.path());
        let maker = Maker::Another("heron".to_owned());
        passing.hear(vec![says("osprey", now)], now, &maker);
        assert_eq!(
            passer(dir.path(), "osprey", now),
            ("heron".to_owned(), way("osprey")),
            "the way is kept as heard from the machine that made this one"
        );
        let held = kept(&dir.path().join("osprey"), "osprey", now);
        assert_eq!(
            held.ok().flatten().map(|held| held.at),
            Some(said),
            "and its time is the maker's still, which a room's own word doesn't move"
        );
    }

    /// Kestrel's passing of the ways kept in `folder` over a link
    /// with `other`, nothing said over it yet.
    fn linked_with(folder: &std::path::Path, other: &str) -> Passing {
        Passing {
            other: other.to_owned(),
            ..with_osprey(folder)
        }
    }

    /// When the way kept for `name` in `folder` was said, as of `now`.
    fn dated(folder: &std::path::Path, name: &str, now: Timestamp) -> Timestamp {
        let held = kept(&folder.join(name), name, now);
        held.ok().flatten().expect("a way is kept").at
    }

    // The security desk's read of that change (d637e20a), the same
    // day, ruled by the owner's seat (3af5169c): each time a room
    // said its own way the record stayed the maker's as of now, so
    // the maker's name never aged while the room talked, though the
    // maker may have let the room go. The maker says a way on again
    // each hour its machine says it to the maker, so its name stands
    // three hours past its last word and no longer; past that the
    // room's own word takes the record, so the way never lapses for
    // the maker's silence.
    #[test]
    fn the_makers_word_of_a_way_stands_three_hours_and_then_its_machines_own_takes_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let maker = Maker::Another("heron".to_owned());
        let turns = now - SignedDuration::from_hours(3);
        let just_under = turns + SignedDuration::from_secs(1);
        holds(dir.path(), "osprey", "heron", just_under);
        let mut passing = with_osprey(dir.path());
        passing.hear(vec![says("osprey", now)], now, &maker);
        assert_eq!(
            (
                passer(dir.path(), "osprey", now).0,
                dated(dir.path(), "osprey", now)
            ),
            ("heron".to_owned(), just_under),
            "a second under three hours, the record is the maker's, name and time"
        );
        holds(dir.path(), "osprey", "heron", turns);
        let mut passing = with_osprey(dir.path());
        passing.hear(vec![says("osprey", now)], now, &maker);
        assert_eq!(
            (
                passer(dir.path(), "osprey", now).0,
                dated(dir.path(), "osprey", now)
            ),
            ("osprey".to_owned(), now),
            "at three hours its machine's own word takes it, as of now"
        );
    }

    // And so that the name comes back when the maker does: the
    // maker is the one end trusted for that name, so its word of the
    // very way held as the machine's own takes the record back, at
    // the time the maker says.
    #[test]
    fn the_makers_word_of_the_very_way_held_as_its_machines_own_takes_the_record_back() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        holds(
            dir.path(),
            "osprey",
            "osprey",
            now - SignedDuration::from_mins(10),
        );
        let said = now - SignedDuration::from_mins(40);
        let mut passing = linked_with(dir.path(), "heron");
        passing.hear(vec![says("osprey", said)], now, &Maker::TheOther);
        assert_eq!(
            passer(dir.path(), "osprey", now),
            ("heron".to_owned(), way("osprey")),
            "the way is kept as heard from the maker"
        );
        assert_eq!(
            dated(dir.path(), "osprey", now),
            said,
            "at the time the maker says, though its machine's own word was later"
        );
    }

    // Pinned beside it: a machine that says another way than the
    // one the maker passed on is its own passer, since no maker
    // said that way; and the maker's word is the only one that
    // stands so, another machine's is written over as before.
    #[test]
    fn a_way_its_machine_says_otherwise_or_no_maker_passed_on_is_its_machines_own_word() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let said = now - SignedDuration::from_hours(2);
        let maker = Maker::Another("heron".to_owned());
        holds(dir.path(), "osprey", "heron", said);
        let mut passing = with_osprey(dir.path());
        passing.hear(vec![says_another("osprey", now)], now, &maker);
        let (from, kept_way) = passer(dir.path(), "osprey", now);
        assert_eq!(
            from, "osprey",
            "another way than the maker's is its own word"
        );
        assert_ne!(kept_way, way("osprey"), "and it is the way kept");
        holds(dir.path(), "osprey", "gull", said);
        let mut passing = with_osprey(dir.path());
        passing.hear(vec![says("osprey", now)], now, &maker);
        assert_eq!(
            passer(dir.path(), "osprey", now).0,
            "osprey",
            "a way another machine than the maker passed on is written over"
        );
    }

    // And a machine whose way the maker passed on passes ways on
    // once it has said its own over this link, as before, and not
    // until then.
    #[test]
    fn a_machine_whose_way_the_maker_passed_on_passes_ways_on_once_it_says_its_own() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let said = now - SignedDuration::from_hours(2);
        let maker = Maker::Another("heron".to_owned());
        holds(dir.path(), "osprey", "heron", said);
        let mut passing = with_osprey(dir.path());
        passing.hear(vec![says("tern", now)], now, &maker);
        assert!(
            !dir.path().join("tern").exists(),
            "one that has not said its own way passes none on"
        );
        passing.hear(vec![says("osprey", now), says("tern", now)], now, &maker);
        assert_eq!(
            passer(dir.path(), "tern", now).0,
            "osprey",
            "once it has, a way it passes on is kept as heard from it"
        );
    }

    // Pinned beside them: a maker's word three hours old takes no
    // record back, since its name would stand on no word it still
    // says; and no end's but the maker's does, whatever it passes
    // on.
    #[test]
    fn no_word_but_the_makers_within_three_hours_takes_a_machines_own_record_back() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let own = now - SignedDuration::from_mins(10);
        holds(dir.path(), "osprey", "osprey", own);
        let mut passing = linked_with(dir.path(), "heron");
        let stale = now - SignedDuration::from_hours(3);
        passing.hear(vec![says("osprey", stale)], now, &Maker::TheOther);
        assert_eq!(
            (
                passer(dir.path(), "osprey", now).0,
                dated(dir.path(), "osprey", now)
            ),
            ("osprey".to_owned(), own),
            "the maker's word three hours old leaves the record its machine's"
        );
        // Tern has said its own way over its own link, so it passes
        // ways on, and heron made this machine.
        holds(dir.path(), "tern", "tern", own);
        let mut passing = linked_with(dir.path(), "tern");
        let later = now - SignedDuration::from_mins(5);
        let maker = Maker::Another("heron".to_owned());
        passing.hear(vec![says("osprey", later)], now, &maker);
        assert_eq!(
            (
                passer(dir.path(), "osprey", now).0,
                dated(dir.path(), "osprey", now)
            ),
            ("osprey".to_owned(), own),
            "another end's later word leaves it as it is, name and time"
        );
    }

    /// Kestrel's passing over a link with tern, which has said its
    /// own way over it as of `now`, so it passes ways on.
    fn with_tern_vouched(folder: &std::path::Path, now: Timestamp) -> Passing {
        holds(folder, "tern", "tern", now - SignedDuration::from_mins(10));
        linked_with(folder, "tern")
    }

    // Our council on the maker's word standing three hours (000024,
    // G1, G5, G10) and the security desk (ba27e63a), 10 December
    // 2026: the same way said as of later by ANY end that passes
    // ways on moved a record's time and kept its name, so a room
    // beside this one kept the maker's name on a way for as long as
    // it said the way, though the maker had let that machine go. A
    // record's time now moves on the word of the end it was heard
    // from alone: another end's leaves a record under three hours
    // old as it is.
    #[test]
    fn another_ends_later_word_leaves_a_record_under_three_hours_old_as_it_is() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let second = SignedDuration::from_secs(1);
        let said = now - SignedDuration::from_hours(3) + second;
        holds(dir.path(), "osprey", "heron", said);
        let mut passing = with_tern_vouched(dir.path(), now);
        let later = now - SignedDuration::from_mins(5);
        let maker = Maker::Another("heron".to_owned());
        passing.hear(vec![says("osprey", later)], now, &maker);
        assert_eq!(
            (
                passer(dir.path(), "osprey", now).0,
                dated(dir.path(), "osprey", now)
            ),
            ("heron".to_owned(), said),
            "the maker's name stands at the maker's time, a second short of three hours"
        );
    }

    // And so that no way lapses for the silence of the end it was
    // first heard from, nor flaps as its day runs out: once the time
    // held is three hours old, another end's later word takes the
    // record as that end's own, at the time it says. The name it was
    // heard under goes with its time, so none outlives three hours
    // of its own end's silence.
    #[test]
    fn another_ends_later_word_takes_a_record_three_hours_old_as_its_own() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        holds(
            dir.path(),
            "osprey",
            "heron",
            now - SignedDuration::from_hours(3),
        );
        let mut passing = with_tern_vouched(dir.path(), now);
        let later = now - SignedDuration::from_mins(5);
        let maker = Maker::Another("heron".to_owned());
        passing.hear(vec![says("osprey", later)], now, &maker);
        assert_eq!(
            (
                passer(dir.path(), "osprey", now).0,
                dated(dir.path(), "osprey", now)
            ),
            ("tern".to_owned(), later),
            "the way is kept as heard from the end that says it now"
        );
    }

    // The maker is the one end trusted for every name, so its word
    // takes back a record another end's word holds as it does one
    // its machine's own word holds: else a machine that said a way first,
    // or took it while the maker was silent, would keep the maker's name
    // off it for as long as it went on saying it.
    #[test]
    fn the_makers_word_takes_back_a_record_heard_from_another_end() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        holds(
            dir.path(),
            "osprey",
            "tern",
            now - SignedDuration::from_mins(10),
        );
        let said = now - SignedDuration::from_mins(40);
        let mut passing = linked_with(dir.path(), "heron");
        passing.hear(vec![says("osprey", said)], now, &Maker::TheOther);
        assert_eq!(
            (
                passer(dir.path(), "osprey", now).0,
                dated(dir.path(), "osprey", now)
            ),
            ("heron".to_owned(), said),
            "the way is kept as heard from the maker, at the time the maker says"
        );
    }

    // Pinned beside them: the end a way was heard from moves its
    // time by its own later word, as before; no earlier word moves
    // a record, though it is three hours old; and the maker's word
    // three hours old takes no record back from another end.
    #[test]
    fn a_ways_source_moves_its_time_and_no_earlier_or_stale_word_moves_a_record() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let hour = SignedDuration::from_hours(1);
        let maker = Maker::Another("heron".to_owned());
        holds(dir.path(), "osprey", "tern", now - hour);
        holds(dir.path(), "gull", "heron", now - hour * 4);
        let mut passing = with_tern_vouched(dir.path(), now);
        let later = now - SignedDuration::from_mins(5);
        let said = vec![says("osprey", later), says("gull", now - hour * 5)];
        passing.hear(said, now, &maker);
        assert_eq!(
            (
                passer(dir.path(), "osprey", now).0,
                dated(dir.path(), "osprey", now)
            ),
            ("tern".to_owned(), later),
            "the end a way was heard from moves its time"
        );
        assert_eq!(
            (
                passer(dir.path(), "gull", now).0,
                dated(dir.path(), "gull", now)
            ),
            ("heron".to_owned(), now - hour * 4),
            "an earlier word leaves a record four hours old as it is"
        );
        let mut passing = linked_with(dir.path(), "heron");
        let stale = vec![says("osprey", now - hour * 3)];
        passing.hear(stale, now, &Maker::TheOther);
        assert_eq!(
            (
                passer(dir.path(), "osprey", now).0,
                dated(dir.path(), "osprey", now)
            ),
            ("tern".to_owned(), later),
            "the maker's word three hours old takes no record back"
        );
    }

    /// Kestrel's passing over a link with osprey, which it made.
    fn with_osprey_it_made(folder: &std::path::Path) -> Passing {
        Passing {
            made_it: true,
            ..with_osprey(folder)
        }
    }

    // Our council on the maker's word standing three hours (000024,
    // G11), ruled by the owner's seat (20692036), 10 December 2026:
    // a machine that made others said on to them every way it held,
    // those another end had passed on to it among them. A machine it
    // made keeps what its maker says as the maker's word, the one
    // end it trusts for every name, so a room's word of a name the
    // maker held no way for came back to the rooms beside it under
    // the maker's name. A way the maker only passed on is no word of
    // its own: to a machine it made it says a way only as that way's
    // own machine said it.
    #[test]
    fn a_machine_says_on_to_one_it_made_only_what_a_ways_own_machine_said() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let said = now - SignedDuration::from_hours(1);
        holds(dir.path(), "tern", "tern", said);
        holds(dir.path(), "gull", "tern", said);
        let mut passing = with_osprey_it_made(dir.path());
        assert_eq!(
            passing.say(now),
            vec![says("tern", said)],
            "the way tern passed on is said on to no machine this one made"
        );
    }

    // Pinned beside it: to an end this machine did not make, a machine
    // beside it or the machine that made it, every way held is said
    // on as before, whoever it was heard from but that end.
    #[test]
    fn a_machine_says_on_every_way_it_holds_to_an_end_it_did_not_make() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let said = now - SignedDuration::from_hours(1);
        holds(dir.path(), "tern", "tern", said);
        holds(dir.path(), "gull", "tern", said);
        let mut passing = with_osprey(dir.path());
        assert_eq!(
            passing.say(now),
            vec![says("gull", said), says("tern", said)],
            "a way passed on is said on to an end this machine did not make"
        );
    }

    // Our council on the maker staying a way's passer (000023, F7,
    // F19): a way held as the maker's word vouches for its machine
    // only where it is the very way that machine said over this
    // link, so one the record holds otherwise since vouches for
    // none.
    #[test]
    fn a_way_held_as_the_makers_that_its_machine_said_otherwise_vouches_for_none() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let said = now - SignedDuration::from_hours(1);
        let maker = Maker::Another("heron".to_owned());
        holds(dir.path(), "osprey", "heron", said);
        let mut passing = with_osprey(dir.path());
        passing.hear(vec![says("osprey", now)], now, &maker);
        // The record then holds another way, as the maker's word.
        let another: Way = says_another("osprey", now).way.parse().expect("a way");
        let heard = Heard {
            way: another,
            from: "heron".to_owned(),
            at: said,
        };
        keep_one(&dir.path().join("osprey"), &heard).expect("the way is kept");
        passing.hear(vec![says("tern", now)], now, &maker);
        assert!(
            !dir.path().join("tern").exists(),
            "it passes none on while the way held is not the one it said"
        );
    }

    /// Kestrel's passing of the ways kept in `folder` over a link
    /// with osprey that nothing held to that name before it said
    /// one, nothing said over it yet.
    fn with_osprey_unheld(folder: &std::path::Path) -> Passing {
        Passing {
            named_ahead: false,
            ..with_osprey(folder)
        }
    }

    /// Whom the way kept for osprey in `folder` was heard from,
    /// which way it is and when it was said, as of `now`; none
    /// where none is kept.
    fn record(folder: &std::path::Path, now: Timestamp) -> Option<(String, Way, Timestamp)> {
        let held = kept(&folder.join("osprey"), "osprey", now);
        let held = held.ok().flatten()?;
        Some((held.from, held.way, held.at))
    }

    // Our council on the link nothing held (000031: F22, F29, F36,
    // F46), 10 December 2026: every test of a machine's own word
    // ran over a link held to its name ahead, so the rule for one
    // nothing held stood on the tests through the binary alone.
    // Pinned here, each beside the code it proves. Where none is
    // held such a word writes no record, whichever machine made
    // this one, and the log is told so once a link.
    #[test]
    fn an_unheld_ends_own_word_writes_no_record_where_none_is_held() {
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let makers = [
            Maker::Unknown,
            Maker::TheOther,
            Maker::Another("heron".to_owned()),
            Maker::OnItsWord("heron".to_owned()),
            Maker::Unread("it names no machine".to_owned()),
        ];
        for maker in makers {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let before = crate::lines::said().len();
            let mut passing = with_osprey_unheld(dir.path());
            passing.hear(vec![says("osprey", now)], now, &maker);
            passing.hear(vec![says("osprey", now)], now, &maker);
            assert!(
                !dir.path().join("osprey").exists(),
                "no record is written on the word of an end nothing held, made by {maker:?}"
            );
            // The lines said, since what the link keeps of them holds
            // each once however often it is said.
            let said = crate::lines::said();
            let told = said.iter().skip(before);
            let told: Vec<_> = told.filter(|line| line.contains("osprey's own")).collect();
            assert_eq!(told.len(), 1, "and the log is told so once: {told:?}");
        }
    }

    // And it changes no way held: the very way must already stand.
    // Without that an end first to say a name over a line could
    // move the way kept under it to its own address and keys.
    #[test]
    fn an_unheld_ends_own_word_of_another_way_changes_no_way_held() {
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let maker = Maker::Another("heron".to_owned());
        let lately = now - SignedDuration::from_hours(1);
        let long_ago = now - SignedDuration::from_hours(4);
        for (from, at) in [("osprey", lately), ("heron", lately), ("heron", long_ago)] {
            let dir = tempfile::tempdir().expect("a temporary folder");
            holds(dir.path(), "osprey", from, at);
            let mut passing = with_osprey_unheld(dir.path());
            passing.hear(vec![says_another("osprey", now)], now, &maker);
            assert_eq!(
                record(dir.path(), now),
                Some((from.to_owned(), way("osprey"), at)),
                "the way held as heard from {from} stands, way, name and time"
            );
        }
    }

    // The very way already held as its machine's own word, or as
    // its maker's, is kept alive by it, so no two machines that
    // kept each other by their own word lapse for their maker's
    // silence: the record is its machine's own as of now, but for
    // one the maker said within three hours, which stays the
    // maker's as over a link held ahead.
    #[test]
    fn an_unheld_ends_own_word_keeps_the_very_way_held_as_its_own_or_its_makers() {
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let maker = Maker::Another("heron".to_owned());
        let lately = now - SignedDuration::from_hours(1);
        let long_ago = now - SignedDuration::from_hours(4);
        let stands = [
            ("osprey", lately, ("osprey", now)),
            ("heron", long_ago, ("osprey", now)),
            ("heron", lately, ("heron", lately)),
        ];
        for (from, at, (then_from, then_at)) in stands {
            let dir = tempfile::tempdir().expect("a temporary folder");
            holds(dir.path(), "osprey", from, at);
            let mut passing = with_osprey_unheld(dir.path());
            passing.hear(vec![says("osprey", now)], now, &maker);
            assert_eq!(
                record(dir.path(), now),
                Some((then_from.to_owned(), way("osprey"), then_at)),
                "the very way held as heard from {from} at {at}"
            );
        }
    }

    // A maker kept on an end's own first word is no laid one. The
    // very way held as heard from it stays its word, name and time,
    // on the word of an end nothing held, however long ago it said
    // it, where a laid maker's past three hours becomes the
    // machine's own. The way held as the machine's own is kept
    // alive as ever, and an end held to its name ahead takes the
    // record as its own. No test beside the code built such a
    // maker (our council on the first-word maker, 000052: F3, F6,
    // F15, F22).
    #[test]
    fn an_unheld_ends_own_word_takes_no_way_heard_from_a_first_word_maker() {
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let maker = Maker::OnItsWord("heron".to_owned());
        let lately = now - SignedDuration::from_hours(1);
        let long_ago = now - SignedDuration::from_hours(4);
        let stands = [
            ("osprey", lately, ("osprey", now)),
            ("heron", long_ago, ("heron", long_ago)),
            ("heron", lately, ("heron", lately)),
        ];
        for (from, at, (then_from, then_at)) in stands {
            let dir = tempfile::tempdir().expect("a temporary folder");
            holds(dir.path(), "osprey", from, at);
            let mut passing = with_osprey_unheld(dir.path());
            passing.hear(vec![says("osprey", now)], now, &maker);
            assert_eq!(
                record(dir.path(), now),
                Some((then_from.to_owned(), way("osprey"), then_at)),
                "the very way held as heard from {from} at {at}"
            );
        }
        let dir = tempfile::tempdir().expect("a temporary folder");
        holds(dir.path(), "osprey", "heron", long_ago);
        let mut passing = with_osprey(dir.path());
        passing.hear(vec![says("osprey", now)], now, &maker);
        assert_eq!(
            record(dir.path(), now),
            Some(("osprey".to_owned(), way("osprey"), now)),
            "an end held to its name ahead takes the record as its own"
        );
    }

    // What such an end passes on stood on one case through the
    // binary (our council on the cut, 000062: F3, F10, F23). An end
    // nothing held to its name, let in by the key of a way the
    // maker passed on, whose very way is held as heard from a
    // maker kept on an end's first word, passes no way on; held as
    // heard from a maker laid as this machine was made, it does.
    #[test]
    fn an_end_a_ways_key_let_in_passes_ways_on_by_a_laid_makers_word_of_its_way_alone() {
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let lately = now - SignedDuration::from_hours(1);
        let makers = [
            (Maker::OnItsWord("heron".to_owned()), false),
            (Maker::Another("heron".to_owned()), true),
        ];
        for (maker, passes) in makers {
            let dir = tempfile::tempdir().expect("a temporary folder");
            holds(dir.path(), "osprey", "heron", lately);
            let mut passing = with_osprey_unheld(dir.path());
            passing.let_in_by_a_way("heron");
            passing.hear(vec![says("osprey", now), says("tern", now)], now, &maker);
            assert_eq!(
                dir.path().join("tern").exists(),
                passes,
                "a way an end a way's key let in passed on, its own held as heard from {maker:?}"
            );
        }
    }

    // What the cut must spare (our council on it, 000062: F1, F8,
    // F14, F19): an end something held to its name before it said
    // one, a hand's key or this machine's own dial of a line that
    // names it, is that machine by more than a first-word maker's
    // word of its way. While that maker keeps saying the way the
    // record stays the maker's, and the end passes ways on all the
    // same.
    #[test]
    fn an_end_held_to_its_name_passes_ways_on_though_a_first_word_maker_says_its_way() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let lately = now - SignedDuration::from_hours(1);
        let maker = Maker::OnItsWord("heron".to_owned());
        holds(dir.path(), "osprey", "heron", lately);
        let mut passing = with_osprey(dir.path());
        passing.hear(vec![says("osprey", now), says("tern", now)], now, &maker);
        assert_eq!(
            record(dir.path(), now),
            Some(("heron".to_owned(), way("osprey"), lately)),
            "the record stays the maker's while it keeps saying the way"
        );
        assert!(
            dir.path().join("tern").exists(),
            "a way an end held to its name ahead passed on is let go"
        );
    }

    // And an end no way's key let in, though nothing held it to
    // its name ahead: the far end of this machine's own dial of a
    // line its file names nothing for. The place it is reached at
    // is the word of whoever wrote the line, not the maker's, so
    // the machine that dials passes on what the machine it dialled says
    // once the maker has said that machine's way, however the maker's
    // record was kept. The cut as narrowed to ends held ahead took it, and
    // the same two cases of a dialled machine went red at its gate a second
    // time.
    #[test]
    fn an_end_no_ways_key_let_in_passes_ways_on_though_a_first_word_maker_says_its_way() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let lately = now - SignedDuration::from_hours(1);
        let maker = Maker::OnItsWord("heron".to_owned());
        holds(dir.path(), "osprey", "heron", lately);
        let mut passing = with_osprey_unheld(dir.path());
        passing.hear(vec![says("osprey", now), says("tern", now)], now, &maker);
        assert_eq!(
            record(dir.path(), now),
            Some(("heron".to_owned(), way("osprey"), lately)),
            "the record stays the maker's: an end nothing held writes none over it"
        );
        assert!(
            dir.path().join("tern").exists(),
            "a way an end no way's key let in passed on is let go"
        );
    }

    // The word let go for a first-word maker was let go with the
    // words any other is: that it «keeps only the very way already
    // held as its own word or its maker's», where the way on disk
    // IS held as heard from the machine `made-by` names (000052:
    // F2, F14, F18). The words say which maker counts. They name
    // neither the machine the record holds nor its mark: an end's
    // lines go to the log of the machine that dialled it, so over
    // a link dialled in the end let go reads them, and a line that
    // named either told an end nothing held to its name which
    // machine this one keeps as its maker, and on what (our
    // council on these words, 000054: F1, F13, F18).
    #[test]
    fn an_unheld_ends_word_let_go_for_a_first_word_maker_names_no_maker_nor_mark() {
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let maker = Maker::OnItsWord("heron".to_owned());
        let long_ago = now - SignedDuration::from_hours(4);
        let dir = tempfile::tempdir().expect("a temporary folder");
        holds(dir.path(), "osprey", "heron", long_ago);
        let mut passing = with_osprey_unheld(dir.path());
        passing.hear(vec![says("osprey", now)], now, &maker);
        let told = passing.refused.iter();
        let told: Vec<_> = told.filter(|line| line.contains("osprey's own")).collect();
        assert!(
            told.iter().any(|line| {
                line.contains(
                    "or as the word of the maker a record laid as this machine was made names",
                )
            }),
            "the log is told which maker's word such a way is kept as: {told:?}"
        );
        assert!(
            !told
                .iter()
                .any(|line| line.contains("heron") || line.contains("made-by")),
            "a line the end let go may read names the maker kept, or its mark: {told:?}"
        );
    }

    // A way held as heard from any other end is that end's word:
    // the word of an end nothing held leaves it as it was heard,
    // where one held to its name ahead takes it as its own.
    #[test]
    fn an_unheld_ends_own_word_leaves_a_way_another_end_said_as_it_was_heard() {
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let long_ago = now - SignedDuration::from_hours(4);
        let heard = Some(("tern".to_owned(), way("osprey"), long_ago));
        for maker in [Maker::Unknown, Maker::Another("heron".to_owned())] {
            let dir = tempfile::tempdir().expect("a temporary folder");
            holds(dir.path(), "osprey", "tern", long_ago);
            let mut passing = with_osprey_unheld(dir.path());
            passing.hear(vec![says("osprey", now)], now, &maker);
            assert_eq!(
                record(dir.path(), now),
                heard,
                "tern's word of the way stands, this machine made by {maker:?}"
            );
            let mut passing = with_osprey(dir.path());
            passing.hear(vec![says("osprey", now)], now, &maker);
            assert_eq!(
                record(dir.path(), now),
                Some(("osprey".to_owned(), way("osprey"), now)),
                "and an end held to its name ahead takes the record as its own"
            );
        }
    }

    // A record that can't be read, or one a day old, is none held:
    // the word of an end nothing held mends neither, and the file
    // stands as it was, where one held to its name ahead writes it
    // anew (000031: F42, a cost the change took knowingly).
    #[test]
    fn an_unheld_ends_own_word_mends_no_record_unread_or_a_day_old() {
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let maker = Maker::Another("heron".to_owned());
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("osprey");
        fs::write(&file, "no way at all\n").expect("the file is written");
        let mut passing = with_osprey_unheld(dir.path());
        passing.hear(vec![says("osprey", now)], now, &maker);
        assert_eq!(
            fs::read_to_string(&file).ok().as_deref(),
            Some("no way at all\n"),
            "a record that can't be read stands as it was"
        );
        let lapsed = now - LAPSES_AFTER - SignedDuration::from_secs(1);
        holds(dir.path(), "osprey", "osprey", lapsed);
        let stale = fs::read_to_string(&file).expect("the file is read");
        let mut passing = with_osprey_unheld(dir.path());
        passing.hear(vec![says("osprey", now)], now, &maker);
        assert_eq!(
            fs::read_to_string(&file).ok(),
            Some(stale),
            "and one a day old is written no later"
        );
        let mut passing = with_osprey(dir.path());
        passing.hear(vec![says("osprey", now)], now, &maker);
        assert_eq!(
            record(dir.path(), now),
            Some(("osprey".to_owned(), way("osprey"), now)),
            "an end held to its name ahead writes it anew"
        );
    }

    // Where none is held for its name, an end whose own word was let
    // go has no way that stands, so a way it passes on is kept no
    // more than its own. No more than that is pinned here: the
    // machine that made this one is believed of every name, held
    // to its own or not (our council 000034, F18).
    #[test]
    fn an_unheld_end_none_is_held_for_that_made_no_machine_here_passes_no_way_on() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let maker = Maker::Another("heron".to_owned());
        let mut passing = with_osprey_unheld(dir.path());
        passing.hear(vec![says("osprey", now), says("tern", now)], now, &maker);
        assert!(
            !dir.path().join("tern").exists(),
            "the way it passed on is let go with its own"
        );
    }

    /// Puts `bytes` in `folder` as the file kept under `name`, the
    /// account's alone to write.
    fn lies(folder: &std::path::Path, name: &str, bytes: &[u8]) {
        use std::os::unix::fs::PermissionsExt as _;
        let file = folder.join(name);
        fs::write(&file, bytes).expect("the file is written");
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).expect("the file's mode");
    }

    // Our council 000035 on #2298 (F2, F9, F17): the test that a
    // word heard is kept over a file of no bytes ran a whole link,
    // whose own look could take the file away before the word was
    // weighed. Here nothing looks and no node reads.
    #[test]
    fn a_word_heard_is_kept_over_a_file_of_no_bytes_with_nothing_to_remove_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        lies(dir.path(), "osprey", b"");
        let mut passing = linked_with(dir.path(), "heron");
        passing.hear(vec![says("osprey", now)], now, &Maker::TheOther);
        assert_eq!(
            passer(dir.path(), "osprey", now),
            ("heron".to_owned(), way("osprey")),
            "the way is kept as heard from the maker"
        );
    }

    // The same council (F11, F26): nothing read the lines a node
    // says as such a file goes.
    #[test]
    fn a_nodes_read_says_each_file_that_holds_no_way_as_it_lets_it_go() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let later = now + SignedDuration::from_hours(25);
        lies(dir.path(), "osprey", b"");
        lies(dir.path(), "tern", b"no way\n");
        let mut refused = BTreeMap::new();
        let held = held_in(dir.path(), Some("kestrel"), later, &mut refused);
        assert!(
            held.expect("the folder lists").is_empty(),
            "neither is a way held"
        );
        assert!(!dir.path().join("osprey").exists(), "one of no bytes goes");
        assert!(
            !dir.path().join("tern").exists(),
            "and one no way, a day on"
        );
        let said = crate::lines::said();
        let osprey = dir.path().join("osprey");
        let empty = format!(
            "the way kept in {} holds no bytes, as one a stop caught half written, and is let go",
            osprey.display()
        );
        assert!(said.contains(&empty), "the first is said: {said:?}");
        let tern = dir.path().join("tern");
        let stale = format!(
            "the way kept in {} is no way and was written more than a day ago, so it is let go: ",
            tern.display()
        );
        assert!(
            said.iter().any(|line| line.starts_with(&stale)),
            "and the second, with why: {said:?}"
        );
        assert_eq!(refused, BTreeMap::new(), "and neither is passed over");
    }

    // The same council (F14): what keeps «a file of no bytes is
    // none» safe is that only the account's own is read so.
    #[test]
    fn a_file_of_no_bytes_its_group_may_write_is_refused_as_any_other_is() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let file = dir.path().join("osprey");
        lies(dir.path(), "osprey", b"");
        fs::set_permissions(&file, fs::Permissions::from_mode(0o660)).expect("the file's mode");
        let mut refused = BTreeMap::new();
        let held = held_in(dir.path(), Some("kestrel"), now, &mut refused);
        assert!(
            held.expect("the folder lists").is_empty(),
            "it is no way held"
        );
        assert!(file.exists(), "and it is left where it is");
        assert!(
            refused
                .get(&file)
                .is_some_and(|said| said.ends_with("its group or anyone may write it")),
            "the node says why it is passed over: {refused:?}"
        );
        let mut passing = linked_with(dir.path(), "heron");
        passing.hear(vec![says("osprey", now)], now, &Maker::TheOther);
        assert!(
            kept(&file, "osprey", now).is_err(),
            "and no word heard is kept over it"
        );
    }

    // Our council 000035 on #2298 (F1, F10, F16, F22): a link reads
    // the ways kept too, and its lines may go to the log of another
    // machine, the one that dialled it. Its read took such a file
    // away and said so there, the file's path with it, and the
    // node's own log then said nothing of it.
    #[test]
    fn a_links_read_lets_no_file_go_that_holds_no_way_and_says_nothing_of_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let later = now + SignedDuration::from_hours(25);
        lies(dir.path(), "osprey", b"");
        lies(dir.path(), "tern", b"no way\n");
        let mut refused = BTreeMap::new();
        let held = held_in(dir.path(), None, later, &mut refused);
        assert!(
            held.expect("the folder lists").is_empty(),
            "neither is a way held"
        );
        assert!(
            dir.path().join("osprey").exists(),
            "one of no bytes is left"
        );
        assert!(dir.path().join("tern").exists(), "and one no way, a day on");
        let said = crate::lines::said();
        assert!(
            !said.iter().any(|line| line.contains("let go")),
            "and nothing is said: {said:?}"
        );
        assert_eq!(refused, BTreeMap::new(), "here or to its caller");
    }

    // The same council (F1, F6): where no node keeps the ways, a
    // link's read was all that took such a file away. With that
    // gone, bytes that are no way must lapse to a word heard as a
    // file of no bytes does, a day after they were written.
    #[test]
    fn a_word_heard_is_kept_over_bytes_that_are_no_way_a_day_after_they_were_written() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let later = now + SignedDuration::from_hours(25);
        lies(dir.path(), "osprey", b"no way\n");
        let mut passing = linked_with(dir.path(), "heron");
        passing.hear(vec![says("osprey", now)], now, &Maker::TheOther);
        assert!(
            kept(&dir.path().join("osprey"), "osprey", now).is_err(),
            "within its day it holds its name"
        );
        let mut passing = linked_with(dir.path(), "heron");
        passing.hear(vec![says("osprey", later)], later, &Maker::TheOther);
        assert_eq!(
            passer(dir.path(), "osprey", later),
            ("heron".to_owned(), way("osprey")),
            "a day on, the way is kept as heard from the maker"
        );
    }

    // The same council (F3, F18, F23): bytes that are no text, or
    // more than a way's file holds, are no way either, and stood
    // for good.
    #[test]
    fn bytes_that_are_no_text_or_too_many_lapse_a_day_after_they_were_written() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let later = now + SignedDuration::from_hours(25);
        let most = usize::try_from(MOST_SAID).expect("a count of bytes");
        lies(dir.path(), "osprey", &[0xff, 0xfe, 0xfd]);
        lies(dir.path(), "tern", "x".repeat(most + 1).as_bytes());
        let mut refused = BTreeMap::new();
        let held = held_in(dir.path(), Some("kestrel"), now, &mut refused);
        assert!(held.expect("the folder lists").is_empty(), "no way held");
        assert_eq!(refused.len(), 2, "each is passed over within its day");
        let mut refused = BTreeMap::new();
        let held = held_in(dir.path(), Some("kestrel"), later, &mut refused);
        assert!(held.expect("the folder lists").is_empty(), "nor a day on");
        assert!(!dir.path().join("osprey").exists(), "no text goes");
        assert!(!dir.path().join("tern").exists(), "and too many bytes");
        assert_eq!(refused, BTreeMap::new(), "and neither is passed over");
    }

    // The same council (F13, F24): a file the node couldn't take
    // away went unsaid, and then out of what the node says at all,
    // while it still held its name.
    #[test]
    fn a_file_of_no_bytes_that_cannot_be_removed_is_said_for_as_long_as_it_stands() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let file = dir.path().join("osprey");
        lies(dir.path(), "osprey", b"");
        let unwritable = Unwritable::new(dir.path());
        let mut refused = BTreeMap::new();
        let held = held_in(dir.path(), Some("kestrel"), now, &mut refused);
        drop(unwritable);
        assert!(held.expect("the folder lists").is_empty(), "no way held");
        assert!(file.exists(), "it stands");
        assert!(
            refused
                .get(&file)
                .is_some_and(|said| said.contains("holds no bytes and can't be let go: ")),
            "and the node is given what to say of it: {refused:?}"
        );
    }

    /// Holds what vouches for an end `marked` as one a way's word
    /// let in, `what` it is in a failure's words: a maker kept on an
    /// end's own first word vouches for nothing it passes on, a
    /// laid maker does, and so does the first-word maker where the
    /// end was held to its name ahead. Each row holds besides that
    /// the end's way stays held as heard from the maker, so none is
    /// decided by the record becoming the end's own word: an hour
    /// old, the maker's saying stands.
    fn vouched_as_a_ways_word(marked: fn(&mut Passing), what: &str) {
        let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
        let lately = now - SignedDuration::from_hours(1);
        let cases = [
            (Maker::OnItsWord("heron".to_owned()), false, false),
            (Maker::Another("heron".to_owned()), false, true),
            (Maker::OnItsWord("heron".to_owned()), true, true),
        ];
        for (maker, ahead, passes) in cases {
            let dir = tempfile::tempdir().expect("a temporary folder");
            holds(dir.path(), "osprey", "heron", lately);
            let mut passing = if ahead {
                with_osprey(dir.path())
            } else {
                with_osprey_unheld(dir.path())
            };
            marked(&mut passing);
            passing.hear(vec![says("osprey", now), says("tern", now)], now, &maker);
            assert_eq!(
                dir.path().join("tern").exists(),
                passes,
                "a way passed on by an end {what}, held to its name ahead: {ahead}, its own \
                 held as heard from {maker:?}"
            );
            assert_eq!(
                record(dir.path(), now),
                Some(("heron".to_owned(), way("osprey"), lately)),
                "the end's own way stays held as heard from {maker:?}"
            );
        }
    }

    // A way's key whose line names no passer is a way's key too:
    // read as none, its end was the one a first-word maker's saying
    // of its way still vouched for (our council 000067: F56, F67,
    // F71). A laid maker vouches for it as for any. The third row
    // is the rule's own «unless something held it to its name
    // ahead», and the state of no link today: nothing holds an end
    // ahead for a key whose line names no passer (our councils
    // 000069: F13; 000073: F4, F11, F16, F23, F24; 000074: F26, F34,
    // F39, which found the row dropped here for a reason this
    // fixture doesn't bear out, the record staying the maker's).
    #[test]
    fn an_end_a_ways_key_naming_none_let_in_is_vouched_by_a_first_word_maker_only_held_ahead() {
        vouched_as_a_ways_word(
            Passing::let_in_by_a_way_naming_none,
            "a way's key naming no passer let in",
        );
    }

    // This machine's own dial of a line of the ways-written file
    // holds its far end as a way's key naming no passer does
    // (#2407, whose own cases run the binary alone). Its third row
    // a link does reach: a line whose name a way kept bore out
    // holds its far end to that name ahead, and there the cut stops
    // (our council on these pins, 000074: F27, F33, F38).
    #[test]
    fn an_end_a_ways_line_dialled_is_vouched_for_by_a_first_word_maker_only_held_ahead() {
        vouched_as_a_ways_word(Passing::dialled_by_a_ways_line, "a ways line dialled");
    }
}
