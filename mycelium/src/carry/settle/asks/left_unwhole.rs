//! The carries a node counted as left unwhole, written down so that
//! each stays counted however old it grows.
//!
//! A node counts the sessions it carried off that no settling says
//! whole elsewhere from its record of carries, which it reads only
//! as far back as settling looks. A carry older than that would
//! fall out of the count with nothing said of it whole, and the
//! machine it left could be stopped over what its session still
//! needs there. So the first count that finds a carry left unwhole
//! writes it down here, a line of `left-unwhole.jsonl` beside what
//! each settling said, and the carry is counted from this file from
//! then on.
//!
//! A carry leaves the file two ways, and by no age: a settling of
//! it says whole, or a newer carry of its session is kept, which is
//! then the one settled and counted. Whoever counts says which
//! those are ([`LeftUnwhole::leave`]); nothing here reads a
//! settling.
//!
//! A carry whose session came back and ended where it left can't
//! leave so: nothing settles it, and at any one count it reads as
//! one that left, ended here and running nowhere. What tells them
//! apart is that it was seen running here after its carry. So a
//! carry seen back is marked, `back_at` and when in its line, and a
//! marked carry isn't counted; one seen running on another machine
//! after has its mark taken off and is counted again
//! ([`LeftUnwhole::sight`]). Its line stays, so a sighting that
//! was wrong costs nothing.
//!
//! The file is read once, as its node first counts, and held in
//! memory from then on: the node is its one writer. A carry is
//! added as one line appended, which nothing waits on a disk for,
//! since a line lost to a machine's stop is a carry counted again
//! at the next count that finds it. A carry that leaves has the
//! whole file made aside and moved into place. Where a write
//! fails, what is held stands for this run of the node, the log
//! says so once, and the next write makes the whole file.
//!
//! It keeps [`KEPT_MOST`] carries and no more. Where it holds
//! them all, a carry marked back gives way to one found left, the
//! one marked longest first, which the log says once. A carry
//! found past those with none marked is not written down, which
//! the log says once, and whoever counts it does so only while it
//! reads it.

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read as _, Write as _};
use std::path::PathBuf;

use serde_json::{Value, json};

use super::super::Settler;
use crate::carry::kept::Kept;

/// The file of the carries counted as left unwhole, beside the one
/// of what each settling said of its carry.
const LEFT_UNWHOLE: &str = "left-unwhole.jsonl";

/// The most carries the file keeps.
pub const KEPT_MOST: usize = 256;

/// The most bytes of the file a node reads: far past what
/// [`KEPT_MOST`] lines hold.
const READ_MOST: u64 = 1 << 20;

/// What the file keeps of one carry beside its id.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Left {
    /// Its session.
    session: String,
    /// When it was first counted, as its line says it.
    at: String,
    /// When its session was seen back here, where it was and isn't
    /// seen elsewhere since.
    back: Option<String>,
}

/// What a line names the time its carry's session was seen back by.
const BACK_AT: &str = "back_at";

/// Where a count sees the session of a carry written down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sighted {
    /// Back on the machine it left.
    Back,
    /// Running on another machine.
    Away,
    /// Neither, which changes nothing of its carry.
    Nowhere,
}

impl Left {
    /// The carry `line` keeps, by its id; none where it names no
    /// carry, no session or no time. A mark that doesn't read as
    /// when it was laid is no mark, and the carry is counted.
    fn read(line: &str) -> Option<(String, Self)> {
        let line: Value = serde_json::from_str(line).ok()?;
        let said = |name: &str| line[name].as_str().filter(|said| !said.is_empty());
        let left = Self {
            session: said("session")?.to_owned(),
            at: said("at")?.to_owned(),
            back: said(BACK_AT).map(str::to_owned),
        };
        Some((said("carry")?.to_owned(), left))
    }

    /// The line that keeps it as `carry`'s, ended.
    fn line(&self, carry: &str) -> String {
        let mut line = json!({"carry": carry, "session": self.session, "at": self.at});
        if let Some(back) = &self.back {
            line[BACK_AT] = Value::from(back.as_str());
        }
        format!("{line}\n")
    }
}

/// The carries a node counted as left unwhole, as its file keeps
/// them and this run of the node holds them.
#[derive(Debug)]
pub struct LeftUnwhole {
    /// The file that keeps them.
    file: PathBuf,
    /// Each carry held, by its id.
    carries: BTreeMap<String, Left>,
    /// Whether the log was told that no more are kept.
    full: bool,
    /// Whether the log was told that a carry marked back gave way.
    gave_way: bool,
    /// Whether the file lacks something held here, a write of it
    /// having failed.
    behind: bool,
}

impl LeftUnwhole {
    /// The carries `file` keeps. No file keeps none. One that can't
    /// be read keeps none either, which the log says, as it says
    /// how many lines read as no carry and were passed over.
    fn read(file: PathBuf) -> Self {
        let mut held = Self {
            file,
            carries: BTreeMap::new(),
            full: false,
            gave_way: false,
            behind: false,
        };
        let mut text = Vec::new();
        let read = File::open(&held.file)
            .and_then(|file| file.take(READ_MOST).read_to_end(&mut text))
            .map(drop);
        match read {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => return held,
            Err(error) => {
                said!(
                    "which carries left unwhole couldn't be read, so each is counted only for \
                     the seven days settling looks back: {error}"
                );
                return held;
            }
        }
        let mut unread = 0_usize;
        for line in String::from_utf8_lossy(&text).lines() {
            match Left::read(line) {
                Some((carry, left)) if held.takes(&carry) => {
                    held.carries.insert(carry, left);
                }
                Some(_) => held.says_full(),
                None => unread += 1,
            }
        }
        if unread > 0 {
            said!(
                "{unread} lines of {} read as no carry that left unwhole and are passed over",
                held.file.display()
            );
        }
        held
    }

    /// Whether `carry` is held, or one more may be.
    fn takes(&self, carry: &str) -> bool {
        self.carries.contains_key(carry) || self.carries.len() < KEPT_MOST
    }

    /// Says in the log, once until a carry leaves, that no more
    /// carries are kept.
    fn says_full(&mut self) {
        if !self.full {
            said!(
                "{KEPT_MOST} carries that left unwhole are kept and no more: a carry past them \
                 is counted only for the seven days settling looks back, so the count is the \
                 least there are"
            );
        }
        self.full = true;
    }

    /// Whether `carry`, by its id, is held.
    #[must_use]
    pub fn holds(&self, carry: &str) -> bool {
        self.carries.contains_key(carry)
    }

    /// The session of each carry held.
    pub fn sessions(&self) -> impl Iterator<Item = &str> {
        self.carries.values().map(|left| left.session.as_str())
    }

    /// Holds `carry` as first counted at `now` and writes it down,
    /// where it isn't held already; false where [`KEPT_MOST`] are
    /// held, it is not among them and none of them is marked back
    /// to give way to it.
    pub fn add(&mut self, carry: &Kept, now: jiff::Timestamp) -> bool {
        if self.holds(&carry.id) {
            return true;
        }
        let gave_way = !self.takes(&carry.id) && self.gives_way();
        if !self.takes(&carry.id) {
            self.says_full();
            return false;
        }
        let left = Left {
            session: carry.said("session").to_owned(),
            at: now.to_string(),
            back: None,
        };
        let line = left.line(&carry.id);
        self.carries.insert(carry.id.clone(), left);
        let written = if self.behind || gave_way {
            self.put()
        } else {
            self.append(&line)
        };
        self.wrote(&written);
        true
    }

    /// Lets go the carry marked back the longest, where one is, for
    /// a carry found left to be held in its place, and says in the
    /// log, once, that it did: the carry let go is known nowhere
    /// after.
    fn gives_way(&mut self) -> bool {
        let marked = |(carry, left): (&String, &Left)| Some((left.back.clone()?, carry.clone()));
        let Some((_, longest)) = self.carries.iter().filter_map(marked).min() else {
            return false;
        };
        self.carries.remove(&longest);
        if !self.gave_way {
            said!(
                "{KEPT_MOST} carries that left unwhole are kept, the most, so one whose \
                 session came back here gives way to one found left unwhole, and nothing \
                 knows of it after"
            );
        }
        self.gave_way = true;
        true
    }

    /// Marks each carry held whose session `seen` says is back here,
    /// as of `now`, takes the mark off each it says is away, and
    /// writes the file anew where any mark moved. `seen` is asked of
    /// each carry by its id and its session.
    pub fn sight(&mut self, mut seen: impl FnMut(&str, &str) -> Sighted, now: jiff::Timestamp) {
        let mut moved = false;
        for (carry, left) in &mut self.carries {
            let back = match (seen(carry, &left.session), &left.back) {
                (Sighted::Back, None) => Some(now.to_string()),
                (Sighted::Away, Some(_)) => None,
                _ => continue,
            };
            left.back = back;
            moved = true;
        }
        if moved {
            let written = self.put();
            self.wrote(&written);
        }
    }

    /// How many carries held are counted: those not marked back.
    #[must_use]
    pub fn counted(&self) -> usize {
        let unmarked = |left: &&Left| left.back.is_none();
        self.carries.values().filter(unmarked).count()
    }

    /// Lets go each carry held that `gone` says has left, by its id
    /// and its session, and writes the file anew where any did.
    pub fn leave(&mut self, mut gone: impl FnMut(&str, &str) -> bool) {
        let before = self.carries.len();
        self.carries
            .retain(|carry, left| !gone(carry, &left.session));
        if self.carries.len() == before {
            return;
        }
        self.full = false;
        let written = self.put();
        self.wrote(&written);
    }

    /// Adds `line` to the file's end, making the file and its
    /// folder where there is none.
    fn append(&self, line: &str) -> io::Result<()> {
        if let Some(folder) = self.file.parent() {
            fs::create_dir_all(folder)?;
        }
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.file)?;
        file.write_all(line.as_bytes())
    }

    /// Writes every carry held to a file aside and moves it into
    /// place, so the file is whole whenever it is read.
    fn put(&self) -> io::Result<()> {
        let whole: String = (self.carries.iter())
            .map(|(carry, left)| left.line(carry))
            .collect();
        if let Some(folder) = self.file.parent() {
            fs::create_dir_all(folder)?;
        }
        let aside = self.file.with_extension("jsonl.new");
        fs::write(&aside, whole).and_then(|()| fs::rename(&aside, &self.file))
    }

    /// Notes how a write of the file went: one that failed is said
    /// in the log, once until a write is made.
    fn wrote(&mut self, written: &io::Result<()>) {
        if let Err(error) = written
            && !self.behind
        {
            said!(
                "which carries left unwhole couldn't be kept, so a node started afresh counts \
                 each only for the seven days settling looks back: {error}"
            );
        }
        self.behind = written.is_err();
    }
}

impl Settler {
    /// The carries this node counted as left unwhole, read from
    /// their file: for the one reading a run of the node makes.
    #[must_use]
    pub fn left_unwhole(&self) -> LeftUnwhole {
        LeftUnwhole::read(self.settles.kept.with_file_name(LEFT_UNWHOLE))
    }

    /// The files of what settling carries came to and of what each
    /// settling said of its carry, which a count of the carries
    /// left unwhole is made from beside the node's carries.
    #[must_use]
    pub fn counted_from(&self) -> [PathBuf; 2] {
        [self.settles.kept.clone(), self.carried_whole()]
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::carried;
    use super::*;

    /// The lines `file` holds, each read as JSON.
    fn lines(file: &std::path::Path) -> Vec<Value> {
        let text = fs::read_to_string(file).expect("the file reads");
        (text.lines())
            .map(|line| serde_json::from_str(line).expect("a line is JSON"))
            .collect()
    }

    /// A carry of `session`, ordered `hours` ago.
    fn carry_of(session: &str, hours: i64) -> Kept {
        let mut carry = carried(hours);
        carry.id = format!("{session}:{}", carry.at);
        carry.line["session"] = Value::from(session);
        carry
    }

    // A carry first counted is one line more in the file, a node
    // started afresh reads it back, and one counted twice is
    // written once.
    #[test]
    fn a_carry_counted_is_written_down_once_and_read_back() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("state").join(LEFT_UNWHOLE);
        let (harbour, quay) = (carry_of("s-harbour", 2), carry_of("s-quay", 1));
        let now = jiff::Timestamp::now();
        let mut left = LeftUnwhole::read(file.clone());
        assert!(!left.holds(&harbour.id), "no file holds none");
        assert!(left.add(&harbour, now), "the first is held");
        assert!(left.add(&quay, now), "and the second");
        assert!(left.add(&harbour, now), "one held already is held still");
        assert_eq!(
            lines(&file),
            vec![
                json!({"carry": harbour.id, "session": "s-harbour", "at": now.to_string()}),
                json!({"carry": quay.id, "session": "s-quay", "at": now.to_string()}),
            ],
            "each is written as it is first counted, and once"
        );
        let afresh = LeftUnwhole::read(file);
        assert!(
            afresh.holds(&harbour.id) && afresh.holds(&quay.id),
            "a node started afresh holds both"
        );
        assert_eq!(
            afresh.sessions().collect::<Vec<_>>(),
            ["s-harbour", "s-quay"],
            "with the session of each"
        );
    }

    // A carry that leaves is gone from the file, which is made anew
    // and whole; the others stand as they were written.
    #[test]
    fn a_carry_that_leaves_is_taken_out_of_the_file() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join(LEFT_UNWHOLE);
        let (harbour, quay) = (carry_of("s-harbour", 2), carry_of("s-quay", 1));
        let now = jiff::Timestamp::now();
        let mut left = LeftUnwhole::read(file.clone());
        assert!(left.add(&harbour, now) && left.add(&quay, now), "both held");
        left.leave(|carry, session| carry == harbour.id && session == "s-harbour");
        assert!(!left.holds(&harbour.id), "the one that left isn't held");
        assert_eq!(
            lines(&file),
            vec![json!({"carry": quay.id, "session": "s-quay", "at": now.to_string()})],
            "and the file keeps the other alone"
        );
        assert!(
            !file.with_extension("jsonl.new").exists(),
            "the file made aside was moved into place"
        );
        left.leave(|_, _| false);
        assert!(left.holds(&quay.id), "a leaving that names none takes none");
    }

    // The file keeps so many carries and no more: one past them is
    // refused, held and written nowhere, until one leaves.
    #[test]
    fn a_carry_past_the_most_kept_is_refused_until_one_leaves() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join(LEFT_UNWHOLE);
        let now = jiff::Timestamp::now();
        let mut left = LeftUnwhole::read(file.clone());
        let carries: Vec<Kept> = (0..=KEPT_MOST)
            .map(|one| carry_of(&format!("s-{one}"), 1))
            .collect();
        let (past, kept) = carries.split_last().expect("one past the most");
        for carry in kept {
            assert!(left.add(carry, now), "{} is within the most kept", carry.id);
        }
        assert!(!left.add(past, now), "one past the most kept is refused");
        assert!(!left.holds(&past.id), "and isn't held");
        assert_eq!(lines(&file).len(), KEPT_MOST, "nor written");
        let first = kept.first().expect("a first carry");
        left.leave(|carry, _| carry == first.id);
        assert!(
            left.add(past, now),
            "once one leaves it is held in its place"
        );
        assert_eq!(lines(&file).len(), KEPT_MOST, "and it is written");
    }

    // A line that reads as no carry is passed over and the rest
    // stand, and a file holding more than the most kept is read
    // only so far.
    #[test]
    fn a_line_that_reads_as_no_carry_is_passed_over() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join(LEFT_UNWHOLE);
        let at = jiff::Timestamp::now().to_string();
        let kept = json!({"carry": "s-quay:then", "session": "s-quay", "at": at});
        let torn = r#"{"carry": "s-torn:then", "sess"#;
        let nameless = json!({"session": "s-nameless", "at": at});
        fs::write(&file, format!("{torn}\n{nameless}\n\n{kept}\n")).expect("the file");
        let left = LeftUnwhole::read(file.clone());
        assert_eq!(
            left.sessions().collect::<Vec<_>>(),
            ["s-quay"],
            "the one line that reads is held, and the three that don't are not"
        );
        let many: Vec<String> = (0..KEPT_MOST + 3)
            .map(|one| json!({"carry": format!("s-{one}:then"), "session": "s", "at": at}))
            .map(|line| line.to_string())
            .collect();
        fs::write(&file, many.join("\n") + "\n").expect("a file past the most kept");
        let left = LeftUnwhole::read(file);
        assert_eq!(
            left.sessions().count(),
            KEPT_MOST,
            "a file past the most kept is held only so far"
        );
    }

    // A write that fails leaves what is held standing for this run,
    // and the next write that can be made makes the whole file, so
    // the carry the failed write lost is kept after all.
    #[test]
    fn a_carry_a_failed_write_lost_is_written_by_the_next() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let folder = dir.path().join("state");
        fs::write(&folder, "no folder").expect("a file where the folder would be");
        let file = folder.join(LEFT_UNWHOLE);
        let (harbour, quay) = (carry_of("s-harbour", 2), carry_of("s-quay", 1));
        let now = jiff::Timestamp::now();
        let mut left = LeftUnwhole::read(file.clone());
        assert!(
            left.add(&harbour, now),
            "it is held though it can't be kept"
        );
        assert!(left.holds(&harbour.id), "and stands for this run");
        fs::remove_file(&folder).expect("the file in the folder's way goes");
        fs::create_dir(&folder).expect("the folder");
        assert!(left.add(&quay, now), "the next is held");
        let written: Vec<Value> = (lines(&file).into_iter())
            .map(|line| line["session"].clone())
            .collect();
        assert_eq!(
            written,
            [json!("s-harbour"), json!("s-quay")],
            "and its write keeps the one the failed write lost too"
        );
    }

    // A carry seen back is marked in its line and counted no more,
    // which a node started afresh reads; seen away after, its mark
    // is taken off; and a sighting that moves no mark writes nothing.
    #[test]
    fn a_carry_seen_back_is_marked_and_one_seen_away_after_is_not() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join(LEFT_UNWHOLE);
        let (harbour, quay) = (carry_of("s-harbour", 2), carry_of("s-quay", 1));
        let now = jiff::Timestamp::now();
        let line = |carry: &Kept| {
            let session = carry.said("session");
            json!({"carry": carry.id, "session": session, "at": now.to_string()})
        };
        let mut left = LeftUnwhole::read(file.clone());
        assert!(left.add(&harbour, now) && left.add(&quay, now), "both held");
        assert_eq!(left.counted(), 2, "and both counted");
        let harbours = |_: &str, session: &str| match session {
            "s-harbour" => Sighted::Back,
            _ => Sighted::Nowhere,
        };
        left.sight(harbours, now);
        assert_eq!(left.counted(), 1, "the one seen back isn't counted");
        let mut marked = line(&harbour);
        marked[BACK_AT] = json!(now.to_string());
        assert_eq!(
            lines(&file),
            vec![marked, line(&quay)],
            "and its line says when it was seen back"
        );
        let afresh = LeftUnwhole::read(file.clone());
        assert_eq!(afresh.counted(), 1, "a node started afresh reads the mark");
        fs::remove_file(&file).expect("the file goes");
        left.sight(harbours, now);
        left.sight(|_, _| Sighted::Nowhere, now);
        assert!(
            !file.exists(),
            "a sighting that moves no mark writes nothing"
        );
        left.sight(|_, _| Sighted::Away, now);
        assert_eq!(left.counted(), 2, "seen away, it is counted again");
        assert_eq!(
            lines(&file),
            vec![line(&harbour), line(&quay)],
            "its mark taken off its line"
        );
    }

    // Where the file holds all it keeps, the carry marked back the
    // longest gives way to one found left, then the next; with none
    // marked, one found left is refused as it was.
    #[test]
    fn where_all_are_kept_the_carry_marked_back_longest_gives_way() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join(LEFT_UNWHOLE);
        let now = jiff::Timestamp::now();
        let earlier = now - jiff::SignedDuration::from_hours(1);
        let mut left = LeftUnwhole::read(file.clone());
        let carries: Vec<Kept> = (0..KEPT_MOST + 3)
            .map(|one| carry_of(&format!("s-{one}"), 1))
            .collect();
        let (kept, found) = carries.split_at(KEPT_MOST);
        for carry in kept {
            assert!(left.add(carry, now), "{} is within the most kept", carry.id);
        }
        let only = |back: &'static str| {
            move |_: &str, session: &str| match session {
                seen if seen == back => Sighted::Back,
                _ => Sighted::Nowhere,
            }
        };
        left.sight(only("s-5"), now);
        left.sight(only("s-3"), earlier);
        assert!(left.add(&found[0], now), "one found left is held");
        assert!(
            !left.holds(&kept[3].id) && left.holds(&kept[5].id),
            "in the place of the one marked back the longest"
        );
        assert!(left.add(&found[1], now), "and the next found left is held");
        assert!(!left.holds(&kept[5].id), "in the place of the other");
        assert!(
            !left.add(&found[2], now),
            "with none marked, one is refused"
        );
        assert_eq!(
            crate::lines::said_holding("gives way").len(),
            1,
            "and the log says once that one gave way"
        );
        let written = lines(&file);
        assert_eq!(written.len(), KEPT_MOST, "the file keeps as many");
        assert!(
            written.contains(
                &json!({"carry": found[1].id, "session": "s-257", "at": now.to_string()})
            ),
            "those held in their place among them"
        );
    }

    // A mark is when its carry's session was seen back, so one
    // that reads as no time is no mark: its carry is counted, as a
    // hand's word in the file would otherwise take one out of the
    // count for good.
    #[test]
    fn a_mark_that_reads_as_no_time_is_no_mark() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join(LEFT_UNWHOLE);
        let at = jiff::Timestamp::now().to_string();
        let line = |session: &str, back: Value| {
            let carry = format!("{session}:then");
            json!({"carry": carry, "session": session, "at": at, BACK_AT: back}).to_string()
        };
        let written = [
            line("s-quay", json!(at)),
            line("s-wren", json!("soon")),
            line("s-tern", json!("2026-13-41T00:00:00Z")),
            line("s-heron", json!(true)),
        ];
        fs::write(&file, written.join("\n") + "\n").expect("the file");
        let left = LeftUnwhole::read(file);
        assert_eq!(left.sessions().count(), 4, "each line's carry is held");
        assert_eq!(
            left.counted(),
            3,
            "and only the one marked by a time is out of the count"
        );
    }

    // The carry that gives way is the one marked back the longest
    // by when it was marked, however each time is written: one
    // written to the second is earlier than one written half a
    // second on, though its letters sort after.
    #[test]
    fn marks_give_way_by_when_they_were_laid_and_not_by_how_each_is_written() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join(LEFT_UNWHOLE);
        let at = jiff::Timestamp::now().to_string();
        let line = |one: usize, back: Option<&str>| {
            let (carry, session) = (format!("s-{one}:then"), format!("s-{one}"));
            let mut line = json!({"carry": carry, "session": session, "at": at});
            if let Some(back) = back {
                line[BACK_AT] = json!(back);
            }
            line.to_string()
        };
        let mut written: Vec<String> = (2..KEPT_MOST).map(|one| line(one, None)).collect();
        written.push(line(0, Some("2026-11-15T10:00:05Z")));
        written.push(line(1, Some("2026-11-15T10:00:05.5Z")));
        fs::write(&file, written.join("\n") + "\n").expect("the file");
        let mut left = LeftUnwhole::read(file);
        assert_eq!(
            left.counted(),
            KEPT_MOST - 2,
            "two of the most kept are marked"
        );
        assert!(
            left.add(&carry_of("s-found", 1), jiff::Timestamp::now()),
            "a carry not held is added past the most kept"
        );
        assert!(
            !left.holds("s-0:then") && left.holds("s-1:then"),
            "the one marked earlier gave way, and the one marked after it is held"
        );
    }
}
