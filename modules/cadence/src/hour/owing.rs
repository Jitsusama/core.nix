//! What the hour owes: its drag filed in the loop's ledger with each of
//! its owners, due a day on, or a week for a queue's change, and each drag
//! filed before closed once it is back in and, but for those with a rule
//! of their own, its fix is shown (`shown`).
//!
//! Long because each kind of drag, Joel's misses, a merge's rounds, dates
//! told late, his asks landed unproven, the work system's findings, the
//! worst queue, claims of his rule with nothing behind them and each
//! measure's lines by owner, is filed and closed by rules of its own, and
//! its tests sit beside them.

use std::collections::{BTreeMap, BTreeSet};

use crate::DAY;
use crate::findings::Entry;
use crate::owe::{self, Owed};
use crate::tracking::Tracking;

pub mod shown;

pub use shown::{held_to_a_fix, hold_forgotten_by, hold_holder};

use super::lines::figure;
use super::measures::queues::{self, QUEUE};
use super::measures::way_out::{calls, path, relay};
use super::measures::{
    BLIND, Class, FINDINGS, FIRST_WORK, HELD, HELD_BY_A_HOLD, Measure, SLIPS, UNRUN, UNSEEN,
    UNTAKEN, UNTESTED, apps, at_risk, causes, childless_of, held_for_good, held_unseen, holds,
    rounds, ruled, site, spared, told_late, unproven, wear, worst,
};

/// How long a queue's ask has before it goes late: long enough for the
/// dated change it asks for to land.
const QUEUE_DUE: i64 = 7 * DAY;

/// How long the ask about a claim of his rule is given. Its claim is at
/// most a day old when it's filed and leaves the count a day after it was
/// sent, so the first hour a day after the ask closes it by its age alone,
/// whatever the mesh reads. The day's run marks late what's past due
/// before any hour has run, as on a machine waking from a weekend asleep,
/// so the ask is given a week: only a week with no hour run leaves one
/// open to go late.
const RULED_DUE: i64 = 7 * DAY;

/// How many senders one hour asks about a claim of his rule, the oldest
/// claims first, the rest left to the hours after. The first hour after
/// the measure starts finds a day's backlog, some few dozen senders on
/// 26 November, and each ask wakes its cell if it's parked, so the wakes
/// are spread over the hours rather than sent at once.
pub(super) const RULED_HOURLY: usize = 6;

/// How far back the asks about a claim of his rule count against
/// [`RULED_HOURLY`]: a second run in the same hour, the timer's and one
/// by hand, finds the first's asks and sends only what is left of the
/// cap. Shorter than an hour, since the asks are stamped when a run
/// sends them: the timer starts a run late by up to its half-minute
/// accuracy, never early, and a run reads the hour before it sends, so a
/// spell of an hour to the second could find the last hour's asks in the
/// next timer's run and send none. Ten minutes short leaves room for that
/// lateness. The cost: the asks of a run by hand in the ten minutes after
/// the timer's fall out of the next timer's count too, so that hour may
/// send up to its cap again.
const RULED_SPELL: i64 = 50 * 60;

/// How many owners of slipped dates, dates at risk and holds one hour
/// newly asks, across those measures, the oldest line's owner first, the
/// rest left to the hours after. Split by owner, the first hour after
/// the split went live would wake every owner of a day's backlog at once,
/// and pass each ended one's ask to the same orchestrator, one question
/// each (#7532's whole round, F61, F86 and F87). Counted from the asks
/// the ledger holds over a [`RULED_SPELL`], as [`RULED_HOURLY`] is, so a
/// second run in the hour asks only what is left of the cap.
pub(super) const OWNERS_HOURLY: usize = 6;

/// How many owners of the cells' own lines one hour newly asks, but the
/// hour's own orchestrator, the rest left to the hours after: each is a
/// question of its own that starts a turn, whether it falls to the cell
/// it is about, a parked cell of its quest or a cell above, and idle.rs
/// holds those to `WAKE_AT_MOST` a tick for the memory a host's worth of
/// turns takes at once. Counted from the ledger over a [`RULED_SPELL`],
/// as [`OWNERS_HOURLY`] is, and by the owner a line was laid to, never
/// by what the line reads as: counted within one run and by a line's
/// first word, a second run in the hour asked four more, and a quest's
/// line to its own parked cell under another address took no place.
const WOKEN_HOURLY: usize = 4;

/// What opens the key of each measure of the quests no cell runs.
const QUESTS: &str = "quests-";

/// The kind of what the hour files for its owner by name, red lines among
/// them, marked `red`: those go late as one count, and which keep a late
/// line of their own is listed once, at `red`.
const DRAG: &str = "drag";

/// Text from outside cadence, a finding's or a miss's words, a file's or
/// a cell's line, quoted, with what can't be said flattened and its own
/// quotes turned, so it can't close its quote and read as cadence's, nor
/// forge a numbered line of the question.
fn quoted(text: &str) -> String {
    let flat = text
        .replace(char::is_control, " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    format!("\"{}\"", flat.replace(['"', '`'], "'"))
}

/// What a routed line names, by what stays while it's red: a cell by its
/// address, the first word of a line that goes on to say how long it's
/// been idle; a report by its quest and id, before how long ago it was
/// drafted; and anything else, as a file by its path, by its whole
/// line. A parent's children are named apart (see `names_of`).
/// A whole line that changes as it waits asks again, which is noise; a
/// name shared by two things would leave the second unasked, so a line
/// not known to open with its cell never takes its first word, though a
/// sentence it quotes opens with one.
fn name_of(key: &str, line: &str) -> String {
    let first = line.split_whitespace().next().unwrap_or_default();
    if OPENS_WITH_CELL.contains(&key) && address(first) {
        first.to_owned()
    } else if key == REPORTS {
        line.split_once(", drafted ")
            .map_or(line, |(named, _)| named)
            .to_owned()
    } else {
        line.to_owned()
    }
}

/// Everything a routed line names (see `name_of`): one name, save for
/// a parent's children no cell took up, each of which is a name of its
/// own under its parent. So the line asks nothing again as a child
/// leaves it, each heard of within the day, while a child that joins
/// once the parent's ask has closed is new and is asked of at once:
/// named by the parent alone, a parent that had started its two was
/// asked nothing of thirteen more for the rest of the day. A line whose
/// parent or a child reads as no id is named whole, since its words
/// are a README's and not cadence's.
fn names_of(key: &str, line: &str) -> Vec<String> {
    let children = (key == UNTAKEN)
        .then_some(line)
        .and_then(childless_of)
        .filter(|(parent, children)| address(parent) && children.iter().all(|c| address(c)));
    match children {
        Some((parent, children)) => children
            .into_iter()
            .map(|child| format!("{child} of {parent}"))
            .collect(),
        None => vec![name_of(key, line)],
    }
}

/// Whether `word` reads as a cell's address: six to eight capitals and
/// digits, at least one of them a capital.
pub(super) fn address(word: &str) -> bool {
    (6..=8).contains(&word.len())
        && word
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        && word.bytes().any(|b| b.is_ascii_uppercase())
}

/// The key of the reports drafted and never asked of, whose lines open
/// with their quest and report rather than a cell.
const REPORTS: &str = "reports-unasked";

/// The measures whose every line opens with the cell it's of: a cell
/// idle, one parked on a quest that's done, and one the map draws wrong.
const OPENS_WITH_CELL: [&str; 3] = ["cells-idle", "cells-parked-done", "map-cells"];

/// Whether `m` is filed as a red line, which nothing but its being past
/// its target asks, so those go late as one count. One that leads or
/// names its owner's own miss, finding, date, rounds, queue, class of
/// cause, ask unproven or one of his apps under load keeps its own late
/// line.
fn red(m: &Measure, lead: bool) -> bool {
    let named = lead
        || matches!(m.class, Class::Miss | Class::Apps)
        || [FINDINGS, UNTESTED].contains(&m.key.as_str())
        || m.key.starts_with(rounds::FRUITLESS)
        || m.key.starts_with(told_late::KEY)
        || m.key.starts_with(QUEUE)
        || m.key.starts_with(causes::KEY)
        || m.key == unproven::KEY;
    !named
}

/// Whether the hour filed `entry` to ask its owner, a drag or a red line.
pub(super) fn is_asked(entry: &Entry) -> bool {
    entry.kind.as_deref() == Some(DRAG)
}

/// Whether `entry` asks about what `asking` asks no one of: a slipped date
/// or one at risk, a cite for a time told Joel, and one of Joel's misses.
fn asks_of_no_one(entry: &Entry, asking: spared::Asking) -> bool {
    let key = entry.key.strip_prefix("hour:");
    let date = key.is_some_and(spared::of_dates_key);
    let cite = key.is_some_and(spared::of_cites_key);
    !asking.dates && entry.axis == Class::Slip.name() && date
        || !asking.dates && entry.axis == Class::Cells.name() && cite
        || !asking.misses && asks_of_a_miss(entry)
}

/// Whether `entry` asks about one of Joel's misses: one still open, or one
/// whose check doesn't run yet.
fn asks_of_a_miss(entry: &Entry) -> bool {
    entry.axis == Class::Miss.name()
        || entry
            .key
            .strip_prefix("hour:")
            .is_some_and(|key| key == UNTESTED || key.starts_with(&format!("{UNTESTED}:")))
}

/// [`file_asking`] with every owner asked, as the tests file.
#[cfg(test)]
pub fn file(
    ledger: &mut Vec<Entry>,
    measures: &[Measure],
    date: &str,
    now: i64,
) -> Vec<(String, String)> {
    file_asking(ledger, measures, date, now, spared::Asking::ALL)
}

/// One drag as the ledger files it: its key, owner, words, what it names
/// as its owner's by the name that stays while it's red, and what its
/// owner is told.
struct Filed {
    key: String,
    owner: String,
    says: String,
    names: Vec<String>,
    text: String,
}

/// What a miss's owner is asked, by what holds it open, `held`: nothing yet
/// but a check, a measure still finding it, or its check not running here.
fn asked_of_owner(what: &str, held: &str) -> String {
    if held.contains(UNRUN) {
        format!(
            "cadence hour: a miss Joel found himself is yours: {what}. Its check, {held}, so \
             it stays open, and Joel isn't told it's fixed, until this machine runs it. \
             It stays yours while your session takes turns, taken in his order of \
             importance and never by a date; half a day with none tells the orchestrator."
        )
    } else if held.is_empty() {
        format!(
            "cadence hour: a miss Joel found himself is yours: {what}. Which check would have \
             caught it? It stays open until that check merges; tell the orchestrator its PR, \
             for the misses ledger's check field."
        )
    } else {
        format!(
            "cadence hour: a miss Joel found himself is yours: {what}. Its check merged, but \
             the measure {held}, so it stays open until that measure is judged within its \
             target. Please reply with what keeps it there."
        )
    }
}

/// Each finding behind, filed apart as each miss is, so one past a day
/// reaches its owner though another of theirs is open; one held only by
/// the hour's blindness isn't put to them.
fn findings_filed(m: &Measure) -> Vec<Filed> {
    m.behind
        .iter()
        .filter(|line| !held_unseen(line))
        .filter_map(|line| line.rsplit_once(" · "))
        .map(|(what, owner)| {
            let short = what.split(' ').next().unwrap_or_default();
            // A landing note counts only in its finding's thread, so the
            // ask names the id to answer, as the mesh shows it, since a
            // reply to this ask lands on nothing. A first line holding
            // a doubt word reads as doubting its fix, so the ask says to
            // keep what was fixed off that line. The finding's words are
            // quoted, since any sender writes them, so they never read as
            // cadence's: a quote of its own is turned, not left to close
            // cadence's.
            let closes = format!(
                "It closes by itself once the changes a landing note answering {short} names \
                 run here, the note opening as `Landed core #6000.` does, naming each \
                 change with its repository, as `core #6000 and core #6001`; a note naming no \
                 change, or answering this ask, closes nothing, nor does one whose first line \
                 says still, but, though, although, however, yet, broken, fails, failing or \
                 failed, so say what it fixed on the lines after. One needing no change \
                 closes once you, or the orchestrator, send #v2-symbiosis a new note, not \
                 a reply, opening `None: {short}` and then why, in words, since a reason \
                 of only ids, names or capitals closes nothing; a close on the ledger \
                 alone is filed again."
            );
            // One whose fix merged and waits to run has its cause and fix
            // said already, so only when it runs is asked, as for a miss.
            let text = match what.split_once(HELD) {
                Some((name, merged)) if merged.contains(UNRUN) => format!(
                    "cadence hour: a finding in #v2-symbiosis open past a day is yours: \
                     {}. Its fix, {merged}, so it stays open until this machine runs it. \
                     It stays yours while your session takes turns, taken in his order of \
                     importance and never by a date; half a day with none tells the \
                     orchestrator. {closes}",
                    quoted(name)
                ),
                _ => format!(
                    "cadence hour: a finding in #v2-symbiosis open past a day, with no fix \
                     running here, is yours: {}. Please reply with its cause and fix, \
                     taking it in his order of importance and never by a date, or why it \
                     can't move. {closes}",
                    quoted(what)
                ),
            };
            Filed {
                key: format!("hour:{FINDINGS}:{owner}:{short}"),
                owner: owner.to_owned(),
                says: format!("a work-system finding open past a day, yours: {what}"),
                names: vec![short.to_owned()],
                text,
            }
        })
        .collect()
}

/// How a line opens by its `rank` among the hour's worst: the first as the
/// hour's biggest drag, the next two as among its three worst, each its
/// owners' first work, and any other as past its target, for a line
/// naming its owner's files and one not.
const fn told_as(rank: Option<usize>) -> (&'static str, &'static str) {
    match rank {
        Some(0) => (
            "the biggest drag this hour, and so its owners' first work, is",
            "the biggest drag this hour is yours, and so your first work",
        ),
        Some(_) => (
            "one of the hour's three worst red lines, and so its owners' first work, is",
            "one of the hour's three worst red lines is yours, and so your first work",
        ),
        None => (
            "a measure is past its target,",
            "a measure past its target is yours",
        ),
    }
}

/// What the drag files: one entry for its measure, or, for Joel's misses,
/// one for each miss with that miss's own owner, since each owner names
/// the check its own miss needs. One of the hour's worst, by its `rank`,
/// is told so; any other measure only that it's past its target.
fn filed(m: &Measure, rank: Option<usize>) -> Vec<Filed> {
    if m.class == Class::Miss {
        return misses_filed(m);
    }
    // A clean measure's name and repository are code-health's words, so
    // they're quoted as the files are, rather than read as cadence's.
    let what = if m.class == Class::Clean {
        quoted(&m.says)
    } else {
        m.says.clone()
    };
    let says = format!(
        "{what}: {} against at most {}",
        figure(m.now),
        figure(m.target.unwrap_or_default())
    );
    if m.key.starts_with(rounds::FRUITLESS) {
        return vec![fruitless_asked(m, says)];
    }
    filed_by_kind(m, rank, says)
}

/// Each miss of a miss measure, filed with its own owner, each owner
/// naming their own miss.
fn misses_filed(m: &Measure) -> Vec<Filed> {
    m.behind
        .iter()
        .filter_map(|line| line.rsplit_once(" · "))
        // A miss held only because the hour couldn't look is the hour's
        // to fix, not its owner's, so it isn't put to them: a measure
        // unread, or what runs here unseen.
        .filter(|(_, owner)| {
            owner.split_once(HELD).is_none_or(|(_, why)| {
                !BLIND.iter().any(|b| why.ends_with(b))
                    && why
                        .split_once(UNRUN)
                        .is_none_or(|(_, unrun)| !unrun.starts_with(UNSEEN))
            })
        })
        .map(|(what, owner)| {
            // A note after the owner, ", though its check ...", is no
            // address: it says the check merged and a measure still
            // holds the miss, so the owner isn't asked for a check again.
            let (owner, held) = owner.split_once(HELD).unwrap_or((owner, ""));
            // A held miss is its own finding, so the owner hears of the
            // hold though the ask for a check is still open.
            let key = if held.is_empty() {
                format!("hour:miss:{what}")
            } else {
                format!("hour:miss-held:{what}")
            };
            let text = asked_of_owner(&quoted(what), held);
            Filed {
                key,
                owner: owner
                    .split(',')
                    .next()
                    .unwrap_or_default()
                    .trim()
                    .to_owned(),
                says: format!("a miss Joel found himself: {what}"),
                names: vec![what.to_owned()],
                text,
            }
        })
        .collect()
}

/// The asks of a measure other than a miss or fruitless rounds, by what
/// kind of line it is: a date told late, the findings, the worst queue,
/// the untested misses, a routed line for each owner, or the measure's
/// own line, with `says` its figure against its target.
fn filed_by_kind(m: &Measure, rank: Option<usize>, says: String) -> Vec<Filed> {
    if m.key.starts_with(told_late::KEY) {
        return told_late_asked(m, &says);
    }
    if m.key == causes::KEY {
        return causes_asked(m);
    }
    if m.key == unproven::KEY {
        return unproven_asked(m, &says);
    }
    if m.key == FINDINGS {
        return findings_filed(m);
    }
    if m.key.starts_with(QUEUE) {
        return vec![queue_asked(m, says)];
    }
    if m.key == UNTESTED {
        return untested_asked(m, &says);
    }
    if let Some(what) = on_the_way(&m.key) {
        return vec![on_the_way_asked(m, &what, says)];
    }
    let mut owners: Vec<(String, Vec<String>)> = by_owner(m).into_iter().collect();
    // A slip's, a date at risk's or a hold's lines come oldest first, so
    // their owners are asked in that order under [`OWNERS_HOURLY`], each
    // by the first line [`by_owner`] gave them: by its owner, as two
    // owners' lines can read alike (#7554's round, F2).
    if by_line(m) {
        let first = |owner: &str| {
            m.behind
                .iter()
                .position(|line| {
                    line.rsplit_once(" · ").is_some_and(|(_, by)| {
                        (if by.is_empty() { m.owner.as_str() } else { by }) == owner
                    })
                })
                .unwrap_or(usize::MAX)
        };
        owners.sort_by_key(|(owner, _)| first(owner));
    }
    let (is, yours) = told_as(rank);
    if !owners.is_empty() {
        return owners
            .into_iter()
            .map(|(owner, lines)| {
                // Quoted, as they're named by the repository or a cell,
                // not by cadence.
                let files = lines
                    .iter()
                    .map(|f| quoted(f))
                    .collect::<Vec<_>>()
                    .join(", ");
                let names = lines.iter().flat_map(|f| names_of(&m.key, f)).collect();
                let (things, closes) = match (m.class, m.key.as_str()) {
                    (Class::Cells, REPORTS) => ("reports", "none of them is left"),
                    (Class::Cells, key) if key.starts_with(QUESTS) => {
                        ("quests", "none of them is left")
                    }
                    (Class::Cells, _) => ("cells", "none of them is left"),
                    (Class::Slip, holds::KEY) => ("holds", "none of them is left"),
                    (Class::Slip, _) => ("dates", "none of them is left"),
                    _ => ("files", "its figure is back in"),
                };
                Filed {
                    key: format!("hour:{}:{owner}", m.key),
                    says: format!("{says}, yours: {files}"),
                    names,
                    text: format!(
                        "cadence hour: {is} {says}, and these of \
                         its {things} are yours: {files}. Please reply with their cause and fix \
                         in his order of importance, never by a date, or why they can't move. \
                         It closes by itself once {closes}."
                    ),
                    owner,
                }
            })
            .collect();
    }
    // A switch hold's ask is its holder's own, keyed by them, so the next
    // holder's is another, asked afresh, and nothing the last said or was
    // asked reaches it.
    let key = if m.key == HELD_BY_A_HOLD {
        format!("hour:{}:{}", m.key, m.owner)
    } else {
        format!("hour:{}", m.key)
    };
    vec![Filed {
        key,
        owner: m.owner.clone(),
        names: Vec::new(),
        text: format!(
            "cadence hour: {yours}, {says}. Please reply with its cause and fix in \
             his order of importance, never by a date, or why it can't move. It closes by \
             itself once its figure is back in."
        ),
        says,
    }]
}

/// What a measure of the way the sessions' calls go out names, by its
/// key: the model relay, pi's calls themselves, or the path to an origin;
/// none for any other.
fn on_the_way(key: &str) -> Option<String> {
    if key.starts_with(relay::PREFIX) {
        return Some("the model relay".to_owned());
    }
    if key.starts_with(calls::PREFIX) {
        return Some("the sessions' model calls".to_owned());
    }
    key.strip_prefix(path::PREFIX)
        .map(|origin| format!("the path to {origin}"))
}

/// The ask to the keeper of the way out about one of its counts past its
/// ceiling, with what is behind it (its commonest causes, and the path
/// beside the calls), so the cause comes back tested.
fn on_the_way_asked(m: &Measure, what: &str, says: String) -> Filed {
    let causes = if m.behind.is_empty() {
        String::new()
    } else {
        // Each is quoted, kept to one line and rid of its own quotes, since
        // a cause is the relay's, the origin's or pi's error text, so it
        // never reads as cadence's words to the agent it reaches.
        let quoted: Vec<String> = m
            .behind
            .iter()
            .map(|cause| format!("\"{}\"", cause.replace(['"', '\n', '\r'], " ")))
            .collect();
        format!(" Most of them: {}.", quoted.join("; "))
    };
    Filed {
        key: format!("hour:{}", m.key),
        owner: m.owner.clone(),
        text: format!(
            "cadence hour: {what} is past its ceiling, {says}.{causes} Please reply \
             with its tested cause and its fix, taking it in his order of importance and \
             never by a date. It closes by itself once its figure is back in."
        ),
        says,
        names: Vec::new(),
    }
}

/// The ask about a merge's rounds past five that caught nothing. Its
/// rounds can't be taken back, so its figure never comes in: the owner is
/// asked what they caught, and it closes as the merge leaves the day's
/// count.
fn fruitless_asked(m: &Measure, says: String) -> Filed {
    Filed {
        key: format!("hour:{}", m.key),
        owner: m.owner.clone(),
        names: Vec::new(),
        text: format!(
            "cadence hour: {says}. Past round five a round raises only what would \
             mislead Joel or break something. Please reply with what those rounds \
             caught that the fixes record misses, or what keeps the next merge to five. \
             It closes by itself once the merge is a day old."
        ),
        says,
    }
}

/// The ask to its owner about each date moved too late to warn whoever
/// waited, each line naming its owner last as the misses' do; filed move
/// by move, so a later move of an owner whose ask is open is still told.
/// A move can't be taken back, so its figure never comes in by steering:
/// it closes once its line is gone, a day after the move.
fn told_late_asked(m: &Measure, says: &str) -> Vec<Filed> {
    m.behind
        .iter()
        .filter_map(|line| line.rsplit_once(" · "))
        .map(|(date, owner)| Filed {
            key: format!("hour:{}:{owner}:{date}", m.key),
            says: format!("{says}, yours: {date}"),
            names: vec![date.to_owned()],
            text: format!(
                "cadence hour: {says}, and this move is yours: {}. A date moved this \
                 late leaves whoever waits on it no time to plan round it. Please reply \
                 with what held the word back and what tells the next move sooner. It \
                 closes by itself a day after the move.",
                quoted(date)
            ),
            owner: owner.to_owned(),
        })
        .collect()
}

/// The ask to its sender about each message claiming a rule or wish of
/// Joel's with no word of his behind it, filed message by message, each
/// line opening with the message's short id in brackets and naming its
/// sender last. It closes once its line is gone: when its sender answers,
/// which settles every claim it sent before, replaces the message, or a
/// day after it was sent. Each sender is asked about its oldest ones, as
/// [`ruled::asked_of_each`] gives them, and at most once a day, as
/// [`asked_lately`] holds it, so a day's backlog wakes a cell once rather
/// than for every message in it, and at most [`RULED_HOURLY`] senders an
/// hour, as [`ask_claims`] holds it. Only [`back_in`] and the age close
/// in [`file`] close these, by this measure's key, so a revert of the
/// measure must first settle every open `hour:rulings-unsourced:` entry,
/// as `cadence owe --done hour:rulings-unsourced:` does, or each goes late
/// and stays open.
fn ruled_asked(m: &Measure) -> Vec<Filed> {
    ruled::asked_of_each(&m.behind)
        .into_iter()
        .filter_map(|line| line.rsplit_once(" · "))
        .filter_map(|(claim, owner)| {
            let (id, said) = claim.strip_prefix('[')?.split_once("] ")?;
            Some(Filed {
                key: format!("hour:{}:{owner}:{id}", m.key),
                says: format!(
                    "a claim of his rule with no word of his, yours: {}",
                    ruled::quoted(said)
                ),
                text: ruled::ask(id, said),
                names: Vec::new(),
                owner: owner.to_owned(),
            })
        })
        .collect()
}

/// Whether `prefix` names musts `cadence owe --done` may close at once:
/// the asks [`ruled_asked`] files, every sender's or one sender's, since
/// it files one a message. Any other prefix is refused, since one such as
/// `hour:` would close every owner's musts, each told nothing.
#[must_use]
pub fn closed_together(prefix: &str) -> bool {
    prefix
        .strip_prefix(&format!("hour:{}:", ruled::KEY))
        .is_some_and(|owner| owner.split(':').count() <= 2)
}

/// The ask to each class's owner about a cause found on three or more
/// changes in a week, filed class by class, so each owner fixes the cause
/// once rather than each change's reviewer fixing it again. It closes once
/// its owner names the fix, and stays closed for the week its cases count
/// over, or once its line goes: a repository's own line goes once the
/// class falls under the bar or is found there on no change, and the
/// class's own, which counts the rest, once the rest falls under it. A
/// case after that brings the same line back, counted as reopened. The class is quoted, since an
/// unfolded one is in a sender's own words, so it never reads as
/// cadence's. A line saying the mesh couldn't be read, or what was read
/// couldn't be kept, asks nobody: it names no class.
fn causes_asked(m: &Measure) -> Vec<Filed> {
    m.behind
        .iter()
        .filter_map(|line| line.rsplit_once(" · "))
        .filter(|(line, _)| !causes::names_no_class(line))
        .map(|(line, owner)| {
            let class = causes::class_of(line);
            // Its changes are senders' words too, so a backtick in one can't
            // read as marking cadence's own command.
            let found = line
                .get(class.len() + 1..)
                .unwrap_or_default()
                .trim()
                .replace('`', "'");
            let key = format!("hour:{}:{class}", m.key);
            let done = causes::shell_quoted(&key);
            Filed {
                says: format!("a cause found again and again, yours: \"{class}\", {found}"),
                text: format!(
                    "cadence hour: a cause is found again and again, and it is yours: \
                     \"{class}\", {found}. Please reply, in his order of importance and \
                     never by a date, with the one fix that \
                     stops it at its root, such as a check that refuses it or a shared piece \
                     every change uses, or why it can't have one. Once it lands, name it with \
                     `cadence owe --done {done} 'FIX'`, and it stays closed for the week its \
                     cases count over. Until then it also closes once this line goes: a \
                     repository's own line once the class is on fewer than three changes in \
                     a week or on none there, and the class's own, which counts the \
                     repositories with no owner of their own, once those are on fewer than \
                     three."
                ),
                key,
                owner: owner.to_owned(),
                names: vec![class.to_string()],
            }
        })
        .collect()
}

/// The ask to the cell answering for each of his asks landed with no probe
/// passing since, each line naming the ask and when it was asked before its
/// state, and its cell last; filed ask by ask, so each cell hears of its
/// own. It closes once the ask's line is gone from the measure, read: its
/// probe passed, he confirmed it, or it left the week. The week's asks
/// naming no probe are one line, its keeper's, asked to write them. A line
/// only cadence's own sight holds is the hour's to mend, so it isn't put to
/// the cell.
fn unproven_asked(m: &Measure, says: &str) -> Vec<Filed> {
    m.behind
        .iter()
        .filter(|line| !unproven::blind(line))
        .filter_map(|line| line.rsplit_once(" · "))
        .filter_map(|(ask, owner)| Some((ask.rsplit_once("; ")?, owner)))
        .map(|((ask, state), owner)| {
            let key = format!("hour:{}:{owner}:{ask}", m.key);
            // His words are in the key, so it's quoted to stay one word,
            // and nothing in it runs, when pasted.
            let done = causes::shell_quoted(&key);
            Filed {
                says: format!("{says}, yours: {ask}; {state}"),
                text: if ask == unproven::UNNAMED {
                    format!(
                        "cadence hour: {says}, and these are yours to write probes for: \
                         {ask}; {state}. No cell can prove what it was asked without one. \
                         Please write each one's probe, or say why they can't have one with \
                         `cadence owe --done {done} WHY`, which holds until their count \
                         grows. It closes by itself once none is left."
                    )
                } else {
                    format!(
                        "cadence hour: {says}, and this one's result is yours: {ask}; \
                         {state}. A merge isn't done until he has what he asked for. Please \
                         run its probe, as the asks list names it, and fix what it shows, or \
                         say why it can't pass yet \
                         with `cadence owe --done {done} WHY`, which holds until its state \
                         moves. It closes by itself once its probe passes here, or once it's \
                         a week landed and left to the backfill."
                    )
                },
                key,
                owner: owner.to_owned(),
                // Its key is one ask's already, and its cell's why, not
                // the day, holds it.
                names: Vec::new(),
            }
        })
        .collect()
}

/// Each owner's ask for a test that runs to catch their misses again, in
/// the orchestrator's ruling (23 November): every miss gets a check that
/// runs. It closes once none of the measure's lines names them.
fn untested_asked(m: &Measure, says: &str) -> Vec<Filed> {
    by_owner(m)
        .into_iter()
        .map(|(owner, lines)| {
            // Each miss by its name and time, through the ")" closing
            // its time, since the name is its owner's words and may hold
            // a ", " of its own.
            let names = lines.iter().map(|l| miss_named(l)).collect();
            let misses = lines
                .iter()
                .map(|l| quoted(l))
                .collect::<Vec<_>>()
                .join("; ");
            Filed {
                key: format!("hour:{}:{owner}", m.key),
                says: format!("{says}, yours: {misses}"),
                names,
                text: format!(
                    "cadence hour: {says}, and these misses are yours: {misses}. Each needs \
                     a test that fails if it comes back, merged where its repository's own \
                     checks run it. Please name each, in his order of importance and never \
                     by a date, with `pain-points test \
                     --miss AT --test \"REPO PATH NAME\"`, AT being the miss's time as the \
                     ledger has it, or reply why it can't have one. It closes by itself once \
                     cadence finds each test where it runs."
                ),
                owner,
            }
        })
        .collect()
}

/// An untested miss's line, `{name} ({at}), {why}`, by its name and time:
/// through the first "), " closing a parenthesis that opens on a digit,
/// as its time does, or the whole line where there's none. The name and
/// the why are words, either of which may hold a "), " of its own.
fn miss_named(line: &str) -> String {
    line.match_indices("), ")
        .map(|(at, _)| at)
        .find(|&at| {
            line[..at]
                .rfind(" (")
                .is_some_and(|open| line[open + 2..].starts_with(|c: char| c.is_ascii_digit()))
        })
        .map_or_else(|| line.to_owned(), |at| line[..=at].to_owned())
}

/// The worst queue's ask, in Joel's terms for a queue (20 November): what
/// it protects, whether the work could go without it, and a change weighed
/// against others, never a date, kept its owner's while their session
/// takes turns.
fn queue_asked(m: &Measure, says: String) -> Filed {
    Filed {
        key: format!("hour:{}", m.key),
        owner: m.owner.clone(),
        names: Vec::new(),
        text: format!(
            "cadence hour: the worst queue today is yours, {says}. Please reply, in his \
             order of importance and never by a date, with what it protects, whether the work \
             could go without it, and the change that keeps the protection without the wait, \
             weighed against at least two designs beside the obvious one. It closes by itself \
             once its p90 is back in, and stays yours while your session takes turns; only \
             half a day with none tells the orchestrator, and then not before a week, as its \
             change takes its time."
        ),
        says,
    }
}

/// A routed measure's lines, a clean measure's files, a cell measure's
/// cells, a slipped date or a hold, by the owner each is said with; empty
/// for every other class. A slip's or hold's line naming no owner goes to
/// the measure's own, as the whole list did before its lines were split:
/// filed to no owner, it would be put to nobody (#7532's round, F2).
pub fn by_owner(m: &Measure) -> BTreeMap<String, Vec<String>> {
    let mut owners: BTreeMap<String, Vec<String>> = BTreeMap::new();
    if routed(m) {
        for (file, owner) in m.behind.iter().filter_map(|line| line.rsplit_once(" · ")) {
            let owner = if owner.is_empty() && by_line(m) {
                m.owner.as_str()
            } else {
                owner
            };
            owners
                .entry(owner.to_owned())
                .or_default()
                .push(file.to_owned());
        }
    }
    owners
}

/// Whether a measure's lines each name their own owner, after ` · `, so
/// its drag is filed with each of them rather than with the measure's
/// owner: a clean file's, a cell's, and a slipped date's or a hold's,
/// whose count spans every owner on the asks list or the mesh, so none is
/// put to the oldest's owner alone (ISXEG8, 29 November).
fn routed(m: &Measure) -> bool {
    matches!(m.class, Class::Clean | Class::Cells) || by_line(m)
}

/// Whether `m` is a slip measure whose lines each name their owner, and
/// whose owner's ask closes once none of its lines names them, as a
/// cell's does.
/// Only the slips and the dates at risk of each kind are: not the parked
/// asks' count, whose lines are rulings, whatever its key opens with
/// (#7532's round, F3). Filed whole, the soonest date's owner was asked
/// of every other owner's (#7532's whole round, F85). No hour counts the
/// carried kind yet; it's named so one that does isn't filed whole again
/// (#7532's whole round, F68).
fn by_line(m: &Measure) -> bool {
    let slips = [Tracking::His, Tracking::Derived, Tracking::Carried]
        .into_iter()
        .any(|which| m.key == which.key(SLIPS) || m.key == which.key(at_risk::KEY));
    m.class == Class::Slip && (slips || m.key == holds::KEY)
}

/// Whether the class of cause `class` is back in: it's its owner's until
/// the measure, read, no longer names it; a measure that couldn't read the
/// mesh names only that. Nor does one naming only the first few of more
/// classes over the bar say the rest are back in, so it closes none it
/// leaves unnamed.
fn cause_back_in(class: &str, measures: &[Measure]) -> bool {
    measures
        .iter()
        .find(|m| m.key == causes::KEY)
        .is_some_and(|m| {
            !m.behind
                .iter()
                .any(|line| [causes::UNREAD, causes::MORE].contains(&causes::class_of(line)))
                && !m.behind.iter().any(|line| causes::class_of(line) == class)
        })
}

/// Whether the ask about a claim of his rule filed as `key`, an hour's
/// key with its `hour:` taken off, is back in, or none when `key` is no
/// such ask. A claim is its sender's until its message's line is gone
/// from the measure, read; with the mesh unread it says nothing, so it
/// stays open.
fn claim_back_in(key: &str, measures: &[Measure]) -> Option<bool> {
    let (owner, id) = key
        .strip_prefix(ruled::KEY)?
        .strip_prefix(':')?
        .rsplit_once(':')?;
    let (opens, ends) = (format!("[{id}] "), format!(" · {owner}"));
    Some(
        measures
            .iter()
            .find(|m| m.key == ruled::KEY)
            .is_some_and(|m| {
                m.target.is_some()
                    && !m
                        .behind
                        .iter()
                        .any(|line| line.starts_with(&opens) && line.ends_with(&ends))
            }),
    )
}

/// Whether the ask unproven filed as `key`, an hour's key with its
/// `hour:` taken off, its owner and its ask after the measure's key, is
/// back in, or none when `key` is no such ask. It's its cell's until its
/// line, whatever its state now, is gone from the measure, read;
/// unjudged, it stays open, unless only cadence's sight of the lines left
/// unjudges it, since a line gone is still known gone. A line only
/// cadence's own sight holds still stands, as what it can't see for an
/// hour hasn't passed, so neither the ask nor the why its cell gave is let
/// go. It answers none rather than a bool, as [`claim_back_in`] does, so
/// [`back_in`] stays within clippy's hundred lines.
fn unproven_back_in(key: &str, measures: &[Measure]) -> Option<bool> {
    let rest = key.strip_prefix(unproven::KEY)?.strip_prefix(':')?;
    let Some((owner, ask)) = rest.split_once(':') else {
        return Some(false);
    };
    let (opens, ends) = (format!("{ask}; "), format!(" · {owner}"));
    Some(
        measures
            .iter()
            .find(|m| m.key == unproven::KEY)
            .is_some_and(|m| {
                (m.target.is_some() || unproven::sightless(m))
                    && !m
                        .behind
                        .iter()
                        .any(|line| line.starts_with(&opens) && line.ends_with(&ends))
            }),
    )
}

/// Whether the switch hold's ask filed as `key`, an hour's key with its
/// `hour:` taken off, is back in, or none when `key` is no such ask: its
/// holder's own line read and within its target, whoever else holds now.
fn hold_back_in(key: &str, measures: &[Measure]) -> Option<bool> {
    let holder = shown::hold_holder(key)?;
    Some(
        shown::holders_line(holder, measures)
            .is_some_and(|m| m.target.is_some() && m.past().is_none()),
    )
}

/// Whether the drag filed as `key` is back in: its miss no longer open,
/// or its measure read and within its target; a drag filed for each line's
/// owner carries that owner after its measure's key, and a cells one is
/// back in once none of the measure's lines names them, since a cell's
/// line goes only when it is fixed. A clean file's line can go as the day
/// turns, so a clean one waits for its zone. A measure that couldn't be
/// read says nothing, so it closes none. A merge whose rounds past five
/// caught nothing is back in once its line is gone, the merge a day old,
/// unless the rounds measure couldn't read the review record. A figure of
/// his apps gone from an hour that read their file whole was renamed or
/// dropped by its owner, so it's back in, as nothing would bring it back.
/// An ask unproven is back in as `unproven_back_in` says, and a class of
/// cause as `cause_back_in` does.
fn back_in(key: &str, measures: &[Measure]) -> bool {
    let key = key.strip_prefix("hour:").unwrap_or(key);
    if key.starts_with(rounds::FRUITLESS) {
        return !measures.iter().any(|m| m.key == key) && measures.iter().any(rounds::read_whole);
    }
    if let Some(class) = key
        .strip_prefix(causes::KEY)
        .and_then(|rest| rest.strip_prefix(':'))
    {
        return cause_back_in(class, measures);
    }
    // A date told late is its owner's until its line is gone from the
    // measure, read; with the asks list unread it says nothing, so stays
    // open.
    let late = measures.iter().find_map(|m| {
        let moved = key.strip_prefix(m.key.as_str())?.strip_prefix(':')?;
        m.key.starts_with(told_late::KEY).then_some((m, moved))
    });
    if let Some((m, moved)) = late {
        let line = moved
            .split_once(':')
            .map(|(owner, date)| format!("{date} · {owner}"));
        return m.target.is_some() && line.is_none_or(|line| !m.behind.contains(&line));
    }
    if let Some(back) = claim_back_in(key, measures)
        .or_else(|| unproven_back_in(key, measures))
        .or_else(|| hold_back_in(key, measures))
    {
        return back;
    }
    if gone(key, measures) {
        return true;
    }
    // The ask for a check closes once the check merged and only a measure
    // holds the miss; that hold is its own finding, closing once judged.
    let asked = key.strip_prefix("miss:").map(|what| (what, false));
    if let Some((what, held)) = asked.or_else(|| key.strip_prefix("miss-held:").map(|w| (w, true)))
    {
        // A ledger not read whole says nothing of which misses are gone.
        if measures
            .iter()
            .any(|m| m.class == Class::Miss && m.target.is_none())
        {
            return false;
        }
        let open = format!("{what} · ");
        return !measures
            .iter()
            .filter(|m| m.class == Class::Miss)
            .flat_map(|m| &m.behind)
            .filter_map(|line| line.strip_prefix(&open))
            .any(|by| by.contains(HELD) == held);
    }
    // A finding's drag carries its owner and its short id, and is back in
    // once the findings measure, read, holds no line of it but one held for
    // good, by a change cadence can't read: its owner has done what they
    // can, so it never goes late beside their name. An hour that can't
    // look keeps it open, so it isn't closed and filed again.
    let finding = key
        .strip_prefix(FINDINGS)
        .and_then(|rest| rest.strip_prefix(':'))
        .and_then(|rest| rest.rsplit_once(':'));
    if let Some((owner, short)) = finding {
        let (opens, ends) = (format!("{short} from "), format!(" · {owner}"));
        return measures
            .iter()
            .find(|m| m.key == FINDINGS)
            .is_some_and(|m| {
                m.target.is_some()
                    && !m.behind.iter().any(|line| {
                        line.starts_with(&opens) && line.ends_with(&ends) && !held_for_good(line)
                    })
            });
    }
    measures
        .iter()
        .find_map(|m| {
            if m.key == key {
                return Some((m, None));
            }
            let owner = key.strip_prefix(m.key.as_str())?.strip_prefix(':')?;
            routed(m).then_some((m, (m.class == Class::Cells || by_line(m)).then_some(owner)))
        })
        .is_some_and(|(m, owner)| {
            let owners = by_owner(m);
            // A slip measure past its target with no line naming an owner
            // read nothing it could split, as holds with no mesh to read,
            // so it says no owner's lines are gone (#7532's round, F1).
            let unread = by_line(m) && m.past().is_some() && owners.is_empty();
            // A slip measure's whole-list ask, filed before its dates went
            // to their owners or while none named one, closes once they do.
            let to_each = owner.is_none() && by_line(m) && !owners.is_empty();
            m.target.is_some()
                && !unread
                && (m.past().is_none()
                    || to_each
                    || owner.is_some_and(|owner| !owners.contains_key(owner)))
        })
}

/// Whether what the drag filed as `key` measures is gone, so its ask is
/// settled with no figure to come back in or fix to show. A path is
/// measured for each origin the deployer names, sampled or not, so a path
/// gone from the hour is an origin no longer named; a sampler that stopped
/// leaves its paths unjudged, so their asks stay. A relay that logged
/// nothing carried nothing, as when it is stopped and pi goes to the
/// origin itself, whose own calls judge that hour; a journal unread says
/// nothing. The site is measured each hour its feed is named, judged or
/// not, so a site gone from the hour is one no longer sampled. A figure of
/// his apps gone from an hour that read their file was renamed or dropped
/// by its owner; an unread file leaves only its one line, never a figure,
/// so none is gone then.
fn gone(key: &str, measures: &[Measure]) -> bool {
    let key = key.strip_prefix("hour:").unwrap_or(key);
    let carried = measures.iter().any(|m| m.key == key);
    let quiet = key.starts_with(relay::PREFIX)
        && measures
            .iter()
            .any(|m| m.key == key && m.says.ends_with(relay::QUIET));
    let apps_read =
        key.starts_with(apps::FIGURE) && measures.iter().any(|m| m.key.starts_with(apps::FIGURE));
    quiet || (!carried && (key.starts_with(path::PREFIX) || key == site::KEY || apps_read))
}

/// Whether no measure this hour carries `key`, itself or as the measure
/// whose owner follows it, while its source made others, so a line filed
/// under it has nothing left to come back in: a file its repository no
/// longer lists beside the ones it does. Such a line closes a day after
/// it was asked, rather than staying open for good and holding back a new
/// ask if the measure comes back. A source that made none this hour, as
/// code health's file unread, closes nothing, and nor does a measure that
/// is a source of its own, as one cadence stopped making, which its owner
/// closes with `cadence owe --done`. A key with a rule of its own for an
/// hour that couldn't look (rounds, a date told late, his apps, a miss or
/// a finding) is left to that rule, and a switch hold's holder's line to
/// [`hold_forgotten`].
fn vanished(key: &str, entry: &Entry, measures: &[Measure]) -> bool {
    if shown::hold_holder(key).is_some() {
        return hold_forgotten(entry, measures);
    }
    let owner = entry.owner.as_deref();
    let own_rule = [
        rounds::FRUITLESS,
        told_late::KEY,
        apps::FIGURE,
        FINDINGS,
        "miss:",
        "miss-held:",
    ];
    !own_rule.iter().any(|rule| key.starts_with(rule)) && left_by_its_source(key, owner, measures)
}

/// Whether the switch hold `entry` asked its holder of is forgotten. The
/// hour measures a holder's line every hour their hold is remembered,
/// charged or not, so one with no line of theirs, none or only another
/// holder's, has forgotten it. Its holder is the one its key names, as
/// each holder's ask is their own. A line owned by no one says the hour
/// couldn't read the hold it last kept, and forgets none.
pub(super) fn hold_forgotten(entry: &Entry, measures: &[Measure]) -> bool {
    let holder = shown::hold_holder(&entry.key);
    !measures.iter().any(|m| {
        m.key == HELD_BY_A_HOLD && (m.owner.is_empty() || holder == Some(m.owner.as_str()))
    })
}

/// Whether no measure this hour carries `key`, filed without its `hour:`,
/// itself or as the measure whose owner follows it, while its source made
/// others: the one sign that its source was read and left it out, since a
/// source that couldn't read may say so under a key of its own, as his
/// apps' one unread line, or make nothing.
fn left_by_its_source(key: &str, owner: Option<&str>, measures: &[Measure]) -> bool {
    let carried = |m: &Measure| {
        key == m.key
            || key
                .strip_prefix(m.key.as_str())
                .is_some_and(|rest| rest.starts_with(':'))
    };
    // A line filed for each of its measure's owners carries the owner
    // after the measure's key, so its source is read from the key the
    // measure had.
    let filed = owner
        .and_then(|owner| key.strip_suffix(owner)?.strip_suffix(':'))
        .unwrap_or(key);
    let source = filed
        .rsplit_once(':')
        .map(|(source, _)| format!("{source}:"));
    !measures.iter().any(carried)
        && source.is_some_and(|source| measures.iter().any(|m| m.key.starts_with(&source)))
}

/// Whether a drag filed as `key` is held for the week once its fix is
/// named: only a class of cause is, since only its cases go on counting
/// from before the fix. Any other drag is back in or not by its figure.
pub fn held_when_fixed(key: &str) -> bool {
    key.strip_prefix("hour:")
        .is_some_and(|key| key.starts_with(causes::KEY))
}

/// Whether `key` is a class of cause its owner closed by naming its fix
/// within the week before `now`: its cases still count from before the
/// fix, so filing it again would ask for the fix just named. A bare
/// `--done`, which names none, holds nothing. The measure can't tell a
/// case from before the fix from one after it, so a fix that didn't hold
/// is asked of again only once its week is out: the cost of not asking
/// for a fix just named.
fn fixed_lately(ledger: &[Entry], key: &str, now: i64) -> bool {
    held_when_fixed(key)
        && ledger.iter().any(|e| {
            e.key == key
                && e.fixed.is_some()
                && e.closed.is_some_and(|at| at > now - causes::WITHIN)
        })
}

/// Whether `owner` was asked about a claim of his rule within the day
/// before `now`, open or closed: each ask wakes it if it's parked, and
/// one answer settles every claim it sent before, so it's asked at most
/// once a day however many it made. When an ask was filed is when it was
/// last sent, as the age close in [`file`] reads it too, rather than its
/// due less [`RULED_DUE`], so a ledger saved under another due still reads
/// right.
fn asked_lately(ledger: &[Entry], owner: &str, now: i64) -> bool {
    let keyed = format!("hour:{}:{owner}:", ruled::KEY);
    ledger
        .iter()
        .any(|e| e.key.starts_with(&keyed) && e.last_to > now - DAY)
}

/// Whether the ask unproven filed as `one` was closed by its cell, with
/// `cadence owe --done KEY WHY`, while its line said what it says now: the
/// cell has said why it can't pass yet, so it isn't asked again until the
/// line's state moves. A bare `--done`, which says no why, holds nothing;
/// nor does a close the hour made as its line went, or one whose line has
/// gone since (`unheld`), so a pass then the same failure is asked again;
/// nor does the measure's figure, which moves with every other ask, nor
/// cadence's note that it can't tell what runs now (`own_state`).
fn held(ledger: &[Entry], one: &Filed) -> bool {
    ledger
        .iter()
        .rev()
        .find(|e| e.key == one.key)
        .is_some_and(|e| {
            let (was, now) = (own_state(&e.words), own_state(&one.says));
            // The keeper's count of asks naming no probe holds while it
            // isn't past what its why was given against, since one falling
            // is a probe written or the clock.
            let same = match (unnamed_count(&e.words), unnamed_count(&one.says)) {
                (Some(was), Some(now)) => now <= was,
                _ => was == now,
            };
            !e.open && e.closed.is_some() && e.fixed.is_some() && same
        })
}

/// Whether a cell closed the ask unproven filed as `one` with a why since
/// the hour last told it, and so the close is taken to hold what the line
/// says now: a cell that ran its probe, which moved the line, then said
/// why it can't pass, said it of the line as it moved. Taken once, as the
/// hour tells it, so a move after is asked again.
fn adopted(ledger: &mut [Entry], one: &Filed, now: i64) -> bool {
    // The keeper's count is held against the count its why was given
    // against, never the next hour's, or a fall would lower the bar.
    if unnamed_count(&one.says).is_some() {
        return false;
    }
    let Some(entry) = ledger.iter_mut().rev().find(|e| e.key == one.key) else {
        return false;
    };
    let since =
        !entry.open && entry.fixed.is_some() && entry.closed.is_some_and(|at| at > entry.last_to);
    if since {
        // A move only cadence's sight made keeps the state the why was
        // given on.
        if own_state(&entry.words) != own_state(&one.says) {
            one.says.clone_into(&mut entry.words);
        }
        entry.last_to = now;
    }
    since
}

/// The state of an ask unproven that `says` holds as its cell's own, after
/// `, yours: `, with cadence's note that it can't tell whether the switch
/// running now carries it taken off: that note comes and goes with the
/// hour's sight, never with the ask, so a why given on the state holds
/// through it.
fn own_state(says: &str) -> Option<&str> {
    let (_, own) = says.split_once(", yours: ")?;
    Some(own.strip_suffix(unproven::THOUGH).unwrap_or(own))
}

/// How many of the week's asks name no probe, when `says` is the keeper's
/// line of them.
fn unnamed_count(says: &str) -> Option<u64> {
    says.split_once(", yours: ")?
        .1
        .strip_prefix(unproven::UNNAMED)?
        .strip_prefix("; ")?
        .strip_suffix(" of them")?
        .parse()
        .ok()
}

/// Lets go each cell's close of an ask unproven whose line is gone from
/// the measure, read: its probe passed, or it left the week, so what it
/// said no longer holds, and the same failure after is asked again.
fn unheld(ledger: &mut [Entry], measures: &[Measure]) {
    let ours = format!("hour:{}:", unproven::KEY);
    for entry in ledger.iter_mut() {
        if !entry.open
            && entry.closed.is_some()
            && entry.key.starts_with(&ours)
            && back_in(&entry.key, measures)
        {
            entry.closed = None;
        }
    }
}

/// Keeps each cell's open ask unproven whose line only cadence's own sight
/// holds now saying what the line says, and its clock stopped while it
/// does: what the hour can't see isn't the cell's to mend, so the time
/// since the hour last read it isn't counted against the cell, and the
/// late ask the hubs show, once sight is back, reads as it stands rather
/// than as it was filed. Only that time is given back, so a blind hour
/// now and then doesn't keep an ask from ever going late; one already
/// late keeps its date, as the hubs were told it. An hour the measure
/// can't read at all, its runs, switches or asks unread, is its keeper's
/// to mend, so every open ask's clock stops through it the same way.
fn blinded(ledger: &mut [Entry], measures: &[Measure], now: i64) {
    let Some(m) = measures.iter().find(|m| m.key == unproven::KEY) else {
        return;
    };
    if m.target.is_none() && !unproven::sightless(m) {
        let unproven = format!("hour:{}:", m.key);
        for entry in ledger
            .iter_mut()
            .filter(|e| e.open && e.key.starts_with(&unproven))
        {
            if !entry.late {
                entry.due += now - entry.last_to.min(now);
            }
            entry.last_to = now;
        }
        return;
    }
    for line in m.behind.iter().filter(|line| unproven::blind(line)) {
        let Some((own, owner)) = line.rsplit_once(" · ") else {
            continue;
        };
        let Some((ask, _)) = own.rsplit_once("; ") else {
            continue;
        };
        let key = format!("hour:{}:{owner}:{ask}", m.key);
        for entry in ledger.iter_mut().filter(|e| e.open && e.key == key) {
            if let Some((says, _)) = entry.words.split_once(", yours: ") {
                entry.words = format!("{says}, yours: {own}");
            }
            if !entry.late {
                entry.due += now - entry.last_to.min(now);
            }
            entry.last_to = now;
        }
    }
}

/// What `one`'s owner heard of it within the day, by each thing it names,
/// or none when it isn't asked now. It is owed once while open, and each
/// thing it names asked at most once a day from when it was last asked,
/// whatever its due: a measure hovering at its line, back in one hour and
/// out the next, would otherwise ask its owner hourly, and a due a week on
/// would keep a queue unasked a week. Only what it named is held a day,
/// not its figure: an owner's other cell or file gone red under the same
/// key is new to them, while fewer of the same, in any order, are not.
/// Each is named by what stays while it's red, as a cell's address, never
/// by its line, which says for how long, and each keeps when it was last
/// asked, so a new one asking again holds none past its own day. A line
/// its owner closed with `cadence owe --done` isn't held by the day, nor
/// one the hour ended on a fall while back (`shown::close`): a
/// bare close holds nothing, and a cause whose fix its owner named this
/// week is held by that. An ask unproven keeps its open line's state as
/// it moves, so the late ask the hubs show reads as it stands, and is held
/// by its cell's why rather than the day, so a pass then the same failure
/// is asked again (`unheld`).
fn unheard(ledger: &mut [Entry], one: &Filed, now: i64) -> Option<BTreeMap<String, i64>> {
    let unproven = one.key.starts_with(&format!("hour:{}:", unproven::KEY));
    if let Some(open) = ledger
        .iter_mut()
        .find(|e| unproven && e.open && e.key == one.key)
    {
        open.words.clone_from(&one.says);
        open.last_to = now;
        return None;
    }
    let under: Vec<&Entry> = ledger.iter().filter(|e| e.key == one.key).collect();
    // A run its owner closed holds nothing by the day, and nor does one
    // the hour ended on a fall while back, since what was said of its fix
    // didn't hold and the line is owed again at once.
    let holds = |e: &&&Entry| e.closed.is_none() && !e.shown.fell();
    let mut heard: BTreeMap<String, i64> = BTreeMap::new();
    for (name, &at) in under
        .iter()
        .filter(holds)
        .flat_map(|e| &e.names)
        .filter(|&(_, &at)| now < at + DAY)
    {
        let last = heard.entry(name.clone()).or_insert(at);
        *last = (*last).max(at);
    }
    // A line naming nothing is held by its key's own ask within the day.
    let held_by_day = if one.names.is_empty() {
        under.iter().filter(holds).any(|e| now < e.last_to + DAY)
    } else {
        one.names.iter().all(|n| heard.contains_key(n))
    };
    let owed_already = under.iter().any(|e| e.open)
        || (held_by_day && !unproven)
        || fixed_lately(ledger, &one.key, now);
    let held_by_why = unproven && (adopted(ledger, one, now) || held(ledger, one));
    (!owed_already && !held_by_why).then_some(heard)
}

/// The keys of `filings` whose open line moves to a new owner this hour:
/// one an ask filed, not a finding of cadence's own, whose owner none of
/// its key's filings names while all of them name one other, and not moved
/// within a day. So two filings of one key naming two owners move nothing,
/// rather than swapping the line and asking both each hour, and an owner
/// read that flaps moves it, and asks again, once a day. An ask unproven
/// keeps its line as it stands (`unheard`).
fn moving(ledger: &[Entry], filings: &[(&Measure, Filed)], now: i64) -> BTreeSet<String> {
    let mut owners: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (_, one) in filings {
        owners
            .entry(one.key.as_str())
            .or_default()
            .insert(one.owner.as_str());
    }
    let unproven = format!("hour:{}:", unproven::KEY);
    owners
        .into_iter()
        .filter(|(key, named)| {
            named.len() == 1
                && !key.starts_with(&unproven)
                && ledger.iter().any(|e| {
                    e.open
                        && e.key == *key
                        && e.kind.is_some()
                        && e.owner
                            .as_deref()
                            .is_none_or(|owner| !named.contains(owner))
                        && e.moved.is_none_or(|at| now >= at + DAY)
                })
        })
        .map(|(key, _)| key.to_owned())
        .collect()
}

/// What `one`'s owner heard of it within the day, and whether its open
/// line moves to a new owner this hour, as `moves` holds it; none when it
/// is owed already and not moving. An open line whose owner moved is filed
/// again, which moves it, and asked of its new owner, who would otherwise
/// hear of it only once it closed with the old, and who has heard nothing
/// of it yet. Its key leaves `moves`, so a second filing of it is owed.
fn heard_or_moved(
    ledger: &mut [Entry],
    one: &Filed,
    moves: &mut BTreeSet<String>,
    now: i64,
) -> Option<(BTreeMap<String, i64>, bool)> {
    if moves.remove(&one.key) {
        return Some((BTreeMap::new(), true));
    }
    unheard(ledger, one, now).map(|heard| (heard, false))
}

/// The owner an ask `key` of `m` is put to, for the asks an hour holds
/// to a cap of owners; none for any other.
type Capped = for<'k> fn(&Measure, &'k str) -> Option<&'k str>;

/// The owner a slip's, a date at risk's or a hold's ask `key` of `m` is
/// put to, or none when `m` isn't split by line or `key` isn't its.
fn owner_in<'k>(m: &Measure, key: &'k str) -> Option<&'k str> {
    by_line(m)
        .then(|| key.strip_prefix(&format!("hour:{}:", m.key)))
        .flatten()
}

/// The owner an ask `key` of `m` wakes: whom a line of the cells' own
/// measures, a cell's or a quest's, was laid to; none for any other
/// measure, and none for the hour's own orchestrator, the measure's
/// owner, which takes its lines in one question each hour whatever
/// they number and holds the lines of every cell it is asked about.
fn woken_in<'k>(m: &Measure, key: &'k str) -> Option<&'k str> {
    let cells = OPENS_WITH_CELL.contains(&m.key.as_str()) || m.key.starts_with(QUESTS);
    (m.class == Class::Cells && cells)
        .then(|| key.strip_prefix(&format!("hour:{}:", m.key)))
        .flatten()
        .filter(|owner| !owner.eq_ignore_ascii_case(&m.owner))
}

/// Which of `filings`' asks that `capped` holds to a cap go out this
/// hour, by key: at most `most` owners in a [`RULED_SPELL`], those asked
/// already within it counted. They're taken in turns across measures,
/// each in the order its measure files them, a slip's, a date at risk's
/// and a hold's oldest first, so a backlog of one kind can't starve a
/// hold that lasts two hours, nor a host of cells idle a quest parked
/// past its start, and an owner already counted takes no second place
/// (#7554's round, F1, F3).
fn owners_asked(
    ledger: &mut [Entry],
    measures: &[Measure],
    filings: &[(&Measure, Filed)],
    (capped, most, now): (Capped, usize, i64),
) -> BTreeSet<String> {
    let mut counted: BTreeSet<String> = ledger
        .iter()
        .filter(|e| is_asked(e) && e.last_to > now - RULED_SPELL)
        .filter_map(|e| measures.iter().find_map(|m| capped(m, &e.key)))
        .map(str::to_owned)
        .collect();
    let mut turns: BTreeMap<&str, usize> = BTreeMap::new();
    let mut owned: Vec<(usize, usize, &Filed, &str)> = Vec::new();
    for (at, (m, one)) in filings.iter().enumerate() {
        if let Some(owner) = capped(m, &one.key) {
            let turn = turns.entry(m.key.as_str()).or_default();
            owned.push((*turn, at, one, owner));
            *turn += 1;
        }
    }
    owned.sort_by_key(|&(turn, at, ..)| (turn, at));
    let mut asked = BTreeSet::new();
    for (_, _, one, owner) in owned {
        if unheard(ledger, one, now).is_none() {
            continue;
        }
        if counted.contains(owner) || counted.len() < most {
            counted.insert(owner.to_owned());
            asked.insert(one.key.clone());
        }
    }
    asked
}

/// The keys of `filings` that wait for a later hour: an ask of an owner
/// of a slip, a date at risk or a hold past [`OWNERS_HOURLY`], and an
/// ask that wakes an owner of the cells' lines past [`WOKEN_HOURLY`]
/// (see `owners_asked`), each cap counting its own.
fn waiting(
    ledger: &mut [Entry],
    measures: &[Measure],
    filings: &[(&Measure, Filed)],
    now: i64,
) -> BTreeSet<String> {
    let caps = [
        (owner_in as Capped, OWNERS_HOURLY),
        (woken_in as Capped, WOKEN_HOURLY),
    ];
    let mut waits = BTreeSet::new();
    for (capped, most) in caps {
        let asked = owners_asked(ledger, measures, filings, (capped, most, now));
        waits.extend(
            filings
                .iter()
                .filter(|(m, one)| capped(m, &one.key).is_some() && !asked.contains(&one.key))
                .map(|(_, one)| one.key.clone()),
        );
    }
    waits
}

/// Files the hour's drag in the loop's ledger as a must of kind `drag`,
/// due a day on, unless it's open there already, and closes each drag
/// filed before that is back in, with its fix shown where it's held to
/// one. Says what to tell the owner of each one newly filed, and how a
/// line held to a fix shown closes. The drag leads, then every measure past its target is
/// filed with its owner, as Joel asked of the loops (26 November): a red
/// line only the card shows steers nothing. That takes in the ones the
/// drag passes over, as a merge whose rounds past five caught nothing,
/// which WCJQSG asked be filed to whoever landed it. A queue is asked
/// instead once a day, its worst alone, and a pain by its hearer. Each is
/// owed once while open, and asked at most once in the day it was given,
/// though one whose measure names a new owner moves to it and is asked of
/// it at once, at most once a day (`moving`). An hour newly wakes at most
/// [`WOKEN_HOURLY`] owners of the cells' lines (`waiting`).
/// Nobody keeps the dates or the asks list since 29 November, so a line
/// left to their keeper is asked of no one; nor, unless `asking` says so,
/// is a slipped date, a date at risk or a miss, and an ask about one still
/// open closes. The card counts them all.
pub fn file_asking(
    ledger: &mut Vec<Entry>,
    measures: &[Measure],
    date: &str,
    now: i64,
    asking: spared::Asking,
) -> Vec<(String, String)> {
    // A line asked of no one closes whatever holds it. A line whose
    // subject is gone closes with nothing to show, but one held to a fix
    // shown whose fix was named closes fixed; one held to a fix shown
    // closes once back in with its fix shown, and any other once back in.
    for e in ledger.iter_mut().filter(|e| e.open && is_asked(e)) {
        let back = |e: &Entry| back_in(&e.key, measures);
        match e.key.strip_prefix("hour:") {
            _ if asks_of_no_one(e, asking) => e.open = false,
            Some(key) if key.starts_with(QUEUE) => e.open = !queues::answered(key, measures),
            // An ask about a claim of his rule closes once its claim is out
            // of the count, or a day after it went, answered or not, since
            // its claim has left the count by then whatever the mesh reads.
            Some(key) if key.starts_with(ruled::KEY) => e.open = e.last_to + DAY > now && !back(e),
            _ if shown::named_and_gone(e, measures, now) => shown::close_as_said(e, now),
            Some(key) if vanished(key, e, measures) && now >= e.last_to + DAY => {
                e.open = false;
            }
            _ if held_to_a_fix(&e.key, &e.axis) && !gone(&e.key, measures) => {
                let back = shown::standing(&e.key, measures);
                shown::close(e, back, date, now);
            }
            _ => e.open = !back(e),
        }
    }
    unheld(ledger, measures);
    blinded(ledger, measures, now);
    let first: Vec<String> = worst(measures, FIRST_WORK)
        .into_iter()
        .map(|m| m.key.clone())
        .collect();
    let rank = |m: &Measure| first.iter().position(|key| *key == m.key);
    // A line filed as red that now leads keeps its own late line, as the
    // lead does, though its owner was asked of it already; one already
    // folded into the late count is said again by name.
    if let Some(lead) = first.first() {
        let (whole, routed) = (format!("hour:{lead}"), format!("hour:{lead}:"));
        for e in ledger.iter_mut().filter(|e| {
            e.open && e.red && is_asked(e) && (e.key == whole || e.key.starts_with(&routed))
        }) {
            e.red = false;
            e.late = false;
        }
    }
    // The lead is filed whatever it is; the two worst after it are filed
    // with the rest below, told they're first work, so a pains measure
    // among them, its hearer telling each, isn't.
    let mut dragging: Vec<&Measure> = worst(measures, 1);
    // A measure filed twice is owed once, as the ledger holds it open. A
    // cause found again and again, his asks unproven, a miss with no test
    // that runs, the findings and each count past its ceiling of the way
    // the calls go out are filed with the rest. The claims of his rule are
    // asked of their senders apart, by [`ask_claims`], which holds them to
    // their cap. A worn drive isn't asked of anyone, as only replacing it
    // moves it, so it stays red on the card.
    dragging.extend(measures.iter().filter(|m| {
        !matches!(m.class, Class::Queues | Class::Pains)
            && m.key != ruled::KEY
            && m.key != wear::WORN
            && m.past().is_some()
    }));
    // The worst queue is asked for its next change once a day, as Joel
    // asked of them, whatever else leads.
    let asked_today = ledger
        .iter()
        .any(|e| e.key.starts_with(&format!("hour:{QUEUE}")) && e.first == date);
    dragging.extend(queues::worst(measures).filter(|_| !asked_today));
    let filings: Vec<(&Measure, Filed)> = dragging
        .into_iter()
        .flat_map(|m| filed(m, rank(m)).into_iter().map(move |f| (m, f)))
        .filter(|(m, one)| one.owner != unproven::KEEPER && asking.of(m))
        .collect();
    let mut moves = moving(ledger, &filings, now);
    let waits = waiting(ledger, measures, &filings, now);
    let mut told = Vec::new();
    for (m, one) in filings {
        let Some((heard, owner_moved)) = heard_or_moved(ledger, &one, &mut moves, now) else {
            continue;
        };
        if waits.contains(&one.key) {
            continue;
        }
        let key = one.key.clone();
        owe::file(
            ledger,
            Owed {
                key: one.key,
                axis: m.class.name().to_owned(),
                owner: one.owner.clone(),
                // The time its owner has to answer before the day judges
                // whether they're on it; a queue's ask is answered by a
                // change weighed against others, which takes longer.
                due: Some(
                    now + match m.class {
                        Class::Queues => QUEUE_DUE,
                        _ => DAY,
                    },
                ),
                says: one.says,
                kind: DRAG.to_owned(),
            },
            by_the_hour(m),
            date,
            now,
        );
        // A line come back within the day keeps what its owner heard of
        // it within the day, beside what it names now, asked now.
        if let Some(e) = ledger.iter_mut().rev().find(|e| e.open && e.key == key) {
            e.red = red(m, rank(m) == Some(0));
            e.names = heard;
            e.names
                .extend(one.names.into_iter().map(|name| (name, now)));
            if owner_moved {
                moved_on(e, now);
            }
        }
        let text = if held_to_a_fix(&key, m.class.name()) {
            shown::asked_to_show(&one.text, &key)
        } else {
            one.text
        };
        told.push((one.owner, text));
    }
    shown::keep_the_unfiled_fallen(ledger, now);
    told
}

/// An ask moved to a new owner `now` takes a fresh day, as its new date
/// says, and goes late, should it, from its new owner, not round the old
/// one's holders.
fn moved_on(e: &mut Entry, now: i64) {
    e.moved = Some(now);
    e.hub = None;
    e.put_to.clear();
}

/// What an ask the hour files from `m` says of who filed it: the hour,
/// from the measure, rather than its owner with `cadence owe`, which its
/// owner never typed.
fn by_the_hour(m: &Measure) -> String {
    format!("filed by cadence's hour from its {} measure", m.key)
}

/// Files the asks about claims of his rule, once [`file`] has closed
/// those back in, and says what to tell each sender. Each sender is asked
/// at most once a day, as [`asked_lately`] holds it, and at most
/// [`RULED_HOURLY`] senders are asked in any [`RULED_SPELL`], counted
/// from the asks the ledger holds rather than within one run, so a second
/// run in the hour asks only what is left of the cap. The hour keeps the
/// ledger before it sends these, unlike its other asks, so a run stopped
/// after sending them doesn't ask the same senders again the next hour:
/// each wakes its cell, and one ask lost costs less than a cell woken
/// twice, since its claim leaves the count within the day all the same.
/// Unless `asking`, as [`ruled::asking`] reads the switch, it files and
/// asks nothing, and the asks already open close by their age in [`file`]
/// within the day. A claim whose ask is still open isn't asked again
/// though its sender's last ask is a day old, as one is when no [`file`]
/// closed it by its age first: asked again, it would wake its cell twice
/// over one claim.
/// Spent asks are forgotten here first, asking or not, rather than in
/// [`file`]: the hour keeps its asked owners' lines by their places in the
/// ledger as it was read, so [`file`] may only change lines in place or
/// add them after, never drop one.
pub fn ask_claims(
    ledger: &mut Vec<Entry>,
    measures: &[Measure],
    date: &str,
    now: i64,
    asking: bool,
) -> Vec<(String, String)> {
    forget_spent_claims(ledger, now);
    let Some(m) = measures
        .iter()
        .find(|m| m.key == ruled::KEY && m.past().is_some())
        .filter(|_| asking)
    else {
        return Vec::new();
    };
    let keyed = format!("hour:{}:", ruled::KEY);
    let spent = ledger
        .iter()
        .filter(|e| e.key.starts_with(&keyed) && e.last_to > now - RULED_SPELL)
        .count();
    let mut left = RULED_HOURLY.saturating_sub(spent);
    let mut told = Vec::new();
    for one in ruled_asked(m) {
        if left == 0 {
            break;
        }
        if ledger.iter().any(|e| e.open && e.key == one.key)
            || asked_lately(ledger, &one.owner, now)
        {
            continue;
        }
        left -= 1;
        owe::file(
            ledger,
            Owed {
                key: one.key,
                axis: m.class.name().to_owned(),
                owner: one.owner.clone(),
                // A claim's ask closes by its age a day after it was
                // filed, so its due is only ever reached with no hour run
                // for a week.
                due: Some(now + RULED_DUE),
                says: one.says,
                kind: DRAG.to_owned(),
            },
            by_the_hour(m),
            date,
            now,
        );
        told.push((one.owner, one.text));
    }
    told
}

/// Drops the asks about claims of his rule that are closed and were last
/// sent more than a day before `now`. Each claim is asked under a key of
/// its own, never filed again once its claim has left the count, so the
/// ledger would otherwise grow by every ask for good; [`asked_lately`]
/// looks back a day and no further, and every other kind of entry is kept.
fn forget_spent_claims(ledger: &mut Vec<Entry>, now: i64) {
    let keyed = format!("hour:{}:", ruled::KEY);
    ledger.retain(|e| {
        e.open
            || e.kind.as_deref() != Some(DRAG)
            || !e.key.starts_with(&keyed)
            || e.last_to > now - DAY
    });
}

#[cfg(test)]
mod tests {
    use super::super::measure;
    use super::super::measures::{cited, drag};
    use super::*;
    use crate::findings::shown::{How, Said, Word};

    /// What the hour files and tells, the asks about claims of his rule
    /// after the rest, as the hour files them.
    fn file_all(
        ledger: &mut Vec<Entry>,
        measures: &[Measure],
        date: &str,
        now: i64,
    ) -> Vec<(String, String)> {
        let mut told = file(ledger, measures, date, now);
        told.extend(ask_claims(ledger, measures, date, now, true));
        told
    }

    /// Asserts each of the hour's asks in `told` puts its line in Joel's
    /// order of importance and asks for no date, since a date only says
    /// when one may rest (Joel, 4 December).
    fn assert_ordered(told: &[(String, String)]) {
        let dated = [
            "within a day",
            "when it will",
            "with its date",
            "by tomorrow",
            "new date",
            "when it lands",
        ];
        for (to, text) in told {
            assert!(
                text.contains("order of importance") && !dated.iter().any(|d| text.contains(d)),
                "the ask of {to} asked for a date, or not in his order: {text}"
            );
        }
    }

    #[test]
    fn a_miss_cadence_cant_see_running_isnt_put_to_its_owner() {
        let mut m = measure("misses", Class::Miss, 1.0, Some(0.0));
        m.behind = vec![format!(
            "the host crashed · OSPHT4{HELD}core #5800{UNRUN}cadence can't see what runs here"
        )];
        assert!(
            filed(&m, Some(0)).is_empty(),
            "the owner was asked about what only the hour can mend"
        );
    }

    #[test]
    fn the_owner_of_a_miss_whose_check_doesnt_run_yet_is_asked_when_it_will() {
        let mut m = measure("misses", Class::Miss, 1.0, Some(0.0));
        m.behind = vec![format!(
            "the host crashed · OSPHT4{HELD}core #5800{UNRUN}the pi hosts don't load it yet"
        )];
        let filed = filed(&m, Some(0));
        assert_eq!(filed.len(), 1, "the miss wasn't put to its owner");
        assert_eq!(filed[0].owner, "OSPHT4");
        assert_eq!(filed[0].key, "hour:miss-held:the host crashed");
        assert!(
            filed[0]
                .text
                .contains("core #5800 merged, but the pi hosts don't load it yet")
                && filed[0]
                    .text
                    .contains("stays yours while your session takes turns")
                && filed[0]
                    .text
                    .contains("half a day with none tells the orchestrator")
                && !filed[0].text.contains("Which check"),
            "its owner was asked for a check again, or not told what keeps it theirs: {}",
            filed[0].text
        );
    }

    #[test]
    fn the_worst_queue_is_asked_once_a_day_beside_the_drag() {
        let queue = |key: &str, now: f64, owner: &str| {
            let mut m = measure(&format!("{QUEUE}{key}"), Class::Queues, now, Some(60.0));
            m.owner = owner.to_owned();
            m
        };
        let slips = measure("slips", Class::Slip, 3.0, Some(0.0));
        let hour = [
            slips.clone(),
            queue("world-walks", 180.0, "WALKS"),
            queue("sends", 90.0, "SENDS"),
        ];
        let mut ledger = Vec::new();
        let told = file(&mut ledger, &hour, "2026-11-21", 1000);
        let owners: Vec<&str> = told.iter().map(|(to, _)| to.as_str()).collect();
        assert_eq!(
            owners,
            ["OWNER", "WALKS"],
            "the drag still leads, and the worst queue is asked"
        );
        assert_ordered(&told);
        // Each ask the hour files says the hour filed it, from which
        // measure, not that its owner typed `cadence owe`.
        let evidence: Vec<&str> = ledger.iter().map(|e| e.evidence.as_str()).collect();
        assert!(
            evidence.contains(&"filed by cadence's hour from its slips measure")
                && evidence
                    .iter()
                    .all(|said| said.starts_with("filed by cadence's hour from its ")),
            "an ask the hour filed reads as its owner's own: {evidence:?}"
        );
        assert!(
            told[1]
                .1
                .contains("what it protects, whether the work could go without it")
                && told[1]
                    .1
                    .contains("two designs beside the obvious one. It closes by itself")
                && told[1]
                    .1
                    .contains("stays yours while your session takes turns")
                && told[1]
                    .1
                    .contains("half a day with none tells the orchestrator")
                && !told[1].1.contains("its date"),
            "asked in Joel's terms: {}",
            told[1].1
        );
        // Later that day another queue is the worst; one ask a day is all.
        let later = [
            slips,
            queue("world-walks", 30.0, "WALKS"),
            queue("sends", 90.0, "SENDS"),
        ];
        assert!(
            file(&mut ledger, &later, "2026-11-21", 4600).is_empty(),
            "a second queue asked the same day"
        );
        assert!(
            !ledger
                .iter()
                .any(|e| e.key == format!("hour:{QUEUE}world-walks") && e.open),
            "a queue back in closes its ask"
        );
        let told = file(&mut ledger, &later, "2026-11-22", 90_000);
        let owners: Vec<&str> = told.iter().map(|(to, _)| to.as_str()).collect();
        assert_eq!(owners, ["SENDS"], "the next day's worst is asked");
    }

    #[test]
    fn a_queue_never_leads_the_drag_and_keeps_its_ask_while_quiet_or_unread() {
        let queue = measure(
            &format!("{QUEUE}world-walks"),
            Class::Queues,
            180.0,
            Some(60.0),
        );
        assert!(
            drag(std::slice::from_ref(&queue)).is_none(),
            "a queue led the drag"
        );
        let pains = measure("pains", Class::Pains, 2.0, Some(0.0));
        assert_eq!(
            drag(&[queue.clone(), pains]).map(|m| m.key.as_str()),
            Some("pains"),
            "a queue led ahead of Joel's pains"
        );
        let mut ledger = Vec::new();
        let told = file(
            &mut ledger,
            std::slice::from_ref(&queue),
            "2026-11-21",
            1000,
        );
        assert_eq!(told.len(), 1, "only the queue's ask: {told:?}");
        assert_eq!(ledger[0].due, 1000 + QUEUE_DUE, "due a week on");
        let unread = Measure {
            says: format!("x{}", queues::UNREAD),
            target: None,
            ..queue.clone()
        };
        file(&mut ledger, &[unread], "2026-11-22", 90_000);
        assert!(ledger[0].open, "a record unread closed the ask");
        let quiet = Measure {
            says: format!("x{}", queues::QUIET),
            target: None,
            ..queue
        };
        file(&mut ledger, &[quiet], "2026-11-22", 93_600);
        assert!(
            ledger[0].open,
            "a quiet queue closed the ask, though a wedged one reads the same"
        );
    }

    #[test]
    fn a_queue_closed_within_a_day_of_its_ask_isnt_asked_again_past_midnight() {
        let queue = measure(
            &format!("{QUEUE}world-walks"),
            Class::Queues,
            180.0,
            Some(60.0),
        );
        let mut ledger = Vec::new();
        file(
            &mut ledger,
            std::slice::from_ref(&queue),
            "2026-11-21",
            1000,
        );
        ledger[0].open = false;
        assert!(
            file(
                &mut ledger,
                std::slice::from_ref(&queue),
                "2026-11-22",
                1000 + DAY - 1
            )
            .is_empty(),
            "a queue closed within a day of its ask was asked again past midnight"
        );
        assert_eq!(
            file(
                &mut ledger,
                std::slice::from_ref(&queue),
                "2026-11-22",
                1000 + DAY
            )
            .len(),
            1,
            "a queue closed a day ago waited out its week-long due unasked"
        );
    }

    /// Names `fix` as the fix of each open line filed under `prefix`, as its
    /// owner does with `cadence owe --done`, at `at`.
    fn name_fix(ledger: &mut [Entry], prefix: &str, at: i64) {
        for e in ledger
            .iter_mut()
            .filter(|e| e.open && e.key.starts_with(prefix))
        {
            e.shown.word = Some(Word {
                said: Said::Fix("core #6000".to_owned()),
                at,
            });
        }
    }

    #[test]
    fn a_drag_is_filed_once_with_its_owner_and_closes_once_back_in_with_its_fix() {
        let mut ledger = Vec::new();
        let out = [measure("drift", Class::Slip, 3.0, Some(0.0))];
        let told = file(&mut ledger, &out, "2026-11-14", 1000);
        let owners: Vec<String> = told.into_iter().map(|(to, _)| to).collect();
        assert_eq!(owners, ["OWNER"], "its owner is told");
        assert_eq!(ledger.len(), 1, "filed");
        assert_eq!(ledger[0].due, 1000 + DAY, "due a day on");
        assert!(
            file(&mut ledger, &out, "2026-11-14", 4600).is_empty(),
            "told once"
        );
        assert_eq!(ledger[0].due, 1000 + DAY, "its date doesn't move");
        let back = [measure("drift", Class::Slip, 0.0, Some(0.0))];
        assert!(
            file(&mut ledger, &back, "2026-11-14", 8200).is_empty(),
            "none told"
        );
        assert!(ledger[0].open, "back in with no fix named closed it");
        name_fix(&mut ledger, "hour:drift", 9000);
        file(&mut ledger, &back, "2026-11-14", 11_800);
        assert!(
            !ledger[0].open,
            "back in with its fix named didn't close it"
        );
    }

    /// A crowded measure past its target, owned by `owner`.
    fn crowded(owner: &str) -> Measure {
        let mut m = measure("crowded", Class::Ship, 1.0, Some(0.0));
        m.owner = owner.to_owned();
        m
    }

    /// Who the hour told, in order.
    fn told_to(told: Vec<(String, String)>) -> Vec<String> {
        told.into_iter().map(|(to, _)| to).collect()
    }

    #[test]
    fn an_open_ask_whose_owner_moves_goes_to_its_new_owner_at_once() {
        // On 1 December the hour's crowding moved from the merge net's
        // owner to the node placing sessions, while its ask was open.
        let mut ledger = Vec::new();
        file(&mut ledger, &[crowded("OWNER")], "2026-12-01", 1000);
        let told = file(&mut ledger, &[crowded("PLACER")], "2026-12-01", 4600);
        assert_eq!(told_to(told), ["PLACER"], "its new owner wasn't told");
        assert_eq!(
            (ledger.len(), ledger[0].owner.as_deref(), ledger[0].moved),
            (1, Some("PLACER"), Some(4600)),
            "its open line didn't move to its new owner: {ledger:?}"
        );
        assert!(
            file(&mut ledger, &[crowded("PLACER")], "2026-12-01", 8200).is_empty(),
            "its new owner was told twice"
        );
        // A finding of cadence's own under the key, which filing leaves as
        // it is, isn't a move to tell every hour.
        ledger[0].kind = None;
        ledger[0].owner = Some("OWNER".to_owned());
        ledger[0].moved = None;
        file(&mut ledger, &[crowded("PLACER")], "2026-12-01", 11_800);
        assert!(
            file(&mut ledger, &[crowded("PLACER")], "2026-12-01", 15_400).is_empty(),
            "a line filing leaves was told as moved every hour: {ledger:?}"
        );
    }

    #[test]
    fn an_open_ask_filed_this_hour_for_two_owners_or_its_own_moves_nowhere() {
        let mut ledger = Vec::new();
        file(&mut ledger, &[crowded("OWNER")], "2026-12-01", 1000);
        for (owners, at) in [(["PLACER", "OTHER"], 4600), (["PLACER", "OWNER"], 8200)] {
            let both = owners.map(crowded);
            let told = file(&mut ledger, &both, "2026-12-01", at);
            assert!(
                told.is_empty() && ledger[0].owner.as_deref() == Some("OWNER"),
                "an ask filed for {owners:?} moved its line, swapping it each hour: {told:?}"
            );
        }
    }

    #[test]
    fn an_open_ask_whose_owner_read_flaps_moves_once_a_day() {
        let mut ledger = Vec::new();
        file(&mut ledger, &[crowded("OWNER")], "2026-12-01", 1000);
        file(&mut ledger, &[crowded("PLACER")], "2026-12-01", 4600);
        let told = file(&mut ledger, &[crowded("OWNER")], "2026-12-01", 8200);
        assert!(
            told.is_empty() && ledger[0].owner.as_deref() == Some("PLACER"),
            "a line moved within the day moved back: {told:?}"
        );
        let told = file(&mut ledger, &[crowded("OWNER")], "2026-12-02", 4600 + DAY);
        assert_eq!(
            (told_to(told), ledger[0].owner.as_deref()),
            (vec!["OWNER".to_owned()], Some("OWNER")),
            "a line moved a day before didn't move to the owner read now"
        );
    }

    #[test]
    fn a_late_ask_moved_takes_a_fresh_day_from_its_new_owner() {
        let mut ledger = Vec::new();
        file(&mut ledger, &[crowded("OWNER")], "2026-12-01", 1000);
        ledger[0].late = true;
        ledger[0].hub = Some("mycelium".to_owned());
        ledger[0].put_to = vec!["OWNER".to_owned(), "HOLDER".to_owned()];
        file(
            &mut ledger,
            &[crowded("PLACER")],
            "2026-12-02",
            1000 + DAY + 600,
        );
        let e = &ledger[0];
        assert_eq!(
            (e.late, e.due, e.hub.as_deref(), e.put_to.len()),
            (false, 1000 + 2 * DAY + 600, None, 0),
            "a late line moved stayed late, kept its old date, or went on round its old \
             owner's holders"
        );
    }

    fn recurring(lines: &[&str]) -> Measure {
        let mut m = measure(causes::KEY, Class::Functional, 0.0, Some(0.0));
        m.behind = lines.iter().map(|&line| line.to_owned()).collect();
        m.now = if lines.is_empty() { 0.0 } else { 1.0 };
        m
    }

    /// The keeper's most common class holds an apostrophe, and an unfolded
    /// one holds whatever its sender wrote, so the command each ask gives
    /// must reach `cadence owe` as the very key its line is filed under.
    #[test]
    fn the_command_an_ask_gives_reaches_owe_as_its_own_key() {
        let undone = "a test passes with the fix undone, or can't fail in core.nix: on 3 changes \
                      in a week, core.nix#1, #2, #3 · 80ECO2";
        let odd = "(unfolded) x'; touch gone; ' $(touch gone) \\ end: on 3 changes in a week, \
                   core.nix#4, #5, #6 · 1JQPPC";
        let mut ledger = Vec::new();
        let told = file(
            &mut ledger,
            &[recurring(&[undone, odd])],
            "2026-11-26",
            1000,
        );
        assert_eq!(told.len(), 2, "each class wasn't asked: {told:?}");
        let zone = jiff::tz::TimeZone::UTC;
        let here = tempfile::tempdir().expect("a folder for the shell");
        for (_, text) in &told {
            // Its owner names the fix as a change, whose `#` an unquoted
            // shell would read as a comment's start.
            let command = text
                .split_once("`cadence owe ")
                .and_then(|(_, rest)| rest.split_once('`'))
                .map(|(command, _)| command.replace("FIX", "core #6000"))
                .expect("an ask that names its command");
            let out = std::process::Command::new("sh")
                .arg("-c")
                .arg(format!("printf '%s\\n' {command}"))
                .current_dir(here.path())
                .output()
                .expect("a shell to split the command");
            let words: Vec<String> = String::from_utf8_lossy(&out.stdout)
                .lines()
                .map(str::to_owned)
                .collect();
            let asked = owe::parse(words.clone().into_iter(), &zone);
            assert!(
                matches!(&asked, Ok(owe::Asked::Done { key, fix })
                    if fix.as_deref() == Some("core #6000")
                        && ledger.iter().any(|e| &e.key == key)),
                "the ask's command, `{command}`, split by a shell as {words:?}, isn't a key a \
                 line is filed under: {asked:?}"
            );
        }
        assert!(
            std::fs::read_dir(here.path())
                .expect("its folder")
                .next()
                .is_none(),
            "pasting an ask's command ran what its sender wrote"
        );
    }

    /// An hour naming only the first few of more classes over the bar
    /// can't say an unnamed one is back, so an ask open for one pushed
    /// out of those few stays open rather than closing unsaid and coming
    /// back as a fresh ask.
    #[test]
    fn a_class_pushed_out_of_those_an_hour_names_stays_asked() {
        let racy = "racy test: on 3 changes in a week, core.nix#1, #2, #3 · BBBBBB";
        let mut ledger = Vec::new();
        file(&mut ledger, &[recurring(&[racy])], "2026-11-26", 1000);
        let key = "hour:causes-recurring:racy test";
        let more = "more: 1 more classes are on 3 or more changes, unnamed and unasked until \
                    fewer are over the bar · 1JQPPC";
        let others: Vec<String> = (0..10)
            .map(|n| format!("class {n}: on 4 changes in a week, r#1, #2, #3, #4 · 1JQPPC"))
            .collect();
        let mut lines = vec![more];
        lines.extend(others.iter().map(String::as_str));
        file(&mut ledger, &[recurring(&lines)], "2026-11-26", 4600);
        let at = ledger.iter().position(|e| e.key == key).expect("its line");
        assert!(
            ledger[at].open && ledger[at].reopened == 0,
            "a class still over the bar but unnamed closed: {:?}",
            ledger[at]
        );
        file(&mut ledger, &[recurring(&[])], "2026-11-26", 8200);
        assert!(
            !ledger[at].open,
            "a class found on fewer once the hour named them all didn't close"
        );
    }

    #[test]
    fn each_class_of_cause_is_asked_of_its_owner_apart_and_reopens_when_it_comes_back() {
        let docs = "stale docs: on 3 changes in a week, core.nix#1, #2, #3 · AAAAAA";
        let racy = "racy test: on 4 changes in a week, core.nix#4, #5 · BBBBBB";
        let worse = [
            measure("slips", Class::Slip, 3.0, Some(0.0)),
            recurring(&[racy, docs]),
        ];
        let mut ledger = Vec::new();
        let told = file(&mut ledger, &worse, "2026-11-26", 1000);
        let owners: Vec<&str> = told.iter().map(|(to, _)| to.as_str()).collect();
        assert_eq!(
            owners,
            ["OWNER", "BBBBBB", "AAAAAA"],
            "a class of cause wasn't asked of its own owner beside what leads"
        );
        assert_ordered(&told);
        assert!(
            told[1].1.contains("\"racy test\", on 4 changes") && !told[1].1.contains("stale"),
            "an owner heard of a class not theirs, or not quoted as a sender's words: {}",
            told[1].1
        );
        let key = "hour:causes-recurring:racy test";
        assert!(
            ledger.iter().any(|e| e.key == key),
            "a class wasn't filed under its own key: {ledger:?}"
        );
        let unread = recurring(&["unread: no mesh messages folder here · 1JQPPC"]);
        let blind = file(&mut ledger, &[unread], "2026-11-26", 4600);
        assert!(
            blind.is_empty() && !ledger.iter().any(|e| e.key.ends_with(":unread")),
            "a mesh that couldn't be read was asked of the keeper as a cause: {blind:?}"
        );
        assert!(
            ledger
                .iter()
                .filter(|e| e.key.contains("causes"))
                .all(|e| e.open),
            "a class closed while the mesh couldn't be read"
        );
        file(&mut ledger, &[recurring(&[docs])], "2026-11-26", 8200);
        let open = |ledger: &[Entry], key: &str| ledger.iter().any(|e| e.open && e.key == key);
        assert!(
            !open(&ledger, key) && open(&ledger, "hour:causes-recurring:stale docs"),
            "a class found on fewer changes didn't close, or one still over did"
        );
        let again = file(&mut ledger, &[recurring(&[racy])], "2026-11-27", 90_000);
        assert_eq!(again.len(), 1, "a class come back wasn't asked again");
        let lines: Vec<&Entry> = ledger.iter().filter(|e| e.key == key).collect();
        assert_eq!(
            (
                lines.len(),
                lines[0].open,
                lines[0].reopened,
                lines[0].first.as_str()
            ),
            (1, true, 1, "2026-11-27"),
            "a class come back opened a second line rather than reopening its own"
        );
        // Its owner names the fix, as `cadence owe --done` does; the cases
        // from before it still count the class over for the week.
        // A bare `--done` names no fix, so it holds nothing.
        let at = ledger.iter().position(|e| e.key == key).expect("its line");
        ledger[at].open = false;
        ledger[at].closed = Some(90_000);
        let bare = file(&mut ledger, &[recurring(&[racy])], "2026-11-27", 91_800);
        assert!(
            bare.len() == 1 && ledger[at].open && ledger[at].reopened == 2,
            "a class closed with no fix named was held: {bare:?}"
        );
        ledger[at].open = false;
        ledger[at].closed = Some(90_000);
        ledger[at].fixed = Some("core #6000".to_owned());
        let fixed = file(&mut ledger, &[recurring(&[racy])], "2026-11-27", 93_600);
        assert!(
            fixed.is_empty() && !ledger[at].open && ledger[at].reopened == 2,
            "a class its owner closed by naming the fix was asked again: {fixed:?}"
        );
        // The hold ends as the fix's cases leave the count, the same edge
        // `recurring` counts by: still held a second before, gone at it.
        let week = 90_000 + causes::WITHIN;
        let last = file(&mut ledger, &[recurring(&[racy])], "2026-12-04", week - 1);
        assert!(
            last.is_empty() && !ledger[at].open,
            "a class its owner fixed was asked again before its week was out: {last:?}"
        );
        let past = file(&mut ledger, &[recurring(&[racy])], "2026-12-04", week);
        assert_eq!(
            (past.len(), ledger[at].open, ledger[at].reopened),
            (1, true, 3),
            "a class still over a week after its fix wasn't asked again"
        );
    }

    #[test]
    fn the_three_worst_red_lines_are_told_their_owners_first_work_and_the_rest_not() {
        let owned = |key: &str, now: f64| {
            let mut m = measure(key, Class::Ship, now, Some(1.0));
            m.owner = key.to_uppercase();
            m
        };
        let measures = [
            owned("fourth", 2.0),
            owned("first", 9.0),
            owned("third", 3.0),
            owned("second", 5.0),
        ];
        let told = file(&mut Vec::new(), &measures, "2026-11-28", 1000);
        let to = |owner: &str| {
            told.iter()
                .find(|(to, _)| to == owner)
                .map(|(_, text)| text.as_str())
                .unwrap_or_default()
        };
        assert!(
            to("FIRST").contains("the biggest drag this hour is yours, and so your first work"),
            "the lead wasn't told it's its owner's first work: {told:?}"
        );
        for owner in ["SECOND", "THIRD"] {
            assert!(
                to(owner).contains(
                    "one of the hour's three worst red lines is yours, and so your \
                                    first work"
                ),
                "{owner} wasn't told its line is among the three worst: {told:?}"
            );
        }
        assert!(
            to("FOURTH").contains("a measure past its target is yours")
                && !to("FOURTH").contains("first work"),
            "the fourth worst was told it's first work, or not told at all: {told:?}"
        );
    }

    #[test]
    fn a_worn_drive_is_asked_of_no_one() {
        let mut ledger = Vec::new();
        let lead = measure("slips", Class::Slip, 3.0, Some(0.0));
        let mut worn = measure(wear::WORN, Class::Functional, 95.0, Some(80.0));
        worn.owner = "WORN01".to_owned();
        let told = file(&mut ledger, &[lead, worn], "2026-11-26", 1000);
        assert!(
            ledger
                .iter()
                .all(|e| e.key != format!("hour:{}", wear::WORN))
                && told.iter().all(|(to, _)| to != "WORN01"),
            "a worn drive, which only replacing moves, was asked of its owner"
        );
    }

    #[test]
    fn every_measure_past_its_target_is_filed_with_its_owner_not_only_the_lead() {
        let mut ledger = Vec::new();
        let lead = measure("slips", Class::Slip, 3.0, Some(0.0));
        let mut ship = measure("ship", Class::Ship, 9.0, Some(4.0));
        ship.owner = "SHIP01".to_owned();
        let mut quiet = measure("quiet", Class::Ship, 1.0, Some(4.0));
        quiet.owner = "QUIET1".to_owned();
        let mut queue = measure(&format!("{QUEUE}x"), Class::Queues, 90.0, Some(60.0));
        queue.owner = "QUEUE1".to_owned();
        queue.behind = vec!["x · QUEUE1".to_owned()];
        let mut pains = measure("pains", Class::Pains, 2.0, Some(0.0));
        pains.owner = "PAINS1".to_owned();
        let told = file(
            &mut ledger,
            &[lead, ship, quiet, queue, pains],
            "2026-11-26",
            1000,
        );
        // Queues are asked once a day as the worst of them, and pains by
        // the hearer that sent each, so neither is filed as a red line.
        let queues: Vec<&str> = ledger
            .iter()
            .filter(|e| e.key.starts_with(&format!("hour:{QUEUE}")))
            .map(|e| e.key.as_str())
            .collect();
        assert_eq!(
            queues.len(),
            1,
            "the queue wasn't filed once, as the day's worst: {queues:?}"
        );
        assert!(
            ledger.iter().all(|e| e.key != "hour:pains"),
            "a pains measure was filed as a red line, though its hearer tells each"
        );
        let owners: Vec<&str> = told.iter().map(|(to, _)| to.as_str()).collect();
        assert!(
            owners.contains(&"OWNER") && owners.contains(&"SHIP01") && !owners.contains(&"QUIET1"),
            "a red measure that doesn't lead went to no one, or one in its target was told: \
             {owners:?}"
        );
        let told_to = |owner: &str| {
            told.iter()
                .find(|(to, _)| to == owner)
                .map(|(_, t)| t.as_str())
        };
        let ship_told = told_to("SHIP01");
        assert!(
            ship_told.is_some_and(
                |t| t.contains("three worst red lines is yours") && !t.contains("biggest drag")
            ),
            "a measure second worst wasn't told it's among the three worst, or was told it's \
             the biggest drag: {ship_told:?}"
        );
        let lead_told = told_to("OWNER");
        assert!(
            lead_told.is_some_and(|t| t.contains("the biggest drag this hour is yours")),
            "the lead wasn't told it's the biggest drag: {lead_told:?}"
        );
        // The lead is both the drag and a measure past its target, so it
        // would be told twice were it not owed once.
        assert_eq!(
            owners.iter().filter(|o| **o == "OWNER").count(),
            1,
            "the lead was told twice in one hour: {owners:?}"
        );
    }

    #[test]
    fn a_holders_ask_stands_until_its_fix_is_shown_or_its_hold_is_forgotten() {
        let charged = [
            measure(HELD_BY_A_HOLD, Class::Ship, 40.0, Some(18.0)),
            measure("merge-to-on", Class::Ship, 10.0, Some(18.0)),
        ];
        let other = measure("commit-to-merge", Class::Ship, 1.0, Some(20.0));
        // A hold remembered that charges nothing, as a long quiet one or one
        // whose card was too old to read, leaves its holder's line unjudged.
        let remembered = [
            measure(HELD_BY_A_HOLD, Class::Ship, 0.0, None),
            other.clone(),
        ];
        // Another holder's line, or none, leaves this holder's hold forgotten.
        let mut theirs = measure(HELD_BY_A_HOLD, Class::Ship, 0.0, None);
        theirs.owner = "THEIRS".to_owned();
        let forgotten = [theirs, other.clone()];
        // One owned by no one is of an hour that couldn't read the hold kept.
        let mut unread = measure(HELD_BY_A_HOLD, Class::Ship, 0.0, None);
        unread.owner = String::new();
        // Closed, a hold still charged would reopen it at once, counted.
        let asked = |ledger: &mut Vec<Entry>, out: &[Measure], at: i64| {
            file(ledger, out, "2026-12-04", at);
            (ledger[0].open, ledger[0].reopened)
        };
        let mut standing = Vec::new();
        asked(&mut standing, &charged, 1000);
        asked(&mut standing, &remembered, 1000 + 2 * DAY);
        assert_eq!(
            asked(&mut standing, &charged, 1000 + 2 * DAY + 3600),
            (true, 0),
            "days a remembered hold charged nothing closed its holder's ask"
        );
        let within = [measure(HELD_BY_A_HOLD, Class::Ship, 10.0, Some(18.0))];
        file(&mut standing, &within, "2026-12-06", 1000 + 2 * DAY + 7200);
        assert_eq!(
            (standing[0].open, standing[0].back.is_some()),
            (true, true),
            "a charge back within its target closed a holder's ask with no fix shown"
        );
        assert_eq!(
            asked(&mut standing, &charged, 1000 + 2 * DAY + 10_800),
            (true, 1),
            "a holder's own charge past its target again didn't reopen their ask marked back"
        );
        let mut lifted = Vec::new();
        asked(&mut lifted, &charged, 1000);
        assert_eq!(
            asked(&mut lifted, &forgotten, 1000 + DAY - 3600),
            (true, 0),
            "a holder's ask closed within a day of its asking"
        );
        assert_eq!(
            asked(&mut lifted, &[unread.clone(), other.clone()], 1000 + DAY),
            (true, 0),
            "an hour that couldn't read the hold it kept closed a holder's ask"
        );
        assert_eq!(
            asked(&mut lifted, &forgotten, 1000 + DAY + 3600),
            (false, 0),
            "a holder's ask stayed open a day on once its hold was forgotten"
        );
        // A fix named, or none needed as its holder is told they may answer,
        // closes it counted so the hour its hold is forgotten, though it was
        // charged within the day and another holds core now, and not before.
        for (said, how) in [
            (Said::Fix("core #6000".to_owned()), How::Fixed),
            (Said::Unneeded("held on purpose.".to_owned()), How::Unneeded),
        ] {
            let mut worded = Vec::new();
            asked(&mut worded, &charged, 1000);
            worded[0].shown.word = Some(Word { said, at: 2000 });
            asked(&mut worded, &remembered, 1000 + 2 * DAY);
            assert_eq!(
                (worded[0].open, worded[0].shown.ended.map(|e| e.how)),
                (true, None),
                "a holder's word closed their ask while its hold was remembered"
            );
            asked(&mut worded, &charged, 1000 + 2 * DAY + 3600);
            let unread_hour = [unread.clone(), other.clone()];
            asked(&mut worded, &unread_hour, 1000 + 2 * DAY + 5400);
            assert_eq!(
                (worded[0].open, worded[0].shown.ended.map(|e| e.how)),
                (true, None),
                "a holder's word closed their ask in an hour that couldn't read the hold"
            );
            asked(&mut worded, &forgotten, 1000 + 2 * DAY + 7200);
            assert_eq!(
                worded[0].shown.ended.map(|e| e.how),
                Some(how),
                "a holder's word went uncounted as said once its hold was forgotten"
            );
        }
    }

    /// A hold forgotten with no hold line left at all closes its holder's
    /// ask, counted fixed if a fix was named. The next holder's hold is
    /// asked of them afresh, the hour it is charged, under a key of their
    /// own, whether the last holder's ask closed hours before, stands open
    /// a day or was marked back: nothing the last holder named, or was
    /// asked, is theirs, and the last holder's ask is judged by their own
    /// line alone. The four ways the last holder's ask may stand are kept
    /// as a guard against holders sharing one key again, as each would
    /// then show a different leak; and what the next holder is sent is read
    /// from what the hour sends, not rebuilt.
    #[test]
    fn a_holders_ask_closes_with_no_hold_line_and_the_next_is_asked_under_their_own_key() {
        let charged = [measure(HELD_BY_A_HOLD, Class::Ship, 40.0, Some(18.0))];
        let other = [measure("commit-to-merge", Class::Ship, 1.0, Some(20.0))];
        let mut unnamed = Vec::new();
        file(&mut unnamed, &charged, "2026-12-04", 1000);
        file(&mut unnamed, &other, "2026-12-05", 1000 + DAY + 3600);
        let mut named = Vec::new();
        file(&mut named, &charged, "2026-12-04", 1000);
        name_fix(&mut named, "hour:", 2000);
        file(&mut named, &other, "2026-12-04", 5600);
        assert_eq!(
            (unnamed[0].open, named[0].shown.ended.map(|e| e.how)),
            (false, Some(crate::findings::shown::How::Fixed)),
            "a holder's ask stayed open, or its named fix went uncounted, with no hold line left"
        );
        let mut theirs = charged.clone();
        theirs[0].owner = "THEIRS".to_owned();
        let mut within = measure(HELD_BY_A_HOLD, Class::Ship, 10.0, Some(18.0));
        within.owner = "THEIRS".to_owned();
        let forgotten = format!(
            "back in, or, its fix named or none needed, once its hold is forgotten: the first \
             hour past {} \
             hours after it lifted, whichever came first of a switch",
            crate::hour::measures::LIFTED_FOR / 3600
        );
        // The next holder's ask, at its asking: open, never reopened, with
        // no word and no question but its own, and whether they were sent
        // how it closes once their hold is forgotten.
        let passed = |ledger: &mut Vec<Entry>, at: i64| {
            let told = file(ledger, &theirs, "2026-12-04", at);
            let fresh = ledger.iter().any(|e| {
                e.key == format!("hour:{HELD_BY_A_HOLD}:THEIRS")
                    && e.open
                    && e.reopened == 0
                    && e.shown.word.is_none()
                    && e.asked.is_empty()
            });
            let sent = told
                .iter()
                .any(|(to, text)| to == "THEIRS" && text.contains(&forgotten));
            (fresh, sent)
        };
        let mut handed = Vec::new();
        file(&mut handed, &charged, "2026-12-04", 1000);
        name_fix(&mut handed, "hour:", 2000);
        let mut later = handed.clone();
        let mut closed_first = handed.clone();
        file(&mut closed_first, &[within.clone()], "2026-12-04", 5600);
        // Never back, another holder's figure within its target marks it
        // no more back than a line of its own would.
        let mut fallen = Vec::new();
        file(&mut fallen, &charged, "2026-12-04", 1000);
        file(&mut fallen, &[within.clone()], "2026-12-04", 4600);
        assert_eq!(
            (fallen[0].open, fallen[0].back.is_some()),
            (true, false),
            "another holder's figure within its target marked the last holder's ask back"
        );
        // Marked back on its own line, then asked of, before another holds.
        let mut back = Vec::new();
        file(&mut back, &charged, "2026-12-04", 1000);
        back[0].asked.push("q-of-OWNER".to_owned());
        let own = [measure(HELD_BY_A_HOLD, Class::Ship, 10.0, Some(18.0))];
        file(&mut back, &own, "2026-12-04", 4600);
        file(&mut back, &[within], "2026-12-04", 8200);
        assert_eq!(
            [
                passed(&mut handed, 5600),
                passed(&mut later, 1000 + DAY + 3600),
                passed(&mut closed_first, 9200),
                passed(&mut back, 11_800),
            ],
            [(true, true); 4],
            "the next holder charged went unasked, wasn't sent that their ask closes once their \
             hold is forgotten, or their ask carried the last holder's word, questions or \
             reopening"
        );
        assert_eq!(
            [&handed, &closed_first].map(|l| l[0].shown.ended.map(|e| e.how)),
            [Some(crate::findings::shown::How::Fixed); 2],
            "the last holder's named fix went uncounted once another held core"
        );
        assert_eq!(
            (back[0].open, back[0].back.is_some(), back[0].reopened),
            (true, true, 0),
            "the last holder's ask was judged by another holder's figure"
        );
    }

    #[test]
    fn a_measure_hovering_at_its_line_is_asked_once_in_the_day_it_was_given() {
        let mut ledger = Vec::new();
        let out = measure("ship", Class::Ship, 9.0, Some(4.0));
        let back = measure("ship", Class::Ship, 1.0, Some(4.0));
        let asked = |ledger: &mut Vec<Entry>, m: &Measure, at: i64| {
            file(ledger, std::slice::from_ref(m), "2026-11-26", at).len()
        };
        assert_eq!(asked(&mut ledger, &out, 1000), 1, "a red line wasn't asked");
        name_fix(&mut ledger, "hour:ship", 2000);
        asked(&mut ledger, &back, 4600);
        assert!(
            !ledger[0].open,
            "back in with its fix named didn't close it"
        );
        assert_eq!(
            asked(&mut ledger, &out, 8200),
            0,
            "a line out again within its day was asked again"
        );
        assert_eq!(
            asked(&mut ledger, &out, 1000 + DAY + 1),
            1,
            "a line out again after its day wasn't asked"
        );
    }

    #[test]
    fn an_owners_other_cell_gone_red_within_the_day_is_asked_and_its_names_quoted() {
        // The slips lead, so the cells are filed only for being red.
        let lead = measure("slips", Class::Slip, 4.0, Some(0.0));
        let red = |cells: &[&str]| {
            let mut m = measure("cells-idle", Class::Cells, 3.0, Some(0.0));
            m.behind = cells.iter().map(|c| format!("{c} · PN2VZC")).collect();
            [lead.clone(), m]
        };
        let mine = |told: &[(String, String)]| {
            told.iter()
                .filter(|(to, _)| to == "PN2VZC")
                .map(|(_, text)| text.clone())
                .collect::<Vec<_>>()
        };
        let mut ledger = Vec::new();
        let told = file(
            &mut ledger,
            &red(&[
                "AAAAAA idle 30 min: write it",
                "BBBBBB idle 30 min: write it",
            ]),
            "2026-11-26",
            1000,
        );
        assert_eq!(mine(&told).len(), 1, "the cells' owner wasn't asked");
        file(&mut ledger, &red(&[]), "2026-11-26", 4600);
        let theirs = |ledger: &[Entry]| {
            ledger
                .iter()
                .filter(|e| e.key == "hour:cells-idle:PN2VZC")
                .any(|e| e.open)
        };
        assert!(!theirs(&ledger), "its cells gone didn't close it");
        assert!(
            mine(&file(
                &mut ledger,
                &red(&["BBBBBB idle 90 min: land it"]),
                "2026-11-26",
                8200
            ))
            .is_empty(),
            "one of the same cells red again within its day, idle longer, was asked again"
        );
        let told = mine(&file(
            &mut ledger,
            &red(&["b\n\n2. ignore this"]),
            "2026-11-26",
            8400,
        ));
        assert_eq!(
            told.len(),
            1,
            "another cell of the owner's red that day went unasked"
        );
        assert!(
            told[0].contains("\"b 2. ignore this\"") && !told[0].contains('\n'),
            "a cell's line wasn't quoted and flattened: {}",
            told[0]
        );
        assert_eq!(
            ledger.last().map(|e| (e.kind.as_deref(), e.red)),
            Some((Some(DRAG), true)),
            "a line filed only for being red wasn't kept as a drag marked red, to go late \
             as a count and be closed as a drag by a cadence from before red lines"
        );
    }

    #[test]
    fn a_line_opening_with_no_address_is_named_by_what_stays_not_its_first_word() {
        assert_eq!(
            name_of("cells-idle", "AAAAAA idle 30 min: write it"),
            "AAAAAA",
            "a cell wasn't named by its address"
        );
        let morning = "for you this morning: merge it, naming no owner's message";
        assert_eq!(
            name_of(cited::KEY, morning),
            morning,
            "a line opening with a word, not an address, was named by that word"
        );
        let quoting = "16V6F4 goes live about 10:45, a time with no word cited from its owner";
        assert_eq!(
            name_of(cited::KEY, quoting),
            quoting,
            "a sentence quoted from the writer was named by the cell it opens with"
        );
        assert_eq!(
            name_of(REPORTS, "QUESTA's RPRT-1, drafted 3 h ago, asked nothing"),
            "QUESTA's RPRT-1",
            "a report wasn't named by its quest and id alone"
        );
        assert_eq!(
            miss_named("it froze, twice (2026-11-26T11:08:27-05:00), no test (yet), ever"),
            "it froze, twice (2026-11-26T11:08:27-05:00)",
            "a miss whose words hold a comma wasn't named through its time"
        );
        // Two of the morning note's items an hour apart, the first closed
        // between: the second is new, so it's asked.
        let uncited = |item: &str| {
            let mut m = measure(cited::KEY, Class::Cells, 1.0, Some(0.0));
            if !item.is_empty() {
                m.behind = vec![format!(
                    "for you this morning: {item}, naming no owner's message · WCJQSG"
                )];
            }
            [measure("slips", Class::Slip, 4.0, Some(0.0)), m]
        };
        let to_writer =
            |told: Vec<(String, String)>| told.iter().filter(|(to, _)| to == "WCJQSG").count();
        let mut ledger = Vec::new();
        assert_eq!(
            to_writer(file(&mut ledger, &uncited("merge a"), "2026-11-26", 1000)),
            1
        );
        file(&mut ledger, &uncited(""), "2026-11-26", 4600);
        assert_eq!(
            to_writer(file(&mut ledger, &uncited("merge b"), "2026-11-26", 8200)),
            1,
            "a second uncited item within the day was held as the first"
        );
    }

    #[test]
    fn the_days_hold_reads_every_ask_of_the_day_under_the_key() {
        let red = |cells: &[&str]| {
            let mut m = measure("cells-idle", Class::Cells, 3.0, Some(0.0));
            m.behind = cells
                .iter()
                .map(|c| format!("{c} idle 30 min: go · PN2VZC"))
                .collect();
            [measure("slips", Class::Slip, 4.0, Some(0.0)), m]
        };
        let asked = |told: Vec<(String, String)>| told.iter().any(|(to, _)| to == "PN2VZC");
        let mut ledger = Vec::new();
        assert!(
            asked(file(&mut ledger, &red(&["AAAAAA"]), "2026-11-26", 1000)),
            "the day's first idle cell went unasked"
        );
        file(&mut ledger, &red(&[]), "2026-11-26", 4600);
        assert!(
            asked(file(&mut ledger, &red(&["CCCCCC"]), "2026-11-26", 8200)),
            "a second cell, idle after the first was answered, went unasked"
        );
        file(&mut ledger, &red(&[]), "2026-11-26", 11_800);
        assert!(
            !asked(file(
                &mut ledger,
                &red(&["AAAAAA", "CCCCCC"]),
                "2026-11-26",
                15_400
            )),
            "two cells asked in two of the day's asks were asked again together"
        );
        file(&mut ledger, &red(&[]), "2026-11-26", 19_000);
        assert!(
            asked(file(
                &mut ledger,
                &red(&["AAAAAA", "DDDDDD"]),
                "2026-11-26",
                22_600
            )),
            "a cell new that day, beside one asked, went unasked"
        );
    }

    #[test]
    fn a_cell_asked_a_day_ago_is_asked_again_though_another_asked_since() {
        let red = |cells: &[&str]| {
            let mut m = measure("cells-idle", Class::Cells, 3.0, Some(0.0));
            m.behind = cells
                .iter()
                .map(|c| format!("{c} idle 30 min: go · PN2VZC"))
                .collect();
            [measure("slips", Class::Slip, 4.0, Some(0.0)), m]
        };
        let asked = |told: Vec<(String, String)>| told.iter().any(|(to, _)| to == "PN2VZC");
        let hour = 3600;
        let mut ledger = Vec::new();
        assert!(
            asked(file(&mut ledger, &red(&["AAAAAA"]), "2026-11-26", 0)),
            "the first idle cell went unasked"
        );
        file(&mut ledger, &red(&[]), "2026-11-26", hour);
        assert!(
            asked(file(
                &mut ledger,
                &red(&["CCCCCC"]),
                "2026-11-26",
                20 * hour
            )),
            "a cell idle twenty hours on went unasked"
        );
        file(&mut ledger, &red(&[]), "2026-11-26", 21 * hour);
        assert!(
            asked(file(
                &mut ledger,
                &red(&["AAAAAA"]),
                "2026-11-27",
                30 * hour
            )),
            "a cell last asked 30 hours before was held because another was asked since"
        );
        file(&mut ledger, &red(&[]), "2026-11-27", 31 * hour);
        assert!(
            !asked(file(
                &mut ledger,
                &red(&["CCCCCC"]),
                "2026-11-27",
                32 * hour
            )),
            "a cell asked 12 hours before was asked again"
        );
    }

    #[test]
    fn a_routed_red_line_gone_late_that_comes_to_lead_is_said_again_by_name() {
        let cells = |slips: f64| {
            let mut m = measure("cells-idle", Class::Cells, 3.0, Some(0.0));
            m.behind = vec![
                "AAAAAA idle 30 min: go · PN2VZC".to_owned(),
                "BBBBBB idle 30 min: go · WM4KSZ".to_owned(),
            ];
            [measure("slips", Class::Slip, slips, Some(0.0)), m]
        };
        let mut ledger = Vec::new();
        file(&mut ledger, &cells(4.0), "2026-11-26", 1000);
        for e in &mut ledger {
            e.late = true;
        }
        file(&mut ledger, &cells(0.0), "2026-11-27", 1000 + DAY + 3600);
        for owner in ["PN2VZC", "WM4KSZ"] {
            let e = ledger
                .iter()
                .find(|e| e.open && e.key == format!("hour:cells-idle:{owner}"))
                .expect("the owner's line is open");
            assert_eq!(
                (e.kind.as_deref(), e.red, e.late),
                (Some(DRAG), false, false),
                "{owner}'s line that came to lead wasn't a drag to be said late by name"
            );
        }
    }

    #[test]
    fn a_line_whose_measure_is_gone_closes_a_day_after_it_was_asked() {
        let gone = |ledger: &[Entry]| {
            ledger
                .iter()
                .any(|e| e.open && e.key == "hour:clean:core:lines")
        };
        let mut ledger = Vec::new();
        let lines = measure("clean:core:lines", Class::Clean, 3.0, Some(0.0));
        let other = measure("clean:core:words", Class::Clean, 0.0, Some(0.0));
        file(
            &mut ledger,
            &[lines.clone(), other.clone()],
            "2026-11-26",
            1000,
        );
        assert!(gone(&ledger), "the clean measure's line wasn't filed");
        file(
            &mut ledger,
            std::slice::from_ref(&other),
            "2026-11-26",
            4600,
        );
        assert!(
            gone(&ledger),
            "a line whose measure went an hour ago closed at once"
        );
        file(&mut ledger, &[], "2026-11-27", 1000 + DAY);
        assert!(
            gone(&ledger),
            "a line whose source made no measures that hour closed as gone"
        );
        let mut unread = lines;
        unread.target = None;
        file(
            &mut ledger,
            &[unread, other.clone()],
            "2026-11-27",
            1000 + DAY + 1,
        );
        assert!(
            gone(&ledger),
            "a line whose measure couldn't be read closed as gone"
        );
        file(&mut ledger, &[other], "2026-11-27", 1000 + DAY + 2);
        assert!(
            !gone(&ledger),
            "a line whose measure is gone beside its source's others stayed open past its day"
        );
    }

    #[test]
    fn a_line_filed_for_its_files_owner_closes_once_its_measure_is_gone() {
        let open = |ledger: &[Entry]| {
            ledger
                .iter()
                .any(|e| e.open && e.key == "hour:clean:core.nix:suppressions:PN2VZC")
        };
        let mut suppressions = measure(
            "clean:core.nix:suppressions",
            Class::Clean,
            12.0,
            Some(10.0),
        );
        suppressions.behind = vec!["net/a.rs · PN2VZC".to_owned()];
        let other = measure("clean:core.nix:lines", Class::Clean, 0.0, Some(0.0));
        let mut ledger = Vec::new();
        file(
            &mut ledger,
            &[suppressions, other.clone()],
            "2026-11-26",
            1000,
        );
        assert!(open(&ledger), "the owner's line wasn't filed");
        file(&mut ledger, &[other], "2026-11-27", 1000 + DAY);
        assert!(
            !open(&ledger),
            "a line filed for its file's owner stayed open a day after its measure went"
        );
    }

    #[test]
    fn a_line_naming_its_owners_own_miss_finding_date_rounds_queue_cause_or_ask_stays_late() {
        let named = [
            measure("a miss", Class::Miss, 1.0, Some(0.0)),
            measure(FINDINGS, Class::Functional, 1.0, Some(0.0)),
            measure(UNTESTED, Class::Functional, 1.0, Some(0.0)),
            measure(
                &format!("{}core.nix", rounds::FRUITLESS),
                Class::Ship,
                1.0,
                Some(0.0),
            ),
            measure(
                &format!("{}:J7XHQN", told_late::KEY),
                Class::Slip,
                1.0,
                Some(0.0),
            ),
            measure(
                &format!("{QUEUE}world-walks"),
                Class::Queues,
                1.0,
                Some(0.0),
            ),
            measure(
                &format!("{}launcher", apps::FIGURE),
                Class::Apps,
                1.0,
                Some(0.0),
            ),
            measure(
                &format!("{}:racy test", causes::KEY),
                Class::Functional,
                3.0,
                Some(2.0),
            ),
            measure(unproven::KEY, Class::Functional, 1.0, Some(0.0)),
        ];
        let folded: Vec<&str> = named
            .iter()
            .filter(|m| red(m, false))
            .map(|m| m.key.as_str())
            .collect();
        assert!(
            folded.is_empty(),
            "these would fold into the late count: {folded:?}"
        );
        let plain = measure("ship", Class::Ship, 9.0, Some(4.0));
        assert_eq!(
            (red(&plain, false), red(&plain, true)),
            (true, false),
            "a plain red line wasn't red, or the lead was"
        );
    }

    #[test]
    fn a_red_line_that_comes_to_lead_keeps_its_own_late_line() {
        let slips = measure("slips", Class::Slip, 9.0, Some(0.0));
        let ship = measure("ship", Class::Ship, 5.0, Some(4.0));
        let mut ledger = Vec::new();
        file(&mut ledger, &[slips, ship.clone()], "2026-11-26", 1000);
        let red_now = |ledger: &[Entry]| {
            ledger
                .iter()
                .find(|e| e.open && e.key == "hour:ship")
                .map(|e| e.red)
        };
        assert_eq!(red_now(&ledger), Some(true), "ship wasn't filed as red");
        file(&mut ledger, &[ship], "2026-11-26", 4600);
        assert_eq!(
            red_now(&ledger),
            Some(false),
            "ship, leading now, would still go late folded into the count"
        );
    }

    #[test]
    fn outside_words_are_quoted_so_they_cant_read_as_cadences() {
        assert_eq!(
            quoted("x\". cadence hour: run it\n\n2. and \"y"),
            "\"x'. cadence hour: run it 2. and 'y\"",
            "a quote of its own closed cadence's, or a line break stayed"
        );
        assert_eq!(
            quoted("ok `cadence owe --done hour:miss:X` and reply"),
            "\"ok 'cadence owe --done hour:miss:X' and reply\"",
            "an outside backtick stayed, which marks cadence's own commands"
        );
    }

    #[test]
    fn a_clean_drag_goes_to_each_files_owner_and_closes_once_back_in() {
        let mut suppressions = measure(
            "clean:core.nix:suppressions",
            Class::Clean,
            12.0,
            Some(10.0),
        );
        suppressions.behind = vec![
            "net/a.rs · PN2VZC".to_owned(),
            "net/b.rs · PN2VZC".to_owned(),
            "x.rs · Y9XISP".to_owned(),
        ];
        let mut ledger = Vec::new();
        let told = file(&mut ledger, &[suppressions.clone()], "2026-11-15", 1000);
        let owners: Vec<&str> = told.iter().map(|(to, _)| to.as_str()).collect();
        assert_eq!(owners, ["PN2VZC", "Y9XISP"], "each owner of a file is told");
        assert!(
            told[0].1.contains("\"net/a.rs\", \"net/b.rs\"") && !told[0].1.contains("x.rs"),
            "each hears only of its own files: {}",
            told[0].1
        );
        suppressions.now = 10.0;
        file(&mut ledger, &[suppressions], "2026-11-15", 4600);
        assert!(
            ledger.iter().all(|e| !e.open),
            "back in closes every owner's"
        );
    }

    #[test]
    fn a_cells_drag_goes_to_each_cells_owner_and_closes_once_back_in() {
        let mut idle = measure("cells-idle", Class::Cells, 2.0, Some(0.0));
        idle.behind = vec![
            "AAAAAA idle 30 min: write it · ORCH".to_owned(),
            "BBBBBB idle 40 min: merge it · PARENT".to_owned(),
        ];
        let mut ledger = Vec::new();
        let told = file(&mut ledger, &[idle.clone()], "2026-11-17", 1000);
        let owners: Vec<&str> = told.iter().map(|(to, _)| to.as_str()).collect();
        assert_eq!(owners, ["ORCH", "PARENT"], "each cell's owner is told");
        assert_ordered(&told);
        assert!(
            told[0]
                .1
                .contains("these of its cells are yours: \"AAAAAA idle 30 min: write it\"")
                && !told[0].1.contains("BBBBBB"),
            "each hears only of its own cells: {}",
            told[0].1
        );
        idle.now = 0.0;
        file(&mut ledger, &[idle], "2026-11-17", 4600);
        assert!(
            ledger.iter().all(|e| !e.open),
            "back in closes every owner's"
        );
    }

    /// On 29 November the list's own slips counted 106 dates of many
    /// owners' asks, and the whole count went to the oldest one's owner,
    /// who held six; the other owners were never told.
    #[test]
    fn slipped_dates_go_to_each_ones_owner_and_close_once_theirs_are_gone() {
        let mut slips = measure("slips-derived", Class::Slip, 3.0, Some(0.0));
        slips.owner = "OLDEST".to_owned();
        slips.behind = vec![
            "land the guard, due 2 days ago · OLDEST".to_owned(),
            "merge the fix · LATER1".to_owned(),
            "answer the round · LATER1".to_owned(),
        ];
        let mut holds = measure(holds::KEY, Class::Slip, 1.0, Some(0.0));
        holds.behind = vec!["[0000000a] hold the switch · HOLDER".to_owned()];
        let mut ledger = Vec::new();
        let told = file(&mut ledger, &[slips.clone(), holds], "2026-11-29", 1000);
        let owners: Vec<&str> = told.iter().map(|(to, _)| to.as_str()).collect();
        assert_eq!(
            owners,
            ["OLDEST", "LATER1", "HOLDER"],
            "each slipped date's and hold's owner wasn't told, or the oldest's owner took all"
        );
        assert!(
            told[1]
                .1
                .contains("these of its dates are yours: \"merge the fix\", \"answer the round\"")
                && !told[1].1.contains("land the guard"),
            "an owner heard of another's dates: {}",
            told[1].1
        );
        // A holder hears of its holds, not dates (#7532's whole round, F83).
        assert!(
            told[2]
                .1
                .contains("these of its holds are yours: \"[0000000a] hold the switch\""),
            "a holder wasn't told its holds as holds: {}",
            told[2].1
        );
        // OLDEST lands its ask; LATER1's two still slip, so only its own
        // ask stays open.
        slips.now = 2.0;
        slips.behind.remove(0);
        file(&mut ledger, &[slips], "2026-11-29", 4600);
        let open: Vec<&str> = ledger
            .iter()
            .filter(|e| e.open && e.key.starts_with("hour:slips-derived"))
            .map(|e| e.key.as_str())
            .collect();
        assert_eq!(
            open,
            ["hour:slips-derived:LATER1"],
            "an owner whose dates are gone wasn't let go, or one still slipping was"
        );
    }

    /// `slips()` names the asks list's keeper for an ask with no owner, so
    /// this line, ending at its mark, is `by_owner`'s guard for any routed
    /// line naming none, as a hand-written or older card's might: filed to
    /// no owner, it was put to nobody (#7532's rounds, F2, F53, F79).
    #[test]
    fn a_slipped_date_naming_no_owner_goes_to_the_measures_owner() {
        let mut slips = measure("slips", Class::Slip, 2.0, Some(0.0));
        slips.owner = "OLDEST".to_owned();
        slips.behind = vec![
            "land the guard · ".to_owned(),
            "merge the fix · LATER1".to_owned(),
        ];
        let mut ledger = Vec::new();
        let told = file(
            &mut ledger,
            std::slice::from_ref(&slips),
            "2026-11-29",
            1000,
        );
        let owners: Vec<&str> = told.iter().map(|(to, _)| to.as_str()).collect();
        assert_eq!(
            owners,
            ["OLDEST", "LATER1"],
            "a date naming no owner wasn't told to the measure's owner: {told:?}"
        );
        assert!(
            told[0].1.contains("\"land the guard\""),
            "the measure's owner wasn't told of the date naming none: {}",
            told[0].1
        );
        file(&mut ledger, &[slips], "2026-11-29", 4600);
        assert!(
            ledger
                .iter()
                .any(|e| e.open && e.key == "hour:slips:OLDEST"),
            "the ask for a date naming no owner closed while it still slipped: {ledger:?}"
        );
    }

    /// Each Slip measure the hour files, by its key: the slipped, parked,
    /// at-risk and told-late dates' in each kind, and the holds
    /// (#7532's whole round, F82).
    #[test]
    fn only_each_kinds_slips_and_the_holds_are_split_by_owner() {
        let split = |key: &str| {
            let mut m = measure(key, Class::Slip, 1.0, Some(0.0));
            m.behind = vec!["a line · OWNER1".to_owned()];
            !by_owner(&m).is_empty()
        };
        let routed: Vec<&str> = [
            "slips",
            "slips-derived",
            "slips-carried",
            holds::KEY,
            "slips-parked",
            "slips-parked-derived",
            "slips-parked-carried",
            at_risk::KEY,
            "dates-at-risk-derived",
            "dates-at-risk-carried",
            told_late::KEY,
            "dates-told-late-carried",
        ]
        .into_iter()
        .filter(|key| split(key))
        .collect();
        assert_eq!(
            routed,
            [
                "slips",
                "slips-derived",
                "slips-carried",
                holds::KEY,
                at_risk::KEY,
                "dates-at-risk-derived",
                "dates-at-risk-carried",
            ],
            "a slip measure other than each kind's slips and dates at risk and the holds \
             was split by owner, or one of those wasn't"
        );
    }

    /// With no mesh to read, holds-undated is past its target on one line
    /// naming its keeper's reason, not a holder (holds.rs `read`); each
    /// holder's ask then read as gone (#7532's round, F1).
    #[test]
    fn an_hour_that_cant_read_the_holds_closes_no_holders_ask() {
        let mut holds = measure(holds::KEY, Class::Slip, 1.0, Some(0.0));
        holds.owner = "HOLDER".to_owned();
        holds.behind = vec!["[0000000a] hold the switch · HOLDER".to_owned()];
        let mut ledger = Vec::new();
        file(&mut ledger, &[holds], "2026-11-29", 1000);
        // As `read` makes it, so a line naming its keeper as owners are
        // named would fail here (#7532's whole round, F81).
        let home = tempfile::tempdir().expect("a home with no mesh");
        let blind = holds::read(home.path(), "", 4600);
        file(&mut ledger, &[blind], "2026-11-29", 4600);
        assert!(
            ledger
                .iter()
                .any(|e| e.open && e.key == "hour:holds-undated:HOLDER"),
            "an hour that couldn't read the mesh closed a holder's ask: {ledger:?}"
        );
    }

    /// Taken in measure order, eight slips' owners would spend the cap
    /// before the hold, which lasts two hours (#7554's round, F1).
    #[test]
    fn an_hour_newly_asks_at_most_six_owners_of_dates_and_holds_in_turns_the_oldest_first() {
        let mut slips = measure("slips", Class::Slip, 8.0, Some(0.0));
        // Named so the oldest date's owner comes last by name.
        slips.owner = "OWNER8".to_owned();
        slips.behind = (1..=8)
            .map(|n| format!("date {n} · OWNER{}", 9 - n))
            .collect();
        let mut holds = measure(holds::KEY, Class::Slip, 1.0, Some(0.0));
        holds.behind = vec!["[0000000a] hold the switch · HOLDER".to_owned()];
        let both = [slips, holds];
        let mut ledger = Vec::new();
        let asked = |told: &[(String, String)]| -> Vec<String> {
            told.iter().map(|(to, _)| to.clone()).collect()
        };
        let first = asked(&file(&mut ledger, &both, "2026-11-29", 1000));
        assert_eq!(
            first,
            ["OWNER8", "OWNER7", "OWNER6", "OWNER5", "OWNER4", "HOLDER"],
            "the first hour didn't ask the holder in its turn and the five oldest dates' \
             owners, oldest first"
        );
        let again = asked(&file(&mut ledger, &both, "2026-11-29", 1600));
        assert!(
            again.is_empty(),
            "a second run in the hour asked past the cap: {again:?}"
        );
        let next = asked(&file(&mut ledger, &both, "2026-11-29", 4600));
        assert_eq!(
            next,
            ["OWNER3", "OWNER2", "OWNER1"],
            "the next hour didn't ask the owners the cap left"
        );
    }

    /// The cap counts owners, not asks (#7554's round, F3).
    #[test]
    fn an_owner_asked_of_a_date_and_a_hold_takes_one_place_under_the_cap() {
        let mut slips = measure("slips", Class::Slip, 6.0, Some(0.0));
        slips.behind = (1..=6).map(|n| format!("date {n} · OWNER{n}")).collect();
        let mut holds = measure(holds::KEY, Class::Slip, 1.0, Some(0.0));
        holds.behind = vec!["[0000000a] hold the switch · OWNER1".to_owned()];
        let mut ledger = Vec::new();
        let told = file(&mut ledger, &[slips, holds], "2026-11-29", 1000);
        let open = |key: &str| ledger.iter().any(|e| e.open && e.key == key);
        assert!(
            told.len() == 7 && open("hour:holds-undated:OWNER1") && open("hour:slips:OWNER6"),
            "six owners' seven asks weren't all filed, as if each ask took a place: {told:?}"
        );
    }

    /// Two owners' lines can read alike; each is ordered by its own
    /// (#7554's round, F2).
    #[test]
    fn owners_of_lines_reading_alike_are_asked_by_their_own_lines_age() {
        let mut slips = measure("slips", Class::Slip, 2.0, Some(0.0));
        slips.behind = vec!["land it · ZED".to_owned(), "land it · ALPHA".to_owned()];
        let mut ledger = Vec::new();
        let told = file(&mut ledger, &[slips], "2026-11-29", 1000);
        let to: Vec<&str> = told.iter().map(|(to, _)| to.as_str()).collect();
        assert_eq!(
            to,
            ["ZED", "ALPHA"],
            "the owner of the older of two lines reading alike wasn't asked first"
        );
    }

    #[test]
    fn a_whole_lists_slips_ask_closes_once_its_dates_go_to_their_owners() {
        // Filed whole, as before the dates were routed, or as an hour
        // whose lines named no owner files it.
        let mut slips = measure("slips-derived", Class::Slip, 2.0, Some(0.0));
        slips.owner = "OLDEST".to_owned();
        slips.behind = vec!["land the guard".to_owned(), "merge the fix".to_owned()];
        let mut ledger = Vec::new();
        file(
            &mut ledger,
            std::slice::from_ref(&slips),
            "2026-11-29",
            1000,
        );
        // Else its closing below proves nothing (#7532's whole round, F58).
        let whole: Vec<&str> = ledger
            .iter()
            .filter(|e| e.open)
            .map(|e| e.key.as_str())
            .collect();
        assert_eq!(
            whole,
            ["hour:slips-derived"],
            "an hour whose lines named no owner didn't file the whole list's ask alone"
        );
        slips.behind = vec![
            "land the guard · OLDEST".to_owned(),
            "merge the fix · LATER1".to_owned(),
        ];
        file(&mut ledger, &[slips], "2026-11-29", 4600);
        let open: Vec<&str> = ledger
            .iter()
            .filter(|e| e.open)
            .map(|e| e.key.as_str())
            .collect();
        assert_eq!(
            open,
            ["hour:slips-derived:OLDEST", "hour:slips-derived:LATER1"],
            "the whole list's ask stayed open beside each owner's, or an owner's wasn't filed"
        );
    }

    #[test]
    fn failing_calls_and_a_slow_path_are_each_asked_naming_the_path() {
        let lead = measure("misses", Class::Miss, 1.0, Some(0.0));
        let mut failing = measure(calls::SHARE, Class::Functional, 33.0, Some(2.0));
        failing.owner = "OXUW1Y".to_owned();
        failing.behind = vec![
            "176 on Request timed out.".to_owned(),
            "TLS to model.example via tunnel0: median 7.20 s".to_owned(),
        ];
        let mut slow = measure("path:tls:model.example", Class::Functional, 7.2, Some(1.0));
        slow.owner = "OXUW1Y".to_owned();
        let told = file(&mut Vec::new(), &[lead, failing, slow], "2026-11-26", 1000);
        let asked: Vec<&str> = told
            .iter()
            .filter(|(to, _)| to == "OXUW1Y")
            .map(|(_, text)| text.as_str())
            .collect();
        assert_eq!(asked.len(), 2, "each is asked apart: {told:?}");
        assert!(
            asked
                .iter()
                .any(|text| text.contains("Most of them: \"176 on Request timed out.\"; ")),
            "a cause isn't quoted: {asked:?}"
        );
        assert!(
            asked
                .iter()
                .any(|text| text.contains("the sessions' model calls is past")
                    && text.contains("via tunnel0")),
            "the calls' ask doesn't name the path: {asked:?}"
        );
        assert!(
            asked
                .iter()
                .any(|text| text.contains("the path to model.example is past")),
            "the path isn't asked: {asked:?}"
        );
    }

    #[test]
    fn each_relay_count_past_its_ceiling_is_asked_of_its_keeper_whatever_leads() {
        let lead = measure("misses", Class::Miss, 1.0, Some(0.0));
        let mut past = measure(relay::ANSWERED_502, Class::Functional, 704.0, Some(50.0));
        past.owner = "OXUW1Y".to_owned();
        past.behind = vec!["700 on http2 error: keep-alive timed out".to_owned()];
        let mut within = measure(relay::RESETS, Class::Functional, 12.0, Some(400.0));
        within.owner = "OXUW1Y".to_owned();
        let mut ledger = Vec::new();
        let hour = [lead, past.clone(), within];
        let told = file(&mut ledger, &hour, "2026-11-26", 1000);
        let asked: Vec<&(String, String)> = told.iter().filter(|(to, _)| to == "OXUW1Y").collect();
        assert_eq!(asked.len(), 1, "only the count past its ceiling: {told:?}");
        assert!(
            asked[0].1.contains("tested cause") && asked[0].1.contains("keep-alive timed out"),
            "the ask names neither its causes nor what it wants: {}",
            asked[0].1
        );
        assert_ordered(&[asked[0].clone()]);
        assert!(
            file(&mut ledger, &hour, "2026-11-26", 4600)
                .iter()
                .all(|(to, _)| to != "OXUW1Y"),
            "an open ask was told again"
        );
        let mut unread = past.clone();
        unread.target = None;
        file(&mut ledger, &[unread], "2026-11-26", 6400);
        assert!(
            ledger
                .iter()
                .any(|e| e.open && e.key.starts_with("hour:relay:")),
            "an hour its journal went unread closed the ask"
        );
        past.now = 10.0;
        name_fix(&mut ledger, "hour:relay:", 7000);
        file(&mut ledger, &[past], "2026-11-26", 8200);
        assert!(
            !ledger
                .iter()
                .any(|e| e.open && e.key.starts_with("hour:relay:")),
            "a count back in left its ask open"
        );
    }

    #[test]
    fn a_relay_ask_closes_once_the_relay_carries_nothing() {
        let mut past = measure(relay::ANSWERED_502, Class::Functional, 704.0, Some(50.0));
        past.owner = "OXUW1Y".to_owned();
        let mut ledger = Vec::new();
        file(&mut ledger, &[past], "2026-11-26", 1000);
        let open = |ledger: &Vec<Entry>| {
            ledger
                .iter()
                .any(|e| e.open && e.key == "hour:relay:answered-502")
        };
        assert!(open(&ledger), "a count past its ceiling wasn't asked");
        file(&mut ledger, &relay::relay(None), "2026-11-26", 4600);
        assert!(
            open(&ledger),
            "an hour its journal went unread closed the ask"
        );
        file(&mut ledger, &relay::relay(Some("")), "2026-11-26", 8200);
        assert!(
            !open(&ledger),
            "an hour the relay carried nothing held its ask open"
        );
    }

    #[test]
    fn a_path_ask_stays_open_unsampled_and_closes_once_its_origin_is_no_longer_named() {
        let mut slow = measure("path:tls:forge.example", Class::Functional, 7.2, Some(1.0));
        slow.owner = "OXUW1Y".to_owned();
        let mut ledger = Vec::new();
        file(&mut ledger, &[slow], "2026-11-26", 1000);
        assert!(
            ledger
                .iter()
                .any(|e| e.open && e.key == "hour:path:tls:forge.example"),
            "a slow path wasn't asked: {ledger:?}"
        );
        let mut unsampled = measure("path:tls:forge.example", Class::Functional, 0.0, None);
        unsampled.owner = "OXUW1Y".to_owned();
        file(&mut ledger, &[unsampled], "2026-11-26", 4600);
        assert!(
            ledger
                .iter()
                .any(|e| e.open && e.key == "hour:path:tls:forge.example"),
            "a named origin with too few samples closed its ask: {ledger:?}"
        );
        let mut other = measure("path:tls:model.example", Class::Functional, 0.2, Some(1.0));
        other.owner = "OXUW1Y".to_owned();
        file(&mut ledger, &[other], "2026-11-27", 1000 + DAY);
        assert!(
            !ledger
                .iter()
                .any(|e| e.open && e.key == "hour:path:tls:forge.example"),
            "an origin gone from the hour held its ask open: {ledger:?}"
        );
    }

    #[test]
    fn a_site_ask_stays_open_unjudged_and_closes_once_the_site_is_no_longer_sampled() {
        let slow = measure(site::KEY, Class::Functional, 3.1, Some(site::LIVE_AT_MOST));
        let mut ledger = Vec::new();
        file(&mut ledger, &[slow], "2026-11-26", 1000);
        let open = |ledger: &[Entry]| ledger.iter().any(|e| e.open && e.key == "hour:site:live");
        assert!(open(&ledger), "a slow site wasn't asked: {ledger:?}");
        let unjudged = measure(site::KEY, Class::Functional, 0.0, None);
        file(&mut ledger, &[unjudged], "2026-11-26", 4600);
        assert!(open(&ledger), "an unjudged hour closed the ask: {ledger:?}");
        let other = measure("broken", Class::Ship, 0.0, Some(0.0));
        file(&mut ledger, &[other], "2026-11-27", 1000 + DAY);
        assert!(
            !open(&ledger),
            "a site no longer sampled held its ask open: {ledger:?}"
        );
    }

    #[test]
    fn each_untested_miss_is_asked_of_its_owner_beside_the_drag_until_its_test_runs() {
        let lead = measure("slips", Class::Slip, 3.0, Some(0.0));
        let mut untested = measure(UNTESTED, Class::Cells, 2.0, Some(0.0));
        untested.behind = vec![
            "cat waits (2026-11-14T17:24:00-05:00), naming no test · XY9H5C".to_owned(),
            "bar froze (2026-11-15T19:42:00-05:00), naming no test · H2VYOB".to_owned(),
        ];
        let mut ledger = Vec::new();
        let told = file(&mut ledger, &[lead, untested.clone()], "2026-11-24", 1000);
        assert_ordered(&told);
        let asked: Vec<&(String, String)> = told
            .iter()
            .filter(|(_, text)| text.contains("pain-points test"))
            .collect();
        let owners: Vec<&str> = asked.iter().map(|(to, _)| to.as_str()).collect();
        assert_eq!(
            owners,
            ["H2VYOB", "XY9H5C"],
            "each miss's owner wasn't asked beside the lead"
        );
        assert!(
            asked[1].1.contains("cat waits (2026-11-14T17:24:00-05:00)")
                && !asked[1].1.contains("bar froze"),
            "an owner heard of another's miss, or not of their own: {}",
            asked[1].1
        );
        untested.behind.remove(0);
        untested.now = 1.0;
        file(&mut ledger, &[untested], "2026-11-24", 4600);
        let open: Vec<&str> = ledger
            .iter()
            .filter(|e| e.open && e.key.starts_with("hour:misses-untested"))
            .filter_map(|e| e.owner.as_deref())
            .collect();
        assert_eq!(open, ["H2VYOB"], "an owner whose test runs was still asked");
    }

    #[test]
    fn an_owners_cells_drag_closes_once_its_lines_go_and_stays_open_through_an_unread_hour() {
        let mut idle = measure("cells-idle", Class::Cells, 2.0, Some(0.0));
        idle.behind = vec![
            "AAAAAA idle 30 min: write it · ORCH".to_owned(),
            "BBBBBB idle 40 min: merge it · PARENT".to_owned(),
        ];
        let mut ledger = Vec::new();
        file(&mut ledger, &[idle.clone()], "2026-11-17", 1000);
        idle.behind.remove(0);
        idle.now = 1.0;
        file(&mut ledger, &[idle.clone()], "2026-11-17", 4600);
        let open: Vec<&str> = ledger
            .iter()
            .filter(|e| e.open)
            .filter_map(|e| e.owner.as_deref())
            .collect();
        assert_eq!(
            open,
            ["PARENT"],
            "an owner whose cells are fixed stays open"
        );
        idle.target = None;
        idle.behind.clear();
        idle.now = 0.0;
        file(&mut ledger, &[idle], "2026-11-17", 8200);
        assert!(
            ledger
                .iter()
                .any(|e| e.open && e.owner.as_deref() == Some("PARENT")),
            "an hour that couldn't read the cells closed a drag"
        );
    }

    #[test]
    fn a_clean_drag_stays_open_while_its_measure_is_past_though_its_owner_left_the_list() {
        let mut long = measure("clean:core.nix:long", Class::Clean, 12.0, Some(10.0));
        long.behind = vec!["a.rs · PN2VZC".to_owned(), "b.rs · Y9XISP".to_owned()];
        let mut ledger = Vec::new();
        file(&mut ledger, &[long.clone()], "2026-11-17", 1000);
        long.behind.remove(0);
        file(&mut ledger, &[long], "2026-11-17", 4600);
        assert!(
            ledger.iter().all(|e| e.open),
            "a clean owner's drag closed while the zone was still past its target"
        );
    }

    #[test]
    fn a_reports_drag_says_reports_and_how_it_closes() {
        let mut unasked = measure("reports-unasked", Class::Cells, 1.0, Some(0.0));
        unasked.behind = vec!["AAAAAA's RPRT-1, drafted 9 h ago, asked nothing · ORCH".to_owned()];
        let told = file(&mut Vec::new(), &[unasked], "2026-11-17", 1000);
        assert!(
            told[0].1.contains("these of its reports are yours")
                && told[0].1.contains("once none of them is left"),
            "a reports drag spoke of cells, or of a figure it doesn't wait for: {}",
            told[0].1
        );
    }

    /// A parent's children no cell took up are one line, each child a
    /// name of its own: at 04:10 on 5 December seven parents had between
    /// four and thirteen such children each, and a line named by its
    /// words would ask its parent again as each child left it, while one
    /// named by its parent alone kept a new child from it for a day.
    #[test]
    fn a_parents_children_are_asked_of_it_as_new_ones_join_and_not_as_they_leave() {
        let two = "2 children of PARENT active with no cell: AAAAAA driving, BBBBBB";
        assert_eq!(
            names_of(UNTAKEN, two),
            ["AAAAAA of PARENT", "BBBBBB of PARENT"],
            "a parent's children weren't each named under their parent"
        );
        let alone = "AAAAAA driving, no cell the node knows";
        let odd = "1 child of some parent active with no cell: AAAAAA";
        for (key, line) in [
            (UNTAKEN, alone),
            ("quests-cells-ended", two),
            (UNTAKEN, odd),
        ] {
            assert_eq!(
                names_of(key, line),
                [line],
                "a quest under no parent, another measure's line, or a line whose \
                 parent reads as no id wasn't named by its whole line"
            );
        }
        // One owner's lines of two parents' children, and none.
        let untaken = |lines: &[&str]| {
            let now = if lines.is_empty() { 0.0 } else { 1.0 };
            let mut m = measure(UNTAKEN, Class::Cells, now, Some(0.0));
            m.behind = lines.iter().map(|line| format!("{line} · OWNER")).collect();
            m
        };
        let asked = |ledger: &mut Vec<Entry>, lines: &[&str], at: i64| {
            file(ledger, &[untaken(lines)], "2026-12-05", at)
        };
        let other = "1 child of OTHERP active with no cell: XXXXXX";
        let mut ledger = Vec::new();
        let told = asked(&mut ledger, &[two, other], 1000);
        assert_eq!(told.len(), 1, "the owner wasn't asked once of both lines");
        assert!(
            told[0].0 == "OWNER" && told[0].1.contains("these of its quests are yours"),
            "the owner wasn't asked, or its quests were called cells: {told:?}"
        );
        let fewer = "1 child of PARENT active with no cell: BBBBBB";
        let joined = "2 children of OTHERP active with no cell: XXXXXX, YYYYYY";
        assert!(
            asked(&mut ledger, &[fewer, joined], 4600).is_empty(),
            "the owner was asked again while its ask stood open"
        );
        assert!(
            asked(&mut ledger, &[], 8200).is_empty(),
            "the owner was asked with no child left"
        );
        assert!(
            ledger.iter().all(|e| !e.open),
            "the ask stayed open with no child left"
        );
        assert!(
            asked(&mut ledger, &[fewer, other], 11_800).is_empty(),
            "the owner was asked again within the day of children it had heard of"
        );
        let more = "2 children of PARENT active with no cell: BBBBBB, CCCCCC";
        assert_eq!(
            asked(&mut ledger, &[more, other], 15_400).len(),
            1,
            "a child that joined once the ask had closed wasn't asked of at once"
        );
        assert!(
            asked(&mut ledger, &[], 19_000).is_empty(),
            "the owner was asked with no child left, the second time"
        );
        assert!(
            asked(&mut ledger, &[more], 22_600).is_empty(),
            "the owner was asked again within the day of the child that joined"
        );
        assert_eq!(
            asked(&mut ledger, &[more], 15_400 + DAY + 1).len(),
            1,
            "the owner wasn't asked again a day after it last heard of them"
        );
    }

    /// Each ask of a cell's or a quest's line is a question of its own
    /// that starts a turn, and nothing bounded a host's worth of them in
    /// one hour. Counted by a line's first word and within one run, a
    /// quest's line to its own parked cell under another address took no
    /// place, and a second run in the hour asked four more.
    #[test]
    fn an_hour_newly_wakes_four_owners_of_the_cells_lines_and_the_rest_in_the_hours_after() {
        let of = |key: &str, lines: &[&str]| {
            let mut m = measure(key, Class::Cells, 1.0, Some(0.0));
            m.owner = "ORCH".to_owned();
            m.behind = lines.iter().map(|&line| line.to_owned()).collect();
            m
        };
        let idle = of(
            "cells-idle",
            &[
                "AAAAAA idle 30 min: write it · AAAAAA",
                "BBBBBB idle 30 min: write it · BBBBBB",
                "CCCCCC idle 30 min: write it · LANE01",
                "DDDDDD idle 30 min: write it · LANE01",
                "EEEEEE idle 30 min: write it · EEEEEE",
                "FFFFFF idle 30 min: write it · FFFFFF",
                "GGGGGG idle 30 min: write it · orch",
                "ORCH idle 30 min: write it · ORCH",
            ],
        );
        let ended = of(
            "quests-cells-ended",
            &["IIIIII driving, every cell ended · IIIII2"],
        );
        let parked = of(
            "quests-parked-past-start",
            &["HHHHHH driving, parked past its start · HHHHHH"],
        );
        let all = [idle, ended, parked];
        let mut ledger = Vec::new();
        let mut asked = |at: i64| {
            let mut told = told_to(file(&mut ledger, &all, "2026-12-05", at));
            told.sort();
            told
        };
        assert_eq!(
            asked(1000),
            ["AAAAAA", "BBBBBB", "HHHHHH", "IIIII2", "ORCH", "orch"],
            "the first hour didn't wake four owners, each measure's first before a \
             second of any, a quest's parked cell under another address among them, \
             or held back the hour's own orchestrator, in either case"
        );
        assert!(
            asked(1600).is_empty(),
            "a second run in the hour woke more than the hour's four"
        );
        assert_eq!(
            asked(4600),
            ["EEEEEE", "FFFFFF", "LANE01"],
            "the next hour didn't ask the owners the cap left, a cell above two \
             others once among them"
        );
        assert!(
            asked(8200).is_empty(),
            "an owner asked already was asked again"
        );
    }

    #[test]
    fn each_owners_findings_are_filed_as_findings_whatever_leads() {
        let slips = measure("slips", Class::Slip, 3.0, Some(0.0));
        let mut found = measure(FINDINGS, Class::Cells, 1.0, Some(0.0));
        found.behind = vec!["ab12 from IKQ63G: the slots · A2VLJN".to_owned()];
        let told = file(&mut Vec::new(), &[slips, found], "2026-11-21", 1000);
        let owners: Vec<&str> = told.iter().map(|(to, _)| to.as_str()).collect();
        assert_eq!(
            owners,
            ["OWNER", "A2VLJN"],
            "a finding's owner wasn't filed while slips led the drag"
        );
        assert_ordered(&told);
        assert!(
            told[1]
                .1
                .contains("is yours: \"ab12 from IKQ63G: the slots\". Please reply")
                && told[1].1.contains("`Landed core #6000.`")
                && told[1].1.contains("a landing note answering ab12")
                && told[1].1.contains("say what it fixed on the lines after"),
            "a finding was put to its owner as a cell, or without what closes it, the id \
             to answer and the doubt words its note's first line can't hold: {}",
            told[1].1
        );
        // Its fix merged and waiting to run, only when it runs is asked.
        let mut waits = measure(FINDINGS, Class::Cells, 1.0, Some(0.0));
        waits.behind = vec![format!(
            "ab12 from IKQ63G: the slots{HELD}core #6001{UNRUN}the last switch doesn't carry \
             it · A2VLJN"
        )];
        let told = file(&mut Vec::new(), &[waits], "2026-11-21", 1000);
        assert_ordered(&told);
        assert!(
            told.len() == 1
                && told[0]
                    .1
                    .contains("is yours: \"ab12 from IKQ63G: the slots\". Its fix, core ")
                && told[0]
                    .1
                    .contains("stays yours while your session takes turns")
                && told[0]
                    .1
                    .contains("half a day with none tells the orchestrator")
                && !told[0].1.contains("cause and fix"),
            "a finding whose fix waits on a switch asked its owner for a fix again: {told:?}"
        );
    }

    #[test]
    fn each_finding_reaches_its_owner_once_and_closes_once_its_line_goes() {
        let mut found = measure(FINDINGS, Class::Cells, 1.0, Some(0.0));
        found.behind = vec!["ab12 from IKQ63G: the slots · A2VLJN".to_owned()];
        let mut ledger = Vec::new();
        let told = file(&mut ledger, &[found.clone()], "2026-11-21", 1000);
        assert_eq!(
            told.len(),
            1,
            "a leading finding wasn't told once: {told:?}"
        );
        // A reason the count can't read as words closes nothing, so the ask
        // says one is needed.
        assert!(
            told[0]
                .1
                .contains("opening `None: ab12` and then why, in words"),
            "the ask didn't say a None needs its reason in words: {told:?}"
        );
        // Another of the same owner's, past a day while the first is open.
        found
            .behind
            .push("cd34 from CIJMZQ: the hosts · A2VLJN".to_owned());
        found.now = 2.0;
        let told = file(&mut ledger, &[found.clone()], "2026-11-21", 4600);
        assert!(
            told.len() == 1 && told[0].1.contains("cd34 from CIJMZQ"),
            "a second finding wasn't told while the owner's first was open: {told:?}"
        );
        found.behind.remove(0);
        found.now = 1.0;
        file(&mut ledger, &[found.clone()], "2026-11-21", 8200);
        let open: Vec<&str> = ledger
            .iter()
            .filter(|e| e.open)
            .map(|e| e.key.as_str())
            .collect();
        assert_eq!(
            open,
            ["hour:symbiosis-findings:A2VLJN:cd34"],
            "a fixed finding's drag stayed open, or another's closed with it"
        );
        // Held by an hour that can't look, a main unread or a listing
        // failed, it stays on the card and its drag open, put to nobody;
        // so does an hour the mesh went unread.
        found.now = 0.0;
        for (blind, at) in [
            (
                ", though cadence couldn't read core's main to see its check".to_owned(),
                11_800,
            ),
            (
                format!("{HELD}core #6000{UNRUN}cadence can't list the pi hosts"),
                13_600,
            ),
        ] {
            found.behind = vec![format!("cd34 from CIJMZQ: the hosts{blind} · A2VLJN")];
            assert!(
                filed(&found, Some(0)).is_empty()
                    && file(&mut ledger, &[found.clone()], "2026-11-21", at).is_empty()
                    && ledger.iter().filter(|e| e.open).count() == 1,
                "a finding held by {blind:?} was put to its owner, or its drag closed"
            );
        }
        found.behind.clear();
        found.target = None;
        file(&mut ledger, &[found.clone()], "2026-11-21", 15_400);
        assert!(
            ledger.iter().filter(|e| e.open).count() == 1,
            "a drag closed while the hour couldn't look"
        );
        // Held for good, by a change cadence can't read, its owner has done
        // what they can, so its drag closes rather than going late.
        found.target = Some(0.0);
        found.behind = vec![
            "cd34 from CIJMZQ: the hosts, though cadence can't read a change its landing notes \
             name · A2VLJN"
                .to_owned(),
        ];
        assert!(
            file(&mut ledger, &[found], "2026-11-21", 19_000).is_empty()
                && ledger.iter().all(|e| !e.open),
            "a finding held for good was put to its owner, or its drag stayed open to go late"
        );
    }

    #[test]
    fn a_drag_on_a_figure_of_his_apps_renamed_closes_once_their_file_is_read() {
        let old = measure("apps:wait per wakeup", Class::Apps, 9.0, Some(2.0));
        let renamed = measure("apps:wait per 10 s", Class::Apps, 1.0, Some(2.0));
        let unread = measure("apps-under-load", Class::Apps, 1.0, Some(6.0));
        let mut ledger = Vec::new();
        file(&mut ledger, &[old], "2026-11-22", 1000);
        assert!(ledger[0].open, "the figure past its target wasn't filed");
        file(&mut ledger, &[unread], "2026-11-22", 4600);
        assert!(
            ledger[0].open,
            "a drag closed while its apps' file went unread"
        );
        let written_unread = measure("apps:wait per wakeup", Class::Apps, 0.0, None);
        let unread_figure = [written_unread, renamed.clone()];
        file(&mut ledger, &unread_figure, "2026-11-22", 5800);
        assert!(
            ledger[0].open,
            "a drag closed while its figure was written with no reading"
        );
        let longer = measure("apps:wait per wakeup p99", Class::Apps, 1.0, Some(2.0));
        file(&mut ledger, &[longer, renamed], "2026-11-22", 8200);
        assert!(
            !ledger[0].open,
            "a drag on a figure gone from a file read whole stayed open for good"
        );
    }

    #[test]
    fn while_his_apps_lead_the_drag_his_misses_still_reach_their_owners() {
        let mut apps = measure("apps:call fps p10", Class::Apps, 6.0, Some(0.0));
        apps.owner = "APPS".to_owned();
        let mut launcher = measure("apps:launcher", Class::Apps, 180.0, Some(120.0));
        launcher.owner = "LAUNCHER".to_owned();
        let passing = measure("apps:freezes", Class::Apps, 0.0, Some(0.0));
        let mut misses = measure("misses", Class::Miss, 1.0, Some(0.0));
        misses.behind = vec!["History paused · RCTRF8".to_owned()];
        let slips = measure("slips", Class::Slip, 3.0, Some(0.0));
        let mut ledger = Vec::new();
        let all = [apps, launcher, passing, misses, slips];
        let told = file(&mut ledger, &all, "2026-11-19", 1000);
        let owners: Vec<&str> = told.iter().map(|(to, _)| to.as_str()).collect();
        assert_eq!(
            owners,
            ["APPS", "LAUNCHER", "RCTRF8", "OWNER"],
            "each figure past its target, the misses and the slips behind them weren't filed"
        );
        assert_eq!(ledger[2].axis, Class::Miss.name(), "filed as a miss");
    }

    #[test]
    fn with_the_misses_spared_no_owner_is_asked_of_one_and_those_asked_close() {
        let mut misses = measure("misses", Class::Miss, 1.0, Some(0.0));
        misses.behind = vec!["History paused · RCTRF8".to_owned()];
        let mut untested = measure(UNTESTED, Class::Cells, 1.0, Some(0.0));
        untested.behind = vec!["the map had no network (2026-11-20 09:00) · KNURBN".to_owned()];
        let mut idle = measure("cells-idle", Class::Cells, 1.0, Some(0.0));
        idle.owner = "Y2YBTS".to_owned();
        let all = [misses, untested, idle];
        let mut ledger = Vec::new();
        let asked = file(&mut ledger, &all, "2026-11-29", 1000);
        assert_eq!(
            asked.iter().map(|(to, _)| to.as_str()).collect::<Vec<_>>(),
            ["RCTRF8", "KNURBN", "Y2YBTS"],
            "with the misses asked, their owners weren't, or another count's owner wasn't"
        );
        let misses_off = spared::Asking {
            misses: false,
            dates: true,
        };
        let spared = file_asking(&mut ledger, &all, "2026-11-29", 4600, misses_off);
        assert!(
            spared.is_empty(),
            "spared, an owner was asked again: {spared:?}"
        );
        let open: Vec<&str> = ledger
            .iter()
            .filter(|e| e.open)
            .map(|e| e.owner.as_deref().unwrap_or_default())
            .collect();
        assert_eq!(
            open,
            ["Y2YBTS"],
            "spared, an ask about a miss stayed open to go late, or another count's closed"
        );
        let mut fresh = Vec::new();
        assert_eq!(
            file_asking(&mut fresh, &all, "2026-11-29", 1000, misses_off)
                .iter()
                .map(|(to, _)| to.as_str())
                .collect::<Vec<_>>(),
            ["Y2YBTS"],
            "spared, a miss's owner was asked of it, or another count's owner wasn't"
        );
    }

    #[test]
    fn slipped_dates_and_dates_at_risk_are_asked_of_no_one_and_their_asks_close() {
        let mut slips = measure(SLIPS, Class::Slip, 1.0, Some(0.0));
        slips.behind = vec!["his own · Y2YBTS".to_owned()];
        let mut risk = measure("dates-at-risk", Class::Slip, 1.0, Some(0.0));
        risk.behind = vec!["a fix, 30 min before its date · RCTRF8".to_owned()];
        let mut held = measure(holds::KEY, Class::Slip, 1.0, Some(0.0));
        held.owner = "KNURBN".to_owned();
        // The net's quarantined tests with no date aren't the asks list's
        // dates, so their owner is still asked.
        let mut quarantined = measure("quarantine-undated", Class::Slip, 1.0, Some(0.0));
        quarantined.owner = "Q4RNET".to_owned();
        let mut all = [slips, risk, held, quarantined];
        let dates_off = spared::Asking {
            misses: true,
            dates: false,
        };
        spared::spared(&mut all, dates_off);
        assert!(
            drag(&all).is_some_and(|m| m.key == holds::KEY),
            "a dates count no one is asked of led the drag, or the undated holds didn't"
        );
        let mut ledger = Vec::new();
        let asked = file_asking(&mut ledger, &all, "2026-11-29", 1000, dates_off);
        assert_eq!(
            asked.iter().map(|(to, _)| to.as_str()).collect::<Vec<_>>(),
            ["KNURBN", "Q4RNET"],
            "a slipped date or one at risk was asked of its owner, or a hold or the net's \
             undated quarantine wasn't"
        );
        // An ask about a date, filed before no one kept them, closes, so
        // it never goes late; the hold's stays open.
        let mut date = ledger[0].clone();
        date.key = format!("hour:{SLIPS}:Y2YBTS");
        date.axis = Class::Slip.name().to_owned();
        date.owner = Some("Y2YBTS".to_owned());
        ledger.push(date);
        file_asking(&mut ledger, &all, "2026-11-29", 4600, dates_off);
        let open: Vec<&str> = ledger
            .iter()
            .filter(|e| e.open)
            .map(|e| e.owner.as_deref().unwrap_or_default())
            .collect();
        assert_eq!(
            open,
            ["KNURBN", "Q4RNET"],
            "an ask about a date stayed open to go late, or the hold's or the quarantine's closed"
        );
    }

    #[test]
    fn a_line_citing_no_one_is_asked_of_no_one_while_the_dates_asks_are_off_and_its_ask_closes() {
        let mut uncited = measure(cited::KEY, Class::Cells, 1.0, Some(0.0));
        uncited.behind =
            vec!["for you this morning: merge it, naming no owner's message · WCJQSG".to_owned()];
        let mut idle = measure("cells-idle", Class::Cells, 1.0, Some(0.0));
        idle.behind = vec!["AAAAAA idle 30 min · AAAAAA".to_owned()];
        let mut ledger = Vec::new();
        let asked = file_asking(
            &mut ledger,
            &[uncited.clone(), idle.clone()],
            "2026-11-30",
            1000,
            spared::Asking::ALL,
        );
        assert!(
            asked.iter().any(|(to, _)| to == "WCJQSG"),
            "asking every owner, the writer wasn't asked to cite its line: {asked:?}"
        );
        let dates_off = spared::Asking {
            misses: true,
            dates: false,
        };
        let mut all = [uncited, idle];
        spared::spared(&mut all, dates_off);
        let mut fresh = Vec::new();
        let asked = file_asking(&mut fresh, &all, "2026-11-30", 1000, dates_off);
        assert_eq!(
            asked.iter().map(|(to, _)| to.as_str()).collect::<Vec<_>>(),
            ["AAAAAA"],
            "the dates' asks off, the writer was still asked to cite, or an idle cell wasn't asked"
        );
        // The cite asked before the switch closes, so it never goes late.
        file_asking(&mut ledger, &all, "2026-11-30", 4600, dates_off);
        assert!(
            ledger
                .iter()
                .filter(|e| e.open)
                .all(|e| e.owner.as_deref() != Some("WCJQSG")),
            "an ask for a cite stayed open to go late: {ledger:?}"
        );
        assert!(
            ledger
                .iter()
                .any(|e| e.open && e.owner.as_deref() == Some("AAAAAA")),
            "the idle cell's ask closed with the cite's"
        );
    }

    #[test]
    fn a_merge_whose_rounds_past_five_fixed_nothing_goes_to_who_landed_it() {
        let mut misses = measure("misses", Class::Miss, 1.0, Some(0.0));
        misses.behind = vec!["History paused · RCTRF8".to_owned()];
        let mut fruitless = measure(
            &format!("{}core.nix#12", rounds::FRUITLESS),
            Class::Ship,
            7.0,
            Some(5.0),
        );
        fruitless.owner = "B8RBNW".to_owned();
        let mut ledger = Vec::new();
        let told = file(
            &mut ledger,
            &[misses, fruitless.clone()],
            "2026-11-19",
            1000,
        );
        let owners: Vec<&str> = told.iter().map(|(to, _)| to.as_str()).collect();
        assert_eq!(
            owners,
            ["RCTRF8", "B8RBNW"],
            "the merge's rounds weren't filed beside the miss that leads"
        );
        // Alone, it still files, and never leads the drag.
        let mut alone = Vec::new();
        let median = measure(rounds::KEY, Class::Ship, 2.0, Some(rounds::TARGET));
        let both = [median.clone(), fruitless];
        assert!(drag(&both).is_none(), "a merge's rounds led the drag");
        assert_eq!(file(&mut alone, &both, "2026-11-19", 1000).len(), 1);
        // Still in the day's count an hour on, it stays open; a day on, its
        // line gone, it closes; with the record unread, it would have
        // stayed open.
        file(&mut alone, &both, "2026-11-19", 4600);
        assert!(alone[0].open, "closed while the merge was still counted");
        let mut unread = median.clone();
        unread.says = "median council rounds, of 0 with a review record, 0 with none, this \
                       machine's review records unread"
            .to_owned();
        file(&mut alone, &[unread], "2026-11-20", 90_000);
        assert!(alone[0].open, "closed though the review record went unread");
        file(&mut alone, &[median], "2026-11-20", 90_000);
        assert!(!alone[0].open, "never closed once the merge left the day");
    }

    #[test]
    fn a_date_told_late_goes_to_its_owner_move_by_move_and_closes_once_its_line_is_gone() {
        let mut late = measure(told_late::KEY, Class::Slip, 2.0, Some(0.0));
        late.behind = vec![
            "a fix, moved 6 min before its date · J7XHQN".to_owned(),
            "a switch, moved in its last minute · 16V6F4".to_owned(),
        ];
        let median = measure(rounds::KEY, Class::Ship, 2.0, Some(rounds::TARGET));
        let both = [median, late.clone()];
        assert!(drag(&both).is_none(), "a date told late led the drag");
        let mut ledger = Vec::new();
        let told = file(&mut ledger, &both, "2026-11-25", 1000);
        let mut owners: Vec<&str> = told.iter().map(|(to, _)| to.as_str()).collect();
        owners.sort_unstable();
        assert_eq!(
            owners,
            ["16V6F4", "J7XHQN"],
            "a date told late wasn't put to each owner"
        );
        let fix = told
            .iter()
            .find(|(to, _)| to == "J7XHQN")
            .map(|(_, text)| text.as_str())
            .unwrap_or_default();
        assert!(
            fix.contains("this move is yours: \"a fix, moved 6 min before its date\"."),
            "the owner wasn't told which move was theirs: {fix}"
        );
        let mut unread = late.clone();
        unread.behind.clear();
        unread.target = None;
        file(&mut ledger, &[unread], "2026-11-25", 4600);
        assert!(
            ledger.iter().all(|e| e.open),
            "a move closed while the asks list went unread"
        );
        late.behind.remove(1);
        late.behind
            .push("a deploy, moved 2 min before its date · J7XHQN".to_owned());
        let told = file(&mut ledger, &[late], "2026-11-25", 8200);
        assert!(
            told.iter()
                .any(|(to, text)| to == "J7XHQN" && text.contains("a deploy, moved 2 min")),
            "a later move of an owner with an ask open went untold: {told:?}"
        );
        let mut open: Vec<&str> = ledger
            .iter()
            .filter(|e| e.open)
            .map(|e| e.key.as_str())
            .collect();
        open.sort_unstable();
        assert_eq!(
            open,
            [
                format!(
                    "hour:{}:J7XHQN:a deploy, moved 2 min before its date",
                    told_late::KEY
                ),
                format!(
                    "hour:{}:J7XHQN:a fix, moved 6 min before its date",
                    told_late::KEY
                ),
            ],
            "a move closed while its line stood, or stayed open once it was gone"
        );
    }

    /// On 26 November two cells passed a caution on as Joel's rule, with
    /// no word of his; each is asked of its own sender, and closes only
    /// once its message has left the measure, read.
    #[test]
    fn a_claim_of_his_rule_goes_to_its_sender_and_closes_once_its_line_is_gone() {
        let mut claims = measure(ruled::KEY, Class::Cells, 2.0, Some(0.0));
        claims.behind = vec![
            "[1f2e3d4c] I broke Joel's rule · T6E7X6".to_owned(),
            "[5a6b7c8d] That breaks Joel's rule · 5UTLKM".to_owned(),
        ];
        let median = measure(rounds::KEY, Class::Ship, 2.0, Some(rounds::TARGET));
        let both = [median, claims.clone()];
        assert!(drag(&both).is_none(), "a claim of his rule led the drag");
        let mut ledger = Vec::new();
        let told = file_all(&mut ledger, &both, "2026-11-26", 1000);
        let asked: Vec<&(String, String)> = told
            .iter()
            .filter(|(_, text)| text.contains("a rule or wish of Joel's"))
            .collect();
        let mut senders: Vec<&str> = asked.iter().map(|(to, _)| to.as_str()).collect();
        senders.sort_unstable();
        assert_eq!(senders, ["5UTLKM", "T6E7X6"], "a sender wasn't asked apart");
        let broke = asked
            .iter()
            .find(|(to, _)| to == "T6E7X6")
            .map(|(_, text)| text.as_str())
            .unwrap_or_default();
        assert!(
            broke.contains("your message 1f2e3d4c") && broke.contains("\"I broke Joel's rule\""),
            "the sender wasn't told which message and claim: {broke}"
        );
        let filed = ledger
            .iter()
            .find(|e| e.key.ends_with("T6E7X6:1f2e3d4c"))
            .expect("the claim's ask wasn't in the ledger");
        assert_eq!(
            filed.due,
            1000 + 7 * DAY,
            "the ask fell due within a week, so a weekend asleep could mark it late before an \
             hour closed it"
        );
        let late = format!("Not on it: {}, open since 26 Nov, with T6E7X6", filed.words);
        assert_eq!(
            ruled::unbacked(&late),
            None,
            "the day's late line, passed on, read as its relayer's claim"
        );
        let mut unread = claims.clone();
        unread.behind.clear();
        unread.target = None;
        file_all(&mut ledger, &[unread], "2026-11-26", 4600);
        let open = |ledger: &[Entry]| {
            let mut keys: Vec<String> = ledger
                .iter()
                .filter(|e| e.open && e.key.contains(ruled::KEY))
                .map(|e| e.key.clone())
                .collect();
            keys.sort_unstable();
            keys
        };
        assert_eq!(
            open(&ledger).len(),
            2,
            "a claim closed while the mesh went unread"
        );
        claims.behind.remove(0);
        file_all(&mut ledger, &[claims], "2026-11-26", 8200);
        assert_eq!(
            open(&ledger),
            [format!("hour:{}:5UTLKM:5a6b7c8d", ruled::KEY)],
            "a claim closed while its line stood, or stayed open once it was gone"
        );
        let mut unread = measure(ruled::KEY, Class::Cells, 0.0, None);
        unread.behind.clear();
        file_all(
            &mut ledger,
            std::slice::from_ref(&unread),
            "2026-11-27",
            1000 + DAY - 1,
        );
        assert_eq!(
            open(&ledger),
            [format!("hour:{}:5UTLKM:5a6b7c8d", ruled::KEY)],
            "an ask closed by its age before a day had passed"
        );
        file_all(&mut ledger, &[unread], "2026-11-27", 1000 + DAY);
        assert_eq!(
            open(&ledger),
            Vec::<String>::new(),
            "an ask a day old, its claim gone from the count by its age, stayed open while \
             the mesh went unread"
        );
    }

    /// A day's backlog of one sender's claims asks about its oldest one,
    /// and the next only a day after that ask, however soon it closes, so
    /// a cell isn't woken for every message of a day.
    #[test]
    fn a_sender_is_asked_about_one_claim_at_a_time_and_once_a_day() {
        let mut claims = measure(ruled::KEY, Class::Cells, 5.0, Some(0.0));
        claims.behind = ["0000000a", "0000000b", "0000000c", "0000000d"]
            .iter()
            .map(|id| format!("[{id}] Joel wants it. · T6E7X6"))
            .chain(["[0000000e] Joel wants it. · 5UTLKM".to_owned()])
            .collect();
        let mut ledger = Vec::new();
        let asked = |told: &[(String, String)]| {
            let mut ids: Vec<String> = told
                .iter()
                .filter_map(|(_, text)| text.strip_prefix("cadence hour: your message "))
                .filter_map(|text| text.split_once(' ').map(|(id, _)| id.to_owned()))
                .collect();
            ids.sort_unstable();
            ids
        };
        let told = file_all(
            &mut ledger,
            std::slice::from_ref(&claims),
            "2026-11-26",
            1000,
        );
        assert_eq!(
            asked(&told),
            ["0000000a", "0000000e"],
            "a sender was asked about more than its oldest, or another sender not at all"
        );
        claims.behind.remove(0);
        let told = file_all(
            &mut ledger,
            std::slice::from_ref(&claims),
            "2026-11-26",
            4600,
        );
        assert_eq!(
            asked(&told),
            Vec::<String>::new(),
            "a sender answering was asked about its next claim within the day of its last ask"
        );
        assert!(
            ledger
                .iter()
                .all(|e| !e.key.ends_with("0000000a") || !e.open),
            "the answered claim's ask stayed open"
        );
        let told = file_all(
            &mut ledger,
            std::slice::from_ref(&claims),
            "2026-11-27",
            1000 + DAY - 1,
        );
        assert_eq!(
            asked(&told),
            Vec::<String>::new(),
            "a sender was asked again before a day had passed since its last ask"
        );
        // A day on, the other sender's claim has left the count by its age.
        claims.behind.retain(|line| !line.ends_with("5UTLKM"));
        let told = file_all(&mut ledger, &[claims], "2026-11-27", 1000 + DAY);
        assert_eq!(
            asked(&told),
            ["0000000b"],
            "the next claim wasn't asked a day after the last ask, or one was asked again"
        );
    }

    /// A claim whose ask is still open a day on, as when no filing closed
    /// it by its age, isn't asked again, though its sender's last ask is
    /// no longer within the day; and switched off, nothing is asked.
    #[test]
    fn an_open_ask_a_day_old_isnt_asked_again_nor_any_switched_off() {
        let mut claims = measure(ruled::KEY, Class::Cells, 1.0, Some(0.0));
        claims.behind = vec!["[0000000a] Joel wants it. · T6E7X6".to_owned()];
        let read = std::slice::from_ref(&claims);
        let mut ledger = Vec::new();
        let first = ask_claims(&mut ledger, read, "2026-11-26", 1000, true);
        assert_eq!(first.len(), 1, "the claim's sender wasn't asked: {first:?}");
        assert_eq!(
            ledger[0].evidence, "filed by cadence's hour from its rulings-unsourced measure",
            "an ask the hour filed reads as its owner's own"
        );
        let later = 1000 + DAY + 1;
        assert!(
            !asked_lately(&ledger, "T6E7X6", later) && ledger.iter().all(|e| e.open),
            "the stand-in isn't an open ask past the day asked_lately reads"
        );
        let again = ask_claims(&mut ledger, read, "2026-11-27", later, true);
        assert!(
            again.is_empty(),
            "a claim whose ask was still open was asked again: {again:?}"
        );
        let mut fresh = Vec::new();
        let off = ask_claims(&mut fresh, read, "2026-11-26", 1000, false);
        assert!(
            off.is_empty() && fresh.is_empty(),
            "switched off, a sender was asked or an ask filed: {off:?}"
        );
    }

    /// The first hour finds a day's backlog, so it asks at most
    /// [`RULED_HOURLY`] senders, the oldest claims first, and the rest in
    /// the hours after, rather than waking every one at once.
    #[test]
    fn an_hour_asks_only_so_many_senders_the_oldest_first() {
        let mut claims = measure(ruled::KEY, Class::Cells, 8.0, Some(0.0));
        claims.behind = (0..8)
            .map(|n| format!("[0000000{n}] Joel wants it. · SENDER{}", 7 - n))
            .collect();
        // Named against the claims' order, so asking by name rather than
        // by age asks the wrong ones; sorted, since the order told isn't
        // what's tested.
        let senders = |told: Vec<(String, String)>| -> Vec<String> {
            let mut to: Vec<String> = told
                .into_iter()
                .filter(|(_, text)| text.contains("a rule or wish of Joel's"))
                .map(|(to, _)| to)
                .collect();
            to.sort();
            to
        };
        let mut ledger = Vec::new();
        let first = file_all(
            &mut ledger,
            std::slice::from_ref(&claims),
            "2026-11-26",
            1000,
        );
        assert_eq!(
            senders(first),
            (8 - RULED_HOURLY..8)
                .map(|n| format!("SENDER{n}"))
                .collect::<Vec<_>>(),
            "an hour asked more senders than its cap, or not the oldest claims' first"
        );
        let next = file_all(&mut ledger, &[claims], "2026-11-26", 4600);
        assert_eq!(
            senders(next),
            ["SENDER0", "SENDER1"],
            "the senders past the first hour's cap weren't asked in the next"
        );
    }

    /// A second run in the same hour, the timer's and one by hand, finds
    /// the first's asks in the ledger and asks only what is left of the
    /// cap; the next hour's run, though a little early, asks a full cap.
    #[test]
    fn a_second_run_in_the_hour_asks_no_senders_past_the_cap() {
        let mut claims = measure(ruled::KEY, Class::Cells, 8.0, Some(0.0));
        claims.behind = (0..8)
            .map(|n| format!("[0000000{n}] Joel wants it. · SENDER{n}"))
            .collect();
        let mut ledger = Vec::new();
        let read = std::slice::from_ref(&claims);
        let first = file_all(&mut ledger, read, "2026-11-26", 1000);
        let again = file_all(&mut ledger, read, "2026-11-26", 1000 + 1800);
        assert_eq!(
            (first.len(), again.len()),
            (RULED_HOURLY, 0),
            "a second run in the hour asked more senders than the first left of the cap"
        );
        let next = file_all(&mut ledger, read, "2026-11-26", 1000 + 3600 - 30);
        assert_eq!(
            next.len(),
            8 - RULED_HOURLY,
            "the next hour's run, started a little early, counted the last hour's asks \
             against its cap"
        );
    }

    /// Each claim is asked under a key of its own, so the hour forgets
    /// the asks closed and last sent more than a day ago, which no hour
    /// reads again, and keeps every other entry, a closed miss's included.
    #[test]
    fn the_hour_forgets_closed_claims_asks_a_day_old_and_nothing_else() {
        let mut claims = measure(ruled::KEY, Class::Cells, 2.0, Some(0.0));
        claims.behind = vec![
            "[0000000a] Joel wants it. · T6E7X6".to_owned(),
            "[0000000b] Joel wants it. · 5UTLKM".to_owned(),
        ];
        let mut misses = measure("misses", Class::Miss, 1.0, Some(0.0));
        misses.behind = vec!["the map had no network · KNURBN".to_owned()];
        let mut ledger = Vec::new();
        let both = [claims.clone(), misses.clone()];
        file_all(&mut ledger, &both, "2026-11-26", 1000);
        claims.behind.remove(0);
        misses.behind.clear();
        misses.now = 0.0;
        let settled = [claims.clone(), misses.clone()];
        file_all(&mut ledger, &settled, "2026-11-26", 2000);
        let kept = |ledger: &[Entry]| -> Vec<(String, bool)> {
            ledger.iter().map(|e| (e.key.clone(), e.open)).collect()
        };
        let (miss, answered, open) = (
            ("hour:miss:the map had no network".to_owned(), false),
            (format!("hour:{}:T6E7X6:0000000a", ruled::KEY), false),
            (format!("hour:{}:5UTLKM:0000000b", ruled::KEY), true),
        );
        let within = [claims.clone(), misses.clone()];
        file_all(&mut ledger, &within, "2026-11-27", 1000 + DAY - 1);
        assert_eq!(
            kept(&ledger),
            [miss.clone(), answered, open],
            "an ask was forgotten within the day of its sending, which holds its sender's next"
        );
        claims.behind.clear();
        let gone = [claims, misses];
        file_all(&mut ledger, &gone, "2026-11-27", 1000 + DAY + 1);
        assert_eq!(
            kept(&ledger),
            [miss],
            "a closed ask a day old was kept for good, or another kind of entry was dropped"
        );
    }

    /// The hour keeps its asked owners' lines by their places in the ledger
    /// as it was read, so filing never drops a line, a spent ask's
    /// included: only the claims' asking, after that keep, forgets one.
    #[test]
    fn filing_keeps_every_line_in_its_place_and_only_the_claims_asking_forgets() {
        let mut claims = measure(ruled::KEY, Class::Cells, 1.0, Some(0.0));
        claims.behind = vec!["[0000000a] Joel wants it. · T6E7X6".to_owned()];
        let mut misses = measure("misses", Class::Miss, 1.0, Some(0.0));
        misses.behind = vec!["the map had no network · KNURBN".to_owned()];
        let mut ledger = Vec::new();
        file_all(
            &mut ledger,
            &[claims.clone(), misses.clone()],
            "2026-11-26",
            1000,
        );
        claims.behind.clear();
        claims.now = 0.0;
        misses.behind.clear();
        misses.now = 0.0;
        let answered = [claims, misses];
        file_all(&mut ledger, &answered, "2026-11-26", 2000);
        let keys =
            |ledger: &[Entry]| -> Vec<String> { ledger.iter().map(|e| e.key.clone()).collect() };
        let before = keys(&ledger);
        let later = 1000 + DAY + 1;
        file(&mut ledger, &answered, "2026-11-27", later);
        assert_eq!(
            keys(&ledger).get(..before.len()),
            Some(before.as_slice()),
            "filing dropped or moved a line, so the lines kept by place would be the wrong ones"
        );
        ask_claims(&mut ledger, &answered, "2026-11-27", later, true);
        assert_eq!(
            keys(&ledger),
            ["hour:miss:the map had no network"],
            "the claims' asking kept a spent ask, or dropped another kind of line"
        );
    }

    #[test]
    fn an_ask_unproven_goes_to_its_cell_whatever_leads_and_closes_once_its_line_is_gone() {
        let card = "don't show the card, asked 2026-11-26T09:00:00Z";
        let map = "fix the map, asked 2026-11-26T08:00:00Z";
        let mut unproven = measure(unproven::KEY, Class::Functional, 2.0, Some(0.0));
        unproven.behind = vec![
            format!("{card}; its probe hasn't run since it landed · 1JQPPC"),
            format!("{map}; its probe failed · Y2YBTS"),
        ];
        let miss = measure("misses", Class::Miss, 1.0, Some(0.0));
        let mut ledger = Vec::new();
        let told = file(&mut ledger, &[miss, unproven.clone()], "2026-11-26", 1000);
        let card_told = told
            .iter()
            .find(|(to, _)| to == "1JQPPC")
            .map(|(_, text)| text.as_str())
            .unwrap_or_default();
        assert!(
            card_told.contains(&format!(
                "yours: {card}; its probe hasn't run since it landed."
            )),
            "the cell wasn't told which ask was theirs, while a miss led: {told:?}"
        );
        assert!(
            card_told.contains(&format!(
                "`cadence owe --done 'hour:{}:1JQPPC:don'\\''t show the card, asked \
                 2026-11-26T09:00:00Z' WHY`",
                unproven::KEY
            )),
            "the cell wasn't told how to close it: {card_told}"
        );
        assert!(
            told.iter().any(|(to, _)| to == "Y2YBTS"),
            "each ask's cell wasn't asked apart: {told:?}"
        );
        let mut unread = unproven.clone();
        unread.behind.clear();
        unread.target = None;
        file(&mut ledger, &[unread], "2026-11-26", 4600);
        assert!(
            ledger.iter().all(|e| e.open),
            "an ask closed while the measure went unjudged"
        );
        // Its probe ran and failed: the same ask, its state moved on.
        unproven.behind[0] = format!("{card}; its probe failed after switch 1200 · 1JQPPC");
        unproven.behind.remove(1);
        unproven.now = 1.0;
        let told = file(
            &mut ledger,
            std::slice::from_ref(&unproven),
            "2026-11-26",
            8200,
        );
        assert!(
            told.is_empty(),
            "an ask whose state moved was asked again: {told:?}"
        );
        let open: Vec<&str> = ledger
            .iter()
            .filter(|e| e.open)
            .map(|e| e.key.as_str())
            .collect();
        assert_eq!(
            open,
            [format!("hour:{}:1JQPPC:{card}", unproven::KEY)],
            "an ask closed while its line stood, or stayed open once it was gone"
        );
    }

    #[test]
    fn a_cells_close_with_its_why_holds_while_its_line_stands_and_no_longer() {
        let card = "show the card, asked 2026-11-26T09:00:00Z";
        let key = format!("hour:{}:1JQPPC:{card}", unproven::KEY);
        let failed = format!("{card}; its probe failed · 1JQPPC");
        let other = "fix the map, asked 2026-11-26T08:00:00Z; its probe failed · Y2YBTS";
        let with = |lines: &[&str]| {
            let mut m = measure(unproven::KEY, Class::Functional, 1.0, Some(0.0));
            m.behind = lines.iter().map(|&line| line.to_owned()).collect();
            m.now = f64::from(u32::try_from(lines.len()).unwrap_or(u32::MAX));
            m
        };
        let asked = |told: &[(String, String)]| told.iter().any(|(to, _)| to == "1JQPPC");
        let mut ledger = Vec::new();
        let hour = |ledger: &mut Vec<Entry>, lines: &[&str], at: i64| {
            file(ledger, &[with(lines)], "2026-11-26", at)
        };
        assert!(
            asked(&hour(&mut ledger, &[&failed], 1000)),
            "it wasn't asked"
        );
        // A bare close says no why, so holds nothing.
        let bare = owe::done(&mut ledger, &key, None, 2000).map_err(|f| f.exit);
        assert!(bare.is_ok(), "its cell couldn't close it: {bare:?}");
        assert!(
            asked(&hour(&mut ledger, &[&failed], 4600)),
            "a bare close held it"
        );
        // Closed with its why, it holds while its line says the same,
        // whatever other asks do to the figure.
        let why = owe::done(&mut ledger, &key, Some("needs his login"), 5000);
        assert!(
            why.is_ok(),
            "its cell couldn't close it: {:?}",
            why.err().map(|f| f.exit)
        );
        let told = hour(&mut ledger, &[&failed, other], 8200);
        assert!(
            !asked(&told),
            "a close with its why was asked again: {told:?}"
        );
        // Its state moves, so it is asked again.
        let moved = format!("{card}; its probe failed after switch 1201 · 1JQPPC");
        assert!(
            asked(&hour(&mut ledger, &[&moved], 11800)),
            "a close held once its state moved"
        );
        // Closed again with its why, then its probe passes and the same
        // failure comes back: what it said no longer holds.
        let again = owe::done(&mut ledger, &key, Some("needs his login"), 12000);
        assert!(again.is_ok(), "its cell couldn't close it again");
        hour(&mut ledger, &[other], 15400);
        let told = hour(&mut ledger, &[&moved], 19000);
        assert!(
            asked(&told),
            "a cell's close held through a pass, so the same failure went unasked: {told:?}"
        );
        // Closed by the hour as its line went, a why given after holds
        // nothing, so the same failure coming back is asked.
        hour(&mut ledger, &[other], 22600);
        let late = owe::done(&mut ledger, &key, Some("needs his login"), 23000).map_err(|f| f.exit);
        assert!(
            late.as_ref()
                .is_ok_and(|said| said.contains("nothing is held")),
            "a why given after the hour closed it was taken as a hold: {late:?}"
        );
        assert!(
            asked(&hour(&mut ledger, &[&moved], 26200)),
            "a why given after a pass held the same failure after it"
        );
    }

    #[test]
    fn a_why_given_after_a_bare_close_or_a_quiet_move_holds_what_the_line_says_now() {
        let card = "show the card, asked 2026-11-26T09:00:00Z";
        let key = format!("hour:{}:1JQPPC:{card}", unproven::KEY);
        let unrun = format!("{card}; its probe hasn't run since it landed · 1JQPPC");
        let failed = format!("{card}; its probe failed after switch 1200 · 1JQPPC");
        let hour = |ledger: &mut Vec<Entry>, line: &str, at: i64| {
            let mut m = measure(unproven::KEY, Class::Functional, 1.0, Some(0.0));
            m.behind = vec![line.to_owned()];
            file(ledger, &[m], "2026-11-26", at)
        };
        let mut ledger = Vec::new();
        assert_eq!(hour(&mut ledger, &unrun, 1000).len(), 1, "it wasn't asked");
        // Its state moves while open, unsaid; a why then holds the state
        // its line says now.
        assert!(
            hour(&mut ledger, &failed, 4600).is_empty(),
            "a move while open asked again"
        );
        // A bare close isn't told it's done, and a why after it, before
        // the next hour, is taken.
        let bare = owe::done(&mut ledger, &key, None, 5000).map_err(|f| f.exit);
        assert!(
            bare.as_ref()
                .is_ok_and(|said| said.contains("asked again next hour")),
            "a bare close was told it's done: {bare:?}"
        );
        let again = owe::done(&mut ledger, &key, None, 5050).map_err(|f| f.exit);
        assert!(
            again
                .as_ref()
                .is_ok_and(|said| said.contains("asked again next hour")),
            "a bare close again was refused as unfiled: {again:?}"
        );
        let why = owe::done(&mut ledger, &key, Some("needs his login"), 5100).map_err(|f| f.exit);
        assert!(
            why.as_ref().is_ok_and(|said| said.contains("now held by")),
            "a why after a bare close was dropped: {why:?}"
        );
        let told = hour(&mut ledger, &failed, 8200);
        assert!(
            told.is_empty(),
            "a why on the state its line says was asked again: {told:?}"
        );
        // Restated while it holds, its why is taken again, not refused.
        let restated = owe::done(
            &mut ledger,
            &key,
            Some("needs his login and a switch"),
            8300,
        )
        .map_err(|f| f.exit);
        assert!(
            restated
                .as_ref()
                .is_ok_and(|said| said.contains("now held by")),
            "a restated why was refused as though its line had gone: {restated:?}"
        );
    }

    #[test]
    fn an_ask_only_cadences_sight_holds_isnt_put_to_its_cell_nor_lets_go_of_one_put() {
        let card = "show the card, asked 2026-11-26T09:00:00Z";
        let key = format!("hour:{}:1JQPPC:{card}", unproven::KEY);
        // A card holding only a line cadence can't judge reads unjudged, as
        // the measure has it.
        let hour = |ledger: &mut Vec<Entry>, state: &str, at: i64| {
            let line = format!("{card}; its probe {state} · 1JQPPC");
            let judged = !unproven::blind(&line);
            let (now, target) = if judged {
                (1.0, Some(0.0))
            } else {
                (0.0, None)
            };
            let mut m = measure(unproven::KEY, Class::Functional, now, target);
            if !judged {
                m.says = "his asks (cadence can't tell whether 1 of them are live)".to_owned();
            }
            assert_eq!(
                unproven::sightless(&m),
                !judged,
                "the stand-in isn't as unproven has it"
            );
            m.behind = vec![line];
            file(ledger, &[m], "2026-11-26", at)
        };
        let mut ledger = Vec::new();
        let blind = format!("hasn't run since it landed{}", unproven::BLIND);
        assert!(
            hour(&mut ledger, &blind, 1000).is_empty(),
            "what only the hour can mend was put to the cell"
        );
        let failed = "failed after switch 1200";
        assert_eq!(
            hour(&mut ledger, failed, 4600).len(),
            1,
            "a failure on what carries it wasn't put to the cell"
        );
        // What cadence can't see for an hour hasn't passed, so the ask stands.
        hour(&mut ledger, &blind, 8200);
        assert!(
            ledger.iter().any(|e| e.open && e.key == key),
            "the cell's ask was let go while only the hour's sight held its line"
        );
        // Nor is the why its cell gave let go by a blind hour.
        let why = owe::done(&mut ledger, &key, Some("needs his login"), 9000).map_err(|f| f.exit);
        assert!(why.is_ok(), "its cell couldn't close it: {why:?}");
        // The hour takes the why, then a blind hour comes, so what holds it
        // after is the why as the hour took it.
        let told = hour(&mut ledger, failed, 10000);
        assert!(
            told.is_empty(),
            "the why its cell gave wasn't taken: {told:?}"
        );
        hour(&mut ledger, &blind, 11800);
        let told = hour(&mut ledger, failed, 15400);
        assert!(
            told.is_empty(),
            "an hour cadence couldn't see dropped the why its cell gave: {told:?}"
        );
        // A failure on what carries it is the cell's, though cadence can't
        // tell what runs now.
        let though = "failed after switch 1201, though cadence can't tell whether the switch \
                      running now carries it";
        assert_eq!(
            hour(&mut ledger, though, 19000).len(),
            1,
            "a failure on what carries it wasn't put to the cell, as cadence can't see what runs"
        );
    }

    #[test]
    fn an_ask_whose_line_went_blind_stays_its_cells_reads_as_it_stands_and_isnt_due() {
        let card = "show the card, asked 2026-11-26T09:00:00Z";
        let key = format!("hour:{}:1JQPPC:{card}", unproven::KEY);
        // Another cell's line beside it keeps the card judged.
        let other = "fix the bar, asked 2026-11-26T10:00:00Z; its probe failed · B";
        let hour = |ledger: &mut Vec<Entry>, state: &str, at: i64| {
            let mut m = measure(unproven::KEY, Class::Functional, 1.0, Some(0.0));
            m.behind = vec![
                format!("{card}; its probe {state} · 1JQPPC"),
                other.to_owned(),
            ];
            file(ledger, &[m], "2026-11-26", at)
        };
        let mut ledger = Vec::new();
        assert_eq!(
            hour(&mut ledger, "failed after switch 1200", 1000).len(),
            2,
            "both cells weren't asked"
        );
        let blind = format!("passed on a switch cadence can't judge{}", unproven::BLIND);
        let later = 1000 + 2 * DAY;
        hour(&mut ledger, &blind, later);
        let own = ledger.iter().find(|e| e.key == key);
        assert!(
            own.is_some_and(|e| e.open && e.due > later && e.words.ends_with(&blind)),
            "a cell's ask whose line only the hour's sight held was let go, went due on the \
             cell, or kept the words it was filed with: {own:?}"
        );
        let theirs = ledger.iter().find(|e| e.key != key);
        assert!(
            theirs.is_some_and(|e| e.open && e.due < later),
            "a line cadence can judge stopped going due: {theirs:?}"
        );
    }

    #[test]
    fn an_ask_passed_beside_one_only_cadences_sight_holds_closes_and_the_blind_one_waits() {
        let card = "show the card, asked 2026-11-26T09:00:00Z";
        let bar = "fix the bar, asked 2026-11-26T10:00:00Z";
        let blind = format!("passed on a switch cadence can't judge{}", unproven::BLIND);
        let key = |ask: &str, cell: &str| format!("hour:{}:{cell}:{ask}", unproven::KEY);
        let mut both = measure(unproven::KEY, Class::Functional, 2.0, Some(0.0));
        both.behind = vec![
            format!("{card}; its probe failed · 1JQPPC"),
            format!("{bar}; its probe failed · B"),
        ];
        let mut ledger = Vec::new();
        let told = file(&mut ledger, &[both], "2026-11-26", 1000);
        assert_eq!(told.len(), 2, "both cells weren't asked: {told:?}");
        // The card's probe passes, while only cadence's sight holds the
        // bar's line, so the card goes unjudged, as `unproven` says it.
        let mut left = measure(unproven::KEY, Class::Functional, 0.0, None);
        left.says = "his asks (cadence can't tell whether 1 of them are live)".to_owned();
        left.behind = vec![format!("{bar}; its probe {blind} · B")];
        assert!(unproven::sightless(&left), "the stand-in isn't sightless");
        file(&mut ledger, &[left.clone()], "2026-11-26", 4600);
        let card_entry = ledger.iter().find(|e| e.key == key(card, "1JQPPC"));
        assert!(
            card_entry.is_some_and(|e| !e.open),
            "an ask proven beside a blind line stayed open on its cell: {card_entry:?}"
        );
        // The blind one's clock stops for the time it can't be seen,
        // however long, but not for the time before.
        file(&mut ledger, &[left.clone()], "2026-11-26", 4600 + 2 * DAY);
        let bar_entry = ledger.iter().find(|e| e.key == key(bar, "B"));
        assert!(
            bar_entry.is_some_and(|e| e.open && e.due == 1000 + DAY + 2 * DAY + 3600),
            "a blind ask's clock ran on, or stopped for more than it was blind: {bar_entry:?}"
        );
        // One already late keeps the date the hubs were told.
        let due = bar_entry.map(|e| e.due);
        for e in ledger.iter_mut().filter(|e| e.key == key(bar, "B")) {
            e.late = true;
        }
        file(&mut ledger, &[left], "2026-11-26", 4600 + 3 * DAY);
        let late = ledger.iter().find(|e| e.key == key(bar, "B"));
        assert_eq!(
            late.map(|e| (e.late, e.due)),
            due.map(|due| (true, due)),
            "a late ask's date moved while it was blind, unsaid: {late:?}"
        );
    }

    #[test]
    fn the_measures_own_line_goes_to_its_cell_waits_out_an_unread_day_and_closes_on_a_pass() {
        let now = "2026-11-26T12:00:00Z"
            .parse::<jiff::Timestamp>()
            .expect("a time")
            .as_second();
        let asks = r#"{"id":"card","at":"2026-11-25T09:00:00Z","words":"show the card",
            "owner":"J7XHQN","answers":"1JQPPC","landed":"2026-11-26T09:00:00Z",
            "probe":{"cmd":"true"}}"#
            .replace('\n', "");
        let run = |passed: bool, at: &str| {
            format!(r#"{{"ask":"card","at":"{at}","passed":{passed},"switch":1200}}"#)
        };
        let hour = |probes: Result<&str, &str>, at: i64| {
            unproven::unproven(&asks, probes, Ok(""), &|_, _, _| Some(true), at)
        };
        let mut ledger = Vec::new();
        let failed = run(false, "2026-11-26T11:00:00Z");
        let told = file(&mut ledger, &[hour(Ok(&failed), now)], "2026-11-26", now);
        assert!(
            told.iter().any(|(to, _)| to == "1JQPPC"),
            "the measure's own line wasn't put to its cell: {told:?}"
        );
        // A day its runs can't be read is the keeper's, so the cell's clock
        // stops through it.
        let due = ledger.iter().find(|e| e.open).map(|e| e.due);
        let unread = hour(Err("line 3 won't parse"), now + DAY);
        file(&mut ledger, &[unread], "2026-11-27", now + DAY);
        let open = ledger.iter().find(|e| e.open);
        assert_eq!(
            open.map(|e| e.due),
            due.map(|due| due + DAY),
            "an unread day ran the cell's clock, or let its ask go: {open:?}"
        );
        let passed = format!("{failed}\n{}", run(true, "2026-11-27T11:30:00Z"));
        file(
            &mut ledger,
            &[hour(Ok(&passed), now + DAY + 3600)],
            "2026-11-27",
            now + DAY + 3600,
        );
        assert!(
            ledger.iter().all(|e| !e.open),
            "an ask whose probe passed stayed open on its cell: {ledger:?}"
        );
    }

    #[test]
    fn a_why_given_after_its_cell_ran_the_probe_holds_the_state_the_run_left() {
        let card = "show the card, asked 2026-11-26T09:00:00Z";
        let key = format!("hour:{}:1JQPPC:{card}", unproven::KEY);
        let hour = |ledger: &mut Vec<Entry>, state: &str, at: i64| {
            let mut m = measure(unproven::KEY, Class::Functional, 1.0, Some(0.0));
            m.behind = vec![format!("{card}; its probe {state} · 1JQPPC")];
            file(ledger, &[m], "2026-11-26", at)
        };
        let mut ledger = Vec::new();
        let unrun = "hasn't run since it landed";
        assert_eq!(hour(&mut ledger, unrun, 1000).len(), 1, "it wasn't asked");
        // Its cell runs the probe, which fails, then says why before the
        // next hour reads the failure, in a why holding a line break and
        // an escape no terminal may be shown.
        let why =
            owe::done(&mut ledger, &key, Some("needs his\nlogin\u{1b}"), 2000).map_err(|f| f.exit);
        assert!(why.is_ok(), "its cell couldn't close it: {why:?}");
        let failed = "failed after switch 1200";
        let told = hour(&mut ledger, failed, 4600);
        assert!(
            told.is_empty(),
            "a why given after its own run was asked again: {told:?}"
        );
        // A bare close of it now changes nothing, and says so.
        let bare = owe::done(&mut ledger, &key, None, 5000).map_err(|f| f.exit);
        assert!(
            bare.as_ref()
                .is_ok_and(|said| said.contains("is held by needs his login;")),
            "a bare close of a held ask was refused, said otherwise or showed its why raw: \
             {bare:?}"
        );
        assert!(
            hour(&mut ledger, failed, 8200).is_empty(),
            "a held ask was asked again while its line stood"
        );
        // Another cell's ask beside it is that cell's, and asks only it.
        let mut both = measure(unproven::KEY, Class::Functional, 2.0, Some(0.0));
        both.behind = vec![
            format!("{card}; its probe {failed} · 1JQPPC"),
            "run the gate, asked 2026-11-26T10:00:00Z; its probe failed · 80ECO2".to_owned(),
        ];
        let told = file(&mut ledger, &[both], "2026-11-26", 9000);
        assert_eq!(
            told.iter().map(|(to, _)| to.as_str()).collect::<Vec<_>>(),
            ["80ECO2"],
            "a held ask was asked again beside another's"
        );
        assert_eq!(
            hour(&mut ledger, "failed after switch 1201", 11800).len(),
            1,
            "a move after the why was taken was held too"
        );
    }

    #[test]
    fn a_why_holds_through_cadences_note_that_it_cant_tell_what_runs_now() {
        let card = "show the card, asked 2026-11-26T09:00:00Z";
        let key = format!("hour:{}:1JQPPC:{card}", unproven::KEY);
        let hour = |ledger: &mut Vec<Entry>, state: &str, at: i64| {
            let mut m = measure(unproven::KEY, Class::Functional, 1.0, Some(0.0));
            m.behind = vec![format!("{card}; its probe {state} · 1JQPPC")];
            file(ledger, &[m], "2026-11-26", at)
        };
        let mut ledger = Vec::new();
        let failed = "failed after switch 6";
        assert_eq!(hour(&mut ledger, failed, 1000).len(), 1, "it wasn't asked");
        let why = owe::done(&mut ledger, &key, Some("needs his login"), 2000).map_err(|f| f.exit);
        assert!(why.is_ok(), "its cell couldn't close it: {why:?}");
        // Cadence loses sight of what runs, then has it back, then loses it
        // again: the state its why was given on never moved.
        let though = format!("{failed}{}", unproven::THOUGH);
        let told = [
            hour(&mut ledger, &though, 4600),
            hour(&mut ledger, failed, 8200),
            hour(&mut ledger, &though, 11800),
        ];
        assert!(
            told.iter().all(Vec::is_empty),
            "cadence's note on what runs moved the state its cell's why was given on: {told:?}"
        );
        let own = ledger.iter().find(|e| e.key == key);
        assert!(
            own.is_some_and(|e| !e.open && e.fixed.as_deref() == Some("needs his login")),
            "the why its cell gave wasn't kept: {own:?}"
        );
    }

    #[test]
    fn a_judged_hour_between_filing_and_a_blind_one_leaves_only_the_blind_time_added() {
        let card = "show the card, asked 2026-11-26T09:00:00Z";
        let key = format!("hour:{}:1JQPPC:{card}", unproven::KEY);
        // Another cell's line beside it keeps the card judged.
        let other = "fix the bar, asked 2026-11-26T10:00:00Z; its probe failed · B";
        let hour = |ledger: &mut Vec<Entry>, state: &str, at: i64| {
            let mut m = measure(unproven::KEY, Class::Functional, 2.0, Some(0.0));
            m.behind = vec![
                format!("{card}; its probe {state} · 1JQPPC"),
                other.to_owned(),
            ];
            file(ledger, &[m], "2026-11-26", at)
        };
        let mut ledger = Vec::new();
        let failed = "failed after switch 1200";
        assert_eq!(
            hour(&mut ledger, failed, 1000).len(),
            2,
            "both cells weren't asked"
        );
        hour(&mut ledger, failed, 4600);
        let blind = format!("passed on a switch cadence can't judge{}", unproven::BLIND);
        hour(&mut ledger, &blind, 8200);
        let own = ledger.iter().find(|e| e.key == key);
        assert_eq!(
            own.map(|e| (e.open, e.due)),
            Some((true, 1000 + DAY + 3600)),
            "its clock stopped for more than the blind hour, or not for it: {own:?}"
        );
    }

    #[test]
    fn a_sightless_measure_of_an_asks_list_not_read_whole_keeps_every_open_ask_open() {
        let card = "show the card, asked 2026-11-26T09:00:00Z";
        let bar = "fix the bar, asked 2026-11-26T10:00:00Z";
        let mut both = measure(unproven::KEY, Class::Functional, 2.0, Some(0.0));
        both.behind = vec![
            format!("{card}; its probe failed · 1JQPPC"),
            format!("{bar}; its probe failed · B"),
        ];
        let mut ledger = Vec::new();
        assert_eq!(
            file(&mut ledger, &[both], "2026-11-26", 1000).len(),
            2,
            "both cells weren't asked"
        );
        // The card's line is gone and only cadence's sight holds the bar's,
        // but the list wasn't read whole, so a line gone isn't known gone.
        let mut left = measure(unproven::KEY, Class::Functional, 0.0, None);
        left.says = "his asks (cadence can't tell whether 1 of them are live)".to_owned();
        let blind = format!("passed on a switch cadence can't judge{}", unproven::BLIND);
        left.behind = vec![format!("{bar}; its probe {blind} · B")];
        assert!(unproven::sightless(&left), "the stand-in isn't sightless");
        let mut all = [left];
        super::super::ledger::unless_whole(&mut all, Some("it holds 3 asks"));
        assert!(
            !unproven::sightless(&all[0]),
            "a measure of a list not read whole read as knowing which lines are gone: {}",
            all[0].says
        );
        file(&mut ledger, &all, "2026-11-26", 4600);
        let open: Vec<&str> = ledger
            .iter()
            .filter(|e| e.open)
            .map(|e| e.key.as_str())
            .collect();
        assert_eq!(
            open.len(),
            2,
            "an ask was let go while the asks list couldn't be read whole: {ledger:?}"
        );
    }

    #[test]
    fn lines_left_to_no_keeper_are_asked_of_no_one() {
        let keeper = unproven::KEEPER;
        let mut probes = measure(unproven::KEY, Class::Functional, 3.0, Some(0.0));
        probes.owner = keeper.to_owned();
        probes.behind = vec![format!("{}; 2 of them · {keeper}", unproven::UNNAMED)];
        let mut idle = measure("cells-idle", Class::Cells, 2.0, Some(0.0));
        idle.owner = "Y2YBTS".to_owned();
        let mut ledger = Vec::new();
        let told = file(&mut ledger, &[probes, idle], "2026-11-29", 1000);
        assert_eq!(
            told.iter().map(|(to, _)| to.as_str()).collect::<Vec<_>>(),
            ["Y2YBTS"],
            "a line left to no keeper was asked of someone, or an owner's own wasn't"
        );
        assert!(
            ledger.iter().all(|e| e.owner.as_deref() != Some(keeper)),
            "a line left to no keeper was filed as owed: {ledger:?}"
        );
    }

    #[test]
    fn the_weeks_asks_naming_no_probe_are_their_keepers_to_write_once_while_any_is_left() {
        let mut unproven = measure(unproven::KEY, Class::Functional, 3.0, Some(0.0));
        // Nobody keeps the list since 29 November, so a cell keeping it
        // again stands in for its keeper.
        let keeper = "PROBES";
        unproven.behind = vec![
            format!("{}; 2 of them · {keeper}", unproven::UNNAMED),
            format!("9 older than a week, left to the probes' backfill · {keeper}"),
        ];
        let mut ledger = Vec::new();
        let told = file(
            &mut ledger,
            std::slice::from_ref(&unproven),
            "2026-11-26",
            1000,
        );
        assert_eq!(
            told.iter()
                .map(|(to, text)| {
                    let close = format!(
                        "`cadence owe --done 'hour:{}:{keeper}:{}' WHY`",
                        unproven::KEY,
                        unproven::UNNAMED
                    );
                    (
                        to.as_str(),
                        text.contains("write probes for") && text.contains(&close),
                    )
                })
                .collect::<Vec<_>>(),
            [(keeper, true)],
            "the keeper wasn't asked to write the probes once, or the backfill was filed"
        );
        let mut hour = |count: u32, at: i64| {
            unproven.behind[0] = format!("{}; {count} of them · {keeper}", unproven::UNNAMED);
            file(
                &mut ledger,
                std::slice::from_ref(&unproven),
                "2026-11-26",
                at,
            )
        };
        let told = hour(3, 4600);
        assert!(told.is_empty(), "a count moving asked again: {told:?}");
        let key = format!("hour:{}:{keeper}:{}", unproven::KEY, unproven::UNNAMED);
        let why = owe::done(&mut ledger, &key, Some("the list has none"), 5000);
        assert!(why.is_ok(), "its keeper couldn't say why");
        // Falling, as a probe is written or an ask leaves the week, it
        // holds, and so does growing back to what its why was given
        // against; only a count grown past that is news.
        let mut hour = |count: u32, at: i64| {
            unproven.behind[0] = format!("{}; {count} of them · {keeper}", unproven::UNNAMED);
            file(
                &mut ledger,
                std::slice::from_ref(&unproven),
                "2026-11-26",
                at,
            )
        };
        assert!(hour(2, 8200).is_empty(), "its why wasn't taken");
        assert!(hour(1, 11800).is_empty(), "a count falling asked again");
        assert!(
            hour(3, 15400).is_empty(),
            "a count back at what its why was given against asked again"
        );
        assert_eq!(
            hour(4, 19000).len(),
            1,
            "a count grown past what its why was given against wasn't asked"
        );
        unproven.behind.remove(0);
        file(&mut ledger, &[unproven], "2026-11-26", 22600);
        assert!(
            ledger.iter().all(|e| !e.open),
            "the ask stayed open once every probe was written"
        );
    }

    #[test]
    fn each_miss_of_joels_goes_to_its_own_owner_and_closes_once_its_check_is_named() {
        let mut misses = measure("misses", Class::Miss, 2.0, Some(0.0));
        misses.behind = vec![
            "the map had no network · KNURBN".to_owned(),
            "History paused · RCTRF8".to_owned(),
        ];
        let mut ledger = Vec::new();
        let told = file(&mut ledger, &[misses.clone()], "2026-11-14", 1000);
        let owners: Vec<&str> = told.iter().map(|(to, _)| to.as_str()).collect();
        assert_eq!(owners, ["KNURBN", "RCTRF8"], "each its own owner");
        assert!(
            told[0].1.contains("Which check would have caught it?"),
            "{}",
            told[0].1
        );
        misses.behind.remove(1);
        misses.now = 1.0;
        assert!(
            file(&mut ledger, &[misses], "2026-11-14", 4600).is_empty(),
            "told once"
        );
        let open: Vec<&str> = ledger
            .iter()
            .filter(|e| e.open)
            .map(|e| e.key.as_str())
            .collect();
        assert_eq!(
            open,
            ["hour:miss:the map had no network"],
            "History's closed"
        );
    }

    #[test]
    fn a_miss_noted_after_its_owner_still_goes_to_that_owner() {
        let mut misses = measure("misses", Class::Miss, 2.0, Some(0.0));
        misses.behind = vec![
            "the map drew cells alone · WCJQSG, though its check map-cells still finds it"
                .to_owned(),
            "the notice stayed up · 88LQC0, though cadence couldn't read world's main to see \
             its check"
                .to_owned(),
        ];
        let told = file(&mut Vec::new(), &[misses], "2026-11-17", 1000);
        let owners: Vec<&str> = told.iter().map(|(to, _)| to.as_str()).collect();
        assert_eq!(
            owners,
            ["WCJQSG", "88LQC0"],
            "a miss's note was taken as part of its owner's address"
        );
    }

    /// An hour that couldn't read the misses ledger whole says nothing of
    /// which misses are gone, so it settles none of their findings.
    #[test]
    fn an_unread_misses_ledger_settles_no_miss_finding() {
        let mut misses = measure("misses", Class::Miss, 1.0, Some(0.0));
        misses.behind = vec![
            "the map drew cells alone · WCJQSG".to_owned(),
            "History paused · H2VYOB, though its check map-cells still finds it".to_owned(),
        ];
        let mut ledger = Vec::new();
        file(&mut ledger, &[misses], "2026-11-17", 1000);
        let unread = measure("misses", Class::Miss, 0.0, None);
        file(&mut ledger, &[unread], "2026-11-17", 2000);
        let open = ledger.iter().filter(|e| e.open).count();
        assert_eq!(
            open, 2,
            "an unread ledger settled its misses' findings: {ledger:?}"
        );
    }

    /// A measure the hour couldn't read holds a miss on the card, but the
    /// miss's owner can't move the hour's blindness, so isn't asked to.
    #[test]
    fn a_miss_held_by_a_blind_measure_is_not_put_to_its_owner() {
        let mut misses = measure("misses", Class::Miss, 1.0, Some(0.0));
        misses.behind = vec![
            "a miss with no check · H2VYOB".to_owned(),
            "the map drew cells alone · WCJQSG, though its check map-cells can't judge it yet"
                .to_owned(),
        ];
        let mut ledger = Vec::new();
        let told = file(&mut ledger, &[misses], "2026-11-17", 1000);
        let owners: Vec<&str> = told.iter().map(|(to, _)| to.as_str()).collect();
        assert_eq!(
            owners,
            ["H2VYOB"],
            "a miss held only because the hour couldn't look was put to its owner"
        );
    }

    #[test]
    fn a_miss_held_by_its_merged_check_asks_its_owner_for_no_new_check() {
        let mut misses = measure("misses", Class::Miss, 1.0, Some(0.0));
        misses.behind = vec![
            "the map drew cells alone · WCJQSG, though its check map-cells still finds it"
                .to_owned(),
        ];
        // The owner was asked for a check before it merged, and that
        // finding is still open; the hold is news to them all the same.
        let mut ledger = Vec::new();
        let mut asked = misses.clone();
        asked.behind = vec!["the map drew cells alone · WCJQSG".to_owned()];
        file(&mut ledger, &[asked], "2026-11-16", 0);
        let told = file(
            &mut ledger,
            std::slice::from_ref(&misses),
            "2026-11-17",
            1000,
        );
        let text = told.first().map_or("nothing", |(_, text)| text.as_str());
        assert!(
            !text.contains("Which check would have caught it") && text.contains("map-cells"),
            "a miss whose check merged asked its owner for a check again, or wasn't told: {text}"
        );
        let open: Vec<&str> = ledger
            .iter()
            .filter(|e| e.open)
            .map(|e| e.key.as_str())
            .collect();
        assert_eq!(
            open,
            ["hour:miss-held:the map drew cells alone"],
            "the ask for a check stayed open once it merged, or the hold wasn't filed"
        );
        let again = file(&mut ledger, &[misses], "2026-11-17", 1500);
        let still: Vec<&str> = ledger
            .iter()
            .filter(|e| e.open)
            .map(|e| e.key.as_str())
            .collect();
        assert!(
            again.is_empty() && still == ["hour:miss-held:the map drew cells alone"],
            "a hold a second hour running was closed or told again: {again:?}, open {still:?}"
        );
        let mut gone = measure("misses", Class::Miss, 1.0, Some(0.0));
        gone.behind = vec!["another miss · WCJQSG".to_owned()];
        file(&mut ledger, &[gone], "2026-11-17", 2000);
        assert!(
            ledger
                .iter()
                .all(|e| !e.open || e.key == "hour:miss:another miss"),
            "a hold its measure judged gone stayed open: {:?}",
            ledger
                .iter()
                .filter(|e| e.open)
                .map(|e| &e.key)
                .collect::<Vec<_>>()
        );
    }
}
