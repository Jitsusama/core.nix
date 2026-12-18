//! A reading of the realm's balance as a person reads it: a line saying
//! the realm and what its machines that cost money carry, a row for each
//! machine, a sentence for each thing wrong saying what it means and
//! what follows, and one saying whether the machines that cost money
//! pack.

mod flags;
mod prefers;

use std::fmt::Write as _;

use super::moves::{Unfit, place};
use super::{
    HELD_FROM, IMBALANCE, Lacks, Load, Pack, Paid, Reading, Unsaid, Verdict, VerdictHeld, WINDOW,
    WouldMove, why_kept,
};
use crate::node::demand::{MOST_NAME_BYTES, names_a_machine};
use crate::swarm::{BOLD, FAINT, RESET, drawn_width, fit, padded, unmarked};
use flags::{flagged, laden, listed, refusing, shorts};

/// The table's columns after the machine's name and how it stands, each
/// as wide as its header or its widest figure.
const COLUMNS: [&str; 8] = [
    "load",
    "memory",
    "processors",
    "stall",
    "busy",
    "idle",
    "per core",
    "facts",
];

/// How wide the column saying how a machine stands is: its longest word.
const STANDS: usize = "not ready".len();

/// Up to how many seconds old facts are said in seconds, past which in
/// minutes.
const SECONDS_UP_TO: i64 = 120;

/// Draws `reading` of `realm` for a person, `width` columns wide, in
/// colour where `colour` says.
#[must_use]
pub fn said(reading: &Reading, realm: &str, width: usize, colour: bool) -> String {
    let paint = |style: &str, text: &str| {
        if colour {
            format!("{style}{text}{RESET}")
        } else {
            text.to_owned()
        }
    };
    let mut head = String::new();
    let count = reading.machines.len();
    let noun = if count == 1 { "machine" } else { "machines" };
    let _ = write!(head, "{realm} · {count} {noun}");
    let ready = reading.machines.iter().filter(|one| one.ready).count();
    if ready < count {
        let _ = write!(head, ", {ready} ready");
    }
    match reading.imbalance {
        Some(spread) if spread > IMBALANCE => {
            let _ = write!(head, " · loads spread {spread:.2}, past {IMBALANCE:.2}");
        }
        Some(spread) => {
            let _ = write!(head, " · loads spread {spread:.2}");
        }
        None => {}
    }
    if let Some(paid) = &reading.paid {
        let _ = write!(head, " · {}", carried(paid));
    }
    // The head keeps to the width as the table under it does, its later
    // lines hung under the first.
    let mut out = crate::swarm::wrapped(&head, "", "  ", width);
    out.push('\n');
    // A machine's name is its own to say, so it is held to one line and
    // counted as it is drawn, and cut to leave its row room to say how it
    // stands, as the machines' table cuts its lines; drawn whole, nothing
    // is cut.
    let most = width.saturating_sub(2 + 2 + STANDS).max(1);
    let rows: Vec<(&Load, String, [String; 8])> = reading
        .machines
        .iter()
        .map(|one| (one, fit(&unmarked(&one.machine), most), figures(one)))
        .collect();
    let named = rows
        .iter()
        .map(|(_, name, _)| drawn_width(name))
        .max()
        .unwrap_or(0);
    let wides: Vec<usize> = COLUMNS
        .iter()
        .enumerate()
        .map(|(at, column)| {
            rows.iter()
                .map(|(_, _, figures)| drawn_width(&figures[at]))
                .chain([column.len()])
                .max()
                .unwrap_or_default()
        })
        .collect();
    // As many columns as fit whole, in their order, as the machines' table
    // gives way, and a line naming the rest so none goes unsaid; a pipe
    // has every one.
    let mut reach = 2 + named + 2 + STANDS;
    let shown = wides
        .iter()
        .take_while(|wide| {
            reach += 2 + **wide;
            reach <= width
        })
        .count();
    let mut header = format!("  {:named$}  {:STANDS$}", "", "");
    // A head is in capitals, as every table's is; the line naming what
    // was left out is a sentence, and says each as it is named.
    for (column, wide) in COLUMNS.iter().zip(&wides).take(shown) {
        let _ = write!(header, "  {:>wide$}", column.to_ascii_uppercase());
    }
    // With no column fitting, the header would be a blank line.
    if shown > 0 {
        let _ = writeln!(out, "{}", paint(FAINT, header.trim_end()));
    }
    for (one, name, figures) in &rows {
        // Padded by the cells it takes, which a format's width doesn't
        // count, so a wide name keeps the columns after it in line.
        let mut row = format!("  {}  {:STANDS$}", padded(name, named), stands(one));
        for (figure, wide) in figures.iter().zip(&wides).take(shown) {
            let _ = write!(row, "  {figure:>wide$}");
        }
        let _ = writeln!(out, "{}", row.trim_end());
    }
    if shown < COLUMNS.len() {
        // Wrapped as the sentences are, so the line saying what didn't fit
        // fits itself.
        let label = "  left out to fit";
        for line in wrapped(label, label, &COLUMNS[shown..].join(", "), width).lines() {
            let _ = writeln!(out, "{}", paint(FAINT, line));
        }
    }
    out.push('\n');
    for (word, rest) in sentences(reading) {
        out.push_str(&wrapped(&paint(BOLD, word), word, &rest, width));
    }
    out
}

/// What the machines that cost money carry, as the head says it: how
/// many there are, are stopped, are out of reach and take work, the
/// sessions those that take work hold, as a least where not all say
/// theirs, and how many of their cores are busy, on how many where not
/// all say. Those that take work come last with their sessions beside
/// them, so the sessions read as all of theirs and the cores after as
/// those of the ones that say.
fn carried(paid: &Paid) -> String {
    let cost = if paid.machines == 1 { "costs" } else { "cost" };
    let mut said = format!("{} {cost} money", paid.machines);
    if paid.stopped > 0 {
        let _ = write!(said, ", {} stopped", paid.stopped);
    }
    let unreached = paid
        .machines
        .saturating_sub(paid.ready.saturating_add(paid.stopped));
    if unreached > 0 {
        let _ = write!(said, ", {unreached} out of reach");
    }
    let _ = write!(said, ", {} ready", paid.ready);
    if paid.ready == 0 {
        return said;
    }
    let least = if paid.holding < paid.ready {
        "at least "
    } else {
        ""
    };
    let sessions = if paid.sessions == 1 {
        "session"
    } else {
        "sessions"
    };
    let _ = write!(said, " with {least}{} {sessions}", paid.sessions);
    if paid.cores > 0 {
        let share = paid.cores_busy / f64::from(paid.cores) * 100.0;
        if paid.measured < paid.ready {
            let _ = write!(
                said,
                ": {:.0} of {} cores busy ({share:.0}%) on the {} that {}",
                paid.cores_busy,
                paid.cores,
                paid.measured,
                if paid.measured == 1 { "says" } else { "say" }
            );
        } else {
            let _ = write!(
                said,
                ": {:.0} of their {} cores busy ({share:.0}%)",
                paid.cores_busy, paid.cores
            );
        }
    } else {
        said.push_str(": no cores said");
    }
    said
}

/// The sentences under the table, each as its word and the rest: what
/// each flag means, or that nothing is wrong, why each machine that
/// stands lively is over, each machine new work is kept off and why,
/// what each machine over would move and where, then the flags held
/// most of the last ten minutes, and last whether the machines that
/// cost money pack.
fn sentences(reading: &Reading) -> Vec<(&'static str, String)> {
    let mut sentences: Vec<(&str, String)> = if reading.flags.is_empty() {
        vec![(
            "nothing wrong",
            "no machine over while another has room, none stranded, every machine's \
             facts fresh"
                .to_owned(),
        )]
    } else {
        flagged(reading)
    };
    // A machine that stands lively is over though its queue names no
    // limit it is past, so why is said, or it reads as one out of room.
    sentences.extend(reading.machines.iter().filter_map(|one| {
        let why = one.lively.as_deref().filter(|_| lively_only(one))?;
        Some((
            "lively",
            format!(
                "{} is over though its queue names no limit it is past, since {}",
                unmarked(&one.machine),
                unmarked(why),
            ),
        ))
    }));
    // A machine cordoned, by its own word or its maker's marks, is
    // named with why, or its row, idle and with room, reads as one
    // that should be taking the work.
    sentences.extend(reading.machines.iter().filter_map(|one| {
        let why = why_kept(one.cordoned.as_deref()?);
        let off = named(&one.machine);
        let mut said = format!("new work is kept off {off} while another machine fits as well");
        if !why.is_empty() {
            let _ = write!(said, ", since {why}");
        }
        Some(("cordoned", said))
    }));
    sentences.extend(prefers::said(&reading.machines));
    // Those that refuse are named too, by the key they refuse by, or
    // their rows read as ones placement is passing over.
    sentences.extend(refusing(reading));
    // What a machine over would move is said beside why it is over,
    // with that nothing carries it, or the row reads as an act.
    let passed = passed_over(&reading.machines);
    sentences.extend(reading.machines.iter().filter_map(|one| {
        let would = one.would_move.as_ref()?;
        let said = would_move(&one.machine, would, passed.as_deref());
        Some(("would move", said))
    }));
    if let Some(held) = reading.held.as_ref().filter(|held| !held.is_empty()) {
        sentences.push((
            "held",
            format!(
                "{}, in most of the last ten minutes",
                shorts(held, reading).join(", ")
            ),
        ));
    }
    if let Some(said) = reading
        .pack
        .as_deref()
        .and_then(|pack| packs(pack, &reading.at))
    {
        sentences.push(("pack", said));
    }
    sentences
}

/// What the machine `from`, over, `would` move and where, as a person
/// reads it: the session by its address and the machine it would go
/// to, each named as a machine is ([`named`]), since an address is a
/// session's own word; that nothing carries it, where it names both;
/// and which of the two is wanting where it doesn't. Where it names
/// no machine and `passed` says which with room were passed over
/// ([`passed_over`]), it says those and not that none has room.
fn would_move(from: &str, would: &WouldMove, passed: Option<&str>) -> String {
    let off = named(from);
    let none = "none of its sessions is idle";
    match (would.session.as_deref(), would.to.as_deref(), passed) {
        (Some(session), Some(to), _) => format!(
            "{}, idle on {off}, to {}, which has room; said only, nothing carries it",
            named(session),
            named(to)
        ),
        (Some(session), None, None) => format!(
            "{}, idle on {off}, but no machine has room to take it",
            named(session)
        ),
        (Some(session), None, Some(passed)) => format!(
            "{}, idle on {off}, but it would go to no machine with room: {passed}",
            named(session)
        ),
        (None, Some(to), _) => format!("nothing off {off}, though {} has room: {none}", named(to)),
        (None, None, None) => format!("nothing off {off}: {none}, and no machine has room"),
        (None, None, Some(passed)) => format!(
            "nothing off {off}: {none}, and a session would go to no machine with room: {passed}"
        ),
    }
}

/// The machines of `loads` that take work and have room and yet are
/// no place a session would move to ([`place`]), with why, as a
/// sentence says them: those whose facts aren't fresh, then those
/// that refuse, each listed as machines are ([`listed`]). Of one
/// that refuses it says only what holds of a session, since runs may
/// go to it still. None where there is none, as where no machine has
/// room.
fn passed_over(loads: &[Load]) -> Option<String> {
    let of = |why: Unfit| -> Vec<&str> {
        (loads.iter())
            .filter(|one| place(one) == Some(Err(why)))
            .map(|one| one.machine.as_str())
            .collect()
    };
    let (stale, refusing) = (of(Unfit::Stale), of(Unfit::Refuses));
    let mut said = Vec::new();
    if !stale.is_empty() {
        let say = if stale.len() == 1 { "says" } else { "say" };
        said.push(format!("{} {say} no fresh facts", listed(&stale)));
    }
    if !refusing.is_empty() {
        let take = if refusing.len() == 1 {
            "takes of sessions only those that tolerate what it refuses by"
        } else {
            "take of sessions only those that tolerate what they refuse by"
        };
        said.push(format!("{} {take}", listed(&refusing)));
    }
    (!said.is_empty()).then(|| said.join("; "))
}

/// Whether the machines that cost money and take work pack, as a
/// person reads it: this minute's verdict with the reason and the
/// figures the pack holds for it, the runs held unplaced and those
/// nodes turned away as of `at`, when it was read
/// ([`Pack::turned_away`]), then what a follower's watch holds of
/// it, since a verdict is of its minute alone; then, or with no
/// verdict, the machines that don't say their figures and what they
/// lack ([`lacking`]), one fewer said beside them being said of as
/// many as do say, and no verdict beside them saying where those
/// that say hold more than they may fill alone; and last, those that
/// refuse work and so aren't weighed ([`unweighed`]). None where none
/// is weighed. No reason is made up: one more wanted for neither
/// reason the pack shows is said plainly, and figures it doesn't
/// hold aren't said as none.
fn packs(pack: &Pack, at: &str) -> Option<String> {
    if pack.machines == 0 {
        let refusing = refusers(pack)?;
        return Some(format!(
            "no machine that costs money takes work: {refusing}"
        ));
    }
    let alone = pack.machines == 1;
    let those = if alone {
        "the 1 machine that costs money and takes work".to_owned()
    } else {
        format!(
            "the {} machines that cost money and take work",
            pack.machines
        )
    };
    let Some(verdict) = pack.verdict else {
        let mut said = format!("no verdict this minute on {those}");
        let lacking = lacking(&pack.unsaid);
        if !lacking.is_empty() {
            let _ = write!(said, ", since {lacking}");
        }
        if pack.short {
            said.push_str("; those that say hold more than they may fill among themselves");
        }
        said.push_str(&unweighed(pack));
        return Some(said);
    };
    let their = if alone { "its" } else { "their" };
    let figures = figures_of(pack, their);
    let mut said = match verdict {
        Verdict::OneFewer => {
            let goes = pack.emptiest.as_ref().map_or_else(String::new, |one| {
                let sessions = if one.sessions == 1 {
                    "session"
                } else {
                    "sessions"
                };
                format!(
                    ", {} going first with its {} {sessions}",
                    named(&one.machine),
                    one.sessions
                )
            });
            let those = if pack.unsaid.is_empty() {
                those
            } else {
                let saying = pack.machines.saturating_sub(pack.unsaid.len());
                format!("the {saying} that say their figures, of {those},")
            };
            format!("this minute {those} fit on one fewer{goes}{figures}")
        }
        Verdict::OneMore => {
            let want = if alone { "wants" } else { "want" };
            let more = pack.more.filter(|many| *many > 1);
            let more = more.map_or_else(|| "one".to_owned(), |many| many.to_string());
            if let Some(short) = short_of(pack, their) {
                let memory =
                    memory_of(pack, their).map_or_else(String::new, |memory| format!("; {memory}"));
                format!("this minute {those} {want} {more} more, since {short}{memory}")
            } else if pack.roomy == 0 {
                let roomless = if alone {
                    "it has no room"
                } else {
                    "none of them has room"
                };
                format!("this minute {those} {want} {more} more, since {roomless}{figures}")
            } else {
                format!("this minute {those} {want} {more} more{figures}")
            }
        }
        Verdict::AsIs => {
            let stay = if alone {
                "stays as it is"
            } else {
                "stay as they are"
            };
            // With two or more, none is the one to go only where each
            // is kept, which is why an idle realm stays as it is.
            let each_kept = !alone && pack.emptiest.is_none() && pack.kept.len() >= pack.machines;
            let kept = if each_kept {
                ", each of them kept by its own word"
            } else {
                ""
            };
            format!("this minute {those} {stay}{kept}{figures}")
        }
    };
    said.push_str(&unplaced_of(pack));
    said.push_str(&pack.turned_away(pack.roomy, at));
    said.push_str(&laden(pack));
    if let Some(held) = &pack.held {
        said.push_str(&watched(held));
    }
    if let Some(would) = &pack.would {
        said.push_str(&would.said(named));
    }
    let lacking = lacking(&pack.unsaid);
    if !lacking.is_empty() {
        let _ = write!(said, "; {lacking}");
    }
    said.push_str(&unweighed(pack));
    Some(said)
}

/// What machines say they hold unplaced, as it follows a verdict's
/// figures: how many runs, of how many cores, and how long the one
/// held longest has waited, with that it was last said too long ago
/// to go by where it was, and what their placers' lists are short
/// of where they say. Nothing where none says it, or none is held
/// and the word is fresh.
fn unplaced_of(pack: &Pack) -> String {
    let Some(held) = &pack.unplaced else {
        return String::new();
    };
    let cores = if held.cores == 1 { "core" } else { "cores" };
    let (of, waited) = (held.cores, held.longest_seconds);
    let stale = if held.stale {
        ", as last said, over ten minutes ago"
    } else {
        ""
    };
    let listed = |short: u32| match short {
        0 => ", their lists short of no machine".to_owned(),
        1 => ", their lists short of 1 machine".to_owned(),
        short => format!(", their lists short of {short} machines"),
    };
    let stale = format!(
        "{stale}{}",
        held.machines_short.map_or_else(String::new, listed)
    );
    match held.runs {
        0 if held.stale => "; what is held unplaced was last said over ten minutes ago".to_owned(),
        0 => String::new(),
        1 => format!("; 1 run of {of} {cores} is held unplaced, for {waited} s{stale}"),
        runs => format!(
            "; {runs} runs of {of} {cores} are held unplaced, the longest for {waited} s{stale}"
        ),
    }
}

/// What ends the pack's sentence where machines that cost money refuse
/// work, so aren't weighed ([`refusers`]). Nothing where none does.
fn unweighed(pack: &Pack) -> String {
    refusers(pack).map_or_else(String::new, |refusing| format!("; {refusing}"))
}

/// The machines that cost money and refuse work, so aren't weighed,
/// as the pack's sentence says them: one by name, more counted and
/// [`listed`]. None where none does.
fn refusers(pack: &Pack) -> Option<String> {
    let refusing: Vec<&str> = pack.refusing.iter().map(String::as_str).collect();
    match refusing.as_slice() {
        [] => None,
        [one] => Some(format!("{} refuses work and isn't weighed", named(one))),
        many => {
            let count = many.len();
            let listed = listed(many);
            Some(format!("{count} refuse work and aren't weighed ({listed})"))
        }
    }
}

/// A machine's name as the pack's sentence and a cordon's say it: its own word
/// where it could be a machine's ([`names_a_machine`]) and holds a
/// letter or a digit, so one of dots and dashes alone isn't read as
/// the sentence's own marks. Any other is quoted as it was said,
/// uncleaned, so its quotes show how it is odd: in plain ASCII, with
/// a quote, a backslash and every character that isn't a printable
/// ASCII one drawn as its escape, so nothing in it closes its quotes
/// or looks as if it did. What is drawn between the quotes is cut at
/// as many characters as a machine's name may have bytes
/// ([`MOST_NAME_BYTES`]), never through an escape, saying so.
fn named(machine: &str) -> String {
    let worded = machine.bytes().any(|byte| byte.is_ascii_alphanumeric());
    if worded && names_a_machine(machine) {
        return machine.to_owned();
    }
    let mut said = String::new();
    let mut cut = "";
    for one in machine.chars() {
        let drawn = match one {
            '\'' => one.to_string(),
            _ if one.is_ascii() => one.escape_debug().to_string(),
            _ => one.escape_unicode().to_string(),
        };
        if said.len() + drawn.len() > MOST_NAME_BYTES {
            cut = " (cut short)";
            break;
        }
        said.push_str(&drawn);
    }
    format!("\"{said}\"{cut}")
}

/// The figures a verdict stands on, as they follow it: the cores
/// taken and kept free, and the share of the memory in use where the
/// pack holds it, since memory too keeps machines as they are.
/// Nothing where the pack doesn't hold the cores, never none of none.
fn figures_of(pack: &Pack, their: &str) -> String {
    let Some(((cores, taken), overhead)) =
        (pack.cores.zip(pack.cores_taken)).zip(pack.overhead_cores)
    else {
        return String::new();
    };
    let mut figures =
        format!("; {taken:.0} of {their} {cores} cores are taken, with {overhead} kept free");
    if let Some(memory) = memory_of(pack, their) {
        let _ = write!(figures, ", and {memory}");
    }
    figures
}

/// The share of the memory in use, where the pack holds it.
fn memory_of(pack: &Pack, their: &str) -> Option<String> {
    let mebibytes = |bytes: u64| f64::from(u32::try_from(bytes >> 20).unwrap_or(u32::MAX));
    let (memory, used) =
        (pack.memory.zip(pack.memory_used)).filter(|(memory, _)| mebibytes(*memory) > 0.0)?;
    let share = mebibytes(used) / mebibytes(memory);
    Some(format!(
        "{} of {their} memory is in use",
        percent(Some(share))
    ))
}

/// That more cores are taken than work may fill, where the pack
/// shows so: a half of those left once the overhead is set aside
/// ([`super::pack::may_fill`]), the cores of runs held unplaced
/// counting beside the taken once one has waited long enough to
/// ask for a machine. The taken are counted whole, a part
/// of a core being one, and what may be filled without its part, so
/// the two never read alike.
fn short_of(pack: &Pack, their: &str) -> Option<String> {
    let ((cores, taken), overhead) = (pack.cores.zip(pack.cores_taken)).zip(pack.overhead_cores)?;
    let fill = super::pack::may_fill(cores.saturating_sub(overhead));
    let held = super::pack::unplaced::Unplaced::asking(pack.unplaced.as_ref());
    let wanted = if held > 0.0 {
        format!(" and runs held unplaced want {held:.0} more")
    } else {
        String::new()
    };
    (taken + held > fill).then(|| {
        format!(
            "{:.0} of {their} {cores} cores are taken{wanted}, more than {:.0}, \
             half of those left with {overhead} set aside",
            taken.ceil(),
            fill.floor()
        )
    })
}

/// What a watch holds of the verdict, as it follows it: what it
/// counts, which is those of its last readings that said the same
/// verdict of the same machines with the same one to go, never as of
/// ten readings it may not have taken. A verdict not held says why:
/// counted on too few, with the fewest anything is held on; counted
/// on enough yet spared, which only one fewer is, by another reading
/// that wanted one more or kept the machine to go; or not yet, on a
/// watch that hasn't taken, since its count began, the readings it
/// holds one fewer on. A watch counts the reading in hand, so it
/// counts none only of one whose time it couldn't tell, where its
/// count begins again and it holds nothing, which is said rather
/// than a count of none.
fn watched(held: &VerdictHeld) -> String {
    let readings = held.readings;
    let counts = format!("the watch counts {readings} of its last readings saying the same");
    match (held.verdict, held.taken) {
        (Some(_), _) => format!("; held: {counts}"),
        (None, _) if readings == 0 => "; not held: the watch couldn't tell when this was read, \
                                       so it counts none and its count begins again"
            .to_owned(),
        (None, Some(taken)) => format!(
            "; not held yet: {counts}, and has taken {taken} of the {WINDOW} \
             it holds one fewer on since its count began"
        ),
        (None, None) if readings >= HELD_FROM => format!(
            "; not held, though {counts}: another of them wanted one more \
             or kept the machine to go"
        ),
        (None, None) => {
            format!("; not held: {counts}, and holds nothing on fewer than {HELD_FROM}")
        }
    }
}

/// Each way a machine's runs in hand stay unsaid, said once where any
/// weighed doesn't say them, since the reading can't tell which holds
/// ([`Lacks::RunsInHand`]): for good where its node reads no queue's
/// record, its own login's, one it is told of or one found in its
/// data home, or where node or harness is too old; and for a while
/// where its room wasn't heard lately, where the record its node
/// reads isn't kept now or can't be read, or where a run in hand,
/// running or waiting, has cores nothing says or covers
/// ([`crate::placement::cores_taken`]). No flag is named: a record
/// told of silences the node's own.
const RUNS_SAID: &str = "runs in hand stay unsaid for good where a machine's node reads no \
                         queue's record or is too old to pass them on, or its harness is too old \
                         to say them, and otherwise until its room is heard again, the record \
                         its node reads is kept again, or no run in hand is left whose cores \
                         nothing says or covers";

/// The machines weighed that don't say their figures, as the pack's
/// sentence says them: those that lack the very same things counted
/// together, the most first and those as many in the order they were
/// weighed, [`listed`] so that a few are named and the rest counted;
/// one alone named with what it lacks; and, where any lacks its runs
/// in hand, each way they stay unsaid. Nothing where none is.
fn lacking(unsaid: &[Unsaid]) -> String {
    let mut alike: Vec<(&[Lacks], Vec<&str>)> = Vec::new();
    for one in unsaid {
        let lacks = one.lacks.as_slice();
        match alike.iter_mut().find(|(same, _)| *same == lacks) {
            Some((_, machines)) => machines.push(&one.machine),
            None => alike.push((lacks, vec![&one.machine])),
        }
    }
    // A stable sort, so those as many stay in the order weighed.
    alike.sort_by_key(|(_, machines)| std::cmp::Reverse(machines.len()));
    let mut said: Vec<String> = (alike.iter())
        .map(|(lacks, machines)| {
            let many = machines.len() > 1;
            let lacks: Vec<&str> = lacks.iter().map(|lack| lacked(*lack, many)).collect();
            let lacks = lacks.join(", ");
            if let [one] = machines.as_slice() {
                format!("{} doesn't say {lacks}", named(one))
            } else {
                let count = machines.len();
                format!("{count} don't say {lacks} ({})", listed(machines))
            }
        })
        .collect();
    let runs = |one: &Unsaid| one.lacks.contains(&Lacks::RunsInHand);
    if unsaid.iter().any(runs) {
        said.push(RUNS_SAID.to_owned());
    }
    said.join("; ")
}

/// A thing a machine weighed doesn't say, as a sentence names it, of
/// one machine or of `many`.
fn lacked(lacks: Lacks, many: bool) -> &'static str {
    match (lacks, many) {
        (Lacks::FreshFacts, _) => "fresh facts",
        (Lacks::BusyShare, false) => "how busy its cores are",
        (Lacks::BusyShare, true) => "how busy their cores are",
        (Lacks::Cores, false) => "its cores",
        (Lacks::Cores, true) => "their cores",
        (Lacks::RunsInHand, false) => "what its runs in hand take",
        (Lacks::RunsInHand, true) => "what their runs in hand take",
        (Lacks::Memory, false) => "its memory",
        (Lacks::Memory, true) => "their memory",
        (Lacks::Room, _) => "a room",
    }
}

/// One machine's figures, in the order of [`COLUMNS`].
fn figures(one: &Load) -> [String; 8] {
    [
        percent(one.load),
        percent(one.memory),
        percent(one.processor),
        percent(one.stall),
        one.busy.to_string(),
        one.idle.to_string(),
        one.busy_per_core
            .map_or_else(|| "-".to_owned(), |each| format!("{each:.2}")),
        one.age.map_or_else(|| "-".to_owned(), dated),
    ]
}

/// A share from 0 to 1 as a whole percent, or a dash where unknown.
fn percent(share: Option<f64>) -> String {
    share.map_or_else(|| "-".to_owned(), |share| format!("{:.0}%", share * 100.0))
}

/// How facts stand to now, said shortly: how old they are, or after
/// a plus sign how far ahead they are dated, since an age below
/// nothing says nothing. As short as an age, so a clock running
/// ahead doesn't widen the column out of a narrow terminal.
fn dated(age: i64) -> String {
    if age < 0 {
        format!("+{}", aged(age.saturating_neg()))
    } else {
        aged(age)
    }
}

/// How old facts `seconds` old are, said shortly.
fn aged(seconds: i64) -> String {
    if seconds <= SECONDS_UP_TO {
        format!("{seconds} s")
    } else {
        format!("{} min", seconds / 60)
    }
}

/// How a machine stands, in a word: stopped where it takes no work
/// since its way in says it is stopped, and not ready where it takes
/// none otherwise; lively where it is over by the ceiling it is kept
/// lively to and its queue names no limit it is past; and refusing
/// where it isn't over and takes only work that tolerates a key,
/// whatever room it has.
fn stands(one: &Load) -> &'static str {
    if !one.ready && one.stopped.is_some() {
        "stopped"
    } else if !one.ready {
        "not ready"
    } else if lively_only(one) {
        "lively"
    } else if one.over {
        "over"
    } else if one.refuses.is_some() {
        "refuses"
    } else if one.room {
        "room"
    } else {
        "no room"
    }
}

/// Whether `one` takes work and is over by the ceiling it is kept lively
/// to while its queue names no limit it is past: one that says it is past
/// none and one too old to say read the same, as [`Load::past`] says.
fn lively_only(one: &Load) -> bool {
    one.ready && one.over && one.past.is_empty() && one.lively.is_some()
}

/// `word: rest` wrapped to `width`, each later line under the first word
/// of `rest`; `drawn` is `word` as it is drawn, which may hold escapes. A
/// word wider than a line, such as a long machine's name, is broken
/// across lines, as [`crate::swarm::wrapped`] breaks one, rather than
/// passing the edge.
fn wrapped(drawn: &str, word: &str, rest: &str, width: usize) -> String {
    let hung = " ".repeat(drawn_width(word) + 2);
    crate::swarm::wrapped(rest, &format!("{drawn}: "), &hung, width)
}

#[cfg(test)]
mod tests;
