//! A sprout asked for no repository, as the node it lands on begins
//! it: in a folder of its own that the node makes, named by the
//! sprout's id beside mycelium's state in its sessions' home, each part
//! it makes closed to other accounts; refused, with nothing made,
//! where a part of the way is a link or no folder; and begun in its
//! sessions' home, with nothing made, where its launcher runs it as
//! another account than the node's, as a worker machine's does. A
//! start whose zone is the word for no repository is begun so too,
//! with no tree cut for it.
//!
//! The person, 10 December 2026: "it is possible that I will something
//! need to sprout something with no repo associated with it".

use super::*;

/// The folder a sprout named `tail` asked for no repository names,
/// from home.
fn own(tail: &str) -> PathBuf {
    PathBuf::from(format!(
        ".local/state/mycelium-sprouts/sprout-1796972400000-{tail}"
    ))
}

/// Skiff, its sessions begun by its fence's launcher under the home
/// answered, which that launcher runs as account `uid`.
fn skiff_launching_as(dir: &Path, uid: u32) -> (Shared<Memory>, PathBuf) {
    let (mut link, theirs) = skiff_apart(dir, true);
    declares_agent_fence(&link.declared, |_| {});
    link.launches_as = Some(uid);
    (link, theirs)
}

/// This process's own account.
fn this_account() -> u32 {
    rustix::process::geteuid().as_raw()
}

/// An account that is not this process's: a number picked by
/// arithmetic from the top of the range, where machines keep none.
/// Nothing here reads the machine's records to prove it unheld, and no
/// case needs it to be: the node only compares it with its own.
fn another_account() -> u32 {
    u32::MAX - 2 - this_account() % 2
}

/// A sprout's start on skiff, strict, naming `folder`.
fn sprouts_in(folder: &Path) -> Start {
    Start {
        folder: Some(folder.to_owned()),
        strict: true,
        command: sprout::command("hello", None),
        ..unfenced_pi(vec![Need::Machine("skiff".to_owned())], None)
    }
}

/// The bits that say who may enter `folder`.
fn open_to(folder: &Path) -> u32 {
    fs::symlink_metadata(folder)
        .expect("the folder is there")
        .permissions()
        .mode()
        & 0o777
}

// The folder is no machine's before the sprout lands: until this the
// node refused the start as naming a folder it hasn't, and it came
// back to the machine it was asked on, which hadn't it either.
#[tokio::test]
async fn a_sprout_with_no_repository_begins_in_a_folder_of_its_own_this_node_makes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, theirs) = skiff_launching_as(dir.path(), this_account());
    let named = own("0badcafe");
    let started = match link.relayed("tern", sprouts_in(&named)).await {
        Ok(Response::Started(started)) => started,
        other => panic!("a sprout with no repository starts: {other:?}"),
    };
    assert_eq!(
        started.folder,
        theirs.join(&named),
        "in the folder of its own, under its sessions' home"
    );
    let mut made = theirs.clone();
    for part in &named {
        made.push(part);
        assert_eq!(
            open_to(&made),
            0o700,
            "each part it made is closed to every other account: {}",
            made.display()
        );
    }
    fs::write(made.join("kept"), "notes").expect("its session writes there");
    // The same sprout begun again finds its folder and what it kept.
    match link.relayed("tern", sprouts_in(&named)).await {
        Ok(Response::Started(started)) => assert_eq!(started.folder, theirs.join(&named)),
        other => panic!("begun again, it starts where it stood: {other:?}"),
    }
    assert_eq!(
        fs::read_to_string(made.join("kept")).expect("what it kept"),
        "notes",
        "and nothing there is made anew"
    );
}

// What the node makes it makes under its own folders alone: through a
// link it would make a folder wherever the link leads, and over a file
// it could make none, so either refuses the start, saying which part
// stopped it and that nothing began.
#[tokio::test]
async fn nothing_is_made_through_a_link_or_over_a_file_and_the_start_says_which() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, theirs) = skiff_launching_as(dir.path(), this_account());
    let named = own("0badcafe");
    let elsewhere = dir.path().join("elsewhere");
    fs::create_dir_all(&elsewhere).expect("where the link leads");
    fs::create_dir_all(theirs.join(".local")).expect("made");
    let state = theirs.join(".local/state");
    std::os::unix::fs::symlink(&elsewhere, &state).expect("a link on the way");
    let refused = |why: &str, stopped: &str| {
        why.starts_with(&format!(
            "skiff{}{}, which it makes for work with no repository: ",
            enters::CANT_BEGIN_IN,
            theirs.join(&named).display()
        )) && why.ends_with(stopped)
            && began_nothing_here(why, "skiff", Some(&named))
    };
    match link.relayed("tern", sprouts_in(&named)).await {
        Err(why) => assert!(
            refused(
                &why,
                &format!(
                    "{} is a link, and nothing is made through one",
                    state.display()
                )
            ),
            "it names the link: {why}"
        ),
        other => panic!("a link on the way refuses it: {other:?}"),
    }
    assert_eq!(
        fs::read_dir(&elsewhere).expect("read").count(),
        0,
        "and nothing is made where the link leads"
    );
    fs::remove_file(&state).expect("the link goes");
    let sprouts = theirs.join(".local/state/mycelium-sprouts");
    fs::create_dir_all(sprouts.parent().expect("above it")).expect("made");
    fs::write(&sprouts, "a file").expect("a file in the way");
    match link.relayed("tern", sprouts_in(&named)).await {
        Err(why) => assert!(
            refused(&why, &format!("{} is no folder", sprouts.display())),
            "it names the file: {why}"
        ),
        other => panic!("a file in the way refuses it: {other:?}"),
    }
}

// An agents' machine's node runs as one account and its sessions as
// another, whose home the node can't write, and the machine's launcher
// begins each session with no tree in that home whatever folder it names.
// So there nothing is made and the sprout begins in that home, as every
// start with no tree does there, rather than being refused a folder no
// machine could have.
#[tokio::test]
async fn where_its_launcher_runs_it_as_another_account_it_begins_in_that_accounts_home() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, theirs) = skiff_launching_as(dir.path(), another_account());
    let named = own("0badcafe");
    match link.relayed("tern", sprouts_in(&named)).await {
        Ok(Response::Started(started)) => assert_eq!(
            started.folder, theirs,
            "in its sessions' home, as a start with no tree is there"
        ),
        other => panic!("a sprout with no repository starts on a room: {other:?}"),
    }
    assert!(
        fs::symlink_metadata(theirs.join(".local")).is_err(),
        "and the node makes nothing in a home that isn't its account's"
    );
}

// The node makes that one shape and no other: a start naming any
// other folder this machine hasn't, beside it, below it, a part
// short, within the node's own records or the same parts under
// another folder, is refused that folder as ever, and one that isn't
// strict begins at home as ever, each with nothing made.
#[tokio::test]
async fn a_start_naming_any_other_folder_it_hasnt_has_nothing_made() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, theirs) = skiff_launching_as(dir.path(), this_account());
    let named = own("0badcafe");
    let whole = dir.path().join("whole").join(&named);
    for other in [
        PathBuf::from(".local/state/mycelium-sprouts/notes"),
        PathBuf::from(".local/state/mycelium-sprouts/sprout-1796972400000-0BADCAFE"),
        named.join("below"),
        PathBuf::from(".local/state/sprout-1796972400000-0badcafe"),
        PathBuf::from(".local/state/mycelium/sprouts/sprout-1796972400000-0badcafe"),
        Path::new("elsewhere").join(&named),
        Path::new(".").join(&named),
        whole,
    ] {
        match link.relayed("tern", sprouts_in(&other)).await {
            Err(why) => assert!(
                start::lacks_folder(&why, "skiff", &other),
                "{other:?} is refused as a folder it hasn't: {why}"
            ),
            started => panic!("{other:?} is refused: {started:?}"),
        }
    }
    let loose = Start {
        strict: false,
        ..sprouts_in(&named)
    };
    match link.relayed("tern", loose).await {
        Ok(Response::Started(started)) => assert_eq!(
            started.folder, theirs,
            "one that isn't strict begins at home"
        ),
        other => panic!("one that isn't strict starts: {other:?}"),
    }
    assert!(
        fs::symlink_metadata(theirs.join(".local")).is_err()
            && fs::symlink_metadata(dir.path().join("whole")).is_err(),
        "and nothing was made for any of them"
    );
}

// The link case above lays its link at `.local/state` alone. A link
// is refused wherever it stands on the way: at the first part below
// home, at the root the folders are made under, and as the sprout's
// own folder, each naming the link with nothing made where it leads.
#[tokio::test]
async fn a_link_at_any_part_of_the_way_refuses_the_start_naming_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let named = own("0badcafe");
    for (case, at) in [
        ("first", PathBuf::from(".local")),
        ("root", PathBuf::from(".local/state/mycelium-sprouts")),
        ("own", named.clone()),
    ] {
        let apart = dir.path().join(case);
        fs::create_dir_all(&apart).expect("made");
        let (link, theirs) = skiff_launching_as(&apart, this_account());
        let elsewhere = apart.join("elsewhere");
        fs::create_dir_all(&elsewhere).expect("where the link leads");
        let linked = theirs.join(&at);
        fs::create_dir_all(linked.parent().expect("above it")).expect("made");
        std::os::unix::fs::symlink(&elsewhere, &linked).expect("a link on the way");
        match link.relayed("tern", sprouts_in(&named)).await {
            Err(why) => assert!(
                why.ends_with(&format!(
                    "{} is a link, and nothing is made through one",
                    linked.display()
                )) && began_nothing_here(&why, "skiff", Some(&named)),
                "a link at {at:?} is named: {why}"
            ),
            other => panic!("a link at {at:?} refuses it: {other:?}"),
        }
        assert_eq!(
            fs::read_dir(&elsewhere).expect("read").count(),
            0,
            "and nothing is made where the link at {at:?} leads"
        );
    }
}

// «Each part it made» is all the first case shows: every part there
// is the node's own making. A part that stood before the sprout is
// entered as it stands, its bits left as they were, and only what the
// node makes below it is closed to other accounts.
#[tokio::test]
async fn a_part_that_stood_before_is_entered_with_its_bits_left_as_they_were() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, theirs) = skiff_launching_as(dir.path(), this_account());
    let named = own("0badcafe");
    let stood = theirs.join(".local");
    fs::create_dir_all(&stood).expect("made");
    fs::set_permissions(&stood, fs::Permissions::from_mode(0o755)).expect("opened wider");
    match link.relayed("tern", sprouts_in(&named)).await {
        Ok(Response::Started(started)) => assert_eq!(started.folder, theirs.join(&named)),
        other => panic!("it starts below a part that stood: {other:?}"),
    }
    assert_eq!(
        open_to(&stood),
        0o755,
        "the part that stood keeps its bits: the node closes what it makes alone"
    );
    for made in [
        ".local/state",
        ".local/state/mycelium-sprouts",
        ".local/state/mycelium-sprouts/sprout-1796972400000-0badcafe",
    ] {
        assert_eq!(
            open_to(&theirs.join(made)),
            0o700,
            "what it made below is closed to every other account: {made}"
        );
    }
}

// A part the node may not make in refuses the start, naming the part
// and why, with nothing begun. An account that may write anywhere, as
// root, is stopped by no bits, so this case shows nothing there.
#[tokio::test]
async fn a_part_that_cant_be_made_refuses_the_start_naming_it() {
    if this_account() == 0 {
        return;
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, theirs) = skiff_launching_as(dir.path(), this_account());
    let named = own("0badcafe");
    let shut = theirs.join(".local");
    fs::create_dir_all(&shut).expect("made");
    fs::set_permissions(&shut, fs::Permissions::from_mode(0o500)).expect("shut to writes");
    let answered = link.relayed("tern", sprouts_in(&named)).await;
    fs::set_permissions(&shut, fs::Permissions::from_mode(0o700)).expect("opened again");
    match answered {
        Err(why) => assert!(
            why.contains(&format!(
                "{}, which it makes for work with no repository: {} can't be made: ",
                theirs.join(&named).display(),
                shut.join("state").display()
            )) && began_nothing_here(&why, "skiff", Some(&named)),
            "it names the part it couldn't make: {why}"
        ),
        other => panic!("a part that can't be made refuses it: {other:?}"),
    }
    assert_eq!(
        fs::read_dir(&shut).expect("read").count(),
        0,
        "and nothing was made"
    );
}

// Where the launcher runs the start as another account, the node
// makes nothing, and names the folder only where it stands already,
// as one that account's own session made: the start then names it to
// the launcher as asked, rather than naming none.
#[tokio::test]
async fn a_folder_that_stands_is_named_where_its_launcher_runs_it_as_another_account() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, theirs) = skiff_launching_as(dir.path(), another_account());
    let named = own("0badcafe");
    fs::create_dir_all(theirs.join(&named)).expect("it stands");
    let wider = open_to(&theirs.join(".local"));
    match link.relayed("tern", sprouts_in(&named)).await {
        Ok(Response::Started(started)) => assert_eq!(
            started.folder,
            theirs.join(&named),
            "in the folder that stands, named as asked"
        ),
        other => panic!("a sprout whose folder stands starts on a room: {other:?}"),
    }
    assert_eq!(
        open_to(&theirs.join(".local")),
        wider,
        "and the node changes nothing on the way there"
    );
}

// Sprouts' folders were once to be made within the node's own
// records, at `.local/state/mycelium/sprouts`. No build makes that
// root: a start naming it is refused as a folder the machine hasn't,
// and the records' folder is left unmade. Should this red, a build
// makes folders within what the node trusts.
#[tokio::test]
async fn no_folder_is_made_within_the_nodes_own_records() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, theirs) = skiff_launching_as(dir.path(), this_account());
    let within = PathBuf::from(".local/state/mycelium/sprouts/sprout-1796972400000-0badcafe");
    match link.relayed("tern", sprouts_in(&within)).await {
        Err(why) => assert!(
            start::lacks_folder(&why, "skiff", &within),
            "the root within the node's records is refused as a folder it hasn't: {why}"
        ),
        started => panic!("the root within the node's records is refused: {started:?}"),
    }
    assert!(
        fs::symlink_metadata(theirs.join(".local")).is_err(),
        "and nothing is made on the way to it"
    );
}

/// Takes away what the holder's stand-in in `dir` was told last, so
/// what it is told next is read alone.
fn told_nothing(dir: &Path) {
    let _ = fs::remove_file(dir.join("given"));
}

/// The folder the holder's stand-in in `dir` was told its start
/// begins in.
fn begun_in(dir: &Path) -> PathBuf {
    let told = fs::read_to_string(dir.join("given")).expect("its words");
    let mut words = told.lines().skip_while(|word| *word != "--folder");
    PathBuf::from(words.nth(1).expect("the folder it begins in"))
}

// A node that sends on the word for no repository where a zone goes
// has the machine that takes it hand the word to its cut, which looks
// for a zone so named for minutes before the asker hears a thing. The
// machine a start lands on takes the word alone, in any case, as
// no zone: it cuts nothing and begins the start in a folder of its
// own, as one asked for no repository begins, and the node placing it
// would rather no machine that cuts trees for it. A zone whose path
// only ends in the word is a zone still, and is cut for.
#[tokio::test]
async fn a_zone_that_is_the_word_for_none_is_cut_for_by_nobody_and_begins_in_its_own_folder() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, theirs) = skiff_launching_as(dir.path(), this_account());
    let cut = dir.path().join("cut");
    let mut said = crate::declared::read(&link.declared).expect("it declares");
    said.trees = Some(crate::declared::Trees::cut_by(cut.clone()));
    fs::write(&link.declared, serde_json::to_vec(&said).expect("JSON")).expect("written");
    let zoned = |zone: &str| Start {
        zone: Some(PathBuf::from(zone)),
        strict: true,
        command: sprout::command("hello", None),
        ..unfenced_pi(vec![Need::Machine("skiff".to_owned())], None)
    };
    let given = || fs::read_to_string(dir.path().join("given")).expect("its words");
    let cut = cut.display().to_string();
    let root = theirs.join(sprout::OWN_ROOT);

    for (nth, word) in ["none", "None", "NONE"].into_iter().enumerate() {
        assert!(
            !rather_a_cutter(&zoned(word)),
            "a start zoned {word} would rather go to a machine that cuts trees"
        );
        told_nothing(dir.path());
        let began = link.relayed("tern", zoned(word)).await;
        assert!(
            matches!(began, Ok(Response::Started(_))),
            "a start zoned {word} begins nothing: {began:?}"
        );
        assert!(
            !given().contains(&cut),
            "zoned {word}, its holder is told to run the cut: {}",
            given()
        );
        let folder = begun_in(dir.path());
        let named = folder.strip_prefix(&theirs).ok();
        assert!(
            named.and_then(sprout::own_id).is_some() && folder.is_dir(),
            "zoned {word}, it begins in {}, which is no sprout's own folder made under {}",
            folder.display(),
            root.display()
        );
        assert_eq!(
            fs::read_dir(&root).expect("the root is made").count(),
            nth + 1,
            "zoned {word}, it is given no folder of its own apart from the starts before it"
        );
    }

    assert!(
        rather_a_cutter(&zoned("areas/none")),
        "a start zoned areas/none would no longer rather go to a machine that cuts trees"
    );
    told_nothing(dir.path());
    let began = link.relayed("tern", zoned("areas/none")).await;
    assert!(
        matches!(began, Ok(Response::Started(_))),
        "a start zoned areas/none begins nothing: {began:?}"
    );
    assert!(
        given().contains(&cut) && given().contains("areas/none"),
        "a zone whose path ends in the word isn't cut for: {}",
        given()
    );
    assert_eq!(
        fs::read_dir(&root).expect("the root stands").count(),
        3,
        "a zone whose path ends in the word is given a folder of its own"
    );
}

// The word is no zone for a start that isn't strict either, which no
// folder is made for: it begins in its sessions' home, as one naming
// no zone and no folder does, with nothing cut. And where the start
// names a folder beside the word, that folder is where it begins.
// Neither is given a folder to name, so the log says of neither that
// it named one the machine hasn't.
#[tokio::test]
async fn the_word_for_none_as_a_zone_names_no_folder_where_one_is_named_or_none_is_owed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, theirs) = skiff_launching_as(dir.path(), this_account());
    fs::create_dir_all(theirs.join("notes")).expect("a folder in the sessions' home");
    let cut = dir.path().join("cut");
    let mut said = crate::declared::read(&link.declared).expect("it declares");
    said.trees = Some(crate::declared::Trees::cut_by(cut.clone()));
    fs::write(&link.declared, serde_json::to_vec(&said).expect("JSON")).expect("written");
    let cut = cut.display().to_string();
    let given = || fs::read_to_string(dir.path().join("given")).expect("its words");
    let first = Path::new(sprout::OWN_ROOT).iter().next();
    let first = theirs.join(first.expect("the root's first part"));
    for (strict, folder, begins) in [
        (false, None, theirs.clone()),
        (true, Some("notes"), theirs.join("notes")),
    ] {
        let asked = Start {
            zone: Some(PathBuf::from("none")),
            strict,
            command: sprout::command("hello", None),
            ..unfenced_pi(vec![Need::Machine("skiff".to_owned())], folder)
        };
        told_nothing(dir.path());
        let before = crate::lines::said().len();
        let began = link.relayed("tern", asked).await;
        assert!(
            matches!(began, Ok(Response::Started(_))),
            "zoned none, strict {strict}, naming {folder:?}, it begins nothing: {began:?}"
        );
        let logged = crate::lines::said();
        assert!(
            !(logged[before..].iter()).any(|line| line.contains("has no folder")),
            "strict {strict}, naming {folder:?}, the log says skiff hasn't a folder it names: {:?}",
            &logged[before..]
        );
        assert!(
            !given().contains(&cut),
            "strict {strict}, naming {folder:?}, its holder is told to run the cut: {}",
            given()
        );
        assert_eq!(
            begun_in(dir.path()),
            begins,
            "strict {strict}, naming {folder:?}, it begins elsewhere than it would with no zone"
        );
        assert!(
            fs::symlink_metadata(&first).is_err(),
            "strict {strict}, naming {folder:?}, a folder of its own is made for it"
        );
    }
}
