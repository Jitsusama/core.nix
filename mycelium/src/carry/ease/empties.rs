//! What a machine told to empty says of each of its sessions.
//!
//! A machine is told to empty by the cordon's mark
//! ([`placement::CORDONED`]) among the taints it declares of itself,
//! whatever that mark's effect and whatever else marks the machine:
//! its sessions are to leave, so that it can stop. Each look of such
//! a machine says where a carry would take each session its node
//! lists there, or why that session stays, and what it says is kept
//! whole in a file of its own ([`kept`]), in the place of what the
//! look before said.
//! The look carries none by it: who asks each carry, in what order
//! and how fast is for the program that reads the file. A look
//! chooses only among the sessions that run and those parked this
//! boot, as a carry judges a park ([`apart`]); any other its node
//! lists there is named as one that stays, since no carry takes it,
//! and as `ended` once the node's looks have read its record so for
//! ten minutes on end ([`ended`]): a row that doesn't say `ended` is
//! a session the machine holds, or one the node can't tell that of.
//! So a look that names none says its node lists no session there,
//! and nothing of a log a session the node no longer lists left on
//! the machine.
//!
//! Where a machine eases itself, a session stays that the person
//! wrote in or may be watching, or that orchestrates. None of that
//! keeps one here, since a machine can't stop around them: what the
//! look knows of each is said beside a session that would go, for
//! the program to order by. What a carry would break still keeps
//! one, as a turn does, or a lease, or what can't be told of them.
//!
//! The rest is the look's own choosing of one session's carry
//! ([`super::carried`]): what holds that carry holds this one, as a
//! quest that runs on other machines too does, and the session goes
//! where that would place it, on a machine with room. It is asked
//! past all that paces a machine easing itself: no reading need say
//! the machine over, no session sleeps first, and of what this node
//! remembers only what it tells its look a carry is refused for, or
//! lately failed at, which of its carries are on their way, and
//! that its carries can't be read, bears on it ([`unpaced`]). A carry
//! is judged again as it is asked, and may be refused then for what
//! no look is told.

use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::Path;

use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};

use super::{Cell, Choice, Here, History, Moved, carried, starts_nowhere, takes_from};
use crate::balance::{Flag, Reading};
use crate::carry::{ground, session_id};
use crate::facts::Machine;
use crate::placement;
use crate::record::State;

/// The key a look's line says it under.
const KEY: &str = "empties";

/// The file, in the folder a node's looks are kept in, that holds
/// what its latest look said of emptying.
const SAID_IN: &str = "emptying.json";

impl History {
    /// Notes the carries this machine's node made to ease it that, as it
    /// judges them now, haven't landed yet: each still told to its
    /// session, or gone from here and not yet running where it went.
    pub fn on_way(&mut self, on_way: Vec<Moved>) {
        self.on_way = on_way;
    }
}

/// `cells` as a look takes them: those it chooses among, which run or
/// are parked this boot, and apart from them the rest, which no carry
/// takes, since no holder starts one again.
pub(in crate::carry) fn apart(cells: Vec<Cell>) -> (Vec<Cell>, Vec<Cell>) {
    let waits =
        |cell: &Cell| cell.asleep || matches!(cell.session.state, State::Idle | State::Busy);
    cells.into_iter().partition(waits)
}

/// A look's line as it begins: when it looked, `now`, and that it says
/// what it would do; and, where `here` is told to empty, what it says
/// of each of its `cells`, those set apart ([`apart`]) among them,
/// under `empties`, in the order of their addresses, a carry going as
/// `history` has it ([`unpaced`]). With it, whether `here` is told to
/// empty. Told so or not, the look first notes in `history` which of
/// those set apart it reads as ended ([`History::read_ended`]), so a
/// session long ended is said so by the first look of a machine told
/// to empty.
pub(in crate::carry) fn begun(
    here: &Here,
    cells: (&[Cell], &[Cell]),
    reading: &Reading,
    history: &mut History,
    now: Timestamp,
) -> (Value, bool) {
    history.read_ended(cells.1, now);
    let mut line = json!({"at": now.to_string(), "would": true});
    let told = told_to_empty(here);
    if told {
        line[KEY] = said(here, cells, reading, &unpaced(history, here.name, now), now);
    }
    (line, told)
}

/// Keeps in `folder` what `line`, a look's, says of emptying: whole,
/// with when it looked, in a file of its own that is its owner's
/// alone, in the place of what the look before said. It is written
/// beside that and moved in, so while the machine runs a reader sees
/// one look's word or the next and never half of one; it isn't synced,
/// since the next look writes it again. A line that says nothing of
/// emptying takes the file away, as does the line a node keeps of
/// looks it can't begin: a file left standing would say how the
/// machine stood before, and nothing would move its `at` on.
///
/// # Errors
///
/// Where the file, or the one it is written in beside it, can't be
/// written, moved in or taken away, naming whichever it was: the node
/// says the error of a look's line, which may have been kept in its
/// day's file all the same.
pub(in crate::carry) fn kept(folder: &Path, line: &Value) -> io::Result<()> {
    let aside = format!("{SAID_IN}.new");
    let cant = |name: &str, error: &io::Error| {
        io::Error::other(format!(
            "{name}, where what a look says of emptying is written, can't be written or \
             taken away ({error})"
        ))
    };
    let gone = |name: &str| match fs::remove_file(folder.join(name)) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(cant(name, &error)),
        _ => Ok(()),
    };
    let Some(said) = line.get(KEY) else {
        // Both are tried, so what can't be taken away keeps no other.
        return gone(SAID_IN).and(gone(&aside));
    };
    // What a writing stopped part way left beside it is made anew.
    gone(&aside)?;
    let whole = json!({"at": line["at"], (KEY): said});
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(folder.join(&aside))
        .and_then(|mut made| made.write_all(format!("{whole}\n").as_bytes()))
        .map_err(|error| cant(&aside, &error))?;
    fs::rename(folder.join(&aside), folder.join(SAID_IN)).map_err(|error| cant(SAID_IN, &error))
}

/// Whether `line` says who would go and no choice of a look's, as the
/// line does of a look that does nothing for the reason it last said
/// ([`begun`]): all it says is kept apart ([`kept`]), so no day's file
/// need keep it.
pub(in crate::carry) fn alone(line: &Value) -> bool {
    line.get(KEY).is_some() && line.get("choice").is_none()
}

/// What `history` holds of where the carry of `here`'s node is
/// refused, or lately failed, and of its carries on their way, and
/// none of what paces its looks: the node makes no carry of these, so
/// a session's pin, a carry of its refused lately and what it chose
/// lately bear on none. The day's count is held as it is told, though
/// no carry asked here is counted against it ([`goes_to`]): where it
/// can't be told, the record that would say it says which carries
/// failed and which are on their way. Since when each session has read
/// ended paces none, and is held too.
fn unpaced(history: &History, here: &str, now: Timestamp) -> History {
    let mut unpaced = History::default();
    unpaced.kept_eases(history.eased_today(here, now));
    unpaced.kept_from(history.kept_from.clone());
    unpaced.carries_none(history.carries_none.clone());
    unpaced.failed(history.failed.clone());
    unpaced.on_way(history.on_way.clone());
    unpaced.ended_since.clone_from(&history.ended_since);
    unpaced
}

/// Whether `here` carries the cordon's mark, among the taints placement
/// holds it to.
fn told_to_empty(here: &Here) -> bool {
    here.machines
        .iter()
        .filter(|machine| machine.name == here.name)
        .flat_map(placement::taints)
        .any(|taint| taint.key == placement::CORDONED)
}

/// What `here` says of each of its `cells`, those a look chooses
/// among and the rest, by `reading`, a carry going as `unpaced` has it.
fn said(
    here: &Here,
    (cells, rest): (&[Cell], &[Cell]),
    reading: &Reading,
    unpaced: &History,
    now: Timestamp,
) -> Value {
    let aside = starts_nowhere(here);
    let takers = takers(here, reading, aside.is_none());
    let mut cells: Vec<&Cell> = cells.iter().chain(rest).collect();
    cells.sort_by_key(|cell| (&cell.session.address, &cell.session.id));
    cells
        .into_iter()
        .map(|cell| {
            let (id, who) = (&cell.session.id, &cell.session.address);
            match goes_to(
                here,
                cell,
                reading,
                unpaced,
                (&takers, aside.as_deref()),
                now,
            ) {
                Ok(to) => json!({
                    "session": id, "address": who, "would_carry_to": to,
                    "driven": cell.driven, "spoken_at": spoken_at(cell, now),
                    "joined": cell.session.joined, "on_screen": cell.on_screen,
                    "orchestrates": cell.orchestrates,
                }),
                Err(why) => {
                    let mut row = json!({"session": id, "address": who, "stays": why});
                    if ended(cell, unpaced, now) {
                        row["ended"] = json!(true);
                    }
                    row
                }
            }
        })
        .collect()
}

/// How long a machine's looks read a session as ended before one
/// says so: ten minutes, as long as a node sees a session ended
/// before it tells that end, and past a holder beginning again,
/// during which each of its sessions' records may read ended.
const SETTLED_AFTER: SignedDuration = SignedDuration::from_mins(10);

impl History {
    /// Notes which of `apart`, the sessions a look at `now` set apart,
    /// it reads as ended ([`reads_ended`]), each with when a look first
    /// read it so since one last read it otherwise, and forgets every
    /// other. What is noted is this node's alone, so one that starts
    /// again reads each anew.
    fn read_ended(&mut self, apart: &[Cell], now: Timestamp) {
        let first = |cell: &Cell| {
            let id = &cell.session.id;
            (id.clone(), self.ended_since.get(id).copied().unwrap_or(now))
        };
        let ended = apart.iter().filter(|cell| reads_ended(cell, self));
        self.ended_since = ended.map(first).collect();
    }
}

/// Whether `cell`'s session has ended, so that its machine holds it
/// no more: by `now` the looks have read it as ended
/// ([`reads_ended`]) for [`SETTLED_AFTER`] on end, as `unpaced` holds
/// since when. One look's reading says too little: a session's
/// record may read ended for a moment while its holder begins again.
fn ended(cell: &Cell, unpaced: &History, now: Timestamp) -> bool {
    let since = unpaced.ended_since.get(&cell.session.id);
    since.is_some_and(|since| now.duration_since(*since) >= SETTLED_AFTER)
}

/// Whether a look reads as ended the session of `cell`, one it set
/// apart ([`apart`]), so one no holder keeps parked this boot: its
/// record reads ended. One a carry has on its way by `history` is
/// not read so until that lands, and one out of reach is not, since
/// whether it runs can't be told. A carry `history` doesn't hold, as
/// one not this node's own, is not seen, so a session it is taking
/// for [`SETTLED_AFTER`] or longer may be said ended while it
/// crosses.
fn reads_ended(cell: &Cell, history: &History) -> bool {
    cell.session.state == State::Ended && on_way(cell, history).is_none()
}

/// The carry of `cell`'s session that `unpaced` has on its way, where
/// it has one. A carry is kept by the id the session's presence says,
/// where it says one, which its record's need not be.
fn on_way<'a>(cell: &Cell, unpaced: &'a History) -> Option<&'a Moved> {
    let own = session_id(&cell.session);
    let going = |going: &&Moved| going.session == cell.session.id || own == Some(&*going.session);
    unpaced.on_way.iter().find(going)
}

/// When the person last wrote in `cell`'s session, as its presence
/// says it under `spoken_at`, where that reads as a time no later
/// than `now`: a session's presence is its own word, and one that
/// says a time ahead says none.
fn spoken_at(cell: &Cell, now: Timestamp) -> Option<String> {
    let said = cell.session.presence.get("spoken_at")?.as_str()?;
    let at: Timestamp = said.parse().ok()?;
    (at <= now).then(|| at.to_string())
}

/// The machines a session may go to from `here`: those that would take
/// one from it ([`takes_from`]) and have room by `reading`, whose
/// facts in it aren't too old to place by, where a carried session
/// starts; and, unless `any` may, only those lent, as the look that
/// eases carries to none of the person's own while a lent machine says
/// nothing of starting one ([`starts_nowhere`]).
fn takers(here: &Here, reading: &Reading, any: bool) -> Vec<Machine> {
    let spare = |name: &str| {
        let named = |load: &crate::balance::Load| load.machine == name && load.room;
        reading.machines.iter().any(named)
    };
    let stale = |name: &str| {
        let names = |flag: &Flag| matches!(flag, Flag::Stale { machine } if machine == name);
        reading.flags.iter().any(names)
    };
    here.machines
        .iter()
        .filter(|machine| takes_from(here, machine))
        .filter(|machine| spare(&machine.name) && !stale(&machine.name))
        .filter(|machine| !ground::starts_no_carried(machine, here.guarded))
        .filter(|machine| any || ground::kept_as_lent(machine, here.guarded))
        .cloned()
        .collect()
}

/// Why no machine was there to take a session from `here`. Where none
/// it hears of would take one whatever a look reads ([`takes_from`]),
/// its node may carry to none, and the rule a carry goes by is said,
/// since no reading is then why. Where one would, none of those has
/// space by facts fresh enough to place by, and that is said.
fn takes_none(here: &Here) -> String {
    let name = here.name;
    if here
        .machines
        .iter()
        .any(|machine| takes_from(here, machine))
    {
        return format!(
            "no machine {name}'s node may carry to has space by facts fresh enough to place by"
        );
    }
    format!(
        "{name}'s node may carry to no machine it hears of: a carry goes only to one that \
         says what it is, and is the person's own or a worker that says it takes carries \
         and that this node names to ease onto"
    )
}

/// Where a carry would take `cell` from `here`, of `takers`, or why it
/// stays, going as `unpaced` has it. Where machines were set aside
/// before `takers`, `aside` says why. A carry of it on its way is
/// said before all else, whatever the session is in. What keeps
/// the session whatever machine would take it, and whatever its node
/// remembers, is said alone; and one that nothing so keeps stays
/// where the node's carries couldn't be read, as which failed, and
/// which are on their way, can't then be told.
fn goes_to(
    here: &Here,
    cell: &Cell,
    reading: &Reading,
    unpaced: &History,
    (takers, aside): (&[Machine], Option<&str>),
    now: Timestamp,
) -> Result<String, String> {
    // Asked as one the person neither wrote in nor watches, which
    // orchestrates nobody, so that only what a carry would break keeps
    // it; what it is in truth is said beside it. One that sleeps in a
    // holder's keeping is asked as it is where its screen can't be
    // told: its holder may have let it wake, and a carry of one waking
    // is refused.
    let held = cell.session.state == State::Ended && cell.session.host.is_none();
    let asked = Cell {
        on_screen: (!held || cell.on_screen.is_some()).then_some(false),
        driven: Some(false),
        orchestrates: Some(false),
        ..cell.clone()
    };
    let who = &cell.session.address;
    if let Some(going) = on_way(cell, unpaced) {
        return Err(format!(
            "{who}'s carry to {} at {} hasn't landed yet",
            going.to, going.at
        ));
    }
    let ask = |history: &History, takers: &[Machine], aside: Option<&str>| {
        let asked = std::slice::from_ref(&asked);
        carried(here, asked, reading, history, takers, aside, now)
    };
    // Asked first with no machine to go to and nothing remembered, so
    // that what keeps the session wherever it would go is said alone:
    // asked with them, why each machine was left out, or every carry
    // held, is said after it, which bears on none that stays.
    if let Choice::Nothing { why } = ask(&History::default(), &[], None)
        && !why.is_empty()
    {
        return Err(why);
    }
    unpaced.eased_today(here.name, now)?;
    match ask(unpaced, takers, aside) {
        Choice::Carry { to, .. } => Ok(to),
        // It says nothing of the session, and of no machine left out
        // or set aside: none was there to take one.
        Choice::Nothing { why } if why.is_empty() => Err(takes_none(here)),
        Choice::Nothing { why } => Err(why),
        // No sleep is chosen for a carry.
        Choice::Sleep { .. } => Err(format!("a sleep was chosen where {who}'s carry was asked")),
    }
}
