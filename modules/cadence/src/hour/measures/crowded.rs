//! The machines over their room while another of their realm has room,
//! from each realm's `mycelium machines` answer (`elsewhere.rs`): work
//! that could go elsewhere waits on the one machine instead.
//!
//! One with nothing on it to move isn't counted, and the line names
//! each left out, so a machine wrongly set aside shows on the card. On
//! 14 December a cloud machine no session was on, busy with the runs
//! laid on it, was counted every hour and its owner asked where its
//! work should go. Which are empty is `elsewhere`'s reading, and every
//! doubt in it counts the machine; where a doubt counted one that says
//! it holds nothing, the line says the doubt, so its owner isn't sent
//! to look at a machine with nothing to move and no word why.
//!
//! A machine that is off, said stopped on a word that is none of a
//! running machine's, is neither: nothing is on it to move, and the
//! line names it as not judged. One out of reach, or said stopped
//! while it runs still, is judged by what a link last carried, and its
//! line says so, counted or set aside: the hour a machine is most
//! crowded is a likely one for its link to drop, and a figure of 0
//! there would read as met. That holds for the hour between two
//! reads. A row older says nothing of now, as a laptop's asleep all
//! night or one of a machine a node has forgotten was stopped, and is
//! named as not judged too.
//!
//! Two realms may list one machine. The row that knows most words its
//! line and says whether it is judged: one of now over one of a
//! machine that is off, that over what a link last carried, and that
//! over one too old, but that a link known to have carried the
//! machine after its stop was last said is over the stop, since the
//! machine ran after it: a stop's record left standing in one realm
//! doesn't silence another realm's fresh count (round 000446, F11).
//! Known is a time that reads, not ahead of the hour, and over ten
//! minutes after the stop's, the two being stamped by two clocks.
//! Every doubt between the two goes to the stop, the node's own word,
//! or a far machine's stamp alone could count a machine that is off,
//! each hour (round 000451, F12, F17). A machine counted on such a
//! link says the stop it passed over, so its owner knows why one
//! another realm calls off is asked of (round 000453, F22), and says
//! the carry is stamped after it, not that it came after: the order
//! is one clock's stamp against another's (round 000461, F14). A
//! stop is weighed whatever its own row is over, and one no crowded
//! row of its machine is beside says nothing (F6, F12).
//!
//! A stop that says no time known, none that reads or one over ten
//! minutes ahead of the hour, can't be set beside a carry's time;
//! one ahead by less stands as one said at the hour, the allowance two
//! clocks are given (round 000490, F17). Where its own row
//! is over its room while another has room it stands over every
//! carry, as it always has: a node of this build says a time with
//! every stop, so such a stop is another build's and may be a moment
//! old (round 000453, F2). Where its own row doesn't crowd, as one
//! of a machine idle when it was stopped, it stands over a carry
//! that says no time known either, the doubt going to the stop, and
//! under one whose time reads: standing over that too, it read the
//! machine off for as long as the record stood, though a link
//! carried it crowded since (round 000475, F22). A machine counted
//! past it says so, and that the stop says no time (round 000484,
//! F1, F2, F4), of whatever other stops it passed, or that it is
//! stamped ahead where its record says a time: there a clock is
//! wrong, not a build old (round 000494, F7, F13). That last is a
//! known wrong: a machine just stopped, noted by a node whose clock
//! is over ten minutes fast, is counted on what a link carried
//! before the stop, for as long as that carry is within the hour
//! and the hour is over ten minutes short of the stamp, so an hour
//! at most (F1; round 000502, F1, F9, F18). Its other half is left
//! as it was: a stop stamped ahead whose own row crowds stands over
//! every carry, and its machine reads off with no word of the
//! stamp, on the doubt alone, since the reason given above is
//! another build's and not a clock's (round 000502, F4).
//!
//! The allowance is the stop's alone, on purpose: a carry stamped a
//! second ahead of the hour still lies under every stop, which fails
//! toward saying nothing, where a carry allowed ahead would count a
//! machine on a far clock's word alone (F11).
//!
//! What a machine holds is another matter: each realm's node counts
//! its own realm's held sessions, so a machine that is judged holds
//! nothing only where every row of it says so but one of a machine
//! that is off, however old the row and whatever room its realm has:
//! a row over its room where no machine of its realm has room words
//! no line, and still says what its node holds (F20). A row of now
//! holding nothing doesn't unsay what another realm's node last held
//! (round 000439, F23), within the hour or past it: a link down that
//! long has had no way to uncount them, and the row of now shows the
//! machine runs (round 000443, F1). A machine so counted, whose own
//! wording row says it holds nothing, says another realm's row
//! counted it (F10).
//!
//! The line goes into its owner's ask as cadence's own words, and a
//! machine's name is whatever its row carries, so each is said by the
//! letters a name is made of and no longer than one ([`plain`]).

use std::collections::BTreeSet;

use super::{Class, Measure, count, resuming};
use crate::elsewhere::{self, Crowded};

/// This machine and its pi hosts, as the hour read them. A host
/// resuming lists its sessions as ended until each is started again,
/// and its node holds none of them, so this machine would read empty
/// in the hour it is most crowded. Other machines' hosts aren't read:
/// a session a host elsewhere lists as ended names that machine, and
/// only its own.
pub struct Hosts<'a> {
    /// This machine, by the kit's name for it: the system's, up to its
    /// first dot, which is its node's too unless the node was started
    /// under another (`--machine`).
    pub here: &'a str,
    /// When each pi host here last resumed, in seconds since the epoch
    /// (`hosts_started`); none where they couldn't be listed.
    pub started: Option<&'a [i64]>,
    /// The hour's moment, in seconds since the epoch.
    pub now: i64,
}

const SAYS: &str = "machines over their room while another has room";

/// What a counted machine's line says where a link last carried it
/// by a stamp after a stop another realm's row of it says still.
const PAST_A_STOP: &str =
    " as a link last carried it, stamped after a stop another realm's row still says,";

/// What it says where the stop it passed over says no time known:
/// nothing shows the carry was stamped after it.
const PAST_AN_UNTIMED_STOP: &str =
    " as a link last carried it, past a stop another realm's row says with no time known,";

/// What it says where the stop it passed over says a time over
/// [`AHEAD`] of the hour: its owner looks to a clock, not a build.
const PAST_A_STOP_AHEAD: &str = " as a link last carried it, past a stop another realm's row \
                                 stamps over ten minutes ahead of this hour,";

/// Why this machine is kept from empty, where it is: a pi host here
/// resumes, or its hosts couldn't be listed, which may be the same
/// hour.
fn kept(hosts: &Hosts<'_>) -> Option<&'static str> {
    match hosts.started {
        None => Some("this machine's pi hosts unlisted"),
        Some(started) if resuming(Some(started), hosts.now) => Some("a pi host here resumes"),
        Some(_) => None,
    }
}

/// Every machine the realms' `answers` name.
fn named(answers: &[String]) -> BTreeSet<String> {
    answers
        .iter()
        .filter_map(|answer| elsewhere::machines(answer))
        .flatten()
        .filter_map(|machine| machine["name"].as_str().map(str::to_owned))
        .collect()
}

/// The machines sessions sit on, as `sessions`, each realm's answer
/// naming its sessions, lists them, else why they can't be said. This
/// machine is among them where it is [`kept`] from empty, and why is
/// said beside them where no session listed put it there. That holds
/// only where a row among `named` is this machine by the kit's name:
/// where none is, a row under another name may be its, so none can be
/// told empty and why is the doubt.
fn sat_on(
    sessions: &[(String, String)],
    hosts: &Hosts<'_>,
    named: &BTreeSet<String>,
) -> Result<(BTreeSet<String>, Option<&'static str>), String> {
    let mut on = elsewhere::with_sessions(sessions)?;
    let Some(why) = kept(hosts) else {
        return Ok((on, None));
    };
    if !named.contains(hosts.here) {
        return Err(format!("{why} and no node names this machine"));
    }
    let alone = on.insert(hosts.here.to_owned());
    Ok((on, alone.then_some(why)))
}

/// What a row knows of its machine now ([`Knows::beside`] weighs one
/// beside another).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Knows {
    /// What a link last carried, longer ago than is judged by.
    Old,
    /// What a link last carried.
    Last,
    /// That its machine is off.
    Off,
    /// What its node says now.
    Now,
}

/// How long what a link last carried is judged by, in seconds: the
/// hour between two reads. A row that says no time, or one ahead of
/// the hour's, is judged, the doubt counting it, where no row says
/// its machine is off.
const CARRIED: i64 = 3600;

/// How long after a stop was last said a link must have carried its
/// machine to be known to have carried it after, in seconds. The stop
/// is stamped by the node that noted it, anew each time its way in
/// says so, and the carry by the far machine: with none, a far clock
/// a few seconds ahead counted a machine just stopped for its last
/// hour (round 000451, F17). A far clock further ahead than this
/// still does, once the hour passes its stamp (round 000453, F21).
const AFTER: i64 = 600;

/// How far ahead of the hour a stop may be stamped and be read as the
/// time it says ([`stop_said`]), in seconds: as far as a carry must
/// be after a stop, the two being one slack between two clocks, so
/// ten minutes where the crate's other bounds on a stamp ahead are
/// five (`hour::put`, `findings::gone`).
const AHEAD: i64 = AFTER;

/// How many machines with room, and how many things a machine is
/// over, a line says by name before it counts the rest.
const NAMED: usize = 3;

/// How many letters of a thing a machine is over a line says, the
/// mark of a cut among them: twice the longest a node says,
/// `memory`. At a name's length three of them took two thirds of
/// what its owner's ask quotes of a line (`owing::LINE_MOST`), and
/// what the line says of a stop was cut away (round 000502, F14).
/// The widest line's case adds the sum up, as far as the machines
/// with room: their names go uncut, and an ask cuts among them.
const WORD: usize = 12;

/// What a line says a machine is over where its row's every word is
/// one no line can say.
const OVER_UNSAID: &str = "by no word that can be said";

/// What a line says of one machine whose name it can't say.
const UNNAMED: &str = "one whose name can't be said";

impl Knows {
    fn of(row: &Crowded, now: i64) -> Self {
        match (row.away, row.lost) {
            (true, _) => Self::Off,
            (false, false) => Self::Now,
            (false, true) if row.measured.is_some_and(|at| now - at > CARRIED) => Self::Old,
            (false, true) => Self::Last,
        }
    }

    /// Whether a row that knows this much judges its machine: one of
    /// now, or what a link last carried within the hour.
    fn judges(self) -> bool {
        matches!(self, Self::Now | Self::Last)
    }

    /// How much `row`, which knows this at the hour `now`, knows
    /// beside another row of its machine: the greater knows more. One
    /// of now is over every other and one too old under every other.
    /// Between them a stop stands over what a link last carried,
    /// unless the link is known to have carried the machine after it
    /// ([`AFTER`]): a carry that says no time, or one ahead of the
    /// hour, is under every stop, and at the bound the stop stands. A
    /// stop that says no time known ([`stop_said`]) stands over every
    /// carry where its own row crowds, and elsewhere over a carry
    /// with no time known alone (the module's note says why).
    /// Of two rows a link last carried, the later knows more.
    fn beside(self, row: &Crowded, now: i64) -> (u8, i64, bool) {
        match self {
            Self::Old => (0, 0, false),
            Self::Last => {
                let known = row.measured.filter(|at| *at <= now);
                (1, known.unwrap_or(i64::MIN), false)
            }
            Self::Off => {
                let bound = match stop_said(row, now) {
                    Some(said) => said.saturating_add(AFTER),
                    None if row.crowds() => i64::MAX,
                    None => i64::MIN,
                };
                (1, bound, true)
            }
            Self::Now => (2, 0, false),
        }
    }
}

/// When `row`'s stop was last said, as the hour `now` reads it, for
/// the stop's weight and for the clause a line says of it alike, so
/// the two are one reading (round 000490, F3, F20): [`Stop::of`] asks
/// this, so the clause is held to the weight by construction, and a
/// break of the reading there alone changes no answer. None is no time
/// known: none that reads, or one over [`AHEAD`] of the hour. That a
/// stop this reads as none, whose record says a time, is one stamped
/// ahead holds only while `near` is the one filter here: a second
/// reason to say none would be worded as a clock's (round 000502,
/// F11, F15).
/// One ahead by no more than that is read as the time it says, and
/// so stands as one said at the hour does, over every carry, none
/// of which reads ahead of the hour: the stop is stamped by its
/// node's clock and the hour by this machine's, and with none
/// allowed between them a stop a second ahead read as no time
/// known, so a machine just stopped was counted on what a link
/// carried before it (F17). One further ahead still is, where its
/// own row doesn't crowd: the known wrong the module's note says.
fn stop_said(row: &Crowded, now: i64) -> Option<i64> {
    let near = |said: &i64| *said <= now.saturating_add(AHEAD);
    row.stop_said.filter(near)
}

/// What a machine's rows say of a stop of it, the greater being what
/// a line says of a machine counted past them: of one that says its
/// time and one with no time known, the second, since the carry is
/// known to be stamped after the first and nothing is known of the
/// other (round 000490, F7, F11). One stamped ahead is between them:
/// it weighs as one with no time known, and says the time it has.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Stop {
    /// None of them says its machine is off.
    Unsaid,
    /// One says so and when ([`stop_said`]).
    Timed,
    /// One says so, at a time over [`AHEAD`] of the hour.
    Ahead,
    /// One says so, with no time known.
    Untimed,
}

impl Stop {
    fn of(row: &Crowded, now: i64) -> Self {
        match (stop_said(row, now), row.stop_said) {
            _ if !row.away => Self::Unsaid,
            (Some(_), _) => Self::Timed,
            (None, Some(_)) => Self::Ahead,
            (None, None) => Self::Untimed,
        }
    }
}

/// One machine over its room, as the rows of it read.
struct Judged {
    /// The first of the rows that know most, which words its line.
    row: Crowded,
    /// Whether each row of it says it holds nothing, whatever each
    /// knows beside the others, but one of a machine that is off.
    bare: bool,
    /// How much the rows that know most know.
    knows: Knows,
    /// What its rows say of a stop of it: one passed over, where the
    /// rows that know most know other than that its machine is off.
    stop: Stop,
    /// Whether a row of it is over its room while another of its
    /// realm has room. A row of a machine that is off may not be, nor
    /// one in a realm where none has room (`elsewhere::crowded`), and
    /// a machine with no row that is isn't one to count at all.
    crowds: bool,
}

/// Whether `row` may word its machine's line and say how much is
/// known of it: one that crowds, or one of a machine that is off. A
/// row over its room where none of its realm has room says only what
/// its node holds, though it be one of now beside a stop or a row
/// past the hour: its machine then reads off, or last carried long
/// ago, as before such rows were handed on, which is a choice and
/// not an oversight (round 000490, F4, F15).
fn weighs(row: &Crowded) -> bool {
    row.away || row.crowds()
}

/// Each machine over its room once, whichever realm's row of it comes
/// first: the first of the rows that know most of it words it, of
/// those that may ([`weighs`]), and every row of it says what it
/// holds but one of a machine that is off, which holds nothing to
/// move. A row past the hour says it too: alone it leaves the machine
/// unjudged whatever it held, and beside a row that judges it is the
/// only word of its realm's sessions. A machine none of whose rows
/// crowds is left out: only stops of it were read, or rows of realms
/// with no room, with nowhere for its work to go.
///
/// A machine is its name, in a realm and across them, so a row that
/// says none is no other row's: each is a machine of its own. Taken
/// as one by the name none of them said, a stop one realm said of
/// such a row stood over another realm's, and what one node held
/// kept in a machine another's holds nothing on (round 000513, F2,
/// F5, F11).
fn once(read: Vec<Vec<Crowded>>, now: i64) -> Vec<Judged> {
    let mut over: Vec<Judged> = Vec::new();
    for row in read.into_iter().flatten() {
        let (knows, stop) = (Knows::of(&row, now), Stop::of(&row, now));
        let (bare, crowds) = (row.bare() || row.away, row.crowds());
        let its = |held: &&mut Judged| !row.machine.is_empty() && held.row.machine == row.machine;
        let held = over.iter_mut().find(its);
        let Some(held) = held else {
            let first = Judged {
                row,
                bare,
                knows,
                stop,
                crowds,
            };
            over.push(first);
            continue;
        };
        held.bare &= bare;
        held.stop = held.stop.max(stop);
        held.crowds |= crowds;
        let more = knows.beside(&row, now) > held.knows.beside(&held.row, now);
        if weighs(&row) && (more || !weighs(&held.row)) {
            (held.row, held.knows) = (row, knows);
        }
    }
    over.retain(|held| held.crowds);
    over
}

/// The line: each kind of machine left out, as `(names, of one, of
/// several, why)`, and the `doubt` that counted one saying it holds
/// nothing.
fn says(left: &[(Vec<String>, &str, &str, &str)], doubt: Option<String>) -> String {
    let mut notes: Vec<String> = left
        .iter()
        .filter(|(names, ..)| !names.is_empty())
        .map(|(names, one, many, why)| format!("{}, {why}", some_of(names, one, many)))
        .collect();
    notes.extend(doubt);
    if notes.is_empty() {
        return SAYS.to_owned();
    }
    format!("{SAYS} ({})", notes.join("; "))
}

/// The measure of `answers`, each realm's `mycelium machines` answer. A
/// machine two realms both list is one machine, said once, and holds
/// nothing only where every row of it says so but one of a machine
/// that is off, whatever each row's age.
#[must_use]
pub fn crowded(
    answers: &[String],
    sessions: &[(String, String)],
    hosts: &Hosts<'_>,
    owner: &str,
) -> Measure {
    let read: Vec<_> = answers
        .iter()
        .filter_map(|answer| elsewhere::crowded(answer))
        .collect();
    // An hour no node named its machines in judged nothing, and a quiet 0
    // would read as met: that hid the builders' line for an hour on 16
    // November.
    if read.is_empty() {
        return Measure {
            key: "crowded".to_owned(),
            class: Class::Ship,
            says: format!("{SAYS} (no realm's node named its machines)"),
            now: 0.0,
            target: None,
            owner: owner.to_owned(),
            behind: Vec::new(),
        };
    }
    let on = sat_on(sessions, hosts, &named(answers));
    let aside = |row: &Crowded| on.as_ref().is_ok_and(|(on, _)| !on.contains(&row.machine));
    let (judged, unjudged): (Vec<_>, Vec<_>) = once(read, hosts.now)
        .into_iter()
        .partition(|m| m.knows.judges());
    let (empty, counted): (Vec<_>, Vec<_>) =
        judged.into_iter().partition(|m| m.bare && aside(&m.row));
    let names = |of: &[Judged], knows: Knows| {
        let of = of.iter().filter(|m| m.knows == knows);
        of.map(|m| m.row.machine.clone()).collect::<Vec<_>>()
    };
    let left = [
        (
            names(&empty, Knows::Now),
            "is over with no session on it",
            "are over with no session on them",
            "not counted",
        ),
        (
            names(&empty, Knows::Last),
            "is over with no session on it as a link last carried it",
            "are over with no session on them as a link last carried them",
            "not counted",
        ),
        (
            names(&unjudged, Knows::Off),
            "is off",
            "are off",
            "not judged",
        ),
        (
            names(&unjudged, Knows::Old),
            "was last carried over an hour ago",
            "were last carried over an hour ago",
            "not judged",
        ),
    ];
    // A machine that says it holds nothing, counted on a doubt: any,
    // where the sessions can't be said; this one, where only its hosts
    // kept it from empty.
    let doubt = match &on {
        Err(why) => counted
            .iter()
            .any(|m| m.bare)
            .then(|| format!("{why}, so none is set aside")),
        Ok((_, alone)) => alone
            .filter(|_| {
                counted
                    .iter()
                    .any(|m| m.bare && m.row.machine == hosts.here)
            })
            .map(|why| format!("{why}, so this machine is counted")),
    };
    let crowded: Vec<String> = counted.iter().map(counted_as).collect();
    Measure {
        key: "crowded".to_owned(),
        class: Class::Ship,
        says: says(&left, doubt),
        now: count(crowded.len()),
        target: Some(0.0),
        owner: owner.to_owned(),
        behind: crowded,
    }
}

/// A counted machine's own line: what it is over, that a link last
/// carried it where one did, stamped after a stop another realm's row
/// says still where it passed one over, or past one that says no time
/// known or a time well ahead, and that another realm's row of
/// it counted it where the row that words it says it holds nothing.
/// Without that last, its owner was sent to a machine whose own node
/// holds nothing, with no word why (round 000443, F10). A row of now
/// over a stop says nothing of it: its own node answers for it.
fn counted_as(m: &Judged) -> String {
    let last = match (m.knows == Knows::Last, m.stop) {
        (true, Stop::Timed) => PAST_A_STOP,
        (true, Stop::Ahead) => PAST_A_STOP_AHEAD,
        (true, Stop::Untimed) => PAST_AN_UNTIMED_STOP,
        (true, Stop::Unsaid) => " as a link last carried it,",
        (false, _) => "",
    };
    let others = if m.row.bare() && !m.bare {
        " counted by another realm's row of it,"
    } else {
        ""
    };
    let name = Some(plain(&m.row.machine)).filter(|name| lettered(name));
    format!(
        "{} is over its room ({}){last}{others} while {}",
        name.as_deref().unwrap_or(UNNAMED),
        over_as(&m.row.over),
        some_of(&m.row.roomy, "has room", "have room")
    )
}

/// What a machine is over as its line says it: the first three of
/// its node's words and how many more ([`sayable`]), since a row
/// carries as many as its node sends and the line goes whole into
/// its owner's ask. Each is said by [`WORD`] letters at most
/// ([`cut`]), after it is counted: judged said already by its cut
/// form, two things alike in their first twelve letters were said
/// as one and the second not counted (round 000505, F1, F6).
fn over_as(words: &[String]) -> String {
    let (first, more) = sayable(words);
    let said = first.iter().map(|word| cut(word)).collect::<Vec<_>>();
    match (said.is_empty(), more) {
        (true, _) => OVER_UNSAID.to_owned(),
        (false, 0) => said.join(", "),
        (false, more) => format!("{} and {more} more", said.join(", ")),
    }
}

/// A sayable word by [`WORD`] letters at most, the last of them a
/// mark where it is cut: said bare, a cut word read as its node's
/// own, and its owner looked for one no node says (round 000505, F3,
/// F19).
fn cut(word: &str) -> String {
    if word.chars().count() <= WORD {
        return word.to_owned();
    }
    let mut kept: String = word.chars().take(WORD - 1).collect();
    kept.push('…');
    kept
}

/// Some machines as a line says them: the first three whose names a
/// line can say ([`plain`]) and how many more, then `one` of a single
/// machine and `many` of several, since the line goes whole to the
/// card and to its owner's ask. On 10 December a crowded machine's
/// line named 54 with room. Each of `machines` is a machine whatever
/// its name, so the rest are counted from how many there are: counted
/// from the names that can be said, one with none went unnamed and
/// uncounted beside one with a name, in the notes of the machines left
/// out too, which this words (round 000508, F1, F2, F7, F15, F22).
/// The walk ends at the third name that can be said, so a realm of
/// many with room costs each counted machine's line no more (F19).
fn some_of(machines: &[String], one: &str, many: &str) -> String {
    let sayable = machines.iter().map(|name| plain(name));
    let first: Vec<String> = sayable.filter(|name| lettered(name)).take(NAMED).collect();
    let named = first.join(", ");
    match (first.len(), machines.len() - first.len()) {
        (0, 1) => format!("{UNNAMED} {one}"),
        (0, all) => format!("{all} whose names can't be said {many}"),
        (1, 0) => format!("{named} {one}"),
        (_, 0) => format!("{named} {many}"),
        (_, more) => format!("{named} and {more} more {many}"),
    }
}

/// The first three of a row's `words` a line may say, and how many
/// more it holds. A word is made sayable first, by a name's letters
/// ([`letters`]) and however many of them, and one left with no letter
/// or digit, or said already, takes no place and isn't counted: cut
/// to three first, a row's junk hid the one word that says what the
/// machine is over (round 000502, F2), and a word of a name's marks
/// alone still did (round 000505, F18). Judged said already after a
/// name's cut, two words alike for 63 letters were one (round 000508,
/// F3, F9, F24). The words seen are kept in a set and only
/// three of them to say, so a row of many costs no more than its
/// length: looked up in a list of every word kept, it cost that
/// squared (round 000505, F4, F13, F17).
fn sayable(words: &[String]) -> (Vec<String>, usize) {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut first: Vec<String> = Vec::new();
    for word in words {
        let word: String = letters(word).collect();
        if !lettered(&word) || seen.contains(&word) {
            continue;
        }
        if first.len() < NAMED {
            first.push(word.clone());
        }
        seen.insert(word);
    }
    let more = seen.len() - first.len();
    (first, more)
}

/// A machine's name as cadence's own line may hold it: the letters a
/// mesh name or a hostname is made of, and no more of them than a
/// hostname's label holds. The line goes unquoted into its owner's
/// ask, so a row can't word any of it by what it calls its machine;
/// what a row says it is over goes by the same.
fn plain(name: &str) -> String {
    const LETTERS: usize = 63;
    letters(name).take(LETTERS).collect()
}

/// The letters of `word` a line may hold: those a name is made of.
fn letters(word: &str) -> impl Iterator<Item = char> {
    word.chars()
        .filter(|c| c.is_ascii_alphanumeric() || "-_.@".contains(*c))
}

/// Whether a word made sayable says anything: one of a name's marks
/// alone, or of nothing, names no machine and nothing one is over.
fn lettered(word: &str) -> bool {
    word.chars().any(|c| c.is_ascii_alphanumeric())
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod stop_tests;

#[cfg(test)]
mod words_tests;
