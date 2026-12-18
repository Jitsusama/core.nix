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
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde_json::Value;

use super::pieces::{self, Known, Opened, Seen};
use super::{Landing, READ, the_same};
use crate::axes::landings::reach::{Ended, Reach};
use crate::hour::mains;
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

/// What core's merges and the files each moved are kept as, of all
/// cadence keeps of a main ([`mains`]), apart from core's subjects alone,
/// which the misses keep by the checkout's own name.
const KEPT_AS: &str = "core.moved";

/// What git's log is asked of each commit past its subject: the files it
/// moved against main before it, each at every place it stood.
const MOVED: [&str; 3] = ["--diff-merges=first-parent", "--no-renames", "--name-only"];

/// The main in the mirror at `core` over the days the landings are read
/// from, as [`main`] reads it, or why git couldn't say. It is read on
/// from what cadence's `folder` keeps of it ([`mains::since`]): walked
/// whole each hour, its two days of merges and their files read 138 MiB
/// from disk at 15:10 UTC on 18 December.
/// Git is told how to say it, whatever the account's settings: each
/// file's name as it is, and no line of a signature.
fn main_read(folder: &Path, core: &Path, now: i64) -> Result<Main, String> {
    let at = core.to_string_lossy();
    let settings = [
        "-c",
        "core.quotePath=false",
        "-c",
        "log.showSignature=false",
    ];
    let git = |words: &[&str]| command("git", &[&settings[..], &["-C", &at], words].concat());
    let ask = mains::Ask {
        name: KEPT_AS,
        more: &MOVED,
        main: "main",
        since: now - READ - SLACK,
        now,
    };
    let log = mains::since(folder, &ask, &git).map(|commits| {
        commits.iter().fold(String::new(), |mut log, commit| {
            // Writing to a String can't fail.
            let _ = writeln!(log, "{RECORD}{} {} {}", commit.sha, commit.at, commit.said);
            log
        })
    });
    log.map(|log| main(&log)).map_err(|error| {
        format!(
            "core's merges at {} weren't read, so each landing is a piece of its own: {error}",
            core.display()
        )
    })
}

/// When `look` was opened on a screen, in seconds, as its file says
/// it, and the field that says it, whoever it says opened it; none
/// where it wasn't, or it says no time that reads.
/// Only a look that stands opened,
/// or that left his list by his opening or answering it, is one: any
/// session can write the folder, and a look cleared, expired or taken
/// back with a time on it never showed him anything.
///
/// The launcher marks a look opened there opened, with the time it
/// did as its `resolvedAt` and no `openedAt` (`settle_look` in
/// modules/to-do): the time of his press, or of an Open walked to
/// from outside the launcher, which it settles alike
/// (`Opened::in_launcher`). The harness's each-minute clock then
/// stamps an `openedAt` on a look that waits on his answer, keeping
/// the launcher's time beside it (`stampOpenedLooks`, which spreads
/// the record it read, and is held to that by a case of the
/// harness's own, "keeps the time the launcher opened it beside the
/// stamp" in this repository's
/// harness/tests/lib/mesh/looks/leaving.test.ts, since no case of
/// cadence's could), so a look that stands opened is read by the
/// earlier of the two: the launcher's where it opened the look, the
/// stamp where a session did. A look that only shows the clock
/// resolves as seen first, writing its own time over the launcher's,
/// so it never gets an `openedAt` (`leaveSeenLooks`, then
/// `stampOpenedLooks`) and is read by when it was resolved; until the
/// clock does, it stands opened with the launcher's time alone and is
/// read by that, so its time moves later between two hours. That
/// time, and an answered look's `openedAt`, are the clock's and not
/// the launcher's: a minute late at
/// most while a session of his runs to tick it, and as late as the
/// next session's first tick where none does, as across a restart. A
/// look of those two kinds opened before a change reached him can so
/// read as opened after it, and see it: a known wrong, left until
/// the launcher's record of his presses is read. A look carried from
/// another machine of his is a third kind: what carries it keeps its
/// `openedAt` and not its `resolvedAt` (`ownRecord` in the harness's
/// `carry/looks-along.ts`), so it arrives with the clock's stamp or,
/// opened and not yet stamped, with no time, and is stamped here.
///
/// A look he answered is one only where it says when he opened it. A
/// pick sent from away, by a reader of his list on another machine,
/// resolves it as answered with no such time and nothing that tells it
/// from a pick on his screen, so it is none; nor then is one he picks
/// on his screen within the minute before the clock has stamped it.
fn shown_at(look: &Value) -> Option<(&'static str, i64)> {
    let word = |name: &str| look.get(name).and_then(Value::as_str);
    let time = |name: &'static str| {
        let at: Timestamp = word(name)?.parse().ok()?;
        Some((name, at.as_second()))
    };
    match (word("state")?, word("how")) {
        ("opened", _) => [time("resolvedAt"), time("openedAt")]
            .into_iter()
            .flatten()
            .min_by_key(|(_, at)| *at),
        ("resolved", Some("seen")) => time("openedAt").or_else(|| time("resolvedAt")),
        ("resolved", Some(how)) if how.starts_with("answered: ") => time("openedAt"),
        _ => None,
    }
}

/// When he opened `look` on his own screen, in seconds, and the field
/// of its file that says so ([`shown_at`]); none of a look opened by
/// word from away, which says he read of it, not that he saw the piece
/// on his machine. The harness names who opened a look only for such a
/// word, so a look that names anyone is none, whatever the name.
fn opened_at(look: &Value) -> Option<(&'static str, i64)> {
    if look.get("openedBy").is_some() {
        return None;
    }
    shown_at(look)
}

/// Whether `look` says who opened it with anything but the one name
/// this cadence knows, the harness's `word` for a word from away: a
/// look a later harness wrote another way, one that holds the field
/// with no name in it, or one a session forged. Each is passed over
/// ([`opened_at`]), and counted where it would else have been a look
/// he opened, so the hour can say so: were a later harness to name his
/// own press there, every look would be passed over and no landing
/// seen, with nothing else to show for it.
fn opener_unknown(look: &Value) -> bool {
    look.get("openedBy")
        .is_some_and(|by| by.as_str() != Some("word"))
}

/// `look` as one opened at `when`, a time in seconds and the field of
/// its file that says it: none unless that is in the days read to
/// `now`, in seconds, since an older one sees no landing of them and
/// one dated ahead is no record of his, nor one that doesn't say whose
/// it is, nor one with no id, which the folder's reader hands over
/// none of.
fn kept(look: &Value, when: Option<(&'static str, i64)>, now: i64) -> Option<Opened> {
    let word = |name: &str| look.get(name).and_then(Value::as_str);
    let (by, id) = (word("address")?, word("id")?);
    let (field, at) = when?;
    (now - READ - SLACK..=now).contains(&at).then(|| Opened {
        by: by.to_owned(),
        at,
        look: id.to_owned(),
        state: word("state").unwrap_or_default().to_owned(),
        field,
    })
}

/// A look passed over for naming an opener this cadence doesn't know
/// ([`opener_unknown`]), which would else have been one he opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passed {
    /// Which look it is: its id, whole, as its file says it.
    pub look: String,
    /// The address of the session that laid it.
    pub by: String,
    /// What its file holds where the opener is named, whole: a name
    /// this cadence doesn't know, or what is no name at all, as a
    /// null, a number or a record is.
    pub opener: Value,
}

/// Whether an `opener` is a name, and the opener as a line for a
/// person or the hour's journal may say it: a name as one short word
/// ([`pieces::short`]) after words of cadence's own, since the file
/// is any session's to write and a name of digits would else read as
/// one of the line's counts, and what is no name by its kind, so a
/// harness that came to name openers by a record isn't said as one
/// that named none. The openers cadence knows are names, so among
/// openers as many looks give, a name is said ahead of a null or a
/// number. The two are worked out in one place, and a name is said
/// after `the name`, which the words of no kind begin with, so the
/// looks that are counted together by their words are all a name or
/// all none.
fn opener_said(opener: &Value) -> (bool, String) {
    let none = |said: &str| (false, said.to_owned());
    match opener {
        Value::Null => none("no name"),
        Value::String(name) if name.is_empty() => none("an empty name"),
        Value::String(name) => (true, format!("the name {}", pieces::short(name))),
        Value::Bool(_) => none("a yes or no and no name"),
        Value::Number(_) => none("a number and no name"),
        Value::Array(_) => none("a list and no name"),
        Value::Object(_) => none("a record and no name"),
    }
}

/// How many openers the line of looks passed over names, the most
/// given first, before it counts the rest.
const OPENERS_NAMED: usize = 3;

/// What the line of looks passed over ends with, however it says
/// them, since no count of files tells which of the two is so: any
/// session can write the folder, and as many files as it likes. What
/// the reader can check is the harness's own source. An opener it
/// writes is a later harness's, and cadence's to learn; one it
/// doesn't write is a file some session wrote, with nothing in it to
/// learn. The session is asked whether it wrote the file, and not
/// taken to have, since the address is the file's word too and can
/// be any session's that landed something. The openers known are no
/// guard against a written file: one that leaves the opener out is
/// read as his opening it ([`opened_at`]). They tell a word from
/// away from his screen, and learning a wrong one would miscount. It
/// is a sentence of its own, since the openers before it are set
/// apart by the mark that would else begin it.
///
/// Its last sentence says where every look is given, in every form
/// of the line: the line names one look of each opener it names and
/// none of an opener it only counts, each word of a file cut short,
/// and the look to start from can be another. What the command
/// gives is what it passes over as it is run, of every session, so a
/// look that has left the days read since the hour isn't among them.
const TO_DO: &str = ". An opener the harness's source writes is cadence's to learn, and a \
    file that gives any other names the session to ask whether it wrote it. For each \
    look it passes over when it is run, cadence landed --format json gives the id, the \
    session and the opener as the file holds them";

/// One opener the looks passed over give, as their line counts it.
struct Given<'a> {
    /// The opener as the line says it ([`opener_said`]).
    said: String,
    /// Whether it is a name, and not what is none.
    name: bool,
    /// How many of the looks give it.
    looks: usize,
    /// The first of those by its id and then its session.
    first: &'a Passed,
}

impl Given<'_> {
    /// What the openers are said in the order of: the most given
    /// first, then a name ahead of what is none, then by their words.
    /// The map that gathers them already hands them over by their
    /// words; they are in the key so the order is said whole in one
    /// place and holds whatever gathers them, with no two openers left
    /// to the order the folder gave their files in.
    fn order(&self) -> (std::cmp::Reverse<usize>, bool, &str) {
        (std::cmp::Reverse(self.looks), !self.name, &self.said)
    }

    /// Its first look, as the line names it: the id and the session
    /// each as one short word ([`pieces::short`]) after words of
    /// cadence's own, so an id that is a number isn't read as one of
    /// the line's counts.
    fn first_said(&self) -> String {
        let (look, by) = (
            pieces::short(&self.first.look),
            pieces::short(&self.first.by),
        );
        format!("the look {look} of {by}")
    }

    /// It among several, as the line says each: the opener, how many
    /// of the looks give it, and the first of those, or the one look
    /// where one gives it.
    fn among_said(&self) -> String {
        let (said, first) = (&self.said, self.first_said());
        match self.looks {
            1 => format!("{said}, given by 1 of the looks, {first}"),
            many => format!("{said}, given by {many} of the looks, the first of those {first}"),
        }
    }
}

/// Each opener the looks `passed` over give, in the order the line
/// says them ([`Given::order`]). The looks are counted by the opener
/// as it is said, so the count is of the words beside it.
fn given(passed: &[Passed]) -> Vec<Given<'_>> {
    let mut giving: BTreeMap<String, Given> = BTreeMap::new();
    for one in passed {
        let (name, said) = opener_said(&one.opener);
        let new = Given {
            said: said.clone(),
            name,
            looks: 1,
            first: one,
        };
        giving
            .entry(said)
            .and_modify(|given| {
                given.looks += 1;
                if (&one.look, &one.by) < (&given.first.look, &given.first.by) {
                    given.first = one;
                }
            })
            .or_insert(new);
    }
    let mut given: Vec<Given> = giving.into_values().collect();
    given.sort_by(|one, other| one.order().cmp(&other.order()));
    given
}

/// What is said of the looks `passed` over in the folder at `list`, to
/// a person and in the hour's journal; nothing where there are none.
/// The count alone wouldn't say what to do about it, so each opener
/// they give is said ([`opener_said`]) with how many give it and the
/// first of those by its id and session, each as one short word
/// ([`pieces::short`]), and then what to do of either kind
/// ([`TO_DO`]). The looks are counted by the opener as it is said, so
/// the count is of the words beside it: records that each hold a time
/// of their own, as a later harness may write, are one kind and not
/// each an odd file. It is said as what the files give, never as who
/// opened a look, which is what they aren't trusted for.
///
/// The openers are said the most given first, among those as many
/// give a name ahead of what is none and then by their words
/// ([`Given::order`]), the first few of them ([`OPENERS_NAMED`]) and
/// then how many more there are and how many looks give those. The
/// line is one form whether an opener leads or several tie. Where
/// the looks give no more openers than it names, each is said with
/// its count, so none is said one hour and gone the next as a count
/// moves, and one odd file neither hides what the rest give nor is
/// taken for them: it is said after them, with its one. A later
/// harness that writes two openers is seen by both, with a file of
/// each to start from: the journal is what is left of the hour once
/// the looks have gone. Where they give more openers than it names,
/// which are named and which only counted moves as a count moves by
/// one, up or down. One look more of an opener only counted can name
/// it and leave the last named out. One look fewer of an opener
/// named, as when a look leaves the days read, can leave that one
/// out, the one said first among them. One that gives way is
/// counted, with the looks that give it, and the line gives none of
/// its looks to start from, which is why it ends by saying where
/// every look is given ([`TO_DO`]).
///
/// That is as far as it holds, and no order of saying them holds
/// further. A look's id, its opener and the session it is said to be
/// of are all its file's words, and whoever writes the folder can
/// write as many files as it likes. It can outvote the rest. It can
/// give an opener that is said as a harness's is, with an id that
/// sorts first, and be counted among the harness's looks and said
/// beside them. It needn't know a harness's opener that is no name,
/// since any record is said as every record is, nor copy a name to
/// the letter, since names are said alike that differ only in what a
/// short word doesn't keep. So one file is enough to have a session
/// of its choosing named as one to ask, and, where the looks give no
/// more openers than the line names, to have a word of its choosing
/// said each hour. And among openers as many give, any name it gives
/// is said ahead of a harness's opener that is no name, and a name
/// that sorts ahead is said ahead of a harness's name, so a
/// harness's is among those only counted. The line is a warning
/// nothing is counted by, a look it names a place to start, and a
/// script is given each look's id, session and opener as its file
/// holds them.
#[must_use]
pub fn passed_over(list: &Path, passed: &[Passed]) -> Option<String> {
    let given = given(passed);
    let which = match given.as_slice() {
        [] => return None,
        [only] if only.looks == 1 => {
            let (first, said) = (only.first_said(), &only.said);
            format!("{first}, whose file gives {said} as the opener")
        }
        [only] => format!(
            "all of them giving {} as the opener, the first of them {}",
            only.said,
            only.first_said()
        ),
        several => {
            // An opener that is no name is said in words with an
            // `and` in them, so the openers are set apart by more
            // than a comma.
            let (said, rest) = several.split_at(several.len().min(OPENERS_NAMED));
            let mut named: Vec<String> = said.iter().map(Given::among_said).collect();
            let left: usize = rest.iter().map(|given| given.looks).sum();
            match rest.len() {
                0 => {}
                1 => named.push(format!("and 1 more opener, given by {left} of the looks")),
                more => named.push(format!(
                    "and {more} more openers, given by {left} of the looks"
                )),
            }
            format!(
                "their files giving {} openers: {}",
                several.len(),
                named.join("; ")
            )
        }
    };
    Some(format!(
        "looks at {} that name an opener this cadence doesn't know, and so see no \
         landing: {}, {which}{TO_DO}",
        list.display(),
        passed.len(),
    ))
}

/// The looks he opened himself ([`opened_at`]) among `texts`, each a
/// look's file as it reads, that one of `sessions` laid, with when he
/// opened each, those opened in the days read to `now`, in seconds
/// ([`kept`]). Each is kept with its id, its state and the field its
/// time came from, so the look behind a landing read as seen can be
/// named. With them, each look of those sessions that would have been
/// among them but was passed over for naming an opener this cadence
/// doesn't know ([`opener_unknown`]): one cleared, never opened or
/// from before the days read saw no landing whoever it names, so it
/// is none of them, or one would stay said on a file that changes
/// nothing. Those passed over are in the order of their ids, then
/// their sessions, then their openers as JSON writes them, and not
/// the folder's, which no two reads need give alike.
fn opened(texts: &[String], sessions: &BTreeSet<&str>, now: i64) -> (Vec<Opened>, Vec<Passed>) {
    let looks: Vec<Value> = texts
        .iter()
        .filter_map(|text| serde_json::from_str(text).ok())
        .filter(|look: &Value| {
            let by = look.get("address").and_then(Value::as_str);
            by.is_some_and(|by| sessions.contains(by))
        })
        .collect();
    let mut passed: Vec<Passed> = looks
        .iter()
        .filter(|look| opener_unknown(look))
        .filter_map(|look| {
            let would = kept(look, shown_at(look), now)?;
            Some(Passed {
                look: would.look,
                by: would.by,
                opener: look.get("openedBy").cloned().unwrap_or_default(),
            })
        })
        .collect();
    passed.sort_by_cached_key(|one| (one.look.clone(), one.by.clone(), one.opener.to_string()));
    let opened = looks
        .iter()
        .filter_map(|look| kept(look, opened_at(look), now))
        .collect();
    (opened, passed)
}

/// The folder of looks under `state_home`, as the harness keeps it.
fn looks_at(state_home: &Path) -> PathBuf {
    state_home.join("pi/agentic-harness.pi/looks")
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
    /// The folder of looks that was read, or would have been.
    pub looks: PathBuf,
    /// Each look that read but was passed over for naming an opener
    /// unknown, which leaves landings unseen as a source unread does.
    pub passed: Vec<Passed>,
    /// Each landing that ended a session's run by his having seen it
    /// ([`pieces::ended_seen`]).
    pub seen: Vec<Seen>,
}

impl Read {
    /// What the rows are to be read by, each a line: why each source
    /// that didn't read didn't, then the looks passed over
    /// ([`passed_over`]). With either, the rows may count more than
    /// they would with everything read.
    #[must_use]
    pub fn short_of(&self) -> Vec<String> {
        let passed = passed_over(&self.looks, &self.passed);
        self.unread.iter().cloned().chain(passed).collect()
    }

    /// What the hour's journal is told of the read, each a line: what
    /// the rows are to be read by ([`Read::short_of`]), then each
    /// landing read as seen ([`Seen::journal`]).
    #[must_use]
    pub fn journal(&self) -> Vec<String> {
        let seen = self.seen.iter().map(Seen::journal);
        self.short_of().into_iter().chain(seen).collect()
    }

    /// What was known, each of the rest said in the hour's journal
    /// ([`Read::journal`]).
    #[must_use]
    pub fn said(self) -> Known {
        for line in self.journal() {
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
    let main = main_read(folder, &folder.join("core.git"), now).unwrap_or_else(|why| {
        unread.push(why);
        Main::default()
    });
    let list = looks_at(state_home);
    let (opened, passed) = if let Some(texts) = looks::texts(&list) {
        opened(&texts, &quiet, now)
    } else {
        unread.push(format!(
            "the looks at {} weren't listed, so no landing is seen by one",
            list.display()
        ));
        (Vec::new(), Vec::new())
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
        looks: list,
        passed,
        seen,
    }
}

#[cfg(test)]
pub(crate) mod tests;
