//! The tests of what a machine says the harness its sessions start
//! under was built from: the commit the build its profile names
//! says, by its file or by its own name, since when the profile
//! names it, what it says and tells its log where that build's file
//! is not read, and how such a word is read when another node says
//! it.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::super::{Sources, SystemFiles, measure};
use super::says_what_it_was_built_from::{heard_from_text, held_first, said_with};

// How long a measure waits for its reading of a harness's link.
mod in_time;
// A build's file read where its look found it.
mod read_where_looked;

/// A commit, whole.
const COMMIT: &str = "89abcdef0123456789abcdef0123456789abcdef";

/// Another commit, whole.
const OTHER: &str = "fedcba9876543210fedcba9876543210fedcba98";

/// The file a build names its commit in, from the build's folder.
const FILE: &str = "share/agentic-harness/commit";

/// What the log is told follows of a build's file that is not read.
const SO: &str = "so this machine says nothing of the commit its harness was built from";

/// The folder `folder`, laid with each folder above it.
fn laid(folder: &Path) {
    std::fs::create_dir_all(folder).expect("folders laid");
}

/// A link at `at` that leads to `to`.
fn linked(to: &Path, at: &Path) {
    std::os::unix::fs::symlink(to, at).expect("a link laid");
}

/// The profile under `home`: a link to the build a machine's
/// sessions start under.
fn profile(home: &Path) -> PathBuf {
    home.join("node-harness")
}

/// What is measured of a machine whose harness's profile is
/// `profile`.
fn a_machine_whose_profile_is(profile: &Path) -> Sources {
    Sources {
        system: SystemFiles {
            harness: profile.to_owned(),
            ..SystemFiles::nowhere()
        },
        ..Sources::nowhere()
    }
}

/// A build under `home` named `name`, which names `commit` as the
/// commit it was built from where one is given, and the profile
/// pointed at it.
fn pointed_at(home: &Path, name: &str, commit: Option<&str>) -> PathBuf {
    let build = home.join(name);
    let says = build.join("share/agentic-harness");
    std::fs::create_dir_all(&says).expect("a build");
    if let Some(commit) = commit {
        std::fs::write(says.join("commit"), commit).expect("the file that names its commit");
    }
    let profile = profile(home);
    if profile.symlink_metadata().is_ok() {
        std::fs::remove_file(&profile).expect("the profile let go");
    }
    std::os::unix::fs::symlink(&build, &profile).expect("the profile pointed");
    build
}

/// What a machine whose profile is the one under `home` says its
/// sessions start under, as its record holds it, null where it says
/// nothing; and each line its log was told that names a file under
/// `home` or says anything of a harness, so a line that names no
/// path is seen too. It is measured on a thread of its own, which
/// has told its log nothing yet, as a process just begun.
fn measured(home: &Path) -> (Value, Vec<String>) {
    measured_at(home, &profile(home))
}

/// [`measured`], of a machine whose profile is `link`, a path under
/// `home`.
fn measured_at(home: &Path, link: &Path) -> (Value, Vec<String>) {
    let sources = a_machine_whose_profile_is(link);
    let under = home.display().to_string();
    std::thread::scope(|scope| {
        let measuring = scope.spawn(|| {
            let machine = serde_json::to_value(measure("tern", &sources));
            let says = machine.expect("a machine's record")["starts_under"].clone();
            let told = crate::lines::said();
            (
                says,
                told.into_iter()
                    .filter(|line| line.contains(&under) || line.contains("harness"))
                    .collect(),
            )
        });
        measuring.join().expect("the measuring ended")
    })
}

/// The second the link `link` was pointed, by its own time.
fn second_of(link: &Path) -> u64 {
    let at = link
        .symlink_metadata()
        .and_then(|link| link.modified())
        .expect("the link's own time");
    at.duration_since(std::time::UNIX_EPOCH)
        .expect("a time since 1970 began")
        .as_secs()
}

// A machine says the commit the build its profile names was built
// from, and since when by the profile's own time: the link's, never
// that of the build it names, which a store keeps at its first
// second.
#[test]
fn a_machine_says_the_commit_its_sessions_start_under_and_since_when() {
    let home = tempfile::tempdir().expect("a folder");
    let build = pointed_at(home.path(), "build", Some(&format!("{COMMIT}\n")));
    let long_ago = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1);
    for kept in [build.join("share/agentic-harness/commit"), build] {
        std::fs::File::open(&kept)
            .and_then(|kept| kept.set_modified(long_ago))
            .expect("the build's time set");
    }
    let pointed = second_of(&profile(home.path()));
    assert!(pointed > 1, "the link's own time is now's, not its build's");
    let (says, told) = measured(home.path());
    assert_eq!(says, json!({"commit": COMMIT, "since": pointed}));
    assert_eq!(told, Vec::<String>::new(), "and the log is told nothing");
}

// A profile pointed at another build says that build's commit at the
// next measure: nothing of the last is kept.
#[test]
fn a_profile_pointed_at_another_build_says_that_builds_commit() {
    let other = "fedcba9876543210fedcba9876543210fedcba98";
    let home = tempfile::tempdir().expect("a folder");
    pointed_at(home.path(), "first", Some(COMMIT));
    let (says, _) = measured(home.path());
    assert_eq!(
        says["commit"], COMMIT,
        "a commit with no line's end is read"
    );
    pointed_at(home.path(), "second", Some(other));
    let (says, _) = measured(home.path());
    assert_eq!(says["commit"], other);
}

// A machine with no profile, one whose profile names a build that is
// gone, and one whose build names no commit, as a build from before
// a build said one, each say nothing and tell the log nothing: none
// is a fault.
#[test]
fn a_machine_whose_build_names_no_commit_says_nothing_and_tells_no_log() {
    let none = tempfile::tempdir().expect("a folder");
    let gone = tempfile::tempdir().expect("a folder");
    let build = pointed_at(gone.path(), "build", Some(COMMIT));
    std::fs::remove_dir_all(build).expect("the build taken away");
    let old = tempfile::tempdir().expect("a folder");
    pointed_at(old.path(), "build", None);
    let each = [
        (none.path(), "no profile"),
        (gone.path(), "a profile to no build"),
        (old.path(), "a build that names no commit"),
    ];
    let said: Vec<_> = each
        .iter()
        .map(|(home, what)| (*what, measured(home)))
        .collect();
    let nothing: Vec<_> = each
        .iter()
        .map(|(_, what)| (*what, (Value::Null, Vec::<String>::new())))
        .collect();
    assert_eq!(said, nothing, "each says nothing and tells no log");
}

// A harness laid in a folder named by its commit writes no file of
// it, so the build's own name is read. A file that stands is the
// build's word whatever the build is named: read where it names a
// commit, and where it names none whole the name is never read past
// it, the log told of the file as of any build's.
#[test]
fn a_build_is_read_by_its_file_and_by_the_commit_it_is_named_by_where_it_writes_none() {
    let other = "fedcba9876543210fedcba9876543210fedcba98";
    let home = tempfile::tempdir().expect("a folder");
    pointed_at(home.path(), COMMIT, None);
    let pointed = second_of(&profile(home.path()));
    let (says, told) = measured(home.path());
    assert_eq!(
        says,
        json!({"commit": COMMIT, "since": pointed}),
        "a build that writes no file says the commit it is named by"
    );
    assert_eq!(told, Vec::<String>::new(), "and the log is told nothing");

    let home = tempfile::tempdir().expect("a folder");
    pointed_at(home.path(), COMMIT, Some(other));
    let (says, _) = measured(home.path());
    assert_eq!(
        says["commit"], other,
        "a file that names a commit is read, not the build's name"
    );

    let home = tempfile::tempdir().expect("a folder");
    pointed_at(home.path(), COMMIT, Some("89abcdef\n"));
    let (says, told) = measured(home.path());
    assert_eq!(
        says,
        Value::Null,
        "a file that names no commit whole is no fact, whatever the build is named"
    );
    let file = profile(home.path()).join(FILE);
    assert_eq!(
        told,
        [format!(
            "{} names no commit of forty of 0-9 and a-f alone, {SO}",
            file.display()
        )],
        "and the log is told of the file"
    );
}

// Only a folder that stands, reached through a link, and named by
// forty of 0-9 and a-f alone is read by its name: a build that is
// gone, one named in capitals, a short name, a name with more after
// the forty, and a folder that is no link each say nothing and tell
// the log nothing, where the same build named by a commit says it.
// A folder in the link's place says nothing though it is named by a
// commit and holds the file of one. The name read is the link's own
// target's: a link that leads through another to such a build says
// nothing, and one whose own target is so named says that name.
#[test]
fn a_build_named_by_no_commit_whole_or_gone_or_reached_by_no_link_says_nothing() {
    let named = |name: &str| {
        let home = tempfile::tempdir().expect("a folder");
        pointed_at(home.path(), name, None);
        measured(home.path())
    };
    assert_eq!(
        named(COMMIT).0["commit"],
        COMMIT,
        "a build named by a commit says it"
    );
    let nothing = (Value::Null, Vec::<String>::new());
    for name in [
        "89ABCDEF0123456789ABCDEF0123456789ABCDEF",
        "89abcdef",
        "89abcdef0123456789abcdef0123456789abcdef-harness",
        "89abcdef0123456789abcdef0123456789abcdeg",
    ] {
        assert_eq!(named(name), nothing, "a build named {name}");
    }
    let gone = tempfile::tempdir().expect("a folder");
    let build = pointed_at(gone.path(), COMMIT, None);
    std::fs::remove_dir_all(build).expect("the build taken away");
    assert_eq!(measured(gone.path()), nothing, "a build that is gone");
    let unlinked = tempfile::tempdir().expect("a folder");
    let folder = unlinked.path().join(COMMIT);
    laid(&folder.join("share/agentic-harness"));
    std::fs::write(folder.join(FILE), OTHER).expect("the file that names a commit");
    assert_eq!(
        measured_at(unlinked.path(), &folder),
        nothing,
        "a folder that is no link, though named by a commit and holding the file of one"
    );
    let chained = tempfile::tempdir().expect("a folder");
    pointed_at(chained.path(), COMMIT, None);
    let first = chained.path().join("first");
    linked(&profile(chained.path()), &first);
    assert_eq!(
        measured_at(chained.path(), &first),
        nothing,
        "a link that leads through another to a build named by a commit"
    );
    let hop = tempfile::tempdir().expect("a folder");
    laid(&hop.path().join("build/share/agentic-harness"));
    linked(&hop.path().join("build"), &hop.path().join(COMMIT));
    linked(&hop.path().join(COMMIT), &profile(hop.path()));
    assert_eq!(
        measured(hop.path()).0["commit"],
        COMMIT,
        "a link whose own target is named by a commit says that name"
    );
    std::fs::write(hop.path().join("build").join(FILE), OTHER).expect("the build's file");
    assert_eq!(
        measured(hop.path()).0["commit"],
        OTHER,
        "and the build's file, once it stands, is said over that name"
    );
}

/// What lays a build's file in the build, the first folder, by a way
/// that may lead to the second, which stands outside it.
type Lays = fn(&Path, &Path);

/// A way a build's file is laid by: what it is, what lays it, and
/// what the log is told of it where it is not read, none where it
/// is. `{out}` stands for where the file outside the build really
/// is, `{out-empty}` for the folder there that holds none, and
/// `{link}` for the profile.
type Way = (&'static str, Lays, Option<&'static str>);

/// The ways a build's file is laid by.
fn ways() -> [Way; 9] {
    const OUT: &str = "is reached by a link that leads out of its build, to {out}";
    const NOWHERE: &str = "is reached by {link}/share, a link that leads nowhere";
    [
        (
            "a share that is a link to a folder of the build",
            |build, _| {
                laid(&build.join("inner/agentic-harness"));
                std::fs::write(build.join("inner/agentic-harness/commit"), OTHER)
                    .expect("the file that names a commit");
                linked(&build.join("inner"), &build.join("share"));
            },
            None,
        ),
        (
            "a file that is a link out of the build",
            |build, outside| {
                laid(&build.join("share/agentic-harness"));
                linked(&outside.join("agentic-harness/commit"), &build.join(FILE));
            },
            Some(OUT),
        ),
        (
            "a share that is a link out of the build",
            |build, outside| linked(outside, &build.join("share")),
            Some(OUT),
        ),
        (
            "a share that is a link within the build, then a link out of it",
            |build, outside| {
                laid(&build.join("inner"));
                linked(&build.join("inner"), &build.join("share"));
                let folder = outside.join("agentic-harness");
                linked(&folder, &build.join("inner/agentic-harness"));
            },
            Some(OUT),
        ),
        (
            "a share that leaves the build and ends at a folder of the build",
            |build, outside| {
                laid(&build.join("inner/agentic-harness"));
                std::fs::write(build.join("inner/agentic-harness/commit"), OTHER)
                    .expect("the file that names a commit");
                linked(&build.join("inner"), &outside.join("back"));
                linked(&outside.join("back"), &build.join("share"));
            },
            None,
        ),
        (
            "a share that is a link to nothing",
            |build, outside| linked(&outside.join("none"), &build.join("share")),
            Some(NOWHERE),
        ),
        (
            "a folder of the file that is a link to nothing",
            |build, outside| {
                laid(&build.join("share"));
                linked(&outside.join("none"), &build.join("share/agentic-harness"));
            },
            Some("is reached by {link}/share/agentic-harness, a link that leads nowhere"),
        ),
        (
            "a file that is a link to nothing",
            |build, outside| {
                laid(&build.join("share/agentic-harness"));
                linked(&outside.join("none"), &build.join(FILE));
            },
            Some("is a link that leads to no file"),
        ),
        (
            "a folder of the file that is a link out of the build to one with no file",
            |build, outside| {
                laid(&build.join("share"));
                laid(&outside.join("empty"));
                linked(&outside.join("empty"), &build.join("share/agentic-harness"));
            },
            Some("is reached by a link that leads out of its build, to {out-empty}"),
        ),
    ]
}

/// A machine whose profile leads to what can't hold a build, laid
/// under the folder given by the function given, says nothing, and
/// its log is told the build's file can't be read, with `why`.
fn unread(what: &str, lay: fn(&Path), why: &str) {
    let home = tempfile::tempdir().expect("a folder");
    lay(home.path());
    let (says, told) = measured(home.path());
    assert_eq!(says, Value::Null, "{what} says nothing");
    let file = profile(home.path()).join(FILE);
    assert_eq!(
        told,
        [format!("{} can't be read: {why}, {SO}", file.display())],
        "and the log is told its file isn't read: {what}"
    );
}

/// A build under a home that is reached by a link, its profile a
/// link through another, each named from where it stands, says its
/// file's commit and tells its log nothing.
fn a_build_under_a_linked_home_is_read() {
    let home = tempfile::tempdir().expect("a folder");
    let real = home.path().join("real");
    laid(&real.join(COMMIT).join("share/agentic-harness"));
    std::fs::write(real.join(COMMIT).join(FILE), OTHER).expect("the build's file");
    linked(Path::new(COMMIT), &real.join("hop"));
    linked(Path::new("hop"), &profile(&real));
    linked(Path::new("real"), &home.path().join("alias"));
    let reached = home.path().join("alias");
    assert_eq!(
        measured_at(home.path(), &profile(&reached)),
        (
            json!({"commit": OTHER, "since": second_of(&profile(&reached))}),
            Vec::<String>::new()
        ),
        "a build under a linked home, reached through a hop named from where it stands"
    );
}

// A build's file is the build's word only where its way ends at a
// file in the build: a link among its folders that leads to another
// of the build is followed, though it leaves the build on its way,
// and one that ends outside the build, at a file or at a folder with
// none, be it the second link on the way, or leads nowhere, says
// nothing, the name not read past it, and the log is told which,
// with where the way ends or which link leads nowhere, a file that
// is itself a link to nothing in the words of any such file. The
// folder outside is named as the build is and more, so a build is
// never told from it by its name's first letters. A link to a plain
// file and a link that leads to itself say nothing, and the log is
// told the file isn't read. A build under a home that is reached
// by a link, itself reached by a link through another whose targets
// are named from where they stand, is read as any.
#[test]
fn a_builds_file_is_read_by_a_way_that_stays_in_the_build_and_any_other_is_told() {
    for (what, lay, why) in ways() {
        let home = tempfile::tempdir().expect("a folder");
        let outside = home.path().join(format!("{COMMIT}-outside"));
        let build = home.path().join(COMMIT);
        laid(&build);
        laid(&outside.join("agentic-harness"));
        std::fs::write(outside.join("agentic-harness/commit"), OTHER)
            .expect("a file outside the build");
        lay(&build, &outside);
        linked(&build, &profile(home.path()));
        let (says, told) = measured(home.path());
        let file = profile(home.path()).join(FILE);
        if let Some(why) = why {
            let real = outside
                .canonicalize()
                .expect("the folder outside, as it stands");
            let why = why
                .replace("{out-empty}", &real.join("empty").display().to_string())
                .replace(
                    "{out}",
                    &real.join("agentic-harness/commit").display().to_string(),
                )
                .replace("{link}", &profile(home.path()).display().to_string());
            assert_eq!(says, Value::Null, "{what} says nothing");
            assert_eq!(told, [format!("{} {why}, {SO}", file.display())], "{what}");
        } else {
            assert_eq!(says["commit"], OTHER, "{what} is read: {told:?}");
            assert_eq!(told, Vec::<String>::new(), "{what} tells the log nothing");
        }
    }
    unread(
        "a link to a plain file",
        |home| {
            std::fs::write(home.join(COMMIT), OTHER).expect("a plain file named by a commit");
            linked(&home.join(COMMIT), &profile(home));
        },
        "Not a directory (os error 20)",
    );
    unread(
        "a link that leads to itself",
        |home| {
            linked(&home.join("round"), &home.join("round"));
            linked(&home.join("round"), &profile(home));
        },
        &std::io::Error::from(rustix::io::Errno::LOOP).to_string(),
    );
    a_build_under_a_linked_home_is_read();
}

// A build whose file names no commit whole is no fact, though the
// build itself is named by a commit, which is never read past a file
// that stands; and the log is told why, the file named: a short
// commit, one in capitals, one with
// a word after it, one with a second line's end, one with a space
// before it, a file that holds nothing, and a file past the bytes
// read of one.
#[test]
fn a_builds_file_that_names_no_commit_whole_is_no_fact_and_the_log_is_told_why() {
    const NAMES_NONE: &str = "names no commit of forty of 0-9 and a-f alone";
    let long = format!("{COMMIT}{}\n", " ".repeat(4096));
    for (laid, why) in [
        ("89abcdef\n", NAMES_NONE),
        ("89ABCDEF0123456789ABCDEF0123456789ABCDEF\n", NAMES_NONE),
        (
            "89abcdef0123456789abcdef0123456789abcdef main\n",
            NAMES_NONE,
        ),
        ("89abcdef0123456789abcdef0123456789abcdef\n\n", NAMES_NONE),
        (" 89abcdef0123456789abcdef0123456789abcdef\n", NAMES_NONE),
        ("", NAMES_NONE),
        (long.as_str(), "holds more than 4096 bytes"),
    ] {
        let home = tempfile::tempdir().expect("a folder");
        let build = pointed_at(home.path(), COMMIT, Some(laid));
        let file = profile(home.path()).join("share/agentic-harness/commit");
        assert!(
            build.join("share/agentic-harness/commit").exists(),
            "{laid:.50?} is laid in the build"
        );
        let (says, told) = measured(home.path());
        assert_eq!(says, Value::Null, "{laid:.50?} names no commit");
        assert_eq!(
            told,
            [format!(
                "{} {why}, so this machine says nothing of the commit its harness was built from",
                file.display()
            )],
            "{laid:.50?}"
        );
    }
}

// A fault of the build's file is told to the log once, however often
// the machine is measured within the hour: a node measures its
// machine each time one is asked of it. A way out of the build
// moved to another end is told once too, with where it first
// ended, since whoever writes that end would else choose how many
// lines the log is told.
#[test]
fn a_fault_of_the_builds_file_is_told_to_the_log_once_however_often_it_is_measured() {
    let home = tempfile::tempdir().expect("a folder");
    pointed_at(home.path(), "build", Some("89abcdef\n"));
    let sources = a_machine_whose_profile_is(&profile(home.path()));
    let told = std::thread::scope(|scope| {
        let measuring = scope.spawn(|| {
            for _ in 0..5 {
                let machine = serde_json::to_value(measure("tern", &sources));
                let machine = machine.expect("a machine's record");
                assert_eq!(
                    machine.get("starts_under"),
                    None,
                    "a short commit names none, so no such key is said"
                );
            }
            crate::lines::said()
        });
        measuring.join().expect("the measuring ended")
    });
    let file = profile(home.path()).join("share/agentic-harness/commit");
    let line = format!(
        "{} names no commit of forty of 0-9 and a-f alone, so this machine says nothing of \
         the commit its harness was built from",
        file.display()
    );
    let of_the_harness: Vec<_> = told
        .iter()
        .filter(|line| line.contains("harness"))
        .collect();
    assert_eq!(of_the_harness, [&line], "one line for five measures");

    let home = tempfile::tempdir().expect("a folder");
    let build = pointed_at(home.path(), "build", None);
    std::fs::remove_dir_all(build.join("share")).expect("the build's share taken away");
    for end in ["first", "second"] {
        laid(&home.path().join(end).join("agentic-harness"));
        std::fs::write(
            home.path()
                .join(end)
                .join(FILE.trim_start_matches("share/")),
            OTHER,
        )
        .expect("a file outside the build");
    }
    let sources = a_machine_whose_profile_is(&profile(home.path()));
    let told = std::thread::scope(|scope| {
        let measuring = scope.spawn(|| {
            for end in ["first", "second"] {
                linked(&home.path().join(end), &build.join("share"));
                let machine = serde_json::to_value(measure("tern", &sources));
                let machine = machine.expect("a machine's record");
                assert_eq!(machine.get("starts_under"), None, "a way out says nothing");
                std::fs::remove_file(build.join("share")).expect("the way taken away");
            }
            crate::lines::said()
        });
        measuring.join().expect("the measuring ended")
    });
    let first = home.path().join("first").canonicalize();
    let line = format!(
        "{} is reached by a link that leads out of its build, to {}, {SO}",
        profile(home.path()).join(FILE).display(),
        first
            .expect("where the first way ends")
            .join("agentic-harness/commit")
            .display()
    );
    let of_the_harness: Vec<_> = told
        .iter()
        .filter(|line| line.contains("harness"))
        .collect();
    assert_eq!(
        of_the_harness,
        [&line],
        "one line for a way out moved to another end: where it ends paces no line"
    );
}

// The log is told eight faults of a harness's file within the hour
// and no ninth, on a list that file has to itself: a fault of the
// system's own file, measured after them, is told all the same. So
// whoever writes where a build's links lead spends none of the
// lines the system's files are told by.
#[test]
fn a_ninth_fault_of_a_builds_file_is_untold_and_the_eight_spend_no_line_of_the_systems() {
    let home = tempfile::tempdir().expect("a folder");
    let build = pointed_at(home.path(), "build", Some("89abcdef\n"));
    let links: Vec<_> = (1..=9)
        .map(|nth| home.path().join(format!("link-{nth}")))
        .collect();
    let names = home.path().join("system.json");
    std::fs::write(&names, "{}").expect("a system's file that names no commit");
    let told = std::thread::scope(|scope| {
        let measuring = scope.spawn(|| {
            for link in &links {
                linked(&build, link);
                let _ = measure("tern", &a_machine_whose_profile_is(link));
            }
            let mut sources = a_machine_whose_profile_is(Path::new("/nowhere/node-harness"));
            sources.system.commit.clone_from(&names);
            let _ = measure("tern", &sources);
            crate::lines::said()
        });
        measuring.join().expect("the measuring ended")
    });
    let lines_of = |file: &Path| {
        let file = format!("{} ", file.display());
        told.iter().filter(|line| line.contains(&file)).count()
    };
    let faults: Vec<_> = links
        .iter()
        .map(|link| lines_of(&link.join(FILE)))
        .collect();
    assert_eq!(
        faults,
        [1, 1, 1, 1, 1, 1, 1, 1, 0],
        "eight links' faults are told and the ninth link's within the hour is not: {told:?}"
    );
    assert_eq!(
        lines_of(&names),
        1,
        "a fault of the system's file is told after the links' eight: {told:?}"
    );
}

// A record keeps what another node said a machine's sessions start
// under, and writes no such key where none was said. A word that
// names no commit whole is none said; a moment that counts no
// seconds is left out alone; and a word that can't be read at all
// costs a record read from text only itself.
#[test]
fn a_record_keeps_what_another_node_said_its_sessions_start_under() {
    let heard = serde_json::to_value(measure("tern", &Sources::nowhere())).expect("a record");
    assert_eq!(
        heard.get("starts_under"),
        None,
        "a machine that says nothing of it writes no such key"
    );
    let kept = |word: &Value| heard_from_text("starts_under", &word.to_string());
    let whole = json!({"commit": COMMIT, "since": 1_797_180_485_u64});
    assert_eq!(kept(&whole), whole, "a word said whole is kept");
    let alone = json!({"commit": COMMIT});
    assert_eq!(kept(&alone), alone, "a commit alone is kept alone");
    assert_eq!(
        kept(&json!({"commit": COMMIT, "since": 0})),
        alone,
        "a moment that counts no seconds is left out alone"
    );
    for word in [
        json!({"commit": "89abcdef"}),
        json!({"since": 1_797_180_485_u64}),
        json!(COMMIT),
        json!(7),
        Value::Null,
    ] {
        assert_eq!(kept(&word), Value::Null, "{word} is none said");
    }
    let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
    for word in ["1e999", deep.as_str()] {
        assert_eq!(
            heard_from_text("starts_under", word),
            Value::Null,
            "{word:.60} is none said"
        );
    }
}

// A reader that holds a record whole before it reads it hands the
// word as a value: it is kept there as through a plain read.
#[test]
fn what_its_sessions_start_under_is_kept_through_each_reader_that_holds_the_record_first() {
    let whole = json!({"commit": COMMIT, "since": 1_797_180_485_u64});
    for (reader, read) in held_first(&said_with("starts_under", &whole.to_string())) {
        let machine =
            read.unwrap_or_else(|why| panic!("{whole} under {reader} costs the record: {why}"));
        assert_eq!(
            serde_json::to_value(machine).expect("a record")["starts_under"],
            whole,
            "{whole} under {reader}"
        );
    }
}
