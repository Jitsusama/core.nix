//! The realm's machines, and the builders this machine sends Nix builds
//! to, drawn for a person: a row each, cut to the terminal's width, with
//! a line beneath for what about one is worth a look. One machine or
//! builder by its name is a few lines of what it is.
//!
//! Where a machine in reach says it links others itself, its row says
//! how many and its own lines name them, and under the rows one line
//! says how many worker machines in reach link another themselves: the
//! net as this node holds it. A machine names another only while a
//! session of that one's lives with it by that one's own word
//! ([`crate::facts::Machine::links`]), so two whose link stands with
//! no session between them count for nothing there, and a line that
//! counts none is no proof of a hub and its spokes.
//!
//! Where a machine's node says which build of mycelium it runs, by
//! the time that build was committed ([`crate::facts::Machine::revision`]),
//! its own lines say when, and under the rows one line says how many
//! of the machines in reach run the newest build any of them says, and
//! names those on an older one: which machines a change has reached,
//! without asking each. It tells builds apart by their commits' times
//! and names no commit, since a build holds none.
//!
//! Long because its tests sit beside it, drawing the tables at each width
//! they keep to, until they move to a file of their own.

use std::path::Path;

use crate::builders::Builder;
use crate::disk::Band;
use crate::facts::{Machine, Readiness, RunsBeside, Stopped};
use crate::guarded::Guarded;
use crate::room::Limit;
use crate::swarm::{GAP, Look, drawn_width, fit, padded, unmarked, wrapped};

/// How far a line's later lines are set in beneath its first.
const HANGING: &str = "  ";

/// How wide a label of one machine's facts is drawn, its widest.
const LABEL_WIDTH: usize = 8;

/// Bytes in a gigabyte, as disks are sold.
const GB: u64 = 1_000_000_000;

/// Bytes in a gibibyte, as memory is sold.
const GIB: u64 = 1 << 30;

/// Tenths at and past which an amount is said whole.
const WHOLE_FROM: u64 = 100;

/// The endings of an update that ask nothing of a person.
const SETTLED: [&str; 2] = ["done", "unchanged"];

/// The words of a machine's own health that ask for a person's look.
const AILING: [&str; 2] = ["watch", "bad"];

/// What each machine's row says, column by column, its heads in capitals.
const MACHINE_COLUMNS: [&str; 7] = [
    "MACHINE",
    "STATE",
    "BUSY",
    "MEMORY FREE",
    "DISK FREE",
    "POWER",
    "UPDATED",
];

/// What the column of how many machines each links itself is headed,
/// drawn only where a machine in reach says it links one.
const LINKS: &str = "LINKS";

/// Where that column stands: after a machine's name and state, so a
/// terminal too narrow for a whole row still shows it.
const LINKS_AT: usize = 2;

/// How many machines the builds' line names of a kind, those on an
/// older build the oldest first, before it counts the rest.
const OLDER_NAMED: usize = 4;

/// What each builder's row says, column by column.
const BUILDER_COLUMNS: [&str; 4] = ["BUILDER", "STATE", "JOBS", "SYSTEMS"];

/// `machines`, this machine's own first as its node answers them, then
/// `builders`, drawn as `look` says: a heading, a row each, the net's
/// line ([`net`]), and beneath them what about each is worth a look.
#[must_use]
pub fn table(machines: &[Machine], builders: &[Builder], look: &Look, guarded: &Guarded) -> String {
    let mut out = String::new();
    if machines.is_empty() {
        out.push_str("No machine of the realm has said what it is.\n");
    } else {
        let mut headings = MACHINE_COLUMNS.to_vec();
        let mut rows: Vec<Vec<String>> = machines.iter().map(|each| row(each, look)).collect();
        if machines.iter().any(|each| !linked(each).is_empty()) {
            headings.insert(LINKS_AT, LINKS);
            for (row, machine) in rows.iter_mut().zip(machines) {
                let links = linked(machine).len();
                let said = if links == 0 {
                    String::new()
                } else {
                    links.to_string()
                };
                row.insert(LINKS_AT, said);
            }
        }
        out.push_str(&columns(&headings, &rows, look));
        let under = [net(machines, guarded), builds(machines, look)];
        if under.iter().any(Option::is_some) {
            out.push('\n');
        }
        for line in under.iter().flatten() {
            out.push_str(&wrapped(line, "", HANGING, look.width));
        }
        let worth: Vec<String> = machines
            .iter()
            .flat_map(|each| worth_a_look(each, look))
            .collect();
        if !worth.is_empty() {
            out.push('\n');
            for line in worth {
                out.push_str(&wrapped(&line, "", HANGING, look.width));
            }
        }
    }
    if !builders.is_empty() {
        out.push('\n');
        let rows: Vec<Vec<String>> = builders.iter().map(builder_row).collect();
        out.push_str(&columns(&BUILDER_COLUMNS, &rows, look));
        for builder in builders {
            if let Some(said) = builder.said.as_deref().filter(|said| !said.is_empty()) {
                let said = unmarked(&format!("{}: {said}", builder.name));
                out.push_str(&wrapped(&said, "", HANGING, look.width));
            }
        }
    }
    out
}

/// `machine` said in a few lines, as `look` says: its row's facts each on
/// a line of their own, with what is worth a look about it after them.
#[must_use]
pub fn one(machine: &Machine, look: &Look) -> String {
    let what = [
        machine.model_name.as_deref().or(machine.model.as_deref()),
        machine.os.as_deref(),
        Some(machine.arch.as_str()),
    ];
    let cpu = [
        machine.cpu.model.clone(),
        machine.cpu.cores.map(|cores| format!("{cores} cores")),
        machine
            .cpu
            .busy
            .map(|busy| format!("{} busy", percent(busy))),
    ];
    let reaches: Vec<&str> = machine
        .reached
        .iter()
        .filter(|(_, reached)| **reached)
        .map(|(name, _)| name.as_str())
        .collect();
    let lines = [
        ("what", joined(what.iter().flatten().copied())),
        ("cpu", joined(cpu.iter().flatten().map(String::as_str))),
        ("memory", memory(machine)),
        ("disk", disk(machine)),
        ("power", power(machine)),
        ("health", health(machine)),
        ("reaches", reaches.join(", ")),
        ("links", linked(machine).join(", ")),
        ("updated", updated(machine, look)),
        ("build", build(machine, look)),
        ("taken", taken(machine, look)),
        (
            "measured",
            look.when(&machine.measured_at).unwrap_or_default(),
        ),
    ];
    let heading = unmarked(&format!("{}  {}", named(machine), state(machine)));
    let mut out = fit(&heading, look.width);
    out.push('\n');
    out.push_str(&labelled(&lines, look));
    for line in worth_a_look(machine, look) {
        out.push_str(&wrapped(&line, HANGING, "    ", look.width));
    }
    // What it took for the machines beside it is said of it alone
    // though none goes now: under the table that would be a line for
    // every worker machine for good.
    if let Some(took) = took_beside(machine) {
        out.push_str(&wrapped(&unmarked(&took), HANGING, "    ", look.width));
    }
    out
}

/// How many commands `count` is, in words.
fn commands(count: u64) -> String {
    let noun = if count == 1 { "command" } else { "commands" };
    format!("{count} {noun}")
}

/// What `machine` says of the runs it takes for the machines beside
/// it, where a link reaches it: one out of reach or stopped keeps what
/// it last said, which is no longer what it runs now.
fn says_beside(machine: &Machine) -> Option<&RunsBeside> {
    (machine.beside.as_ref()).filter(|_| machine.state == Readiness::Ready)
}

/// What `machine` runs now for the machines beside it, as it says in
/// its own facts: how many, for which machine each, and how many it has
/// taken since its node started. Nothing where none goes; a machine is
/// said only with one going ([`RunsBeside::heard`]).
fn runs_beside(machine: &Machine) -> Option<String> {
    let beside = says_beside(machine).filter(|beside| !beside.going.is_empty())?;
    let going: u64 = beside.going.values().map(|count| u64::from(*count)).sum();
    let named: Vec<String> = (beside.going.iter())
        .map(|(name, count)| format!("{name} {count}"))
        .collect();
    Some(format!(
        "{} runs {} for the machines beside it now ({}), and has taken {} since its node started",
        machine.name,
        commands(going),
        named.join(", "),
        beside.ran
    ))
}

/// What `machine` has taken for the machines beside it since its node
/// started, where none goes now ([`runs_beside`] says it where one
/// does) and it says it took any.
fn took_beside(machine: &Machine) -> Option<String> {
    let beside = says_beside(machine)?;
    (beside.going.is_empty() && beside.ran > 0).then(|| {
        format!(
            "{} has taken {} for the machines beside it since its node started",
            machine.name,
            commands(beside.ran)
        )
    })
}

/// `builder` said in a few lines, wrapped to `look`'s width.
#[must_use]
pub fn one_builder(builder: &Builder, look: &Look) -> String {
    let lines = [
        ("jobs", jobs(builder)),
        ("systems", builder.systems.join(", ")),
        ("supports", builder.supported.join(", ")),
        ("says", builder.said.clone().unwrap_or_default()),
    ];
    let heading = unmarked(&format!("{}  {}", builder.name, builder.state));
    let mut out = fit(&heading, look.width);
    out.push('\n');
    out.push_str(&labelled(&lines, look));
    out
}

/// Each of `lines` said under its label, its words wrapped to `look`'s
/// width beneath where the first began, the empty ones left out. What a
/// machine said of itself is held to one line first, so none of it acts
/// on the terminal.
fn labelled(lines: &[(&str, String)], look: &Look) -> String {
    lines
        .iter()
        .map(|(label, said)| (label, unmarked(said)))
        .filter(|(_, said)| !said.is_empty())
        .map(|(label, said)| {
            let first = format!("{HANGING}{label:<LABEL_WIDTH$}{GAP}");
            let rest = " ".repeat(drawn_width(&first));
            wrapped(&said, &first, &rest, look.width)
        })
        .collect()
}

/// `rows` under `headings`, each column as wide as its widest and as many
/// as fit `look`'s width whole, the first however narrow, every line cut
/// to it, the headings faint where it is drawn in colour. Each cell a
/// machine or builder said is held to one line before it is counted.
fn columns(headings: &[&str], rows: &[Vec<String>], look: &Look) -> String {
    let rows: Vec<Vec<String>> = rows
        .iter()
        .map(|row| row.iter().map(|cell| unmarked(cell)).collect())
        .collect();
    let rows = &rows;
    let widths: Vec<usize> = (0..headings.len())
        .map(|column| {
            rows.iter()
                .map(|row| drawn_width(&row[column]))
                .chain(std::iter::once(drawn_width(headings[column])))
                .max()
                .unwrap_or_default()
        })
        .collect();
    let mut reach = 0;
    let shown = widths
        .iter()
        .take_while(|width| {
            reach += if reach == 0 { 0 } else { GAP.len() } + **width;
            reach <= look.width
        })
        .count()
        .max(1);
    let line = |said: Vec<&str>| {
        let drawn: Vec<String> = said
            .iter()
            .zip(&widths)
            .take(shown)
            .map(|(cell, width)| padded(cell, *width))
            .collect();
        fit(drawn.join(GAP).trim_end(), look.width)
    };
    let mut out = look.paint(crate::swarm::FAINT, &line(headings.to_vec()));
    out.push('\n');
    for row in rows {
        out.push_str(&line(row.iter().map(String::as_str).collect()));
        out.push('\n');
    }
    out
}

/// `machine`'s row, in [`MACHINE_COLUMNS`]' order.
fn row(machine: &Machine, look: &Look) -> Vec<String> {
    vec![
        named(machine),
        state(machine).to_owned(),
        machine.cpu.busy.map(percent).unwrap_or_default(),
        memory(machine),
        disk(machine),
        power(machine),
        updated(machine, look),
    ]
}

/// The machines `machine` says it links itself, where it is in reach:
/// what one out of reach last said, it links none of now.
fn linked(machine: &Machine) -> &[String] {
    if machine.state == Readiness::Ready {
        &machine.links
    } else {
        &[]
    }
}

/// Whether `machine` is a worker machine: a worker by the way this node
/// reached it, or given a worker's standing by what it declares, as one
/// is told where a build is passed on ([`crate::take::passed::whom`]).
fn is_worker_machine(machine: &Machine, guarded: &Guarded) -> bool {
    machine.worker || (machine.declared.as_ref()).is_some_and(|said| said.given_as_worker(guarded))
}

/// How many of the worker machines among `machines` in reach link
/// another of them themselves, of how many, as one line. One that names
/// only itself, a machine that is no worker machine or one out of reach
/// is not counted as linking.
///
/// Nothing where fewer than two are in reach, which make no net, nor
/// where the first of `machines`, this machine's own, is one itself:
/// only a link's end says what a machine links, so a worker machine's
/// node holds neither its own links nor any other's link with it, and
/// the count it could make would leave out every link it is an end of.
fn net(machines: &[Machine], guarded: &Guarded) -> Option<String> {
    if matches!(machines, [here, ..] if is_worker_machine(here, guarded)) {
        return None;
    }
    let worker_machines: Vec<&Machine> = machines
        .iter()
        .filter(|each| each.state == Readiness::Ready && is_worker_machine(each, guarded))
        .collect();
    if worker_machines.len() < 2 {
        return None;
    }
    let beside = |machine: &Machine, name: &String| {
        *name != machine.name && worker_machines.iter().any(|other| other.name == *name)
    };
    let linking = worker_machines
        .iter()
        .filter(|machine| machine.links.iter().any(|name| beside(machine, name)))
        .count();
    Some(format!(
        "Worker machines in reach that link another themselves: {linking} of {}.",
        worker_machines.len()
    ))
}

/// When the build that says `revision` was committed, in `look`'s
/// zone, where it is a time at all.
fn committed_at(revision: u64, look: &Look) -> Option<jiff::Zoned> {
    let second = i64::try_from(revision).ok()?;
    let at = jiff::Timestamp::from_second(second).ok()?;
    Some(at.to_zoned(look.now.time_zone().clone()))
}

/// When a build that says `revision` was committed, as `look` says a
/// time, with its year where `look` says its day alone and that year
/// is another than now's; or the revision itself where it is no time
/// `look` can say.
fn committed(revision: u64, look: &Look) -> String {
    let Some(at) = committed_at(revision, look) else {
        return revision.to_string();
    };
    let by_its_day = !(0..=6).contains(&(look.now.date() - at.date()).get_days());
    if by_its_day && !look.whole() && at.year() != look.now.year() {
        return at.strftime("%-d %b %Y").to_string();
    }
    look.when(&at.timestamp().to_string())
        .unwrap_or_else(|| revision.to_string())
}

/// The same to the second, and with its year past this week: what
/// tells apart two builds [`committed`] says alike, as mains landed
/// seconds apart are, or two of one day long past.
fn committed_to_the_second(revision: u64, look: &Look) -> String {
    let Some(at) = committed_at(revision, look) else {
        return revision.to_string();
    };
    let format = match (look.now.date() - at.date()).get_days() {
        _ if look.whole() => "%a %-d %b %Y %H:%M:%S %Z (%:z)",
        0 => "%H:%M:%S",
        1..=6 => "%a %H:%M:%S",
        _ => "%-d %b %Y %H:%M:%S",
    };
    at.strftime(format).to_string()
}

/// The revision of the build `machine`'s node says it runs, if it says
/// one: 0, which a build from a tree with no commit says, is none.
fn revision(machine: &Machine) -> Option<u64> {
    machine.revision.filter(|&revision| revision > 0)
}

/// Whether a build that says `revision` says it was committed further
/// past `look`'s now than a take lets a build in from
/// ([`crate::take::AHEAD`]), or at no time at all: one believed in
/// nothing by it, where any build a node could have taken is.
fn ahead(revision: u64, look: &Look) -> bool {
    let day = i64::try_from(crate::take::AHEAD.as_secs()).unwrap_or(i64::MAX);
    let latest = look.now.timestamp().as_second().saturating_add(day);
    i64::try_from(revision).map_or(true, |second| second > latest)
}

/// When the build `machine`'s node runs was committed, where its node
/// says, and that it is from too far ahead where it is.
fn build(machine: &Machine, look: &Look) -> String {
    let Some(revision) = revision(machine) else {
        return String::new();
    };
    let when = committed(revision, look);
    if ahead(revision, look) {
        format!("committed {when}, more than a day after now")
    } else {
        format!("committed {when}")
    }
}

/// Up to [`OLDER_NAMED`] of `each`, then how many more there are, as
/// the end of a sentence.
fn listed(each: impl ExactSizeIterator<Item = String>) -> String {
    let more = each.len().saturating_sub(OLDER_NAMED);
    let named: Vec<String> = each.take(OLDER_NAMED).collect();
    match more {
        0 => format!("{}.", named.join(", ")),
        more => format!("{} and {more} more.", named.join(", ")),
    }
}

/// How many of the `reached` machines run `newest`, the newest build
/// any of `said` says and can be believed in, with when it was
/// committed: then up to [`OLDER_NAMED`] of those on an older build,
/// the oldest first and each with when its own was committed, the
/// rest counted. Two builds whose times read alike are each said to
/// the second, so no machine is named as older beside the newest's
/// own time.
fn newest_and_older(said: &[(&str, u64)], newest: u64, reached: usize, look: &Look) -> String {
    let mut older: Vec<&(&str, u64)> = said
        .iter()
        .filter(|(_, revision)| *revision < newest)
        .collect();
    // Stable, so of two as old the one whose row is first is first.
    older.sort_by_key(|(_, revision)| *revision);
    let drawn: Vec<u64> = std::iter::once(newest)
        .chain(
            older
                .iter()
                .take(OLDER_NAMED)
                .map(|(_, revision)| *revision),
        )
        .collect();
    let when = |revision: u64| {
        let plain = committed(revision, look);
        let alike = drawn
            .iter()
            .any(|other| *other != revision && committed(*other, look) == plain);
        if alike {
            committed_to_the_second(revision, look)
        } else {
            plain
        }
    };
    let on_newest = said
        .iter()
        .filter(|(_, revision)| *revision == newest)
        .count();
    let mut line = format!(
        "Machines in reach that run the newest build said, committed {}: {on_newest} of \
         {reached}.",
        when(newest)
    );
    if !older.is_empty() {
        let each = older
            .iter()
            .map(|(name, revision)| format!("{name} ({})", when(*revision)));
        line.push_str(" Older: ");
        line.push_str(&listed(each));
    }
    line
}

/// How many of `machines` in reach run the newest build any of them
/// says, of how many, and which are on an older one
/// ([`newest_and_older`]), as one line; then how many say no build, as
/// a node too old to say, one a person built by hand, or one whose
/// link's end is too old to carry its word; then how many say one
/// committed more than a day after `look`'s now ([`ahead`]), which no
/// take lets in, so such a machine is neither the newest nor behind
/// it, and up to [`OLDER_NAMED`] of them by name.
///
/// Builds are told apart by their commits' times alone, so two commits
/// of one second read as one build, and a build of a branch committed
/// after main's newest reads as newer than it. A machine is believed
/// in what it says of itself, up to that day.
///
/// Where none of them says a build that can be the newest, the line
/// says so in place of a newest, where any says one at all. Nothing
/// where fewer than two machines are in reach, or none says a build.
fn builds(machines: &[Machine], look: &Look) -> Option<String> {
    use std::fmt::Write as _;

    let reached: Vec<&Machine> = machines
        .iter()
        .filter(|each| each.state == Readiness::Ready)
        .collect();
    if reached.len() < 2 {
        return None;
    }
    let said: Vec<(&str, u64)> = reached
        .iter()
        .filter_map(|each| Some((each.name.as_str(), revision(each)?)))
        .collect();
    let doubted: Vec<&str> = said
        .iter()
        .filter(|(_, revision)| ahead(*revision, look))
        .map(|(name, _)| *name)
        .collect();
    let newest = said
        .iter()
        .map(|&(_, revision)| revision)
        .filter(|&revision| !ahead(revision, look))
        .max();
    let mut line = match newest {
        Some(newest) => newest_and_older(&said, newest, reached.len(), look),
        None if doubted.is_empty() => return None,
        None => "No machine in reach says a build to go by.".to_owned(),
    };
    let says = |count: usize| if count == 1 { "says" } else { "say" };
    let unsaid = reached.len() - said.len();
    if unsaid > 0 {
        let _ = write!(line, " {unsaid} {} none.", says(unsaid));
    }
    if !doubted.is_empty() {
        let _ = write!(
            line,
            " {} {} one from more than a day after now: {}",
            doubted.len(),
            says(doubted.len()),
            listed(doubted.iter().map(|name| (*name).to_owned()))
        );
    }
    Some(unmarked(&line))
}

/// `machine`'s name as its row says it: marked where it is a worker, so
/// its facts read as its own word wherever its name is read.
fn named(machine: &Machine) -> String {
    if machine.worker {
        format!("{} (worker)", machine.name)
    } else {
        machine.name.clone()
    }
}

/// `builder`'s row, in [`BUILDER_COLUMNS`]' order.
fn builder_row(builder: &Builder) -> Vec<String> {
    vec![
        builder.name.clone(),
        builder.state.clone(),
        jobs(builder),
        builder.systems.join(", "),
    ]
}

/// What about `machine` is worth a person's look, a line each: an update
/// that ended unsettled, its own health ailing, a disk filling, the
/// queue's limits it is at, or what it runs for the machines beside it.
/// Each line is the machine's own words too, so it is held to one line
/// and drops what draws nothing.
fn worth_a_look(machine: &Machine, look: &Look) -> Vec<String> {
    let mut worth = Vec::new();
    if machine.worker {
        worth.push(format!(
            "{} is a worker machine: all it says of itself, its costs included, is its own word",
            machine.name
        ));
    }
    let update = machine.updated.as_ref();
    let step = update.and_then(|update| update["step"].as_str());
    if let Some(step) = step.filter(|step| !SETTLED.contains(step)) {
        let why = update
            .and_then(|update| update["why"].as_str())
            .unwrap_or("it said no more");
        let when = update
            .and_then(|update| update["at"].as_str())
            .and_then(|at| look.when(at))
            .map(|when| format!(" at {when}"))
            .unwrap_or_default();
        worth.push(format!("{}'s update {step}{when}: {why}", machine.name));
    }
    let word = machine.health.as_ref().map(|health| health.health.as_str());
    if word.is_some_and(|word| AILING.contains(&word)) {
        worth.push(format!("{}'s health is {}", machine.name, health(machine)));
    }
    match machine.disk_band {
        Some(Band::NearlyFull) => worth.push(format!("{}'s disk is nearly full", machine.name)),
        Some(Band::CriticallyFull) => worth.push(format!("{}'s disk is full", machine.name)),
        _ => {}
    }
    let over = machine.room.as_ref().and_then(|room| room.over.as_deref());
    if let Some(over) = over.filter(|over| !over.is_empty()) {
        let limits: Vec<&str> = over
            .iter()
            .map(|limit| match limit {
                Limit::Memory => "memory",
                Limit::Cpu => "processor",
            })
            .collect();
        worth.push(format!(
            "{} is at its queue's {} limit, so it starts no more heavy work",
            machine.name,
            limits.join(" and ")
        ));
    }
    worth.extend(runs_beside(machine));
    worth.iter().map(|line| unmarked(line)).collect()
}

/// How `machine`'s state reads: one whose link its node let rest as
/// `rested`, which is neither lost nor stopped by anyone.
fn state(machine: &Machine) -> &'static str {
    let rests = || machine.stopped.as_ref().is_some_and(Stopped::rests);
    match machine.state {
        Readiness::Ready => "ready",
        Readiness::Unreachable => "unreachable",
        Readiness::Stopped if rests() => "rested",
        Readiness::Stopped => "stopped",
    }
}

/// `share`, 0 to 1, as a whole percentage.
fn percent(share: f64) -> String {
    format!("{:.0}%", share * 100.0)
}

/// `bytes` in `unit`s, rounded to a tenth, or whole from ten.
fn amount(bytes: u64, unit: u64) -> String {
    let (bytes, unit) = (u128::from(bytes), u128::from(unit));
    let tenths = (bytes * 10 + unit / 2) / unit;
    if tenths >= u128::from(WHOLE_FROM) {
        format!("{}", (bytes + unit / 2) / unit)
    } else {
        format!("{}.{}", tenths / 10, tenths % 10)
    }
}

/// What of `machine`'s memory is free, of all it has.
fn memory(machine: &Machine) -> String {
    let free = machine.room.as_ref().map(|room| room.memory_available);
    match (free, machine.memory) {
        (Some(free), Some(all)) => format!("{} of {} GiB", amount(free, GIB), amount(all, GIB)),
        (None, Some(all)) => format!("? of {} GiB", amount(all, GIB)),
        _ => String::new(),
    }
}

/// What of `machine`'s disk is free, of all it has, and how it fills.
fn disk(machine: &Machine) -> String {
    let filling = match machine.disk_band {
        Some(Band::Filling) => ", filling",
        _ => "",
    };
    match (machine.disk_free, machine.disk) {
        (Some(free), Some(all)) => {
            format!("{} of {} GB{filling}", amount(free, GB), amount(all, GB))
        }
        (None, Some(all)) => format!("? of {} GB", amount(all, GB)),
        _ => String::new(),
    }
}

/// Where `machine` draws its power from, and its charge where it has one.
fn power(machine: &Machine) -> String {
    match machine.power {
        Some(power) if power.on_battery => match power.charge {
            Some(charge) => format!("battery {charge}%"),
            None => "battery".to_owned(),
        },
        Some(power) => match power.charge {
            Some(charge) => format!("mains {charge}%"),
            None => "mains".to_owned(),
        },
        None => String::new(),
    }
}

/// How `machine`'s last update went, and when.
fn updated(machine: &Machine, look: &Look) -> String {
    let Some(update) = machine.updated.as_ref() else {
        return String::new();
    };
    let step = update["step"].as_str().unwrap_or("said");
    match update["at"].as_str().and_then(|at| look.when(at)) {
        Some(when) => format!("{step} {when}"),
        None => step.to_owned(),
    }
}

/// How `machine`'s last take of a signed build ended: what it took,
/// by its kind and the build's name in the store, then how the take
/// ended, when, and why where it didn't stand. A build of mycelium
/// whose take stood is the one its node runs. Each part the fact
/// leaves out is left out here, and a fact holding none says nothing.
fn taken(machine: &Machine, look: &Look) -> String {
    let Some(taken) = machine.taken.as_ref() else {
        return String::new();
    };
    let word = |part: &str| taken[part].as_str().filter(|word| !word.is_empty());
    let build = word("path").map(|path| {
        Path::new(path)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or(path)
    });
    let what: Vec<&str> = [word("kind"), build].into_iter().flatten().collect();
    let ended = word("ended");
    if what.is_empty() && ended.is_none() {
        return String::new();
    }
    let when = word("at")
        .and_then(|at| look.when(at))
        .map(|when| format!(" {when}"))
        .unwrap_or_default();
    let why = word("why")
        .map(|why| format!(": {why}"))
        .unwrap_or_default();
    let how = format!("{}{when}{why}", ended.unwrap_or("ended"));
    if what.is_empty() {
        how
    } else {
        format!("{}, {how}", what.join(" "))
    }
}

/// How `machine` stands as its own health daemon says, with each part
/// that isn't good, or nothing where none says.
fn health(machine: &Machine) -> String {
    let Some(health) = machine.health.as_ref() else {
        return String::new();
    };
    let ailing: Vec<String> = health
        .parts
        .iter()
        .filter(|(_, word)| *word != "good")
        .map(|(part, word)| format!("{part} {word}"))
        .collect();
    if ailing.is_empty() {
        health.health.clone()
    } else {
        format!("{} ({})", health.health, ailing.join(", "))
    }
}

/// How many jobs `builder` takes at once, and whether it is lent.
fn jobs(builder: &Builder) -> String {
    let lent = if builder.lent { ", lent" } else { "" };
    format!("{}{lent}", builder.jobs)
}

/// `words` joined by commas, the empty ones left out.
fn joined<'a>(words: impl Iterator<Item = &'a str>) -> String {
    words
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    mod unanswered;
    use serde_json::json;

    use super::*;
    use crate::swarm::Shapes;

    /// The table as a node that guards no network draws it
    /// ([`super::table`]).
    fn table(machines: &[Machine], builders: &[Builder], look: &Look) -> String {
        super::table(machines, builders, look, &Guarded::of(&[]))
    }

    fn look(width: usize) -> Look {
        Look {
            width,
            colour: false,
            // UTC as jiff holds it, since a build has no zone database.
            now: "2026-11-12T17:00:00Z"
                .parse::<jiff::Timestamp>()
                .expect("a time")
                .to_zoned(jiff::tz::TimeZone::UTC),
            shapes: Shapes::default(),
        }
    }

    fn kestrel() -> Machine {
        serde_json::from_value(json!({
            "name": "kestrel", "measured_at": "2026-11-12T16:59:58Z", "state": "ready",
            "os": "NixOS 26.11", "system": "linux", "arch": "x86_64",
            "model": "Framework Laptop 13", "model_name": "Laptop 13",
            "cpu": {"model": "AMD Ryzen 7", "cores": 16, "busy": 0.42},
            "memory": 68_719_476_736_u64, "disk": 1_000_000_000_000_u64,
            "disk_free": 160_000_000_000_u64, "disk_band": "filling",
            "accelerators": [], "power": {"on_battery": false, "charge": 76},
            "room": {"said_at": "2026-11-12T16:59:50Z", "memory_available": 21_474_836_480_u64,
                "pressure": {"cpu": 10.0, "memory": 2.0, "io": 0.0},
                "takes": {"builds": 2, "vm_tests": 1}, "over": ["memory"]},
            "declared": null, "reached": {"home": true, "far": false},
            "updated": {"step": "done", "at": "2026-11-12T16:29:10Z"},
        }))
        .expect("a machine")
    }

    fn osprey() -> Machine {
        serde_json::from_value(json!({
            "name": "osprey", "measured_at": "2026-11-12T16:59:12Z", "state": "ready",
            "os": "macOS 26.6", "system": "macos", "arch": "aarch64",
            "model": "Mac16,8", "model_name": "MacBook Pro",
            "cpu": {"model": "Apple M4 Pro", "cores": 12},
            "memory": 51_539_607_552_u64, "disk": 994_000_000_000_u64,
            "disk_free": 130_000_000_000_u64, "accelerators": null,
            "power": {"on_battery": true, "charge": 100}, "room": null, "declared": null,
            "updated": {"step": "failed", "at": "2026-11-12T16:29:02Z",
                "why": "building the system failed (exit status: 1)"},
        }))
        .expect("a machine")
    }

    /// Osprey as tern, a worker, its update failing on a word wider than a
    /// line.
    fn tern() -> Machine {
        let mut tern = osprey();
        tern.name = "tern".to_owned();
        tern.worker = true;
        tern.updated = Some(json!({"step": "failed", "at": "2026-11-12T16:29:02Z",
            "why": "/nix/store/0c3f4a9b2d1e8f7a6b5c4d3e2f1a0b9c-nixos-system-tern failed"}));
        tern
    }

    fn skiff() -> Builder {
        serde_json::from_value(json!({
            "name": "skiff", "systems": ["x86_64-linux", "aarch64-linux"], "jobs": 4,
            "speed": 1.0, "supported": ["big-parallel"], "mandatory": [], "lines": ["standing"],
            "lent": true, "state": "unknown", "said": "it is reached through a jump host",
        }))
        .expect("a builder")
    }

    #[test]
    fn the_machines_are_a_row_each_then_whats_worth_a_look_then_the_builders() {
        let drawn = table(&[kestrel(), osprey()], &[skiff()], &look(120));
        assert_eq!(
            drawn,
            "MACHINE  STATE  BUSY  MEMORY FREE   DISK FREE                POWER         UPDATED\n\
             kestrel  ready  42%   20 of 64 GiB  160 of 1000 GB, filling  mains 76%     done 16:29\n\
             osprey   ready        ? of 48 GiB   130 of 994 GB            battery 100%  failed 16:29\n\
             \n\
             kestrel is at its queue's memory limit, so it starts no more heavy work\n\
             osprey's update failed at 16:29: building the system failed (exit status: 1)\n\
             \n\
             BUILDER  STATE    JOBS     SYSTEMS\n\
             skiff    unknown  4, lent  x86_64-linux, aarch64-linux\n\
             skiff: it is reached through a jump host\n"
        );
    }

    /// Kestrel, saying in its facts what it runs for the machines beside
    /// it as `beside` has it.
    fn kestrel_running(beside: &serde_json::Value) -> Machine {
        let mut said = serde_json::to_value(kestrel()).expect("its facts write");
        said["beside"] = beside.clone();
        serde_json::from_value(said).expect("a machine")
    }

    /// What the view draws of `machine`, in the table and of it alone.
    fn drawn_both(machine: &Machine) -> String {
        [
            table(std::slice::from_ref(machine), &[], &look(200)),
            one(machine, &look(200)),
        ]
        .concat()
    }

    /// `said` as it is kept once its link dropped and a new one was
    /// let in, before its node says the machine again.
    fn back_in_reach(said: &Machine) -> Machine {
        use crate::store::Store as _;
        let store = crate::store::memory::Memory::default();
        store.put_machine(said).expect("kept");
        crate::store::out_of_reach(&store, &said.name, 7, None, i64::MAX);
        let _ = crate::store::reached(&store, &said.name);
        (store.machines().into_iter())
            .find(|one| one.name == said.name)
            .expect("it is kept")
    }

    // A build a full machine's door turns away runs on the machine
    // beside it. Where it went is said under the table while it goes,
    // and of one machine asked for by name whenever it has taken any, so
    // the person sees their machines pass work between them.
    #[test]
    fn a_machine_running_for_the_worker_machines_beside_it_says_so() {
        let running = kestrel_running(&json!({"going": {"osprey": 1, "tern": 2}, "ran": 7}));
        let now = "kestrel runs 3 commands for the machines beside it now (osprey 1, tern 2), \
                   and has taken 7 since its node started";
        let drawn = table(std::slice::from_ref(&running), &[], &look(200));
        assert!(drawn.contains(now), "under the table: {drawn}");
        let drawn = one(&running, &look(200));
        assert!(drawn.contains(now), "and of it alone: {drawn}");
        assert_eq!(
            drawn.matches("has taken").count(),
            1,
            "what it took is said once: {drawn}"
        );
        let one_going = kestrel_running(&json!({"going": {"osprey": 1}, "ran": 1}));
        let drawn = table(&[one_going], &[], &look(200));
        assert!(
            drawn.contains(
                "kestrel runs 1 command for the machines beside it now (osprey 1), and has \
                 taken 1 since its node started"
            ),
            "one is one: {drawn}"
        );
        // With none going the table says nothing of it, and it alone
        // still says what it took.
        let idle = kestrel_running(&json!({"ran": 7}));
        let drawn = table(std::slice::from_ref(&idle), &[], &look(200));
        assert!(!drawn.contains("beside"), "nothing goes: {drawn}");
        let drawn = one(&idle, &look(200));
        assert!(
            drawn.contains(
                "kestrel has taken 7 commands for the machines beside it since its node started"
            ),
            "what it took: {drawn}"
        );
        assert!(
            !one(&kestrel(), &look(200)).contains("beside"),
            "one that says none of it says none"
        );
        let none_taken = kestrel_running(&json!({"going": {}, "ran": 0}));
        assert!(
            !one(&none_taken, &look(200)).contains("beside"),
            "one that says it took none says none"
        );
        // What it runs now is said only of a machine a link reaches:
        // one out of reach or stopped keeps what it last said.
        for (state, said) in [
            (Readiness::Unreachable, &running),
            (Readiness::Stopped, &running),
            (Readiness::Unreachable, &idle),
            (Readiness::Stopped, &idle),
        ] {
            let mut far = said.clone();
            far.state = state;
            let drawn = drawn_both(&far);
            assert!(!drawn.contains("beside"), "none of one unreached: {drawn}");
        }
        // Nor of one back in reach over a new link, until its node says
        // the machine again: what it said before the link dropped may
        // be another run of its node's, which has taken none.
        let back = back_in_reach(&running);
        let drawn = drawn_both(&back);
        assert!(
            back.state == Readiness::Ready && !drawn.contains("beside"),
            "none of one whose node has yet to say it again: {drawn}"
        );
        // Another machine's word is bounded where it is read: a name
        // with none going, one not named as a machine is and any past
        // sixteen are left out.
        let mut machines = serde_json::Map::new();
        for machine in 10..40 {
            machines.insert(format!("r{machine}"), json!(1));
        }
        machines.insert("quiet".to_owned(), json!(0));
        machines.insert("../up\u{1b}[2J".to_owned(), json!(1));
        machines.insert("a".repeat(65), json!(1));
        machines.insert("a@lab".to_owned(), json!(1));
        let many = kestrel_running(&json!({"going": machines, "ran": 40}));
        let drawn = one(&many, &look(400));
        assert!(
            drawn.contains("kestrel runs 16 commands") && drawn.contains("(a@lab 1, r10 1,"),
            "sixteen machines at most: {drawn}"
        );
        assert!(
            drawn.contains("r24 1)") && !drawn.contains("quiet 0") && !drawn.contains("../up"),
            "and only those named as machines with one going: {drawn}"
        );
        assert!(!drawn.contains("aaaa"), "nor one named too long: {drawn}");
        let none_going = kestrel_running(&json!({"going": {"osprey": 0}, "ran": 7}));
        assert_eq!(
            one(&none_going, &look(200)),
            one(&idle, &look(200)),
            "a machine said with none going is none going"
        );
        // A word that doesn't read is none, and costs no machine.
        for unread in [
            json!({"going": {"osprey": -1}, "ran": 7}),
            json!({"going": {"osprey": 1}, "ran": "7"}),
            json!("soon"),
        ] {
            let drawn = one(&kestrel_running(&unread), &look(200));
            assert!(!drawn.contains("beside"), "{unread} reads as none: {drawn}");
        }
        // Its name is its own word too, held to one line here as
        // every line under a machine is.
        for said in [&running, &idle] {
            let mut odd = said.clone();
            odd.name = "kes\u{1b}]0;x\u{7}trel\r".to_owned();
            let drawn = one(&odd, &look(200));
            assert!(
                drawn.contains("for the machines beside it")
                    && !drawn.contains(['\u{1b}', '\u{7}', '\r']),
                "its escape reached a page: {drawn:?}"
            );
        }
    }

    #[test]
    fn a_machine_said_stopped_reads_stopped_rather_than_out_of_reach() {
        let mut stopped = osprey();
        stopped.state = Readiness::Stopped;
        let drawn = table(&[stopped], &[], &look(120));
        let row = drawn.lines().nth(1).unwrap_or_default();
        assert!(
            row.starts_with("osprey   stopped "),
            "its row says it is stopped: {drawn}"
        );
    }

    #[test]
    fn no_line_passes_a_narrow_terminal() {
        let drawn = [
            table(&[kestrel(), osprey(), tern()], &[skiff()], &look(40)),
            one(&tern(), &look(40)),
            one_builder(&skiff(), &look(40)),
        ]
        .concat();
        let long: Vec<&str> = drawn
            .lines()
            .filter(|line| drawn_width(line) > 40)
            .collect();
        assert!(long.is_empty(), "lines past 40 columns: {long:?}");
    }

    #[test]
    fn a_machine_s_wide_words_pass_no_terminal_s_edge() {
        // A machine says its own words, which may be wide or piled with
        // marks: each takes the cells it is drawn in, not one a letter.
        let mut wide = osprey();
        wide.name = "heron".to_owned();
        wide.os = Some("港湾OS 26.6".to_owned());
        wide.model_name = Some("港湾のノードと、その隣のノード".to_owned());
        wide.updated = Some(json!({"step": "failed", "at": "2026-11-12T16:29:02Z",
            "why": format!("{} 失敗した", "構築".repeat(30))}));
        let mut piled = kestrel();
        piled.name = "egret".to_owned();
        piled.model_name = Some(format!("Lap{}top", "\u{301}".repeat(4000)));
        for width in [20, 40, 80] {
            let look = look(width);
            let drawn = [
                table(&[wide.clone(), piled.clone()], &[skiff()], &look),
                one(&wide, &look),
                one(&piled, &look),
            ]
            .concat();
            let long: Vec<&str> = drawn
                .lines()
                .filter(|line| drawn_width(line) > width)
                .collect();
            assert!(
                long.is_empty(),
                "lines past {width} columns: {long:?}\n{drawn}"
            );
            // Marks take no cell, so a pile is held by the cut's eight
            // steps a cell of its room instead.
            let past_cut: Vec<usize> = drawn
                .lines()
                .map(|line| line.matches('\u{301}').count())
                .filter(|marks| *marks > 8 * (width + 1))
                .collect();
            assert!(
                past_cut.is_empty(),
                "lines holding a pile past their cut at {width}: {past_cut:?}"
            );
        }
    }

    #[test]
    fn a_wide_name_keeps_the_columns_in_line_and_within_the_edge() {
        // Eight Han characters, two cells each: wider than the column's
        // other names in characters too, so counted by characters, or by
        // bytes, the column would be eight cells off its sixteen.
        let name = "港湾".repeat(4);
        let mut wide = osprey();
        wide.name.clone_from(&name);
        // Measured by Unicode's widths directly, not by the code under
        // test, as nothing here is coloured.
        let cells = <str as unicode_width::UnicodeWidthStr>::width;
        for width in [40, 120] {
            let drawn = table(&[kestrel(), wide.clone()], &[], &look(width));
            let at = |start: &str, word: &str| {
                drawn
                    .lines()
                    .find(|line| line.starts_with(start))
                    .and_then(|line| line.find(word).map(|at| cells(&line[..at])))
            };
            assert!(
                drawn.lines().all(|line| cells(line) <= width),
                "a line passed {width}:\n{drawn}"
            );
            for (start, word) in [
                ("MACHINE", "  STATE"),
                ("kestrel", "  ready"),
                (name.as_str(), "  ready"),
            ] {
                assert_eq!(
                    at(start, word),
                    Some(cells(&name)),
                    "at {width} {start:?}'s row left the wide name's column:\n{drawn}"
                );
            }
        }
    }

    #[test]
    fn drawn_whole_every_column_is_there_and_nothing_wraps() {
        // Into a pipe, a time says its day, date and zone, as a copy is
        // read later or elsewhere.
        assert_eq!(
            table(&[osprey()], &[], &look(crate::swarm::WHOLE)),
            "MACHINE  STATE  BUSY  MEMORY FREE  DISK FREE      POWER         UPDATED\n\
             osprey   ready        ? of 48 GiB  130 of 994 GB  battery 100%  failed Thu 12 Nov \
             2026 16:29 UTC (+00:00)\n\
             \n\
             osprey's update failed at Thu 12 Nov 2026 16:29 UTC (+00:00): building the system \
             failed (exit status: 1)\n"
        );
        assert_eq!(
            table(&[osprey()], &[], &look(80)).lines().nth(1),
            Some("osprey   ready        ? of 48 GiB  130 of 994 GB  battery 100%  failed 16:29"),
            "in a terminal, a time today was drawn otherwise than by its hour"
        );
    }

    #[test]
    fn drawn_whole_a_line_past_the_old_pipe_width_stays_one_line() {
        let why = "/nix/store/0c3f4a9b2d1e8f7a6b5c4d3e2f1a0b9c-nixos-system-tern failed to \
                   build, as a dependency could not be fetched";
        let mut long = tern();
        long.updated = Some(json!({"step": "failed", "at": "2026-11-12T16:29:02Z", "why": why}));
        let said = format!("tern's update failed at Thu 12 Nov 2026 16:29 UTC (+00:00): {why}");
        assert!(said.chars().count() > 100, "the case passes 100 columns");
        let whole = look(crate::swarm::WHOLE);
        for drawn in [
            table(&[osprey(), long.clone()], &[skiff()], &whole),
            one(&long, &whole),
        ] {
            assert!(
                drawn.lines().any(|line| line.trim_start() == said),
                "a line past 100 columns was cut or wrapped:\n{drawn}"
            );
            assert!(!drawn.contains('…'), "a word was shortened:\n{drawn}");
        }
    }

    #[test]
    fn a_machine_s_own_words_reach_no_page_but_as_one_line() {
        // A builder's name and words are its machine's too, so each is
        // dirtied alike.
        let named = |name: &str, why: &str| {
            let mut tern = tern();
            tern.name = name.to_owned();
            tern.updated = Some(json!({"step": "failed", "at": "2026-11-12T16:29:02Z",
                "why": why}));
            let mut skiff = skiff();
            skiff.name = format!("sk{name}");
            skiff.said = Some(why.to_owned());
            (tern, skiff)
        };
        let pages = |(tern, skiff): &(Machine, Builder)| {
            [80, crate::swarm::WHOLE].map(|width| {
                let look = look(width);
                [
                    table(
                        &[osprey(), tern.clone()],
                        std::slice::from_ref(skiff),
                        &look,
                    ),
                    one(tern, &look),
                    one_builder(skiff, &look),
                ]
            })
        };
        assert_eq!(
            pages(&named("te\u{200B}rn\u{fdd0}", "it\u{200B} failed")),
            pages(&named("tern", "it failed")),
            "what draws nothing, or a mark, in a machine's name or words moved a column"
        );
        let (name, why) = ("tern\u{1b}]0;x\u{7}", "it\r\nfailed \u{1b}[2J");
        let dirty = pages(&named(name, why));
        assert!(
            !dirty
                .iter()
                .flatten()
                .any(|page| page.contains(['\u{1b}', '\u{7}', '\r'])),
            "a machine's escape reached a page: {dirty:?}"
        );
        assert_eq!(
            dirty,
            pages(&named(
                &crate::forage::one_line(name),
                &crate::forage::one_line(why)
            )),
            "a machine's escape or break drew otherwise than its words on one line"
        );
    }

    #[test]
    fn a_narrow_terminal_shows_whole_columns_and_wraps_whats_worth_a_look() {
        assert_eq!(
            table(&[osprey()], &[], &look(40)),
            "MACHINE  STATE  BUSY  MEMORY FREE\n\
             osprey   ready        ? of 48 GiB\n\
             \n\
             osprey's update failed at 16:29:\n\
             \x20 building the system failed (exit\n\
             \x20 status: 1)\n"
        );
    }

    #[test]
    fn one_machine_is_a_line_for_each_of_its_facts() {
        assert_eq!(
            one(&kestrel(), &look(100)),
            "kestrel  ready\n\
             \x20 what      Laptop 13, NixOS 26.11, x86_64\n\
             \x20 cpu       AMD Ryzen 7, 16 cores, 42% busy\n\
             \x20 memory    20 of 64 GiB\n\
             \x20 disk      160 of 1000 GB, filling\n\
             \x20 power     mains 76%\n\
             \x20 reaches   home\n\
             \x20 updated   done 16:29\n\
             \x20 measured  16:59\n\
             \x20 kestrel is at its queue's memory limit, so it starts no more heavy work\n"
        );
    }

    /// `machine` as its node says it of a build committed `at`.
    fn built(machine: &Machine, at: &str) -> Machine {
        let at = at.parse::<jiff::Timestamp>().expect("a time").as_second();
        let mut said = serde_json::to_value(machine).expect("its facts write");
        said["revision"] = json!(at);
        serde_json::from_value(said).expect("a machine")
    }

    /// The line under `machines`' rows that says their builds, if one
    /// does, drawn as wide as leaves it whole.
    fn builds_line(machines: &[Machine]) -> Option<String> {
        let drawn = table(machines, &[], &look(400));
        let line = drawn.lines().find(|line| line.contains("newest build"));
        line.map(str::to_owned)
    }

    // Which machine runs which build is asked of this view, and a
    // machine's `taken` line can't answer: it names only a build the
    // machine was asked to take.
    #[test]
    fn one_machine_says_when_the_build_its_node_runs_was_committed() {
        assert_eq!(
            one(&built(&kestrel(), "2026-11-12T15:10:00Z"), &look(100)),
            "kestrel  ready\n\
             \x20 what      Laptop 13, NixOS 26.11, x86_64\n\
             \x20 cpu       AMD Ryzen 7, 16 cores, 42% busy\n\
             \x20 memory    20 of 64 GiB\n\
             \x20 disk      160 of 1000 GB, filling\n\
             \x20 power     mains 76%\n\
             \x20 reaches   home\n\
             \x20 updated   done 16:29\n\
             \x20 build     committed 15:10\n\
             \x20 measured  16:59\n\
             \x20 kestrel is at its queue's memory limit, so it starts no more heavy work\n"
        );
    }

    #[test]
    fn a_line_under_the_rows_says_how_many_machines_in_reach_run_the_newest_build_said() {
        let mut heron = built(&worker("heron", &[]), "2026-11-12T16:40:00Z");
        heron.state = Readiness::Unreachable;
        let machines = [
            built(&kestrel(), "2026-11-12T15:10:00Z"),
            built(&worker("tern", &["wren"]), "2026-11-12T15:10:00Z"),
            built(&worker("wren", &["tern"]), "2026-11-11T09:30:00Z"),
            worker("gull", &[]),
            heron,
        ];
        assert_eq!(
            builds_line(&machines).as_deref(),
            Some(
                "Machines in reach that run the newest build said, committed 15:10: 2 of 4. \
                 Older: wren (Wed 09:30). 1 says none."
            ),
            "heron, out of reach, is neither counted nor the newest"
        );
        // Beneath the net's line, and whole however narrow the view.
        let drawn = table(&machines, &[], &look(120));
        let lines: Vec<&str> = drawn.lines().collect();
        let net = lines
            .iter()
            .position(|line| line.starts_with("Worker machines in reach"))
            .expect("the net's line");
        assert!(
            lines[net + 1].starts_with("Machines in reach that run the newest build said"),
            "{drawn}"
        );
        for width in [20, 40, 60] {
            let drawn = table(&machines, &[], &look(width));
            let long: Vec<&str> = drawn
                .lines()
                .filter(|line| drawn_width(line) > width)
                .collect();
            assert!(long.is_empty(), "lines past {width} columns: {long:?}");
            let said: String = drawn.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(
                said.contains("committed 15:10: 2 of 4. Older: wren (Wed 09:30). 1 says none."),
                "at {width} the builds' line was cut:\n{drawn}"
            );
        }
    }

    #[test]
    fn where_every_machine_in_reach_runs_one_build_the_line_names_none() {
        let machines = [
            built(&kestrel(), "2026-11-10T08:00:00Z"),
            built(&worker("tern", &[]), "2026-11-10T08:00:00Z"),
            built(&worker("wren", &[]), "2026-11-10T08:00:00Z"),
        ];
        assert_eq!(
            builds_line(&machines).as_deref(),
            Some("Machines in reach that run the newest build said, committed Tue 08:00: 3 of 3.")
        );
    }

    #[test]
    fn older_builds_are_named_oldest_first_four_at_most_and_the_rest_counted() {
        let mut machines = vec![built(&kestrel(), "2026-11-12T15:10:00Z")];
        let older = [
            ("tern", "2026-11-11T09:30:00Z"),
            ("wren", "2026-11-01T12:00:00Z"),
            ("gull", "2026-11-11T09:30:00Z"),
            ("heron", "2026-11-12T15:09:59Z"),
            ("skiff", "2026-11-09T23:00:00Z"),
            ("osprey", "2026-11-12T11:00:00Z"),
        ];
        machines.extend(older.map(|(name, at)| built(&worker(name, &[]), at)));
        machines.extend([worker("plover", &[]), worker("dunlin", &[])]);
        assert_eq!(
            builds_line(&machines).as_deref(),
            Some(
                "Machines in reach that run the newest build said, committed 15:10: 1 of 9. \
                 Older: wren (1 Nov), skiff (Mon 23:00), tern (Wed 09:30), gull (Wed 09:30) \
                 and 2 more. 2 say none."
            ),
            "the oldest first, and of two as old the one whose row is first"
        );
    }

    // A take lets in no build timed more than a day past the clock,
    // so a machine that says one is believed in nothing by it: were it
    // the newest, every other machine would read as behind.
    #[test]
    fn a_build_said_from_more_than_a_day_after_now_is_counted_apart_and_no_newest() {
        let machines = [
            built(&kestrel(), "2026-11-12T15:10:00Z"),
            built(&worker("tern", &[]), "2026-11-13T17:00:00Z"),
            built(&worker("wren", &[]), "2026-11-13T17:00:01Z"),
            built(&worker("gull", &[]), "2026-12-25T00:00:00Z"),
        ];
        assert_eq!(
            builds_line(&machines).as_deref(),
            Some(
                "Machines in reach that run the newest build said, committed 13 Nov: 1 of 4. \
                 Older: kestrel (15:10). 2 say one from more than a day after now: wren, gull."
            ),
            "a day ahead to the second is still taken as said"
        );
    }

    #[test]
    fn no_line_says_builds_where_none_is_said_or_one_machine_alone_is_in_reach() {
        let said = built(&kestrel(), "2026-11-12T15:10:00Z");
        let mut heron = built(&worker("heron", &[]), "2026-11-12T15:10:00Z");
        heron.state = Readiness::Unreachable;
        // What a build from a tree with no commit to time says.
        let unsaid = |machine: &Machine| built(machine, "1970-01-01T00:00:00Z");
        for machines in [
            vec![kestrel(), worker("tern", &[])],
            vec![said.clone()],
            vec![said, heron],
            vec![unsaid(&kestrel()), unsaid(&worker("tern", &[]))],
        ] {
            assert_eq!(builds_line(&machines), None, "{machines:?}");
        }
        let drawn = one(&unsaid(&kestrel()), &look(100));
        assert!(
            !drawn.contains("build"),
            "a revision of 0 is none:\n{drawn}"
        );
    }

    #[test]
    fn a_name_in_the_builds_line_is_held_to_one_line_and_drawn_unmarked() {
        let odd = worker("te\u{1b}]0;x\u{7}rn\r\nwr\u{fdd0}en", &[]);
        let machines = [
            built(&kestrel(), "2026-11-12T15:10:00Z"),
            built(&odd, "2026-11-11T09:30:00Z"),
        ];
        let line = builds_line(&machines).expect("a line of builds");
        assert!(
            line.contains(": 1 of 2. Older: te") && line.ends_with("wren (Wed 09:30)."),
            "{line}"
        );
        let drawn = table(&machines, &[], &look(120));
        assert!(!drawn.contains(['\u{1b}', '\u{7}', '\r']), "{drawn:?}");
    }

    // What goes into a pipe is read later or elsewhere, so a time there
    // is its whole stamp, year and zone and all, and needs no year of
    // its own beside it.
    #[test]
    fn a_piped_look_says_a_build_of_another_year_by_its_whole_stamp() {
        let whole = look(crate::swarm::WHOLE);
        let drawn = one(&built(&kestrel(), "2025-11-01T12:00:00Z"), &whole);
        assert!(
            drawn.contains("  build     committed Sat 1 Nov 2025 12:00 UTC (+00:00)\n"),
            "{drawn}"
        );
    }

    // Only a time the line draws can be mistaken for another: a build
    // that is counted and not named makes none finer.
    #[test]
    fn a_build_counted_and_not_named_makes_no_time_finer() {
        let mut machines = vec![built(&kestrel(), "2026-11-12T15:10:59Z")];
        let older = [
            ("tern", "2026-11-11T09:30:00Z"),
            ("wren", "2026-11-01T12:00:00Z"),
            ("gull", "2026-11-10T10:00:00Z"),
            ("heron", "2026-11-12T15:10:51Z"),
            ("skiff", "2026-11-09T23:00:00Z"),
        ];
        machines.extend(older.map(|(name, at)| built(&worker(name, &[]), at)));
        assert_eq!(
            builds_line(&machines).as_deref(),
            Some(
                "Machines in reach that run the newest build said, committed 15:10: 1 of 6. \
                 Older: wren (1 Nov), skiff (Mon 23:00), gull (Tue 10:00), tern (Wed 09:30) \
                 and 1 more."
            ),
            "heron, of the newest's minute, is counted and not named"
        );
    }

    /// The line under `machines`' rows that opens with `opening`, if one
    /// does, drawn as wide as leaves it whole.
    fn line_opening(machines: &[Machine], opening: &str) -> Option<String> {
        let drawn = table(machines, &[], &look(400));
        let line = drawn.lines().find(|line| line.starts_with(opening));
        line.map(str::to_owned)
    }

    // Mains land seconds apart: on 7 December two did within eight
    // seconds, and the line would have named a machine as older beside
    // the very time it gave the newest.
    #[test]
    fn builds_a_minute_cannot_tell_apart_are_said_to_the_second() {
        let machines = [
            built(&kestrel(), "2026-11-12T15:10:59Z"),
            built(&worker("tern", &[]), "2026-11-12T15:10:51Z"),
            built(&worker("wren", &[]), "2026-11-11T09:30:00Z"),
        ];
        assert_eq!(
            builds_line(&machines).as_deref(),
            Some(
                "Machines in reach that run the newest build said, committed 15:10:59: 1 of 3. \
                 Older: wren (Wed 09:30), tern (15:10:51)."
            ),
            "only the two that read alike are said finer"
        );
    }

    // The same of two builds of one minute on a day earlier this week,
    // and of two that go into a pipe, where each time is a whole stamp
    // to the minute: the hand mutants of the mend found neither held.
    #[test]
    fn builds_of_one_minute_earlier_this_week_are_said_to_the_second() {
        let machines = [
            built(&kestrel(), "2026-11-11T09:30:40Z"),
            built(&worker("tern", &[]), "2026-11-11T09:30:05Z"),
        ];
        assert_eq!(
            builds_line(&machines).as_deref(),
            Some(
                "Machines in reach that run the newest build said, committed Wed 09:30:40: 1 of \
                 2. Older: tern (Wed 09:30:05)."
            )
        );
    }

    #[test]
    fn piped_builds_of_one_minute_are_said_to_the_second_in_their_whole_stamps() {
        let machines = [
            built(&kestrel(), "2026-11-12T15:10:59Z"),
            built(&worker("tern", &[]), "2026-11-12T15:10:51Z"),
        ];
        let drawn = table(&machines, &[], &look(crate::swarm::WHOLE));
        let line = drawn.lines().find(|line| line.contains("newest build"));
        assert_eq!(
            line,
            Some(
                "Machines in reach that run the newest build said, committed Thu 12 Nov 2026 \
                 15:10:59 UTC (+00:00): 1 of 2. Older: tern (Thu 12 Nov 2026 15:10:51 UTC \
                 (+00:00))."
            ),
            "{drawn}"
        );
    }

    // One machine counted apart is named as two are.
    #[test]
    fn one_machine_that_says_a_build_from_too_far_ahead_is_named() {
        let machines = [
            built(&kestrel(), "2026-11-12T15:10:00Z"),
            built(&worker("tern", &[]), "2026-11-12T15:10:00Z"),
            built(&worker("wren", &[]), "2026-11-15T09:30:00Z"),
        ];
        assert_eq!(
            builds_line(&machines).as_deref(),
            Some(
                "Machines in reach that run the newest build said, committed 15:10: 2 of 3. 1 \
                 says one from more than a day after now: wren."
            )
        );
    }

    // Past six days a time is said by its day alone, so two builds of one
    // day read alike, and one of a year before read as this year's.
    #[test]
    fn builds_of_one_day_long_past_are_told_apart_and_another_year_s_says_its_year() {
        let machines = [
            built(&kestrel(), "2026-11-01T12:00:00Z"),
            built(&worker("tern", &[]), "2026-11-01T09:00:00Z"),
            built(&worker("gull", &[]), "2025-11-01T12:00:00Z"),
        ];
        assert_eq!(
            builds_line(&machines).as_deref(),
            Some(
                "Machines in reach that run the newest build said, committed 1 Nov 2026 12:00:00: \
                 1 of 3. Older: gull (1 Nov 2025), tern (1 Nov 2026 09:00:00)."
            )
        );
        let drawn = one(&built(&kestrel(), "2025-11-12T15:10:00Z"), &look(100));
        assert!(
            drawn.contains("\n  build     committed 12 Nov 2025\n"),
            "one machine's build of another year says its year:\n{drawn}"
        );
    }

    // A machine counted apart was named nowhere, so the line said that
    // something was off and not where to look.
    #[test]
    fn machines_that_say_a_build_from_too_far_ahead_are_named_four_at_most() {
        let mut wren = worker("wren", &[]);
        // No time at all, as a build can't say and a lie can.
        wren.revision = Some(u64::MAX);
        let machines = [
            built(&kestrel(), "2026-11-12T15:10:00Z"),
            built(&worker("tern", &[]), "2026-11-13T17:00:01Z"),
            wren,
            built(&worker("gull", &[]), "2026-12-25T00:00:00Z"),
            built(&worker("heron", &[]), "2027-01-01T00:00:00Z"),
            built(&worker("skiff", &[]), "2100-01-01T00:00:00Z"),
        ];
        assert_eq!(
            builds_line(&machines).as_deref(),
            Some(
                "Machines in reach that run the newest build said, committed 15:10: 1 of 6. \
                 5 say one from more than a day after now: tern, wren, gull, heron and 1 more."
            ),
            "in the order of their rows"
        );
    }

    // Where every build said was from too far ahead the whole line went,
    // the count of those doubted with it: the one time a reader most
    // needs it said.
    #[test]
    fn where_no_build_said_can_be_the_newest_the_line_says_so_and_who_says_what() {
        let machines = [
            worker("gull", &[]),
            built(&worker("tern", &[]), "2026-11-13T17:00:01Z"),
            built(&worker("wren", &[]), "2026-12-25T00:00:00Z"),
        ];
        assert_eq!(
            line_opening(&machines, "No machine in reach").as_deref(),
            Some(
                "No machine in reach says a build to go by. 1 says none. \
                 2 say one from more than a day after now: tern, wren."
            )
        );
        assert_eq!(builds_line(&machines), None, "and no newest is said");
    }

    // One machine's own lines said a build of 2100 as `committed 1 Jan`,
    // with nothing to say it is believed in nothing by it.
    #[test]
    fn one_machine_s_build_from_too_far_ahead_is_said_to_be() {
        let drawn = one(&built(&kestrel(), "2026-12-25T00:00:00Z"), &look(100));
        assert!(
            drawn.contains("\n  build     committed 25 Dec, more than a day after now\n"),
            "{drawn}"
        );
        let mut odd = kestrel();
        odd.revision = Some(u64::MAX);
        let drawn = one(&odd, &look(100));
        assert!(
            drawn.contains(
                "\n  build     committed 18446744073709551615, more than a day after now\n"
            ),
            "a revision that is no time is said as it is:\n{drawn}"
        );
        let drawn = one(&built(&kestrel(), "2026-11-13T17:00:00Z"), &look(100));
        assert!(
            drawn.contains("\n  build     committed 13 Nov\n"),
            "a day ahead to the second is taken as said:\n{drawn}"
        );
    }

    #[test]
    fn an_amount_is_said_in_tenths_below_ten_and_whole_from_ten() {
        assert_eq!(amount(1_540_000_000, GB), "1.5");
        assert_eq!(amount(1_550_000_000, GB), "1.6");
        assert_eq!(amount(0, GB), "0.0");
        assert_eq!(amount(9_949_999_999, GB), "9.9");
        assert_eq!(amount(9_950_000_000, GB), "10");
        assert_eq!(amount(10_500_000_000, GB), "11");
        assert_eq!(amount(3 * GIB + GIB / 4, GIB), "3.3");
        assert_eq!(amount(u64::MAX, GB), "18446744074");
    }

    #[test]
    fn a_wide_name_keeps_its_columns_in_line_and_every_line_within_the_room() {
        // Four characters, wider in cells than kestrel's seven and
        // narrower counted by character, so counting characters shows.
        let mut wide = osprey();
        wide.name = "港湾港湾".to_owned();
        // Measured by Unicode's widths directly, not by the code under
        // test, as nothing here is coloured.
        let cells = <str as unicode_width::UnicodeWidthStr>::width;
        let drawn = table(&[kestrel(), wide.clone()], &[], &look(120));
        let at = |name: &str| {
            drawn
                .lines()
                .find(|line| line.starts_with(name))
                .and_then(|line| line.find("ready").map(|at| cells(&line[..at])))
        };
        assert!(
            at("kestrel").is_some() && at("kestrel") == at("港湾港湾"),
            "a wide machine name moved its columns:\n{drawn}"
        );
        let narrow = [
            table(&[kestrel(), wide.clone()], &[skiff()], &look(20)),
            one(&wide, &look(20)),
        ]
        .concat();
        let long: Vec<&str> = narrow.lines().filter(|line| cells(line) > 20).collect();
        assert!(long.is_empty(), "lines past 20 cells: {long:?}");
    }

    #[test]
    fn a_name_wider_than_the_terminal_is_cut_to_it() {
        let mut wide = kestrel();
        wide.name = "a-machine-named-past-any-narrow-terminal".to_owned();
        let drawn = [
            table(&[wide.clone()], &[], &look(20)),
            one(&wide, &look(20)),
        ]
        .concat();
        let long: Vec<&str> = drawn
            .lines()
            .filter(|line| drawn_width(line) > 20)
            .collect();
        assert!(long.is_empty(), "lines past 20 columns: {long:?}");
        assert!(
            drawn.starts_with("MACHINE\na-machine-named-pas…\n"),
            "{drawn}"
        );
    }

    #[test]
    fn an_ailing_health_and_an_unsettled_update_are_worth_a_look() {
        let mut ailing = kestrel();
        ailing.room = None;
        ailing.health = serde_json::from_value(
            json!({"health": "bad", "parts": {"disk": "bad", "memory": "good"}}),
        )
        .expect("a health");
        ailing.updated = Some(json!({"step": "refused", "at": "2026-11-12T16:29:02Z",
            "why": "the tree is dirty"}));
        let drawn = one(&ailing, &look(100));
        assert!(drawn.contains("  health    bad (disk bad)\n"), "{drawn}");
        assert!(
            drawn.ends_with(
                "  kestrel's update refused at 16:29: the tree is dirty\n\
                 \x20 kestrel's health is bad (disk bad)\n"
            ),
            "{drawn}"
        );
        ailing.health = serde_json::from_value(json!({"health": "good"})).expect("a health");
        ailing.updated = Some(json!({"step": "unchanged"}));
        assert_eq!(worth_a_look(&ailing, &look(100)), Vec::<String>::new());
    }

    #[test]
    fn a_worker_is_marked_and_its_facts_said_to_be_its_own_word() {
        let mut worker = osprey();
        worker.name = "tern".to_owned();
        worker.worker = true;
        worker.updated = None;
        let label = "tern is a worker machine: all it says of itself, its costs included, is \
                     its own word\n";
        let drawn = table(&[worker.clone(), kestrel()], &[], &look(120));
        let rows: Vec<&str> = drawn.lines().skip(1).take(2).collect();
        assert!(
            rows[0].starts_with("tern (worker)  ready")
                && rows[1].starts_with("kestrel        ready"),
            "{drawn}"
        );
        assert!(drawn.contains(&format!("\n{label}")), "{drawn}");
        let drawn = one(&worker, &look(120));
        assert!(
            drawn.starts_with("tern (worker)  ready\n") && drawn.ends_with(&format!("  {label}")),
            "{drawn}"
        );
    }

    /// Osprey as a worker `name`d, in reach, linking `links` itself.
    fn worker(name: &str, links: &[&str]) -> Machine {
        let mut machine = osprey();
        machine.name = name.to_owned();
        machine.worker = true;
        machine.updated = None;
        machine.links = links.iter().map(|name| (*name).to_owned()).collect();
        machine
    }

    /// `machine` as one this node reached as no worker, a worker machine
    /// by what it declares of itself alone, as a worker machine's own
    /// node holds the machines beside it and itself.
    fn declared(mut machine: Machine) -> Machine {
        machine.worker = false;
        machine.declared = Some(
            serde_json::from_value(json!({
                "reach": ["internet"], "outlives": [], "costs_money": true, "taints": [],
            }))
            .expect("what a machine declares"),
        );
        machine
    }

    /// Kestrel, then four workers: tern linking two, wren one, gull none,
    /// and heron out of reach since it said it links tern.
    fn net_of_worker_machines() -> Vec<Machine> {
        let mut heron = worker("heron", &["tern"]);
        heron.state = Readiness::Unreachable;
        vec![
            kestrel(),
            worker("tern", &["gull", "wren"]),
            worker("wren", &["tern"]),
            worker("gull", &[]),
            heron,
        ]
    }

    #[test]
    fn a_worker_machine_s_row_says_how_many_it_links_and_a_line_under_them_says_the_net() {
        let drawn = table(&net_of_worker_machines(), &[], &look(120));
        let head: Vec<&str> = drawn.lines().take(9).collect();
        assert_eq!(
            head,
            [
                "MACHINE         STATE        LINKS  BUSY  MEMORY FREE   DISK FREE                \
                 POWER         UPDATED",
                "kestrel         ready               42%   20 of 64 GiB  160 of 1000 GB, filling  \
                 mains 76%     done 16:29",
                "tern (worker)   ready        2            ? of 48 GiB   130 of 994 GB            \
                 battery 100%",
                "wren (worker)   ready        1            ? of 48 GiB   130 of 994 GB            \
                 battery 100%",
                "gull (worker)   ready                     ? of 48 GiB   130 of 994 GB            \
                 battery 100%",
                "heron (worker)  unreachable               ? of 48 GiB   130 of 994 GB            \
                 battery 100%",
                "",
                "Worker machines in reach that link another themselves: 2 of 3.",
                "",
            ],
            "{drawn}"
        );
    }

    #[test]
    fn long_names_leave_the_links_shown_down_to_sixty_columns_and_the_net_s_line_whole() {
        // Named as long as a provider names a machine, so little else fits.
        let long = |name: &str| format!("{name}-provider-skiff-1796532548");
        let (tern, wren) = (long("tern"), long("wren"));
        let machines = [
            kestrel(),
            worker(&tern, &[wren.as_str()]),
            worker(&wren, &[tern.as_str()]),
        ];
        let drawn = table(&machines, &[], &look(80));
        let lines: Vec<&str> = drawn.lines().collect();
        assert_eq!(
            lines[..5],
            [
                "MACHINE                                  STATE  LINKS  BUSY  MEMORY FREE",
                "kestrel                                  ready         42%   20 of 64 GiB",
                "tern-provider-skiff-1796532548 (worker)  ready  1            ? of 48 GiB",
                "wren-provider-skiff-1796532548 (worker)  ready  1            ? of 48 GiB",
                "",
            ],
            "{drawn}"
        );
        assert_eq!(
            lines[5], "Worker machines in reach that link another themselves: 2 of 2.",
            "{drawn}"
        );
        // At sixty the names, their state and what they link still fit.
        let drawn = table(&machines, &[], &look(60));
        let lines: Vec<&str> = drawn.lines().collect();
        assert!(
            lines[0].starts_with("MACHINE                                  STATE  LINKS")
                && lines[2].starts_with("tern-provider-skiff-1796532548 (worker)  ready  1")
                && lines[3].starts_with("wren-provider-skiff-1796532548 (worker)  ready  1"),
            "{drawn}"
        );
        for width in [20, 40, 60] {
            let drawn = table(&machines, &[], &look(width));
            let long: Vec<&str> = drawn
                .lines()
                .filter(|line| drawn_width(line) > width)
                .collect();
            assert!(long.is_empty(), "lines past {width} columns: {long:?}");
            let said: String = drawn.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(
                said.contains("Worker machines in reach that link another themselves: 2 of 2."),
                "at {width} the net's line was cut:\n{drawn}"
            );
        }
    }

    #[test]
    fn where_no_machine_links_another_no_column_says_so_and_the_net_s_line_counts_none() {
        let drawn = table(
            &[kestrel(), worker("tern", &[]), worker("wren", &[])],
            &[],
            &look(120),
        );
        let lines: Vec<&str> = drawn.lines().collect();
        assert!(
            lines[0].starts_with("MACHINE        STATE  BUSY  MEMORY FREE "),
            "{drawn}"
        );
        assert_eq!(
            lines[4..6],
            [
                "",
                "Worker machines in reach that link another themselves: 0 of 2."
            ],
            "{drawn}"
        );
        // Fewer than two worker machines in reach make no net to say.
        let mut gone = worker("tern", &["wren"]);
        gone.state = Readiness::Stopped;
        for machines in [
            vec![kestrel(), osprey(), gone.clone()],
            vec![kestrel(), worker("wren", &[]), gone],
        ] {
            let drawn = table(&machines, &[], &look(120));
            assert!(
                !drawn.contains("Worker machines in reach") && !drawn.contains("LINKS"),
                "{drawn}"
            );
        }
    }

    #[test]
    fn drawn_by_a_worker_machine_s_own_node_the_rows_count_and_no_line_says_the_net() {
        // A worker machine's node holds neither its own links nor
        // another's link with it: wren and gull link tern here, and say
        // only each other.
        let beside = [
            declared(worker("wren", &["gull"])),
            declared(worker("gull", &["wren"])),
        ];
        let from_tern: Vec<Machine> = std::iter::once(declared(worker("tern", &[])))
            .chain(beside.clone())
            .collect();
        let drawn = table(&from_tern, &[], &look(120));
        assert!(
            drawn.contains("\nwren     ready  1 ") && drawn.contains("\ngull     ready  1 "),
            "each machine's row says what it said:\n{drawn}"
        );
        assert!(!drawn.contains("Worker machines in reach"), "{drawn}");
        // The same two from a machine that is no worker machine are a net.
        let from_kestrel: Vec<Machine> = std::iter::once(kestrel()).chain(beside).collect();
        let drawn = table(&from_kestrel, &[], &look(120));
        assert!(
            drawn.contains("\nWorker machines in reach that link another themselves: 2 of 2.\n"),
            "{drawn}"
        );
    }

    #[test]
    fn a_worker_machine_links_another_only_where_what_it_names_is_one_in_reach_beside_it() {
        let counted = |machines: &[Machine]| {
            let drawn = table(machines, &[], &look(120));
            drawn
                .lines()
                .find_map(|line| line.strip_prefix("Worker machines in reach that link another "))
                .map(str::to_owned)
        };
        let mut heron = worker("heron", &[]);
        heron.state = Readiness::Unreachable;
        // Tern names itself, a machine that is no worker machine, one
        // out of reach and one this node holds nothing of.
        let alone = [
            kestrel(),
            worker("tern", &["tern", "kestrel", "heron", "gull"]),
            worker("wren", &[]),
            heron,
        ];
        assert_eq!(counted(&alone).as_deref(), Some("themselves: 0 of 2."));
        let row = table(&alone, &[], &look(120));
        assert!(
            row.contains("\ntern (worker)   ready        4 "),
            "its row says how many it named all the same:\n{row}"
        );
        // A machine is a worker machine by what it declares too, as where
        // this node's own is one and reached it as no worker.
        let beside = [
            kestrel(),
            worker("tern", &["wren"]),
            declared(worker("wren", &["tern"])),
        ];
        assert_eq!(counted(&beside).as_deref(), Some("themselves: 2 of 2."));
    }

    #[test]
    fn one_worker_machine_names_the_machines_it_links_and_the_build_it_took() {
        // As a node keeps it, so the words drawn are the fact's own.
        let took = |ended: &str, why: Option<&str>| {
            crate::take::Taken {
                kind: crate::take::Kind::Mycelium,
                path: "/nix/store/0c3f4a9b2d1e8f7a6b5c4d3e2f1a0b9c-mycelium-0.1.0".into(),
                ended: ended.to_owned(),
                why: why.map(str::to_owned),
                at: "2026-11-12T16:40:07Z".to_owned(),
            }
            .value()
        };
        let mut tern = worker("tern", &["gull", "wren"]);
        tern.taken = Some(took(crate::take::TOOK, None));
        assert_eq!(
            one(&tern, &look(100)),
            "tern (worker)  ready\n\
             \x20 what      MacBook Pro, macOS 26.6, aarch64\n\
             \x20 cpu       Apple M4 Pro, 12 cores\n\
             \x20 memory    ? of 48 GiB\n\
             \x20 disk      130 of 994 GB\n\
             \x20 power     battery 100%\n\
             \x20 links     gull, wren\n\
             \x20 taken     mycelium 0c3f4a9b2d1e8f7a6b5c4d3e2f1a0b9c-mycelium-0.1.0, took 16:40\n\
             \x20 measured  16:59\n\
             \x20 tern is a worker machine: all it says of itself, its costs included, is its own \
             word\n"
        );
        tern.taken = Some(took(
            crate::take::POINTED_BACK,
            Some("its health never came"),
        ));
        tern.state = Readiness::Unreachable;
        let drawn = one(&tern, &look(120));
        assert!(
            drawn.contains(
                "  taken     mycelium 0c3f4a9b2d1e8f7a6b5c4d3e2f1a0b9c-mycelium-0.1.0, pointed back \
                 16:40: its health never came\n"
            ),
            "{drawn}"
        );
        assert!(
            !drawn.contains("  links "),
            "out of reach, it links none now:\n{drawn}"
        );
    }

    #[test]
    fn what_a_worker_machine_says_it_links_and_took_acts_on_no_terminal_and_passes_no_edge() {
        // A machine says the names it links and its take's words itself.
        let wide = "港湾のノード".repeat(10);
        let mut tern = worker("tern", &["wren\u{1b}]0;x\u{7}", wide.as_str(), "gu\r\nll"]);
        tern.taken = Some(json!({
            "kind": "myc\u{7}elium", "ended": "took\r\n\u{1b}[2J", "at": "2026-11-12T16:40:07Z",
            "path": "/nix/store/0c3f4a9b2d1e8f7a6b5c4d3e2f1a0b9c-my\u{1b}[2Jcelium-0.1.0",
            "why": format!("{} 失敗した", "構築".repeat(30)),
        }));
        for width in [20, 40] {
            let drawn = one(&tern, &look(width));
            assert!(
                !drawn.contains(['\u{1b}', '\u{7}', '\r']),
                "a machine's escape reached the terminal at {width}: {drawn:?}"
            );
            let long: Vec<&str> = drawn
                .lines()
                .filter(|line| drawn_width(line) > width)
                .collect();
            assert!(
                long.is_empty(),
                "lines past {width} columns: {long:?}\n{drawn}"
            );
            let said: String = drawn.split_whitespace().collect();
            assert!(
                said.contains("links") && said.contains("taken") && said.contains("失敗した"),
                "at {width} a line was left out:\n{drawn}"
            );
        }
    }

    #[test]
    fn a_take_says_each_part_its_fact_holds_and_nothing_where_it_holds_none() {
        let said = |taken: serde_json::Value| {
            let mut tern = worker("tern", &[]);
            tern.taken = Some(taken);
            one(&tern, &look(100))
                .lines()
                .find_map(|line| line.strip_prefix("  taken     "))
                .map(str::to_owned)
        };
        // A harness's take names no build its node runs; its kind says so.
        assert_eq!(
            said(
                json!({"kind": "harness", "ended": "took", "at": "2026-11-12T16:40:07Z",
                "path": "/nix/store/0c3f4a9b2d1e8f7a6b5c4d3e2f1a0b9c-harness"})
            )
            .as_deref(),
            Some("harness 0c3f4a9b2d1e8f7a6b5c4d3e2f1a0b9c-harness, took 16:40")
        );
        assert_eq!(
            said(json!({"kind": "mycelium", "path": "", "ended": "unproved",
                "why": "its link couldn't be pointed back"}))
            .as_deref(),
            Some("mycelium, unproved: its link couldn't be pointed back"),
            "no path and no time"
        );
        assert_eq!(
            said(json!({"ended": "let go", "at": "no time"})).as_deref(),
            Some("let go"),
            "neither what it took nor a time that reads"
        );
        assert_eq!(
            said(json!({"path": "/nix/store/0c3f4a9b2d1e8f7a6b5c4d3e2f1a0b9c-mycelium-0.1.0"}))
                .as_deref(),
            Some("0c3f4a9b2d1e8f7a6b5c4d3e2f1a0b9c-mycelium-0.1.0, ended"),
            "a build and no word of how its take ended"
        );
        for nothing in [json!({}), json!("took"), json!({"why": "no more", "at": 7})] {
            assert_eq!(said(nothing.clone()), None, "{nothing} drew a line");
        }
    }

    #[test]
    fn no_machine_is_said_in_words() {
        assert_eq!(
            table(&[], &[], &look(80)),
            "No machine of the realm has said what it is.\n"
        );
    }
}
