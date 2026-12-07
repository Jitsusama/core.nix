//! A reading of the realm's balance as a person reads it: a line saying
//! the realm and what its machines that cost money carry, a row for each
//! machine, a sentence for each thing wrong saying what it means and
//! what follows, and one saying whether the machines that cost money
//! pack.

use std::fmt::Write as _;

use super::{
    Flag, HELD_FROM, IMBALANCE, Lacks, Load, Pack, Paid, Reading, Verdict, VerdictHeld, WINDOW,
    why_kept,
};
use crate::node::demand::{MOST_NAME_BYTES, names_a_machine};
use crate::swarm::{BOLD, FAINT, RESET, drawn_width, fit, padded, unmarked};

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
    for (column, wide) in COLUMNS.iter().zip(&wides).take(shown) {
        let _ = write!(header, "  {column:>wide$}");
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
/// then the flags held most of the last ten minutes, and last whether
/// the machines that cost money pack.
fn sentences(reading: &Reading) -> Vec<(&'static str, String)> {
    let mut sentences: Vec<(&str, String)> = if reading.flags.is_empty() {
        vec![(
            "nothing wrong",
            "no machine over while another has room, none stranded, every machine's \
             facts fresh"
                .to_owned(),
        )]
    } else {
        reading
            .flags
            .iter()
            .map(|flag| sentence(flag, reading))
            .collect()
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
    // A machine the node asked cordons is named with why, or its row,
    // idle and with room, reads as one that should be taking the work.
    sentences.extend(reading.machines.iter().filter_map(|one| {
        let why = why_kept(one.cordoned.as_deref()?);
        let off = named(&one.machine);
        let mut said = format!("new work is kept off {off} while another machine fits as well");
        if !why.is_empty() {
            let _ = write!(said, ", since {why}");
        }
        Some(("cordoned", said))
    }));
    // One that refuses by the cordon's key is named too, or its row
    // reads as one with room that placement is passing over.
    sentences.extend(reading.machines.iter().filter_map(|one| {
        let why = why_kept(one.refuses.as_deref()?);
        let mut said = format!("{} {TOLERATING}", named(&one.machine));
        if !why.is_empty() {
            let _ = write!(said, ", since {why}");
        }
        Some(("refuses", said))
    }));
    if let Some(held) = reading.held.as_ref().filter(|held| !held.is_empty()) {
        let named: Vec<String> = held.iter().map(short).collect();
        sentences.push((
            "held",
            format!("{}, in most of the last ten minutes", named.join(", ")),
        ));
    }
    if let Some(said) = reading.pack.as_deref().and_then(packs) {
        sentences.push(("pack", said));
    }
    sentences
}

/// Whether the machines that cost money and take work pack, as a
/// person reads it: this minute's verdict with the reason and the
/// figures the pack holds for it, then what a follower's watch holds
/// of it, since a verdict is of its minute alone; or, with no verdict,
/// each machine that doesn't say its figures and what it lacks. None
/// where none is weighed. No reason is made up: one more wanted for
/// neither reason the pack shows is said plainly, and figures it
/// doesn't hold aren't said as none.
fn packs(pack: &Pack) -> Option<String> {
    if pack.machines == 0 {
        return None;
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
        let lacking: Vec<String> = (pack.unsaid.iter())
            .map(|one| {
                let lacks: Vec<&str> = one.lacks.iter().map(|lack| lacked(*lack)).collect();
                format!("{} doesn't say {}", named(&one.machine), lacks.join(", "))
            })
            .collect();
        let mut said = format!("no verdict this minute on {those}");
        if !lacking.is_empty() {
            let _ = write!(said, ", since {}", lacking.join("; "));
        }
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
            format!("this minute {those} fit on one fewer{goes}{figures}")
        }
        Verdict::OneMore => {
            let want = if alone { "wants" } else { "want" };
            if let Some(short) = short_of(pack, their) {
                let memory =
                    memory_of(pack, their).map_or_else(String::new, |memory| format!("; {memory}"));
                format!("this minute {those} {want} one more, since {short}{memory}")
            } else if pack.roomy == 0 {
                let roomless = if alone {
                    "it has no room"
                } else {
                    "none of them has room"
                };
                format!("this minute {those} {want} one more, since {roomless}{figures}")
            } else {
                format!("this minute {those} {want} one more{figures}")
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
    if let Some(held) = &pack.held {
        said.push_str(&watched(held));
    }
    Some(said)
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

/// That fewer cores are free than are kept free, where the pack shows
/// so: the free ones counted whole, a part of a core being none, so
/// it never reads as many free as are kept.
fn short_of(pack: &Pack, their: &str) -> Option<String> {
    let ((cores, taken), overhead) = (pack.cores.zip(pack.cores_taken)).zip(pack.overhead_cores)?;
    let free = (f64::from(cores) - taken).max(0.0);
    (free < f64::from(overhead)).then(|| {
        format!(
            "{:.0} of {their} {cores} cores are free, fewer than the {overhead} kept free",
            free.floor()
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

/// A thing a machine weighed doesn't say, as a sentence names it.
fn lacked(lacks: Lacks) -> &'static str {
    match lacks {
        Lacks::FreshFacts => "fresh facts",
        Lacks::BusyShare => "how busy its cores are",
        Lacks::Cores => "its cores",
        Lacks::RunsInHand => "what its runs in hand take",
        Lacks::Memory => "its memory",
        Lacks::Room => "a room",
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
        one.age.map_or_else(|| "-".to_owned(), aged),
    ]
}

/// A share from 0 to 1 as a whole percent, or a dash where unknown.
fn percent(share: Option<f64>) -> String {
    share.map_or_else(|| "-".to_owned(), |share| format!("{:.0}%", share * 100.0))
}

/// How old facts `seconds` old are, said shortly.
fn aged(seconds: i64) -> String {
    if seconds <= SECONDS_UP_TO {
        format!("{seconds} s")
    } else {
        format!("{} min", seconds / 60)
    }
}

/// How a machine stands, in a word: lively where it is over by the
/// ceiling it is kept lively to and its queue names no limit it is past.
fn stands(one: &Load) -> &'static str {
    if !one.ready {
        "not ready"
    } else if lively_only(one) {
        "lively"
    } else if one.over {
        "over"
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

/// The sentence saying what `flag` means and what follows from it, as
/// its word and the rest.
fn sentence(flag: &Flag, reading: &Reading) -> (&'static str, String) {
    let load = |name: &str| reading.machines.iter().find(|one| one.machine == name);
    match flag {
        // A cool machine that refuses takes none of the work.
        Flag::HotWhileCool { hot, cool } if load(cool).is_some_and(|one| one.refuses.is_some()) => {
            (
                "hot while cool",
                format!(
                    "{hot} is over while {cool} has room, but {cool} {TOLERATING}",
                    hot = unmarked(hot),
                    cool = unmarked(cool),
                ),
            )
        }
        // A cordoned machine with room goes before one that is over,
        // so the cordon keeps work off the cool one only for a machine
        // with room that isn't cordoned, which is no fault of place's
        // weights. With none, the work still goes to the cordoned one.
        Flag::HotWhileCool { hot, cool }
            if load(cool).is_some_and(|one| one.cordoned.is_some()) =>
        {
            let said = if reading.machines.iter().any(takes_as_any) {
                format!(
                    "{hot} is over while {cool} has room, but {cool} is cordoned, so {ONLY_WHERE}",
                    hot = unmarked(hot),
                    cool = unmarked(cool),
                )
            } else {
                format!(
                    "{hot} is over while {cool} has room; new work should go to {cool}, \
                     cordoned as it is, since no machine that isn't has room, and each minute \
                     of this counts against place's weights",
                    hot = unmarked(hot),
                    cool = unmarked(cool),
                )
            };
            ("hot while cool", said)
        }
        Flag::HotWhileCool { hot, cool } => (
            "hot while cool",
            format!(
                "{hot} is over while {cool} has room; new work should go to {cool}, \
                 and each minute of this counts against place's weights",
                hot = unmarked(hot),
                cool = unmarked(cool),
            ),
        ),
        Flag::Stranded { machine, spent } if spent == "memory" => (
            "stranded",
            format!(
                "{machine}'s memory is nearly all used while its processors idle; \
                 work there waits on memory while the processors go unused",
                machine = unmarked(machine),
            ),
        ),
        Flag::Stranded { machine, .. } => (
            "stranded",
            format!(
                "{machine}'s processors are spent while half its memory or more is \
                 free; work there waits on processors while the memory goes unused",
                machine = unmarked(machine),
            ),
        ),
        Flag::Stale { machine } => {
            let old = load(machine)
                .and_then(|one| one.age)
                .map_or_else(|| "unknown".to_owned(), aged);
            (
                "stale",
                format!(
                    "{machine}'s facts are {old} old, too old to place by; its link may \
                     be slow or down, and placing there is placing blind",
                    machine = unmarked(machine),
                ),
            )
        }
        Flag::Imbalanced => ("imbalanced", imbalanced(reading)),
    }
}

/// What placement keeps of a cordoned machine, as the sentences of a
/// machine it would otherwise send new work to end. Of work that
/// doesn't tolerate the cordon's key, which weighs it as any machine.
const ONLY_WHERE: &str = "new work goes there only where no other machine fits as well";

/// What a machine that refuses by the cordon's key does, after its
/// name: the key is said as a start names it (`--tolerate`).
const TOLERATING: &str = "takes only work that tolerates `cordoned`";

/// Whether `one` takes new work as any machine does: ready, with room,
/// and neither cordoned nor refusing by the cordon's key.
fn takes_as_any(one: &Load) -> bool {
    one.ready && one.room && one.cordoned.is_none() && one.refuses.is_none()
}

/// What an imbalanced realm means: which machine carries most, which
/// least, and where new work leans, or would but for a cordon.
fn imbalanced(reading: &Reading) -> String {
    let mut known: Vec<&Load> = reading
        .machines
        .iter()
        .filter(|one| one.ready && one.load.is_some())
        .collect();
    known.sort_by(|a, b| b.load.unwrap_or(0.0).total_cmp(&a.load.unwrap_or(0.0)));
    let (Some(most), Some(least)) = (known.first(), known.last()) else {
        return format!("the machines' loads spread past {IMBALANCE:.2}");
    };
    let per_core = |one: &Load, long: bool| match (one.busy_per_core, long) {
        (Some(each), true) => format!(" and {each:.2} busy sessions a core"),
        (Some(each), false) => format!(" and {each:.2}"),
        (None, _) => String::new(),
    };
    // The machine a packer cordons is the emptiest, so where new work
    // is kept off the least loaded the lean is said as a cordon keeps
    // it, whatever the others are: one over, saturated or unheard
    // doesn't fit as well, and the work still goes to the cordoned.
    let leans = if least.refuses.is_some() {
        format!(
            "which would lean new work to {}, but it {TOLERATING}",
            unmarked(&least.machine)
        )
    } else if least.cordoned.is_some() {
        format!(
            "which would lean new work to {}, but it is cordoned, so {ONLY_WHERE}",
            unmarked(&least.machine)
        )
    } else {
        format!(
            "so new work leans to {} until the two even out",
            unmarked(&least.machine)
        )
    };
    format!(
        "{} carries {}{}, {} {}{}; place weighs headroom, {leans}",
        unmarked(&most.machine),
        percent(most.load),
        per_core(most, true),
        unmarked(&least.machine),
        percent(least.load),
        per_core(least, false),
    )
}

/// A flag in a few words, for the flags held.
fn short(flag: &Flag) -> String {
    match flag {
        Flag::HotWhileCool { hot, cool } => {
            format!("{} hot while {} cool", unmarked(hot), unmarked(cool))
        }
        Flag::Stranded { machine, .. } => format!("{} stranded", unmarked(machine)),
        Flag::Stale { machine } => format!("{} stale", unmarked(machine)),
        Flag::Imbalanced => "imbalanced".to_owned(),
    }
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
