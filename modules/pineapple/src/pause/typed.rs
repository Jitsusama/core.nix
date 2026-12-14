//! The one line a resume Joel typed ends on: what it resumed, what its
//! undo left and why, and whether agents carry on. They do within a
//! minute only where nothing holds them still. A stop on everything
//! that stands after the resume holds every agent, whether Joel said
//! it here, it was said in Slack or widened, or another machine gave
//! it. One that couldn't be read may stand, and holds every agent
//! again once it reads so: what went unread is named, so it can be
//! found. A stop on less that stands still holds what it names,
//! and is counted whether or not another went unread. A step the
//! undo couldn't take holds what it names, but for the one that only
//! couldn't write down what was undone. What a stop paused here
//! that couldn't be read is undone by nothing, so it is named. And
//! a stop that another machine gave this one leaves refused the
//! starts its script refused here, which no resume typed here lets
//! go. So the line says of each no more than is so.

use std::fs;
use std::path::Path;

use super::reach::Reached;
use super::told::said_held;
use super::words::{and, closed, listed, nameless, one_line};
use super::{Took, carry, file_of, undoing};
use crate::resume;

/// What a resume Joel typed came to, as [`line`] says it.
pub struct Typed<'a> {
    /// The stops it marked resumed, by id.
    pub resumed: &'a [String],
    /// How each machine took the undo; none where nothing was undone.
    pub undone: &'a [Took],
    /// What stops resumed still hold, read where nothing was undone
    /// ([`left`](super::left)).
    pub left: &'a [String],
    /// Why the plan to undo by couldn't be read, where it couldn't.
    /// No undo was taken here then, and only the daemon tries what is
    /// left, where it read a plan of its own.
    pub unplanned: Option<&'a str>,
    /// The stops among those resumed whose script refused agents'
    /// starts here for another machine ([`refused_here`]).
    pub refused: &'a [String],
    /// The stop on everything that stands after it, by id, if one does
    /// ([`after`]).
    pub stands: Option<&'a str>,
    /// What else stands after it, or may ([`after`]).
    pub beside: &'a Beside,
    /// Why the resume itself couldn't be kept, where it couldn't.
    pub unkept: Option<&'a str>,
}

/// What stands after a resume beside a stop on everything, as
/// [`after`] reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Beside {
    /// How many live stops stand that reach less than everything.
    pub narrower: usize,
    /// What went unread and why, where a stop may stand unseen: what
    /// holds every undo back where something does, and else what went
    /// unread first. It is the stops' folder, which couldn't be
    /// listed whole, or a record in it, each by its path.
    pub unread: Option<String>,
    /// Whether a look undoes nothing as the stops read: a stop here
    /// that isn't yet undone went unread, which holds every stop's
    /// undo back until a look reads it, or finds it gone from a
    /// folder that lists.
    pub held: bool,
    /// The record of what a stop paused here that gave none, by its
    /// path with why, the first of them, or ahead of any their folder
    /// where it didn't list whole: nothing undoes what such a stop
    /// froze or stopped while it reads so.
    pub unpaused: Option<String>,
    /// Each other machine noted as holding still, or as one that may
    /// hold, a copy of a stop resumed here ([`carry::resume_owed`]),
    /// with the realm it is noted in:
    /// only the daemon gives it the resume, at a look where the
    /// machine doesn't wait to be tried again, so until then its
    /// agents may stay stopped whatever was undone here.
    pub carried: Vec<Reached>,
    /// What went unread of the stops given to other machines, by its
    /// path, the first of them: a note, their folder, or the record
    /// of a stop a note says a machine holds
    /// ([`carry::resume_owed`]). A machine holding such a stop is
    /// named by nothing here, and is given no resume, or no end,
    /// while it reads so.
    pub carried_unread: Option<String>,
}

/// What [`line()`] says of the machines still to be given a stop's
/// resume: of what each holds it says nothing, since one of them may
/// hold no copy; of which stop nothing either, since it may be one
/// resumed before this; and of when only that the daemon tries, a
/// machine out of reach waiting up to an hour between tries and one
/// whose node refuses the resume being asked each minute. And where
/// a stop given to other machines, or what is noted of one, went
/// unread it says so and names it by its path, so it can be found:
/// a machine holding such a stop is given no resume while it reads
/// so, and of a note torn under a stop resumed nothing here mends
/// that.
fn carried(beside: &Beside) -> String {
    let owed = still_owed(&beside.carried, RESUME_OWED, usize::MAX);
    let unread = beside.carried_unread.as_deref().map(given_unread);
    let mut said = String::new();
    for one in [owed, unread].into_iter().flatten() {
        said.push_str("; ");
        said.push_str(&one);
    }
    said
}

/// What a machine is still owed of a stop resumed here.
const RESUME_OWED: &str = "the resume of a stop resumed here";

/// What a machine is still owed of a stop whose record is kept here
/// no longer, which the daemon ends there ([`carry::end_owed`]).
const END_OWED: &str = "the end of a stop kept here no longer";

/// The most names a line of the list says of machines still owed
/// something before it only counts the rest: a line Joel reads at
/// each listing, which machines gone for good would otherwise fill.
/// The list says where the notes that name the rest are kept; a
/// resume's line, which says no such place, names each.
const OWED_MOST: usize = 8;

/// What is said of the `machines` still owed `what` of a stop, its
/// resume or its end; nothing of none. Each is named as it is said
/// ([`Reached::said`]), with its realm in brackets where it is
/// noted in one, so a name noted in two realms is said as two, which
/// it may be. A machine several stops' notes name is one, named
/// once. Machines apart by name or by realm that are said alike,
/// as only those not shown to the letter or of no name are, are
/// named once with how many are named so, those of no name by
/// their number, so the line counts
/// each one owed and never tells two as one. Past `most` names
/// the rest are counted, each of them.
fn still_owed(machines: &[Reached], what: &str, most: usize) -> Option<String> {
    let mut names: Vec<(String, Vec<_>)> = Vec::new();
    for one in machines {
        let (said, place) = (one.said(), one.place());
        match names.iter_mut().find(|(name, _)| *name == said) {
            Some((_, places)) if places.contains(&place) => {}
            Some((_, places)) => places.push(place),
            None => names.push((said, vec![place])),
        }
    }
    let of = |names: &[(String, Vec<_>)]| names.iter().map(|(_, at)| at.len()).sum::<usize>();
    let (are, each) = match of(&names) {
        0 => return None,
        1 => ("is", "it"),
        _ => ("are", "each"),
    };
    let (first, rest) = names.split_at(most.min(names.len()));
    let first: Vec<String> = first
        .iter()
        .map(|(name, places)| match places.len() {
            1 => name.clone(),
            several => {
                nameless(name, several).unwrap_or_else(|| format!("{name} ({several} named so)"))
            }
        })
        .collect();
    let said = match of(rest) {
        0 => listed(&first),
        more => format!("{} and {more} more", first.join(", ")),
    };
    Some(format!(
        "{said} {are} still owed {what}, which the daemon gives, trying until {each} takes it"
    ))
}

/// What is said of `what`, by its path, that went unread of the
/// stops given to other machines.
fn given_unread(what: &str) -> String {
    format!(
        "a stop given to other machines, or what is noted of one, couldn't be \
         read here ({}), so agents on one may stay stopped",
        closed(what)
    )
}

/// What `pineapple stops` says, after the stops it lists, of stops
/// that may stand on other machines with none standing here for
/// them, a line each, as the stops under `state` and what is noted
/// of them read: the machines still owed the resume of a stop
/// resumed here, as a resume typed names them; the machines still
/// owed the end of a stop kept here no longer, as one lost or taken
/// away; and what went unread of the stops given to other machines,
/// as a resume typed says it. Each is what the daemon's notes say,
/// so of a machine it says may hold, not holds
/// ([`carry::resume_owed`]), and says where those notes are kept, so
/// a machine named can be found in them. A machine the daemon left
/// out of a resume or an end, its node answering that the act isn't
/// for it, is in no note: the journal alone names that one. A
/// machine the press of a stop on everything asked is owed that
/// stop's resume by the press, as [`unfinished`] says: it is named
/// here too only where the daemon gave it the stop as well, and so
/// is owed by both. Nothing where nothing is noted so.
#[must_use]
pub fn elsewhere(state: &Path) -> Vec<String> {
    let (resumes, unread) = carry::resume_owed(state);
    let noted = closed(&state.join(carry::CARRIED).display().to_string());
    let owed = |machines: &[Reached], what: &str| {
        let line = still_owed(machines, what, OWED_MOST)?;
        Some(format!(
            "{line}; the daemon's notes of what it gave are under {noted}"
        ))
    };
    let said = [
        owed(&resumes, RESUME_OWED),
        owed(&carry::end_owed(state), END_OWED),
        unread.as_deref().map(given_unread),
    ];
    said.into_iter().flatten().collect()
}

/// What `pineapple stops` says, after the stops it lists, of a stop
/// on everything that doesn't read as standing under `state` and
/// isn't all undone: what it holds here still, and each machine its
/// press asked that isn't resumed yet ([`super::left`]), as the
/// press's record keeps them: one the daemon gave the stop as well
/// is named by its notes too ([`elsewhere`]). One whose record went
/// unread may stand, which the list says before this, so the line
/// says only that it doesn't read as standing. It is what is kept
/// of the stop that is read, and the line says so: an undo whose
/// record took no write is undone and reads here as not, until a
/// write lands (`only_unwritten` in src/pause/undoing.rs). After it
/// comes what a stop paused here that couldn't be read, by its path
/// with why, as a resume typed says it (`left_paused`): nothing
/// undoes that, whatever stands, so the list doesn't pass it over.
/// Nothing where each stop stands or is undone and each record of
/// a pause reads.
#[must_use]
pub fn unfinished(state: &Path) -> Vec<String> {
    let left: Vec<String> = super::left(state)
        .iter()
        .map(String::as_str)
        .map(closed)
        .collect();
    let held = (!left.is_empty()).then(|| {
        format!(
            "a stop on everything that doesn't read as standing here isn't all undone, \
             as what is kept of it reads: still {}",
            left.join(", ")
        )
    });
    let unread = super::pauses_read(state).1;
    let unread = unread.first().map(left_paused);
    held.into_iter().chain(unread).collect()
}

/// What [`line`] says of what a stop paused that couldn't be read.
fn unpaused(beside: &Beside) -> String {
    let said = |what| format!("; {}", left_paused(what));
    beside.unpaused.as_deref().map_or_else(String::new, said)
}

/// What a typed resume says of `what`, a record of what a stop paused
/// here or their folder, that couldn't be read, by its path with why,
/// closed as the path of anything that went unread is.
fn left_paused(what: &str) -> String {
    format!(
        "what a stop paused here couldn't be read ({}), so what it froze, stopped or \
         refused here may stay so until it reads",
        closed(what)
    )
}

/// The line, ended. Where a stop on everything stands still, agents
/// are said to stay stopped at least until that stop is resumed too,
/// since it is one of however many stand, and what
/// an undo left or couldn't take is said bare: under Joel's own no
/// undo is tried while it stands, under another's one is, and the
/// line says neither. An undo taken under one is said to thaw, since
/// its sessions stay parked. Otherwise what is left is tried again
/// each minute, or, where a machine is among it, as a machine out of
/// reach is (`UNTIL_REACHED` in src/pause/undoing.rs), by the daemon
/// alone where no plan was read here,
/// which is said with why none was, and only the agents nothing was
/// left of are said to carry on. Where a stop not yet undone went
/// unread no look undoes, so what is left is said tried by no look
/// meanwhile ([`Beside::held`]). Agents aren't said to carry on where a stop may
/// stand unseen, since one on everything would hold them all: where
/// the stops couldn't all be read, or an undo's step says its own
/// stop's record couldn't be read or reads as standing, agents are
/// said to stay stopped, maybe, with what went unread named where
/// it is the folder or a record in it, so it can be found: one that
/// will never read ends every resume so until it is taken away. Nor
/// is it said of what a stop on less than everything, standing
/// still, names, which is counted whether or not another went
/// unread: such stops may between them name every agent, so those
/// that carry on beside them are said as any other agents. What a
/// stop names came from whoever said it, so each id and each thing
/// left is made plain, as the stops [`said`](super::said) names are. An id is
/// kept short as theirs are; a thing left is a whole list, of units
/// or of machines, so it is said whole, as it was before it was made
/// plain, each machine's name in it already said as the rule for
/// a name says one, where the list is built (`Reached::said`). A
/// thing left, the path of what went unread and why no plan was
/// read are closed as they are made
/// plain ([`closed`](super::words::closed)), so the line says such a
/// path as the list of stops and a press's warning say it; where the
/// resume itself couldn't be kept is the state folder's own path,
/// said as it comes. What a stop paused that couldn't
/// be read is named by its folder's path where that didn't list
/// whole, and else by the first such record's, with why, and counts
/// as something left. Starts a given stop refused in a realm are let
/// go by hand
/// with that realm named, as its script names it (src/pause/stop.sh);
/// the line names the realm as its mark does, a file's name. Each
/// other machine that holds, or may hold, a copy of a stop resumed
/// is named as still owed the resume, which the daemon alone gives,
/// at a look where the machine doesn't wait to be tried again, and
/// its agents are among those not said to carry on.
#[must_use]
pub fn line(typed: &Typed) -> String {
    let short = |names: &[String]| -> Vec<String> {
        names.iter().map(|name| one_line(name, " ")).collect()
    };
    let whole =
        |lists: &[String]| -> Vec<String> { lists.iter().map(|list| closed(list)).collect() };
    let resumed = short(typed.resumed).join(", ");
    let unkept = typed
        .unkept
        .map_or_else(String::new, |why| format!("; {why}"));
    let (act, tried) = match (typed.stands, typed.unplanned) {
        (Some(_), _) => ("thawing", String::new()),
        (None, None) if typed.beside.held => ("resuming", undoing::HELD_BACK.to_owned()),
        // Left with a plan read and nothing undone here, which the
        // command comes to only where another hand resumes a stop
        // between its undo and its read of what is left. A machine
        // among that may be out of reach, and how such a one waits
        // is true of whatever is left beside it.
        (None, None) if typed.left.iter().any(|one| one.ends_with(super::UNRESUMED)) => {
            ("resuming", undoing::UNTIL_REACHED.to_owned())
        }
        (None, None) => ("resuming", ", tried again each minute".to_owned()),
        (None, Some(why)) => (
            "resuming",
            format!(
                ", left to the daemon where it read a plan, as none could be read here ({}){}",
                closed(why),
                if typed.beside.held {
                    undoing::HELD_BACK
                } else {
                    ""
                }
            ),
        ),
    };
    let undone = || said_held(act, typed.undone, None, typed.beside.held);
    let body = if !typed.undone.is_empty() && typed.resumed.is_empty() {
        undone()
    } else if !typed.undone.is_empty() {
        format!("resumed {resumed}; {}", undone())
    } else if typed.left.is_empty() {
        format!("resumed {resumed}")
    } else {
        format!(
            "resumed {resumed}; still {}{tried}",
            whole(typed.left).join(", ")
        )
    };
    let refused = if typed.refused.is_empty() {
        String::new()
    } else {
        let stops: Vec<&str> = typed.refused.iter().map(String::as_str).collect();
        format!(
            "; agents' starts refused here by {} aren't let go by this resume, only by one \
             where the stop was said or by mycelium starts resume, with --realm for a \
             realm named",
            and(&stops)
        )
    };
    let holds = |one: &Took| one.failed.iter().any(|step| !undoing::only_unwritten(step));
    let unpaused = unpaused(typed.beside);
    let carried = carried(typed.beside);
    let some_left = !(typed.left.is_empty()
        && typed.refused.is_empty()
        && unpaused.is_empty()
        && carried.is_empty())
        || typed.undone.iter().any(holds);
    let unseen = |one: &Took| one.failed.iter().any(|step| undoing::may_stand(step));
    let narrower = match typed.beside.narrower {
        0 => None,
        1 => Some("1 other stop still stands, so what it names stays stopped".to_owned()),
        count => Some(format!(
            "{count} other stops still stand, so what they name stays stopped"
        )),
    };
    let may_stand = typed.beside.unread.is_some() || typed.undone.iter().any(unseen);
    let unread = typed
        .beside
        .unread
        .as_deref()
        .map_or_else(String::new, |what| format!(" ({})", closed(what)));
    let close = match (typed.stands, narrower) {
        (Some(id), _) => format!(
            "{} still stands, so agents stay stopped at least until it is resumed too",
            one_line(id, " ")
        ),
        (None, Some(narrower)) if may_stand => format!(
            "{narrower}; a stop that couldn't be read here may stand still{unread}, so \
             other agents may stay stopped too"
        ),
        (None, None) if may_stand => format!(
            "a stop that couldn't be read here may stand still{unread}, so agents may \
             stay stopped"
        ),
        (None, Some(narrower)) => {
            format!("{narrower}; any other agents carry on within a minute")
        }
        (None, None) if some_left => "other agents carry on within a minute".to_owned(),
        (None, None) => "agents carry on within a minute".to_owned(),
    };
    format!("{body}{refused}{carried}{unpaused}{unkept}; {close}\n")
}

/// What stands under `state` after a resume, from one read of its
/// stops ([`resume::read`]), so no stop is seen by one read and
/// missed by another. First the stop on everything that stands, by
/// id, if one does: Joel's own with its pause here
/// ([`stands`](super::stands)), and else any live stop whose record
/// reaches everything, as one said in Slack, one widened, or one
/// another machine gave this one, which parks every session as his
/// does. Then what stands beside it: how many live stops reach less
/// than everything, each holding what it names whatever was resumed,
/// and what of the stops went unread, among which one on everything
/// may stand unseen, named by its path so it can be found whatever
/// folder Joel types in. One in shadow holds nothing, so is neither.
/// And whether a stop kept paused here, not yet undone, is among what
/// went unread, as a look weighs it (`tend_minding`): where one is,
/// its record or its folder is what is named, ahead of any other, so
/// the one path on the line is of what holds the undo back.
#[must_use]
pub fn after(state: &Path) -> (Option<String>, Beside) {
    let stops = state.join("stops");
    let (standing, unread) = resume::read(&stops);
    let ids: Vec<String> = standing.iter().map(|stop| stop.id.clone()).collect();
    let live = || {
        standing
            .iter()
            .filter(|stop| stop.record["shadow"] == false)
    };
    let whole = |stop: &&resume::Standing| resume::reaches(&stop.record).contains(&"everything");
    let (paused, unpaused) = super::pauses_read(state);
    let stands = super::stands_among(&paused, &ids)
        .or_else(|| live().find(whole).map(|stop| stop.id.clone()));
    let holds = paused.iter().find_map(|(_, paused)| {
        let missed = undoing::unread_of(paused, &unread).filter(|_| paused["undone"].is_null())?;
        let file = file_of(paused["id"].as_str().unwrap_or_default());
        Some(match missed {
            resume::Missed::Record(why) => named(&stops, Some(&file), why),
            resume::Missed::Folder(why) => named(&stops, None, why),
        })
    });
    let held = holds.is_some();
    let unread = holds.or_else(|| first_unread(&stops, &unread));
    let narrower = live().filter(|stop| !whole(stop)).count();
    let (carried, carried_unread) = carry::resume_owed(state);
    let beside = Beside {
        narrower,
        unread,
        held,
        unpaused: unpaused.first().map(str::to_owned),
        carried,
        carried_unread,
    };
    (stands, beside)
}

/// What went unread of the folder `stops`, by its path with why: the
/// record kept there under `record`, or the folder itself for none.
fn named(stops: &Path, record: Option<&str>, why: &std::io::Error) -> String {
    match record {
        Some(stem) => format!("{}: {why}", stops.join(format!("{stem}.json")).display()),
        None => format!("{}: {why}", stops.display()),
    }
}

/// What a read of the folder `stops` left `unread` first, by its path
/// with why, as [`Beside`] names it where no undo is held back: for
/// whoever lists the stops or resumes them from that one read, and
/// reads no pause.
#[must_use]
pub fn first_unread(stops: &Path, unread: &resume::Unread) -> Option<String> {
    unread
        .first()
        .map(|(record, why)| named(stops, record, why))
}

/// What a read of the folder `stops` left `unread` of the record kept
/// there under the file name `stem`, by its path with why: the record,
/// or the folder where its listing didn't reach that record. None
/// where the record was read, whatever else wasn't.
#[must_use]
pub fn record_unread(stops: &Path, unread: &resume::Unread, stem: &str) -> Option<String> {
    unread.of(stem).map(|missed| match missed {
        resume::Missed::Record(why) => named(stops, Some(stem), why),
        resume::Missed::Folder(why) => named(stops, None, why),
    })
}

/// What is said of what went `unread` among the stops, as [`Beside`]
/// names it, where no resume's line says it: by `pineapple stops`
/// after the stops it lists, and by a resume that found no stop its
/// scope names. A stop that couldn't be read is left out of both, and
/// may stand. What went unread is said whole, plain and closed
/// ([`closed`](super::words::closed)): as the list, drawn through the
/// terminal kit, says it, so a press's warning in the journal does
/// too.
#[must_use]
pub fn unseen(unread: &str) -> String {
    format!(
        "a stop that couldn't be read here may stand ({})",
        closed(unread)
    )
}

/// Why a resume found no stop its scope names: `kept`, what it says of
/// the resume it kept, after what went `unread` where something did,
/// since the stop meant may be the one that couldn't be read.
#[must_use]
pub fn unfound(unread: Option<&str>, kept: String) -> String {
    match unread {
        Some(unread) => format!("{}; {kept}", unseen(unread)),
        None => kept,
    }
}

/// As [`unfound`], and ahead of it what a stop paused under `state`
/// that couldn't be read, where something there couldn't: a resume
/// that ended and undid nothing is likely typed for work that stays
/// frozen, which such a record leaves so whatever was resumed, as
/// listing the stops says too.
#[must_use]
pub fn unfound_under(state: &Path, unread: Option<&str>, kept: String) -> String {
    let why = unfound(unread, kept);
    match super::pauses_read(state).1.first() {
        Some(what) => format!("{}; {why}", left_paused(what)),
        None => why,
    }
}

/// The stops among `resumed` whose script refused agents' starts on
/// this machine when another gave it the stop, and that no resume
/// asked from there has let go since, as the marks beside each record
/// in `stops` say (src/pause/stop.sh): each by its id, with the realm
/// its mark names, as a file's, where it names one. A resume typed
/// here lets none of them go, and whether Joel has by hand isn't
/// known here, so the line says only what this resume doesn't do.
/// The script writes its mark before it asks, so a stop may be named
/// whose ask the node then failed, which errs toward saying held. One
/// run of it asks with no mark: a stop's later run on a machine, over
/// starts an earlier one kept as refused before it, where their list
/// doesn't say. That stop isn't named here, though its hold may have
/// landed on starts let go since.
/// Where the folder can't be listed, or a name in it can't be read,
/// no mark is seen there and nothing is said refused by it, as a
/// record that can't be read isn't seen. A mark names its realm as a
/// file's name does (`file_of`), so a name that holds anything else
/// after the dash is no mark; a dash with nothing after it is the
/// mark of a realm named by nothing, for which the script asks
/// mycelium's own starts, so it reads as the bare mark does. Nor is
/// a name a mark that ends as a record does, or as one being written,
/// a copy's being one that holds `.new` past a dot and ends in a
/// number, or that goes on from such a record's name past a dot: those are
/// the record and marks of another stop, whose id goes on from this
/// stop's mark. So a realm whose own name ends as a record does is
/// left unseen, and with it any realm of this stop whose name goes on
/// past a dot from what comes before that ending, or from what such
/// another stop's record is kept under; and what is by name another
/// stop's own mark is read as that stop's, though this one wrote it
/// for a realm holding a dot: a realm the module names holds no dot. And
/// another stop's marks are told from this one's only while its
/// record is there, which the mark of a stop's turn comes before. A
/// dash mark is let go by its own resume's mark,
/// a dash alone after it, and not by the bare one's.
#[must_use]
pub fn refused_here(stops: &Path, resumed: &[String]) -> Vec<String> {
    /// What the copy of a stop another machine's reader gave is
    /// being written under, where `name` is such a copy's: its
    /// record's name, `.new`, the realm of its run where it has one,
    /// and its shell's number (src/pause/carry/copies/keep.sh).
    fn being_copied(name: &str) -> Option<&str> {
        let (front, number) = name.rsplit_once('.')?;
        let numbered = !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit());
        // A realm's name is looked for first, since one may be `new`.
        let realmed = front.split_once(".new.").map(|(record, _)| record);
        let record = realmed.or_else(|| front.strip_suffix(".new"))?;
        numbered.then_some(record)
    }
    let mut names: Vec<String> = fs::read_dir(stops)
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .collect();
    names.sort();
    // What each record there, or one being written, is kept under.
    let records: Vec<&str> = names
        .iter()
        .filter_map(|name| {
            if let Some(record) = being_copied(name) {
                return Some(record);
            }
            let name = Path::new(name);
            let end = name.extension()?;
            (end == "json" || end == "new").then(|| name.file_stem()?.to_str())?
        })
        .collect();
    let mut refused = Vec::new();
    for id in resumed {
        let file = file_of(id);
        let stopped = format!("{file}.stopped");
        // Whether `name` is the record, or a mark, of another stop
        // whose id goes on from this one's.
        let anothers = |name: &str| {
            records.iter().any(|record| {
                let rest = name.strip_prefix(record);
                record.len() > file.len() && rest.is_some_and(|rest| rest.starts_with('.'))
            })
        };
        let marks = names
            .iter()
            .filter_map(|name| name.strip_prefix(&stopped).filter(|_| !anothers(name)));
        for mark in marks {
            // A realm's mark is a dash and its name as a file's;
            // mycelium's own is bare, or a dash alone. Anything else
            // is no mark of this stop's.
            let realm = match mark.strip_prefix('-') {
                Some(realm) if file_of(realm) == realm => Some(realm),
                None if mark.is_empty() => None,
                _ => continue,
            };
            if names.contains(&format!("{file}.resumed{mark}")) {
                continue;
            }
            let said = match realm.filter(|realm| !realm.is_empty()) {
                Some(realm) => format!("{id} (in {realm})"),
                None => id.clone(),
            };
            if !refused.contains(&said) {
                refused.push(said);
            }
        }
    }
    refused
}

#[cfg(test)]
mod tests;
