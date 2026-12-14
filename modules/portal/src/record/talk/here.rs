//! A session's talk read from its log on this machine, its newest
//! first: the end of the log as a stretch of entries, and the talk
//! before it a stretch at a time, only as each is asked for. A page
//! read a long log whole behind its first rows, tens of megabytes
//! that he may never scroll up to; a buffer of the talk asks for
//! what is above as he goes there.
//!
//! A record is no straight line: each entry names the one it
//! follows, and he may go back in a talk and carry on from there.
//! What is given is the one branch the newest entry ends, which is
//! the talk the cell's screen shows, so whoever reads it never
//! learns that a log is a tree. Read from its end, the branch is
//! walked back: each entry given names the one owed next, and a
//! stretch is those found in the piece of the log before it.
//!
//! A long session's log holds only what its model still saw when
//! the harness rolled it over: the entries it carried from the
//! log before, each made to follow the one before it and the
//! first to follow none, then a record that names that log and
//! the entry its talk had come to. So where the walk comes to a
//! first entry in a log whose record it has met, it goes on in
//! the log before from the entry the record names, and passes
//! over what was carried, which it has given. It follows logs as
//! far back as the search across cells does (`wrote::ROLLED`).

use std::collections::{HashMap, HashSet};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::Entry;
use crate::wrote;

/// How much of a log is read for a stretch: read in a few
/// hundredths of a second, and more talk than a screen or two.
const PIECE: u64 = 4 << 20;

/// Some of a session's talk, the oldest entry first.
#[derive(Debug, PartialEq)]
pub struct Stretch {
    /// The entries of the branch shown that hold anything.
    pub entries: Vec<Entry>,
    pub before: Before,
}

/// What there is of the talk before a stretch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Before {
    /// Nothing: the stretch begins the talk.
    Nothing,
    /// More, given when asked for.
    More,
    /// More, in a log that isn't on this machine, can't be read or
    /// is further back than logs are followed.
    Missing,
}

/// What a talk gained since it was last read.
#[derive(Debug, PartialEq)]
pub enum Gained {
    /// Entries that carry on from the newest given.
    Entries(Vec<Entry>),
    /// He went back in the talk and carried on from there: its
    /// newest stretch, which takes the place of all that was given.
    Anew(Stretch),
}

/// The entry the oldest one given follows, which the walk back
/// looks for next.
#[derive(Debug)]
enum Owed {
    /// None: the oldest given is the talk's first.
    Nothing,
    /// The entry of this id.
    Entry(String),
    /// Whichever entry the log holds before the oldest given,
    /// which named none: as every entry did before pi kept
    /// branches. The newest of a talk is owed so too.
    Before,
}

/// One session's talk as its logs on this machine hold it.
pub struct Here {
    folder: PathBuf,
    session: String,
    /// How much of a log is read for a stretch.
    piece: u64,
    /// Every log under the folder, by the session it is of.
    by: HashMap<String, PathBuf>,
    /// The log the walk back is in, and where what is unread of it
    /// ends.
    log: PathBuf,
    to: u64,
    /// The logs walked back through before it.
    walked: Vec<PathBuf>,
    /// The session whose log the one walked says it carried on
    /// from, and the entry that log's talk had come to, once the
    /// walk has come by where it says so.
    rolled: Option<(String, String)>,
    /// The entries walked that a log carried from the one before,
    /// which holds each again.
    carried: HashSet<String>,
    owed: Owed,
    /// The session's newest log, and where it was read to.
    newest: PathBuf,
    end: u64,
    /// The newest entry read, on which the next carries on.
    last: Option<String>,
}

impl Here {
    /// The talk of `session`, found by its name under `folder`,
    /// pi's sessions folder, with its newest stretch.
    ///
    /// # Errors
    ///
    /// The session has no log here, which is said as a file not
    /// found and is another machine's to say, or its log couldn't
    /// be read.
    pub fn of(folder: &Path, session: &str) -> io::Result<(Self, Stretch)> {
        Self::within(folder, session, PIECE)
    }

    /// As `of`, each stretch read from a piece of a log `piece`
    /// long.
    fn within(folder: &Path, session: &str, piece: u64) -> io::Result<(Self, Stretch)> {
        let mut by = HashMap::new();
        wrote::logs(folder, true, &mut by);
        let none = || io::Error::new(io::ErrorKind::NotFound, "no log of the session here");
        let newest = by.get(session).cloned().ok_or_else(none)?;
        let to = wrote::opened(&newest)?.metadata()?.len();
        // A line still being written is no entry yet, and is left
        // for what the talk gains.
        let (from, lines) = lines(&newest, to, piece)?;
        let mut here = Self {
            folder: folder.to_owned(),
            session: session.to_owned(),
            piece,
            by,
            log: newest.clone(),
            to,
            walked: Vec::new(),
            rolled: None,
            carried: HashSet::new(),
            owed: Owed::Before,
            newest,
            end: from + lines.len() as u64,
            last: None,
        };
        let (last, entries) = here.walk(from, &lines);
        here.last = last;
        let before = here.before();
        Ok((here, Stretch { entries, before }))
    }

    /// The stretch before the oldest given: none of its entries
    /// where there is no more, which `before` then says.
    ///
    /// # Errors
    ///
    /// A log couldn't be read: the same is asked again.
    pub fn earlier(&mut self) -> io::Result<Stretch> {
        let mut entries = Vec::new();
        while entries.is_empty() && self.before() == Before::More {
            if self.to > 0 {
                let (from, lines) = lines(&self.log, self.to, self.piece)?;
                entries = self.walk(from, &lines).1;
            } else if !self.older() {
                break;
            }
        }
        let before = self.before();
        Ok(Stretch { entries, before })
    }

    /// What the talk gained since it was last read.
    ///
    /// # Errors
    ///
    /// The newest log can't be read on or was cut short. A read
    /// that fails partway mends itself: the next finds an entry
    /// that doesn't follow the last it kept, and gives the talk
    /// anew.
    pub fn gained(&mut self) -> io::Result<Gained> {
        let (mut entries, mut anew) = (Vec::new(), false);
        let last = &mut self.last;
        self.end = wrote::read(&self.newest, self.end, |line| {
            let Some(entry) = Entry::of(line, last.as_deref()) else {
                return;
            };
            anew |= entry.follows != *last;
            *last = Some(entry.id.clone());
            if !entry.parts.is_empty() {
                entries.push(entry);
            }
        })?;
        if !anew {
            return Ok(Gained::Entries(entries));
        }
        let (here, stretch) = Self::within(&self.folder, &self.session, self.piece)?;
        *self = here;
        Ok(Gained::Anew(stretch))
    }

    /// What there is of the talk before the oldest entry given.
    fn before(&self) -> Before {
        let more = self.to > 0 || self.rolled.is_some();
        match self.owed {
            Owed::Nothing => Before::Nothing,
            _ if more => Before::More,
            // An entry named that no log here holds, or none that
            // is followed so far back, is talk it lacks.
            Owed::Entry(_) => Before::Missing,
            Owed::Before => Before::Nothing,
        }
    }

    /// Goes on into the log the one walked carried on from, and
    /// says whether it did. One met before is a ring of logs,
    /// followed once round, where the talk is taken to start; one
    /// that isn't here, can't be opened or is further back than
    /// logs are followed leaves the entry owed in no log.
    fn older(&mut self) -> bool {
        let Some((session, _)) = self.rolled.take() else {
            return false;
        };
        let older = self.by.get(&session);
        let met = |older: &&PathBuf| **older == self.log || self.walked.contains(older);
        if older.is_some_and(|older| met(&older)) {
            self.owed = Owed::Nothing;
            return false;
        }
        let older = older.filter(|_| self.walked.len() < wrote::ROLLED);
        let length = |older: &PathBuf| wrote::opened(older).and_then(|log| log.metadata());
        let Some((older, length)) = older.and_then(|older| Some((older, length(older).ok()?)))
        else {
            return false;
        };
        let walked = std::mem::replace(&mut self.log, older.clone());
        self.walked.push(walked);
        self.to = length.len();
        true
    }

    /// Walks the branch back through `lines`, the whole lines the
    /// log walked holds from `from` to where it was unread to, and
    /// gives the newest entry they hold and those of the branch
    /// that hold anything, the oldest first.
    fn walk(&mut self, from: u64, lines: &[u8]) -> (Option<String>, Vec<Entry>) {
        self.to = from;
        let (mut newest, mut held, mut rolled) = (None, Vec::new(), None);
        for line in lines.split(|byte| *byte == b'\n') {
            let line = String::from_utf8_lossy(line);
            rolled = rolled_at(&line).or(rolled);
            if let Some(entry) = Entry::of(&line, newest.as_deref()) {
                newest = Some(entry.id.clone());
                // The first of them was given none to follow:
                // whether it names none or says nothing of it is
                // read from its line.
                let unsaid = held.is_empty() && entry.follows.is_none() && unsaid(&line);
                held.push((entry, unsaid));
            }
        }
        // A log carried on by the last rollover it records, which
        // walked back is the first one met.
        self.rolled = self.rolled.take().or(rolled);
        let mut entries = Vec::new();
        for (entry, unsaid) in held.into_iter().rev() {
            let owed = match &self.owed {
                Owed::Before => true,
                Owed::Entry(id) => *id == entry.id,
                Owed::Nothing => false,
            };
            if !owed {
                continue;
            }
            self.owed = match (&entry.follows, &self.rolled) {
                (Some(follows), _) => Owed::Entry(follows.clone()),
                (None, _) if unsaid => Owed::Before,
                // The first a log carried: the talk goes on in the
                // log before, from the entry it had come to.
                (None, Some((_, leaf))) => Owed::Entry(leaf.clone()),
                (None, None) => Owed::Nothing,
            };
            // An entry carried is met again in the log before.
            let given = self.carried.contains(&entry.id);
            if self.rolled.is_some() {
                self.carried.insert(entry.id.clone());
            }
            if !given && !entry.parts.is_empty() {
                entries.push(entry);
            }
        }
        entries.reverse();
        (newest, entries)
    }
}

/// The session a rollover's record says its log carried on from,
/// and the entry that log's talk had come to, where `line` is such
/// a record: the harness takes one that names no entry for none.
fn rolled_at(line: &str) -> Option<(String, String)> {
    let session = wrote::rolled_from(line)?;
    let record: Value = serde_json::from_str(line).ok()?;
    let leaf = record["data"]["parentLeaf"].as_str()?;
    Some((session, leaf.to_owned()))
}

/// Whether the entry `line` is says nothing of what it follows.
fn unsaid(line: &str) -> bool {
    let entry = serde_json::from_str::<Value>(line);
    entry.is_ok_and(|entry| entry.get("parentId").is_none())
}

/// The whole lines the log at `path` holds before `to`, from a
/// piece of it `piece` long, each with its end, and where the
/// first of them begins: a piece that holds no line whole is read
/// from further back, so an entry longer than a piece is still one.
fn lines(path: &Path, to: u64, piece: u64) -> io::Result<(u64, Vec<u8>)> {
    let mut log = wrote::opened(path)?;
    let mut piece = piece.max(1);
    loop {
        // A piece begun partway begins inside a line, or at one's
        // start for all it knows: its first is left for the next.
        let from = to.saturating_sub(piece);
        log.seek(SeekFrom::Start(from))?;
        let mut held = Vec::new();
        log.by_ref().take(to - from).read_to_end(&mut held)?;
        let ends = |byte: &u8| *byte == b'\n';
        let first = match from {
            0 => Some(0),
            _ => held.iter().position(ends).map(|end| end + 1),
        };
        let last = held.iter().rposition(ends).map_or(0, |end| end + 1);
        match first.filter(|first| *first < last) {
            Some(first) => {
                held.truncate(last);
                return Ok((from + first as u64, held.split_off(first)));
            }
            None if from == 0 => return Ok((0, Vec::new())),
            None => piece = piece.saturating_mul(2),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::json;

    use super::*;
    use crate::record::talk::Part;
    use crate::wrote::{Folder, add, replied, typed};

    const LOG: &str = "--src--/2026-12-09T10-00-00-000Z_s1.jsonl";

    /// Words long enough that a piece of a case's log holds one
    /// entry of them whole and never two.
    fn words(id: &str) -> String {
        format!("Said {id}, {}", "and so on ".repeat(6))
    }

    /// The entry `id`, said after the entry `follows`.
    fn after(follows: &str, id: &str) -> Value {
        let mut entry = typed(id, &words(id));
        entry["parentId"] = json!(follows);
        entry
    }

    /// The record of a rollover from the log at `parent`, whose
    /// talk had come to the entry `leaf`, said after `follows`.
    fn record(id: &str, follows: &str, parent: &str, leaf: &str) -> Value {
        let data = json!({"parentSession": parent, "parentLeaf": leaf, "dropped": 1});
        json!({"type": "custom", "id": id, "parentId": follows,
            "customType": "session-rollover", "data": data})
    }

    /// Writes the log `named` as the harness does one it rolled
    /// over to from the log at `parent`: what it `carried`, each
    /// made to follow the one before and the first none, then the
    /// rollover's record, which names the last carried as the
    /// entry the talk had come to and is `r` and that entry's id.
    fn rolled_over(folder: &Folder, named: &str, parent: &str, carried: &[Value]) -> PathBuf {
        let mut before = Value::Null;
        let mut wrote = Vec::new();
        for entry in carried {
            let mut entry = entry.clone();
            entry["parentId"] = before;
            before = entry["id"].clone();
            wrote.push(entry);
        }
        let leaf = before.as_str().expect("a log carries an entry");
        wrote.push(record(&format!("r{leaf}"), leaf, parent, leaf));
        folder.fork(named, Some(parent), &wrote)
    }

    /// Every stretch of the talk of `session` under `folder`, as
    /// the ids of its entries, the oldest first, with what the
    /// oldest stretch says is before it.
    fn all(folder: &Folder, session: &str) -> (String, Before) {
        let (mut here, mut stretch) = read(folder, session);
        let mut ids: Vec<String> = Vec::new();
        for _ in 0..64 {
            let held = stretch.entries.iter().map(|entry| entry.id.clone());
            ids.splice(0..0, held);
            if stretch.before != Before::More {
                return (ids.join(" "), stretch.before);
            }
            stretch = earlier(&mut here);
        }
        panic!("a case's talk said more is before it without end");
    }

    /// A stretch's entries by their ids, with what is before it.
    fn ids(stretch: &Stretch) -> (Vec<&str>, Before) {
        let ids = stretch.entries.iter().map(|entry| &*entry.id);
        (ids.collect(), stretch.before)
    }

    /// The talk of `session` under `folder`, read a piece of a
    /// hundred bytes at a time.
    fn read(folder: &Folder, session: &str) -> (Here, Stretch) {
        Here::within(&folder.0, session, 100).expect("the session's log is read")
    }

    /// The stretch before the oldest given.
    fn earlier(here: &mut Here) -> Stretch {
        here.earlier().expect("the log is read")
    }

    #[test]
    fn a_talk_is_its_log_s_end_and_the_talk_before_it_a_stretch_as_each_is_asked_for() {
        let folder = Folder::of("talk-here");
        let wrote = [
            typed("e1", &words("e1")),
            replied("e2", &words("e2")),
            json!({"type": "custom", "id": "e3", "customType": "standing"}),
            typed("e4", &words("e4")),
        ];
        let path = folder.log(LOG, None, &wrote);
        let (mut here, newest) = read(&folder, "s1");
        assert_eq!(ids(&newest), (vec!["e4"], Before::More), "its newest");
        let length = fs::metadata(&path).expect("the log").len();
        assert!(here.to > length / 2, "and no more of the log than that");
        // An entry that holds nothing is none of a stretch.
        assert_eq!(ids(&earlier(&mut here)), (vec!["e2"], Before::More));
        assert_eq!(ids(&earlier(&mut here)), (vec!["e1"], Before::Nothing));
        assert_eq!(ids(&earlier(&mut here)), (vec![], Before::Nothing));
        // A whole log in one piece is the whole talk at once.
        let (_, whole) = Here::of(&folder.0, "s1").expect("the log is read");
        assert_eq!(ids(&whole), (vec!["e1", "e2", "e4"], Before::Nothing));
        let none = Here::of(&folder.0, "s2").map(|(_, stretch)| stretch);
        let none = none.map_err(|why| why.kind());
        assert_eq!(none, Err(io::ErrorKind::NotFound), "no log of it here");
    }

    #[test]
    fn a_talk_is_the_branch_its_newest_entry_ends_and_none_he_left() {
        let folder = Folder::of("talk-here-branch");
        let mut first = typed("e1", &words("e1"));
        first["parentId"] = Value::Null;
        // He went back to its first and carried on from there, in a
        // log that holds an entry of no talk of his before it.
        let wrote = [
            typed("e0", &words("e0")),
            first,
            after("e1", "e2"),
            after("e2", "e3"),
            after("e1", "e4"),
            after("e4", "e5"),
        ];
        folder.log(LOG, None, &wrote);
        let (mut here, newest) = read(&folder, "s1");
        assert_eq!(ids(&newest), (vec!["e5"], Before::More), "its newest");
        assert_eq!(ids(&earlier(&mut here)), (vec!["e4"], Before::More));
        // What he left is passed over, and the talk's first says
        // that nothing is before it.
        assert_eq!(ids(&earlier(&mut here)), (vec!["e1"], Before::Nothing));
        let (_, whole) = Here::of(&folder.0, "s1").expect("the log is read");
        assert_eq!(ids(&whole), (vec!["e1", "e4", "e5"], Before::Nothing));
    }

    #[test]
    fn a_talk_gains_what_its_log_does_and_is_given_anew_where_he_went_back_in_it() {
        use std::io::Write;
        let folder = Folder::of("talk-here-gained");
        let path = folder.log(LOG, None, &[typed("e1", "One"), after("e1", "e2")]);
        let (mut here, _) = read(&folder, "s1");
        // Whether it was given anew, and the ids of what it gained.
        let gained = |here: &mut Here| {
            let (anew, entries) = match here.gained().expect("the log is read on") {
                Gained::Entries(entries) => (false, entries),
                Gained::Anew(stretch) => (true, stretch.entries),
            };
            let ids = entries.iter().map(|entry| entry.id.clone());
            (anew, ids.collect::<Vec<String>>().join(" "))
        };
        assert_eq!(gained(&mut here), (false, String::new()), "nothing");
        // An entry half written is one once its end is, and one
        // that holds nothing carries the talk on unsaid.
        let whole = after("e2", "e3").to_string();
        let (start, end) = whole.split_at(40);
        let mut held = fs::OpenOptions::new().append(true).open(&path);
        let held = held.as_mut().expect("the log");
        write!(held, "{start}").expect("half a line");
        assert_eq!(gained(&mut here), (false, String::new()), "half");
        let (mut begun, newest) = read(&folder, "s1");
        assert_eq!(ids(&newest).0, ["e2"], "read as one is half written");
        writeln!(held, "{end}").expect("the rest of it");
        assert_eq!(gained(&mut begun), (false, "e3".to_owned()), "its end");
        let note = json!({"type": "custom", "id": "e4", "parentId": "e3"});
        add(&path, &[note, after("e4", "e5")]);
        assert_eq!(gained(&mut here), (false, "e3 e5".to_owned()), "each");
        assert_eq!(gained(&mut here), (false, String::new()), "once");
        // He goes back to its second entry and carries on.
        add(&path, &[after("e2", "e6")]);
        assert_eq!(gained(&mut here), (true, "e6".to_owned()), "anew");
        assert_eq!(ids(&earlier(&mut here)), (vec!["e2"], Before::More));
        add(&path, &[after("e6", "e7")]);
        assert_eq!(gained(&mut here), (false, "e7".to_owned()), "and on");
        // A log cut short is said, and read anew by whoever asks.
        folder.log(LOG, None, &[typed("e9", "New")]);
        assert!(here.gained().is_err(), "a log cut short was read on");
    }

    #[test]
    fn a_talk_goes_on_into_the_logs_its_log_rolled_over_from() {
        let folder = Folder::of("talk-here-rolled");
        let log = |day: u8, session: &str| {
            format!("--src--/2026-12-{day:02}T10-00-00-000Z_{session}.jsonl")
        };
        let at = |named: &str| folder.0.join(named).to_string_lossy().into_owned();
        let state = |id: &str| json!({"type": "custom", "id": id, "customType": "standing"});
        let said = |id: &str| typed(id, &words(id));
        let (first, second, third) = (log(8, "s1"), log(9, "s2"), log(10, "s3"));
        let mut began = state("m1");
        began["parentId"] = Value::Null;
        let talk = [after("m1", "e1"), after("e1", "e2"), after("e2", "e3")];
        let path = folder.log(&first, None, &[began]);
        add(&path, &talk);
        add(&path, &[after("e3", "e4")]);
        // A log rolled over to carries the state and what the model
        // still saw of the one before, each by the id it had there.
        let carried = [state("m1"), said("e3"), said("e4")];
        let path = rolled_over(&folder, &second, &at(&first), &carried);
        add(&path, &[after("re4", "e5"), after("e5", "e6")]);
        let carried = [state("m1"), said("e5"), said("e6")];
        let path = rolled_over(&folder, &third, &at(&second), &carried);
        add(&path, &[after("re6", "e7")]);
        let all = |session: &str| all(&folder, session);
        let whole = ("e1 e2 e3 e4 e5 e6 e7".to_owned(), Before::Nothing);
        assert_eq!(all("s3"), whole, "each entry once, the oldest first");
        let (mut here, newest) = Here::of(&folder.0, "s3").expect("the log is read");
        assert_eq!(ids(&newest), (vec!["e5", "e6", "e7"], Before::More));
        assert_eq!(ids(&earlier(&mut here)), (vec!["e3", "e4"], Before::More));
        assert_eq!(
            ids(&earlier(&mut here)),
            (vec!["e1", "e2"], Before::Nothing)
        );
        // A log before it that is gone is talk that is missing,
        // after what the next one carried of it.
        fs::remove_file(folder.0.join(&second)).expect("a log is swept");
        assert_eq!(all("s3"), ("e5 e6 e7".to_owned(), Before::Missing));
        // One that says it rolled over from itself is read once.
        let own = log(11, "s4");
        rolled_over(&folder, &own, &at(&own), &[said("e1")]);
        assert_eq!(all("s4"), ("e1".to_owned(), Before::Nothing), "a ring");
        // A log that records two rollovers carried on by the last,
        // read a piece at a time or whole.
        folder.log(&log(12, "s5"), None, &[typed("a1", "Another's")]);
        let from = folder.log(&log(13, "s6"), None, &[typed("e1", "One")]);
        add(&from, &[after("e1", "e2")]);
        let twice = log(14, "s7");
        let path = rolled_over(&folder, &twice, &at(&log(12, "s5")), &[said("a1")]);
        let last = record("r2", "e4", &at(&log(13, "s6")), "e2");
        let talk = [
            after("ra1", "e3"),
            after("e3", "e4"),
            last,
            after("r2", "e5"),
        ];
        add(&path, &talk);
        let whole = ("e1 e2 a1 e3 e4 e5".to_owned(), Before::Nothing);
        assert_eq!(all("s7"), whole, "the last rollover, by pieces");
        let (mut here, _) = Here::of(&folder.0, "s7").expect("the log is read");
        let before = earlier(&mut here);
        assert_eq!(ids(&before), (vec!["e1", "e2"], Before::Nothing), "whole");
        // A record that names no entry is none, as the harness has
        // it, and a log's first entry then starts its talk.
        let mut bare = record("r1", "e1", &at(&log(13, "s6")), "e2");
        bare["data"] = json!({"parentSession": at(&log(13, "s6"))});
        let mut began = said("e1");
        began["parentId"] = Value::Null;
        folder.log(&log(18, "s9"), None, &[began, bare]);
        assert_eq!(all("s9"), ("e1".to_owned(), Before::Nothing), "no record");
        // An entry that follows one no log holds lacks that talk.
        folder.log(&log(15, "s8"), None, &[after("x1", "e1")]);
        assert_eq!(
            all("s8"),
            ("e1".to_owned(), Before::Missing),
            "none holds it"
        );
        // Logs further back than are followed are talk it lacks.
        let named =
            |day: usize| format!("--src--/2026-11-{:02}T10-00-00-000Z_f{day}.jsonl", day + 1);
        folder.log(&named(0), None, &[said("e0")]);
        for day in 1..=wrote::ROLLED + 1 {
            let carried = [said(&format!("e{}", day - 1))];
            let path = rolled_over(&folder, &named(day), &at(&named(day - 1)), &carried);
            let follows = format!("re{}", day - 1);
            add(&path, &[after(&follows, &format!("e{day}"))]);
        }
        let (ids, before) = all(&format!("f{}", wrote::ROLLED + 1));
        assert_eq!(before, Before::Missing, "a tenth log back");
        assert_eq!(ids.split(' ').count(), wrote::ROLLED + 2, "those followed");
    }

    #[test]
    fn an_entry_longer_than_a_piece_of_its_log_is_still_one() {
        let folder = Folder::of("talk-here-long");
        let long = "a long line of his".repeat(40);
        let wrote = [
            typed("e1", "One"),
            typed("e2", &long),
            typed("e3", &words("e3")),
        ];
        folder.log(LOG, None, &wrote);
        let (mut here, newest) = read(&folder, "s1");
        assert_eq!(ids(&newest), (vec!["e3"], Before::More), "its newest");
        let before = earlier(&mut here);
        let said = before.entries.iter().find(|entry| entry.id == "e2");
        let said = said.map(|entry| &*entry.parts);
        assert_eq!(said, Some(&[Part::Person(long)][..]), "the long one, whole");
        let whole = ("e1 e2 e3".to_owned(), Before::Nothing);
        assert_eq!(all(&folder, "s1"), whole, "and each entry once");
    }
}
