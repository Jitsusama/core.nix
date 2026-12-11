//! A sprout asked for no repository, as the node it lands on begins
//! it: in a folder of its own that the node makes, named by the
//! sprout's id beside mycelium's state in its sessions' home, each part
//! it makes closed to other accounts; refused, with nothing made,
//! where a part of the way is a link or no folder; and begun in its
//! sessions' home, with nothing made, where its launcher runs it as
//! another account than the node's, as a room's does.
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

/// An account that is neither this process's nor one the machine's
/// records hold, so nothing is known of what it may enter.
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

// A room's node runs as one account and its sessions as another, whose
// home the node can't write, and the room's launcher begins each
// session with no tree in that home whatever folder it names. So there
// nothing is made and the sprout begins in that home, as every start
// with no tree does there, rather than being refused a folder no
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
