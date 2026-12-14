//! What a node told where its sessions' harness keeps its state
//! believes of that harness's three folders: each opened once and
//! asked as opened, believed only where no group and not anyone may
//! write it, and what its log and a refusal say of one it doesn't
//! read, each reason once an hour while it holds.

use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::time::Duration;

use super::bounded::{MENDS, later, lies, plain_saying, said_since, unread_for, unread_holders};
use super::harness::{a_workers_harness, cut_under, found, judged, records, unshared, works};
use super::unread::lay_unread;
use super::*;

/// What refuses a run tern asks in the `src` of `tree`, held by
/// s-apart, where pi's folder is not believed.
fn unread_quests(tree: &Path) -> Result<Ground, String> {
    Err(format!(
        "{} held by s-apart, whose quests skiff's node does not read, pi's records of its \
         sessions not being believed there. What mends it is skiff's node reading those \
         records again, which is for whoever keeps skiff to bring about. No run tern asks \
         is let into that work tree until then: {}",
        lies(tree),
        crate::acts::TELLS
    ))
}

/// The line the log is told where no session's quest is read under
/// `sessions`, for `reason`.
fn unquested_for(sessions: &Path, reason: &str) -> String {
    format!(
        "skiff's node reads no session's quest under {}: {reason}. While that holds, each \
         session holding a work tree reads as working no quest, and a run another \
         machine's agent asks in such a tree is refused. {}",
        sessions.display(),
        MENDS
    )
}

/// The line the log is told where the root under `harness` binds no
/// tree, for `reason`.
fn unrooted_for(harness: &Path, reason: &str) -> String {
    format!(
        "skiff's node finds no work tree by {}: {reason}. While that holds, a run another \
         machine's agent asks is found in a work tree only where a record names it. {}",
        harness.join("work/trees").display(),
        MENDS
    )
}

/// Sets `folder`'s mode.
fn moded(folder: &Path, mode: u32) {
    fs::set_permissions(folder, fs::Permissions::from_mode(mode)).expect("its mode is set");
}

// Whoever may write the folder may lay a record there, so one its
// group or anyone may write holds no one account's word. Said once
// in the node's life, a fault mended and come back would be said
// never again.
#[test]
fn records_in_a_folder_its_group_may_write_name_nothing_and_the_log_says_so_once_an_hour() {
    let machine = Machine::new();
    let (harness, apart) = a_workers_harness(&machine);
    works(&harness, "s-apart", OTHER);
    let under = cut_under(&harness, "s-under");
    let trees = found(&harness);
    moded(&harness.join("work/cut"), 0o775);
    let reason = "its group or anyone may write it, as its mode 0775 says, so what lies there \
                  is no one account's word";
    assert_eq!(
        plain_saying(&machine, &trees, &apart, "reads no record"),
        [unread_for(&harness, reason)],
        "its record names no tree, which the log is told"
    );
    assert_eq!(
        judged(&machine, &trees, &under),
        unread_holders(&under),
        "and a tree known by the root is refused as one whose records are unread"
    );
    let again = plain_saying(&machine, &trees, &apart, "reads no record");
    assert!(again.is_empty(), "once, however many runs: {again:?}");
    later(Duration::from_secs(60 * 60));
    assert_eq!(
        plain_saying(&machine, &trees, &apart, "reads no record"),
        [unread_for(&harness, reason)],
        "and once more an hour on, while it holds"
    );
}

// Whoever may write the root may lay a folder there, so one its
// group or anyone may write makes no folder a tree.
#[test]
fn a_root_its_group_may_write_binds_no_tree_and_the_log_says_so_once() {
    let machine = Machine::new();
    let (harness, _) = a_workers_harness(&machine);
    let under = cut_under(&harness, "s-under");
    let trees = found(&harness);
    moded(&harness.join("work/trees"), 0o757);
    let said = plain_saying(&machine, &trees, &under, "finds no work tree");
    let again = plain_saying(&machine, &trees, &under, "finds no work tree");
    let reason = "its group or anyone may write it, as its mode 0757 says";
    assert_eq!(
        said,
        [unrooted_for(&harness, reason)],
        "a folder under it is no tree, which the log is told"
    );
    assert!(again.is_empty(), "once, however many runs: {again:?}");
}

// A root that didn't open bound no tree and nothing said so, where
// the records' folder and pi's each said a line. That it binds none
// is held where a link stands at its name (`harness.rs`).
#[test]
fn a_root_that_doesnt_open_is_said_in_the_log_with_why() {
    let machine = Machine::new();
    let (harness, _) = a_workers_harness(&machine);
    cut_under(&harness, "s-under");
    let trees = found(&harness);
    let (root, aside) = (harness.join("work/trees"), harness.join("work/aside"));
    fs::rename(&root, &aside).expect("moved aside");
    fs::write(&root, "no folder").expect("a file at the root's name");
    let moved = aside.join("s-under");
    let said = plain_saying(
        &machine,
        &trees,
        &aside.join("s-under"),
        "finds no work tree",
    );
    let opens = format!(
        "skiff's node finds no work tree by {}: it can't be opened with no link followed at \
         its name: ",
        root.display()
    );
    assert_eq!(said.len(), 1, "said once: {said:?}");
    assert!(said[0].starts_with(&opens), "with why: {said:?}");
    fs::remove_file(&root).expect("the file goes");
    let quiet = plain_saying(&machine, &trees, &moved, "finds no work tree");
    assert!(quiet.is_empty(), "a root not there is no fault: {quiet:?}");
}

// A file laid between the folder told and the three left each of
// them as none there, which nothing said, and a node made then said
// that it judged by the records there.
#[test]
fn a_file_above_the_records_and_the_root_is_said_of_each_and_never_as_none_there() {
    let machine = Machine::new();
    let (harness, apart) = a_workers_harness(&machine);
    let (work, aside) = (harness.join("work"), harness.join("aside"));
    fs::rename(&work, &aside).expect("moved aside");
    fs::write(&work, "no folder").expect("a file at a name above them");
    let before = crate::lines::said().len();
    let trees = found(&harness);
    let reason = "it can't be opened: a name above it is no folder";
    assert_eq!(
        said_since(before, "reads no record"),
        [unread_for(&harness, reason)],
        "a node as it is made says the records unread, in words of its own"
    );
    assert_eq!(
        said_since(before, "finds no work tree"),
        [unrooted_for(&harness, reason)],
        "and that the root binds no tree"
    );
    assert_eq!(
        said_since(before, "is told"),
        Vec::<String>::new(),
        "and not that it judges by the records there"
    );
    let again = plain_saying(&machine, &trees, &apart, reason);
    assert!(
        again.is_empty(),
        "a judging within the hour says neither again: {again:?}"
    );
}

// The folders are the sessions' account's to lay. A link at the
// records' name would have the node list whatever it points at, and
// one at the name of pi's records read a quest from wherever.
#[test]
fn a_folder_laid_as_a_link_is_not_read() {
    let machine = Machine::new();
    let (harness, apart) = a_workers_harness(&machine);
    works(&harness, "s-apart", SHARED);
    let trees = found(&harness);
    let sessions = harness.join("quest-workflow/sessions");
    let moved = machine.outside.join("sessions");
    fs::rename(&sessions, &moved).expect("moved");
    symlink(&moved, &sessions).expect("linked");
    let before = crate::lines::said().len();
    assert_eq!(
        judged(&machine, &trees, &apart),
        unread_quests(&apart),
        "pi's records behind a link name no quest, which the refusal says"
    );
    let link = "it can't be opened with no link followed at its name: ";
    let told = said_since(before, "reads no session's quest");
    let opens = format!(
        "skiff's node reads no session's quest under {}: {link}",
        sessions.display()
    );
    assert_eq!(told.len(), 1, "said once: {told:?}");
    assert!(told[0].starts_with(&opens), "with why: {told:?}");
    let cut = harness.join("work/cut");
    let laid = machine.outside.join("cut");
    fs::rename(&cut, &laid).expect("moved");
    symlink(&laid, &cut).expect("linked");
    let told = plain_saying(&machine, &trees, &apart, "reads no record");
    let opens = format!(
        "skiff's node reads no record of a work tree under {}: {link}",
        cut.display()
    );
    assert_eq!(
        told.len(),
        1,
        "records behind a link name no tree: {told:?}"
    );
    assert!(told[0].starts_with(&opens), "as the log is told: {told:?}");
}

// A second account that may write where pi's records lie could name
// a holder a quest shared with the asker, and so have a run in the
// tree of another quest let through.
#[test]
fn pis_records_in_a_folder_its_group_may_write_name_no_quest_and_the_log_says_so_once() {
    let machine = Machine::new();
    let (harness, apart) = a_workers_harness(&machine);
    works(&harness, "s-apart", SHARED);
    let trees = found(&harness);
    let sessions = harness.join("quest-workflow/sessions");
    moded(&sessions, 0o775);
    let before = crate::lines::said().len();
    let met = [(); 2].map(|()| judged(&machine, &trees, &apart));
    assert_eq!(
        met,
        [unread_quests(&apart), unread_quests(&apart)],
        "each run is refused as one whose holders' quests are unread"
    );
    let reason = "its group or anyone may write it, as its mode 0775 says, so what lies there \
                  is no one account's word";
    assert_eq!(
        said_since(before, "reads no session's quest"),
        [unquested_for(&sessions, reason)],
        "and the log is told why once"
    );
}

// Pi's records under a folder another account owns are that
// account's word, and would name a holder a quest of its choosing.
#[test]
fn pis_records_in_a_folder_another_account_owns_name_no_quest() {
    let machine = Machine::new();
    let (harness, apart) = a_workers_harness(&machine);
    let account = fs::metadata(&harness).expect("read").uid();
    let anothers = |path: &&Path| {
        let theirs = |found: fs::Metadata| {
            found.is_dir() && found.uid() != account && found.mode() & 0o022 == 0
        };
        fs::symlink_metadata(path).is_ok_and(theirs)
    };
    let theirs = ["/usr", "/etc", "/nix", "/var"]
        .map(Path::new)
        .into_iter()
        .find(anothers)
        .expect("a folder at the root of the machine that another account owns");
    let mut trees = found(&harness);
    theirs.clone_into(&mut trees.sessions);
    let before = crate::lines::said().len();
    assert_eq!(
        judged(&machine, &trees, &apart),
        unread_quests(&apart),
        "the run is refused as one whose holders' quests are unread"
    );
    let reason = "an account other than the one that owns the folder of the work trees' \
                  records owns it, so what lies there is not that account's word";
    assert_eq!(
        said_since(before, "reads no session's quest"),
        [unquested_for(theirs, reason)],
        "and the log is told whose the folder is"
    );
}

// Nothing lists pi's folder, so the node need only enter it, as it
// may a worker's home and may not read it. A Mac's kernel opens no
// folder by its path alone.
#[cfg(not(target_os = "macos"))]
#[test]
fn pis_folder_the_node_may_enter_and_not_list_is_read_by_name() {
    let machine = Machine::new();
    let (harness, apart) = a_workers_harness(&machine);
    works(&harness, "s-apart", OTHER);
    let trees = found(&harness);
    let sessions = harness.join("quest-workflow/sessions");
    moded(&sessions, 0o100);
    let met = judged(&machine, &trees, &apart);
    moded(&sessions, 0o755);
    assert_eq!(met, unshared(&apart), "its session's quest is read");
}

/// What a judging begun over `trees` reads once `between` is done.
struct ReadAfter {
    /// Each record's tree with its sessions.
    records: Vec<(PathBuf, Vec<String>)>,
    /// The quest pi's records say s-apart works.
    quest: Option<String>,
    /// The tree the folder asked stands in under the root.
    rooted: Option<PathBuf>,
}

/// What a judging begun over `trees` reads once `between` is done,
/// of `asked`, the path of a folder opened before it began.
fn read_after(trees: &Trees, asked: &Path, between: impl FnOnce()) -> ReadAfter {
    let whose = Whose::of(trees);
    between();
    let read = super::super::records(&trees.records, &whose);
    let paired = |record: Record| (record.path, record.sessions);
    ReadAfter {
        records: read.into_iter().map(paired).collect(),
        quest: whose.quest_of("s-apart", &trees.sessions),
        rooted: tree_under(asked, &trees.root).filter(|tree| whose.binds(tree)),
    }
}

// Each folder is opened once as a judging begins and asked as
// opened, so a name the sessions' account lays anew between two
// looks moves nothing.
#[test]
fn a_folder_laid_anew_once_the_judging_opened_it_moves_nothing() {
    let machine = Machine::new();
    let (harness, apart) = a_workers_harness(&machine);
    works(&harness, "s-apart", OTHER);
    let trees = found(&harness);
    let other = cut_under(&harness, "s-under");
    // As a run's folder is opened before its judging begins.
    let asked = fs::canonicalize(other.join("src")).expect("the folder asked");
    // The three folders, each moved aside, and for the records'
    // and pi's another laid at its name: a record of another tree,
    // and a quest shared with tern for the session.
    let read = read_after(&trees, &asked, || {
        for folder in ["work/cut", "work/trees", "quest-workflow/sessions"] {
            let aside = harness.join(folder).with_extension("aside");
            fs::rename(harness.join(folder), aside).expect("moved aside");
        }
        records(&harness, "s-under", &other, &["s-under"]);
        works(&harness, "s-apart", SHARED);
    });
    assert_eq!(
        read.records,
        [(apart, vec!["s-apart".to_owned()])],
        "the records read are those of the folder opened"
    );
    assert_eq!(
        read.quest.as_deref(),
        Some(OTHER),
        "and the quest is the one pi's folder as opened holds"
    );
    assert_eq!(
        read.rooted,
        Some(other),
        "and a tree is one of the root as opened, whatever stands at its name since"
    );
}

// The tree's name is its account's to choose, so a refusal by its
// records names the folder as its asker did, and no tree: asked
// through a link from outside it, the link's name and none of the
// tree's.
#[test]
fn a_refusal_by_anothers_records_names_the_folder_as_asked_and_never_the_tree() {
    let machine = Machine::new();
    let (harness, apart) = a_workers_harness(&machine);
    works(&harness, "s-apart", OTHER);
    let link = machine.outside.join("through");
    symlink(&apart, &link).expect("linked");
    let refused = judged(&machine, &found(&harness), &link);
    assert_eq!(refused, unshared(&link), "by the name tern asked it by");
    let tree = apart.display().to_string();
    assert!(
        refused.is_err_and(|why| !why.contains(&tree)),
        "and the tree's own name nowhere"
    );
}

// A ledger unread is said in the log at each such run, so that line
// names the folder as asked too, and no tree of another account's.
#[test]
fn a_refusal_for_a_ledger_unread_names_no_tree_of_another_accounts() {
    let machine = Machine::new();
    let (harness, apart) = a_workers_harness(&machine);
    works(&harness, "s-apart", SHARED);
    lay_unread(&machine, SHARED);
    let link = machine.outside.join("through");
    symlink(&apart, &link).expect("linked");
    let trees = found(&harness);
    let before = crate::lines::said().len();
    assert_eq!(
        judged(&machine, &trees, &link),
        Err(format!(
            "{} of {SHARED}, of which the ledger of {SHARED} is there and can't be read, so \
             whether {SHARED} is shared with tern isn't known. What mends it is that ledger \
             read again, which is for whoever keeps the machine asked to bring about. No \
             run tern asks is let into that work tree until then: {}",
            lies(&link),
            crate::acts::TELLS
        )),
        "the refusal names the folder as asked and no tree"
    );
    let said = said_since(before, "is refused, the ledger of");
    let opens = format!(
        "a run tern asked in {} is refused, the ledger of {SHARED} being there and unread: ",
        link.join("src").display()
    );
    assert_eq!(said.len(), 1, "said once a run: {said:?}");
    assert!(said[0].starts_with(&opens), "by the folder asked: {said:?}");
}

/// Where a run tern asks in the folder outside every tree of
/// `machine` stands, judged over `trees`.
fn outside(machine: &Machine, trees: &Trees) -> Result<Ground, String> {
    let (folder, shares) = (&machine.outside, Some(&machine.places));
    ground("skiff", folder, "tern", trees, shares).map(|footing| footing.ground)
}

// A folder not there yet is no fault: no tree was cut, no session
// worked a quest, and a machine told the folder that day says
// nothing of them.
#[test]
fn folders_not_there_yet_are_no_fault_and_nothing_is_said() {
    let machine = Machine::new();
    let harness = machine.outside.join("worker").join("harness");
    fs::create_dir_all(&harness).expect("the folder told");
    let trees = found(&harness);
    let before = crate::lines::said().len();
    let plain = Ok(Ground::Plain(machine.outside.clone()));
    assert_eq!(
        outside(&machine, &trees),
        plain,
        "a run outside every tree is judged as in no work tree"
    );
    // Records taken away since read as ones no tree was cut for yet.
    let (harness, apart) = a_workers_harness(&machine);
    assert!(judged(&machine, &trees, &apart).is_err(), "recorded, held");
    fs::remove_dir_all(harness.join("work/cut")).expect("taken away");
    let quiet = plain_saying(&machine, &trees, &apart, "skiff's node");
    assert!(quiet.is_empty(), "nothing is said of any: {quiet:?}");
    let said = crate::lines::said().split_off(before);
    assert!(said.is_empty(), "nor of a folder not there yet: {said:?}");
}

// A name above the three that is no folder leaves none of them
// there, which the node said of the folder it was told as it was
// made: a judging says no more of it.
#[test]
fn a_folder_told_that_is_a_file_is_judged_as_none_there_and_nothing_is_said() {
    let machine = Machine::new();
    let harness = machine.outside.join("worker").join("harness");
    fs::create_dir_all(machine.outside.join("worker")).expect("the folder above it");
    fs::write(&harness, "no folder").expect("a file at the folder told");
    let trees = found(&harness);
    let before = crate::lines::said().len();
    assert_eq!(
        outside(&machine, &trees),
        Ok(Ground::Plain(machine.outside.clone())),
        "a run is judged as in no work tree"
    );
    let said = crate::lines::said().split_off(before);
    assert!(said.is_empty(), "and the judging says nothing: {said:?}");
}

// A root pointed at folders of another account's would else make
// each a work tree no session holds, and refuse every run there.
// This case alone holds that the two owners are compared, since a
// root laid as a link is opened nowhere. It holds nothing where the
// test runs as the account that owns the kernel's folder, and is
// not built on a Mac.
#[cfg(target_os = "linux")]
#[test]
fn the_root_makes_a_tree_only_of_a_folder_the_roots_own_account_owns() {
    let machine = Machine::new();
    let (harness, _) = a_workers_harness(&machine);
    let owner = |path: &str| fs::metadata(path).expect("read").uid();
    // The kernel's folder of processes is its own account's, and
    // this process's folder in it the test's.
    let (root, own) = ("/proc", format!("/proc/{}", std::process::id()));
    if owner(root) == owner(&own) {
        return;
    }
    let mut trees = found(&harness);
    trees.root = PathBuf::from(root);
    let met = ground(
        "skiff",
        Path::new(&own),
        "tern",
        &trees,
        Some(&machine.places),
    );
    assert_eq!(
        met.map(|footing| footing.ground),
        Ok(Ground::Plain(PathBuf::from(&own))),
        "a folder under the root that another account owns is no tree"
    );
}
