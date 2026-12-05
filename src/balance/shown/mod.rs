//! A reading of the realm's balance as a person reads it: a line saying
//! the realm and what its machines that cost money carry, a row for each
//! machine, and a sentence for each thing wrong saying what it means and
//! what follows.

use std::fmt::Write as _;

use super::{Flag, IMBALANCE, Load, Paid, Reading};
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
/// stands lively is over, then the flags held most of the last ten
/// minutes.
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
    if let Some(held) = reading.held.as_ref().filter(|held| !held.is_empty()) {
        let named: Vec<String> = held.iter().map(short).collect();
        sentences.push((
            "held",
            format!("{}, in most of the last ten minutes", named.join(", ")),
        ));
    }
    sentences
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

/// What an imbalanced realm means: which machine carries most, which
/// least, and where new work leans.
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
    format!(
        "{} carries {}{}, {} {}{}; place weighs headroom, so new work leans to {} \
         until the two even out",
        unmarked(&most.machine),
        percent(most.load),
        per_core(most, true),
        unmarked(&least.machine),
        percent(least.load),
        per_core(least, false),
        unmarked(&least.machine),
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
