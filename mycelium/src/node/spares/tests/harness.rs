//! A run asked in a work tree whose record lies where the node is told
//! its sessions' harness keeps its state, and under no state home of
//! the node's own: files another account writes, which refuse a run
//! and spare it nothing, make a work tree only of what that account
//! owns, and are read as a stranger's files are.

use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use super::*;

/// How long a case that lays a pipe may run. It ends in well under a
/// second where no read waits, and a read that waits on a pipe with
/// no writer never ends, so a minute tells the two apart on a machine
/// however busy.
pub(super) const PIPE_WITHIN: Duration = Duration::from_secs(60);

/// Runs `case` on a thread of its own and holds that it ends within
/// `bound`: what it asserts fails as it would here, and one that
/// still runs fails by these words where it would hang the run.
pub(super) fn ended_within(bound: Duration, case: fn()) {
    let (ended, waits) = mpsc::channel();
    let ran = std::thread::spawn(move || {
        case();
        _ = ended.send(());
    });
    let waited = waits.recv_timeout(bound) == Err(mpsc::RecvTimeoutError::Timeout);
    assert!(
        !waited,
        "wanted the case ended within {bound:?}: a read in it waits"
    );
    if let Err(failed) = ran.join() {
        std::panic::resume_unwind(failed);
    }
}

/// Where skiff's node, told that its sessions' harness keeps its
/// state in `harness`, finds the work trees.
pub(super) fn found(harness: &Path) -> Trees {
    crate::place::harness::trees_as(Some(harness), Path::new("/node/state"), "skiff")
}

/// The quest a run that s-apart is proved to ask at skiff's own
/// socket runs for, the trees found as `trees` says.
fn quest_here(trees: &Trees) -> Result<String, String> {
    quest_asked_here("s-apart", trees, "skiff")
}

/// What judges a run tern asks in the `src` of `tree`, the trees found
/// as `trees` says.
pub(super) fn judged(machine: &Machine, trees: &Trees, tree: &Path) -> Result<Ground, String> {
    let folder = tree.join("src");
    ground("skiff", &folder, "tern", trees, Some(&machine.places)).map(|footing| footing.ground)
}

/// What refuses a run tern asks in the `src` of `tree`, which lies
/// in a work tree of a quest shared with no machine: the folder is
/// said as tern named it, the tree's name being its account's.
pub(super) fn unshared(tree: &Path) -> Result<Ground, String> {
    Err(format!(
        "tern asked to run in {}, which lies in a work tree of {OTHER}, none of which is \
         shared with tern",
        tree.join("src").display()
    ))
}

/// What refuses a run tern asks in the `src` of `tree`, which lies
/// in a work tree s-apart holds, where pi's record names it no quest.
fn unquested(tree: &Path) -> Result<Ground, String> {
    Err(format!(
        "tern asked to run in {}, which lies in a work tree held by s-apart, where pi keeps \
         no hypha for s-apart",
        tree.join("src").display()
    ))
}

/// `folder`, made with all above it, for its account alone to write
/// whatever the test's own mask leaves a folder: one its group may
/// write holds no one account's word.
fn made_close(folder: &Path) {
    fs::create_dir_all(folder).expect("made");
    fs::set_permissions(folder, fs::Permissions::from_mode(0o755)).expect("closed");
}

/// Records under `harness`, as `name`, that `sessions` hold the tree
/// at `path`, as the broker does.
pub(super) fn records(harness: &Path, name: &str, path: &Path, sessions: &[&str]) {
    let cut = json!({"identity": {"key": name}, "path": path,
                     "owners": [], "sessions": sessions});
    let records = harness.join("work").join("cut");
    made_close(&records);
    fs::write(records.join(format!("{name}.json")), cut.to_string()).expect("written");
}

/// The tree `name`, cut under the root of `harness` with a `src` in
/// it and recorded nowhere.
pub(super) fn cut_under(harness: &Path, name: &str) -> PathBuf {
    let root = harness.join("work").join("trees");
    made_close(&root);
    fs::create_dir_all(root.join(name).join("src")).expect("made");
    root.join(name)
}

/// A folder under `machine`'s outside, apart from every harness, with
/// a `src` in it.
fn a_folder(machine: &Machine, name: &str) -> PathBuf {
    let folder = machine.outside.join("world").join(name);
    fs::create_dir_all(folder.join("src")).expect("made");
    folder
}

/// A worker machine's harness under `machine`'s outside: its own
/// folder, with the tree `s-apart`, cut in a folder of its own and
/// recorded there as held by the session of that name.
pub(super) fn a_workers_harness(machine: &Machine) -> (PathBuf, PathBuf) {
    let harness = machine.outside.join("worker").join("harness");
    let tree = a_folder(machine, "s-apart");
    records(&harness, "s-apart", &tree, &["s-apart"]);
    (harness, tree)
}

/// Records under `harness` that `session` works `quest`, as pi does.
pub(super) fn works(harness: &Path, session: &str, quest: &str) {
    let sessions = harness.join("quest-workflow").join("sessions");
    made_close(&sessions);
    let works = json!({"sessionId": session, "cwd": "/home/kestrel", "quest": quest});
    fs::write(sessions.join(format!("{session}.json")), works.to_string()).expect("written");
}

/// Records under `harness` that the session s-apart works `quest`.
fn works_apart(harness: &Path, quest: &str) {
    works(harness, "s-apart", quest);
}

// A worker machine: the harness of one account records the trees, cut
// in a folder of their own, and the node runs as another account. The
// records and pi's are that account's to write, and a fenced session
// of it may write them, so they refuse a run and hand none a tree.
#[test]
fn under_a_folder_told_a_tree_is_refused_by_its_records_and_spared_nothing_by_them() {
    let machine = Machine::new();
    let (harness, tree) = a_workers_harness(&machine);
    works_apart(&harness, OTHER);
    let trees = found(&harness);
    assert_eq!(
        judged(&machine, &trees, &tree),
        unshared(&tree),
        "the record and its session's quest are read where the node is told"
    );
    works_apart(&harness, SHARED);
    assert_eq!(
        judged(&machine, &trees, &tree),
        Ok(Ground::Plain(tree.join("src"))),
        "and a tree of a quest shared with its asker is judged as in no work tree"
    );
}

// Told a folder whose records can't be opened, the node knows a tree
// only by the root it is cut under: what its log says a run meets
// meanwhile.
#[test]
fn with_the_records_unopened_a_tree_is_known_by_the_root_it_is_told_alone() {
    let machine = Machine::new();
    let (harness, apart) = a_workers_harness(&machine);
    works_apart(&harness, OTHER);
    let under = cut_under(&harness, "s-under");
    let trees = found(&harness);
    let listed = judged(&machine, &trees, &apart);
    let records = harness.join("work").join("cut");
    fs::set_permissions(&records, fs::Permissions::from_mode(0o000)).expect("closed");
    let unlisted = fs::read_dir(&records).err().map(|error| error.kind());
    let met = [&under, &apart].map(|tree| judged(&machine, &trees, tree));
    fs::set_permissions(&records, fs::Permissions::from_mode(0o700)).expect("opened again");
    assert!(listed.is_err(), "its record is read: {listed:?}");
    assert_eq!(
        unlisted,
        Some(io::ErrorKind::PermissionDenied),
        "the test's account may not list the records"
    );
    let [under_root, elsewhere] = met;
    assert_eq!(
        under_root,
        bounded::unread_holders(&under),
        "a tree under the root told is one, and who holds it isn't known"
    );
    let plain = Ok(Ground::Plain(apart.join("src")));
    assert_eq!(elsewhere, plain, "and one cut elsewhere is not known");
}

// A record is the sessions' account's word, so it makes a work tree
// only of a folder that account owns. One naming the root of the
// machine would else make every folder there a tree its session
// holds, and refuse every run another machine's agent asks.
#[test]
fn a_record_under_a_folder_told_makes_a_tree_only_of_a_folder_its_account_owns() {
    let machine = Machine::new();
    let (harness, apart) = a_workers_harness(&machine);
    works_apart(&harness, OTHER);
    records(&harness, "root", Path::new("/"), &["s-apart"]);
    // A link to a folder the account owns is not that folder.
    let linked = a_folder(&machine, "linked");
    let link = machine.outside.join("world").join("link");
    symlink(&linked, &link).expect("linked");
    records(&harness, "link", &link, &["s-apart"]);
    // Nor with a slash left at its end, where a link is followed.
    records(&harness, "slashed", &link.join(""), &["s-apart"]);
    let trees = found(&harness);
    assert_eq!(
        judged(&machine, &trees, &apart),
        unshared(&apart),
        "a folder of the account's own is a tree by its record"
    );
    let elsewhere = a_folder(&machine, "elsewhere");
    assert_eq!(
        judged(&machine, &trees, &elsewhere),
        Ok(Ground::Plain(elsewhere.join("src"))),
        "the root of the machine is another's, so no folder is a tree by it"
    );
    assert_eq!(
        judged(&machine, &trees, &linked),
        Ok(Ground::Plain(linked.join("src"))),
        "and a link is never bound, whoever owns what it points at"
    );
}

// Where trees are cut is the sessions' account's to lay too. A link
// there to the root of the machine would else make every folder at
// it a tree no session holds, and refuse every run another machine's
// agent asks.
#[test]
fn the_root_under_a_folder_told_makes_a_tree_only_of_a_folder_its_account_owns() {
    let machine = Machine::new();
    let (harness, _) = a_workers_harness(&machine);
    let root = harness.join("work").join("trees");
    symlink("/", &root).expect("linked");
    let trees = found(&harness);
    assert_eq!(trees.root, root, "trees are sought where the node is told");
    let account = fs::metadata(&harness).expect("read").uid();
    let anothers = |path: &&Path| {
        let theirs = |found: fs::Metadata| found.is_dir() && found.uid() != account;
        fs::symlink_metadata(path).is_ok_and(theirs)
    };
    let theirs = ["/usr", "/etc", "/nix", "/var"]
        .map(Path::new)
        .into_iter()
        .find(anothers)
        .expect("a folder at the root of the machine that another account owns");
    let met = ground("skiff", theirs, "tern", &trees, Some(&machine.places));
    assert_eq!(
        met.map(|footing| footing.ground),
        Ok(Ground::Plain(theirs.to_owned())),
        "a folder at the root of the machine is another's, so it is no tree"
    );
}

// The node reads these at every run another machine's agent asks. A
// pipe laid among them would have the read wait for ever, a link
// would have it read whatever the account points it at, and a file
// without end would be read until the node is killed.
#[test]
fn records_under_a_folder_told_are_read_without_waiting_by_no_link_and_no_further_than_a_bound() {
    ended_within(PIPE_WITHIN, each_is_read_so_or_not_at_all);
}

/// What the case of a pipe, a link and a record without end among
/// the records holds, on whichever thread runs it: the node lists
/// them as it is made, before any judging.
fn each_is_read_so_or_not_at_all() {
    let machine = Arc::new(Machine::new());
    let (harness, apart) = a_workers_harness(&machine);
    works_apart(&harness, OTHER);
    // Three that would each say s-apart holds `hidden`.
    let hidden = a_folder(&machine, "hidden");
    let says = json!({"path": hidden, "sessions": ["s-apart"]}).to_string();
    let cut = harness.join("work").join("cut");
    let pipe = std::process::Command::new("mkfifo")
        .arg(cut.join("pipe.json"))
        .status()
        .expect("mkfifo runs");
    assert!(pipe.success(), "a pipe is laid");
    let laid = machine.outside.join("record.json");
    fs::write(&laid, &says).expect("written");
    symlink(&laid, cut.join("link.json")).expect("linked");
    let long = format!("{says}{}", " ".repeat(1 << 20));
    fs::write(cut.join("long.json"), long).expect("written");
    // And one of the very bound, which is read.
    let near = a_folder(&machine, "near");
    let says_near = json!({"path": near, "sessions": ["s-apart"]}).to_string();
    let padded = format!("{says_near}{}", " ".repeat((1 << 20) - says_near.len()));
    fs::write(cut.join("near.json"), padded).expect("written");
    // Judged apart from the case, which a read that waits would hang.
    let (tell, told) = mpsc::channel();
    let (asked, trees) = (Arc::clone(&machine), found(&harness));
    let trees_asked = [hidden.clone(), apart.clone(), near.clone()];
    std::thread::spawn(move || {
        let met = trees_asked.map(|tree| judged(&asked, &trees, &tree));
        let _ = tell.send(met);
    });
    let [of_hidden, of_apart, of_near] = told
        .recv_timeout(Duration::from_secs(20))
        .expect("no read waits at the pipe");
    assert_eq!(
        of_hidden,
        Ok(Ground::Plain(hidden.join("src"))),
        "none of the three names a tree"
    );
    assert_eq!(
        of_apart,
        unshared(&apart),
        "and a plain record beside them is read"
    );
    assert_eq!(of_near, unshared(&near), "as is one of the very bound");
}

// Pi's record of a session is read as the broker's are: a link laid
// at its name would else have the node say whatever quest the
// sessions' account points it at.
#[test]
fn a_sessions_record_under_a_folder_told_is_read_by_no_link() {
    let machine = Machine::new();
    let (harness, apart) = a_workers_harness(&machine);
    works_apart(&harness, SHARED);
    let sessions = harness.join("quest-workflow").join("sessions");
    let laid = machine.outside.join("s-apart.json");
    fs::rename(sessions.join("s-apart.json"), &laid).expect("moved");
    symlink(&laid, sessions.join("s-apart.json")).expect("linked");
    assert_eq!(
        judged(&machine, &found(&harness), &apart),
        unquested(&apart),
        "a link at the record's name names no quest"
    );
}

// A refusal goes to another machine's agent and into the node's log,
// so what a record under a folder told writes of who holds a tree and
// for which quest is said only where it is a plain id.
#[test]
fn a_refusal_by_records_under_a_folder_told_says_no_words_of_their_writers() {
    let machine = Machine::new();
    let (harness, apart) = a_workers_harness(&machine);
    records(&harness, "s-apart", &apart, &["s-apart", "no plain\nname"]);
    works_apart(&harness, OTHER);
    let trees = found(&harness);
    assert_eq!(
        judged(&machine, &trees, &apart),
        unshared(&apart),
        "a holder whose id is no plain name is no holder"
    );
    works_apart(&harness, "no quest's\nid");
    assert_eq!(
        judged(&machine, &trees, &apart),
        unquested(&apart),
        "and a quest that is no quest's id is none"
    );
}

// The quest of a run asked at the node's own socket picks the scratch
// its fence may write, and pi's record under a folder told is another
// account's to write, so it names such a run none.
#[test]
fn a_run_asked_at_the_nodes_own_socket_is_named_no_quest_by_a_record_under_a_folder_told() {
    let machine = Machine::new();
    let (harness, _) = a_workers_harness(&machine);
    works_apart(&harness, SHARED);
    let unnamed = "pi's record of \"s-apart\" is another account's to write, where skiff's node \
                   is told its sessions' harness keeps its state, so it names the run no hypha";
    assert_eq!(quest_here(&found(&harness)), Err(unnamed.to_owned()));
}

/// Where skiff's node, told `told` and with `own` as its own state
/// home, finds the work trees.
fn found_own(told: Option<&Path>, own: &Path) -> Trees {
    crate::place::harness::trees_as(told, own, "skiff")
}

/// Where skiff's node finds the work trees laid under `harness` as
/// the harness lays them, told `told` as the folder they are under.
fn found_at(told: &Path, harness: &Path) -> Trees {
    Trees {
        told: Some(told.to_owned()),
        root: harness.join("work").join("trees"),
        records: harness.join("work").join("cut"),
        sessions: harness.join("quest-workflow").join("sessions"),
    }
}

// Whoever owns the folder records lie in may lay one there, and
// whoever owns the root may cut a tree there, whoever owns the name
// the node was told. Were the owner of that name believed, a name
// another account made or linked would have the sessions' records
// make that account's folders work trees and none of their own.
#[test]
fn records_and_the_root_are_believed_for_whoever_owns_the_folder_they_lie_in() {
    let machine = Machine::new();
    let (harness, tree) = a_workers_harness(&machine);
    works_apart(&harness, OTHER);
    let account = fs::metadata(&harness).expect("read").uid();
    let folder = |path: &Path| fs::symlink_metadata(path).ok().filter(fs::Metadata::is_dir);
    let owner = |path: &Path| folder(path).map(|found| found.uid());
    let anothers = |path: &Path| owner(path).is_some_and(|owner| owner != account);
    // Another account owns the folder told, and the test's own the
    // records' folder and the tree a record names.
    let told = ["/usr", "/etc", "/nix", "/var"]
        .map(Path::new)
        .into_iter()
        .find(|path| anothers(path))
        .expect("a folder at the root of the machine that another account owns");
    let trees = found_at(told, &harness);
    assert_eq!(
        judged(&machine, &trees, &tree),
        unshared(&tree),
        "a record binds a folder of the account that owns where the records lie"
    );
    // Another account owns the root and a folder in it, and the
    // test's own the folder told and the records' folder.
    let lain = [("/", "/usr"), ("/", "/etc"), ("/nix", "/nix/store")];
    let (root, held) = lain
        .map(|(root, held)| (Path::new(root), Path::new(held)))
        .into_iter()
        .find(|(root, held)| anothers(root) && owner(root) == owner(held))
        .expect("a folder another account owns, in a folder that account owns");
    let mut trees = found_at(&harness, &harness);
    trees.root = root.to_owned();
    let unheld = format!(
        "tern asked to run in {}, which lies in a work tree no session here is recorded \
         holding",
        held.display()
    );
    let met = ground("skiff", held, "tern", &trees, Some(&machine.places));
    assert_eq!(
        met.map(|footing| footing.ground),
        Err(unheld),
        "and the root a folder of the account that owns the root"
    );
}

// Told nothing, or a name not whole from the root, the node reads its
// own state home, whose records are its own account's: a run is
// spared its fence by them and named a quest by them, as it was
// before a node could be told a folder.
#[test]
fn told_no_folder_a_run_is_spared_and_named_a_quest_by_the_nodes_own_records() {
    let machine = Machine::new();
    let own = machine.outside.join("state");
    let harness = own.join("pi").join("agentic-harness.pi");
    let tree = a_folder(&machine, "s-apart");
    records(&harness, "s-apart", &tree, &["s-apart"]);
    works_apart(&harness, SHARED);
    for told in [None, Some(Path::new("state/harness"))] {
        let trees = found_own(told, &own);
        let spared = Ok(Ground::Shared {
            folder: tree.join("src"),
            quests: vec![SHARED.to_owned()],
        });
        assert_eq!(judged(&machine, &trees, &tree), spared, "told {told:?}");
        let named = Ok(SHARED.to_owned());
        assert_eq!(quest_here(&trees), named, "told {told:?}");
    }
}
