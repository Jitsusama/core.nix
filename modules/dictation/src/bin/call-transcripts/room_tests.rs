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
            "a round asked for its room 1 s ago, and none is begun within 10 min of one".to_owned()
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
    let mut machine = Machine::in_tree(dir.path(), dir.path(), Lists::Older, Vec::new(), &stamp);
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
}

/// Whoever waits, at whose hearing of an ask the memory comes free by
/// another's doing: what `meminfo` says is raised as a line is said.
struct Freed(PathBuf);

impl Write for Freed {
    fn write(&mut self, said: &[u8]) -> io::Result<usize> {
        fs::write(&self.0, "MemFree: 8388608 kB\n")?;
        Ok(said.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_round_whose_time_cant_be_kept_never_says_its_room_made() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("memory.reclaim"), "").unwrap();
    fs::write(dir.path().join("meminfo"), "MemFree: 1024 kB\n").unwrap();
    stat(dir.path(), 8 * GIB);
    let stamp = dir.path().join("gone").join("asked");
    let waits = Freed(dir.path().join("meminfo"));
    let mut machine = Machine::in_tree(dir.path(), dir.path(), Lists::Older, waits, &stamp);
    // The room is there once the round's one ask was turned back, and
    // the machine asked for none of it: said so, the summarizer would
    // count the machine's cache as asked for.
    assert_eq!(
        machine.round(4 * GIB),
        Rooted::Rested(format!(
            "the round's time isn't kept in {}: No such file or directory (os error 2), \
             so the machine asks for nothing",
            stamp.display()
        )),
        "a round that marked nothing and asked for nothing said how its room came"
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("memory.reclaim")).unwrap(),
        "",
        "a round reached the kernel unmarked"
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
fn a_room_isnt_begun_under_the_least_free_the_machine_names() {
    // Cache enough to make it, and too little free to begin.
    let mut memory = Stood::with(GIB, 20 * GIB);
    memory.least = 1340 * MIB;
    assert_eq!(
        made(16 * GIB, &mut memory),
        Rooted::Short(
            "the summarizer waits for 1340 MiB free before it makes room, and 1024 MiB is"
                .to_owned()
        ),
        "root began a room with 1024 MiB free on a machine that names 1340, or said \
         it otherwise than short, which costs the summary no round"
    );
    assert!(memory.asked.is_empty(), "cache was asked for all the same");
    // At the least it names the room is made, and one free already is
    // held to none.
    let mut memory = Stood::with(1340 * MIB, 20 * GIB);
    memory.least = 1340 * MIB;
    assert_eq!(made(16 * GIB, &mut memory), Rooted::Made);
    let mut memory = Stood::with(18 * GIB, 0);
    memory.least = 32 * GIB;
    assert_eq!(made(16 * GIB, &mut memory), Rooted::Made);
    // A figure that can't be read begins none.
    let mut memory = Stood::with(4 * GIB, 20 * GIB);
    memory.unread_least = Some("it says \"lots\"".to_owned());
    assert_eq!(
        made(16 * GIB, &mut memory),
        Rooted::Short(
            "the summarizer makes no room, the least memory free one begins with not read: \
             it says \"lots\""
                .to_owned()
        )
    );
    assert_eq!(memory.asked, [] as [u64; 0]);
}

#[test]
fn the_machine_is_held_to_the_least_free_it_is_told() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("memory.reclaim"), "").unwrap();
    fs::write(dir.path().join("meminfo"), "MemFree: 1048576 kB\n").unwrap();
    stat(dir.path(), 8 * GIB);
    let mut machine = machine_in(dir.path(), Vec::new());
    machine.least = Ok(1340 * MIB);
    assert_eq!(
        machine.round(4 * GIB),
        Rooted::Short(
            "the summarizer waits for 1340 MiB free before it makes room, and 1024 MiB is"
                .to_owned()
        )
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("memory.reclaim")).unwrap(),
        "",
        "the machine's cache was asked for under the least free it names"
    );
    assert!(
        machine.waits.is_empty() && !dir.path().join("asked").exists(),
        "a making that wasn't begun said an ask or marked a round"
    );
}

#[test]
fn a_room_isnt_begun_where_the_free_and_the_inactive_cache_dont_cover_its_load() {
    // Cache enough to make it, and too little inactive to cover it.
    let mut memory = Stood::with(4 * GIB, 20 * GIB);
    memory.covered = Ok(8282 * MIB);
    memory.inactive = Ok(3960 * MIB);
    assert_eq!(
        made(16 * GIB, &mut memory),
        Rooted::Short(
            "the summarizer waits for 8282 MiB between the memory free and the machine's \
             inactive file cache before it makes room, and 4096 MiB is free and 3960 MiB \
             inactive"
                .to_owned()
        ),
        "root began a room whose load isn't covered, or said it otherwise than short, \
         which costs the summary no round"
    );
    assert_eq!(memory.asked, [] as [u64; 0]);
    // Covered, the room is made, and one free already is held to none.
    let mut memory = Stood::with(4 * GIB, 20 * GIB);
    memory.covered = Ok(8282 * MIB);
    memory.inactive = Ok(8896 * MIB);
    assert_eq!(made(16 * GIB, &mut memory), Rooted::Made);
    let mut memory = Stood::with(18 * GIB, 0);
    memory.covered = Ok(64 * GIB);
    assert_eq!(made(16 * GIB, &mut memory), Rooted::Made);
    // A figure that can't be read begins none.
    let mut memory = Stood::with(4 * GIB, 20 * GIB);
    memory.covered = Err("it says \"plenty\"".to_owned());
    assert_eq!(
        made(16 * GIB, &mut memory),
        Rooted::Short(
            "the summarizer makes no room, what its load must be covered by not read: it \
             says \"plenty\""
                .to_owned()
        )
    );
    assert_eq!(memory.asked, [] as [u64; 0]);
}

#[test]
fn the_machine_is_held_to_the_cover_it_is_told_by_its_own_roots_inactive_cache() {
    // 1 GiB free and 2 GiB inactive at the root of the tree, 4 GiB of
    // cache on the two lists: the asks could make a room of 3 GiB.
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("memory.reclaim"), "").unwrap();
    fs::write(dir.path().join("meminfo"), "MemFree: 1048576 kB\n").unwrap();
    stat(dir.path(), 2 * GIB);
    let mut machine = machine_in(dir.path(), Vec::new());
    machine.covered = Ok(3073 * MIB);
    assert_eq!(
        machine.round(2 * GIB),
        Rooted::Short(
            "the summarizer waits for 3073 MiB between the memory free and the machine's \
             inactive file cache before it makes room, and 1024 MiB is free and 2048 MiB \
             inactive"
                .to_owned()
        ),
        "the machine's inactive cache wasn't read at the root of its tree, the active \
         list's was counted with it, or a making a MiB short of its cover was begun"
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("memory.reclaim")).unwrap(),
        "",
        "the machine's cache was asked for where its load isn't covered"
    );
    assert!(
        machine.waits.is_empty() && !dir.path().join("asked").exists(),
        "a making that wasn't begun said an ask or marked a round"
    );
}

#[test]
fn the_machine_counts_on_the_share_of_its_idle_cache_it_is_told() {
    // 2 GiB free and 2 GiB idle, where the model takes 4.
    let tree = || {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("memory.reclaim"), "").unwrap();
        fs::write(dir.path().join("meminfo"), "MemFree: 2097152 kB\n").unwrap();
        stat(dir.path(), GIB);
        dir
    };
    let dir = tree();
    let mut machine = machine_in(dir.path(), Vec::new());
    machine.counted = Ok(80);
    assert_eq!(
        machine.round(4 * GIB),
        Rooted::Short(
            "the summarizer waits for 4096 MiB free to load its model into, and 2048 MiB \
             is, the 2048 MiB of idle cache above the floors, counted on for 80 \
             hundredths of it, too little to make it, so none is asked for"
                .to_owned()
        ),
        "root began a room its idle cache makes only if all of it is given, on a \
         machine that counts on four fifths"
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("memory.reclaim")).unwrap(),
        "",
        "the machine's cache was asked for all the same"
    );
    assert!(
        machine.waits.is_empty() && !dir.path().join("asked").exists(),
        "a making that wasn't begun said an ask or marked a round"
    );
    // Told no share, it counts on all of it and asks.
    let dir = tree();
    let mut machine = machine_in(dir.path(), Vec::new());
    assert_ne!(
        machine.round(4 * GIB),
        Rooted::Short(
            "the summarizer waits for 4096 MiB free to load its model into, and 2048 MiB \
             is, the 2048 MiB of idle cache above the floors too little to make it, so \
             none is asked for"
                .to_owned()
        )
    );
    assert_ne!(
        fs::read_to_string(dir.path().join("memory.reclaim")).unwrap(),
        "",
        "a machine told no share asked for none of its cache"
    );
    // A share that can't be read begins none.
    let mut memory = Stood::with(4 * GIB, 20 * GIB);
    memory.counted = Err("it says \"most\"".to_owned());
    assert_eq!(
        made(16 * GIB, &mut memory),
        Rooted::Short(
            "the summarizer makes no room, the share of the idle cache one is counted on \
             to free not read: it says \"most\""
                .to_owned()
        )
    );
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
fn a_room_whose_asks_cost_what_a_user_touches_past_the_most_is_left_as_they_left_it() {
    // Ended before its fourth ask, short of the model: spent, as any
    // room its asks left short is, which rests the summary longest.
    let mut memory = Stood::with(2 * GIB, 20 * GIB);
    memory.most = Ok(2000);
    memory.waits = 900;
    assert_eq!(
        made(16 * GIB, &mut memory),
        Rooted::Spent(
            "the summarizer waits for 16384 MiB free to load its model into, and 5120 MiB \
             is after its room's asks"
                .to_owned()
        ),
        "root's asks went on past the wait they may cost, or a room they left short \
         was said as made"
    );
    assert_eq!(memory.asked, [GIB; 3]);
    // Ended with the model's own size free and its step to spare
    // not: made, as any round that leaves it so is, and the account's
    // own groups are then asked for no more (ask.rs).
    let mut memory = Stood::with(14 * GIB, 20 * GIB);
    memory.most = Ok(2000);
    memory.waits = 1100;
    assert_eq!(made(16 * GIB, &mut memory), Rooted::Made);
    assert_eq!(memory.asked, [GIB; 2]);
}

/// Says in `folder` that some task of its group has waited `some`
/// millionths of a second for memory.
fn waited_at(folder: &Path, some: u64) {
    fs::create_dir_all(folder).unwrap();
    fs::write(
        folder.join("memory.pressure"),
        format!(
            "some avg10=0.00 avg60=0.00 avg300=0.00 total={some}\n\
             full avg10=0.00 avg60=0.00 avg300=0.00 total=3\n"
        ),
    )
    .unwrap();
}

#[test]
fn the_machine_reads_what_every_user_touches_has_waited_and_the_most_it_is_told() {
    let dir = tempfile::tempdir().unwrap();
    let mut machine = machine_in(dir.path(), Vec::new());
    assert_eq!(
        machine.waited(),
        Ok(None),
        "a machine nobody is logged in to said a wait, or couldn't be read"
    );
    let users = dir.path().join("user.slice");
    let first = users.join("user-1000.slice").join("user@1000.service");
    let second = users.join("user-1001.slice").join("user@1001.service");
    waited_at(&first.join("app.slice"), 1200);
    waited_at(&second.join("session.slice"), 300);
    // Work in the background and the system's services wait too,
    // and are what the asks are for the cost of.
    waited_at(&first.join("agents.slice"), 99_999);
    waited_at(&dir.path().join("system.slice"), 99_999);
    assert_eq!(
        machine.waited(),
        Ok(Some(0)),
        "the first read that found a user's count said a wait since it"
    );
    waited_at(&first.join("app.slice"), 1700);
    waited_at(&second.join("session.slice"), 340);
    waited_at(&first.join("agents.slice"), 199_999);
    waited_at(&dir.path().join("system.slice"), 199_999);
    assert_eq!(
        machine.waited(),
        Ok(Some(540)),
        "root's asks take from every user, and not every user's programs and desktop \
         were read, or more than those"
    );
    assert_eq!(
        machine.most_waited(),
        Ok(0),
        "a machine told no most held its asks to one"
    );
    machine.most = Ok(2000);
    assert_eq!(machine.most_waited(), Ok(2000));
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
