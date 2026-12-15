//! Makes the summarizer's room out of the whole machine's idle cache,
//! as root, for the account's summarizer, which can't.
//!
//! The account's own asks reach only the groups under its manager
//! (freed.rs). On 15 December 2026, with the laptop as full as a
//! working day keeps it, the two groups they may ask held 8157 MiB of
//! file cache that nothing mapped, and with the summarizer's own group
//! 12893, where the model takes 14626: no asking inside the account
//! made its room, and the memory free had reached the model's size in
//! one hour of the 72 before. Another 7781 MiB of file cache sat at the
//! top of the tree, in the system's groups and in none, where only
//! root may ask. So a summary waited for a room nothing could make.
//!
//! Here root asks the tree's own root for file cache alone, a step at
//! a time with a pause after each, as freed.rs asks a group and with
//! its loop. The asker does that reclaim itself, so no other program
//! waits in it, and the kernel takes from every group by what it holds
//! above its floors, as its own reclaim does through the day: what
//! Joel is using keeps what its floors keep. No more is asked than the
//! cache nothing maps and no floor keeps, weighed again before each
//! ask, and the asking ends the moment any floor at the top of the
//! tree is taken from across one. What it costs is the cache of work
//! in the background, about half of all the machine holds for a model
//! this size, which that work reads back from the disk afterwards.
//!
//! It runs for whoever connects to its socket (the machine's
//! modules/call-transcripts/nixos.nix says who may), takes nothing
//! from them but the connection, and answers on it: a line before each
//! ask, and a last line that says how it ended, `made`, or `short` or
//! `spent` with why, as ask.rs ends a load it turns back. The line
//! before each ask is how it knows the summarizer still waits: the
//! daemon ends the summarizer the second a call starts, a line to a
//! closed connection fails, and the asking ends there, having taken no
//! more than the step under way. A round that asked for cache is
//! followed by none for ten minutes, whoever asks, since any program
//! of the account's may connect and each round costs the machine its
//! cache: its time is kept as its first ask is made, so a round ended
//! at its work rests the next as one that ended by itself does. One
//! turned back for that rest is said as `rested`, and the summarizer
//! then asks its own groups as on a machine with no such making. So
//! is one whose time can't be kept or read: it asks for nothing, since
//! nothing would hold the next back, and says `rested` with why.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::ask::{self, Unloaded};
use crate::freed::{self, GROUPS, Lists, Memory, Reclaimed};

/// What the machine's cache is asked as: the one group of this asking.
const MACHINE: &str = "the machine";

/// How long after a round that asked for cache none is begun.
const REST: Duration = Duration::from_mins(10);

/// How long the summarizer waits for the room's making to say how it
/// ended: a round is twice the room's steps at the most, each an ask
/// and a pause, so a few minutes; past this nothing is coming.
const WAIT: Duration = Duration::from_mins(10);

/// How a room's making by the machine ended, as its last line says it.
#[derive(Debug, PartialEq, Eq)]
pub enum Rooted {
    /// The model's size is free.
    Made,
    /// It's short, and nothing was asked for it.
    Short(String),
    /// It's short still, after the kernel took asks for it.
    Spent(String),
    /// The machine makes none now: a round asked too lately, or this
    /// one's time can't be kept or read.
    Rested(String),
    /// The machine wasn't asked, or didn't say how it ended.
    Unasked(String),
}

impl Rooted {
    /// The last line a making says on its connection.
    fn line(&self) -> String {
        match self {
            Self::Made => "made".to_owned(),
            Self::Short(why) | Self::Unasked(why) => format!("short {why}"),
            Self::Spent(why) => format!("spent {why}"),
            Self::Rested(why) => format!("rested {why}"),
        }
    }

    /// What a making whose last line was `last` came to; unasked where
    /// it said none, or one that says no ending.
    fn said_as(last: Option<&str>) -> Self {
        match last.map(|line| line.split_once(' ').unwrap_or((line, ""))) {
            Some(("made", "")) => Self::Made,
            Some(("short", why)) if !why.is_empty() => Self::Short(why.to_owned()),
            Some(("spent", why)) if !why.is_empty() => Self::Spent(why.to_owned()),
            Some(("rested", why)) if !why.is_empty() => Self::Rested(why.to_owned()),
            Some(_) => Self::Unasked(
                "the machine's making of its room ended without saying how".to_owned(),
            ),
            None => Self::Unasked("the machine's making of its room said nothing".to_owned()),
        }
    }
}

/// Asks the machine, at `socket`, to make the summarizer's room, waits
/// for it, and gives how it ended.
pub fn asked_at(socket: &Path) -> Rooted {
    let unasked = |why: io::Error| Rooted::Unasked(format!("{}: {why}", socket.display()));
    let stream = match UnixStream::connect(socket) {
        Ok(stream) => stream,
        Err(why) => return unasked(why),
    };
    if let Err(why) = stream.set_read_timeout(Some(WAIT)) {
        return unasked(why);
    }
    let mut last = None;
    for line in BufReader::new(stream).lines() {
        match line {
            Ok(line) => last = Some(line),
            Err(why) => return unasked(why),
        }
    }
    Rooted::said_as(last.as_deref())
}

/// The whole machine's memory, asked at the root of its tree of groups.
pub struct Machine<W: Write> {
    /// The root of the tree of groups.
    groups: PathBuf,
    /// Where the kernel says its memory, `/proc` but in a case.
    proc: PathBuf,
    /// The lists the kernel ranks pages by, which say what is idle.
    lists: Lists,
    /// Whoever waits for the room, told of each ask before it is made.
    waits: W,
    /// The file whose time says when a round last asked for cache,
    /// until this round's first ask has written it.
    stamp: Option<PathBuf>,
    /// Why this round's time wasn't kept, where an ask was turned back
    /// for that.
    unmarked: Option<String>,
    /// How often each group at the top of the tree had said its floors
    /// were taken from, as last read; none before the first read.
    floors: Option<BTreeMap<PathBuf, u64>>,
    /// How often a floor has been taken from since the first read.
    rose: u64,
}

impl<W: Write> Machine<W> {
    /// The machine this runs on, for whoever `waits`, its round's time
    /// kept in `stamp`.
    fn here(waits: W, stamp: &Path) -> Self {
        Self::in_tree(
            Path::new(GROUPS),
            Path::new("/proc"),
            Lists::here(),
            waits,
            stamp,
        )
    }

    /// A machine whose tree of groups is in `groups` and whose kernel
    /// says its memory in `proc`, ranking pages by `lists`.
    fn in_tree(groups: &Path, proc: &Path, lists: Lists, waits: W, stamp: &Path) -> Self {
        Self {
            groups: groups.to_owned(),
            proc: proc.to_owned(),
            lists,
            waits,
            stamp: Some(stamp.to_owned()),
            unmarked: None,
            floors: None,
            rose: 0,
        }
    }
}

impl<W: Write> Memory for Machine<W> {
    fn free(&mut self) -> Result<u64, String> {
        freed::free_by(&self.proc)
    }

    fn available(&mut self) -> Result<u64, String> {
        freed::available_by(&self.proc)
    }

    /// The cache in the whole tree that nothing maps and no write
    /// holds, less what the floors of the groups at its top keep, each
    /// worked out as freed.rs works out a group's.
    fn idle(&mut self) -> Result<Vec<(String, u64)>, String> {
        let all = freed::idle_of(&self.groups, self.lists)?;
        let kept = freed::kept_by(&freed::inside(&self.groups)?, self.lists)?;
        Ok(vec![(MACHINE.to_owned(), all.saturating_sub(kept))])
    }

    /// Everything: the root of the tree keeps no floor of its own.
    fn spare(&mut self) -> Result<u64, String> {
        Ok(u64::MAX)
    }

    /// How often a soft floor anywhere has been taken from since this
    /// was first read, by the count of each group at the top of the
    /// tree, which takes in those inside it; none where none of them
    /// says. Each group is held to its own count at the read before,
    /// so one that ended between two reads hides no other's rise, and
    /// one that began between them counts whole.
    fn taken(&mut self, _: &str) -> Option<u64> {
        let now: BTreeMap<PathBuf, u64> = freed::inside(&self.groups)
            .ok()?
            .into_iter()
            .filter_map(|group| {
                let count = freed::floor_taken_from(&group).ok()?;
                Some((group, count))
            })
            .collect();
        if now.is_empty() {
            return None;
        }
        if let Some(before) = &self.floors {
            self.rose += now
                .iter()
                .map(|(group, count)| count.saturating_sub(before.get(group).copied().unwrap_or(0)))
                .sum::<u64>();
        }
        self.floors = Some(now);
        Some(self.rose)
    }

    fn ask(&mut self, _: &str, bytes: u64) -> io::Result<()> {
        // Said first: where nobody hears it, nobody waits for the room.
        // Of no kind of the write's own, as the stamp's below.
        writeln!(self.waits, "asks for {} MiB", bytes >> 20)
            .and_then(|()| self.waits.flush())
            .map_err(|_| io::Error::other("nobody waits for its room any more"))?;
        // The round's time is kept before its first ask, not at its
        // end: one ended at its work has cost the machine cache too. A
        // round that can't be marked asks for nothing: the next would
        // be held back by nothing, and a folder that takes no write is
        // a machine that can least spare its cache.
        if let Some(stamp) = &self.stamp {
            if let Err(why) = fs::write(stamp, "") {
                let why = format!("the round's time isn't kept in {}: {why}", stamp.display());
                self.unmarked = Some(why.clone());
                // Of no kind of the write's own: freed.rs reads one
                // kind as an ask the kernel met in part.
                return Err(io::Error::other(why));
            }
            self.stamp = None;
            self.unmarked = None;
        }
        freed::asked_in(&self.groups, bytes)
    }

    fn pause(&mut self, time: Duration) {
        std::thread::sleep(time);
    }

    fn reclaimed(&mut self) -> Result<Reclaimed, String> {
        freed::reclaimed_by(&self.proc)
    }
}

/// Makes the room of the model in `dir` out of the machine's idle
/// cache, for whoever is on this process's standing output, and says
/// there how it ended. `stamp` is the file whose time says when a round
/// last asked for cache. It fails in no way: a room it couldn't make is
/// said on the connection, and the journal has why.
pub fn serve(dir: &Path, stamp: &Path) {
    let ended = match ask::size_of(dir) {
        Ok(size) => rested(stamp, SystemTime::now())
            .unwrap_or_else(|| Machine::here(io::stdout(), stamp).round(size)),
        Err(why) => Rooted::Short(format!("its model's size isn't read: {why}")),
    };
    eprintln!(
        "call-transcripts: the machine's making ended: {}",
        ended.line()
    );
    // Nobody left to hear it is no failure of the making.
    let _ = writeln!(io::stdout(), "{}", ended.line());
}

impl<W: Write> Machine<W> {
    /// Makes a model of `size` bytes its room out of this machine and
    /// gives how that ended: as [`made`] does, but that a round whose
    /// time wasn't kept, which so asked for nothing however it ended,
    /// is said as one the machine doesn't make, so the summarizer asks
    /// its own groups and the machine's cache isn't counted as asked.
    fn round(&mut self, size: u64) -> Rooted {
        let ended = made(size, self);
        match self.unmarked.take() {
            Some(why) => Rooted::Rested(format!("{why}, so the machine asks for nothing")),
            None => ended,
        }
    }
}

/// Why no round is begun at `now`: one asked for cache within [`REST`]
/// of it by `stamp`'s time, or that time can't be read, which would
/// hold no round back. None where the stamp isn't there, or where its
/// time is ahead of `now`: a clock set back costs one round, whose
/// first ask sets the stamp right.
fn rested(stamp: &Path, now: SystemTime) -> Option<Rooted> {
    let asked = match fs::metadata(stamp).and_then(|stamp| stamp.modified()) {
        Ok(asked) => asked,
        Err(why) if why.kind() == io::ErrorKind::NotFound => return None,
        Err(why) => {
            return Some(Rooted::Rested(format!(
                "when a round last asked for its room isn't read in {}: {why}, so none is begun",
                stamp.display()
            )));
        }
    };
    let ago = now.duration_since(asked).ok()?;
    (ago < REST).then(|| {
        Rooted::Rested(format!(
            "a round asked for its room {} s ago, and none is begun within {} min of one",
            ago.as_secs(),
            REST.as_secs() / 60
        ))
    })
}

/// Makes a model of `size` bytes its room out of `memory`, as ask.rs
/// makes one before a load and with its lines, and gives how that
/// ended.
fn made(size: u64, memory: &mut dyn Memory) -> Rooted {
    let unread = |why: String| Rooted::Short(format!("the memory free isn't read: {why}"));
    let room = size + ask::SPARE;
    let free = match memory.free() {
        Ok(free) => free,
        Err(why) => return unread(why),
    };
    if free >= room {
        eprintln!("call-transcripts: {}", ask::room_free(room, free));
        return Rooted::Made;
    }
    if let Err(short) = ask::within_reach(size, free, memory) {
        return turned_back(short);
    }
    let asked = ask::make_room(room, free, memory);
    match memory.free() {
        Ok(free) if free >= size => Rooted::Made,
        Ok(free) => turned_back(ask::short_of_the_model(size, free, asked)),
        Err(why) => unread(why),
    }
}

/// How a making ended that ask.rs's gates turned back as `unloaded`.
fn turned_back(unloaded: Unloaded) -> Rooted {
    match unloaded {
        Unloaded::Short(why) | Unloaded::Failed(why) => Rooted::Short(why),
        Unloaded::Spent(why) => Rooted::Spent(why),
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixListener;

    use super::*;
    use crate::freed::stand_in::{GIB, Stood};

    const MIB: u64 = 1 << 20;

    /// A group in `folder` holding `current` bytes, `floor` of them
    /// kept by its soft floor, with `file` bytes of cache on each of
    /// the older lists that nothing maps, its floor taken from `low`
    /// times.
    fn group(folder: &Path, current: u64, floor: u64, file: u64, low: u64) {
        fs::create_dir_all(folder).unwrap();
        fs::write(folder.join("memory.current"), format!("{current}\n")).unwrap();
        fs::write(folder.join("memory.min"), "0\n").unwrap();
        fs::write(folder.join("memory.low"), format!("{floor}\n")).unwrap();
        fs::write(folder.join("memory.events"), format!("low {low}\nhigh 0\n")).unwrap();
        stat(folder, file);
    }

    /// What a group's `memory.stat` says of `file` bytes of cache on
    /// each list, none of it mapped or being written.
    fn stat(folder: &Path, file: u64) {
        fs::write(
            folder.join("memory.stat"),
            format!(
                "inactive_file {file}\nactive_file {file}\nfile_mapped 0\nfile_dirty 0\n\
                 file_writeback 0\n"
            ),
        )
        .unwrap();
    }

    /// The machine whose tree of groups is in `dir`, ranked by the
    /// older lists, with whoever `waits`, its round's time kept in
    /// `asked` there.
    fn machine_in<W: Write>(dir: &Path, waits: W) -> Machine<W> {
        Machine::in_tree(dir, dir, Lists::Older, waits, &dir.join("asked"))
    }

    #[test]
    fn the_machines_idle_cache_is_the_trees_less_what_the_floors_at_its_top_keep() {
        let dir = tempfile::tempdir().unwrap();
        // The root says its cache and keeps no count of its own.
        stat(dir.path(), 500 * MIB);
        // Under its floor: all 200 MiB of its cache is kept.
        group(
            &dir.path().join("user.slice"),
            300 * MIB,
            400 * MIB,
            100 * MIB,
            0,
        );
        // 50 MiB above its floor: that much of its 300 may go.
        group(
            &dir.path().join("system.slice"),
            350 * MIB,
            300 * MIB,
            150 * MIB,
            0,
        );
        // No floor: none of its cache is kept.
        group(&dir.path().join("build.slice"), 100 * MIB, 0, 50 * MIB, 0);
        let mut machine = machine_in(dir.path(), Vec::new());
        assert_eq!(
            machine.idle(),
            Ok(vec![(MACHINE.to_owned(), (1000 - 200 - 250) * MIB)])
        );
        assert_eq!(machine.spare(), Ok(u64::MAX));
    }

    #[test]
    fn a_floor_taken_from_anywhere_is_counted_at_the_top_of_the_tree() {
        let dir = tempfile::tempdir().unwrap();
        stat(dir.path(), 0);
        let mut machine = machine_in(dir.path(), Vec::new());
        assert_eq!(machine.taken(MACHINE), None, "no group said a count");
        let (user, system) = (
            dir.path().join("user.slice"),
            dir.path().join("system.slice"),
        );
        group(&user, 0, 0, 0, 3);
        group(&system, 0, 0, 0, 4);
        // One that doesn't count its floor hides no other's count.
        fs::create_dir(dir.path().join("init.scope")).unwrap();
        fs::write(dir.path().join("init.scope").join("memory.current"), "0\n").unwrap();
        assert_eq!(
            machine.taken(MACHINE),
            Some(0),
            "what was taken before this round was counted against it"
        );
        group(&user, 0, 0, 0, 5);
        assert_eq!(machine.taken(MACHINE), Some(2));
        // A group that ended since, its count gone with it, hides no
        // other's rise; one that began since counts whole.
        fs::remove_dir_all(&system).unwrap();
        group(&user, 0, 0, 0, 6);
        assert_eq!(
            machine.taken(MACHINE),
            Some(3),
            "a group's end hid a floor taken from in another"
        );
        group(&dir.path().join("filler.slice"), 0, 0, 0, 1);
        assert_eq!(machine.taken(MACHINE), Some(4));
    }

    #[test]
    fn an_ask_is_said_to_whoever_waits_and_then_made_of_the_trees_root_for_cache_alone() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("memory.reclaim"), "").unwrap();
        let mut machine = machine_in(dir.path(), Vec::new());
        let stamp = dir.path().join("asked");
        assert!(!stamp.exists(), "a round was marked with nothing asked");
        machine.ask(MACHINE, 3 * GIB).unwrap();
        assert_eq!(machine.waits, b"asks for 3072 MiB\n");
        assert_eq!(
            fs::read_to_string(dir.path().join("memory.reclaim")).unwrap(),
            format!("{} swappiness=0", 3 * GIB)
        );
        // The round is marked as its first ask is made: one ended at
        // its work a moment later still rests the next.
        let first = fs::metadata(&stamp)
            .expect("the first ask left the round unmarked")
            .modified()
            .unwrap();
        assert_eq!(
            rested(&stamp, first + Duration::from_secs(1)),
            Some(Rooted::Rested(
                "a round asked for its room 1 s ago, and none is begun within 10 min of one"
                    .to_owned()
            ))
        );
        // Marked once: a later ask of the round writes no stamp.
        fs::remove_file(&stamp).unwrap();
        machine.ask(MACHINE, GIB).unwrap();
        assert!(!stamp.exists(), "a round was marked at a second ask");
    }

    #[test]
    fn a_round_whose_time_cant_be_kept_asks_for_nothing() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("memory.reclaim"), "").unwrap();
        fs::write(dir.path().join("meminfo"), "MemFree: 1024 kB\n").unwrap();
        stat(dir.path(), 8 * GIB);
        // The stamp's folder isn't there, so its write is refused.
        let stamp = dir.path().join("gone").join("asked");
        let mut machine =
            Machine::in_tree(dir.path(), dir.path(), Lists::Older, Vec::new(), &stamp);
        for ask in 1..=2 {
            let refused = machine
                .ask(MACHINE, GIB)
                .expect_err("a round nothing marked was asked for");
            assert_eq!(
                refused.kind(),
                io::ErrorKind::Other,
                "ask {ask} failed as the write did, which freed.rs may read as the kernel's answer"
            );
            assert_eq!(
                refused.to_string(),
                format!(
                    "the round's time isn't kept in {}: No such file or directory (os error 2)",
                    stamp.display()
                ),
                "ask {ask} said another reason"
            );
            assert_eq!(
                fs::read_to_string(dir.path().join("memory.reclaim")).unwrap(),
                "",
                "ask {ask} reached the kernel with the round unmarked"
            );
        }
        // And a round ends there, at its first ask, as one the machine
        // doesn't make, so the summarizer asks its own groups.
        machine.waits.clear();
        assert_eq!(
            machine.round(4 * GIB),
            Rooted::Rested(format!(
                "the round's time isn't kept in {}: No such file or directory (os error 2), \
                 so the machine asks for nothing",
                stamp.display()
            ))
        );
        assert_eq!(
            String::from_utf8_lossy(&machine.waits),
            "asks for 1024 MiB\n",
            "the round didn't end at its first ask"
        );
        assert_eq!(
            fs::read_to_string(dir.path().join("memory.reclaim")).unwrap(),
            "",
            "a round reached the kernel unmarked"
        );
        // Turned back once more, then the folder back: the same round
        // is marked and its ask made.
        machine.ask(MACHINE, GIB).unwrap_err();
        fs::create_dir(dir.path().join("gone")).unwrap();
        machine.ask(MACHINE, GIB).unwrap();
        assert!(stamp.exists(), "the ask was made and the round not marked");
        assert_eq!(
            fs::read_to_string(dir.path().join("memory.reclaim")).unwrap(),
            format!("{GIB} swappiness=0")
        );
        // Marked since, the round is no more said as one that wasn't.
        assert_eq!(
            machine.unmarked, None,
            "a round marked at a later ask would still end as unmarked"
        );
    }

    #[test]
    fn a_rounds_first_ask_brings_an_older_stamp_to_now() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("memory.reclaim"), "").unwrap();
        let stamp = dir.path().join("asked");
        // As an earlier round left it: there, empty, an hour old.
        let hour = Duration::from_secs(3600);
        fs::File::create(&stamp)
            .unwrap()
            .set_modified(SystemTime::now() - hour)
            .unwrap();
        let before = SystemTime::now();
        assert_eq!(rested(&stamp, before), None, "an hour-old round rested one");
        machine_in(dir.path(), Vec::new())
            .ask(MACHINE, GIB)
            .unwrap();
        let marked = fs::metadata(&stamp).unwrap().modified().unwrap();
        assert!(
            marked + Duration::from_secs(60) > before,
            "writing nothing to a stamp already empty left its time an hour old"
        );
        // An hour-old stamp rested nothing at `before`; this one does.
        assert!(
            matches!(
                rested(&stamp, before + Duration::from_secs(1)),
                Some(Rooted::Rested(_))
            ),
            "the round that just asked rests none"
        );
    }

    /// Whoever waited, gone: nothing more can be said to them.
    struct Gone;

    impl Write for Gone {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::ErrorKind::BrokenPipe.into())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn nothing_is_asked_of_the_machine_once_nobody_waits_for_the_room() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("memory.reclaim"), "").unwrap();
        fs::write(dir.path().join("meminfo"), "MemFree: 1024 kB\n").unwrap();
        stat(dir.path(), 8 * GIB);
        let mut machine = machine_in(dir.path(), Gone);
        let refused = machine.ask(MACHINE, GIB).unwrap_err();
        assert_eq!(
            refused.kind(),
            io::ErrorKind::Other,
            "the ask failed as the line's write did, which freed.rs may read as the kernel's answer"
        );
        assert_eq!(refused.to_string(), "nobody waits for its room any more");
        assert_eq!(
            fs::read_to_string(dir.path().join("memory.reclaim")).unwrap(),
            "",
            "the machine's cache was asked for with nobody waiting for the room"
        );
        // And the round ends there, short as a marked round's is said,
        // and not as one the machine doesn't make: no stamp was tried.
        let ended = machine.round(4 * GIB);
        assert!(
            matches!(ended, Rooted::Short(_)),
            "ended otherwise: {ended:?}"
        );
        assert!(
            !dir.path().join("asked").exists(),
            "an ask nobody heard marked a round"
        );
    }

    #[test]
    fn a_room_free_already_is_made_with_nothing_asked() {
        let mut memory = Stood::with(18 * GIB, 0);
        assert_eq!(made(16 * GIB, &mut memory), Rooted::Made);
        assert_eq!(memory.asked, [] as [u64; 0]);
    }

    #[test]
    fn a_room_the_machines_idle_cache_cant_reach_is_short_with_nothing_asked() {
        let mut memory = Stood::with(2 * GIB, 13 * GIB);
        assert_eq!(
            made(16 * GIB, &mut memory),
            Rooted::Short(
                "the summarizer waits for 16384 MiB free to load its model into, and 2048 MiB \
                 is, the 13312 MiB of idle cache above the floors too little to make it, so \
                 none is asked for"
                    .to_owned()
            )
        );
        assert!(
            memory.asked.is_empty(),
            "cache was asked for a room out of reach"
        );
    }

    #[test]
    fn a_room_the_asks_make_is_made_and_one_they_leave_short_is_spent() {
        let mut memory = Stood::with(2 * GIB, 20 * GIB);
        assert_eq!(made(16 * GIB, &mut memory), Rooted::Made);
        assert_eq!(
            memory.free,
            17 * GIB,
            "the room is the model and a step to spare"
        );
        // The cache says it's there, and three steps of it are given.
        let mut memory = Stood::with(2 * GIB, 20 * GIB);
        memory.gives = 3 * GIB;
        assert_eq!(
            made(16 * GIB, &mut memory),
            Rooted::Spent(
                "the summarizer waits for 16384 MiB free to load its model into, and 5120 MiB \
                 is after its room's asks"
                    .to_owned()
            )
        );
    }

    #[test]
    fn memory_free_that_cant_be_read_makes_no_room() {
        let mut memory = Stood::with(2 * GIB, 20 * GIB);
        memory.unread_free = Some((0, "meminfo is gone".to_owned()));
        assert_eq!(
            made(16 * GIB, &mut memory),
            Rooted::Short("the memory free isn't read: meminfo is gone".to_owned())
        );
    }

    #[test]
    fn a_makings_last_line_says_how_it_ended_and_is_read_back_as_said() {
        for ended in [
            Rooted::Made,
            Rooted::Short("it waits for 3 MiB".to_owned()),
            Rooted::Spent("it waits for 3 MiB after its room's asks".to_owned()),
            Rooted::Rested("a round asked 3 s ago".to_owned()),
        ] {
            assert_eq!(Rooted::said_as(Some(&ended.line())), ended);
        }
        // A line before an ask, a line cut short, or none, says no ending.
        for last in [
            Some("asks for 1024 MiB"),
            Some("made up"),
            Some("short"),
            Some(""),
        ] {
            assert!(
                matches!(Rooted::said_as(last), Rooted::Unasked(_)),
                "{last:?} was read as an ending"
            );
        }
        assert!(
            matches!(Rooted::said_as(None), Rooted::Unasked(_)),
            "no line at all was read as an ending"
        );
    }

    #[test]
    fn no_round_is_begun_within_ten_minutes_of_one_that_asked_for_cache() {
        let dir = tempfile::tempdir().unwrap();
        let stamp = dir.path().join("asked");
        let now = SystemTime::now();
        assert_eq!(
            rested(&stamp, now),
            None,
            "a stamp never written held a round back"
        );
        fs::write(&stamp, "").unwrap();
        let asked = fs::metadata(&stamp).unwrap().modified().unwrap();
        assert_eq!(
            rested(&stamp, asked + Duration::from_secs(599)),
            Some(Rooted::Rested(
                "a round asked for its room 599 s ago, and none is begun within 10 min of one"
                    .to_owned()
            ))
        );
        assert_eq!(rested(&stamp, asked + REST), None);
        // A clock set back since leaves no round held back for good.
        assert_eq!(rested(&stamp, asked - Duration::from_secs(5)), None);
        // A time that can't be read would hold no round back, so none
        // is begun: here the stamp's folder is a file.
        let unread = stamp.join("asked");
        assert_eq!(
            rested(&unread, now),
            Some(Rooted::Rested(format!(
                "when a round last asked for its room isn't read in {}: Not a directory \
                 (os error 20), so none is begun",
                unread.display()
            )))
        );
    }

    /// What a summarizer hears at a socket where the machine says
    /// `lines` and hangs up.
    fn heard(lines: &'static str) -> Rooted {
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("room.sock");
        let listener = UnixListener::bind(&socket).unwrap();
        let machine = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream.write_all(lines.as_bytes()).unwrap();
        });
        let ended = asked_at(&socket);
        machine.join().unwrap();
        ended
    }

    #[test]
    fn the_summarizer_hears_how_the_machines_making_ended_by_its_last_line() {
        assert_eq!(
            heard("asks for 1024 MiB\nasks for 1024 MiB\nmade\n"),
            Rooted::Made
        );
        assert_eq!(
            heard("asks for 1024 MiB\nspent it waits\n"),
            Rooted::Spent("it waits".to_owned())
        );
        assert_eq!(
            heard("short it waits\n"),
            Rooted::Short("it waits".to_owned())
        );
        // A making that died mid-round says no ending.
        for cut_off in ["asks for 1024 MiB\n", ""] {
            let ended = heard(cut_off);
            assert!(
                matches!(ended, Rooted::Unasked(_)),
                "{cut_off:?} was heard as {ended:?}"
            );
        }
    }

    #[test]
    fn a_machine_with_no_socket_to_ask_at_is_unasked() {
        let dir = tempfile::tempdir().unwrap();
        let ended = asked_at(&dir.path().join("none.sock"));
        assert!(
            matches!(ended, Rooted::Unasked(_)),
            "ended otherwise: {ended:?}"
        );
    }
}
