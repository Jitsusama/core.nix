//! How far each file crossing to another machine in pieces has been
//! asked for, as this process sent it: kept in memory alone, for
//! whoever waits on a quest reaching a machine to tell one still
//! crossing from one that stopped. A file whole there is said by the
//! machine's own word of what it holds ([`super::ledger::Ledger`]);
//! between two of those words a large file says nothing, though each
//! piece of it is asked for here.
//!
//! What is kept leads what the machine holds, by as many pieces as it
//! asks ahead: it says the file is alive and crossing, never how much
//! of it has landed.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use super::exchange::{HANDOVER, Places};
use super::ledger::shared_of;
use super::reached::lacking;
use super::settle::State;
use super::tree::Quest;

/// How far one file has been asked for by one machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Crossing {
    /// Where the furthest piece sent of it ended, in bytes.
    pub asked: u64,
    /// How long the file was as that piece was read.
    pub len: u64,
    /// When `asked` last grew or began again: a piece asked for again
    /// moves nothing, but the first of a file crossing again.
    pub at: Instant,
    /// How often it began again at this length since it last crossed
    /// whole ([`AGAIN_AT_MOST`]).
    pub again: u8,
    /// Whether a piece was asked past where the file had got since it
    /// last began: what lies between never crossed, so its end
    /// reached past that says nothing of the whole.
    pub gap: bool,
}

/// How often a file as long as it was begins again from its start: a
/// link that dropped asks it from its start once it is back, and may
/// drop again. Past that a first piece asked short of where the file
/// had got moves nothing, so an end that asks its start over and over
/// moves a quest at rest only so far: each file three times its own
/// length at most. Our round on #1444 (2026-12-07, F19): with every
/// such ask beginning it again, two asks in turn read as movement for
/// as long as a carry waits at all. A file that crossed whole, each
/// piece asked from where the one before ended up to its end, is as
/// one new, and may begin again as often: its bytes did cross, as a
/// log written over at one length does each time it is carried. Our
/// round on #1518 (2026-12-07, F2, F14, F19): the count came back
/// only with a change of length, for as long as the node ran, so such
/// a file's third crossing read as still from its first piece to its
/// last and failed the carry waiting on it.
const AGAIN_AT_MOST: u8 = 2;

/// The most files kept at once, past any quest's files in flight on a
/// machine's links. One more puts out the one that grew longest ago.
const KEPT_AT_MOST: usize = 4096;

/// Each file asked for in pieces, by the machine that asked, its quest
/// and its key.
#[derive(Default)]
struct Kept(HashMap<(String, String, String), Crossing>);

impl Kept {
    /// Keeps that `machine` was sent the piece of `file` of `quest`
    /// from `from` to `asked`, of a file `len` long, read at `now`. A piece
    /// is sent at whatever offset its asker names, one past the file's
    /// end too, of no bytes, so it is kept as ending no further than
    /// the file does. And a file whose length changed crosses again
    /// from its start, so how far the one before it was asked says
    /// nothing of it: it is kept from this piece. So is one as long
    /// as it was whose first piece is asked short of where it had
    /// got: it crosses again, as one changed to the same length does,
    /// and each piece after reads as further. Until 7 December 2026
    /// it read as still until it passed where it was, and a carry
    /// waiting on it saw nothing move. A piece from anywhere else
    /// asked twice moves nothing, and nor does its first once it has
    /// begun again [`AGAIN_AT_MOST`] times at one length since it last
    /// crossed whole: its end reached with no piece asked past where
    /// it had got since it began. One asked past there, its last piece
    /// alone or no bytes at its end, moves it once and gives no count
    /// back, or two asks in turn would read as movement without end.
    /// Answers whether the file begins with this piece: its first, of
    /// a file kept at no length or another, or one that begins again.
    fn asked(
        &mut self,
        (machine, quest, file): (&str, &str, &str),
        (from, asked, len): (u64, u64, u64),
        now: Instant,
    ) -> bool {
        let key = (machine.to_owned(), quest.to_owned(), file.to_owned());
        let asked = asked.min(len);
        if let Some(kept) = self.0.get_mut(&key) {
            let again = from == 0 && asked < kept.asked && kept.again < AGAIN_AT_MOST;
            let further = asked > kept.asked;
            let begins = from == 0 && (kept.len != len || again);
            if kept.len != len {
                kept.again = 0;
                kept.gap = from > 0;
            } else if again {
                kept.again += 1;
                kept.gap = false;
            } else if further {
                kept.gap |= from > kept.asked;
                if asked == len && !kept.gap {
                    kept.again = 0;
                }
            }
            if kept.len != len || further || again {
                kept.asked = asked;
                kept.at = now;
            }
            kept.len = len;
            return begins;
        }
        if self.0.len() >= KEPT_AT_MOST {
            let oldest = (self.0.iter())
                .min_by_key(|(_, kept)| kept.at)
                .map(|(key, _)| key.clone());
            if let Some(oldest) = oldest {
                self.0.remove(&oldest);
            }
        }
        let kept = Crossing {
            asked,
            len,
            at: now,
            again: 0,
            gap: from > 0,
        };
        self.0.insert(key, kept);
        from == 0
    }

    /// Each file of `quest` that `machine` asked for in pieces, by key.
    fn crossing(&self, machine: &str, quest: &str) -> BTreeMap<String, Crossing> {
        (self.0.iter())
            .filter(|((to, id, _), _)| to == machine && id == quest)
            .map(|((_, _, file), kept)| (file.clone(), *kept))
            .collect()
    }
}

/// What this process's links sent in pieces, whichever link sent it.
static KEPT: LazyLock<Mutex<Kept>> = LazyLock::new(Mutex::default);

/// What is kept, whatever a holder that panicked left: each entry is
/// written whole.
fn kept() -> MutexGuard<'static, Kept> {
    KEPT.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The length past which the log names a file as it begins to cross,
/// 10 MB: the quest and the file a link's bytes go on.
const SAID_PAST: u64 = 10_000_000;

/// Keeps that `machine` was sent the piece at `at`, `piece` bytes long,
/// of the file `file` of `quest`, `len` bytes long in all, and names
/// in the log one longer than [`SAID_PAST`] as it begins.
pub fn asked(to: (&str, &str, &str), at: u64, piece: usize, len: u64) {
    let piece = u64::try_from(piece).unwrap_or(u64::MAX);
    let begins = kept().asked(to, (at, at.saturating_add(piece), len), Instant::now());
    if begins && len > SAID_PAST {
        let (machine, quest, file) = to;
        said!("{quest}: a file of {len} bytes begins to cross to {machine} in pieces: {file}");
    }
}

/// How far each file of `quest` that `machine` asked this process for
/// in pieces has been asked for, by key. A file it holds whole by now
/// may still be among them.
#[must_use]
pub fn crossing(machine: &str, quest: &str) -> BTreeMap<String, Crossing> {
    kept().crossing(machine, quest)
}

/// What of a quest has yet to reach another machine, as this machine
/// last kept it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Uncrossed {
    /// How many files this machine holds that the other hasn't said it
    /// holds as they stand here. At most that many are still to cross:
    /// one a worker is never sent for its size is counted too.
    pub files: usize,
    /// How long those files are, together, in bytes, as last seen here:
    /// one changed too lately for its length to be kept is as long as
    /// it lies on disk now.
    pub bytes: u64,
    /// How far those among them crossing in pieces have been asked for
    /// through this process, together, in bytes ([`crossing`]): nothing
    /// in a process whose links carry none of them.
    pub asked: u64,
}

/// What of `quest` has yet to reach `to` ([`Uncrossed`]), or `None` where
/// `to` has said nothing of the quest yet. Read from the ledger as last
/// kept, never scanned nor held, so a wait that looks every moment
/// takes nothing from the links carrying the files: a change here not
/// yet looked at isn't counted, and what `to` took since its last word
/// still is, which only delays what a reader sees move.
///
/// # Errors
///
/// When `quest` isn't a quest's id, or its ledger can't be read.
pub fn owed(places: &Places, quest: &str, to: &str) -> io::Result<Option<Uncrossed>> {
    let ledger = places.ledgers().look(quest)?;
    let Some(theirs) = ledger.theirs.get(to).or_else(|| ledger.read.get(to)) else {
        return Ok(None);
    };
    let shared = places.quest(quest, &ledger).record_waits(ledger.aside);
    let here: BTreeMap<String, State> = (ledger.files.iter())
        .filter(|(key, entry)| {
            entry.hash.is_some() && shared_of(key).is_some_and(|one| shared.carries(&one))
        })
        .map(|(key, entry)| (key.clone(), entry.state()))
        .collect();
    let pieces = crossing(to, quest);
    let mut owed = Uncrossed::default();
    for key in lacking(&here, theirs) {
        owed.files += 1;
        let kept = (ledger.files.get(&key))
            .and_then(|entry| entry.seen)
            .map(|seen| seen.len);
        let len = kept.or_else(|| on_disk(&shared, &key)).unwrap_or(0);
        owed.bytes = owed.bytes.saturating_add(len);
        let asked = pieces.get(&key).map_or(0, |one| one.asked);
        owed.asked = owed.asked.saturating_add(asked);
    }
    Ok(Some(owed))
}

/// The sessions among `read` whose done file, under `here`'s own
/// folder of `quest`'s handover, `to` hasn't said it holds as a
/// carry read it on this disk, each given with the hash of what the
/// carry read, or none where it read none; or `None` where `to` has
/// said nothing of the quest yet. Read from the ledger as last kept,
/// as [`owed`] is, and no file from the disk: the carry reads each
/// as it reads one to start from, so nothing left at a done file's
/// name holds this. One the carry read nothing of is owed, and so is
/// one this machine's ledger has yet to look at, or last looked at
/// before it was written again, whatever `to` says, so the done file
/// of an earlier carry that `to` holds never stands for one written
/// since.
///
/// # Errors
///
/// When `quest` isn't a quest's id, or its ledger can't be read.
pub fn done_owed(
    places: &Places,
    quest: &str,
    (here, to): (&str, &str),
    read: &[(&str, Option<&str>)],
) -> io::Result<Option<Vec<String>>> {
    let ledger = places.ledgers().look(quest)?;
    let Some(theirs) = ledger.theirs.get(to).or_else(|| ledger.read.get(to)) else {
        return Ok(None);
    };
    let held = |session: &str, stands: Option<&str>| {
        let key = done_key(here, session);
        let kept = ledger.files.get(&key)?;
        let looked = stands.is_some() && kept.hash.as_deref() == stands;
        let here = BTreeMap::from([(key, kept.state())]);
        Some(looked && lacking(&here, theirs).is_empty())
    };
    let owed = read
        .iter()
        .filter(|(session, stands)| held(session, *stands) != Some(true));
    Ok(Some(
        owed.map(|(session, _)| (*session).to_owned()).collect(),
    ))
}

/// Whether this machine's own part of each of `read` stands: the
/// carry read its done file on this disk, and the ledger of `quest`
/// as last kept holds that file, under `here`'s own folder of the
/// handover, by the hash the carry read. Where it does, a session
/// still owed ([`done_owed`]) lacks nothing but the other machine's
/// word of it; where it doesn't, the session is owed whatever that
/// machine holds, by this machine's own read or its ledger's look.
///
/// # Errors
///
/// When `quest` isn't a quest's id, or its ledger can't be read.
pub fn done_looked(
    places: &Places,
    quest: &str,
    here: &str,
    read: &[(&str, Option<&str>)],
) -> io::Result<bool> {
    let ledger = places.ledgers().look(quest)?;
    let looked = |(session, stands): &(&str, Option<&str>)| {
        let kept = ledger.files.get(&done_key(here, session));
        stands.is_some() && kept.is_some_and(|kept| kept.hash.as_deref() == *stands)
    };
    Ok(read.iter().all(looked))
}

/// The key a quest's ledger keeps the done file of `session` by,
/// under the folder of its handover that the machine `here` writes.
fn done_key(here: &str, session: &str) -> String {
    let short = crate::carry::through::short_host(here);
    let name = format!("{session}{}", crate::carry::through::DONE);
    format!("scratch/{HANDOVER}/{short}/{name}")
}

/// How long the file at `key` lies on this disk, following no link, or
/// nothing where it can't be told: a file written within the ledger's
/// grain of its last scan has no length kept, as a carry's handover
/// often is when its share begins.
fn on_disk(quest: &Quest, key: &str) -> Option<u64> {
    let path = quest.path_of(&shared_of(key)?).ok()?;
    let found = fs::symlink_metadata(path).ok()?;
    found.is_file().then_some(found.len())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;
    use std::time::{Duration, Instant};

    use super::{
        Crossing, KEPT_AT_MOST, Kept, Places, Uncrossed, asked, crossing, done_owed, owed,
    };

    const QUEST: &str = "QEST-20261115-HARBOR";

    #[test]
    fn a_piece_further_on_moves_it_and_one_asked_again_moves_nothing() {
        let mut kept = Kept::default();
        let began = Instant::now();
        let later = began + Duration::from_secs(30);
        let file = ("tern", QUEST, "scratch/handover/skiff/s.jsonl");
        kept.asked(file, (0, 65_536, 1_000_000), began);
        kept.asked(file, (65_536, 131_072, 1_000_000), began);
        kept.asked(file, (131_072, 196_608, 1_000_000), later);
        // A piece short of there asked for again, as an end may at any
        // time.
        let again = later + Duration::from_secs(30);
        kept.asked(file, (65_536, 131_072, 1_000_000), again);
        assert_eq!(
            kept.crossing("tern", QUEST).into_iter().collect::<Vec<_>>(),
            [(
                file.2.to_owned(),
                Crossing {
                    asked: 196_608,
                    len: 1_000_000,
                    at: later,
                    again: 0,
                    gap: false,
                }
            )],
            "the furthest it was asked, and when that grew"
        );
    }

    #[test]
    fn a_piece_past_the_files_end_ends_with_it_and_a_file_of_another_length_begins_again() {
        let mut kept = Kept::default();
        let began = Instant::now();
        let later = began + Duration::from_secs(30);
        let file = ("tern", QUEST, "scratch/handover/skiff/s.jsonl");
        let of = |kept: &Kept| {
            let one = kept.crossing("tern", QUEST)[file.2];
            (one.asked, one.len, one.at)
        };
        // An end may ask a piece at any offset, and is sent one of no
        // bytes past the file's end.
        kept.asked(file, (u64::MAX, u64::MAX, 1_000_000), began);
        assert_eq!(of(&kept), (1_000_000, 1_000_000, began), "no further");
        // Changed here as it crossed, it is asked from its start.
        kept.asked(file, (0, 65_536, 1_200_000), later);
        assert_eq!(of(&kept), (65_536, 1_200_000, later), "begun again");
    }

    #[test]
    fn another_machines_or_quests_files_arent_said() {
        let mut kept = Kept::default();
        let now = Instant::now();
        kept.asked(("tern", QUEST, "record/a"), (0, 10, 10), now);
        kept.asked(("heron", QUEST, "record/b"), (0, 10, 10), now);
        kept.asked(
            ("tern", "QEST-20261115-ANCHOR", "record/c"),
            (0, 10, 10),
            now,
        );
        let said: Vec<String> = kept.crossing("tern", QUEST).into_keys().collect();
        assert_eq!(said, ["record/a"]);
    }

    #[test]
    fn one_more_than_it_keeps_puts_out_the_one_that_grew_longest_ago() {
        let mut kept = Kept::default();
        let began = Instant::now();
        for file in 0..KEPT_AT_MOST {
            let at = began + Duration::from_secs(u64::try_from(file).expect("a small count"));
            kept.asked(("tern", QUEST, &format!("record/{file}")), (0, 1, 1), at);
        }
        // The first grows again, so the second is the oldest now.
        let late = began + Duration::from_secs(100_000);
        kept.asked(("tern", QUEST, "record/0"), (0, 2, 2), late);
        kept.asked(("tern", QUEST, "record/new"), (0, 1, 1), late);
        let said = kept.crossing("tern", QUEST);
        assert_eq!(said.len(), KEPT_AT_MOST, "never more than it keeps");
        assert!(
            said.contains_key("record/0")
                && said.contains_key("record/new")
                && !said.contains_key("record/1"),
            "the one that grew longest ago went"
        );
    }

    #[test]
    fn what_a_link_sent_is_read_by_whoever_waits_in_this_process() {
        // A name of its own, as every test in this process shares it.
        let quest = "QEST-20261115-CROSSING";
        asked(("tern", quest, "record/a"), 65_536, 100, 70_000);
        let said = crossing("tern", quest);
        assert_eq!(
            said.get("record/a").map(|one| (one.asked, one.len)),
            Some((65_636, 70_000)),
            "where its piece ended, and how long the file is"
        );
    }

    #[test]
    fn a_file_past_ten_megabytes_is_named_in_the_log_as_its_first_piece_goes() {
        let quest = "QEST-20261216-LARGE1";
        let (large, small) = ("scratch/built/large.tar", "scratch/built/small.tar");
        asked(("tern", quest, small), 0, 65_536, 10_000_000);
        for at in [0, 65_536, 131_072] {
            asked(("tern", quest, large), at, 65_536, 10_000_001);
        }
        let said =
            format!("{quest}: a file of 10000001 bytes begins to cross to tern in pieces: {large}");
        assert_eq!(
            crate::lines::said_holding(quest),
            [said],
            "the quest, the file, its length and where it goes, said once and of no file shorter"
        );
    }

    // A hub's carry of 7 December 2026: its log crossed again from its
    // start, as long as before, and read as still until it passed where
    // the first crossing had got.
    #[test]
    fn a_file_asked_again_from_its_start_at_the_same_length_begins_again() {
        let mut kept = Kept::default();
        let began = Instant::now();
        let file = ("tern", QUEST, "scratch/handover/skiff/s.jsonl");
        let of = |kept: &Kept| {
            let one = kept.crossing("tern", QUEST)[file.2];
            (one.asked, one.at)
        };
        for at in [0, 65_536, 131_072] {
            kept.asked(file, (at, at + 65_536, 1_000_000), began);
        }
        assert_eq!(of(&kept), (196_608, began), "as far as its pieces went");

        let later = began + Duration::from_secs(30);
        kept.asked(file, (0, 65_536, 1_000_000), later);
        assert_eq!(
            of(&kept),
            (65_536, later),
            "its first piece again begins it again, and that is when it last moved"
        );
        let after = later + Duration::from_secs(30);
        kept.asked(file, (65_536, 131_072, 1_000_000), after);
        assert_eq!(of(&kept), (131_072, after), "so the next piece is further");
    }

    // Our round on #1444 (2026-12-07, F19): an end may ask a file from
    // its start as often as it likes, and each such ask began it again,
    // so two asks in turn read as movement without end.
    #[test]
    fn a_file_begins_again_only_so_often_at_one_length() {
        let mut kept = Kept::default();
        let began = Instant::now();
        let file = ("tern", QUEST, "scratch/handover/skiff/s.jsonl");
        let of = |kept: &Kept| {
            let one = kept.crossing("tern", QUEST)[file.2];
            (one.asked, one.at)
        };
        let mut now = began;
        let mut pieces = |kept: &mut Kept, len: u64| {
            for at in [0, 65_536] {
                now += Duration::from_secs(1);
                kept.asked(file, (at, at + 65_536, len), now);
            }
            now
        };
        let first = pieces(&mut kept, 1_000_000);
        // Its first piece twice, with nothing between, is no crossing
        // again: it ends where the file had got.
        let mut alone = Kept::default();
        alone.asked(file, (0, 65_536, 1_000_000), began);
        alone.asked(file, (0, 65_536, 1_000_000), first);
        assert_eq!(of(&alone), (65_536, began), "asked twice, it moved once");

        let mut last = first;
        // A link that dropped asks it from its start, and may drop again.
        for again in 1..=2 {
            last = pieces(&mut kept, 1_000_000);
            assert_eq!(of(&kept), (131_072, last), "begun again, time {again}");
        }
        pieces(&mut kept, 1_000_000);
        assert_eq!(
            of(&kept),
            (131_072, last),
            "asked from its start once more, it moves nothing: a file going nowhere is still"
        );
        // Changed here, it is another file's worth to cross.
        pieces(&mut kept, 1_200_000);
        let once_more = pieces(&mut kept, 1_200_000);
        assert_eq!(
            of(&kept),
            (131_072, once_more),
            "and begins again as before"
        );
    }

    // Our round on #1518 (2026-12-07, F2, F14, F19): how often a file
    // had begun again came back only with a change of its length, for
    // as long as the node ran, so one of a fixed length that crossed
    // whole a third time read as still from its first piece to its
    // last, and a carry waiting on it past five minutes failed.
    #[test]
    fn a_file_that_crossed_whole_begins_again_as_often_as_one_new() {
        let mut kept = Kept::default();
        let file = ("tern", QUEST, "scratch/handover/skiff/s.jsonl");
        let len = 196_608;
        let of = |kept: &Kept| {
            let one = kept.crossing("tern", QUEST)[file.2];
            (one.asked, one.at)
        };
        let mut now = Instant::now();
        let mut whole = |kept: &mut Kept| {
            for at in [0, 65_536, 131_072] {
                now += Duration::from_secs(1);
                kept.asked(file, (at, at + 65_536, len), now);
            }
            now
        };
        whole(&mut kept);
        for again in 1..=4 {
            let last = whole(&mut kept);
            assert_eq!(
                of(&kept),
                (len, last),
                "it crossed whole before, so it crosses again, time {again}"
            );
        }
    }

    // What bounds an end that asks a file's start over and over must
    // hold for one that asks its end too: a piece past where the file
    // had got, the empty one at its end among them, crosses nothing of
    // what lies between, so it buys no beginning again.
    #[test]
    fn a_files_end_asked_past_a_gap_buys_no_beginning_again() {
        let file = ("tern", QUEST, "scratch/handover/skiff/s.jsonl");
        let len = 1_000_000;
        let of = |kept: &Kept| {
            let one = kept.crossing("tern", QUEST)[file.2];
            (one.asked, one.at)
        };
        let cases: [(&str, &[(u64, u64)]); 3] = [
            ("its last piece alone", &[(0, 65_536), (934_464, len)]),
            ("no bytes at its end", &[(0, 65_536), (len, len)]),
            (
                "a piece further on, then its last",
                &[(0, 65_536), (868_928, 934_464), (934_464, len)],
            ),
        ];
        for (case, asks) in cases {
            let mut kept = Kept::default();
            let mut now = Instant::now();
            let mut round = |kept: &mut Kept| {
                for &(from, to) in asks {
                    now += Duration::from_secs(1);
                    kept.asked(file, (from, to, len), now);
                }
                now
            };
            round(&mut kept);
            let mut last = round(&mut kept);
            for _ in 1..super::AGAIN_AT_MOST {
                last = round(&mut kept);
            }
            for more in 1..=3 {
                round(&mut kept);
                assert_eq!(
                    of(&kept),
                    (len, last),
                    "{case}: begun again as often as it may, it is still, time {more}"
                );
            }
        }
    }

    fn put(at: &Path, text: &str) {
        fs::create_dir_all(at.parent().expect("a file has a folder")).expect("made");
        fs::write(at, text).expect("written");
    }

    /// Skiff's places, sharing a quest of its own name with a README
    /// and a handover file, both in its ledger as kept.
    fn skiff(dir: &Path, quest: &str) -> Places {
        let places = Places {
            quests: dir.join("quests"),
            scratch: dir.join("scratch"),
            home: dir.join("home"),
            state: dir.join("state"),
        };
        put(&places.record(quest).join("README.md"), "# Shared\n");
        let handover = places.scratch.join(quest).join("handover/skiff");
        put(&handover.join("one.done.json"), "{}\n");
        places.offer(quest, &[]).expect("shared");
        let mut held = places.ledgers().hold(quest).expect("held");
        let shared = places.quest(quest, &held.ledger);
        held.ledger.scan(&shared, "skiff").expect("scanned");
        held.keep().expect("kept");
        places
    }

    /// The sessions among `sessions` whose done file skiff owes `to`.
    fn done_owed_of(
        places: &Places,
        quest: &str,
        to: &str,
        sessions: &[&str],
    ) -> Option<Vec<String>> {
        // Each as a carry would read it: whole, from skiff's folder.
        let folder = places.scratch.join(quest).join("handover/skiff");
        let hash = |session: &&str| {
            let read = fs::read(folder.join(format!("{session}.done.json"))).ok()?;
            Some(crate::share::tree::content(&read).hash)
        };
        let read: Vec<(&str, Option<String>)> =
            sessions.iter().map(|one| (*one, hash(one))).collect();
        let read: Vec<(&str, Option<&str>)> = read
            .iter()
            .map(|(session, hash)| (*session, hash.as_deref()))
            .collect();
        done_owed(places, quest, ("skiff", to), &read).expect("read")
    }

    // KP0L6A's 262fc126, 8 December 2026: a carry asks no start until
    // the machine it goes to says it holds each done file as it
    // stands here.
    #[test]
    fn a_done_file_is_owed_a_machine_until_it_says_it_holds_it_as_it_stands_here() {
        let quest = "QEST-20261115-OWED02";
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = skiff(dir.path(), quest);
        assert_eq!(
            done_owed_of(&places, quest, "tern", &["one"]),
            None,
            "nothing can be told of a machine that said nothing of the quest"
        );
        let says_tern_holds = |files| {
            let mut held = places.ledgers().hold(quest).expect("held");
            held.ledger.theirs.insert("tern".to_owned(), files);
            held.keep().expect("kept");
        };
        says_tern_holds(std::collections::BTreeMap::new());
        assert_eq!(
            done_owed_of(&places, quest, "tern", &["one", "two"]),
            Some(vec!["one".to_owned(), "two".to_owned()]),
            "one it doesn't hold, and one this machine's ledger never saw"
        );
        let all = places.ledgers().look(quest).expect("looked").states();
        says_tern_holds(all);
        assert_eq!(
            done_owed_of(&places, quest, "tern", &["one"]),
            Some(Vec::new()),
            "none once it says it holds it as it stands here"
        );
        // Written again since this machine's ledger last looked, as a
        // second carry's is: what tern holds is the older one.
        let handover = places.scratch.join(quest).join("handover/skiff");
        put(&handover.join("one.done.json"), "{\"again\": true}\n");
        assert_eq!(
            done_owed_of(&places, quest, "tern", &["one"]),
            Some(vec!["one".to_owned()]),
            "one written again since the ledger looked is owed whatever tern holds"
        );
    }

    #[test]
    fn what_a_machine_hasnt_said_it_holds_is_owed_it_with_how_far_it_was_asked() {
        // A name of its own, as every test in this process shares what
        // is kept.
        let quest = "QEST-20261115-OWED01";
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = skiff(dir.path(), quest);
        assert_eq!(
            owed(&places, quest, "tern").expect("read"),
            None,
            "a machine that said nothing of the quest is owed nothing that can be told"
        );

        let says_tern_holds = |files| {
            let mut held = places.ledgers().hold(quest).expect("held");
            held.ledger.theirs.insert("tern".to_owned(), files);
            held.keep().expect("kept");
        };
        says_tern_holds(std::collections::BTreeMap::new());
        let whole = Uncrossed {
            files: 2,
            bytes: 12,
            asked: 0,
        };
        assert_eq!(
            owed(&places, quest, "tern").expect("read"),
            Some(whole),
            "each file it holds none of, and how long they are"
        );

        asked(("tern", quest, "record/README.md"), 0, 5, 9);
        // Another machine's pieces, and a file's that isn't owed.
        asked(("heron", quest, "record/README.md"), 0, 9, 9);
        asked(("tern", quest, "record/gone.md"), 0, 7, 7);
        assert_eq!(
            owed(&places, quest, "tern").expect("read"),
            Some(Uncrossed { asked: 5, ..whole }),
            "how far its own pieces of what is owed were asked"
        );

        let all = places.ledgers().look(quest).expect("looked").states();
        says_tern_holds(all);
        assert_eq!(
            owed(&places, quest, "tern").expect("read"),
            Some(Uncrossed::default()),
            "nothing once it says it holds each as it stands here"
        );
    }

    /// The sessions among `read`, each with the hash of its done file
    /// as a carry read it, or none where it read none, that skiff
    /// owes `to`.
    fn done_owed_as_read(
        places: &Places,
        quest: &str,
        to: &str,
        read: &[(&str, Option<&str>)],
    ) -> Option<Vec<String>> {
        done_owed(places, quest, ("skiff", to), read).expect("read")
    }

    // The council on the wait for done files (000112), 8 December
    // 2026: what a machine holds was judged against each done file
    // as a bare read of it here found it, at every look, and a pipe
    // left at a done file's name holds such a read for good. The
    // carry reads each as it reads one to start from, and says here
    // what it read.
    #[test]
    fn a_done_file_is_held_only_as_the_carry_read_it() {
        use crate::share::tree::content;
        let quest = "QEST-20261115-OWED03";
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = skiff(dir.path(), quest);
        let all = places.ledgers().look(quest).expect("looked").states();
        let mut held = places.ledgers().hold(quest).expect("held");
        held.ledger.theirs.insert("tern".to_owned(), all);
        held.keep().expect("kept");
        let stands = content(b"{}\n").hash;
        assert_eq!(
            done_owed_as_read(&places, quest, "tern", &[("one", Some(&stands))]),
            Some(Vec::new()),
            "held as the carry read it"
        );
        assert_eq!(
            done_owed_as_read(&places, quest, "tern", &[("one", None)]),
            Some(vec!["one".to_owned()]),
            "one the carry read nothing of is owed, whatever stands at its name"
        );
        let other = content(b"{\"other\": true}\n").hash;
        assert_eq!(
            done_owed_as_read(&places, quest, "tern", &[("one", Some(&other))]),
            Some(vec!["one".to_owned()]),
            "and so is one it read otherwise than this machine's ledger last saw it"
        );
    }
}
