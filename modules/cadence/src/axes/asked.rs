//! `cadence axes --asked WORDS [--rank RANK]...`: what Joel has asked for
//! that is still open, as the launcher's Asked For rows, printed as one
//! line of JSON, `{"rows": [...], "head": {...}}`, for cadence-spec
//! (../../spec) to serve beside Spec.
//!
//! It reads what is his and open now from the records cadence itself
//! judges by: his pains, in the misses ledger, open by the hour's own rule
//! (hour/measures/misses/asked.rs), and the musts a session filed with
//! `cadence owe` (owe.rs). It once read the orchestrator's asks list,
//! which stopped being written on 29 November, and so showed asks from
//! before then as open and late by dates nobody kept (WCJQSG, 6dc2bc4c).
//! It carries no date to meet and no probe: he works by order of
//! importance, not dates (4 December), so a row says who answers for it
//! and whether that seat is on it now, as the day reads a seat
//! (findings/standing.rs). A row leaves only as its pain or must closes,
//! which the hour's card or the ledger says with what closed it.
//!
//! A row a seat, as Spec has a row an axis, since the two hundred pains
//! open on 5 December would bury the few he'd act on: its quest's title,
//! how many it has open and, only where true, that it isn't on them,
//! under the failed mark. Seats come in his order (`--rank`, as the day
//! takes it), then those not on it, then the most open (Y2YBTS,
//! f6533b20). Stepped into, a seat lists each pain in his own words,
//! oldest first, then its musts. Return talks to the seat, which the
//! shell does through Agents, and the act after copies his words. The
//! one time served for a pain is when he said it, an outside fact, for
//! the shell to word as a day.
//!
//! A must is its session's word throughout: its key, its owner and its
//! words are whatever `cadence owe` was given. So its row says it is
//! said by its session and copies its key, never its words for him to
//! hand on as his own; a must alone gives its seat no rank; and every
//! owner is read in one form and escaped in a row's key, so none as
//! written lands on another row (#8227's light round, F37 to F39, F46).
//!
//! A ledger that can't be read whole prints a headline saying so and asks
//! cadence-spec to keep the last rows (`keep`), rather than serving most
//! of what he asked for as gone.
//!
//! The headline says its judgement as data beside its words, for what
//! judges by it and reads no words, as the agents' Health does: how many
//! are open (`open`), how many of those have no one on them (`off`), and
//! whether it is unread (`unread`), since an unread one's mark is the
//! one a headline with asks nobody is on wears. A read one says so in
//! so many words (`unread: false`), so a reader that asks for that
//! takes a headline missing, older than this or unread alike as not
//! read. An unread one carries no count: not this one, said where the
//! ledger can't be read whole (`why`: `failed`), and not one
//! cadence-spec kept, which nobody watching for a minute makes far
//! oftener than a read that failed (`why`: `stale`). The counts take in
//! the musts a session filed, under whatever owner it wrote, as the
//! words do.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use serde_json::{Value, json};
use terminal_kit::Failure;

use super::spec::{launcher_words, quests, titled};
use super::words::Words;
use crate::findings::order::{self, Rank};
use crate::findings::standing::Standing;
use crate::findings::{self, Entry};
use crate::hour::measures::asked::{Pain, asked as pains};
use crate::hour::measures::cited::agent_folder;
use crate::hour::measures::first_owner;
use crate::hour::{Kept, measures};
use crate::mesh::Mesh;
use crate::{failed, folders, now_ms, owe, wrongly};

/// The place its rows are served in.
pub const PLACE: &str = "asked";

/// `cadence axes --asked WORDS [--rank RANK]...`, given what follows
/// `--asked`.
pub fn run(mut args: impl Iterator<Item = String>) -> Result<(), Failure> {
    let Some(vocabulary) = args.next().map(PathBuf::from) else {
        return Err(wrongly("axes", "--asked takes the launcher's words first"));
    };
    let ranking = ranks(args).map_err(|why| wrongly("axes", &why))?;
    let words = launcher_words(&vocabulary)?;
    let (home, state_home, folder) = folders().map_err(failed)?;
    let now = now_ms() / 1000;
    // Read, never written: the hour alone keeps what it saw.
    // An hour that kept nothing yet told nothing fixed and holds nothing
    // caught, so every pain with a fix named stays, as with one unread.
    let hour = Kept::last(&folder.join(crate::hour::KEPT));
    let seen = hour.seen();
    // Read by the hour's own rule: a ledger gone, emptied or torn under
    // the misses the hour last listed open is broken, not empty, so it
    // isn't served as nothing open (#8227's round, F15). With the hour's
    // record unread nothing says what it listed, so an empty ledger then
    // is unread too (its light round, F40).
    let (misses, read) = measures::ledger(&state_home.join(measures::MISSES), &hour.open);
    let unkept = hour.unread.is_some() && misses.trim().is_empty();
    if read.is_none() || torn(&misses) || unkept {
        unread(&words, "the misses ledger can't be read whole");
        return Ok(());
    }
    let ledger = match findings::peek(&folder.join(findings::KEPT)) {
        Ok(ledger) => ledger,
        Err(why) => {
            unread(&words, &format!("cadence's ledger can't be read: {why}"));
            return Ok(());
        }
    };
    let open = open(pains(&misses, seen), &ledger, now);
    let owners: BTreeSet<&str> = open
        .iter()
        .map(|one| one.owner.as_str())
        .filter(|owner| !owner.is_empty())
        .collect();
    let mesh = Mesh {
        root: state_home.join("pi/agentic-harness.pi"),
    };
    let logs = agent_folder().map(|agent| agent.join("sessions"));
    let standing = Standing::read(&mesh, logs.as_deref(), &owners, now);
    let seats = Seats {
        on: &|seat| standing.on(seat),
        titles: &titled(&quests(&home), &owners),
        order: &ranking,
    };
    let made = made(&open, &seats, &words);
    println!("{}", json!({"rows": made.0, "head": made.1}));
    Ok(())
}

/// Each rank of his order given after the words, highest first, as the
/// day takes them: one that names no rank or covers nothing keeps its
/// number and ranks nothing.
fn ranks(mut args: impl Iterator<Item = String>) -> Result<Vec<Rank>, String> {
    let mut ranking = Vec::new();
    while let Some(flag) = args.next() {
        match (flag.as_str(), args.next()) {
            ("--rank", Some(rank)) => {
                ranking.push(Rank::parse(&rank).unwrap_or_else(|| Rank::passed_over(&rank)));
            }
            _ => return Err(format!("--asked takes no {flag}, or it has no value")),
        }
    }
    Ok(ranking)
}

/// Whether a line of `text` isn't whole: one half-written as it's read,
/// or broken, would drop its pain from what he asked for.
fn torn(text: &str) -> bool {
    let whole = |line: &str| serde_json::from_str::<Value>(line).is_ok();
    !text
        .lines()
        .all(|line| line.trim().is_empty() || whole(line))
}

/// Says what he asked for is unread, as `why`, in the journal and to
/// cadence-spec: a headline saying so and no rows, the last rows kept.
fn unread(words: &Words, why: &str) {
    eprintln!("cadence: what he asked for is unread, as {why}, so Asked For keeps its last rows");
    println!("{}", unread_made(words));
}

/// What's printed for a ledger unread: its headline, and `keep` in place
/// of rows, so the place keeps the last it served.
fn unread_made(words: &Words) -> Value {
    json!({
        "keep": true,
        "head": {
            "key": format!("head:{PLACE}"),
            "place": PLACE,
            "said": words.said("asked:head", "unread", &[]),
            "glyph": "failed",
            // Said as data, since the mark alone reads as asks with no
            // one on them, and why, as cadence-spec says of one it keeps.
            "unread": true,
            "why": "failed",
        },
    })
}

/// One thing he asked for that is still open.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Open {
    /// The seat that answers for it, by address, or none named.
    owner: String,
    /// What it's found again by within its seat.
    id: String,
    /// A pain in his own words; a must in its session's.
    name: String,
    what: Kind,
}

/// What an open thing is, with what only its kind says.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Kind {
    /// A pain he said: when, what went wrong as its owner put it, the fix
    /// its owner named, and why the hour holds it though that fix merged.
    Pain {
        at: Option<i64>,
        wrong: String,
        fix: Option<String>,
        held: Option<String>,
    },
    /// A must a session filed: the outside time it must beat, where it
    /// has one, and whether that time has passed.
    Must { beats: Option<i64>, past: bool },
}

/// What he asked for that is open at `now`: each of `pains`, as the
/// ledger has them, oldest first, then each must of `ledger` a session
/// filed. A pain is found again by when he said it, two said in one
/// second of one seat by their order.
fn open(pains: Vec<Pain>, ledger: &[Entry], now: i64) -> Vec<Open> {
    let mut said: BTreeMap<(String, String), usize> = BTreeMap::new();
    let pains = pains.into_iter().map(|pain| {
        let at = pain
            .at
            .map_or_else(|| "undated".to_owned(), |at| at.to_string());
        let owner = pain.owner.to_ascii_uppercase();
        let again = said.entry((owner.clone(), at.clone())).or_default();
        *again += 1;
        Open {
            id: if *again == 1 {
                at
            } else {
                format!("{at}.{again}")
            },
            owner,
            name: pain.words,
            what: Kind::Pain {
                at: pain.at,
                wrong: pain.what,
                fix: pain.fix,
                held: pain.held,
            },
        }
    });
    let musts = ledger
        .iter()
        .filter(|entry| entry.open && owe::filed_by_a_session(entry))
        .map(|entry| {
            let beats = owe::beats_an_outside_time(entry).then_some(entry.due);
            // Read as a pain's owner is, so one seat written two ways,
            // or with those helping it, is one row.
            let owner = first_owner(entry.owner.as_deref().unwrap_or_default());
            Open {
                // On one line, as its row shows and copies it.
                id: format!("must:{}", one_line(&entry.key)),
                owner: owner.to_ascii_uppercase(),
                name: one_line(&entry.words),
                what: Kind::Must {
                    beats,
                    past: beats.is_some_and(|due| due < now),
                },
            }
        });
    pains.chain(musts).collect()
}

/// Words as one line, each run of spaces or line breaks one space.
fn one_line(words: &str) -> String {
    words.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// What places and names a seat: whether it is `on` what it holds, its
/// quest's title in `titles` by its address, and his `order`.
struct Seats<'a> {
    on: &'a dyn Fn(&str) -> bool,
    titles: &'a BTreeMap<String, String>,
    order: &'a [Rank],
}

impl Seats<'_> {
    /// A seat as a row names it: its quest's title, since an address on
    /// his screen names nothing he knows (VKCF3Z, 694b965f), or, with no
    /// quest, its address said as one, so two such seats never read as
    /// one; what nobody answers for says so.
    fn named(&self, seat: &str, words: &Words) -> String {
        if seat.is_empty() {
            return words.said("asked:seat", "unowned", &[]);
        }
        self.titles
            .get(seat)
            .cloned()
            .unwrap_or_else(|| words.said("asked:seat", "untitled", &[("address", seat)]))
    }
}

/// The rows in the order shown and the place's headline: each seat, then
/// what it has open inside it. Seats come in his order, then those not on
/// it, then the most open; what nobody answers for has nobody on it.
fn made(open: &[Open], seats: &Seats<'_>, words: &Words) -> (Vec<Value>, Value) {
    let mut by_seat: BTreeMap<&str, Vec<&Open>> = BTreeMap::new();
    for one in open {
        by_seat.entry(one.owner.as_str()).or_default().push(one);
    }
    let mut ordered: Vec<(&str, Vec<&Open>, bool)> = by_seat
        .into_iter()
        .map(|(seat, its)| (seat, its, !seat.is_empty() && (seats.on)(seat)))
        .collect();
    ordered
        .sort_by_key(|(seat, its, on)| (ranked(seat, its, seats.order), *on, Reverse(its.len())));
    let mut rows = Vec::new();
    let mut off = 0;
    for (seat, its, on) in &ordered {
        if !on {
            off += its.len();
        }
        rows.push(seat_row(seat, its, *on, seats, words));
        rows.extend(its.iter().map(|one| row(one, seats, words)));
    }
    let (count, off_count) = (open.len().to_string(), off.to_string());
    let said = if open.is_empty() {
        words.said("asked:head", "none", &[])
    } else if off == 0 {
        words.said("asked:head", "open", &[("count", &count)])
    } else {
        words.said(
            "asked:head",
            "off",
            &[("off", &off_count), ("count", &count)],
        )
    };
    // The counts as numbers too, so what judges by them parses no words.
    let mut head = json!({"key": format!("head:{PLACE}"), "place": PLACE, "said": said,
        "open": open.len(), "off": off, "unread": false});
    if off > 0 {
        head["glyph"] = json!("failed");
    }
    (rows, head)
}

/// Where the seat holding `its` ranks in `order`: by its address where
/// it holds a pain of his, else past the last. A session chooses the
/// owner it files a must under, as it chooses its key, so a must alone
/// would take its seat a rank he never gave it.
fn ranked(seat: &str, its: &[&Open], order: &[Rank]) -> usize {
    if its.iter().any(|one| matches!(one.what, Kind::Pain { .. })) {
        order::seat(seat, order)
    } else {
        order.len()
    }
}

/// A seat as a key holds it: its `:` escaped, so no owner as written
/// reads as a seat and a row inside it.
fn slug(seat: &str) -> String {
    seat.replace('%', "%25").replace(':', "%3A")
}

/// A seat's key, which each row inside it names as its parent. An owner
/// is in capitals, so none as written is the `none` of what nobody
/// answers for.
fn seat_key(seat: &str) -> String {
    if seat.is_empty() {
        return format!("row:{PLACE}:none");
    }
    format!("row:{PLACE}:{}", slug(seat))
}

/// A fact as a drawer shows it: `said` under the name the words give `id`.
fn fact(words: &Words, id: &str, mut said: Value) -> Value {
    said["name"] = json!(words.name(id));
    said
}

/// A time for the shell to word in `form`, served in milliseconds.
fn timed(at: i64, form: &str) -> Value {
    json!({"said": "", "at": at * 1000, "as": form})
}

/// A seat's row: its quest's title, how many it has open and, only where
/// true, that it isn't on them, which also wears the failed mark.
fn seat_row(seat: &str, its: &[&Open], on: bool, seats: &Seats<'_>, words: &Words) -> Value {
    let name = seats.named(seat, words);
    let count = its.len().to_string();
    let mut side = vec![json!({"said": words.said("asked:seat", "open", &[("count", &count)])})];
    if !on {
        side.push(json!({"said": words.said("asked:seat", "off", &[])}));
    }
    let standing = words.said("asked:on", if on { "yes" } else { "no" }, &[]);
    let mut facts = vec![
        fact(words, "asked:open", json!({"said": count})),
        fact(words, "asked:on", json!({"said": standing})),
    ];
    if let Some(rank) = seats.order.get(ranked(seat, its, seats.order)) {
        facts.push(fact(words, "asked:rank", json!({"said": rank.name})));
    }
    let key = seat_key(seat);
    let mut row = json!({
        "key": key,
        "thing": key.replacen("row:", "seat:", 1),
        "place": PLACE,
        "kind": "seat",
        "depth": 0,
        "name": name,
        "owner": seat,
        "side": side,
        "acts": [{"key": "verb:more", "step": "rows"}],
        "drawer": {
            "eyebrow": words.said("asked:drawer", "seat", &[]),
            "title": name,
            "facts": facts,
            "nerd": [{"label": "address", "value": seat}],
        },
    });
    if !on {
        row["glyph"] = json!("failed");
    }
    row
}

/// One open thing as a row inside its seat's. Its side says only what
/// changes what he'd do: that a fix is named, that a must is said by its
/// session, not him, or that its outside time has passed, which also
/// wears the failed mark.
fn row(one: &Open, seats: &Seats<'_>, words: &Words) -> Value {
    let answers = seats.named(&one.owner, words);
    let mut facts = vec![fact(words, "asked:owner", json!({"said": answers}))];
    let (kind, eyebrow, side, copied) = match &one.what {
        Kind::Pain {
            at,
            wrong,
            fix,
            held,
        } => {
            if let Some(at) = at {
                facts.push(fact(words, "asked:at", timed(*at, "on")));
            }
            let more = [
                (
                    "asked:what",
                    Some(wrong).filter(|wrong| **wrong != one.name),
                ),
                ("asked:fix", fix.as_ref()),
                ("asked:waits", held.as_ref()),
            ];
            for (id, said) in more {
                if let Some(said) = said.filter(|said| !said.is_empty()) {
                    facts.push(fact(words, id, json!({"said": said})));
                }
            }
            let side: Vec<&str> = fix.iter().map(|_| "fix").collect();
            ("pain", "open", side, one.name.as_str())
        }
        Kind::Must { beats, past } => {
            if let Some(due) = beats {
                facts.push(fact(words, "asked:beats", timed(*due, "dated")));
            }
            let mut side = vec!["must"];
            side.extend(past.then_some("past"));
            // Its words are its session's, so what's copied for him to
            // say to its seat is the key that session knows it by, which
            // its drawer shows, so he sees what a copy holds.
            let key = one.id.strip_prefix("must:").unwrap_or(&one.id);
            ("must", "must", side, key)
        }
    };
    let side: Vec<Value> = side
        .iter()
        .map(|phrase| json!({"said": words.said("asked:row", phrase, &[])}))
        .collect();
    // Return talks to the seat, which the shell does through Agents and
    // drops where no session of the seat is there to hear it, so the act
    // after, copying what to say to it, is there wherever it says
    // anything.
    let mut acts = Vec::new();
    if !one.owner.is_empty() {
        acts.push(json!({"key": "verb:agent:talk", "ask": {"ask": "talk", "address": one.owner}}));
    }
    let mut nerd = vec![json!({"label": "owner", "value": one.owner})];
    if !copied.is_empty() {
        acts.push(json!({"key": "verb:copy", "copy": copied}));
        if kind == "must" {
            nerd.push(json!({"label": "key", "value": copied}));
        }
    }
    let parent = seat_key(&one.owner);
    let mut row = json!({
        "key": format!("{parent}:{}", one.id),
        "thing": format!("{kind}:{}:{}", slug(&one.owner), one.id),
        "place": PLACE,
        "kind": kind,
        "parent": parent,
        "depth": 1,
        "name": one.name,
        "owner": one.owner,
        "side": side,
        "acts": acts,
        "drawer": {
            "eyebrow": words.said("asked:drawer", eyebrow, &[]),
            "title": one.name,
            "facts": facts,
            "nerd": nerd,
        },
    });
    if matches!(one.what, Kind::Must { past: true, .. }) {
        row["glyph"] = json!("failed");
    }
    row
}

#[cfg(test)]
mod tests;
