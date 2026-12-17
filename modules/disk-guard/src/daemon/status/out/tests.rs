//! The cases of a disk a measure is out on (`src/daemon/status/out.rs`),
//! apart from it so neither passes 800 lines.

use super::{Asking, By, Lay, Out};
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

/// A lay whose watch found each folder on the disk beside it.
fn noted(lies: &[(&str, &str)]) -> Lay {
    let mut under: BTreeMap<&Path, BTreeSet<PathBuf>> = BTreeMap::new();
    for (folder, disk) in lies {
        let on = under.entry(Path::new(disk)).or_default();
        on.insert(PathBuf::from(folder));
    }
    let mut lay = Lay::default();
    lay.watched(under.iter().map(|(disk, under)| (*disk, under)));
    lay
}

// A guard whose beats don't measure a disk while it doesn't
// answer says which disk and for how long, at the second beat to
// find it so and at no other; and that it answered, only where
// it was said not to: one beat that met another's measure for an
// instant says nothing, of the measure or of its answer.
#[test]
fn a_measure_found_out_twice_is_said_once_and_its_answer_after() {
    let mut out = Out::asked(Path::new("/data"), 100.0, By::Heartbeat);
    let said = [
        out.unanswered(100.0),
        out.unanswered(112.0),
        out.unanswered(124.0),
        out.answered(130.0, None),
    ];
    let mut met = Out::asked(Path::new("/data"), 100.0, By::Heartbeat);
    let unsaid = [met.unanswered(110.0), met.answered(130.0, None)];
    let warns = crate::WARNING_LEVEL;
    let unanswered = format!(
        "{warns}disk-guard: /data hasn't answered a measure for 12 s; until it does \
         no beat measures it"
    );
    let answered = "disk-guard: /data answered its measure after 30 s".to_owned();
    assert_eq!(
        (said, unsaid),
        ([None, Some(unanswered), None, Some(answered)], [None, None]),
        "a measure found out isn't said at the second beat to find it so and no \
         other, as a warning with its disk and for how long, with its answer said \
         after; or one beat that met it said it, or its answer"
    );
    // The step's own thread out on it, and a measure that came
    // back failed: each is said as what it is.
    let mut stepped = Out::asked(Path::new("/data"), 100.0, By::Step);
    stepped.unanswered(105.0);
    let short = io::Error::other("short");
    assert_eq!(
        (
            stepped.unanswered(140.0),
            stepped.answered(150.0, Some(&short))
        ),
        (
            Some(format!(
                "{warns}disk-guard: /data hasn't answered a measure for 40 s; until it \
                 does the guard's steps wait on it, and its status goes unstamped"
            )),
            Some(format!(
                "{warns}disk-guard: /data failed its measure after 50 s: short"
            ))
        ),
        "a measure the step's own thread is out on isn't said with what waits on \
         it, or one that came back failed is said to have answered"
    );
}

// The step gives up no measure, so it goes out behind the
// heartbeat's thread, and what it says then is the guard's
// last word where neither disk answers. A warning of a disk
// that only met the step's measure was said of a slow disk at
// every beat; said of every disk the step asked, one slow
// measure was warned of once a disk; and said of the first
// alone, the line stood hours old as the step was held on the
// silent disk itself.
#[test]
fn a_step_that_goes_out_behind_a_measure_names_the_first_disk_and_the_silent_one() {
    let (silent, beside, other) = (Path::new("/data"), Path::new("/home"), Path::new("/var"));
    let mut out = Out::asked(silent, 100.0, By::Heartbeat);
    let (room, lay) = (Asking::Room, Lay::default());
    let said = [
        out.followed((beside, room), &lay, 100.2),
        out.followed((silent, room), &lay, 100.4),
        out.followed((other, room), &lay, 100.6),
        out.followed((beside, room), &lay, 100.8),
        out.followed((beside, room), &lay, 103.0),
        out.followed((silent, room), &lay, 9000.0),
        out.followed((other, room), &lay, 9001.0),
        out.followed((silent, room), &lay, 9005.0),
        out.answered(9010.0, None),
    ];
    let warns = crate::WARNING_LEVEL;
    let idle = "the guard does nothing, and its status goes unstamped";
    let met = |asked: &str| {
        format!(
            "disk-guard: the heartbeat's measure of /data is out as the step measures \
             {asked}, {idle}"
        )
    };
    let behind = |lasted: &str, asked: &str| {
        format!(
            "{warns}disk-guard: /data hasn't answered the heartbeat's measure for \
             {lasted}, and the step now measures {asked} {idle}"
        )
    };
    assert_eq!(
        said,
        [
            Some(met("/home: should neither answer")),
            Some(met("it too: should it not answer")),
            None,
            None,
            Some(behind("3 s", "/home: while neither answers")),
            Some(behind("2 h 28 m", "it too: until it answers")),
            None,
            None,
            Some("disk-guard: /data answered its measure after 2 h 28 m".to_owned())
        ],
        "a step that went out behind the heartbeat's measure didn't say plainly \
         that the two met, of the first disk it asked and again of the silent \
         disk and of no other; then of each of those two as a warning that the \
         disk hadn't answered, with the measure's answer said after"
    );
}

// Two that only met say no answer, on a disk beside or on that
// very disk. A measure a pacer's second beat named is warned
// of by the step all the same: that beat's line says nothing
// of a step held beside the disk.
#[test]
fn a_step_that_only_met_a_measure_says_no_answer_and_one_named_is_still_said() {
    let (silent, beside) = (Path::new("/data"), Path::new("/home"));
    let lay = Lay::default();
    let mut met = Out::asked(silent, 100.0, By::Heartbeat);
    let only_met = [
        met.followed((beside, Asking::Room), &lay, 100.0),
        met.followed((silent, Asking::Room), &lay, 100.2),
        met.answered(100.5, None),
    ];
    let mut named = Out::asked(silent, 100.0, By::Heartbeat);
    let beats = [named.unanswered(110.0), named.unanswered(120.0)];
    let after = [
        named.followed((beside, Asking::Room), &lay, 125.0),
        named.followed((silent, Asking::Room), &lay, 130.0),
    ];
    let warns = crate::WARNING_LEVEL;
    let unanswered = format!("{warns}disk-guard: /data hasn't answered the heartbeat's measure");
    let idle = "the guard does nothing, and its status goes unstamped";
    assert_eq!(
        (
            only_met.map(|said| said.is_some()),
            beats.map(|said| said.is_some()),
            after
        ),
        (
            [true, true, false],
            [false, true],
            [
                Some(format!(
                    "{unanswered} for 25 s, and the step now measures /home: while \
                     neither answers {idle}"
                )),
                Some(format!(
                    "{unanswered} for 30 s, and the step now measures it too: until it \
                     answers {idle}"
                ))
            ]
        ),
        "a measure the step only met was said to have answered; or the step said \
         nothing of one a pacer's second beat had named, as it went out on a disk \
         beside it or as it came to ask that very disk"
    );
}

// What the step has said bounds what it says after. Once it
// has asked the silent disk, it names none beside it of that
// kind: named, the line of the silent disk was the last no
// longer. And once it has warned of one beside, a clock set
// back has it say nothing plainly, of one beside or of the
// silent disk, measured or looked up: said, a plain line
// followed a warning, and the measure's answer a plain line.
#[test]
fn a_step_names_none_beside_the_silent_disk_after_it_nor_plainly_after_a_warning() {
    let (silent, beside) = (Path::new("/data"), Path::new("/home"));
    let (room, lay) = (Asking::Room, Lay::default());
    let mut first = Out::asked(silent, 100.0, By::Heartbeat);
    let onto_first = [(silent, 100.2), (beside, 100.4)]
        .map(|(path, now)| first.followed((path, room), &lay, now).is_some());
    let mut warned = Out::asked(silent, 100.0, By::Heartbeat);
    let set_back = [(beside, 125.0), (beside, 100.5), (silent, 100.6)]
        .map(|(path, now)| warned.followed((path, room), &lay, now).is_some());
    let looked_up = warned
        .followed((beside, Asking::Place), &lay, 100.7)
        .is_some();
    assert_eq!(
        (onto_first, set_back, looked_up),
        ([true, false], [true, false, false], false),
        "a step that asked the silent disk first named one beside it after; or one \
         that had warned of a disk beside said plainly, its clock set back, that \
         the two met, that it measured the silent disk too, or that it looked a \
         folder up"
    );
}

// A write into the guard's state is asked of no disk's room
// and looked up nowhere. Said as a measure, a state that takes
// no write read as a disk nobody could measure. A step's is
// said on the silent disk where the state was found on it,
// and of the very state the heartbeat's thread writes as of
// it too; a measure behind that thread's write is said of
// the disk the state lies on, where it is: said as beside,
// one disk read as two that might each answer. A folder it
// looks up behind that write is said on the same disk where
// its watch found it there. And that thread is said back from
// its write, not answered, since a keeper hands back no
// failure.
#[test]
fn a_write_into_the_state_is_said_as_a_write_and_not_as_a_measure() {
    let (state, silent) = (Path::new("/data/state"), Path::new("/data"));
    let (write, mut lay) = (Asking::Write, noted(&[("/data/builds", "/data")]));
    lay.lies_on(state, Some(silent));
    let mut probe = Out::asked(state, 100.0, By::Step).of(write);
    let unanswered = [probe.unanswered(110.0), probe.unanswered(140.0)];
    let answered = probe.answered(150.0, None);
    let mut measure = Out::asked(silent, 100.0, By::Heartbeat);
    let under = [100.5, 103.0].map(|now| measure.followed((state, write), &lay, now));
    let mut keeps = Out::asked(state, 100.0, By::Heartbeat).of(write);
    let builds = (Path::new("/data/builds"), Asking::Place, 103.0);
    let onto = [(state, write, 100.5), (silent, Asking::Room, 103.0), builds]
        .map(|(path, asking, now)| keeps.followed((path, asking), &lay, now));
    let back = keeps.back(104.0);
    let warns = crate::WARNING_LEVEL;
    let idle = "the guard does nothing, and its status goes unstamped";
    let said = [
        format!(
            "{warns}disk-guard: /data/state hasn't answered a write for 40 s; until it \
             does the guard's steps wait on it, and its status goes unstamped"
        ),
        "disk-guard: /data/state answered its write after 50 s".to_owned(),
        format!(
            "disk-guard: the heartbeat's measure of /data is out as the step writes \
             into /data/state on it: should it not answer, {idle}"
        ),
        format!(
            "{warns}disk-guard: /data hasn't answered the heartbeat's measure for 3 s, \
             and the step now writes into /data/state on it: until it answers {idle}"
        ),
        format!(
            "disk-guard: the heartbeat's write into /data/state is out as the step \
             writes into it too: should it not answer, {idle}"
        ),
        format!(
            "{warns}disk-guard: /data/state hasn't answered the heartbeat's write for \
             3 s, and the step now measures /data, the disk it lies on: until it \
             answers {idle}"
        ),
        format!(
            "{warns}disk-guard: /data/state hasn't answered the heartbeat's write for \
             3 s, and the step now looks up /data/builds on the same disk: until it \
             answers {idle}"
        ),
        "disk-guard: the heartbeat's thread is back from its write into /data/state \
         after 4 s"
            .to_owned(),
    ];
    let [first, second] = unanswered;
    let ([third, fourth], [fifth, sixth, seventh]) = (under, onto);
    let told = [second, answered, third, fourth, fifth, sixth, seventh, back];
    assert_eq!(
        (first, told),
        (None, said.map(Some)),
        "a write into the state the step is out on isn't named as a write at the \
         second beat to find it, or its answer isn't; or a step that writes there \
         behind the heartbeat's measure, or behind that thread's own write, or \
         measures behind that write, or looks up a folder found on the state's \
         disk behind it, says another thing than which; or the \
         heartbeat's thread isn't said back from a write it was warned of"
    );
}

// Only what the heartbeat's thread asks of its path is asked
// of it "too". A state that is a watched disk's own path is
// written into behind a measure of it, and measured behind a
// write into it: said as "it too", a line told of a second
// write, or a second measure, that nobody made.
#[test]
fn another_asking_of_the_silent_path_is_not_said_as_asked_of_it_too() {
    let (path, lay) = (Path::new("/data"), Lay::default());
    let asked = || Out::asked(path, 100.0, By::Heartbeat);
    let (mut measure, mut write) = (asked(), asked().of(Asking::Write));
    let written = measure.followed((path, Asking::Write), &lay, 100.5);
    let measured = write.followed((path, Asking::Room), &lay, 100.5);
    let said = [
        "the heartbeat's measure of /data is out as the step writes into /data itself",
        "the heartbeat's write into /data is out as the step measures /data itself",
    ]
    .map(|said| {
        Some(format!(
            "disk-guard: {said}: should it not answer, the guard does nothing, and \
             its status goes unstamped"
        ))
    });
    assert_eq!(
        [written, measured],
        said,
        "a write into the very path the heartbeat's thread measures, or a measure \
         of the one it writes into, was said as asked of it too"
    );
}

// The heartbeat's thread is said back from a write only where
// a step warned of it: said of every keeping, a guard at work
// wrote the line at every beat.
#[test]
fn the_heartbeats_thread_is_said_back_from_no_write_a_step_only_met() {
    let (path, lay) = (Path::new("/data"), Lay::default());
    let asked = || Out::asked(path, 100.0, By::Heartbeat).of(Asking::Write);
    let mut met = asked();
    let followed = met.followed((path, Asking::Room), &lay, 100.5).is_some();
    assert_eq!(
        (followed, [met.back(101.0), asked().back(101.0)]),
        (true, [None, None]),
        "a step that went out behind the heartbeat's write said nothing; or that \
         thread was said back from a write that a step only met, or that met nobody"
    );
}

// A folder is on the silent disk where the step last found
// it there, whatever its path: said so by the two paths, the
// first folder looked up behind a silent root disk was said
// to hold the step whichever disk it lay on, the folder that
// did went unnamed, and one a link led onto the silent disk
// was said beside it. A folder found on no disk is beside.
#[test]
fn a_folder_is_on_the_silent_disk_by_where_it_was_found_and_not_by_its_path() {
    let lay = noted(&[("/home/x", "/home"), ("/srv/link", "/")]);
    let mut root = Out::asked(Path::new("/"), 100.0, By::Heartbeat);
    let follows = ["/home/x", "/srv/unseen", "/srv/link"]
        .map(|path| root.followed((Path::new(path), Asking::Place), &lay, 103.0));
    let mut home = Out::asked(Path::new("/home"), 100.0, By::Heartbeat);
    let linked = home.followed((Path::new("/srv/link"), Asking::Place), &lay, 103.0);
    let behind = |silent: &str, asks: &str| {
        Some(format!(
            "{}disk-guard: {silent} hasn't answered the heartbeat's measure for 3 s, \
             and the step now looks up {asks} the guard does nothing, and its status \
             goes unstamped",
            crate::WARNING_LEVEL
        ))
    };
    assert_eq!(
        (follows, linked),
        (
            [
                behind("/", "/home/x: while neither answers"),
                None,
                behind("/", "/srv/link on it: until it answers"),
            ],
            behind("/home", "/srv/link: while neither answers")
        ),
        "a folder last found on another disk was said on the silent root disk \
         for lying under its path; or a second folder beside was named; or one \
         found on the silent disk, not under its path, wasn't said on it, or \
         was said on another"
    );
}

// A run is warned of where more than half the beats its line
// counts found the step out, and said plainly otherwise. A
// guard at work
// in a survey reaches no status for minutes: two of its beats
// that each met an asking, warned of, read as a guard held.
#[test]
fn a_run_few_of_whose_beats_found_the_step_out_is_said_plainly() {
    let mut out = Out::asked(Path::new("/a"), 100.0, By::Step).of(Asking::Place);
    out.unanswered(109.0);
    let said = [(2, 3, 49.0), (2, 4, 19.0)].map(|run| out.found_in_run(109.0, run));
    let line = |level: &str, beats: u32, over: &str| {
        Some(format!(
            "{level}disk-guard: the heartbeat's thread found the step out at 2 of its \
             last {beats} beats, the step's thread having reached neither its \
             status nor a beat of a pass for at least {over}: it is out now on a \
             lookup of /a, for 9 s"
        ))
    };
    assert_eq!(
        said,
        [
            line(crate::WARNING_LEVEL, 3, "1 m"),
            line("", 4, "1 m 30 s")
        ],
        "a run two of whose three beats found the step out wasn't warned of, or \
         one with two of four was"
    );
}

// A file a writer has open is named by the writer: gone, or
// another namespace's, its name may lie under a watched disk
// it isn't on. Said as a folder of the guard's own, a line
// sent its reader to a disk that answers, and read one under
// the heartbeat's silent disk as that disk's. So is a name
// that is a folder the watch found on that disk, or the
// disk's own path: what a writer names says nothing of where
// its file lies.
#[test]
fn a_writers_open_file_is_said_as_one_and_as_under_no_disk() {
    let file = Path::new("/data/log (deleted)");
    let mut out = Out::asked(file, 100.0, By::Step).of(Asking::Open);
    let first = out.unanswered(110.0);
    let run = out.found_in_run(110.0, (2, 3, 49.0));
    let unanswered = [first, out.unanswered(140.0)];
    let failed = out.answered(150.0, Some(&io::Error::other("stale")));
    let mut heartbeats = Out::asked(Path::new("/data"), 100.0, By::Heartbeat);
    let open = (file, Asking::Open);
    let other = (Path::new("/data/other"), Asking::Open);
    let silent = (Path::new("/data"), Asking::Open);
    let asks = [
        (open, 100.5),
        (open, 100.6),
        (open, 103.0),
        (other, 104.0),
        (silent, 104.5),
    ];
    let lay = noted(&[("/data/log (deleted)", "/data")]);
    let follows = asks.map(|(asked, now)| heartbeats.followed(asked, &lay, now));
    let warns = crate::WARNING_LEVEL;
    let idle = "the guard does nothing, and its status goes unstamped";
    assert_eq!(
        (unanswered, failed, follows),
        (
            [
                None,
                Some(format!(
                    "{warns}disk-guard: a writer's open file /data/log (deleted) \
                     hasn't answered a lookup for 40 s; until it does the guard's \
                     steps wait on it, and its status goes unstamped"
                ))
            ],
            Some(format!(
                "{warns}disk-guard: a writer's open file /data/log (deleted) failed \
                 its lookup after 50 s: stale"
            )),
            [
                Some(format!(
                    "disk-guard: the heartbeat's measure of /data is out as the step \
                     looks up a writer's open file /data/log (deleted): should \
                     neither answer, {idle}"
                )),
                None,
                Some(format!(
                    "{warns}disk-guard: /data hasn't answered the heartbeat's measure \
                     for 3 s, and the step now looks up a writer's open file \
                     /data/log (deleted): while neither answers {idle}"
                )),
                None,
                None
            ]
        ),
        "a writer's open file the step is out looking up wasn't named as one \
         before its name; or one whose name a watch found on the heartbeat's \
         silent disk was said as on it, or said twice before the disk was warned \
         of; or a second file of the walk, or one named as the silent disk \
         itself, was said after the warning"
    );
    assert!(
        run.is_some_and(|run| run.ends_with(
            "it is out now on a lookup of a writer's open file /data/log (deleted), for 10 s"
        )),
        "a run's line didn't name a writer's open file as what the step is out on"
    );
}

// A step looks up which disk each folder lies on before it
// measures any, and waits there as at a measure. Said as a
// measure, a folder that won't be looked up read as a disk whose
// room nobody could read, which the disk above it then gave.
#[test]
fn a_folder_looked_up_is_said_as_a_lookup_and_not_as_a_measure() {
    let folder = Path::new("/home/cache");
    let mut out = Out::asked(folder, 100.0, By::Step).of(Asking::Place);
    let unanswered = [out.unanswered(110.0), out.unanswered(140.0)];
    let failed = out.answered(150.0, Some(&io::Error::other("stale")));
    let mut heartbeats = Out::asked(Path::new("/data"), 100.0, By::Heartbeat);
    let (silent, under) = (Path::new("/data"), Path::new("/data/builds"));
    let lay = noted(&[("/data/builds", "/data"), ("/data/logs", "/data")]);
    let (place, room) = (Asking::Place, Asking::Room);
    let asks = [
        (folder, place, 100.5),
        (under, place, 100.6),
        (Path::new("/data/logs"), place, 100.65),
        (Path::new("/var/tmp"), place, 100.7),
        (silent, place, 100.72),
        (Path::new("/home"), room, 100.75),
        (silent, room, 100.8),
        (folder, place, 103.0),
        (under, place, 104.0),
    ];
    let follows = asks.map(|(path, asking, now)| heartbeats.followed((path, asking), &lay, now));
    let mut itself = Out::asked(silent, 100.0, By::Heartbeat);
    let itself = itself.followed((silent, place), &lay, 100.1);
    let warns = crate::WARNING_LEVEL;
    let idle = "the guard does nothing, and its status goes unstamped";
    let met = |asks: &str| {
        Some(format!(
            "disk-guard: the heartbeat's measure of /data is out as the step {asks}, {idle}"
        ))
    };
    let behind = |lasted: &str, asks: &str| {
        Some(format!(
            "{warns}disk-guard: /data hasn't answered the heartbeat's measure for \
             {lasted}, and the step now {asks} {idle}"
        ))
    };
    assert_eq!(
        (unanswered, failed, follows, itself),
        (
            [
                None,
                Some(format!(
                    "{warns}disk-guard: /home/cache hasn't answered a lookup for 40 s; \
                     until it does the guard's steps wait on it, and its status goes \
                     unstamped"
                ))
            ],
            Some(format!(
                "{warns}disk-guard: /home/cache failed its lookup after 50 s: stale"
            )),
            [
                met("looks up /home/cache: should neither answer"),
                met("looks up /data/builds on it: should it not answer"),
                None,
                None,
                None,
                met("measures /home: should neither answer"),
                met("measures it too: should it not answer"),
                behind("3 s", "looks up /home/cache: while neither answers"),
                behind("4 s", "looks up /data/builds on it: until it answers"),
            ],
            met("looks up /data itself: should it not answer")
        ),
        "a folder the step is out looking up isn't named as a lookup at the second \
         beat to find it so, or as it fails; or a step that goes out looking one up \
         behind the heartbeat's thread says it measures the folder; or names no \
         folder of its own that it last found on the disk that thread measures, \
         the first alone, or one beside after it; or says nothing of the first disk it \
         measures after, or as it then measures that path; or that it looks up \
         \"it too\" where the folder is that very path"
    );
}

// The guard asks the disk of folders another process named: one
// an account asks cleared, a tree a session left, the folder a
// collect is asked for. Named as it is in a line of the guard's
// own, one holding a line break wrote a second line, which read
// as the guard's.
#[test]
fn a_folder_a_line_cant_say_as_it_is_is_said_quoted_in_every_line_that_names_it() {
    let odd = Path::new("/data/one\ntwo");
    let asked = || Out::asked(odd, 100.0, By::Step).of(Asking::Place);
    let twice = |out: &mut Out| [out.unanswered(110.0), out.unanswered(140.0)];
    let (mut out, mut failed, mut run) = (asked(), asked(), asked());
    let mut open = asked().of(Asking::Open);
    let opened = twice(&mut open)[1].take();
    let unanswered = twice(&mut out)[1].take();
    let _ = twice(&mut failed);
    let _ = run.unanswered(110.0);
    let mut kept = Out::asked(odd, 100.0, By::Heartbeat).of(Asking::Write);
    let _ = twice(&mut kept);
    let mut silent = Out::asked(odd, 100.0, By::Heartbeat);
    let mut beside = Out::asked(Path::new("/data"), 100.0, By::Heartbeat);
    let lines = [
        unanswered,
        run.found_in_run(120.0, (3, 4, 60.0)),
        out.answered(150.0, None),
        failed.answered(150.0, Some(&io::Error::other("stale"))),
        kept.back(150.0),
        silent.followed((Path::new("/home"), Asking::Room), &Lay::default(), 103.0),
        beside.followed((odd, Asking::Place), &Lay::default(), 103.0),
        opened,
        open.answered(150.0, None),
    ];
    let whole = |line: &Option<String>| {
        let line = line.as_deref().unwrap_or_default();
        line.contains(r#""/data/one\ntwo""#) && !line.contains('\n')
    };
    assert_eq!(
        lines.each_ref().map(whole),
        [true; 9],
        "a folder whose name holds a line break was named as it is, or not at \
         all: by the second beat to find it out, by a beat that names a run, as \
         it answered, as it failed, as the heartbeat's thread came back from a \
         write there, or by a step that went out behind a measure of it or \
         looking it up; or a writer's open file so named was, by the second \
         beat or as it answered: {lines:?}"
    );
}

// A look for a folder's disk that was said out and finds no
// folder where the last watch found one is said so, as a
// warning: an automount that lets a folder go answers so after
// minutes, however many beats found it out, and its disk may
// then leave what the guard watches with no line. One that
// finds its disk, or fails, is said as any asking is; so is
// one of a folder the last watch found none at, which didn't
// go; and one never said out says nothing. Said as answered,
// the last word of the folder read as a disk that was back.
#[test]
fn a_look_said_out_that_finds_no_folder_there_is_said_so_and_not_as_answered() {
    let warns = crate::WARNING_LEVEL;
    let found_by = |beats: u32| {
        let mut out = Out::asked(Path::new("/mnt/x"), 100.0, By::Step).of(Asking::Place);
        for _ in 0..beats {
            let _ = out.unanswered(140.0);
        }
        out
    };
    let answered = Some("disk-guard: /mnt/x answered its lookup after 50 s".to_owned());
    let said = [
        found_by(4).looked(150.0, &Ok(None), true),
        found_by(2).looked(150.0, &Ok(Some(7)), true),
        found_by(2).looked(150.0, &Err(io::Error::other("stale")), true),
        found_by(2).looked(150.0, &Ok(None), false),
        found_by(1).looked(150.0, &Ok(None), true),
    ];
    assert_eq!(
        said,
        [
            Some(format!(
                "{warns}disk-guard: /mnt/x is a folder no longer: its lookup found none \
                 after 50 s"
            )),
            answered.clone(),
            Some(format!(
                "{warns}disk-guard: /mnt/x failed its lookup after 50 s: stale"
            )),
            answered,
            None
        ],
        "a look for a folder's disk, found out by four beats, that found no folder \
         where the last watch found one wasn't said so as a warning; or one that \
         found its disk, or failed, or found no folder where none was, was said \
         otherwise than any asking; or one a single beat found out said something"
    );
}
