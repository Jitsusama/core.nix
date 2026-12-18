//! A hypha the machine a session would land on held for a pass
//! ahead alone, let go once the pass is dropped: skiff is the
//! landing, tern the machine that asks, and a `pi-carry` the test
//! writes stands in for the harness's. Skiff holds HARBOR's hypha
//! on tern's own word as its share marks one, the ahead file of a
//! session standing in tern's own folder of the handover. The
//! letting go runs after its ask is answered, so a case waits for
//! what it comes to on the disk.

use super::super::makers::MAKER;
use super::ahead_unfollowed::{
    dropped, hours_ago, keeps, long_ago, passes_of, sessions_kept, until,
};
use super::lay_ahead_asked::{DROPS, asked_to_lay, of_harbour, skiff_landing};
use super::*;

/// The mark, in `dir`, that skiff holds HARBOR's hypha on tern's own
/// word.
fn mark(dir: &Path) -> PathBuf {
    let pair = dir.join("state/siblings").join(MAKER).join(HARBOUR);
    pair.join("on-its-word")
}

/// The ahead file of `session`, in tern's own folder of the handover
/// in HARBOR's scratch on skiff, all it keeps in `dir`.
fn ahead_file(dir: &Path, session: &str) -> PathBuf {
    let theirs = dir.join("scratch").join(HARBOUR).join("handover");
    theirs.join(MAKER).join(format!("{session}.ahead.json"))
}

/// Has skiff, all it keeps in `dir`, hold HARBOR's hypha on tern's
/// own word for the passes of `sessions` and nothing more: the mark
/// its share makes, and each session's ahead file as it crossed.
fn held_for_passes_of(dir: &Path, sessions: &[&str]) {
    let mark = mark(dir);
    fs::create_dir_all(mark.parent().expect("its folder")).expect("the two machines' folder");
    fs::write(&mark, format!("{}\n", jiff::Timestamp::now())).expect("the mark is made");
    for session in sessions {
        let file = ahead_file(dir, session);
        fs::create_dir_all(file.parent().expect("its folder")).expect("tern's own folder");
        fs::write(file, br#"{"ahead":1,"scratch":{"parts":[]}}"#).expect("an ahead file");
    }
}

/// An ask that the landing of `session` on HARBOR's hypha be
/// dropped.
fn drops(session: &str) -> Value {
    let mut drops = of_harbour("fence");
    drops["session"] = json!(session);
    drops["drop"] = json!(true);
    drops
}

// The harm, read from the counts the share keeps: a machine that
// takes a pass ahead of a hypha it holds nothing of holds the hypha
// on the sending machine's own word, one of 32 it holds so, and a
// pass dropped left it held for good, since nothing asked the share
// to let it go. The node that drops a pass asks, once the drop is
// answered. It asks only where its book keeps no other session's
// pass of that hypha from that machine, since the share takes each
// ahead file there with the hold: here a second session's pass is
// kept, so the first drop lets nothing go, and the drop of the
// second does.
#[tokio::test]
async fn a_hypha_held_for_a_pass_alone_is_let_go_once_its_last_pass_is_dropped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_landing(dir.path(), DROPS);
    held_for_passes_of(dir.path(), &["s-harbour", "s-gull"]);
    let (lately, long_ago) = (hours_ago(1), long_ago());
    let kept = [
        passes_of("s-harbour", &lately, &lately),
        passes_of("s-gull", &lately, &lately),
        passes_of("s-heron", &long_ago, &long_ago),
    ];
    keeps(dir.path(), &kept);
    assert_eq!(
        asked_to_lay(&machine, drops("s-harbour")).await,
        Ok(dropped()),
        "the landing is dropped as asked"
    );
    // The pass nobody followed is taken away after the letting go
    // of this drop was weighed, so once it is gone both have run.
    let alone = || sessions_kept(dir.path()) == ["s-gull"];
    until(dir.path(), "the book keeps the second pass alone", alone).await;
    assert!(
        mark(dir.path()).is_file() && ahead_file(dir.path(), "s-gull").is_file(),
        "a pass of that hypha and machine is kept, so the hypha is held and its ahead file \
         stands"
    );

    assert_eq!(
        asked_to_lay(&machine, drops("s-gull")).await,
        Ok(dropped()),
        "the second landing is dropped as asked"
    );
    let let_go = || !mark(dir.path()).exists();
    until(dir.path(), "the hypha is let go", let_go).await;
    assert!(
        !ahead_file(dir.path(), "s-gull").exists() && !ahead_file(dir.path(), "s-harbour").exists(),
        "the ahead files go with the hold"
    );
}

// A pass the node takes away by itself, which no session followed
// and no ask named for a day, is dropped as one a machine asks
// dropped is, and leaves the same hold behind: the node lets the
// hypha go after its own drop too.
#[tokio::test]
async fn a_hypha_held_for_a_pass_the_node_took_away_is_let_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_landing(dir.path(), DROPS);
    held_for_passes_of(dir.path(), &["s-harbour", "s-gull"]);
    let (lately, long_ago) = (hours_ago(1), long_ago());
    let kept = [
        passes_of("s-harbour", &lately, &lately),
        passes_of("s-gull", &long_ago, &long_ago),
    ];
    keeps(dir.path(), &kept);
    assert_eq!(
        asked_to_lay(&machine, drops("s-harbour")).await,
        Ok(dropped()),
        "the landing is dropped as asked, a pass nobody followed being kept beside it"
    );
    let let_go = || !mark(dir.path()).exists();
    until(dir.path(), "the hypha is let go", let_go).await;
    assert_eq!(
        sessions_kept(dir.path()),
        Vec::<String>::new(),
        "the pass nobody followed was taken away first, and the book keeps none"
    );
}

// The share lets a hypha go only where nothing but the pass stands
// of it here, and says what else does for the log alone. The node
// says it there, and the hold stands: here the hypha's scratch
// holds a file no pass laid.
#[tokio::test]
async fn a_hypha_the_share_holds_more_of_stays_held_and_the_log_says_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_landing(dir.path(), DROPS);
    held_for_passes_of(dir.path(), &["s-harbour"]);
    let notes = dir.path().join("scratch").join(HARBOUR).join("notes.md");
    fs::write(notes, "a session's own\n").expect("a file no pass laid");
    let lately = hours_ago(1);
    keeps(dir.path(), &[passes_of("s-harbour", &lately, &lately)]);
    assert_eq!(
        asked_to_lay(&machine, drops("s-harbour")).await,
        Ok(dropped()),
        "the landing is dropped as asked"
    );
    let said = || !crate::lines::said_holding("own word still").is_empty();
    until(dir.path(), "the log says why the hypha stays held", said).await;
    assert_eq!(
        crate::lines::said_holding("own word still"),
        [format!(
            "carry: {HARBOUR} is held on tern's own word still: this machine holds more in \
             that hypha's scratch than a pass's ahead files"
        )],
        "the log says what the share said, once"
    );
    assert!(
        mark(dir.path()).is_file() && ahead_file(dir.path(), "s-harbour").is_file(),
        "and the hypha is held as it was, its ahead file standing"
    );
}
