//! What the machine knows of the day's landings beyond their notes, read
//! for their pieces (`pieces`): the files each change's merge moved, from
//! core's mirror as cadence's tick last fetched it; the looks Joel
//! opened, from the harness's folder of them; and when each change
//! reached his machine, from the two journals `axes/landings/reach.rs`
//! reads, asked only of a session with a look he opened in the days
//! read. Nothing is fetched. A source that doesn't read is said, where
//! its reader's words go, and leaves what it would have told unknown, so each
//! landing is a piece of its own and none is seen: the count as it was
//! before pieces were told, never a lower one.
//!
//! Only core's merges are read. A change of another repository is a
//! piece of its own, seen by its landing's words alone.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use jiff::Timestamp;
use serde_json::Value;

use super::pieces::{self, Known, Opened};
use super::{Landing, READ, the_same};
use crate::axes::landings::reach::{Ended, Reach};
use crate::hour::measures::misses::merged_numbers;
use crate::{command, looks};

/// How far before the notes read core's merges are read, in seconds: a
/// note is sent as its change merges, by a clock that may run a little
/// apart from the one that stamped the merge.
const SLACK: i64 = 3600;

/// How a commit's record opens in the log read. A subject that held it
/// would begin a record of its own, read as a commit only where forty
/// letters of a name and a time follow, and git lets no line of a
/// file's name hold it unquoted.
const RECORD: char = '\u{1}';

/// One merge of core's main: its commit, when it merged, in seconds,
/// and the files it moved.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Merge {
    sha: String,
    at: i64,
    files: BTreeSet<String>,
}

/// Core's main over the days read: its commits, newest first, and each
/// change it merged, by its name as a landing holds it.
#[derive(Debug, Default, PartialEq, Eq)]
struct Main {
    commits: Vec<String>,
    merged: BTreeMap<String, Merge>,
}

/// A main as its `log` says it. The log is each commit's record, opened
/// by [`RECORD`]: its name, when it was made and its subject on a line,
/// then the files it moved, a line each. A change merged twice is its
/// newest merge's.
fn main(log: &str) -> Main {
    let mut main = Main::default();
    for record in log.split(RECORD) {
        let mut lines = record.lines();
        let mut first = lines.next().unwrap_or_default().splitn(3, ' ');
        let (Some(sha), Some(Ok(at))) = (first.next(), first.next().map(str::parse::<i64>)) else {
            continue;
        };
        if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            continue;
        }
        main.commits.push(sha.to_owned());
        let files: BTreeSet<String> = lines
            .filter(|file| !file.is_empty())
            .map(str::to_owned)
            .collect();
        for number in merged_numbers(first.next().unwrap_or_default()) {
            main.merged
                .entry(the_same(&format!("core#{number}")))
                .or_insert_with(|| Merge {
                    sha: sha.to_owned(),
                    at,
                    files: files.clone(),
                });
        }
    }
    main
}

/// The main in the mirror at `core` over the days the landings are read
/// from, as [`main`] reads it, or why git couldn't say.
/// Git is told how to say it, whatever the account's settings: each
/// file's name as it is, and no line of a signature.
fn main_read(core: &Path, now: i64) -> Result<Main, String> {
    let since = format!("--since=@{}", now - READ - SLACK);
    let log = command(
        "git",
        &[
            "-c",
            "core.quotePath=false",
            "-c",
            "log.showSignature=false",
            "-C",
            &core.to_string_lossy(),
            "log",
            "--first-parent",
            "--diff-merges=first-parent",
            "--no-renames",
            "--name-only",
            &since,
            "--format=%x01%H %ct %s",
            "main",
        ],
    );
    log.map(|log| main(&log)).map_err(|error| {
        format!(
            "core's merges at {} weren't read, so each landing is a piece of its own: {error}",
            core.display()
        )
    })
}

/// When he opened `look` on his own screen, as its file says it, and
/// the field that says it; none where he didn't, or it says no time.
/// Only a look that stands opened,
/// or that left his list by his opening or answering it, is one: any
/// session can write the folder, and a look cleared, expired or taken
/// back with a time on it never showed him anything. A look opened by
/// word from away says he read of it, not that he saw the piece on his
/// machine, so it is none either: the harness names who opened a look
/// only for such a word, so a look that names anyone is none, whatever
/// the name.
///
/// The launcher marks a look opened without a time, and the harness's
/// each-minute clock then stamps one on a look that waits on his
/// answer, but first resolves as seen a look that only shows, which so
/// never gets one (`leaveSeenLooks`, then `stampOpenedLooks`). Such a
/// look is read by when it was resolved. Either time is the clock's
/// and not his press's: a minute late at most while a session of his
/// runs to tick it, and as late as the next session's first tick where
/// none does, as across a restart. A look he pressed before a change
/// reached him can so read as opened after it, and see it: a known
/// wrong, left until the launcher records his presses itself.
///
/// A look he answered is one only where it says when he opened it. A
/// pick sent from away, by a reader of his list on another machine,
/// resolves it as answered with no such time and nothing that tells it
/// from a pick on his screen, so it is none; nor then is one he picks
/// on his screen within the minute before the clock has stamped it.
fn opened_at(look: &Value) -> Option<(&'static str, &str)> {
    let word = |name: &str| look.get(name).and_then(Value::as_str);
    if look.get("openedBy").is_some() {
        return None;
    }
    let opened = word("openedAt").map(|at| ("openedAt", at));
    match (word("state")?, word("how")) {
        ("opened", _) => opened,
        ("resolved", Some("seen")) => {
            opened.or_else(|| word("resolvedAt").map(|at| ("resolvedAt", at)))
        }
        ("resolved", Some(how)) if how.starts_with("answered: ") => opened,
        _ => None,
    }
}

/// A look's `id` as the hour's journal may say it: its first letters,
/// digits, dashes, dots and lines under, [`ID_SAID`] at most, each
/// other character a `?`. The harness makes an id of those alone.
fn named(id: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "-._".contains(c);
    id.chars()
        .take(ID_SAID)
        .map(|c| if plain(c) { c } else { '?' })
        .collect()
}

/// How many characters of a look's id the hour's journal says.
const ID_SAID: usize = 64;

/// The looks he opened himself ([`opened_at`]) among `texts`, each a
/// look's file as it reads, that one of `sessions` laid, with when he
/// opened each: those opened in the days read to `now`, in seconds,
/// since an older one sees no landing of them, and one dated ahead is
/// no record of his. One whose time doesn't read is none. Each is kept
/// with its id, its state and the field its time came from, so the
/// hour's journal can name the look behind a landing read as seen;
/// the id as a short word of one line, since any session can write a
/// look's file and the id is said in the hour's journal as it reads.
fn opened(texts: &[String], sessions: &BTreeSet<&str>, now: i64) -> Vec<Opened> {
    texts
        .iter()
        .filter_map(|text| {
            let look: Value = serde_json::from_str(text).ok()?;
            let word = |name: &str| look.get(name).and_then(Value::as_str);
            let by = word("address")?;
            let (field, at) = opened_at(&look)?;
            let at: Timestamp = at.parse().ok()?;
            let at = at.as_second();
            (sessions.contains(by) && (now - READ - SLACK..=now).contains(&at)).then(|| Opened {
                by: by.to_owned(),
                at,
                look: format!(
                    "{} ({}, by its {field})",
                    word("id").map_or_else(|| "with no id".to_owned(), named),
                    word("state").unwrap_or_default()
                ),
            })
        })
        .collect()
}

/// When each change of `landings` that gave him nothing reached his
/// machine, of the sessions with a look in `opened`, the only ones it
/// says more of. `reach` reads the machine since a time, in seconds:
/// asked once, from the oldest merge there is to ask of, and not at all
/// where there is none.
fn reached(
    landings: &[Landing],
    main: &Main,
    opened: &[Opened],
    reach: impl FnOnce(i64) -> Reach,
) -> BTreeMap<String, i64> {
    let looked: BTreeSet<&str> = opened.iter().map(|look| look.by.as_str()).collect();
    let asked: Vec<(&str, &Merge)> = landings
        .iter()
        .filter(|one| one.gave.said() && one.gave.words().is_none())
        .filter(|one| looked.contains(one.by.as_str()))
        .filter_map(|one| Some((one.change.as_str(), main.merged.get(&one.change)?)))
        .collect();
    let Some(since) = asked.iter().map(|(_, merge)| merge.at).min() else {
        return BTreeMap::new();
    };
    let reach = reach(since);
    asked
        .iter()
        .filter_map(|(change, merge)| {
            let at = reach.at(&merge.sha, &merge.files)?;
            Some(((*change).to_owned(), at))
        })
        .collect()
}

/// What a read of the machine gave: what it knows of the landings, and
/// what the reader says where its own words go, since the hour says
/// them in its journal and `cadence landed` to whoever typed it.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Read {
    pub known: Known,
    /// Why each source that didn't read didn't, with what that leaves
    /// unknown.
    pub unread: Vec<String>,
    /// Each landing that ended a session's run by his having seen it
    /// ([`pieces::ended_seen`]).
    pub seen: Vec<String>,
}

impl Read {
    /// What was known, each of the rest said in the hour's journal.
    #[must_use]
    pub fn said(self) -> Known {
        for line in self.unread.iter().chain(&self.seen) {
            eprintln!("cadence: {line}");
        }
        self.known
    }
}

/// What the machine knows of `landings` at `now`, in seconds: from
/// core's mirror in cadence's `folder`, the looks under `state_home`,
/// and the machine's two journals, each read by `journalctl` run with
/// the arguments given (`reach::aloud`, or `reach::quietly` where
/// journalctl's own complaints have nowhere to go).
#[must_use]
pub fn read(
    folder: &Path,
    state_home: &Path,
    now: i64,
    landings: &[Landing],
    journalctl: impl Fn(&[&str]) -> Ended,
) -> Read {
    // Only a session with a landing that said nothing can have a run.
    let quiet: BTreeSet<&str> = landings
        .iter()
        .filter(|one| one.gave.said() && one.gave.words().is_none())
        .map(|one| one.by.as_str())
        .collect();
    if quiet.is_empty() {
        return Read::default();
    }
    let mut unread = Vec::new();
    let main = main_read(&folder.join("core.git"), now).unwrap_or_else(|why| {
        unread.push(why);
        Main::default()
    });
    let list = state_home.join("pi/agentic-harness.pi/looks");
    let opened = if let Some(texts) = looks::texts(&list) {
        opened(&texts, &quiet, now)
    } else {
        unread.push(format!(
            "the looks at {} weren't listed, so no landing is seen by one",
            list.display()
        ));
        Vec::new()
    };
    let reached = reached(landings, &main, &opened, |since| {
        let (reach, why) = Reach::read(main.commits.clone(), since, journalctl);
        unread.extend(why);
        reach
    });
    let known = Known {
        moved: main
            .merged
            .into_iter()
            .map(|(change, merge)| (change, merge.files))
            .collect(),
        reached,
        opened,
    };
    let seen = pieces::ended_seen(landings, &known);
    Read {
        known,
        unread,
        seen,
    }
}

#[cfg(test)]
pub(crate) mod tests;
