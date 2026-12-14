//! What the program that made a machine says of it between this
//! node's dials, kept as the way in's own words are kept.
//!
//! A node learns that a machine it made is stopped or gone from the
//! way in to it, which says so only as it is dialled
//! ([`crate::link::refused`]). A make whose way in says it stopped
//! has its link let go until the node starts again, so with no word
//! but the way in's one started again stays unlinked, and one
//! released reads stopped, until then. The maker's program knows
//! each the moment it has done it, so it says so once at this
//! node's own socket ([`crate::wire::MadeSaid`]), and the node
//! keeps the word in the records the way in's words are kept in,
//! and no other: the stop a machine's record reads, and the book's
//! line of a make released.
//!
//! The word is said once and asked for by nothing. One lost loses
//! nothing, since the way in says it at its next dial; and one the
//! node can't keep yet, as of a machine a link holds still, is
//! answered so with no refusal, the maker having done nothing wrong
//! ([`crate::wire::MadeKept`]). Only a make this node's book holds
//! standing is spoken of, by the place its maker gave it.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use tokio::sync::Notify;

use super::{REDIAL_MOST, REDIAL_UNHEARD_MOST, Shared, forget_kept, standing, still_asked};
use crate::facts::Readiness;
use crate::link::{self, at_rest, membership};
use crate::made::{self, Made};
use crate::store::{self, Store};
use crate::wire::{BY_LONGEST, MadeKept, MadeSaid, MadeWord, Reply, Response};

/// A start said of a make while what keeps it linked ran, by its
/// maker or by this node's own asking as it ended well
/// ([`Shared::dial_started`]), or said by its maker while this node
/// was itself asking for that start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum StartSaid {
    /// Said while this node's own asking of the make's provider to
    /// start it was unanswered: that asking dials the make as it
    /// ends, well or not ([`Shared::started_meanwhile`]).
    Asking,
    /// Said at this moment, beside a keeper whose dial may have
    /// begun before the machine started.
    Beside(tokio::time::Instant),
    /// That keeper's dial said the machine stopped within
    /// [`REDIAL_MOST`] of that start, so the make is dialled once
    /// more as the keeper's booking goes.
    Owed,
}

/// A make as a mark names it: its machine and its place together,
/// since a place is made at again once its make is released, while
/// what kept the older make linked may yet be letting it go.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) struct Mark {
    /// The name its machine says.
    pub(super) machine: String,
    /// Where its provider made it.
    pub(super) place: String,
}

/// The mark of `made`.
pub(super) fn mark(made: &Made) -> Mark {
    Mark {
        machine: made.machine.clone(),
        place: made.place.clone(),
    }
}

/// What a node keeps of its makes, while it runs, so that a maker's
/// word and the node's own acts move a make once between them: the
/// maker's program says each act it did, those the node asked of it
/// among them.
#[derive(Debug, Default)]
pub(super) struct Marks {
    /// Each start said beside what keeps its make linked, until that
    /// keeper's booking goes ([`Shared::unbook`]): beside a keeper
    /// that never ends it is kept as long as the node runs, one for
    /// each make at the most.
    pub(super) started: HashMap<Mark, StartSaid>,
    /// Each make sent to be dialled that the node's loop has yet to
    /// book ([`Shared::dial_made`]).
    pub(super) dialling: HashSet<Mark>,
    /// Each make its keeper is letting go, until that keeper ends,
    /// the book's line of it written by then ([`AtEnd`]).
    pub(super) letting_go: HashSet<Mark>,
    /// The place of the make this node's newest asking to start a
    /// machine again is of, by the machine's name
    /// ([`Shared::started_again`]): two makes of a name may stand,
    /// and an asking is of one.
    pub(super) asking: HashMap<String, String>,
}

/// What is run as it is dropped: held by what keeps a make linked,
/// so it runs as that keeper ends, however it ends.
pub(super) struct AtEnd(Option<Box<dyn FnOnce() + Send>>);

impl AtEnd {
    /// Runs `ends` as this is dropped.
    pub(super) fn of(ends: impl FnOnce() + Send + 'static) -> Self {
        Self(Some(Box::new(ends)))
    }
}

impl Drop for AtEnd {
    fn drop(&mut self) {
        if let Some(ends) = self.0.take() {
            ends();
        }
    }
}

/// What is said of `machine` where its name is the one the machine
/// that keeps copies goes by: nothing kept under that name is a
/// make's to move.
fn keeps_copies(machine: &str) -> String {
    format!(
        "{machine} is the name of the machine that keeps copies of the quests this machine \
         shares"
    )
}

/// What ends each answer that kept nothing for want of the machine's
/// own word.
const AT_ITS_DIAL: &str = "its way in says so at its next dial";

/// The maker's words `said` as a stop keeps them: the first
/// [`BY_LONGEST`] characters, the blanks at their ends gone, so no
/// way in's words fill a machine's record past what a maker's own
/// call may say.
pub(super) fn by_kept(said: &str) -> String {
    said.trim().chars().take(BY_LONGEST).collect()
}

/// An answer that the word was kept, in `words`.
fn kept(words: String) -> MadeKept {
    MadeKept { kept: true, words }
}

/// An answer that nothing was kept, the maker having done nothing
/// wrong, in `words`.
fn unkept(words: String) -> MadeKept {
    MadeKept { kept: false, words }
}

/// Whether `said` is one line a record may keep: none of it a
/// control character, and at most [`BY_LONGEST`] characters.
fn one_line(said: &str) -> bool {
    said.chars().count() <= BY_LONGEST && !said.chars().any(char::is_control)
}

/// The place `asked` names, the blanks at its ends gone.
///
/// # Errors
///
/// Where it names none, or what no make's line could have given.
fn place_read(asked: &MadeSaid) -> Result<&str, String> {
    let place = asked.place.trim();
    if place.is_empty() || !one_line(place) {
        return Err(format!(
            "a place is one line of at most {BY_LONGEST} characters, as the maker's program \
             named it when it made the machine: {}",
            asked.said.call("PLACE")
        ));
    }
    Ok(place)
}

/// The maker's words `asked` gives for who or what did it, the
/// blanks at their ends gone.
///
/// # Errors
///
/// Where there are none, they are longer than [`BY_LONGEST`]
/// characters or hold a character a log line writes as an escape
/// ([`crate::declared::escaped`]), which a machine's record would
/// keep as it is, or they end as the words a node says itself of a
/// machine that runs still
/// ([`crate::facts::Stopped::runs_still`]), which a maker must not
/// be able to say.
fn by_read<'a>(asked: &'a MadeSaid, place: &str) -> Result<&'a str, String> {
    let by = asked.by.trim();
    let call = asked.said.call(place);
    if by.is_empty() {
        return Err(format!(
            "say who or what did it, in one line of at most {BY_LONGEST} characters: {call}"
        ));
    }
    let long = by.chars().count();
    if long > BY_LONGEST {
        return Err(format!(
            "--by holds {long} characters and at most {BY_LONGEST} are kept, so say it \
             shorter: {call}"
        ));
    }
    if by.chars().any(crate::declared::escaped) {
        return Err(format!(
            "--by is one line with no control or format character and no line or paragraph \
             separator in it: {call}"
        ));
    }
    if by.ends_with(membership::HOLD_OFF) || by.ends_with(at_rest::SAID) {
        return Err(format!(
            "--by may not end \"{}\" or \"{}\", which a node says itself of a machine that \
             runs still, so say the maker's own words: {call}",
            membership::HOLD_OFF,
            at_rest::SAID
        ));
    }
    Ok(by)
}

/// Lets go of the link of `made`, for `why`, without releasing it, as one
/// its provider says is stopped, which keeps what lanes left there: it
/// is said as `ends` says, reading stopped or leaving the realm's
/// machines, and takes no start, but the book keeps it standing, so a
/// node started again before its time dials it again. Nothing is said
/// of one `unbook` had linked once more, which says so itself
/// ([`Shared::unbook`]).
pub(super) fn unlinked(
    made: &Made,
    why: &str,
    ends: Box<dyn FnOnce(jiff::Timestamp) + Send>,
    unbook: Box<dyn FnOnce() -> bool + Send>,
) {
    ends(jiff::Timestamp::now());
    if unbook() {
        return;
    }
    said!(
        "{} isn't dialled again until the node starts again, nor released, so what it \
         holds is kept: {why}",
        made.machine
    );
}

/// What `Shared::answer` says of the two asks of a node's makes,
/// each answered ahead of it by the function named.
pub(super) const ANSWERED_BY: &str = "answered by `machines_asked_later` or `made_said`";

impl<S: Store> Shared<S> {
    /// Keeps what a maker's program says of a machine this node
    /// made, for whoever asks at the node's own socket, as
    /// [`Self::made_said_by`] judges it. Who asks is read for each
    /// word, so the log says who said it, though only a release is
    /// judged by it.
    pub(super) async fn made_said(&self, asked: MadeSaid) -> Reply {
        let judged = self.asker_of_a_make().await;
        let who = judged.granted.unwrap_or(judged.told);
        self.made_said_by(asked, &who).await
    }

    /// Keeps what `asked` says of the make at its place, `who`
    /// asking, and answers whether it was kept and why.
    ///
    /// A stop and a start lose nothing whoever says them: a stop is
    /// kept only where no link holds the machine, and a start only
    /// clears a stop kept and has the make dialled. A release
    /// unnames a machine that nothing then ends, so it is taken
    /// only from the person or the session the make was made for.
    ///
    /// # Errors
    ///
    /// The refusal, ending on what the asker can do: where the
    /// words or the place don't read, the book holds no such make
    /// standing or can't be read, another asks a release, or a make
    /// said started can't be linked again.
    pub(super) async fn made_said_by(&self, asked: MadeSaid, who: &str) -> Reply {
        let place = place_read(&asked)?;
        let by = by_read(&asked, place)?;
        let again = asked.said.call(place);
        let (made, later) = self.made_at(place, &again).await?;
        let answered = match asked.said {
            MadeWord::Stopped => self.stopped_said(&made, later, (by, who)),
            MadeWord::Started => self.started_said(&made, later, who)?,
            MadeWord::Released => self.released_said(&made, later, (by, who), &again).await?,
        };
        Ok(Response::MadeSaid(answered))
    }

    /// The newest make the book holds standing at `place`, and
    /// whether the book holds a later make of its machine's name
    /// standing at another place: the name is that one's then, though
    /// nothing books it, as where what kept it linked ended on a
    /// stop.
    async fn made_at(&self, place: &str, again: &str) -> Result<(Made, bool), String> {
        let book = self.book.clone();
        let standing = tokio::task::spawn_blocking(move || book.standing())
            .await
            .map_err(|error| error.to_string())
            .and_then(|read| read.map_err(|error| error.to_string()))
            .map_err(|error| {
                format!(
                    "the book of machines made can't be read ({error}), so nothing is kept: \
                     ask again, {again}"
                )
            })?;
        let mut made = standing.made;
        let Some(at) = made.iter().rposition(|made| made.place == place) else {
            return Err(format!(
                "{}'s book holds no make standing at \"{}\", so nothing is kept of it: \
                 `mycelium machines` lists the machines this node knows",
                self.machine,
                place.escape_debug()
            ));
        };
        // The last make at the place, so each after it is at another.
        let found = made.remove(at);
        let later = made
            .iter()
            .skip(at)
            .any(|after| after.machine == found.machine);
        Ok((found, later))
    }

    /// Sends `made` to be dialled and kept linked, marked as on its
    /// way until the node's loop books it, so a word said meanwhile
    /// takes it as linked and nothing dials it twice.
    pub(in crate::node) fn dial_made(&self, made: Made, unwanted: Arc<Notify>) {
        self.lock().makers.dialling.insert(mark(&made));
        // The loop runs for as long as the node answers anything.
        let _ = self.to_dial.send((made, unwanted));
    }

    /// Has `made` dialled once this node's own asking had its
    /// provider start it ([`Shared::started_again`]): sent to be
    /// dialled where nothing keeps it linked and no dial of it is
    /// on its way, and left to what keeps it linked where that
    /// runs still, as a start said beside it is
    /// ([`Self::started_said`]), so a make has one keeper. A
    /// maker's stop is kept while a keeper waits to dial again, so
    /// a machine reads stopped, and is asked for, beside one. One
    /// its keeper is letting go is dialled no more: that keeper
    /// unbooks it and then waits on its provider's release, so
    /// nothing else here would say it is kept. Nor is one a later
    /// make of its name is booked over, the name being that one's
    /// as where its maker says the start: dialled, it would take
    /// the booking from what keeps the later make linked.
    ///
    /// A keeper left the make dials it as the make it holds, by
    /// the provider its own make named: the one the asking read is
    /// not handed to it. No start owed a dial stands here to be
    /// laid over, one being owed and taken within [`unlinked`] with
    /// no wait between.
    pub(in crate::node) fn dial_started(&self, made: Made) {
        let (machine, its) = (&made.machine, mark(&made));
        let mut inner = self.lock();
        if inner.makers.letting_go.contains(&its) {
            drop(inner);
            said!("{machine} is being let go by this node, so it is dialled no more");
            return;
        }
        let ours = inner
            .booked
            .get(machine)
            .map(|(place, _)| *place == made.place);
        if ours == Some(false) {
            drop(inner);
            said!(
                "a later make of {machine} is booked at another place, so the one this \
                 node started again is dialled no more"
            );
            return;
        }
        if ours == Some(true) {
            let now = StartSaid::Beside(tokio::time::Instant::now());
            inner.makers.started.insert(its, now);
            drop(inner);
            said!(
                "{machine} has a link kept, which dials it as its wait ends, {most} s at \
                 the most where it linked ever and {} s where it never has, so nothing \
                 dials it beside that",
                REDIAL_UNHEARD_MOST.as_secs(),
                most = REDIAL_MOST.as_secs()
            );
            return;
        }
        if inner.makers.dialling.contains(&its) {
            drop(inner);
            said!("{machine} is being dialled already, so it is dialled once and not twice");
            return;
        }
        drop(inner);
        // Nothing is told on this Notify, so it is never let go as
        // unwanted. The loop runs as long as the node answers.
        self.dial_made(made, Arc::new(Notify::new()));
    }

    /// Says `made` left as what keeps it linked lets it go
    /// ([`Shared::leaves`]), marked as being let go until that keeper
    /// ends ([`Self::keeper_ended`]): it has the make's provider
    /// release the machine and writes the book's line after, and the
    /// provider says the release it was asked for as any.
    pub(super) fn keeper_leaves(&self, made: &Made, at: jiff::Timestamp, ends: &mut dyn FnMut()) {
        self.lock().makers.letting_go.insert(mark(made));
        self.leaves(made, at, ends);
    }

    /// Takes the mark of a make being let go, `its`, as what kept
    /// it linked ends.
    pub(super) fn keeper_ended(&self, its: &Mark) {
        self.lock().makers.letting_go.remove(its);
    }

    /// Why a release said of `made` keeps nothing, where the node
    /// writes the book's line of it itself: what keeps it linked
    /// runs, or a dial of it is on its way, and writes the line once
    /// a dial says the machine gone; or its keeper is letting it go,
    /// and writes the line as the make's provider answers.
    fn written_by_its_keeper(&self, made: &Made) -> Option<String> {
        let (machine, its) = (&made.machine, mark(made));
        let inner = self.lock();
        let booked = inner.booked.get(machine);
        if booked.is_some_and(|(place, _)| *place == made.place) {
            return Some(format!(
                "a link to {machine} is kept, whose next dial says it gone and writes the \
                 book then, so nothing is kept now and nothing is lost"
            ));
        }
        if inner.makers.dialling.contains(&its) {
            return Some(format!(
                "{machine} is being dialled, and that dial writes the book once it says the \
                 machine gone, so nothing is kept now and nothing is lost"
            ));
        }
        let let_go = inner.makers.letting_go.contains(&its);
        let_go.then(|| {
            format!(
                "this node is letting {machine} go itself and writes the book as its \
                 provider answers, so nothing more is kept now"
            )
        })
    }

    /// Keeps that `made` is stopped, on the maker's words `by`,
    /// `who` saying them, where no link holds its machine, no
    /// `later` make of its name stands, in the book or booked, and
    /// the name isn't the copies machine's.
    fn stopped_said(&self, made: &Made, later: bool, (by, who): (&str, &str)) -> MadeKept {
        let machine = &made.machine;
        if link::copies::says_its_name(&self.store, machine) {
            return unkept(format!(
                "{}, so nothing is kept of a make under it",
                keeps_copies(machine)
            ));
        }
        // Said whole under the bookings' lock, as a keeper's stop
        // is, so no make of the name is booked meanwhile.
        let said = {
            let mut inner = self.lock();
            inner.makers.started.remove(&mark(made));
            let booked = inner.booked.get(machine);
            let ours = !later && booked.is_none_or(|(place, _)| *place == made.place);
            ours.then(|| store::stopped(&self.store, machine, jiff::Timestamp::now(), by))
        };
        let Some(said) = said else {
            return unkept(format!(
                "a later make of {machine} stands at another place, so this word of \"{}\" \
                 changes nothing",
                made.place.escape_debug()
            ));
        };
        match said {
            store::StopSaid::Reads(Readiness::Stopped) => {
                said!(
                    "{machine} reads stopped on its maker's word ({}), said by {}",
                    by.escape_debug(),
                    who.escape_debug()
                );
                kept(format!("{machine} reads stopped on its maker's word"))
            }
            store::StopSaid::Reads(_) => unkept(format!(
                "{machine} declared nothing, so it reads out of reach and not stopped; \
                 {AT_ITS_DIAL}"
            )),
            store::StopSaid::Unkept => unkept(format!(
                "{machine}'s record isn't there or couldn't be written, as the node's log \
                 says; {AT_ITS_DIAL}"
            )),
            store::StopSaid::Held => unkept(format!(
                "a link holds {machine}, so it reads as that link says; its way in says it \
                 stopped at the dial after that link ends"
            )),
        }
    }

    /// Clears the stop kept of `made` and has it dialled: at once
    /// where nothing keeps it linked and no dial of it is on its
    /// way, and by its keeper's own loop where one runs, whose dial
    /// that still says it stopped has it linked once more
    /// ([`Self::owes_a_dial`]). Where a `later` make of its name
    /// stands, in the book or booked, the name's stop is that one's
    /// and stays; and where this node is letting the make go, its
    /// keeper asking the provider to release it, nothing is dialled
    /// beside that. `who` says it, for the log.
    fn started_said(&self, made: &Made, later: bool, who: &str) -> Result<MadeKept, String> {
        let machine = &made.machine;
        let lists = "`mycelium machines` lists the machines this node knows";
        if made.until <= jiff::Timestamp::now() {
            return Err(format!(
                "{machine}'s time was up at {}, so it isn't linked again: {lists}",
                made.until
            ));
        }
        if link::copies::says_its_name(&self.store, machine) {
            return Err(format!(
                "{}, so no make under it is linked: {lists}",
                keeps_copies(machine)
            ));
        }
        let Some(provider) = still_asked(&self.providers, &made.provider).cloned() else {
            return Err(format!(
                "{machine} was made by {}, which this node is not declared to ask, so it \
                 isn't linked again and ends at its time: {lists}",
                made.provider
            ));
        };
        let its = mark(made);
        let mut inner = self.lock();
        let booked = inner.booked.get(machine);
        let ours = booked.map(|(place, _)| *place == made.place);
        if later || ours == Some(false) {
            drop(inner);
            return Ok(unkept(format!(
                "a later make of {machine} stands at another place, so this word of \
                 \"{}\" changes nothing",
                made.place.escape_debug()
            )));
        }
        if inner.makers.letting_go.contains(&its) {
            drop(inner);
            return Ok(unkept(format!(
                "this node is letting {machine} go itself and writes the book as its \
                 provider answers, so it is dialled no more"
            )));
        }
        // Cleared under the bookings' lock, as a stop is said, so no
        // make of the name is booked meanwhile.
        store::no_longer_stopped(&self.store, machine);
        if ours == Some(true) {
            let now = StartSaid::Beside(tokio::time::Instant::now());
            inner.makers.started.insert(its, now);
            drop(inner);
            return Ok(kept(format!(
                "{machine} has a link kept, which dials it as its wait ends, {most} s at \
                 the most where it linked ever and {} s where it never has, and once \
                 more where a dial of its says it stopped within {most} s of this word",
                REDIAL_UNHEARD_MOST.as_secs(),
                most = REDIAL_MOST.as_secs()
            )));
        }
        if inner.makers.dialling.contains(&its) {
            drop(inner);
            return Ok(kept(format!(
                "{machine} is being dialled already, so it is dialled once and not twice"
            )));
        }
        // An asking of this node's own that its provider has yet to
        // answer dials the make itself as it ends, and the provider
        // says the start it was asked for as any. The word is kept
        // beside it, so an asking that ends refused dials the make
        // all the same: its maker said it runs. Only an asking of
        // this make: one of another make of its name dials that one.
        let asking = standing(&inner.starting_again, machine);
        let of_this = inner.makers.asking.get(machine) == Some(&made.place);
        if of_this && asking.is_some_and(|(_, ended)| ended.is_none()) {
            inner.makers.started.insert(its, StartSaid::Asking);
            drop(inner);
            return Ok(kept(format!(
                "{machine} is being started by an asking of this node's, which dials it once \
                 it ends, well or not, so it is dialled once and not twice"
            )));
        }
        drop(inner);
        let mut linked = made.clone();
        linked.provider = provider;
        // Nothing is told on this Notify, so it is never let go as
        // unwanted: it ends at its time or once its work hands over.
        self.dial_made(linked, Arc::new(Notify::new()));
        said!(
            "{machine} is said started by its maker, {} saying it, so it is dialled",
            who.escape_debug()
        );
        Ok(kept(format!("{machine} is dialled now")))
    }

    /// Lets `made` go on its maker's word that it is released, said
    /// in `by`, where `who` may say so and the node doesn't write
    /// the book's line of it itself
    /// ([`Self::written_by_its_keeper`]), so the book says it once.
    /// Where a `later` make of its name stands in the book, the book
    /// alone lets this one go, the name and its machine being that
    /// one's.
    async fn released_said(
        &self,
        made: &Made,
        later: bool,
        (by, who): (&str, &str),
        again: &str,
    ) -> Result<MadeKept, String> {
        let machine = &made.machine;
        if let Some(why) = self.written_by_its_keeper(made) {
            return Ok(unkept(why));
        }
        let its = made.asker.as_deref();
        if who != made::PERSON && (who == made::UNKNOWN || its != Some(who)) {
            let may = match its {
                Some(asker) if asker != made::PERSON && asker != made::UNKNOWN => {
                    format!("the person or {asker}, which it was made for,")
                }
                _ => "the person".to_owned(),
            };
            let why = format!(
                "only {may} may say {machine} is released, and {who} asks, so nothing is \
                 kept: one who may says it by {again}"
            );
            said!("{who} said {machine} is released, refused: {why}");
            return Err(why);
        }
        let why = format!("its maker says it is released ({})", by.escape_debug());
        // Nothing kept under the copies machine's name is a make's
        // to move, the name its way kept among it.
        let copies = link::copies::says_its_name(&self.store, machine);
        let ours = if copies {
            false
        } else if later {
            forget_kept(&self.store, made);
            false
        } else {
            self.leaves(made, jiff::Timestamp::now(), &mut || ())
        };
        let place = made.place.escape_debug();
        let beside = if copies {
            format!(
                "nothing else is kept of it, since {}",
                keeps_copies(machine)
            )
        } else {
            format!("the later make of {machine} stands as it was")
        };
        if ours {
            said!("{machine} was let go: {why}");
        } else {
            said!("the make of {machine} at \"{place}\" is released in the book alone: {why}");
        }
        let (book, released) = (self.book.clone(), made.clone());
        tokio::task::spawn_blocking(move || book.released(&released, &why))
            .await
            .map_err(|error| error.to_string())
            .and_then(|kept| kept.map_err(|error| error.to_string()))
            .map_err(|error| {
                said!("the book couldn't keep that {machine} is released: {error}");
                format!(
                    "the book couldn't be written ({error}), so it holds the make of \
                     {machine} at \"{place}\" standing yet: ask again, {again}"
                )
            })?;
        Ok(kept(if ours {
            format!("{machine} was let go, and the book says so")
        } else {
            format!("the book says the make of {machine} at \"{place}\" is released, and {beside}")
        }))
    }

    /// Keeps a start said beside what keeps `made` linked owed a
    /// dial, as that keeper's dial says the machine stopped, where
    /// the word came within [`REDIAL_MOST`] before: that dial began
    /// before the start ended, and what keeps a make linked ends for
    /// good on such a word, so the start would be lost until the
    /// node starts again. One said longer ago is forgotten.
    fn owes_a_dial(&self, made: &Made) {
        let mut inner = self.lock();
        let lately = |said: &StartSaid| match said {
            StartSaid::Beside(at) => at.elapsed() <= REDIAL_MOST,
            StartSaid::Owed => true,
            StartSaid::Asking => false,
        };
        let its = mark(made);
        if inner.makers.started.get(&its).is_some_and(lately) {
            inner.makers.started.insert(its, StartSaid::Owed);
        } else {
            inner.makers.started.remove(&its);
        }
    }

    /// Whether a start was said of `made` while this node's own
    /// asking to start it was unanswered, taken as it is read by
    /// that asking as it ends.
    pub(in crate::node) fn started_meanwhile(&self, made: &Made) -> bool {
        let (mut inner, its) = (self.lock(), mark(made));
        let said = inner.makers.started.get(&its) == Some(&StartSaid::Asking);
        if said {
            inner.makers.started.remove(&its);
        }
        said
    }

    /// Has `made` linked once more, a start kept beside its keeper
    /// being owed a dial ([`Self::owes_a_dial`]) and that keeper's
    /// booking gone: one its maker said, or one this node's own
    /// asking brought ([`Self::dial_started`]). Once a start: the
    /// dial this brings ends as any does.
    fn linked_once_more(&self, made: &Made) {
        said!(
            "{} was started within {} s of a dial that says it stopped, so it is linked \
             once more",
            made.machine,
            REDIAL_MOST.as_secs()
        );
        self.dial_made(made.clone(), Arc::new(Notify::new()));
    }

    /// Says that `made` is stopped since `at` on `by`
    /// ([`store::stopped`]), as [`Shared::leaves`] says a leaving: only
    /// where no make of the same name was booked at another place since,
    /// and whole under the bookings' lock.
    pub(super) fn stops(&self, made: &Made, at: jiff::Timestamp, by: &str) {
        let inner = self.lock();
        let ours = inner
            .booked
            .get(&made.machine)
            .is_none_or(|(place, _)| *place == made.place);
        if ours && store::stopped(&self.store, &made.machine, at, by) == store::StopSaid::Held {
            said!(
                "{} is said stopped, but another link holds it, so it stays",
                made.machine
            );
        }
        drop(inner);
        self.owes_a_dial(made);
    }

    /// Takes away `made`'s booking, where the machine of its name is still
    /// booked at its place rather than for a make of the same name since,
    /// and answers whether it had the make linked once more, a start said
    /// beside its keeper being owed a dial.
    pub(super) fn unbook(&self, made: &Made) -> bool {
        let mut inner = self.lock();
        let owed = inner.makers.started.remove(&mark(made)) == Some(StartSaid::Owed);
        let ours = inner
            .booked
            .get(&made.machine)
            .is_some_and(|(place, _)| *place == made.place);
        if !ours {
            return false;
        }
        inner.booked.remove(&made.machine);
        inner.promised.remove(&made.machine);
        inner.ends.remove(&made.machine);
        self.demand.unbooked(made);
        drop(inner);
        if owed {
            self.linked_once_more(made);
        }
        owed
    }
}
