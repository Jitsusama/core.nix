//! What a daemon's own whole survey says once it ends: what it walked
//! and read, in the journal, and in the log what it noted of the ledgers
//! and why a command it offered nothing won't run. And what a daemon's
//! passes say of the quests whose READMEs said nothing, as they change.

use super::Guard;
use crate::WARNING_LEVEL;
use crate::band::Band;
use crate::journal::Line;
use crate::survey::World;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// What the survey of `world`, begun at `at`, has to say in the journal,
/// taking from it what it read and couldn't.
pub(super) fn line(world: &mut World, at: f64) -> Line {
    Line::Survey {
        at,
        walked: world.walked,
        spared: world.spared,
        reads: std::mem::take(&mut world.reads),
        unread: std::mem::take(&mut world.unread),
        parked: std::mem::take(&mut world.parked),
        carried: std::mem::take(&mut world.carried),
        unkept: None,
    }
}

/// What a daemon has said and not seen mended, so each is said once.
#[derive(Default)]
pub(super) struct Said {
    /// Of the ledgers, each note when it's first noted.
    pub(super) ledgers: BTreeMap<PathBuf, crate::survey::LedgerNote>,
    /// Of the quests whose READMEs said nothing, each change of them.
    pub(super) quests: Unread,
    /// Of keeping the whole survey for a plan, each change of how it went.
    pub(super) keeping: Keeping,
    /// Of what a pass left only for a session that lives, each change
    /// of how many on a disk and in which band.
    pub(super) sessions: SessionsKept,
    /// Of what says which sessions go on and won't read, each change
    /// of it.
    pub(super) records: Unlisted,
    /// Of the quests a carry's marks hold, each change of what they
    /// come to.
    pub(super) carried: Option<crate::carried::Held>,
}

impl Said {
    /// Keeps what a survey's reading of the quests' `trees` and of
    /// the trees `held` found to say: the quests unread, the entries
    /// refused, and the sessions' records, the hosts' rosters, the
    /// markers of the parked and the brokers' records that won't
    /// read whole.
    pub(super) fn surveyed(
        &mut self,
        trees: &super::quest_trees::Trees,
        held: &super::quest_trees::Held,
    ) {
        self.quests.found(&trees.unread, &trees.refused);
        let unheld = held.as_ref().err().cloned();
        self.records
            .found(trees.unlisted.iter().cloned().chain(unheld).collect());
    }
}

/// How many builds and store roots a pass on each disk left only for
/// a session that lives, and in which band, as last said, by the
/// disk's device.
#[derive(Default)]
pub(super) struct SessionsKept(BTreeMap<u64, (Band, usize, usize)>);

impl SessionsKept {
    /// The line the guard's log wants of what a pass on `device` in
    /// `band`, at `when`, left only for a session that lives, and none
    /// while it is as many, in that band, as last said there: a disk
    /// that stays full has a pass every few minutes, and the same
    /// builds kept is one fact. Their bytes grow as they are built in,
    /// so they are said and not held to. The first pass to leave none
    /// after one that left some says so, once, since how long builds
    /// were held back is what its reader sets the time by; and the
    /// next that leaves any says so anew.
    pub(super) fn changed(
        &mut self,
        device: u64,
        kept: &crate::pass::SessionKept,
        band: Band,
        when: &str,
    ) -> Option<String> {
        let many = (band, kept.builds, kept.roots);
        if (kept.builds, kept.roots) == (0, 0) {
            self.0.remove(&device)?;
            return Some(crate::pass::session_kept_none_line(band, when));
        }
        if self.0.insert(device, many) == Some(many) {
            return None;
        }
        Some(crate::pass::session_kept_line(kept, band, when))
    }
}

/// Why each folder that says which sessions go on and won't read
/// doesn't, in order: as last said, and as the last survey found
/// them.
#[derive(Default)]
pub(super) struct Unlisted {
    said: Vec<String>,
    found: Vec<String>,
}

impl Unlisted {
    /// Keeps why each folder that wouldn't list didn't, as a survey
    /// found them.
    pub(super) fn found(&mut self, mut whys: Vec<String>) {
        whys.sort();
        whys.dedup();
        self.found = whys;
    }

    /// The line the guard's log wants of the folders the last
    /// survey found unread, and none while they are as last said:
    /// the sessions' records, a host's rosters, the markers of the
    /// parked and a broker's records. It asks for a hand while any
    /// won't list, or holds a file that won't open: until each
    /// reads, builds are kept as a live session's, every quest
    /// going's or, with a broker's records unread, every tree's, and
    /// the line of what a pass left for sessions counts builds no
    /// session may want. It says so once more when all read again.
    pub(super) fn changed(&mut self) -> Option<String> {
        if self.found == self.said {
            return None;
        }
        let line = match self.found.as_slice() {
            [] => "disk-guard: what says which sessions go on reads again, so a build is \
                   kept as a live session's only where one lives"
                .to_owned(),
            whys => format!(
                "{WARNING_LEVEL}disk-guard: what says which sessions go on won't read ({}), \
                 so builds are kept as a live session's until it does",
                whys.join("; ")
            ),
        };
        self.said.clone_from(&self.found);
        Some(line)
    }
}

/// What went wrong keeping the last whole survey, as last said.
#[derive(Default)]
pub(super) struct Keeping(Option<String>);

impl Keeping {
    /// The line that says how keeping a whole survey went, `kept`,
    /// where that isn't what was last said. A folder for the boot
    /// that refuses does so at every whole survey, up to hundreds a
    /// day, and is one fact while its reason stands. It asks for a
    /// hand, since until the folder takes one each survey is written
    /// to the disk, and says so once more when one is kept as meant.
    pub(super) fn changed(&mut self, kept: std::io::Result<()>) -> Option<String> {
        let wrong = kept.err().map(|error| error.to_string());
        if wrong == self.0 {
            return None;
        }
        let line = match &wrong {
            Some(wrong) => format!("{WARNING_LEVEL}disk-guard: keeping the survey: {wrong}"),
            None => "disk-guard: the survey is kept as it's meant to be again".to_owned(),
        };
        self.0 = wrong;
        Some(line)
    }
}

/// Why each quest that says nothing does, in order: as last said, and
/// as the last survey found them.
#[derive(Default)]
pub(super) struct Unread {
    said: Vec<String>,
    found: Vec<String>,
    /// The trees finished quests list, as the last look read them.
    over: BTreeSet<PathBuf>,
    /// Each entry a README lists that is no tree to clear by: those
    /// said, and those a look or a survey found since.
    refused: (BTreeSet<PathBuf>, BTreeSet<PathBuf>),
}

impl Unread {
    /// Keeps why each of the quests `unread` says nothing, as a look
    /// or a survey found them, and the entries `refused` that
    /// finished and idle quests list and it clears nothing by.
    pub(super) fn found(
        &mut self,
        unread: &[crate::workspaces::Unread],
        refused: &BTreeSet<PathBuf>,
    ) {
        self.refused.1.extend(refused.iter().cloned());
        let mut whys: Vec<String> = unread.iter().map(|quest| quest.why.clone()).collect();
        whys.sort();
        whys.dedup();
        self.found = whys;
    }

    /// Whether the last look or survey found a quest saying nothing.
    pub(super) fn any(&self) -> bool {
        !self.found.is_empty()
    }

    /// Keeps the trees finished quests list, `over`, as a look read
    /// them.
    pub(super) fn finished(&mut self, over: Vec<PathBuf>) {
        self.over = over.into_iter().collect();
    }

    /// The line the guard's log wants of the entries READMEs list
    /// that are no trees to clear by, each said once in a daemon's
    /// life: a concluded quest whose builds never go looked the same
    /// as one with none, and nothing told its README to mend. A line
    /// names a few and counts the rest, which no later line names:
    /// quests worked on other machines list trees that aren't on
    /// this one, some 190 lines of them in one home's READMEs on
    /// 12 December, and named three a look those were a line a
    /// minute for up to an hour after every start. It asks for no
    /// hand, since a quest may list a folder it never built in.
    pub(super) fn refused_anew(&mut self) -> Option<String> {
        let (said, found) = &mut self.refused;
        let found = std::mem::take(found);
        let anew: Vec<PathBuf> = found
            .into_iter()
            .filter(|tree| !said.contains(tree))
            .collect();
        let few = anew.iter().take(REFUSED_A_LINE);
        let names: Vec<String> = few.map(|tree| crate::quoted(tree)).collect();
        names.first()?;
        let more = match anew.len() - names.len() {
            0 => String::new(),
            others => format!(", and {others} more"),
        };
        said.extend(anew);
        Some(format!(
            "disk-guard: a hypha lists {}{more}, no tree to clear by: an entry that lies in \
             no folder walked for builds, or holds one, clears no build as its hypha's, and \
             a build goes with its hypha where the README lists its tree itself, inside \
             such a folder",
            names.join(", ")
        ))
    }

    /// Whether a survey offers what `tree`, noted as ended, left:
    /// any does while every quest reads, and while one says nothing
    /// only a finished quest's, which is spent whoever is unread.
    pub(super) fn offers(&self, tree: &PathBuf) -> bool {
        self.found.is_empty() || self.over.contains(tree)
    }

    /// The line the guard's log wants of the quests the last survey
    /// found saying nothing, and none while they are as last said: a
    /// survey reads them every time, and a quest unread for days is
    /// one fact. It asks for a hand while any is unread, since until
    /// each reads no tree's builds go as nobody's or as an idle
    /// quest's, and says so once more when all read again.
    pub(super) fn changed(&mut self) -> Option<String> {
        if self.found == self.said {
            return None;
        }
        let line = match self.found.as_slice() {
            [] => "disk-guard: every hypha's README reads again, so a tree's builds are \
                   cleared as nobody's or as an idle hypha's once more"
                .to_owned(),
            [first, more @ ..] => {
                let more = match more.len() {
                    0 => String::new(),
                    others => format!(", and {others} more won't read"),
                };
                format!(
                    "{WARNING_LEVEL}disk-guard: {first}{more}, so no tree's builds are cleared \
                     as nobody's or as an idle hypha's until every hypha's README reads and \
                     every folder of them lists"
                )
            }
        };
        self.said.clone_from(&self.found);
        Some(line)
    }
}

/// The most entries one line of those refused names: a README is text
/// a session wrote, and lists as many as it likes.
const REFUSED_A_LINE: usize = 3;

impl Guard {
    /// Journals what the last whole survey did, once: the roots it
    /// walked, the folders it spared and what it read of what. Only a
    /// daemon's own survey for its passes says so; a plan's, an
    /// explanation's and a status's say nothing. One that walked no root
    /// and read nothing it can tell of has nothing to say, unless a
    /// marker of a parked session told less than it should: that is said
    /// whatever was walked, since nothing else says it. So is a carry's
    /// mark over fourteen days old or one that can't be read, when it
    /// isn't what was last said. Beside it goes a line of what the
    /// quests a carry's mark holds come to, when that isn't what was
    /// last said. So is what a
    /// guard's first whole survey counted of sizes the guard before it
    /// never kept, none among them.
    pub(super) fn say_survey(&mut self) {
        let Some(mut said) = self.survey_said.take() else {
            return;
        };
        if let Line::Survey { unkept, .. } = &mut said {
            *unkept = self.sizes.unkept_walked();
        }
        let Line::Survey {
            at,
            walked,
            reads,
            parked,
            carried,
            unkept,
            ..
        } = &said
        else {
            return;
        };
        // What marks hold stands for as long as they do, and a survey
        // comes many times a day: it's said when it isn't what was last
        // said, none held included, once some were.
        let changed = match &self.said.carried {
            Some(last) => last != carried,
            None => *carried != crate::carried::Held::default(),
        };
        let told = *walked > 0
            || !reads.none()
            || !parked.1.is_empty()
            || (changed && carried.named())
            || unkept.is_some();
        let held = changed.then(|| Line::carried(*at, carried));
        if changed {
            self.said.carried = Some(carried.clone());
        }
        for line in told.then_some(&said).into_iter().chain(&held) {
            if let Err(error) = self.journal.write(line) {
                say!("disk-guard: journalling a survey: {error}");
            }
        }
    }

    /// Says why each command the whole survey just ended offered nothing
    /// has none, by the name its offer goes by, when that isn't what was
    /// last said of it, and keeps it as `unrun_why`: a whole survey left
    /// a command unoffered without a word, and a producer run only from
    /// a band, or podman, is heard by no other. It isn't rested, no
    /// look hearing it; and it says won't run, not didn't, since it says
    /// so whether or not a band would have run it. A whole survey judges
    /// every command configured, so what it has no word for is offered
    /// or gone from the configuration, and what was said of it goes, its
    /// rest too: only an offer dropped the words, so a command held by a
    /// keep let go since, and unoffered now for its folder, stayed held
    /// by that keep.
    pub(super) fn say_unoffered(&mut self) {
        self.forget_wont_run();
        let unoffered = std::mem::take(&mut self.unoffered);
        let memory = &mut self.memory;
        memory
            .unrun
            .retain(|source, _| unoffered.contains_key(source));
        memory
            .unrun_why
            .retain(|source, _| unoffered.contains_key(source));
        for (source, why) in unoffered {
            if self.memory.unrun_why.get(&source) == Some(&why) {
                continue;
            }
            say!("disk-guard: {source}'s command won't run, {why}");
            self.memory.unrun_why.insert(source, why);
        }
    }

    /// Keeps the whole survey that offered `offers` at `wall` for a
    /// plan to read, where one reads it: an account's plan reads its
    /// own guard's, and nothing reads the machine's, whose guard keeps
    /// none. One the folder for the boot refuses is kept beside the
    /// memory, where a plan reads it, and one nothing takes leaves a
    /// plan the last kept, or to survey for itself: either is said
    /// once, while it stands.
    pub(super) fn keep_survey(&mut self, wall: f64, offers: &[crate::survey::Offer]) {
        if self.config.scope != crate::config::Scope::User {
            return;
        }
        let kept = crate::surveyed::Surveyed::new(wall, offers);
        let kept = crate::surveyed::save(self.boot.as_deref(), self.state(), &kept);
        if let Some(line) = self.said.keeping.changed(kept) {
            say!("{line}");
        }
    }

    /// Says what the last look or survey found of the quests that say
    /// nothing, where that isn't what was last said. Only a daemon's
    /// looks and passes say so, as with the ledgers: a plan's guard
    /// would say it each run, a level mark and all, to a terminal.
    pub(super) fn say_quests(&mut self) {
        let said = &mut self.said;
        let lines = [said.quests.changed(), said.records.changed()];
        for line in lines.into_iter().flatten() {
            say!("{line}");
        }
        if let Some(line) = self.said.quests.refused_anew() {
            say!("{line}");
        }
    }

    /// Dates each of the quests `unread` in the guard's memory, for
    /// its account to say how long nothing has been cleared for it:
    /// by its last write as the look that first found it unread saw
    /// it, and no later than that look, at `now`. A README written
    /// again and still unread keeps its date, where its last write
    /// would begin the account's day anew each time, and one dated
    /// ahead of the clock is unread from the look. One that reads
    /// again is forgotten.
    pub(super) fn date_quests(&mut self, unread: &[crate::workspaces::Unread], now: f64) {
        let dated = &mut self.memory.quests_unread;
        dated.retain(|at, _| unread.iter().any(|quest| &quest.at == at));
        for quest in unread {
            let since = quest.since.map_or(now, |since| since.min(now));
            dated.entry(quest.at.clone()).or_insert(since);
        }
    }

    /// Says what the last whole survey noted of mycelium's ledgers that is
    /// new, as `LedgerNotes::anew` judges it: a quest kept whole for a
    /// ledger that can't be read stays until someone sees why, and nothing
    /// but the guard's log would show it. Only the daemon's own surveys say
    /// them; a plan or an explain surveys with a guard of its own, which
    /// would say every note each run, a level mark and all, to a terminal.
    /// What's said is kept only in memory, so a daemon's start says each
    /// again.
    pub(super) fn say_ledgers(&mut self) {
        let notes = std::mem::take(&mut self.ledgers_noted);
        for (path, note) in notes.anew(&mut self.said.ledgers) {
            say!("{}", note.line(&path));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Keeping, SessionsKept, Unlisted, Unread};
    use crate::band::Band;
    use crate::pass::SessionKept;
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    #[test]
    fn how_keeping_the_survey_went_is_said_as_it_changes_and_once() {
        let mut said = Keeping::default();
        let refused = |why: &str| Err(std::io::Error::other(why.to_owned()));
        assert_eq!(said.changed(Ok(())), None, "kept, and said");
        let line = said
            .changed(refused("/run/1: no room"))
            .expect("refused, unsaid");
        let wants_a_hand = format!("{}disk-guard: keeping the survey: ", crate::WARNING_LEVEL);
        assert_eq!(line, format!("{wants_a_hand}/run/1: no room"), "the line");
        assert_eq!(said.changed(refused("/run/1: no room")), None, "said twice");
        let other = said.changed(refused("/run/1: not a folder"));
        assert!(other.is_some(), "another reason, unsaid");
        let again = said.changed(Ok(())).expect("kept again, unsaid");
        assert!(
            again.starts_with("disk-guard: ") && again.ends_with(" again"),
            "kept again asks for a hand, or isn't said as mended: {again}"
        );
        assert_eq!(said.changed(Ok(())), None, "kept again, said twice");
    }

    #[test]
    fn the_quests_that_wont_read_are_said_as_they_change_and_once() {
        let mut said = Unread::default();
        let mut changed = |unread: Vec<String>| {
            let unread = unread.into_iter().map(|why| crate::workspaces::Unread {
                at: std::path::PathBuf::new(),
                why,
                since: None,
            });
            said.found(&unread.collect::<Vec<_>>(), &BTreeSet::new());
            said.changed()
        };
        assert_eq!(changed(Vec::new()), None, "with every quest read");
        let (one, two) = (
            "\"/q/B/README.md\" opens".to_owned(),
            "\"/q/A\": gone".to_owned(),
        );
        let line = changed(vec![one.clone()]).expect("a quest unread is said");
        let wants_a_hand = format!("{}disk-guard: {one}, so no tree's", crate::WARNING_LEVEL);
        assert!(line.starts_with(&wants_a_hand), "{line}");
        assert_eq!(changed(vec![one.clone()]), None, "said once");
        // Two are said by the least, however a folder lists them.
        let both = changed(vec![one.clone(), two.clone(), one.clone()]);
        let both = both.expect("another unread is a change");
        let counted = format!("disk-guard: {two}, and 1 more won't read, so no tree's");
        assert!(both.contains(&counted), "{both}");
        assert_eq!(changed(vec![two, one]), None, "in any order");
        let again = changed(Vec::new()).expect("that all read again is said");
        assert!(
            again.starts_with("disk-guard: every hypha's README reads again"),
            "{again}"
        );
    }

    #[test]
    fn an_entry_that_is_no_tree_to_clear_by_is_said_when_new_and_never_again() {
        let mut said = Unread::default();
        let mut anew = |refused: &[&str]| {
            let refused: BTreeSet<PathBuf> = refused.iter().map(PathBuf::from).collect();
            // As a look and a survey each hand in what they read.
            said.found(&[], &refused);
            said.found(&[], &refused);
            said.refused_anew()
        };
        assert_eq!(anew(&[]), None, "with nothing refused");
        let both = anew(&["/b", "/a"]).expect("two unsaid");
        let named = "disk-guard: a hypha lists \"/a\", \"/b\", no tree to clear by: an";
        assert!(both.starts_with(named), "{both}");
        assert_eq!(anew(&["/a", "/b"]), None, "both said");
        let third = anew(&["/b", "/c"]).expect("one more, unsaid");
        let alone = "disk-guard: a hypha lists \"/c\", no tree to clear by: an entry";
        assert!(
            third.starts_with(alone),
            "said with those said before: {third}"
        );
        assert_eq!(anew(&[]), None, "none found, and those said forgotten");
        assert_eq!(
            anew(&["/a", "/c"]),
            None,
            "said again once they went unfound"
        );
        // A line names a few and counts the rest, said with them.
        let many = ["/a", "/c", "/d", "/e", "/f", "/g", "/h"];
        let first = anew(&many).expect("five unsaid");
        let few = "lists \"/d\", \"/e\", \"/f\", and 2 more, no tree";
        assert!(first.contains(few), "{first}");
        assert_eq!(anew(&many), None, "those a line counted had another");
    }

    // The line of what a pass left for sessions is said as the count
    // on a disk changes, of builds or of roots, and as its band does;
    // a pass alike says nothing, another disk's has a count of its
    // own, and the first pass to leave none says so, once.
    #[test]
    fn what_passes_left_for_sessions_is_said_as_its_count_or_its_band_changes() {
        let mut said = SessionsKept::default();
        let mut say = |device, builds, roots, band| {
            let kept = SessionKept {
                builds,
                bytes: 1 << 30,
                roots,
            };
            let line = said.changed(device, &kept, band, "then")?;
            Some(line.contains("no longer left"))
        };
        let (left, none) = (Some(false), Some(true));
        for (step, (device, builds, roots, band, line)) in [
            (1, 1, 0, Band::NearlyFull, left),
            (1, 1, 0, Band::NearlyFull, None),
            (1, 2, 0, Band::NearlyFull, left),
            (1, 2, 1, Band::NearlyFull, left),
            (1, 2, 1, Band::Filling, left),
            (2, 0, 0, Band::NearlyFull, None),
            (2, 2, 1, Band::Filling, left),
            (1, 2, 1, Band::Filling, None),
            (1, 0, 0, Band::Healthy, none),
            (1, 0, 0, Band::Healthy, None),
            (1, 1, 0, Band::NearlyFull, left),
            (2, 0, 0, Band::Filling, none),
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(
                say(device, builds, roots, band),
                line,
                "at step {step} a pass on disk {device} while {band:?} that left {builds} \
                 builds and {roots} roots said, or didn't, that it left some or none"
            );
        }
    }

    // Records that won't list are one fact while they are the same,
    // however often a survey finds them, and listing again is said
    // once. The line asks for a hand and says why each won't.
    #[test]
    fn records_that_wont_list_are_said_as_they_change_and_as_they_list_again() {
        let mut said = Unlisted::default();
        assert_eq!(said.changed(), None, "said with nothing found");
        let whys = || vec!["'/b': denied".to_owned(), "'/a': not a folder".to_owned()];
        said.found(whys());
        let line = said.changed().expect("records that won't list went unsaid");
        assert!(
            line.starts_with(crate::WARNING_LEVEL)
                && line.contains("('/a': not a folder; '/b': denied)"),
            "the line asks no hand or says other than why each won't list: {line}"
        );
        said.found(whys());
        assert_eq!(said.changed(), None, "the same records said twice");
        said.found(vec!["'/a': not a folder".to_owned()]);
        assert!(said.changed().is_some(), "one fewer went unsaid");
        said.found(Vec::new());
        let line = said.changed().expect("listing again went unsaid");
        assert!(line.contains("reads again"), "{line}");
        assert_eq!(said.changed(), None, "listing again said twice");
    }
}
