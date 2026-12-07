//! A room's own no to a build passed to it.
//!
//! A build asked to go onward reaches every room in its reach, and a
//! room that must not restart, one a person watches, can't be left to
//! whoever asked. A mark beside its link says so: while it stands the
//! room takes no build a room beside it passes on, and looks at none.
//! What is asked of it by name, by the machine that made it or at its
//! own socket, it takes as ever.

use super::*;

/// The mark beside `given`'s link, laid.
fn marked(given: &Given) -> PathBuf {
    std::fs::create_dir_all(&given.links).expect("its links");
    let mark = given.links.join("mycelium.stays");
    std::fs::write(&mark, "").expect("the mark is laid");
    mark
}

#[tokio::test]
async fn a_room_marked_to_stay_takes_no_build_passed_to_it() {
    let tern = stood();
    let path = tern.build("ggg-mycelium", true);
    let mark = marked(&tern.given);
    let asked = tern.asked_of_nix();

    let said = passed_here(&tern.given, &mycelium_at(&path)).await;
    assert_eq!(
        said,
        Err(format!(
            "{} is passed on and not taken: {} stands, and keeps this room on the build it \
             runs until one is asked of it by name",
            path.display(),
            mark.display()
        ))
    );
    assert_eq!(
        tern.restarts.load(Ordering::SeqCst),
        0,
        "it restarts on none"
    );
    assert_eq!(tern.asked_of_nix(), asked, "nix is asked nothing of it");
    assert_eq!(tern.fact(), None, "and no `taken` fact is kept");

    // The same build, asked by name, is taken as ever: the mark holds
    // only what a room beside passes on.
    let taken = here(&tern.given, &mycelium_at(&path))
        .await
        .expect("a take by name is taken");
    assert_eq!(taken["ended"], "restarting");
    assert_eq!(tern.restarts.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_room_marked_to_stay_still_says_the_build_it_has_on_trial() {
    let tern = stood();
    let path = tern.build("ggg-mycelium", true);
    marked(&tern.given);
    here(&tern.given, &mycelium_at(&path))
        .await
        .expect("asked by name, it is taken");

    // Refused, the room that passed it would go on to the next while
    // this one's trial may yet fail; answered, it waits.
    let said = passed_here(&tern.given, &mycelium_at(&path))
        .await
        .expect("it is answered, and not refused");
    assert_eq!(said["ended"], "on trial");
    assert_eq!(tern.restarts.load(Ordering::SeqCst), 1, "no more");
}

#[test]
fn a_stay_that_cant_be_read_for_what_it_is_holds_too() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let links = dir.path().join("links");
    std::fs::create_dir(&links).expect("its links");
    let mark = links.join("mycelium.stays");
    assert_eq!(passed::stays(&links), None, "no mark holds nothing");

    let unread = format!(
        "{} stands, as no file: a hold that can't be read for what it is holds",
        mark.display()
    );
    std::fs::create_dir(&mark).expect("a folder stands as the mark");
    assert_eq!(passed::stays(&links), Some(unread.clone()), "a folder");
    std::fs::remove_dir(&mark).expect("it is taken away");
    std::os::unix::fs::symlink("nowhere", &mark).expect("a link stands as the mark");
    assert_eq!(
        passed::stays(&links),
        Some(unread),
        "a link, whatever it names"
    );

    // A folder of links that is no folder: the mark can't be looked at.
    let file = dir.path().join("file");
    std::fs::write(&file, "").expect("a file");
    let held = passed::stays(&file).expect("what can't be looked at holds");
    let opens = format!(
        "{} can't be looked at, and a hold that can't be read holds: ",
        file.join("mycelium.stays").display()
    );
    assert!(held.starts_with(&opens), "it says why: {held}");
}
