//! How the scripts another machine runs keep a stop's record there: in
//! its place at once, then synced with its folder behind the script,
//! which waits for no sync, and kept all the same where there is no
//! sync or it fails.

use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::sync::{PoisonError, mpsc};
use std::time::Duration;

use pineapple::pause;
use pineapple::pause::carry;
use test_pace::Timed;

use super::super::carry::heard;
use super::super::shell::{on_path, script_bare_with, shell};
use super::super::{FORKS, scratch};

/// A mycelium that says starts stand open, and refused once asked.
const MYCELIUM: &str = "#!/bin/sh\ncase \"$2\" in\n\
    stop) echo '{\"Ok\":{\"Starts\":{\"stopped\":true}}}';;\n\
    *) echo '{\"Ok\":{\"Starts\":{\"stopped\":false}}}';;\nesac\n";

/// A mycelium that says starts stand open, and fails where it is
/// asked to refuse them, saying why.
const AWAY: &str = "#!/bin/sh\ncase \"$2\" in\n\
    stop) echo 'the node is away' >&2\nexit 3;;\n\
    *) echo '{\"Ok\":{\"Starts\":{\"stopped\":false}}}';;\nesac\n";

/// A rename that says it is asked, waits to be told to go on, writes
/// down what told it, and is then the real one, which stands where
/// `MV` does.
const MOVES: &str = "#!/bin/sh\n: >\"$HOME/moving\"\n\
    IFS= read -r by <\"$HOME/moved\"\necho \"$by\" >>\"$HOME/renamed\"\n\
    exec 'MV' \"$@\"\n";

/// What [`held`] does first: the first time it is asked in a run, it
/// waits to be told to go on, and writes down what told it.
const HOLDS: &str = "#!/bin/sh\nif [ ! -e \"$HOME/asked-once\" ]; then\n\
    : >\"$HOME/asked-once\"\nIFS= read -r by <\"$HOME/held\"\n\
    echo \"$by\" >\"$HOME/went-on\"\nfi\n";

/// A sync that writes down what it finds as it begins, the files in a
/// folder it is given first or whether a record given first is in its
/// place, waits at its gate, then writes down what let it go and what
/// it is asked to sync as it stands then: a file's name and first
/// line, or the files in a folder. One given a record and its folder
/// and one given a folder alone each have a gate and a file of their
/// own, named for how many they are given, so neither writes into the
/// other's. Any other, as neither script should ask, one given no
/// name or more than two, writes into a third file and has no gate,
/// so it goes straight on, let go by nothing. It is written with
/// nothing but what sh itself does.
const SYNC: &str = "#!/bin/sh\ncase $# in\n1 | 2) n=$# ;;\n*) n=0 ;;\nesac\n\
    if [ -d \"$1\" ]; then\necho 'begun:' \"$1\"/*\n\
    elif [ -e \"$1\" ]; then\necho \"begun: ${1##*/} in place\"\n\
    else\necho \"begun: no ${1##*/}\"\nfi >>\"$HOME/synced$n\"\n\
    IFS= read -r by <\"$HOME/gate$n\"\n{\n\
    echo \"let go $by\"\nfor f; do\nif [ -d \"$f\" ]; then\n\
    echo 'folder:' \"$f\"/*\nelse\nIFS= read -r first <\"$f\"\n\
    echo \"record: ${f##*/} $first\"\nfi\ndone\necho done\n} >>\"$HOME/synced$n\"\n";

/// A sync that fails, saying why.
const FAILS: &str = "#!/bin/sh\necho 'sync: no such disk' >&2\nexit 1\n";

/// All a script says on its error output where it ends well.
const BEGUN: &str = "pineapple: begun there\n";

/// What lets a sync go once the script that began it has answered.
const ANSWERED: &str = "once the script answered";

/// What lets a mycelium held at its first ask go on.
const RECORD_BEGUN: &str = "once the record's sync had begun";

/// What lets that mycelium go on where a sync of the folder alone
/// has begun before it is asked anything, as none should.
const MARKS_BEGUN: &str = "with the folder's own sync begun too soon";

/// What lets a held rename go on with no sync begun before it.
const NONE_BEGUN: &str = "with no sync begun before it";

/// What lets a held rename go on where a sync has begun before it,
/// as none should.
const BEGUN_FIRST: &str = "after a sync that began before it";

/// What lets go what has waited [`WAITED`] for the above.
const BY_TIME: &str = "by time alone";

/// How long, on an idle host and longer on a busy one, and the slack
/// [`Timed::within`] gives every wait besides, a mycelium is
/// held for a record's sync that hasn't begun, and a script that
/// waits for a sync at a gate is left waiting from when its first
/// such sync began, before either is let go without it; and how long
/// a sync let go has to write down what it synced.
const WAITED: Duration = Duration::from_secs(20);

/// How long, on an idle host and longer on a busy one, a rename is
/// held for a sync begun before it to write down what it found, and
/// a mycelium whose record's sync has begun for one of the folder
/// alone begun too soon. [`Timed::within`] gives every wait its
/// slack besides, more than this is, and a right script waits all of
/// both: a third of a second each time on an idle host.
const LOOKED: Duration = Duration::from_millis(100);

/// The file a sync of a record and its folder writes into, which a
/// run that keeps a record is awaited by; with it that of a sync of
/// the folder alone, for a run that marks it after; and that alone,
/// for a run that only takes a record away.
const RECORD: &[&str] = &["synced2"];
const BOTH: &[&str] = &["synced2", "synced1"];
const FOLDER: &[&str] = &["synced1"];

/// What a run left behind it.
#[derive(Debug, PartialEq, Eq)]
struct Behind {
    /// What let its mycelium go on, where it asked one that is held.
    went_on: String,
    /// What let each rename it asked go on, where its rename is held.
    renamed: String,
    /// What any other sync, as one given no name, which would sync
    /// every disk, had written down by the time what the run left was
    /// read: nothing, where none is asked.
    other: String,
    /// What its sync of the record and its folder wrote down.
    record: String,
    /// What its sync of the folder alone, begun as it exited, wrote
    /// down.
    marks: String,
}

/// [`MYCELIUM`], held the first time it is asked in a run.
fn held() -> String {
    MYCELIUM.replacen("#!/bin/sh\n", HOLDS, 1)
}

/// [`MOVES`], with the real rename it ends as.
fn moves() -> String {
    MOVES.replacen("MV", &on_path("mv").to_string_lossy(), 1)
}

/// Runs `script` in `home` on the bare path a run of the stop's script
/// made there, answering how it ended and what it said on its error
/// output.
fn bare(home: &Path, script: &str) -> (Option<i32>, String) {
    let _held = FORKS.lock().unwrap_or_else(PoisonError::into_inner);
    let bin = home.join("bare");
    let ran = std::process::Command::new(bin.join("sh"))
        .arg("-c")
        .arg(script)
        .env("HOME", home)
        .env_remove("XDG_STATE_HOME")
        .env("PATH", &bin)
        .output()
        .expect("sh runs");
    (
        ran.status.code(),
        String::from_utf8_lossy(&ran.stderr).into_owned(),
    )
}

/// A pipe named `name` in `home`, made where it isn't there, opened to
/// read as well as write: so neither this nor what reads it waits for
/// the other to open it, and a line written is kept until it is read.
fn pipe(home: &Path, name: &str) -> File {
    let path = home.join(name);
    if !path.exists() {
        let _held = FORKS.lock().unwrap_or_else(PoisonError::into_inner);
        let made = std::process::Command::new("mkfifo")
            .arg(&path)
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "a pipe is made at {}", path.display());
    }
    fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&path)
        .expect("the pipe opens")
}

/// Minds a run in `home` until it has `answered`. A rename held as
/// it is asked is let go on once a sync begun before it has written
/// down what it found, or once [`LOOKED`] has passed with none
/// begun, and is told which. What such a sync found is no record in
/// its place where the record is new there, as a stop's and a copy's
/// are; a resume's record is there already, so its rename shows only
/// which let it go. A mycelium held at its first ask is let go on
/// once the record's sync has begun, which shows that sync begun
/// before anything is asked, and [`LOOKED`] has passed since with no
/// sync of the folder alone begun, or at once where one has, which
/// it is told. What has waited [`WAITED`] is let go by time alone,
/// which what it writes down then says: that mycelium where no such
/// sync begins, and, counted from when a sync at a gate began and so
/// not from before the run had its turn among the cases, each such
/// sync a script waits for, again every so long while the run still
/// hasn't answered.
fn minds(home: &Path, answered: &mpsc::Receiver<()>, gates: [&File; 2], held: [&File; 2]) {
    let [mut held, mut moved] = held;
    let (mut asked, mut begun, mut went_on) = (None, None, false);
    let (mut moving, mut seen) = (None, None);
    while matches!(answered.try_recv(), Err(mpsc::TryRecvError::Empty)) {
        if home.join("moving").exists() {
            let since = moving.get_or_insert_with(Timed::start);
            // Nothing there to read is no sync begun before the rename.
            let looked = ["synced2", "synced1", "synced0"].iter().any(|file| {
                fs::read_to_string(home.join(file)).is_ok_and(|found| !found.is_empty())
            });
            if looked || !since.within(LOOKED) {
                let by = if looked { BEGUN_FIRST } else { NONE_BEGUN };
                let _ = fs::remove_file(home.join("moving"));
                let _ = writeln!(moved, "{by}");
                moving = None;
            }
        }
        let (record, marks) = ["synced2", "synced1"]
            .map(|file| home.join(file).exists())
            .into();
        if !went_on && home.join("asked-once").exists() {
            let since = asked.get_or_insert_with(Timed::start);
            let by = if marks {
                Some(MARKS_BEGUN)
            } else if record && !seen.get_or_insert_with(Timed::start).within(LOOKED) {
                Some(RECORD_BEGUN)
            } else if !record && !since.within(WAITED) {
                Some(BY_TIME)
            } else {
                None
            };
            if let Some(by) = by {
                let _ = writeln!(held, "{by}");
                (went_on, seen) = (true, None);
            }
        }
        if record || marks {
            let since = begun.get_or_insert_with(Timed::start);
            if !since.within(WAITED) {
                for mut gate in gates {
                    let _ = writeln!(gate, "{BY_TIME}");
                }
                *since = Timed::start();
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Runs `run` while each sync it starts in `home` of a record and
/// its folder, or of a folder alone, waits at its gate, lets them go
/// once `run` has answered, and answers `run`'s answer and what it
/// left behind it, once each sync `awaited`, by the file it writes
/// into, has written down what it synced. A run
/// that waits for such a sync answers only once time alone has let
/// that sync go, which the sync writes down; any other sync holds no
/// run, and what it wrote down is answered apart. Its pipes are
/// taken away as it ends, so what comes to one late finds none and
/// goes on, where it would wait for good on one nobody writes to.
fn let_go<T>(home: &Path, awaited: &[&str], run: impl FnOnce() -> T) -> (T, Behind) {
    let (gate1, gate2) = (pipe(home, "gate1"), pipe(home, "gate2"));
    let (held, moved) = (pipe(home, "held"), pipe(home, "moved"));
    let _ = fs::remove_file(home.join("asked-once"));
    let (answers, answered) = mpsc::channel::<()>();
    let pipes = ([&gate1, &gate2], [&held, &moved]);
    let ran = std::thread::scope(|scope| {
        // Taken whole, so a run that panics drops it and the minding ends.
        let answers = answers;
        scope.spawn(move || minds(home, &answered, pipes.0, pipes.1));
        let ran = run();
        let _ = answers.send(());
        ran
    });
    for mut gate in [&gate1, &gate2] {
        writeln!(gate, "{ANSWERED}").expect("the sync is let go");
    }
    // Nothing there yet reads as nothing written down so far.
    let said = |file: &str| fs::read_to_string(home.join(file)).unwrap_or_default();
    let done = |file: &str| said(file).ends_with("done\n");
    let since = Timed::start();
    while since.within(WAITED) && !awaited.iter().all(|file| done(file)) {
        std::thread::sleep(Duration::from_millis(10));
    }
    let [went_on, renamed, other, record, marks] =
        ["went-on", "renamed", "synced0", "synced2", "synced1"].map(|file| {
            let said = said(file);
            let _ = fs::remove_file(home.join(file));
            said
        });
    for pipe in ["gate1", "gate2", "held", "moved"] {
        let _ = fs::remove_file(home.join(pipe));
    }
    let behind = Behind {
        went_on,
        renamed,
        other,
        record,
        marks,
    };
    (ran, behind)
}

#[test]
fn a_record_another_machine_keeps_is_in_place_at_once_and_synced_behind_the_script() {
    // A home with a space in its name, which each script must keep whole.
    let home = scratch("script kept synced");
    let stops = home.join(".local/state/pineapple/stops");
    let at = |file: &str| stops.join(file).to_string_lossy().into_owned();
    let said = pause::record("stop-all-1", "here", 1);
    let (held, moves) = (held(), moves());
    let made = [
        ("mycelium", held.as_str()),
        ("sync", SYNC),
        ("mv", moves.as_str()),
    ];
    let marked = format!(
        "{} {} {}",
        at("stop-all-1.json"),
        at("stop-all-1.realms-noted"),
        at("stop-all-1.stopped")
    );
    let (stop, behind) = let_go(&home, BOTH, || {
        script_bare_with(&home, &said, "stop", None, &made)
    });
    assert_eq!(
        (stop.ended, stop.said.as_str()),
        (Some(0), BEGUN),
        "the stop takes, saying no more than that it began"
    );
    let synced = |record: &str, files: &str| Behind {
        went_on: format!("{RECORD_BEGUN}\n"),
        renamed: format!("{NONE_BEGUN}\n"),
        other: String::new(),
        record: format!(
            "begun: {record}.json in place\nlet go {ANSWERED}\nrecord: {record}.json {said}\n\
             folder: {files}\ndone\n"
        ),
        marks: format!("begun: {files}\nlet go {ANSWERED}\nfolder: {files}\ndone\n"),
    };
    assert_eq!(
        behind,
        synced("stop-all-1", &marked),
        "a stop's record is synced whole in its place, with its folder, by a sync begun \
         once it was there, though its one rename was held for one begun sooner, and \
         before mycelium was asked anything; and its folder again, with the marks made \
         since, by one begun as the script exited and not while that mycelium was held \
         for it; the script waited for neither, and asked no other, as of every disk"
    );

    let record = heard("slack:C1:1.000000");
    let mut copy = record.clone();
    copy["carried_from"] = serde_json::json!("listener");
    let given = carry::script("slack-C1-1.000000", &record, "listener", None);
    let (ran, behind) = let_go(&home, RECORD, || bare(&home, &given));
    assert_eq!(
        (ran.0, ran.1.as_str()),
        (Some(0), BEGUN),
        "the copy is kept, its script saying no more than that it began"
    );
    let files = format!("{} {marked}", at("slack-C1-1.000000.json"));
    assert_eq!(
        behind,
        Behind {
            went_on: String::new(),
            renamed: format!("{NONE_BEGUN}\n"),
            other: String::new(),
            record: format!(
                "begun: slack-C1-1.000000.json in place\nlet go {ANSWERED}\n\
                 record: slack-C1-1.000000.json {copy}\nfolder: {files}\ndone\n"
            ),
            marks: String::new(),
        },
        "and so is the copy of a stop a reader gives it, by the one sync its script \
         leaves, begun once the copy was in its place, its one rename held too, \
         nothing being marked after"
    );

    let (resume, behind) = let_go(&home, BOTH, || {
        script_bare_with(&home, &said, "resume", None, &made)
    });
    assert_eq!(
        (resume.ended, resume.said.as_str()),
        (Some(0), BEGUN),
        "the resume takes, saying no more than that it began"
    );
    let resumed = format!(
        "{} {} {} {} {}",
        at("slack-C1-1.000000.json"),
        at("stop-all-1.json"),
        at("stop-all-1.realms-noted"),
        at("stop-all-1.resumed"),
        at("stop-all-1.stopped")
    );
    assert_eq!(
        behind,
        synced("stop-all-1", &resumed),
        "and the mark a resume leaves is synced as a stop's are, its rename held and \
         its mycelium as a stop's"
    );
    others_seen(&home);
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_copy_taken_away_is_synced_gone_behind_its_script() {
    let home = scratch("script copy taken away");
    let bin = home.join("bare");
    fs::create_dir_all(&bin).expect("a bare bin folder");
    for program in ["sh", "mkdir", "mv", "rm", "grep"] {
        // The shell the cases run under stands as that path's sh.
        let named = if program == "sh" {
            shell()
        } else {
            program.to_owned()
        };
        std::os::unix::fs::symlink(on_path(&named), bin.join(program)).expect("on the path");
    }
    {
        let _held = FORKS.lock().unwrap_or_else(PoisonError::into_inner);
        crate::shell_written::program(&bin.join("sync"), SYNC);
    }
    let stops = home.join(".local/state/pineapple/stops");
    let record = heard("slack:C1:1.000000");
    let given = carry::script("slack-C1-1.000000", &record, "listener", None);
    let (kept, _) = let_go(&home, RECORD, || bare(&home, &given));
    assert_eq!(kept.0, Some(0), "the copy is kept there: {}", kept.1);
    // A stop of that machine's own reader, which no end takes away.
    let own = stops.join("slack-C2-2.000000.json");
    fs::write(&own, record.to_string()).expect("its own");

    let taken = carry::taken_away("slack-C1-1.000000");
    let (ran, behind) = let_go(&home, FOLDER, || bare(&home, &taken));

    let own = own.to_string_lossy();
    assert_eq!(
        (ran.0, ran.1.as_str(), behind),
        (
            Some(0),
            BEGUN,
            Behind {
                went_on: String::new(),
                renamed: String::new(),
                other: String::new(),
                record: String::new(),
                marks: format!("begun: {own}\nlet go {ANSWERED}\nfolder: {own}\ndone\n"),
            }
        ),
        "a copy taken away is gone from its folder before the one sync its script \
         leaves begins, of the folder alone, which the script doesn't wait for: a \
         power loss after it puts no copy back to stand with nothing left to end it"
    );
    // The end sent again, as after a run cut off before its sync.
    let (again, behind) = let_go(&home, FOLDER, || bare(&home, &taken));
    assert_eq!(
        (again.0, behind.marks),
        (
            Some(0),
            format!("begun: {own}\nlet go {ANSWERED}\nfolder: {own}\ndone\n")
        ),
        "an end that finds no copy to drop syncs the folder all the same, so a drop \
         whose own sync was cut off is still kept"
    );
    let _ = fs::remove_dir_all(&home);
}

/// Holds that a sync neither script asks is seen, in a `home` whose
/// bare path a run has made with [`SYNC`] and [`MOVES`] on it: a
/// script there waits for one given no name and one given three,
/// renames a file, and leaves one of two names behind it as the
/// scripts leave theirs. No script's own run shows it, since a right
/// one asks no such sync, and what it would write is nothing whatever
/// [`SYNC`] does.
fn others_seen(home: &Path) {
    let asked = "sync\n: >\"$HOME/x\"\nsync \"$HOME/x\" \"$HOME/x\" \"$HOME/x\"\n\
        mv \"$HOME/x\" \"$HOME/y\"\n\
        sync \"$HOME/y\" \"$HOME/y\" >/dev/null 2>&1 </dev/null &\n";
    let (ran, behind) = let_go(home, RECORD, || bare(home, asked));
    let seen = Behind {
        went_on: String::new(),
        renamed: format!("{BEGUN_FIRST}\n"),
        other: "begun: no \nlet go \ndone\nbegun: x in place\nlet go \n\
                record: x \nrecord: x \nrecord: x \ndone\n"
            .to_owned(),
        record: format!("begun: y in place\nlet go {ANSWERED}\nrecord: y \nrecord: y \ndone\n"),
        marks: String::new(),
    };
    assert_eq!(
        (ran.0, behind),
        (Some(0), seen),
        "a sync given no name and one given three, as neither script asks, go on \
         held at no gate and let go by nothing, are written down apart from the two \
         a script does ask, and are seen as begun before a rename after them"
    );
}

#[test]
fn a_stop_that_ends_badly_there_has_its_record_and_marks_synced_all_the_same() {
    let said = pause::record("stop-all-1", "here", 1);
    // With no mycelium on its path a stop ends as a command not found,
    // before any mark is made after its record. One whose mycelium
    // fails as it is asked to refuse starts ends once the mark that
    // they were asked refused is made, which the exit's sync must find.
    let ends = [
        ("script kept unfound", "", 127, "no mycelium here", ""),
        ("script kept away", AWAY, 70, "the node is away", "stopped"),
    ];
    for (name, mycelium, ended, told, mark) in ends {
        let home = scratch(name);
        let stops = home.join(".local/state/pineapple/stops");
        let at = |file: &str| stops.join(file).to_string_lossy().into_owned();
        let made = [("mycelium", mycelium), ("sync", SYNC)];
        let (stop, behind) = let_go(&home, BOTH, || {
            script_bare_with(&home, &said, "stop", None, &made)
        });
        assert_eq!(
            (stop.ended, stop.said),
            (Some(ended), format!("{BEGUN}{told}\n")),
            "a stop that ends badly ({name}) ends as it did, its syncs changing nothing \
             of how"
        );
        let mut files = format!(
            "{} {}",
            at("stop-all-1.json"),
            at("stop-all-1.realms-noted")
        );
        if !mark.is_empty() {
            files = format!("{files} {}", at(&format!("stop-all-1.{mark}")));
        }
        assert_eq!(
            behind,
            Behind {
                went_on: String::new(),
                renamed: String::new(),
                other: String::new(),
                record: format!(
                    "begun: stop-all-1.json in place\nlet go {ANSWERED}\n\
                     record: stop-all-1.json {said}\nfolder: {files}\ndone\n"
                ),
                marks: format!("begun: {files}\nlet go {ANSWERED}\nfolder: {files}\ndone\n"),
            },
            "and the record it kept is synced, and its folder again as it exits, with \
             each mark made by then, though it exits badly ({name})"
        );
        let _ = fs::remove_dir_all(&home);
    }
}

#[test]
fn a_record_is_kept_there_unsaid_where_its_sync_fails_or_there_is_none() {
    let said = pause::record("stop-all-1", "here", 1);
    let record = heard("slack:C1:1.000000");
    let mut copy = record.clone();
    copy["carried_from"] = serde_json::json!("listener");
    for (name, sync) in [("script-kept-unsynced", FAILS), ("script-kept-no-sync", "")] {
        let home = scratch(name);
        let stops = home.join(".local/state/pineapple/stops");
        let kept = |file: &str| fs::read_to_string(stops.join(file)).ok();
        let made = [("mycelium", MYCELIUM), ("sync", sync)];
        let stop = script_bare_with(&home, &said, "stop", None, &made);
        assert_eq!(
            (stop.ended, stop.said.as_str()),
            (Some(0), BEGUN),
            "a stop whose record can't be synced ({name}) takes all the same, and says \
             nothing more than one that can"
        );
        assert_eq!(
            (
                kept("stop-all-1.json"),
                stops.join("stop-all-1.stopped").exists()
            ),
            (Some(format!("{said}\n")), true),
            "its record in place and agents' starts asked refused ({name})"
        );
        let (ended, told) = bare(
            &home,
            &carry::script("slack-C1-1.000000", &record, "listener", None),
        );
        assert_eq!(
            (ended, told.as_str()),
            (Some(0), BEGUN),
            "and so does a copy given ({name})"
        );
        assert_eq!(
            (
                kept("slack-C1-1.000000.json"),
                home.join("bare/sync").exists()
            ),
            (Some(format!("{copy}\n")), !sync.is_empty()),
            "which is in place too, with only the sync the case names on its path ({name})"
        );
        let _ = fs::remove_dir_all(&home);
    }
}

/// A rename that says it is asked, under a name of its own, waits to
/// be told to go on, and is then the real one, which stands where
/// `MV` does.
const WAITS: &str = "#!/bin/sh\n: >\"$HOME/moving.$$\"\n\
    IFS= read -r by <\"$HOME/moved\"\nexec 'MV' \"$@\"\n";

/// A rename that fails, saying why.
const UNMOVED: &str = "#!/bin/sh\necho 'mv: no room' >&2\nexit 1\n";

/// A bare path in `home` for a copy's script, with `rename` as its
/// `mv` and no sync.
fn bare_with(home: &Path, rename: &str) {
    let bin = home.join("bare");
    fs::create_dir_all(&bin).expect("a bare bin folder");
    for program in ["sh", "mkdir", "rm"] {
        // The shell the cases run under stands as that path's sh.
        let named = if program == "sh" {
            shell()
        } else {
            program.to_owned()
        };
        std::os::unix::fs::symlink(on_path(&named), bin.join(program)).expect("on the path");
    }
    let _held = FORKS.lock().unwrap_or_else(PoisonError::into_inner);
    crate::shell_written::program(&bin.join("mv"), rename);
}

/// The files in `home`'s stops folder, in name order.
fn kept_in(home: &Path) -> Vec<String> {
    let stops = home.join(".local/state/pineapple/stops");
    let mut files: Vec<String> = fs::read_dir(stops)
        .expect("the stops folder")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    files.sort();
    files
}

#[test]
fn two_runs_of_a_copys_script_at_once_each_put_it_whole_and_leave_nothing_beside_it() {
    let rows = [
        ("script copy twice at once", [None, None], ["", ""]),
        (
            "script copy in two realms at once",
            [Some("work"), Some("personal")],
            [".personal", ".work"],
        ),
    ];
    for (folder, realms, own) in rows {
        let home = scratch(folder);
        bare_with(
            &home,
            &WAITS.replacen("MV", &on_path("mv").to_string_lossy(), 1),
        );
        let mut moved = pipe(&home, "moved");
        let record = heard("slack:C1:1.000000");
        let begin = |realm: Option<&str>| {
            let given = carry::script("slack-C1-1.000000", &record, "listener", realm);
            let _held = FORKS.lock().unwrap_or_else(PoisonError::into_inner);
            let bin = home.join("bare");
            std::process::Command::new(bin.join("sh"))
                .arg("-c")
                .arg(&given)
                .env("HOME", &home)
                .env_remove("XDG_STATE_HOME")
                .env("PATH", &bin)
                .stderr(std::process::Stdio::piped())
                .spawn()
                .expect("sh runs")
        };
        let runs = realms.map(begin);
        // Each run's rename, asked and waiting, with its copy written.
        let renaming = || {
            let files = fs::read_dir(&home).expect("the home").flatten();
            let asked =
                |file: &fs::DirEntry| file.file_name().to_string_lossy().starts_with("moving.");
            files.filter(asked).count()
        };
        let since = Timed::start();
        while since.within(WAITED) && renaming() < 2 {
            std::thread::sleep(Duration::from_millis(5));
        }
        let together = renaming();
        // What each wrote its copy under, less its shell's number.
        let written: Vec<String> = kept_in(&home)
            .iter()
            .map(|file| {
                file.trim_end_matches(|c: char| c.is_ascii_digit())
                    .to_owned()
            })
            .collect();
        for _ in 0..2 {
            writeln!(moved).expect("a rename is let go");
        }
        let ended: Vec<(Option<i32>, String)> = runs
            .into_iter()
            .map(|run| {
                let ran = run.wait_with_output().expect("the run ends");
                (
                    ran.status.code(),
                    String::from_utf8_lossy(&ran.stderr).into_owned(),
                )
            })
            .collect();

        let mut copy = record.clone();
        copy["carried_from"] = serde_json::json!("listener");
        let stops = home.join(".local/state/pineapple/stops");
        assert_eq!(
            (
                (together, written),
                ended,
                kept_in(&home),
                fs::read_to_string(stops.join("slack-C1-1.000000.json")).ok()
            ),
            (
                (
                    2,
                    own.map(|realm| format!("slack-C1-1.000000.new{realm}."))
                        .to_vec()
                ),
                vec![(Some(0), BEGUN.to_owned()), (Some(0), BEGUN.to_owned())],
                vec!["slack-C1-1.000000.json".to_owned()],
                Some(format!("{copy}\n"))
            ),
            "two runs of one copy's script, as a machine two realms list is given \
             at once, each write the copy under a name of their own, which holds \
             the realm each is asked in ahead of its shell's number, and rename \
             it into place: neither fails for the other's rename, the copy is \
             whole, and nothing is left beside it ({folder})"
        );
        let _ = fs::remove_dir_all(&home);
    }
}

/// A rename that sends the shell that asked it the signal `SIG`, as
/// a run is stopped there, and then does what stands where `THEN`
/// does: nothing, or the real rename.
const ENDS: &str = "#!/bin/sh\nkill -SIG \"$PPID\"\nTHEN\n";

/// What a run a signal stopped says as it ends.
const STOPPED: &str = "pineapple: stopped by a signal\n";

/// A realm no file's name takes as it is, and a shell reads as more.
const ODD: &str = "it's $(: >\"$HOME/ran\") a/b";

#[test]
fn a_copys_script_leaves_none_of_its_own_beside_the_stops_however_it_ends() {
    let real = format!("exec '{}' \"$@\"", on_path("mv").to_string_lossy());
    let ends = |signal: &str, then: &str| ENDS.replace("SIG", signal).replace("THEN", then);
    let kept = vec!["slack-C1-1.000000.json".to_owned()];
    let unmoved = (Some(1), "mv: no room\n", Vec::new());
    let stopped = (Some(1), STOPPED, Vec::new());
    let rows = [
        ("script copy unmoved", UNMOVED.to_owned(), None, unmoved),
        (
            "script copy hung up on",
            ends("HUP", ""),
            None,
            stopped.clone(),
        ),
        (
            "script copy unread",
            ends("PIPE", ""),
            None,
            stopped.clone(),
        ),
        ("script copy stopped", ends("TERM", ""), None, stopped),
        // Its rename done all the same, the copy is in place.
        (
            "script copy stopped late",
            ends("TERM", &real),
            None,
            (Some(1), STOPPED, kept.clone()),
        ),
        (
            "script copy odd realm",
            format!("#!/bin/sh\n{real}\n"),
            Some(ODD),
            (Some(0), "", kept),
        ),
    ];
    for (folder, rename, realm, (ends, why, left)) in rows {
        let home = scratch(folder);
        bare_with(&home, &rename);
        let record = heard("slack:C1:1.000000");
        let given = carry::script("slack-C1-1.000000", &record, "listener", realm);

        let (ended, said) = bare(&home, &given);

        assert_eq!(
            (ended, said, kept_in(&home), home.join("ran").exists()),
            (ends, format!("{BEGUN}{why}"), left, false),
            "a run that wrote its copy and couldn't rename it, or was stopped as \
             it did by a signal its shell can catch, fails, saying why, and takes \
             what it wrote away as it ends, so a failure each minute leaves no \
             file for each; one stopped as its rename lands leaves the copy in \
             place and no other; and a realm is named as a file takes it, so \
             none is a path or a command of the shell's ({folder})"
        );
        let _ = fs::remove_dir_all(&home);
    }
}
