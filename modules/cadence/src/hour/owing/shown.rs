//! A line the hour holds to a fix shown closes once its figure is back in
//! and its owner has shown the fix, never on its figure alone: of 1,282
//! findings closed by 23 November, 1,088 closed on a figure gone quiet,
//! which shows no fix. The owner shows it with `cadence owe --done`, or
//! with a reply to the hour's question naming the change, once that change
//! runs here; a reply `None: <why>` closes it as needing none, counted
//! apart. One back a week with no word closes, counted back unexplained,
//! and a fall again reopens its own line. 1JQPPC, the loop's keeper, ruled
//! this shape on 27 November.

use std::collections::{BTreeMap, BTreeSet};

use super::{
    Class, DAY, Entry, FINDINGS, Measure, QUEUE, UNTESTED, causes, rounds, routed, to_see,
    uncarried,
};
use crate::findings::shown::{Ended, How, Live, Said, Shown, Word};
use crate::mesh::{Message, stamped_at};

#[cfg(test)]
mod tests;

/// How many days a line may be back in with no word of its fix before it
/// closes, counted back unexplained: long enough for an owner to answer,
/// short enough that the ledger can't grow for good.
const UNEXPLAINED_DAYS: i64 = 7;

/// How much of a reply a line keeps as its word, in characters.
const SAID_AT_MOST: usize = 300;

/// The lines with a rule of their own, each closing on what shows its fix
/// already: a queue on its next change, a miss and an untested miss once
/// a check merges and runs, a finding of the work system's on its owner's
/// landing note, and a class of cause held for the week once its fix is
/// named. A merge's fruitless rounds are events that age out of their
/// measure, with no fix to show. The open-work counts gone unread are
/// back the hour their sweep writes again, which is the fix itself, and
/// each stop after is asked of anew; so is the named work's file gone
/// unread, back the hour it reads.
const OWN_RULE: [&str; 9] = [
    QUEUE,
    causes::KEY,
    "miss:",
    "miss-held:",
    FINDINGS,
    UNTESTED,
    rounds::FRUITLESS,
    uncarried::UNREAD,
    to_see::named::FILE_UNREAD,
];

/// Whether the hour's line filed as `key` on `axis` closes only on a fix
/// shown: every drag and red line the hour files, but those with a rule of
/// their own and those filed for each line's owner. A line routed to its
/// owner names each cell or file it holds, which goes only once that one
/// is dealt with, so its going shows the fix; and another of theirs gone
/// red within the day is asked anew, which a line held open would stop.
#[must_use]
pub fn held_to_a_fix(key: &str, axis: &str) -> bool {
    let Some(key) = key.strip_prefix("hour:") else {
        return false;
    };
    // Whether a measure routes its lines to each owner turns on its
    // class, so the line's measure is rebuilt from its axis and read by
    // the very rule that routes it, rather than a copy of it.
    let routed = [Class::Clean, Class::Cells]
        .into_iter()
        .find(|class| class.name() == axis)
        .is_some_and(|class| {
            routed(&Measure {
                key: key.split(':').next().unwrap_or(key).to_owned(),
                class,
                says: String::new(),
                now: 0.0,
                target: None,
                owner: String::new(),
                behind: Vec::new(),
            })
        });
    !routed && !OWN_RULE.iter().any(|rule| key.starts_with(rule))
}

/// What an owner is told of how a line filed as `key` closes, naming the
/// key as `cadence owe` reads it, quoted so the shell reads all of it. A
/// switch hold's also closes, its fix named or none needed, once its hold
/// is forgotten.
pub(super) fn closes_by(key: &str) -> String {
    let done = causes::shell_quoted(key);
    let or_forgotten = if hold_holder(key).is_some() {
        format!(
            ", or, its fix named or none needed, {}",
            hold_forgotten_by()
        )
    } else {
        String::new()
    };
    format!(
        "It closes once you name its fix and it's back in{or_forgotten}: run `cadence owe \
         --done {done} 'FIX'`, or answer opening with the change that fixed it, as `core \
         #123`, or with `Fixed:` and the change, which counts once it runs here if it merged \
         after this line was filed; answer `None:` and why if it needs no fix."
    )
}

/// When a switch hold's ask, its fix named, closes on the hold forgotten,
/// as its holder is told: the first hour past `LIFTED_FOR` after its lift,
/// whichever came first of the switch carrying core past it and the first
/// hour that found its file gone, as `Hold::lifted` is; or the hour another's hold
/// file replaces it, which leaves its holder no line; in an hour that
/// reads the hold's file and the hour's kept file, as one that can't keeps
/// every holder's ask open.
#[must_use]
pub fn hold_forgotten_by() -> String {
    format!(
        "once its hold is forgotten: the first hour past {} hours after it lifted, whichever \
         came first of a switch carrying core past it and the hour that found its file gone, \
         or the hour another's hold replaces it, in an hour that can read the hold's file and \
         what the hour kept",
        crate::hour::measures::LIFTED_FOR / 3600
    )
}

/// The holder a switch hold's ask filed as `key`, with its `hour:` or
/// without, is their own, or none when `key` is no such ask.
#[must_use]
pub fn hold_holder(key: &str) -> Option<&str> {
    key.strip_prefix("hour:")
        .unwrap_or(key)
        .strip_prefix(super::HELD_BY_A_HOLD)?
        .strip_prefix(':')
}

/// The switch hold line `holder` holds among `measures`, if any.
pub(super) fn holders_line<'m>(holder: &str, measures: &'m [Measure]) -> Option<&'m Measure> {
    measures
        .iter()
        .find(|m| m.key == super::HELD_BY_A_HOLD && m.owner == holder)
}

/// The question `text` asks of the line filed as `key`, held to a fix
/// shown, told how it closes: its own sentence saying it closes by itself
/// once back in gives way to `closes_by`, since it doesn't, and the two
/// side by side told the owner both.
pub(super) fn asked_to_show(text: &str, key: &str) -> String {
    let asked = text
        .rfind(" It closes by itself once")
        .map_or(text, |at| &text[..at]);
    format!("{asked} {}", closes_by(key))
}

/// Where the figure of a line held to a fix shown stands this hour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Back {
    /// Its measure was read and is within its target.
    In,
    /// Its measure was read and is past its target again.
    Fallen,
    /// Its measure went unread, or no measure this hour carries it, which
    /// says nothing of whether it fell.
    Unread,
}

/// Where the figure of the line filed as `key` stands among `measures`:
/// back in as `back_in` says, fallen only where its measure was read and
/// is past its target, and unread otherwise, so an hour that couldn't
/// look is never taken for a fall.
pub(super) fn standing(key: &str, measures: &[Measure]) -> Back {
    if super::back_in(key, measures) {
        return Back::In;
    }
    let read_past = |m: &Measure| m.target.is_some() && m.past().is_some();
    let fallen = if let Some(holder) = hold_holder(key) {
        holders_line(holder, measures).is_some_and(read_past)
    } else {
        let key = key.strip_prefix("hour:").unwrap_or(key);
        measures.iter().any(|m| m.key == key && read_past(m))
    };
    if fallen { Back::Fallen } else { Back::Unread }
}

/// Closes `entry`, open and held to a fix shown, at the hour run on `date`
/// at `now`, in seconds, once `back` says its figure is back in and its fix
/// is shown: named with `--done`, or a change its owner's reply named
/// running here. One whose owner said it needs no fix closes too, and one
/// back `UNEXPLAINED_DAYS` with no word, each counted apart. Until then it
/// is marked back, so it goes late to nobody, and as it is open it is
/// asked nothing more. Every fall is stamped, so a fix named is judged
/// from the last. A fall while its named change waits on a switch only
/// unmarks it back. Any other fall while marked back ends its run as fallen, which
/// the day's hold on asking again passes over, so the same hour reopens
/// it, counted, due afresh and asked, since what was said of its fix
/// didn't hold; one that hour doesn't file again stays open as it was
/// before it came back ([`keep_the_unfiled_fallen`]), and a fall before
/// it came back changes nothing more. An hour
/// that couldn't read its figure leaves it as it was. A line back
/// its week, though, closes through such hours as it would back in, by
/// its word or unexplained, since no hour has read it falling: a figure
/// no longer carried would otherwise hold it open for good, late to
/// nobody and asked nothing.
pub(super) fn close(entry: &mut Entry, back: Back, date: &str, now: i64) {
    match back {
        Back::Fallen => {
            entry.shown.red_at = Some(now);
            // A change named that merged but doesn't run here yet can't
            // have shown itself, so a fall says nothing of it: the line is
            // red again, not back, and keeps its word and its filing, by
            // which the change is judged until it runs.
            if entry.shown.awaits_switch(now) {
                entry.back = None;
                return;
            }
            if entry.back.take().is_some() {
                entry.open = false;
                entry.shown.ended = Some(Ended {
                    how: How::Fell,
                    at: now,
                });
                // What was said of its fix didn't hold, so it goes, as a
                // run filed again drops it; a line kept open unfiled would
                // otherwise close fixed on the fix its fall disproved. Its
                // questions stay, so its owner can still name the real
                // fix, and `hear` takes only a reply sent after the fall.
                entry.shown.word = None;
                entry.shown.merged_at = None;
                entry.shown.merged_carried = false;
                entry.shown.fell_at = Some(now);
            }
            return;
        }
        Back::Unread if entry.back.is_none() => return,
        Back::In | Back::Unread => {}
    }
    let since = entry.back.get_or_insert_with(|| date.to_owned());
    let unexplained = days_between(since, date).is_some_and(|days| days >= UNEXPLAINED_DAYS);
    let worded = match entry.shown.word.as_ref().map(|word| &word.said) {
        Some(
            Said::Fix(_)
            | Said::Change {
                live: Live::Runs, ..
            },
        ) => Some(How::Fixed),
        Some(Said::Unneeded(_)) => Some(How::Unneeded),
        _ => None,
    };
    let how = match back {
        Back::In => worded.or(unexplained.then_some(How::Unexplained)),
        _ => unexplained.then(|| worded.unwrap_or(How::Unexplained)),
    };
    if let Some(how) = how {
        entry.open = false;
        entry.shown.ended = Some(Ended { how, at: now });
    }
}

/// Whether `entry`, open and held to a fix shown, has its fix named with
/// `--done`, or by a reply naming a change that runs here, while no
/// measure this hour, at `now`, carries it. Its figure
/// can't come back in to show the fix, so it would stay open for good, or
/// close a day on as gone with the fix its owner named left uncounted. An
/// hour that read its source shows that at once: one whose rule says what
/// it measures is gone, or whose source made other lines but not it. A
/// source that couldn't read may make nothing, or say so under a key of
/// its own, as his apps do while a call is on, so such an hour shows it
/// only once a day has passed since an hour last found the line red, or
/// since it was filed when none has: no call lasts that long, and a
/// measure no longer made never tells. A switch hold's, answered as needing
/// no fix, is taken as named once its hold is forgotten.
pub(super) fn named_and_gone(entry: &Entry, measures: &[Measure], now: i64) -> bool {
    let key = entry.key.strip_prefix("hour:").unwrap_or(&entry.key);
    // A line filed for each of its measure's owners carries the owner
    // after the measure's key.
    let carried = |m: &Measure| {
        key == m.key
            || key
                .strip_prefix(m.key.as_str())
                .is_some_and(|rest| rest.starts_with(':'))
    };
    let named = held_to_a_fix(&entry.key, &entry.axis)
        && matches!(
            entry.shown.word,
            Some(Word {
                said: Said::Fix(_)
                    | Said::Change {
                        live: Live::Runs,
                        ..
                    },
                ..
            })
        );
    // A switch hold's line is gone once its hold is forgotten, at once, and
    // as its holder is told a `None:` answer closes it, one closes then too.
    if hold_holder(key).is_some() {
        let unneeded = matches!(
            entry.shown.word,
            Some(Word {
                said: Said::Unneeded(_),
                ..
            })
        );
        return (named || unneeded) && super::hold_forgotten(entry, measures);
    }
    named
        && !measures.iter().any(carried)
        && (super::gone(key, measures)
            || super::left_by_its_source(key, entry.owner.as_deref(), measures)
            || now >= entry.shown.red_at.unwrap_or(entry.last_to) + DAY)
}

/// Keeps open each line of `ledger` that [`close`] ended on a fall at
/// `now`, in seconds, which the same hour didn't file again, as it doesn't
/// a pain while another measure leads. Such a line goes on as it was
/// before it came back, open, red and owed, rather than closed and
/// uncounted while its figure is still past its target; without the word
/// its fall dropped.
pub(super) fn keep_the_unfiled_fallen(ledger: &mut [Entry], now: i64) {
    for e in ledger
        .iter_mut()
        .filter(|e| !e.open && e.shown.fell() && e.shown.ended.is_some_and(|end| end.at == now))
    {
        e.open = true;
        e.shown.ended = None;
    }
}

/// Closes `entry` at `now`, counted as its owner's word says: fixed by the
/// fix they named, or needing none, as a switch hold's holder may answer.
pub(super) fn close_as_said(entry: &mut Entry, now: i64) {
    let how = if matches!(
        entry.shown.word,
        Some(Word {
            said: Said::Unneeded(_),
            ..
        })
    ) {
        How::Unneeded
    } else {
        How::Fixed
    };
    entry.open = false;
    entry.shown.ended = Some(Ended { how, at: now });
}

/// The days from the date `from` to the date `to`, if both read as dates.
fn days_between(from: &str, to: &str) -> Option<i64> {
    let from = from.parse::<jiff::civil::Date>().ok()?;
    let to = to.parse::<jiff::civil::Date>().ok()?;
    Some(i64::from(from.until(to).ok()?.get_days()))
}

/// The open lines held to a fix shown in `ledger`.
fn held(ledger: &[Entry]) -> impl Iterator<Item = &Entry> {
    ledger
        .iter()
        .filter(|e| e.open && super::is_asked(e) && held_to_a_fix(&e.key, &e.axis))
}

/// The ids of the questions the open lines held to a fix shown were asked
/// in, whose replies may name their fixes.
#[must_use]
pub fn asked(ledger: &[Entry]) -> BTreeSet<String> {
    held(ledger).flat_map(|e| e.asked.iter().cloned()).collect()
}

/// How far back the hour reads the questions of the lines held to a fix
/// shown, and their replies: a line waits a week back in for its owner's
/// word, and it may have been asked a week before it came back.
const HEARD_FOR: i64 = 14 * DAY;

/// From when the hour, at `now` in seconds, reads the mesh for the lines
/// held to a fix shown, in milliseconds: the oldest question any of them
/// was asked in, since a line held open is asked nothing more and its
/// owner may answer days on, but never more than `HEARD_FOR` back.
#[must_use]
pub fn heard_from(ledger: &[Entry], now: i64) -> i64 {
    let furthest = (now - HEARD_FOR) * 1000;
    held(ledger)
        .flat_map(|e| e.asked.iter())
        .filter_map(|id| stamped_at(id))
        .min()
        .unwrap_or(now * 1000)
        .max(furthest)
}

/// Who may name the fix of a line asked in one of `questions`: its owner,
/// each it was put to, and each its question went to.
#[must_use]
pub fn senders(ledger: &[Entry], questions: &[Message]) -> BTreeSet<String> {
    let mut senders: BTreeSet<String> = held(ledger)
        .flat_map(|e| e.owner.iter().chain(&e.put_to).cloned())
        .collect();
    senders.extend(questions.iter().flat_map(to_whom));
    senders
}

/// Each address `question` went to, without the mesh's `@`.
fn to_whom(question: &Message) -> impl Iterator<Item = String> + '_ {
    question
        .to
        .iter()
        .map(|to| to.strip_prefix('@').unwrap_or(to).to_owned())
}

/// Takes each of `replies` to one of the hour's `questions` as the word
/// of the fix of the line it answers, the latest word standing: the whole
/// reply where the question held one line, else the item numbered as the
/// question numbered the line. A word counts only from the line's owner,
/// whoever it was put to, or whoever its question went to; anyone else's
/// is left out, and said in the warnings returned for the hour run at
/// `now`, in seconds, only where the reply came within its last hour, since
/// each hour hears again the days of replies before. A reply stamped after
/// `now`, as by a sender's clock running ahead, is heard only once an hour
/// reaches its stamp: taken as said at `now`, each hour would say it again
/// later, and it would outstand every word after it, `--done` included.
/// A reply sent before the line last fell while back, or reopened, is
/// passed over, as that undid it, though each hour hears it again.
#[must_use]
pub fn hear(
    ledger: &mut [Entry],
    questions: &[Message],
    replies: &[Message],
    now: i64,
) -> Vec<String> {
    let mut warnings = Vec::new();
    let by_id: BTreeMap<&str, &Message> = questions.iter().map(|q| (q.id.as_str(), q)).collect();
    let mut replies: Vec<&Message> = replies.iter().collect();
    replies.sort_by_key(|reply| stamped_at(&reply.id));
    for reply in replies {
        let Some(question) = reply.re.as_deref().and_then(|re| by_id.get(re)) else {
            continue;
        };
        let at = stamped_at(&reply.id).unwrap_or_default() / 1000;
        if at > now {
            continue;
        }
        for entry in ledger.iter_mut().filter(|e| {
            e.open
                && super::is_asked(e)
                && held_to_a_fix(&e.key, &e.axis)
                && e.asked.contains(&question.id)
                && e.shown.fell_at.is_none_or(|fell| at > fell)
        }) {
            let Some(said) = item_for(&question.text, &reply.text, &reply.from, &entry.key)
                .and_then(|item| word_of(&item))
            else {
                continue;
            };
            let may = entry.owner.as_deref() == Some(reply.from.as_str())
                || entry.put_to.contains(&reply.from)
                || to_whom(question).any(|to| to == reply.from);
            if !may {
                // Each is a stranger's text, so none of it reaches the
                // terminal as a control character.
                if at >= now - 3600 {
                    warnings.push(format!(
                        "cadence: {} answered {} of {}, whose owner it isn't, so its word is \
                         left out",
                        reply.from.replace(char::is_control, "?"),
                        reply.id.replace(char::is_control, "?"),
                        entry.key.replace(char::is_control, "?")
                    ));
                }
                continue;
            }
            if entry.shown.word.as_ref().is_none_or(|word| word.at < at) {
                // A new word keeps the last one's merge until the hour judges
                // it, since an hour that can't would otherwise leave it not
                // merged, and a fall that hour would lose it. It never keeps
                // the last one's running, which closes a line as fixed on a
                // change the hour must see for itself.
                let last = entry.shown.word.as_ref().map(|w| (&w.said, w.at));
                let said = match (said, last) {
                    (
                        Said::Change { text, .. },
                        Some((
                            Said::Change {
                                live: last @ (Live::Merged | Live::Runs),
                                ..
                            },
                            last_at,
                        )),
                    ) => {
                        // A word carried as merged awaits a switch from the
                        // run's first reply that did, so a later one can't
                        // restart the wait; one judged running never awaited
                        // one, so its carry starts it, until judged (#7611's
                        // sixth round, F181). A ledger kept before the stamp
                        // holds a merged word without one, whose wait began
                        // at the word (#7611's ninth round, F252).
                        if entry.shown.merged_at.is_none() {
                            if *last == Live::Merged {
                                entry.shown.merged_at = Some(last_at);
                            } else {
                                entry.shown.merged_at = Some(at);
                                entry.shown.merged_carried = true;
                            }
                        }
                        Said::Change {
                            text,
                            live: Live::Merged,
                        }
                    }
                    (said, _) => said,
                };
                entry.shown.word = Some(Word { said, at });
            }
        }
    }
    warnings
}

/// What of `reply`, sent by `from`, answers the line filed as `key` in
/// `question`: all of it where the question held one line naming the key,
/// else the item numbered as the question numbered the line naming it.
/// A reply opening with its sender's address is read past it, and one to
/// a question of one line past the `1.` an owner may number its answer.
fn item_for(question: &str, reply: &str, from: &str, key: &str) -> Option<String> {
    let needle = flat(&causes::shell_quoted(key));
    let reply = reply
        .strip_prefix(from)
        .and_then(|rest| rest.strip_prefix(':'))
        .unwrap_or(reply)
        .trim();
    let numbered: Vec<(usize, &str)> = question
        .split("\n\n")
        .filter_map(|paragraph| {
            let (number, said) = paragraph.split_once(". ")?;
            Some((number.parse().ok()?, said))
        })
        .collect();
    if numbered.is_empty() {
        return question
            .contains(&needle)
            .then(|| unnumbered(reply).to_owned());
    }
    let (number, _) = numbered.iter().find(|(_, said)| said.contains(&needle))?;
    items(reply)
        .into_iter()
        .find(|(n, _)| n == number)
        .map(|(_, item)| item)
}

/// `reply` read past the `1.`, `1:` or `1)` it opens with, if it does.
fn unnumbered(reply: &str) -> &str {
    reply
        .strip_prefix('1')
        .and_then(|rest| rest.strip_prefix(['.', ':', ')']))
        .filter(|rest| rest.starts_with(char::is_whitespace))
        .map_or(reply, str::trim_start)
}

/// `text` with its whitespace runs made one space, as a question is sent.
fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The items of a reply answering line by line, each by the number it
/// opens with, as `2.`, `2:` or `2)`, with the lines up to the next.
fn items(reply: &str) -> Vec<(usize, String)> {
    let mut items: Vec<(usize, String)> = Vec::new();
    for line in reply.lines() {
        let opened = line.trim_start().trim_start_matches(['-', '*', ' ']);
        let digits = opened.len()
            - opened
                .trim_start_matches(|c: char| c.is_ascii_digit())
                .len();
        let rest = opened[digits..].strip_prefix(['.', ':', ')']);
        match (opened[..digits].parse::<usize>(), rest) {
            (Ok(number), Some(rest)) => items.push((number, rest.trim().to_owned())),
            _ => {
                if let Some((_, item)) = items.last_mut() {
                    item.push(' ');
                    item.push_str(line.trim());
                }
            }
        }
    }
    items
}

/// The word an item of a reply says of its line's fix: none needed, as
/// `None:` and why, or the change that fixed it, the item opening with it,
/// as `core #123`, or with `Fixed:` before it, or `Fixed` and at most one
/// joining word right before it, as "Fixed by core #123", as an owner may
/// write it. A change named anywhere else, as "went red after core #6865"
/// or "Fixed by restarting it; it went red after core #50", is the line's
/// history, not its fix, so it names none. Each keeps at most `SAID_AT_MOST` of its words,
/// rid of backticks, since an owner often quotes a change as code, and a
/// change so quoted would read as no change, here or where it runs.
fn word_of(item: &str) -> Option<Said> {
    let item = item.replace('`', "");
    let item = flat(item.trim_start_matches(['*', '_', ' ']));
    let said = |text: &str| text.trim().chars().take(SAID_AT_MOST).collect::<String>();
    if item
        .get(..5)
        .is_some_and(|opens| opens.eq_ignore_ascii_case("none:"))
    {
        return Some(Said::Unneeded(said(&item[5..])));
    }
    let fixed = item.get(..6).filter(|opens| {
        opens
            .get(..5)
            .is_some_and(|f| f.eq_ignore_ascii_case("fixed"))
    });
    let names_its_fix = match fixed.map(|opens| opens.as_bytes()[5]) {
        Some(b':') => names_a_change(&item[6..]),
        Some(b' ') => opens_with_a_change(after_joining(&item[6..])),
        _ => opens_with_a_change(&item),
    };
    names_its_fix.then(|| Said::Change {
        text: said(&item),
        live: Live::No,
    })
}

/// What follows the one word joining "Fixed" to what fixed it in `text`,
/// as "by" in "Fixed by core #123", or `text` as it is without one.
fn after_joining(text: &str) -> &str {
    let text = text.trim_start();
    match text.split_once(' ') {
        Some((word, rest))
            if JOINING
                .iter()
                .any(|j| word.trim_end_matches(':').eq_ignore_ascii_case(j)) =>
        {
            rest
        }
        _ => text,
    }
}

/// The words that may join "Fixed" to the change that fixed it.
const JOINING: &[&str] = &["by", "in", "with", "via"];

/// Whether `text` names a change anywhere, as `#` and a digit.
fn names_a_change(text: &str) -> bool {
    text.match_indices('#')
        .any(|(at, _)| text[at + 1..].starts_with(|c: char| c.is_ascii_digit()))
}

/// Whether `text` opens with a change: its repository and number, as
/// `core #123`, or the two as one word, as `core#123`.
fn opens_with_a_change(text: &str) -> bool {
    let numbered = |word: &str| {
        word.strip_prefix('#')
            .is_some_and(|number| number.starts_with(|c: char| c.is_ascii_digit()))
    };
    let mut words = text.split_whitespace();
    let first = words.next().unwrap_or_default();
    match first.split_once('#') {
        Some((repo, number)) => {
            !repo.is_empty() && number.starts_with(|c: char| c.is_ascii_digit())
        }
        None => words.next().is_some_and(numbered),
    }
}

/// When the line `entry` was first filed, in seconds: the start of its
/// first date where the machine is, since the ledger keeps only the date.
/// A date that doesn't read is taken as never, so no change counts.
fn filed_at(entry: &Entry) -> i64 {
    entry
        .first
        .parse::<jiff::civil::Date>()
        .ok()
        .and_then(|date| date.to_zoned(jiff::tz::TimeZone::system()).ok())
        .map_or(i64::MAX, |at| at.timestamp().as_second())
}

/// Each reply naming a change that an open line keeps as its word, with
/// when the line was first filed, once, for the hour to judge whether it
/// runs here: a change counts only if it merged after the line was filed,
/// since one before it can't have fixed it.
#[must_use]
pub fn changes(ledger: &[Entry]) -> Vec<(String, i64)> {
    let mut said: Vec<(String, i64)> = held(ledger)
        .filter_map(|e| match e.shown.word.as_ref()? {
            Word {
                said: Said::Change { text, .. },
                ..
            } => Some((text.clone(), filed_at(e))),
            _ => None,
        })
        .collect();
    said.sort();
    said.dedup();
    said
}

/// Marks each open line's change as `live` judges it, by its words and
/// when the line was filed; one it doesn't hold stays as it was.
pub fn judge(ledger: &mut [Entry], live: &BTreeMap<(String, i64), Live>) {
    for entry in ledger.iter_mut().filter(|e| e.open) {
        let filed = filed_at(entry);
        if let Some(Word {
            said: Said::Change { text, live: was },
            at,
        }) = entry.shown.word.as_mut()
            && let Some(now) = live.get(&(text.clone(), filed))
        {
            *was = *now;
            let at = *at;
            // Only a merged word awaits a switch: one running here never
            // did, so a later fix merged but not yet switched gets its own
            // wait (#7611's sixth round, F181).
            if *now == Live::Merged {
                merged_from(&mut entry.shown, at);
            } else if *now == Live::Runs || entry.shown.merged_carried {
                // A word running here awaits no switch, nor did one only
                // carried as merged, so the next fix merged gets its own
                // wait; a wait a merged word began outlasts a reply naming
                // what isn't merged, which can't restart it (#7611's seventh
                // and eighth rounds, F204 and F226).
                entry.shown.merged_at = None;
                entry.shown.merged_carried = false;
            }
        }
    }
}

/// Marks as merged each open line's change `merged` holds that stands as
/// not merged: an hour that saw it merged, but couldn't read every main it
/// names, knows it merged at least, and nothing of whether it runs.
/// Each line sharing a reply's words is lifted on its own, so one already
/// judged running stays so; one only carried as merged is seen merged now,
/// so it settles its wait as `judge` would (#7611's ninth round, F250).
pub fn raise(ledger: &mut [Entry], merged: &BTreeSet<(String, i64)>) {
    for entry in ledger.iter_mut().filter(|e| e.open) {
        let filed = filed_at(entry);
        if let Some(Word {
            said: Said::Change { text, live },
            at,
        }) = entry.shown.word.as_mut()
            && (*live == Live::No || (*live == Live::Merged && entry.shown.merged_carried))
            && merged.contains(&(text.clone(), filed))
        {
            *live = Live::Merged;
            let at = *at;
            merged_from(&mut entry.shown, at);
        }
    }
}

/// Stamps the wait on a switch of a word judged merged, sent at `at`: the
/// run's first such word begins it, and a stamp only a carry gave, from a
/// word no hour saw merged, gives way to this one.
fn merged_from(shown: &mut Shown, at: i64) {
    if shown.merged_carried {
        shown.merged_at = Some(at);
    }
    shown.merged_at.get_or_insert(at);
    shown.merged_carried = false;
}

/// The card's line of the lines held to a fix shown at `now`, in seconds:
/// those back with their fix unnamed, those whose named fix doesn't run
/// here yet, and those the week closed on a fix shown, as needing none, or
/// back unexplained. None while every count is nought.
#[must_use]
pub fn tally(ledger: &[Entry], now: i64) -> Option<String> {
    let open: Vec<&Entry> = held(ledger).collect();
    let awaiting = open.iter().filter(|e| e.shown.awaits_switch(now)).count();
    let unnamed = open
        .iter()
        .filter(|e| e.back.is_some() && !e.shown.awaits_switch(now))
        .count();
    let week = |how: How| {
        ledger
            .iter()
            .filter(|e| !e.open && held_to_a_fix(&e.key, &e.axis))
            .filter_map(|e| e.shown.ended)
            .filter(|ended| ended.how == how && ended.at > now - UNEXPLAINED_DAYS * DAY)
            .count()
    };
    let counts = [
        (unnamed, "back, its fix unnamed"),
        (awaiting, "its fix named, not yet live"),
        (week(How::Fixed), "closed on a fix shown this week"),
        (week(How::Unneeded), "back, no fix needed, this week"),
        (week(How::Unexplained), "back unexplained this week"),
    ];
    let said: Vec<String> = counts
        .iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, what)| format!("{n} {what}"))
        .collect();
    (!said.is_empty()).then(|| format!("Lines held to a fix shown: {}.\n", said.join(", ")))
}
