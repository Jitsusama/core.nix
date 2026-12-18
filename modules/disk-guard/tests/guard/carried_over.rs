//! What a quest that's over still holds on the machine a carry took a
//! session of it from: its whole workspace, while a tree the carry left
//! here stands, as the done file its session wrote names it. The guard
//! took such a workspace whole, the done file with it, and the trees
//! that file was the one record of then stood for good.

use crate::carried::{Home, folders};
use crate::discover::{dir, file};
use crate::survey::{DAY, offers, real, written_ago};
use disk_guard::carried::{Here, leaves_trees_from};
use std::path::{Path, PathBuf};

// A quest that's over gives up its whole workspace, its folder of
// handovers with it, unless a carry from this machine left trees here
// that still stand, as the done file its session wrote in this
// machine's folder names them. The node reads that file later to
// take those trees away, so with the workspace taken whole first they
// stood for good, a carry's to nothing. Held, the quest keeps what one
// at work that's marked keeps, all it left beside its `tmp/`, until
// the trees go or the file is fourteen days old, past when the node
// looks: nothing takes a mark away, so held by the mark alone every
// quest once carried kept its workspace for good. So a `.going` alone
// holds none, nor a done file naming no tree, one whose trees are
// gone, or one whose tree is inside the workspace, which goes with it;
// and one in another machine's folder is a carry that left that
// machine. A done file that won't read as one holds.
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
        if !mark.is_empty() {
            let says = says.replace("INSIDE", &inside);
            file(&workspace.join("handover").join(mark), &says);
        }
        (id.to_owned(), workspace, left)
    };
    let (done, anothers) = ("home/s-1.done.json", format!("{another}/s-1.done.json"));
    let quests = [
        over("QEST-20200101-OVTREE", done, &names(&tree)),
        over("QEST-20200101-OVGONE", done, &names(&gone)),
        over("QEST-20200101-OVNONE", done, r#"{"trees":[]}"#),
        over("QEST-20200101-OVGOIN", "home/s-1.going", &names(&tree)),
        over("QEST-20200101-OVINSD", done, &names("INSIDE")),
        over("QEST-20200101-OVODDS", done, "s-1\n"),
        over("QEST-20200101-OVAGED", done, &names(&tree)),
        over("QEST-20200101-OVOTHR", &anothers, &names(&tree)),
        over("QEST-20200101-OVBARE", "", ""),
    ];
    written_ago(&quests[6].1.join("handover").join(done), 15.0 * DAY);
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
            ("OVAGED", whole.clone()),
            ("OVOTHR", anothers.clone()),
            ("OVBARE", whole.clone()),
        ],
        "a quest that's over gave up its whole workspace, or its lab beside tmp/, \
         while a tree its carry's done file names stood, or kept the script in its \
         tmp/, or did with a done file that reads as none; or one kept any of its \
         workspace whose done file names a tree that's gone, no tree, or one inside \
         the workspace, with a .going alone, with a done file fifteen days old, \
         with one in another machine's folder alone, or with no mark"
    );
}

// What a done file says, as one row of a test: what the row is, the
// file's words, the home known (`known`, `gone` for one that's no
// folder, `none`), the file's age in days, and whether it holds.
type Said = (&'static str, String, &'static str, f64, bool);

// A done file naming one tree, and one naming two.
fn one(path: &str) -> String {
    format!(r#"{{"trees":[{{"path":"{path}"}}]}}"#)
}

fn two(first: &str, other: &str) -> String {
    format!(r#"{{"trees":[{{"path":"{first}"}},{{"path":"{other}"}}]}}"#)
}

// A home with a tree that stands in it, a link to that tree and a file
// where another was: the home, and the three by their whole paths.
fn stood(kept: &Path) -> (PathBuf, [String; 3]) {
    let home = real(kept);
    let stands = dir(&home.join("src/stands")).display().to_string();
    let linked = home.join("src/linked").display().to_string();
    std::os::unix::fs::symlink(&stands, &linked).unwrap();
    let plain = home.join("src/plain").display().to_string();
    file(Path::new(&plain), "x");
    (home, [stands, linked, plain])
}

// Each row's done file is written into a workspace of its own under
// the home, `INSIDE` in its words standing for that workspace's own
// tree and `LINKIN` for a link to that tree from outside, and the
// workspace is asked whether a carry left trees: the rows say which
// hold.
fn holds_as_said(home: &Path, rows: &[Said]) {
    let here = Here::named(None, "host");
    let (nowhere, links) = (home.join("none-such"), dir(&home.join("links")));
    let at = crate::survey::now();
    let held: Vec<_> = rows
        .iter()
        .enumerate()
        .map(|(row, (what, says, homed, days, _))| {
            let workspace = dir(&home.join("workspaces").join(row.to_string()));
            let own = dir(&workspace.join("src")).display().to_string();
            let link = links.join(row.to_string()).display().to_string();
            std::os::unix::fs::symlink(&own, &link).unwrap();
            let says = says.replace("INSIDE", &own).replace("LINKIN", &link);
            file(&workspace.join("handover/host/s-1.done.json"), &says);
            let known = match *homed {
                "known" => Some(home),
                "gone" => Some(nowhere.as_path()),
                _ => None,
            };
            let left = leaves_trees_from(&workspace, &here, (known, at + days * DAY));
            (*what, left)
        })
        .collect();
    let wanted: Vec<_> = rows
        .iter()
        .map(|(what, _, _, _, holds)| (*what, *holds))
        .collect();
    assert_eq!(
        held, wanted,
        "whether a done file held its quest's workspace, for each it could say"
    );
}

// A done file names each tree its carry left by its path as the machine
// it left wrote it: under `~` within the home, `~` alone for the home,
// and whole outside it. A tree is one while it stands as a folder,
// through any link, and one tree standing among several holds,
// wherever it comes. A path under `~` where no home is known, or the
// home named isn't a folder, and a tree that can't be looked at hold,
// which keeps more and never less.
#[test]
fn a_done_file_names_each_tree_its_carry_left_by_its_path() {
    let kept = tempfile::tempdir().unwrap();
    let (home, [stands, linked, plain]) = stood(kept.path());
    let unseen = format!("/{}", "a".repeat(300));
    let rows = [
        (
            "a tree under ~ that stands",
            one("~/src/stands"),
            "known",
            0.0,
            true,
        ),
        (
            "a tree under ~ that's gone",
            one("~/src/gone"),
            "known",
            0.0,
            false,
        ),
        (
            "a tree under ~, no home known",
            one("~/src/gone"),
            "none",
            0.0,
            true,
        ),
        (
            "a tree under ~, the home no folder",
            one("~/src/gone"),
            "gone",
            0.0,
            true,
        ),
        ("a tree at the home itself", one("~"), "known", 0.0, true),
        ("a tree by its whole path", one(&stands), "none", 0.0, true),
        ("a link to a tree", one(&linked), "none", 0.0, true),
        ("a file where a tree was", one(&plain), "none", 0.0, false),
        (
            "a tree that can't be looked at",
            one(&unseen),
            "none",
            0.0,
            true,
        ),
        (
            "one standing after one gone",
            two("~/src/gone", &stands),
            "known",
            0.0,
            true,
        ),
        (
            "one gone after one standing",
            two(&stands, "~/src/gone"),
            "known",
            0.0,
            true,
        ),
    ];
    holds_as_said(&home, &rows);
}

// The workspace's own tree is none, since it goes with the workspace,
// and it's the workspace's own by where it truly is: named through a
// link from outside it's still inside, and one named by a path through
// the workspace that climbs out is outside. A done file holds for
// fourteen days and no longer, whatever it says, one that won't read
// too.
#[test]
fn a_done_file_holds_nothing_for_the_workspaces_own_tree_or_past_fourteen_days() {
    let kept = tempfile::tempdir().unwrap();
    let (home, [stands, ..]) = stood(kept.path());
    let rows = [
        ("its own tree alone", one("INSIDE"), "none", 0.0, false),
        (
            "one standing after its own tree",
            two("INSIDE", &stands),
            "none",
            0.0,
            true,
        ),
        (
            "its own tree by a link from outside",
            one("LINKIN"),
            "none",
            0.0,
            false,
        ),
        (
            "a tree outside by a path through its own",
            one("INSIDE/../../../src/stands"),
            "none",
            0.0,
            true,
        ),
        (
            "a done file thirteen days old",
            one(&stands),
            "none",
            13.0,
            true,
        ),
        (
            "a done file fifteen days old",
            one(&stands),
            "none",
            15.0,
            false,
        ),
        (
            "one that won't read, fifteen days old",
            "s-1".to_owned(),
            "none",
            15.0,
            false,
        ),
    ];
    holds_as_said(&home, &rows);
}

// What won't read as a done file holds, which keeps more and never
// less: a relative path, though a tree stands at it under the home, a
// `path` that's no text, `trees` unsaid, said as nothing or no list, a
// file that's no JSON object, and one past a mebibyte. A list of no
// trees alone says a carry left none.
#[test]
fn a_done_file_that_wont_read_as_one_holds_its_workspace() {
    let kept = tempfile::tempdir().unwrap();
    let (home, _) = stood(kept.path());
    let long = format!(r#"{{"pad":"{}","trees":[]}}"#, "a".repeat(1 << 20));
    let rows = [
        ("a relative path", one("src/stands"), "known", 0.0, true),
        (
            "a path that's no text",
            r#"{"trees":[{"path":7}]}"#.to_owned(),
            "known",
            0.0,
            true,
        ),
        (
            "trees that's no list",
            r#"{"trees":"none"}"#.to_owned(),
            "known",
            0.0,
            true,
        ),
        (
            "trees said as nothing",
            r#"{"trees":null}"#.to_owned(),
            "known",
            0.0,
            true,
        ),
        ("no trees said", "{}".to_owned(), "known", 0.0, true),
        (
            "no trees to name",
            r#"{"trees":[]}"#.to_owned(),
            "known",
            0.0,
            false,
        ),
        ("a list at the top", "[]".to_owned(), "known", 0.0, true),
        ("a file past a mebibyte", long, "known", 0.0, true),
    ];
    holds_as_said(&home, &rows);
}

// A pass can come hours after its survey, and a carry's done file
// meanwhile, as the share brings one in: the workspace of a quest that's
// over is asked again just before it goes of the trees a carry left,
// and one whose done file names a tree that stands stays, said kept for
// that tree, while one with none goes whole, as does one whose done
// file lies in another machine's folder alone. The folder is this
// machine's by the names the survey read or by those it goes by at the
// pass, as for a quest at work. A pass reads who uses what through a
// `/proc`, a stand-in here as in every test of one, so this runs on
// Linux alone.
#[cfg(target_os = "linux")]
#[test]
fn a_workspace_of_a_quest_over_whose_carry_left_trees_since_its_survey_is_kept_at_the_pass() {
    use disk_guard::pass::Outcome;
    let home = Home::new();
    let over = |id: &str| home.over(id).0;
    let (marked, ended) = (over("QEST-20200101-OVSINC"), over("QEST-20200101-OVENDD"));
    let (arrived, renamed) = (over("QEST-20200101-OVARRV"), over("QEST-20200101-OVRENM"));
    let (_, another) = folders();
    let offers = offers(&home.source(), &[], &|_| false);
    let tree = dir(&home.home.join("trees/stands"));
    let says = format!(r#"{{"trees":[{{"path":"{}"}}]}}"#, tree.display());
    let done = |workspace: &Path, machine: &str| {
        let folder = workspace.join("handover").join(machine);
        file(&folder.join("s-1.done.json"), &says);
    };
    done(&marked, "home");
    done(&arrived, &another);
    file(&home.home.join("machine"), "since\n");
    done(&renamed, "since");
    let asked: [&Path; 4] = [&marked, &ended, &arrived, &renamed];
    let outcomes = crate::host::outcomes(&offers, asked);
    let why = "a tree its carry's done file names still stands, or its handover can't be read";
    let kept = Outcome::Kept(why.to_owned());
    // Where this machine's hostname names none, every folder is its own.
    let anothers = if another == "any" {
        kept.clone()
    } else {
        Outcome::Reclaimed
    };
    assert_eq!(
        (outcomes, asked.map(Path::exists)),
        (
            [
                kept.clone(),
                Outcome::Reclaimed,
                anothers.clone(),
                kept.clone()
            ],
            [true, false, anothers != Outcome::Reclaimed, true]
        ),
        "the workspace of a quest that's over, offered before a carry's done file \
         named a tree that stands, went at the pass or wasn't said kept for the \
         tree, in the folder the survey's record named; or one with no done file \
         stayed, or one with a done file since in another machine's folder alone; \
         or one whose done file lies in the folder a name recorded since the \
         survey names went"
    );
}
