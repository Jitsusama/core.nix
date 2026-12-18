//! What a quest whose session a carry took to another machine still
//! holds on the machine it left, by the mark the carry left in its
//! scratch. On 15 December a laptop's guard took six entries a quest had
//! left beside its `tmp/`, three minutes after its session was carried
//! off, since a carried session leaves no process, record or roster.

use crate::discover::{dir, file};
use crate::parked::{going, left_lately};
use crate::survey::{DAY, config, offers, real, written_ago};
use disk_guard::carried::{Held, Here, holds, leaves_trees_from, marks};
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

    /// The workspace of the quest `id`, concluded, with what one at
    /// work left lately.
    fn over(&self, id: &str) -> (PathBuf, [PathBuf; 2]) {
        let readme = self.home.join("quests").join(id).join("README.md");
        let says = format!("---\nid: {id}\nstatus: concluded\nupdated: 2020-01-01\n---\n# Over\n");
        file(&readme, &says);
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
    let why = "a carry took a session of its hypha elsewhere, or its handover can't be read";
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

// A quest that's over gives up its whole workspace, its folder of
// handovers with it, unless a carry from this machine left trees here
// that still stand, as the done file its session wrote in this
// machine's folder names them. The node reads that file later to
// take those trees away, so with the workspace taken whole first they
// stood for good, a carry's to nothing. Held, the quest keeps what one
// at work that's marked keeps, all it left beside its `tmp/`, until
// the trees go: nothing takes a mark away, so held by the mark
// alone every quest once carried kept its workspace for good. So a
// `.going` alone holds none, nor a done file naming no tree, one whose
// trees are gone, or one whose tree is inside the workspace, which
// goes with it; and one in another machine's folder is a carry that
// left that machine. A done file that won't read as one holds.
#[test]
fn a_quest_that_is_over_keeps_its_workspace_while_trees_its_carry_left_stand() {
    let home = Home::new();
    let (_, another) = folders();
    let tree = dir(&home.home.join("trees/stands")).display().to_string();
    let gone = home.home.join("trees/gone").display().to_string();
    let names = |path: &str| format!(r#"{{"session":"s-1","trees":[{{"path":"{path}"}}]}}"#);
    let over = |id: &str, mark: &str, says: &str| {
        let (workspace, left) = home.over(id);
        let inside = dir(&workspace.join("src")).display().to_string();
        let says = says.replace("INSIDE", &inside);
        if !mark.is_empty() {
            file(&workspace.join("handover").join(mark), &says);
        }
        (id.to_owned(), workspace, left)
    };
    let quests = [
        over("QEST-20200101-OVTREE", "home/s-1.done.json", &names(&tree)),
        over("QEST-20200101-OVGONE", "home/s-1.done.json", &names(&gone)),
        over("QEST-20200101-OVNONE", "home/s-1.done.json", "{}"),
        over("QEST-20200101-OVGOIN", "home/s-1.going", &names(&tree)),
        over(
            "QEST-20200101-OVINSD",
            "home/s-1.done.json",
            &names("INSIDE"),
        ),
        over("QEST-20200101-OVODDS", "home/s-1.done.json", "s-1\n"),
        over(
            "QEST-20200101-OVOTHR",
            &format!("{another}/s-1.done.json"),
            &names(&tree),
        ),
        over("QEST-20200101-OVBARE", "", ""),
    ];
    let found = offers(&home.source(), &[], &|_| false);
    let gave_up: Vec<_> = quests
        .iter()
        .map(|(id, workspace, [script, lab])| {
            let offered = |path: &PathBuf| found.iter().any(|offer| offer.candidate.path == *path);
            let parts = [
                ("all of it", workspace),
                ("its script", script),
                ("its lab", lab),
            ];
            let gave: Vec<_> = parts
                .into_iter()
                .filter_map(|(what, path)| offered(path).then_some(what))
                .collect();
            (&id[14..], gave.join(" and "))
        })
        .collect();
    let (held, whole) = ("its script".to_owned(), "all of it".to_owned());
    // Where this machine's hostname names none, every folder is its own.
    let anothers = if another == "any" { &held } else { &whole };
    assert_eq!(
        gave_up,
        [
            ("OVTREE", held.clone()),
            ("OVGONE", whole.clone()),
            ("OVNONE", whole.clone()),
            ("OVGOIN", whole.clone()),
            ("OVINSD", whole.clone()),
            ("OVODDS", held.clone()),
            ("OVOTHR", anothers.clone()),
            ("OVBARE", whole.clone()),
        ],
        "a quest that's over gave up its whole workspace, or its lab beside tmp/, \
         while a tree its carry's done file names stood, or kept the script in its \
         tmp/, or did with a done file that reads as none; or one kept any of its \
         workspace whose done file names a tree that's gone, no tree, or one inside \
         the workspace, with a .going alone, with a done file in another machine's \
         folder alone, or with no mark"
    );
}

// A done file names each tree its carry left by its path as the machine
// it left wrote it: under `~` within the home, and whole outside it. A
// tree is one while it stands as a folder, by a link to one never; one
// tree standing among several holds. What won't read as a done file
// holds, which keeps more and never less: a path under `~` where no
// home is known, a relative one, a `path` that's no text, `trees` that's
// no list, a file that's no JSON object, and one past a mebibyte.
#[test]
fn a_done_file_names_the_trees_its_carry_left_and_holds_where_it_wont_read() {
    let kept = tempfile::tempdir().unwrap();
    let home = real(kept.path());
    let stands = dir(&home.join("src/stands")).display().to_string();
    std::os::unix::fs::symlink(&stands, home.join("src/linked")).unwrap();
    let linked = home.join("src/linked").display().to_string();
    let one = |path: &str| format!(r#"{{"trees":[{{"path":"{path}"}}]}}"#);
    let long = format!(r#"{{"pad":"{}","trees":[]}}"#, "a".repeat(1 << 20));
    let two = format!(r#"{{"trees":[{{"path":"~/src/gone"}},{{"path":"{stands}"}}]}}"#);
    let rows = [
        (
            "a tree under ~ that stands",
            one("~/src/stands"),
            true,
            true,
        ),
        ("a tree under ~ that's gone", one("~/src/gone"), true, false),
        (
            "a tree under ~ with no home known",
            one("~/src/gone"),
            false,
            true,
        ),
        ("a tree by its whole path", one(&stands), false, true),
        ("a link to a tree", one(&linked), false, false),
        ("one standing after one gone", two, true, true),
        ("a relative path", one("src/stands"), true, true),
        (
            "a path that's no text",
            r#"{"trees":[{"path":7}]}"#.to_owned(),
            true,
            true,
        ),
        (
            "trees that's no list",
            r#"{"trees":"none"}"#.to_owned(),
            true,
            true,
        ),
        (
            "trees said as nothing",
            r#"{"trees":null}"#.to_owned(),
            true,
            false,
        ),
        ("a list at the top", "[]".to_owned(), true, true),
        ("a file past a mebibyte", long, true, true),
    ];
    let here = Here::named(None, "host");
    let held: Vec<_> = rows
        .iter()
        .enumerate()
        .map(|(row, (what, says, homed, _))| {
            let workspace = dir(&home.join("workspaces").join(row.to_string()));
            file(&workspace.join("handover/host/s-1.done.json"), says);
            let home = homed.then_some(home.as_path());
            (*what, leaves_trees_from(&workspace, &here, home))
        })
        .collect();
    let wanted: Vec<_> = rows
        .iter()
        .map(|(what, _, _, holds)| (*what, *holds))
        .collect();
    assert_eq!(
        held, wanted,
        "whether a done file held its quest's workspace, for each it could say"
    );
}

// A pass can come hours after its survey, and a carry's done file
// meanwhile, as the share brings one in: the workspace of a quest that's
// over is asked again just before it goes of the trees a carry left,
// and one whose done file names a tree that stands stays, said kept for
// the carry, while one with none goes whole. A pass reads who uses what
// through a `/proc`, a stand-in here as in every test of one, so this
// runs on Linux alone.
#[cfg(target_os = "linux")]
#[test]
fn a_workspace_of_a_quest_over_whose_carry_left_trees_since_its_survey_is_kept_at_the_pass() {
    use disk_guard::pass::Outcome;
    let home = Home::new();
    let (marked, _) = home.over("QEST-20200101-OVSINC");
    let (ended, _) = home.over("QEST-20200101-OVENDD");
    let offers = offers(&home.source(), &[], &|_| false);
    let tree = dir(&home.home.join("trees/stands"));
    let says = format!(r#"{{"trees":[{{"path":"{}"}}]}}"#, tree.display());
    file(&marked.join("handover/home/s-1.done.json"), &says);
    let asked: [&Path; 2] = [&marked, &ended];
    let outcomes = crate::host::outcomes(&offers, asked);
    let why = "a carry took a session of its hypha elsewhere, or its handover can't be read";
    assert_eq!(
        (outcomes, asked.map(Path::exists)),
        (
            [Outcome::Kept(why.to_owned()), Outcome::Reclaimed],
            [true, false]
        ),
        "the workspace of a quest that's over, offered before a carry's done file \
         named a tree that stands, went at the pass or wasn't said kept for the \
         carry; or one with no done file stayed"
    );
}

// What two sources' marks hold is counted together: the quests, their
// bytes and the entries of no known size summed, the oldest mark of
// all, each mark written more than fourteen days before the survey,
// and whether any source's machine couldn't be named. A mark fourteen
// days old to the second is not yet named, and of one quest's marks
// the oldest is kept wherever it comes among them.
#[test]
fn what_the_marks_of_two_sources_hold_is_counted_together() {
    let kept = tempfile::tempdir().unwrap();
    let home = real(kept.path());
    file(&home.join("record"), "home\n");
    let (named, any) = (
        Here::named(Some(&home.join("record")), "host"),
        Here::default(),
    );
    let at = crate::whole(crate::survey::now());
    let marked = |quest: &str, mark: &str, days: f64| {
        let mark = home.join(quest).join("handover/home").join(mark);
        file(&mark, "");
        dated(&mark, at - days * DAY);
        mark
    };
    marked("young", "s-1.going", 2.0);
    marked("young", "s-2.going", 14.0);
    let old = marked("old", "s-2.done.json", 30.0);
    marked("old", "s-3.going", 1.0);
    let mut held = Held::default();
    held.count(marks(&home.join("young"), &named), &named, (10, 1), at);
    let alone = held.clone();
    let mut other = Held::default();
    other.count(marks(&home.join("old"), &any), &any, (5, 2), at);
    held.add(other);
    let whole = Held {
        quests: 2,
        bytes: 15,
        unknown: 3,
        oldest: Some(at - 30.0 * DAY),
        old: vec![old],
        untold: Vec::new(),
        any_folder: true,
    };
    assert_eq!(
        (held, alone.oldest, alone.old.len(), alone.any_folder),
        (whole, Some(at - 14.0 * DAY), 0, false),
        "two quests' marks counted together, and the first alone: one quest's written \
         fourteen days and two days before the survey, the other's thirty days and a day"
    );
}

/// Sets when the file at `path` was last written to the wall time `at`,
/// a whole second, so a mark's age is what its case gives it.
pub(crate) fn dated(path: &Path, at: f64) {
    use rustix::fs::{AtFlags, CWD, Timespec, Timestamps, utimensat};
    let at = Timespec {
        tv_sec: crate::whole_seconds(at),
        tv_nsec: 0,
    };
    let times = Timestamps {
        last_access: at,
        last_modification: at,
    };
    utimensat(CWD, path, &times, AtFlags::SYMLINK_NOFOLLOW).unwrap();
}
