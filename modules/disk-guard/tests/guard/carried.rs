//! What a quest whose session a carry took to another machine still
//! holds on the machine it left, by the mark the carry left in its
//! scratch. On 15 December a laptop's guard took six entries a quest had
//! left beside its `tmp/`, three minutes after its session was carried
//! off, since a carried session leaves no process, record or roster.

use crate::discover::{dir, file};
use crate::parked::{going, left_lately};
use crate::survey::{DAY, config, offers, real, written_ago};
use disk_guard::carried::{Held, Here, holds, marks};
use disk_guard::config::Config;
use std::fs;
use std::path::{Path, PathBuf};

/// A home holding quests and their workspaces, a folder of sessions'
/// records that holds none, so no quest is worked by a session here, and
/// its node's record of the machine's name, which says `home`.
struct Home {
    _root: tempfile::TempDir,
    home: PathBuf,
}

impl Home {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let home = real(root.path());
        for folder in ["quests", "workspaces", "sessions"] {
            dir(&home.join(folder));
        }
        file(&home.join("machine"), "home\n");
        Home { _root: root, home }
    }

    /// The workspace of the quest `id`, at work, with what it left
    /// lately: a script in its `tmp/` and a lab beside it.
    fn quest(&self, id: &str) -> (PathBuf, [PathBuf; 2]) {
        going(&self.home.join("quests"), id);
        let workspace = dir(&self.home.join("workspaces").join(id));
        let left = left_lately(&workspace);
        (workspace, left)
    }

    fn source(&self) -> Config {
        let home = self.home.display();
        config(&format!(
            r#""workspaces": {{ "kind": "workspaces", "path": "{home}/workspaces",
                "quests": "{home}/quests", "sessions": "{home}/sessions",
                "machine": "{home}/machine" }}"#
        ))
    }
}

// A quest whose session a carry took to another machine keeps what it
// left beside its `tmp/`, for as long as the carry's mark stands in its
// scratch: either of the two files a carry leaves, named for the
// session or for the quest, in this machine's folder, by the name its
// node recorded or by its hostname, and however old. One in another
// machine's folder is a carry that left that machine, which the share
// brought here, and holds nothing. Its `tmp/` it gives up as a quest
// nobody works on does: held as a live quest's, the build roots in it never went, and each survey
// read its old entries whole, for as long as a mark stood. With no mark
// the quest gives up both, which is the other half of the order a
// carry keeps: its session marks before it ends, so a session gone
// with no mark is one that ended. What a carry leaves beside its marks
// is none, the word of a carry refused or failed among them, nor is an
// ending with no name before it, a mark's name on a link or a folder,
// a file straight under the folder of handovers, or a mark reached
// through a link where that folder or a machine's goes: held by those,
// any quest that once packed a handover, or whose session pointed a
// link at another's, kept its scratch for good.
#[test]
fn a_quest_a_carry_marked_keeps_what_it_left_and_one_with_no_mark_gives_it_up() {
    let home = Home::new();
    let (own, another) = folders();
    let marked = |id: &str, marks: &[&str]| {
        let (workspace, left) = home.quest(id);
        for mark in marks {
            file(&workspace.join("handover").join(mark), "s-1\nelsewhere\n");
        }
        (id.to_owned(), workspace, left)
    };
    let beside = [
        "home/s-5.started",
        "home/.s-5.carry-held",
        "home/.s-5.going.part",
        "home/s-5.carry-failed.json",
        "home/s-5.refused.json",
        "home/.going",
        "home/.done.json",
    ];
    let quests = [
        marked("QEST-20200101-GOINGA", &["home/s-1.going"]),
        marked("QEST-20200101-DONEAA", &["home/s-2.done.json"]),
        marked("QEST-20200101-BYQEST", &["home/QEST-20200101-BYQEST.going"]),
        marked(
            "QEST-20200101-OTHERM",
            &["home/s-3.started", &format!("{another}/s-3.going")],
        ),
        marked("QEST-20200101-OLDMRK", &["home/s-4.going"]),
        marked("QEST-20200101-NOMARK", &[]),
        marked("QEST-20200101-BESIDE", &beside),
        marked("QEST-20200101-ABOVEM", &["s-6.going"]),
        marked("QEST-20200101-LINKED", &["home/real"]),
        marked("QEST-20200101-FOLDER", &[]),
        marked("QEST-20200101-LNKMCH", &[]),
        marked("QEST-20200101-LNKHND", &[]),
        marked("QEST-20200101-HOSTNM", &[&format!("{own}/s-10.going")]),
    ];
    written_ago(&quests[4].1.join("handover/home/s-4.going"), 60.0 * DAY);
    let machine = quests[8].1.join("handover/home");
    std::os::unix::fs::symlink(machine.join("real"), machine.join("s-7.going")).unwrap();
    dir(&quests[9].1.join("handover/home/s-8.going"));
    let elsewhere = home.home.join("elsewhere");
    file(&elsewhere.join("home/s-9.going"), "s-9\nelsewhere\n");
    let by_link = |from: PathBuf, to: &Path| std::os::unix::fs::symlink(to, from).unwrap();
    by_link(
        dir(&quests[10].1.join("handover")).join("home"),
        &elsewhere.join("home"),
    );
    by_link(quests[11].1.join("handover"), &elsewhere);
    let found = offers(&home.source(), &[], &|_| false);
    let gave_up: Vec<_> = quests
        .iter()
        .map(|(id, _, left)| {
            let offered = |path: &PathBuf| found.iter().any(|offer| offer.candidate.path == *path);
            let gave: Vec<_> = ["its script", "its lab"]
                .into_iter()
                .zip(left)
                .filter_map(|(what, path)| offered(path).then_some(what))
                .collect();
            (&id[14..], gave.join(" and "))
        })
        .collect();
    let (held, gave) = ("its script".to_owned(), "its script and its lab".to_owned());
    assert_eq!(
        gave_up,
        [
            ("GOINGA", held.clone()),
            ("DONEAA", held.clone()),
            ("BYQEST", held.clone()),
            (
                "OTHERM",
                if own == another {
                    held.clone()
                } else {
                    gave.clone()
                }
            ),
            ("OLDMRK", held.clone()),
            ("NOMARK", gave.clone()),
            ("BESIDE", gave.clone()),
            ("ABOVEM", gave.clone()),
            ("LINKED", gave.clone()),
            ("FOLDER", gave.clone()),
            ("LNKMCH", gave.clone()),
            ("LNKHND", gave),
            ("HOSTNM", held)
        ],
        "of the script in tmp/ and the lab beside it, a quest a carry marked gave up \
         its lab or kept its script, by either of its two files, by the quest's name, \
         sixty days old or in the folder named for its hostname; or one with no \
         mark kept either: with none at all, with one in another machine's folder \
         alone, with only what a carry leaves beside its marks, \
         with a mark's name straight under the folder of handovers, on a link or on \
         a folder, or with a mark reached through a link at a machine's folder or at \
         the folder of handovers"
    );
}

/// The folder the node of the machine these cases run on marks a
/// carry in, named for its hostname up to its first dot, and one no
/// name of this machine's fits, beside the `home` its record says.
/// Where its hostname names no machine every folder reads as its own,
/// which a case can't hand a survey another hostname to avoid: both
/// are then one folder, held as any is.
fn folders() -> (String, String) {
    let system = rustix::system::uname();
    let name = system.nodename().to_string_lossy().to_ascii_lowercase();
    let own = name.split('.').next().unwrap_or_default();
    let plain = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-';
    if own.is_empty() || !own.bytes().all(plain) {
        return ("any".to_owned(), "any".to_owned());
    }
    let another = if own == "other" { "another" } else { "other" };
    (own.to_owned(), another.to_owned())
}

// A quest's handover is shared between the machines holding it, so a
// mark stands on each, and only the machine a carry left is the one
// whose quest is worked elsewhere: a mark holds in the folder named for
// this machine, by what its node recorded or by its hostname, each by
// its first label and in either case, as a Mac's hostname ends
// `.local`. With no record yet the hostname alone names it. Where the
// name can't be told every folder is this machine's, which keeps more
// and never less: no record is named, it's a folder, a link or longer
// than a name, it names no machine, or the hostname names none.
#[test]
fn a_mark_holds_in_this_machines_own_folder_and_in_any_where_its_name_cant_be_told() {
    let kept = tempfile::tempdir().unwrap();
    let home = real(kept.path());
    let folders = [
        "home", "HOME", "home.far", "host", "Host", "other", "ho", "homes",
    ];
    for folder in folders {
        let handover = home.join("quests").join(folder).join("handover");
        file(&handover.join(folder).join("s-1.going"), "s-1\nelsewhere\n");
    }
    let record = |name: &str, text: &str| {
        file(&home.join(name), text);
        home.join(name)
    };
    let named = record("named", " Home.lan \n");
    let link = home.join("link");
    std::os::unix::fs::symlink(&named, &link).unwrap();
    let long = "a".repeat(300);
    let (ours, all) = ("home HOME home.far host Host", folders.join(" "));
    let rows = [
        (
            "by its record and its hostname",
            Some(named.clone()),
            "host.local",
            ours,
        ),
        (
            "with no record yet",
            Some(home.join("none")),
            "host.local",
            "host Host",
        ),
        (
            "with its record under a file",
            Some(named.join("x")),
            "host",
            "host Host",
        ),
        ("with no record named", None, "host", &all),
        (
            "with an empty record",
            Some(record("empty", "")),
            "host",
            &all,
        ),
        (
            "with a record of two words",
            Some(record("words", "ho me\n")),
            "host",
            &all,
        ),
        (
            "with a record no name fits",
            Some(record("odd", "ho_me\n")),
            "host",
            &all,
        ),
        (
            "with a record past a name's length",
            Some(record("long", &long)),
            "host",
            &all,
        ),
        (
            "with a folder as its record",
            Some(dir(&home.join("folder"))),
            "host",
            &all,
        ),
        ("with a link as its record", Some(link), "host", &all),
        ("with no hostname", Some(named.clone()), "", &all),
        (
            "with a hostname no name fits",
            Some(named),
            "ho_st.local",
            &all,
        ),
    ];
    let held = rows.each_ref().map(|(what, record, system, _)| {
        let here = Here::named(record.as_deref(), system);
        let marked = |folder: &&&str| holds(&home.join("quests").join(folder), &here);
        let held: Vec<_> = folders.iter().filter(marked).copied().collect();
        (*what, held.join(" "))
    });
    assert_eq!(
        held.each_ref().map(|(what, held)| (*what, held.as_str())),
        rows.each_ref().map(|(what, _, _, held)| (*what, *held)),
        "of quests each marked in the folder its name says, a machine named home by \
         its record and host by its hostname held another's, or not its own by \
         either name's first label in either case; or one whose name couldn't be \
         told held less than all"
    );
}

// The record of the machine's name is read from where it's named, so
// one named relative would be read from wherever the guard was started.
#[test]
fn a_machines_record_named_relative_is_refused() {
    let error = Config::parse(
        r#"{ "version": 1, "scope": "user", "sources": { "ws": { "kind": "workspaces",
            "path": "/home/u/ws", "quests": "/home/u/quests",
            "machine": "mycelium/machine" } } }"#,
    )
    .unwrap_err();
    assert!(
        error.contains("mycelium/machine is not an absolute path"),
        "{error:?}"
    );
}

// What can't be read holds, as a marker of a parked session does: the
// folder of handovers or a machine's in it that won't list or can't be
// looked at, and a mark listed that can't be, since each may be a
// carry's; a machine's folder only where it is this machine's, since
// another's that won't list held its quest on every machine sharing
// it. A file by another name that can't be looked at holds nothing,
// and neither does a workspace with no folder of handovers, one whose
// handover is a file, or one whose machines' folders hold no mark.
#[test]
fn a_handover_that_cannot_be_read_holds_its_quest_and_one_with_no_mark_holds_none() {
    use std::os::unix::fs::PermissionsExt;
    let kept = tempfile::tempdir().unwrap();
    let home = real(kept.path());
    let workspace = |name: &str| dir(&home.join(name));
    let (absent, plain, empty) = (workspace("absent"), workspace("plain"), workspace("empty"));
    file(&plain.join("handover"), "x");
    file(&empty.join("handover/home/s-1.started"), "x");
    assert_eq!(
        [&absent, &plain, &empty, &home.join("gone")]
            .map(|workspace| holds(workspace, &Here::default())),
        [false; 4],
        "a workspace with no folder of handovers, with a file by that name, with a \
         machine's folder holding no mark, or not there at all, was held as carried"
    );
    // Root reads whatever the mode says, so this shows nothing as root.
    if unsafe { libc::geteuid() } == 0 {
        return;
    }
    let shut = |path: &Path, mode: u32| {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    };
    let folders = [
        (dir(&workspace("closed").join("handover")), 0o000),
        (dir(&workspace("machine").join("handover/home")), 0o000),
        (dir(&workspace("unseen").join("handover/home")), 0o444),
        (dir(&workspace("beside").join("handover/home")), 0o444),
        (workspace("shut"), 0o000),
        (dir(&workspace("anothers").join("handover/other")), 0o000),
    ];
    file(&home.join("record"), "home\n");
    let told = Here::named(Some(&home.join("record")), "host");
    file(&folders[2].0.join("s-1.going"), "x");
    file(&folders[3].0.join("s-1.started"), "x");
    for (folder, mode) in &folders {
        shut(folder, *mode);
    }
    let names = ["closed", "machine", "unseen", "beside", "shut", "anothers"];
    let held =
        [&Here::default(), &told].map(|here| names.map(|name| holds(&home.join(name), here)));
    for (folder, _) in &folders {
        shut(folder, 0o755);
    }
    assert_eq!(
        held,
        [
            [true, true, true, false, true, true],
            [true, true, true, false, true, false]
        ],
        "with any folder read as this machine's, then with its names told: a folder \
         of handovers that couldn't be listed, this machine's in it that couldn't, or \
         a mark listed that couldn't be looked at didn't hold its quest; or a file by \
         another name that couldn't be looked at did; or a folder of handovers that \
         couldn't be looked at, in a workspace shut to all, held none; or another \
         machine's folder that couldn't be listed held none where any is this \
         machine's, or held its quest where the names are told"
    );
}

// A pass can come hours after its survey, and a carry meanwhile: what a
// survey offered beside the `tmp/` of a quest nobody worked is asked of
// the carry's marks again just before it goes, and kept once one
// stands, while what it offered in that `tmp/` goes, as does what a
// quest with no mark offered, or one marked in another machine's folder
// alone. The folder is this machine's by the names the survey read or
// by those it goes by at the pass: a node records a name at each
// start, and a session then hands over in the folder that one names.
// A pass reads who uses what through a `/proc`, a stand-in here as in
// every test of one, so this runs on Linux alone.
#[cfg(target_os = "linux")]
#[test]
fn what_a_carry_marked_since_its_survey_is_kept_at_the_pass() {
    use disk_guard::pass::Outcome;
    let home = Home::new();
    let (carried, [script, lab]) = home.quest("QEST-20200101-SINCEA");
    let (_, [_, left]) = home.quest("QEST-20200101-NOCARY");
    let (arrived, [_, here]) = home.quest("QEST-20200101-ARRIVD");
    let (renamed, [_, later]) = home.quest("QEST-20200101-RENAMD");
    let (_, another) = folders();
    let offers = offers(&home.source(), &[], &|_| false);
    file(&carried.join("handover/home/s-1.going"), "s-1\nelsewhere\n");
    file(
        &arrived.join("handover").join(&another).join("s-2.going"),
        "s-2\nhome\n",
    );
    file(&home.home.join("machine"), "since\n");
    file(
        &renamed.join("handover/since/s-3.going"),
        "s-3\nelsewhere\n",
    );
    let asked: [&Path; 5] = [&lab, &script, &left, &here, &later];
    let outcomes = crate::host::outcomes(&offers, asked);
    let why = "a carry took a session of its quest elsewhere, or its handover can't be read";
    // Where this machine's hostname names none, every folder is its own.
    let anothers = if another == "any" {
        Outcome::Kept(why.to_owned())
    } else {
        Outcome::Reclaimed
    };
    assert_eq!(
        (outcomes, asked.map(Path::exists)),
        (
            [
                Outcome::Kept(why.to_owned()),
                Outcome::Reclaimed,
                Outcome::Reclaimed,
                anothers.clone(),
                Outcome::Kept(why.to_owned()),
            ],
            [true, false, false, anothers != Outcome::Reclaimed, true]
        ),
        "a lab offered before a carry marked its quest went at the pass, or wasn't \
         said kept for the carry, in the folder the survey's record named; or the \
         script in that quest's tmp/ stayed; or a lab of a quest no carry marked \
         did, or one of a quest marked since in another machine's folder alone; or \
         one marked in the folder a name recorded since the survey names went"
    );
}

// What two sources' marks hold is counted together: the quests and
// their bytes summed, the oldest mark of all, each mark written more
// than fourteen days before the survey, and whether any source's
// machine couldn't be named. A mark fourteen days old to the second is
// not yet named.
#[test]
fn what_the_marks_of_two_sources_hold_is_counted_together() {
    let kept = tempfile::tempdir().unwrap();
    let home = real(kept.path());
    file(&home.join("record"), "home\n");
    let (named, any) = (
        Here::named(Some(&home.join("record")), "host"),
        Here::default(),
    );
    let marked = |quest: &str, mark: &str| {
        let mark = home.join(quest).join("handover/home").join(mark);
        file(&mark, "");
        let written = fs::metadata(&mark).unwrap().modified().unwrap();
        let at = written.duration_since(std::time::UNIX_EPOCH).unwrap();
        (mark, at.as_secs_f64())
    };
    let (young, at) = marked("young", "s-1.going");
    let (old, _) = marked("old", "s-2.done.json");
    written_ago(&old, 30.0 * DAY);
    let aged = fs::metadata(&old).unwrap().modified().unwrap();
    let aged = aged
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs_f64();
    let mut held = Held::default();
    held.count(
        marks(&home.join("young"), &named),
        &named,
        (10, at + 14.0 * DAY),
    );
    let mut other = Held::default();
    other.count(marks(&home.join("old"), &any), &any, (5, at));
    held.add(other);
    let whole = Held {
        quests: 2,
        bytes: 15,
        oldest: Some(aged),
        old: vec![old],
        untold: Vec::new(),
        any_folder: true,
    };
    assert_eq!(
        (held, young.exists()),
        (whole, true),
        "two quests' marks, one written as the survey began fourteen days on and one \
         thirty days before its own, counted together"
    );
}

/// The lines a guard of `home`, watching no source but its workspaces,
/// by the name its node recorded, journals of the survey its first
/// step makes: the survey's own, and those of what a carry's marks hold.
#[cfg(target_os = "linux")]
fn journalled(home: &crate::daemon::Home) -> [Vec<serde_json::Value>; 2] {
    let mut config = home.config("0%", "0%");
    let source = format!(
        r#"{{ "kind": "workspaces", "path": "{0}/workspaces", "quests": "{0}/quests",
              "sessions": "{0}/sessions", "machine": "{0}/machine" }}"#,
        home.root.display()
    );
    config.sources.clear();
    config.sources.insert(
        "workspaces".to_owned(),
        serde_json::from_str(&source).unwrap(),
    );
    let mut guard = home.guard(config);
    guard
        .step(&crate::daemon::tick(), &crate::daemon::CALM)
        .unwrap();
    ["survey", "carried"].map(|event| {
        let lines = home.journal().into_iter();
        lines.filter(|line| line["event"] == event).collect()
    })
}

/// A home whose node recorded `machine` as its name, with a quest at
/// work for each of `marks`, nobody working it here: what it left
/// lately, and in its folder of handovers the file named, written so
/// many days ago. With it, each file.
#[cfg(target_os = "linux")]
fn carried_from(machine: &str, marks: &[(&str, &str, f64)]) -> (crate::daemon::Home, Vec<PathBuf>) {
    let home = crate::daemon::Home::new();
    for folder in ["quests", "workspaces", "sessions"] {
        dir(&home.root.join(folder));
    }
    file(&home.root.join("machine"), machine);
    let lay = |(id, mark, days): &(&str, &str, f64)| {
        going(&home.root.join("quests"), id);
        let workspace = dir(&home.root.join("workspaces").join(id));
        left_lately(&workspace);
        let mark = workspace.join("handover").join(mark);
        file(&mark, "");
        written_ago(&mark, days * DAY);
        mark
    };
    let laid = marks.iter().map(lay).collect();
    (home, laid)
}

// The scratch a carry's mark holds is counted, where it was space with
// no name: a survey journals, in a line of its own, how many quests
// its marks hold, what those hold beside their `tmp/` and how long
// before it the oldest mark was written; and the survey's own line
// counts the marks over fourteen days old and names the first three,
// each holding as any does, and is written whatever the survey walked.
// A quest marked in another machine's folder alone, or by no mark,
// isn't counted, and where none is no such line is written.
#[cfg(target_os = "linux")]
#[test]
fn a_survey_journals_what_a_carrys_marks_hold_and_names_a_mark_over_fourteen_days_old() {
    let unheld = [
        ("QEST-20200101-AWAYAA", "away/s-3.going", 20.0),
        ("QEST-20200101-NOMARK", "home/s-4.started", 20.0),
    ];
    let lately = ("QEST-20200101-HELDAA", "home/s-1.going", 3.0);
    let old =
        ["s-5.going", "s-2.done.json", "s-7.going", "s-6.going"].map(|mark| format!("home/{mark}"));
    let mut laid = vec![lately, unheld[0], unheld[1]];
    for (mark, days) in old.iter().zip([15.0, 16.0, 18.0, 17.0]) {
        laid.push(("QEST-20200101-OLDMRK", mark.as_str(), days));
    }
    let (home, marks) = carried_from("home\n", &laid);
    let [surveys, carried] = journalled(&home);
    let [_, one] = journalled(&carried_from("home\n", &[lately]).0);
    let [_, none] = journalled(&carried_from("home\n", &unheld).0);
    let each = one[0]["bytes"].as_u64().unwrap();
    assert_eq!(
        (
            carried.len(),
            &carried[0]["quests"],
            carried[0]["bytes"].as_u64(),
            each > 0,
            none.len()
        ),
        (1, &serde_json::json!(2), Some(2 * each), true, 0),
        "one line of what two quests' marks hold, twice what one quest's hold beside \
         its tmp/, which is more than nothing, and no line where no mark holds: \
         {carried:?}, of one {one:?}, of none {none:?}"
    );
    let ages = [&carried, &one].map(|lines| lines[0]["oldest_seconds"].as_f64().unwrap());
    assert!(
        (18.0 * DAY..18.0 * DAY + 3600.0).contains(&ages[0])
            && (3.0 * DAY..3.0 * DAY + 3600.0).contains(&ages[1]),
        "the oldest mark held was written eighteen days before one survey and three \
         before the other, said as {ages:?} seconds"
    );
    let first = [&marks[4], &marks[3], &marks[6]].map(|mark| mark.display().to_string());
    assert_eq!(
        (
            &surveys[0]["carried_old"],
            &surveys[0]["carried_old_first"],
            &surveys[0]["carried_untold"],
            &carried[0]["any_folder"],
        ),
        (
            &serde_json::json!(4),
            &serde_json::json!(first),
            &serde_json::Value::Null,
            &serde_json::Value::Null,
        ),
        "the survey's line counts the four marks over fourteen days old, names the \
         first three by their paths and nothing unread, and the line of what marks \
         hold says no machine's folder held: {surveys:?} {carried:?}"
    );
}

// What can't be read holds as a mark does, and is said: the survey's
// line counts and names it. Where the machine's names can't be told a
// mark in any machine's folder holds, and the line of what marks hold
// says so, since a mark that another machine's carry left is then
// among them.
#[cfg(target_os = "linux")]
#[test]
fn a_survey_names_a_handover_it_couldnt_read_and_says_when_any_machines_folder_held() {
    use std::os::unix::fs::PermissionsExt;
    // Root reads whatever the mode says, so this shows nothing as root.
    if unsafe { libc::geteuid() } == 0 {
        return;
    }
    for (machine, any) in [("home\n", false), ("no name\n", true)] {
        let laid = [
            ("QEST-20200101-SHUTAA", "home/s-1.started", 1.0),
            ("QEST-20200101-AWAYAA", "away/s-2.going", 1.0),
        ];
        let (home, marks) = carried_from(machine, &laid);
        let shut = marks[0].parent().and_then(Path::parent).unwrap().to_owned();
        let mode = |mode: u32| fs::set_permissions(&shut, fs::Permissions::from_mode(mode));
        mode(0o000).unwrap();
        let [surveys, carried] = journalled(&home);
        mode(0o755).unwrap();
        assert_eq!(
            (
                &surveys[0]["carried_untold"],
                &surveys[0]["carried_untold_first"],
                &carried[0]["quests"],
                carried[0]["any_folder"].as_bool(),
            ),
            (
                &serde_json::json!(1),
                &serde_json::json!([shut.display().to_string()]),
                &serde_json::json!(1 + u8::from(any)),
                any.then_some(true),
            ),
            "with the machine recorded as {machine:?}, a folder of handovers shut to \
             all is counted and named, and a mark in another machine's folder holds \
             only where this one's names can't be told: {surveys:?} {carried:?}"
        );
    }
}
