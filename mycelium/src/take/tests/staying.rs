//! A room's own no to a build passed to it.
//!
//! A build asked to go onward reaches every room in its reach, and a
//! room that must not restart, one a person watches, can't be left to
//! whoever asked. A mark beside its link says so: while it stands the
//! room takes no build a room beside it passes on, and looks at none.
//! What the machine that made it asks of it, or its own socket, it
//! takes as ever.

use super::*;

/// The mark beside `given`'s link, laid.
fn marked(given: &Given) -> PathBuf {
    std::fs::create_dir_all(&given.links).expect("its links");
    let mark = given.links.join("mycelium.stays");
    std::fs::write(&mark, "").expect("the mark is laid");
    mark
}

/// Has `tern` run the build `ran` by its link, taken last, with the
/// build `older` held as the one before it, as a room that took a
/// build stands. Answers what its link and nix's two roots name.
fn taken_before(tern: &mut Stood, ran: &Path, older: &Path) -> [Option<PathBuf>; 3] {
    tern.given.runs = ran.join("bin/mycelium");
    let named = [
        (pointed::LINK, ran),
        (pointed::TAKEN, ran),
        (pointed::BEFORE, older),
    ];
    for (name, build) in named {
        std::os::unix::fs::symlink(build, tern.links().join(name)).expect("it is laid");
    }
    names(tern)
}

/// What `tern`'s link and nix's two roots beside it name.
fn names(tern: &Stood) -> [Option<PathBuf>; 3] {
    [pointed::LINK, pointed::TAKEN, pointed::BEFORE]
        .map(|name| std::fs::read_link(tern.links().join(name)).ok())
}

#[tokio::test]
async fn a_machine_marked_to_stay_takes_no_build_passed_to_it() {
    let tern = stood();
    let path = tern.build("ggg-mycelium", true);
    let mark = marked(&tern.given);
    let asked = tern.asked_of_nix();

    let said = passed_here(&tern.given, &mycelium_at(&path)).await;
    assert_eq!(
        said,
        Err(format!(
            "{} is passed on and not taken: {} stands, and keeps tern on the build it \
             runs until its maker or its own socket asks one of it",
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

    // The same build, asked at its own socket, is taken as ever: the
    // mark holds only what a room beside passes on or asks.
    let taken = here(&tern.given, &mycelium_at(&path))
        .await
        .expect("a take at its own socket is taken");
    assert_eq!(taken["ended"], "restarting");
    assert_eq!(tern.restarts.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_machine_marked_to_stay_still_says_the_build_it_has_on_trial() {
    let tern = stood();
    let path = tern.build("ggg-mycelium", true);
    marked(&tern.given);
    here(&tern.given, &mycelium_at(&path))
        .await
        .expect("asked at its own socket, it is taken");

    // Refused, the room that passed it would go on to the next while
    // this one's trial may yet fail; answered, it waits.
    let said = passed_here(&tern.given, &mycelium_at(&path))
        .await
        .expect("it is answered, and not refused");
    assert_eq!(said["ended"], "on trial");
    assert_eq!(tern.restarts.load(Ordering::SeqCst), 1, "no more");

    // Another build passed meanwhile is held by the trial, which says
    // so in its own words: whoever asks again then meets the mark.
    let other = tern.build("hhh-mycelium", true);
    let held = passed_here(&tern.given, &mycelium_at(&other))
        .await
        .expect_err("a trial holds it off");
    assert!(held.contains("hasn't proved itself yet"), "{held}");
}

// Our council 000132, 7 December 2026: the mark was read at each take,
// and nothing showed a refusal leaves the room as it found it.
#[tokio::test]
async fn a_mark_lifted_lets_the_next_build_passed_on_in() {
    let tern = stood();
    let path = tern.build("ggg-mycelium", true);
    let mark = marked(&tern.given);
    let held = passed_here(&tern.given, &mycelium_at(&path))
        .await
        .expect_err("held while the mark stands");
    let by_the_mark = format!("{} is passed on and not taken: ", path.display());
    assert!(
        held.starts_with(&by_the_mark),
        "and by nothing else: {held}"
    );

    std::fs::remove_file(&mark).expect("the mark is lifted");
    let taken = passed_here(&tern.given, &mycelium_at(&path))
        .await
        .expect("the refusal left nothing that holds the next");
    assert_eq!(taken["ended"], "restarting");
}

// The same council: a mark that is no file was read by `stays` alone,
// and by no take.
#[tokio::test]
async fn a_mark_that_is_no_file_holds_a_build_passed_on_too() {
    let tern = stood();
    let path = tern.build("ggg-mycelium", true);
    let mark = tern.links().join("mycelium.stays");
    std::fs::create_dir(&mark).expect("a folder stands as the mark");

    let said = passed_here(&tern.given, &mycelium_at(&path)).await;
    assert_eq!(
        said,
        Err(format!(
            "{} is passed on and not taken: {} stands, as no file: a hold that can't be read \
             for what it is holds",
            path.display(),
            mark.display()
        ))
    );
    assert_eq!(tern.restarts.load(Ordering::SeqCst), 0);
}

// Our council 000134, 7 December 2026: the mark holds a take of either
// kind, and only a build of mycelium was shown held.
#[tokio::test]
async fn a_machine_marked_to_stay_takes_no_harness_passed_to_it() {
    let tern = stood();
    let take = Take {
        kind: Kind::Harness,
        path: tern.path("ggg-harness"),
        onward: Onward::No,
        named: false,
    };
    let mark = marked(&tern.given);
    let asked = tern.asked_of_nix();

    let said = passed_here(&tern.given, &take).await;
    assert_eq!(
        said,
        Err(format!(
            "{} is passed on and not taken: {} stands, and keeps tern on the build it \
             runs until its maker or its own socket asks one of it",
            take.path.display(),
            mark.display()
        ))
    );
    assert_eq!(tern.asked_of_nix(), asked, "nix is asked nothing of it");
    assert_eq!(tern.fact(), None, "and no `taken` fact is kept");
}

#[test]
fn a_stay_that_cant_be_read_for_what_it_is_holds_too() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let links = dir.path().join("links");
    std::fs::create_dir(&links).expect("its links");
    let mark = links.join("mycelium.stays");
    assert_eq!(passed::stays(&links, "tern"), None, "no mark holds nothing");

    let unread = format!(
        "{} stands, as no file: a hold that can't be read for what it is holds",
        mark.display()
    );
    std::fs::create_dir(&mark).expect("a folder stands as the mark");
    assert_eq!(
        passed::stays(&links, "tern"),
        Some(unread.clone()),
        "a folder"
    );
    std::fs::remove_dir(&mark).expect("it is taken away");
    std::os::unix::fs::symlink("nowhere", &mark).expect("a link stands as the mark");
    assert_eq!(
        passed::stays(&links, "tern"),
        Some(unread),
        "a link, whatever it names"
    );

    // A folder of links that is no folder: the mark can't be looked at.
    let file = dir.path().join("file");
    std::fs::write(&file, "").expect("a file");
    let held = passed::stays(&file, "tern").expect("what can't be looked at holds");
    let opens = format!(
        "{} can't be looked at, and a hold that can't be read holds: ",
        file.join("mycelium.stays").display()
    );
    assert!(held.starts_with(&opens), "it says why: {held}");
}

/// Waits until the nix of the take `taking` is at work on a path it
/// is slow over, fetching one that names `slow` or holding one that
/// names `tardy`: its stand-in reads the fifo at `held`, which opens
/// to write only once something reads it. Answers the fifo, opened,
/// whose letting go lets nix end. A take that ends before its nix
/// gets there fails here, where waiting on the fifo alone would hang.
async fn fetching<T>(held: &Path, taking: &tokio::task::JoinHandle<T>) -> rustix::fd::OwnedFd {
    use rustix::fs::{Mode, OFlags};
    loop {
        // Closed in whatever another test forks meanwhile, which would
        // else hold the fetch open past this one's letting go.
        let flags = OFlags::WRONLY | OFlags::NONBLOCK | OFlags::CLOEXEC;
        match rustix::fs::open(held, flags, Mode::empty()) {
            Ok(opened) => return opened,
            Err(rustix::io::Errno::NXIO) => {}
            Err(error) => panic!("the fifo isn't opened: {error}"),
        }
        assert!(!taking.is_finished(), "the take ended before it fetched");
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
}

/// How long a take is given to end once the fifo its nix reads is let
/// go: long, so a machine kept busy fails no take that would end.
const ENDS_WITHIN: Duration = Duration::from_secs(60);

/// What the take `taking` ends as once the fifo at `held` is let go.
/// A take that set its nix on a slow path again would find the fifo
/// held open to write by nothing and wait on it for good: it fails
/// here inside [`ENDS_WITHIN`], where waiting on the take alone would
/// hang. Its nix is let go as the case fails, so no reader of the
/// fifo outlives the case.
async fn ends<T>(held: &Path, taking: tokio::task::JoinHandle<T>) -> T {
    use rustix::fs::{Mode, OFlags};
    let Ok(ended) = tokio::time::timeout(ENDS_WITHIN, taking).await else {
        // Both ends opened at once wait on nobody, and the name is
        // taken away before they close, so nothing opens it after.
        let both = OFlags::RDWR | OFlags::NONBLOCK | OFlags::CLOEXEC;
        let freed = rustix::fs::open(held, both, Mode::empty());
        let _ = std::fs::remove_file(held);
        drop(freed);
        panic!(
            "the take hadn't ended {} s after its fifo was let go: it waits on something, as a \
             nix set to read the fifo again with nothing holding it would",
            ENDS_WITHIN.as_secs()
        );
    };
    ended.expect("the take ends")
}

// Our council 000132, 7 December 2026: the mark was read once, before
// the fetch. It is laid by whoever hears that a build is going round,
// which may be while this room fetches it, and a fetch takes minutes.
// And our council 000134: read again only after another build of the
// room's revision was answered, a mark laid meanwhile was said in the
// words of no hold.
#[tokio::test]
async fn a_mark_laid_while_a_passed_build_is_fetched_holds_it_too() {
    for revision in ["2001\n", "2000\n"] {
        let mut tern = stood();
        let ran = tern.build_at("aaa-running", true, Some("2000\n"));
        let older = tern.build_at("aaa-older", true, Some("1999\n"));
        let stood_as = taken_before(&mut tern, &ran, &older);
        let held = tern.dir.path().join("held");
        let made = std::process::Command::new("mkfifo")
            .arg(&held)
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "a fifo is made");
        let path = tern.build_at("slow-mycelium", true, Some(revision));
        let passed = || {
            let (given, take) = (tern.given.clone(), mycelium_at(&path));
            tokio::spawn(async move { passed_here(&given, &take).await })
        };

        let taking = passed();
        let fetched = fetching(&held, &taking).await;
        let mark = marked(&tern.given);
        drop(fetched);
        assert_eq!(
            ends(&held, taking).await,
            Err(format!(
                "{} is passed on and not taken: {} stands, and keeps tern on the build \
                 it runs until its maker or its own socket asks one of it; nothing held the build before it \
                 was fetched",
                path.display(),
                mark.display()
            )),
            "at revision {revision:?}"
        );
        assert_eq!(
            names(&tern),
            stood_as,
            "its link and roots name what they did"
        );
        assert_eq!(tern.restarts.load(Ordering::SeqCst), 0, "and none restarts");
        assert_eq!(tern.fact(), None, "and no `taken` fact is kept");
        assert!(
            std::fs::symlink_metadata(tern.links().join(pointed::FETCHED)).is_err(),
            "nix holds nothing apart for a build held off"
        );

        // And the refusal leaves the room as it found it: the mark
        // lifted, the same build passed on again is answered as ever.
        std::fs::remove_file(&mark).expect("the mark is lifted");
        let taking = passed();
        drop(fetching(&held, &taking).await);
        let said = ends(&held, taking).await.expect("it is answered");
        let ended = if revision == "2000\n" {
            "kept its own"
        } else {
            "restarting"
        };
        assert_eq!(said["ended"], ended, "at revision {revision:?}");
    }
}

// Our council 000135, 7 December 2026: the mark's last read came ahead
// of nix holding the build, two calls each allowed a quarter of an
// hour, so one laid in them lost to the restart. And the refusal of a
// read after the first said a mark `was laid`, which nobody knows of
// one that only can't be looked at now.
#[tokio::test]
async fn a_mark_laid_while_nix_holds_a_passed_build_holds_it_too() {
    let mut tern = stood();
    let ran = tern.build_at("aaa-running", true, Some("2000\n"));
    let older = tern.build_at("aaa-older", true, Some("1999\n"));
    let stood_as = taken_before(&mut tern, &ran, &older);
    let held = tern.dir.path().join("held");
    let made = std::process::Command::new("mkfifo")
        .arg(&held)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "a fifo is made");
    let path = tern.build_at("tardy-mycelium", true, Some("2001\n"));
    let passed = || {
        let (given, take) = (tern.given.clone(), mycelium_at(&path));
        tokio::spawn(async move { passed_here(&given, &take).await })
    };
    let taking = passed();

    let holding = fetching(&held, &taking).await;
    // Our council 000137, F8: nothing said the root of the build
    // before had moved, so its being put back rested on the order nix
    // is asked in.
    assert_eq!(
        std::fs::read_link(tern.links().join(pointed::BEFORE)).ok(),
        Some(ran.clone()),
        "the root of the build before had moved by then"
    );
    // No file, so the words are those of a hold that can't be read.
    let mark = tern.links().join("mycelium.stays");
    std::fs::create_dir(&mark).expect("the mark is laid");
    drop(holding);
    assert_eq!(
        ends(&held, taking).await,
        Err(format!(
            "{} is passed on and not taken: {} stands, as no file: a hold that can't be read \
             for what it is holds; nothing held the build before nix was asked to keep it",
            path.display(),
            mark.display()
        ))
    );
    assert_eq!(names(&tern), stood_as, "its link and roots are put back");
    // Our council 000141, F5: nothing held this refusal, the last to
    // come, to letting go of the root its build was checked by.
    assert!(
        std::fs::symlink_metadata(tern.links().join(pointed::FETCHED)).is_err(),
        "the root it was checked by is let go"
    );
    assert_eq!(tern.restarts.load(Ordering::SeqCst), 0, "and none restarts");
    // The same council, F9: a read that came after the pointing and
    // left the record of a take would refuse every take after it.
    assert_eq!(pointed::read(&tern.given.links), None, "and no take waits");

    // F3: and the room is left as it was found. The mark lifted, the
    // same build passed on again is taken, and nix holds it and the
    // build before it.
    std::fs::remove_dir(&mark).expect("the mark is lifted");
    let taking = passed();
    drop(fetching(&held, &taking).await);
    let said = ends(&held, taking).await.expect("it is answered");
    assert_eq!(said["ended"], "restarting");
    assert_eq!(
        names(&tern),
        [Some(path.clone()), Some(path.clone()), Some(ran)],
        "its link and the root of the build taken name it, the other the build it ran"
    );
}

// Our council 000137, F3: the same on a room's first passed build,
// which has no link and no root to put back, so both roots go.
#[tokio::test]
async fn a_mark_laid_while_nix_holds_a_machines_first_passed_build_leaves_none_held() {
    let tern = stood();
    let held = tern.dir.path().join("held");
    let made = std::process::Command::new("mkfifo")
        .arg(&held)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "a fifo is made");
    let path = tern.build("tardy-mycelium", true);
    let (given, take) = (tern.given.clone(), mycelium_at(&path));
    let taking = tokio::spawn(async move { passed_here(&given, &take).await });

    let holding = fetching(&held, &taking).await;
    let mark = marked(&tern.given);
    drop(holding);
    assert_eq!(
        ends(&held, taking).await,
        Err(format!(
            "{} is passed on and not taken: {} stands, and keeps tern on the build it \
             runs until its maker or its own socket asks one of it; nothing held the build before nix was \
             asked to keep it",
            path.display(),
            mark.display()
        ))
    );
    assert_eq!(names(&tern), [None, None, None], "nothing is left held");
    assert_eq!(pointed::read(&tern.given.links), None, "and no take waits");
    assert_eq!(tern.restarts.load(Ordering::SeqCst), 0, "and none restarts");
}

// The same council: there is always a last read, and a room that
// restarted with the mark standing said nothing of it, so whoever laid
// it couldn't tell a mark laid too late from one not read.
// Our council 000137, F19: it said the mark `came after` the last
// read, which nobody knows of one that only can't be looked at now,
// and read as said of the error such a mark ends in.
#[tokio::test]
async fn a_mark_laid_after_its_last_read_is_said_as_the_room_restarts() {
    let mut tern = stood();
    let path = tern.build("kkk-mycelium", true);
    let mark = tern.links().join("mycelium.stays");
    let laid = mark.clone();
    // Asked between the last read and the pointing of the link, so
    // this is the hook that gets a mark in there: a change that asks
    // it ahead of the last read has this take refused, and wants
    // another way in, not this test gone.
    tern.given.linked = Arc::new(move |_| {
        std::fs::write(&laid, "").expect("the mark is laid");
        false
    });

    let said = passed_here(&tern.given, &mycelium_at(&path))
        .await
        .expect("it is taken");
    assert_eq!(said["ended"], "restarting");
    assert_eq!(tern.restarts.load(Ordering::SeqCst), 1);
    let line = format!(
        "mycelium: took {}, and restarts on it, though {} stands, and keeps tern on the \
         build it runs until its maker or its own socket asks one of it; the read before the link was pointed \
         found none, so that holds the next build passed on and not this one",
        path.display(),
        mark.display()
    );
    assert!(
        crate::lines::said().contains(&line),
        "the log says the mark came too late: {:?}",
        crate::lines::said()
    );

    // And a take at its own socket says nothing of a mark it never
    // reads.
    let gull = stood();
    let other = gull.build("lll-mycelium", true);
    marked(&gull.given);
    here(&gull.given, &mycelium_at(&other))
        .await
        .expect("it is taken");
    let plain = format!("mycelium: took {}, and restarts on it", other.display());
    assert!(crate::lines::said().contains(&plain), "as it always did");
}

// Our council 000141, F3 and F4: the line named its read as "the last
// read of the mark", where each refusal names its read by the step it
// came before; and it was shown only of a mark that is a file, so
// nothing held it whole for one that is no file or can't be looked at.
#[test]
fn a_late_mark_is_said_as_the_room_restarts_whatever_it_stands_as() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let links = dir.path().join("links");
    std::fs::create_dir(&links).expect("its links");
    let path = Path::new("/nix/store/aaa-mycelium");
    let take = mycelium_at(path);
    let tail = "; the read before the link was pointed found none, so that holds the next \
                build passed on and not this one";

    let mark = links.join("mycelium.stays");
    std::fs::create_dir(&mark).expect("a folder stands as the mark");
    assert_eq!(
        told::restarts(&take, passed::stays(&links, "tern")),
        format!(
            "mycelium: took {}, and restarts on it, though {} stands, as no file: a hold that \
             can't be read for what it is holds{tail}",
            path.display(),
            mark.display()
        ),
        "a mark that is no file"
    );

    // A folder of links that is no folder: the mark can't be looked at.
    let file = dir.path().join("file");
    std::fs::write(&file, "").expect("a file");
    let line = told::restarts(&take, passed::stays(&file, "tern"));
    let opens = format!(
        "mycelium: took {}, and restarts on it, though {} can't be looked at, and a hold that \
         can't be read holds: ",
        path.display(),
        file.join("mycelium.stays").display()
    );
    assert!(
        line.starts_with(&opens) && line.ends_with(tail),
        "one that can't be looked at: {line}"
    );
}

// Our council 000132: a passed build the room runs already was refused
// as held, where nothing restarts for it, so the room that passed it
// read a room behind. It took it already, and says so.
#[tokio::test]
async fn a_machine_marked_to_stay_took_the_build_it_runs_already() {
    let mut tern = stood();
    let path = tern.build("jjj-mycelium", true);
    std::os::unix::fs::symlink(&path, tern.links().join(pointed::LINK)).expect("its link");
    tern.given.runs = path.join("bin/mycelium");
    let mark = marked(&tern.given);

    let said = passed_here(&tern.given, &mycelium_at(&path))
        .await
        .expect("it is answered, and not refused");
    assert_eq!(said["ended"], "took");
    assert_eq!(tern.restarts.load(Ordering::SeqCst), 0);
    assert_eq!(tern.fact(), None, "and no `taken` fact is kept");

    // Only that: a build the node runs by no link is still to point
    // at, which restarts it, so the mark holds it.
    std::fs::remove_file(tern.links().join(pointed::LINK)).expect("its link is gone");
    let said = passed_here(&tern.given, &mycelium_at(&path)).await;
    assert_eq!(
        said,
        Err(format!(
            "{} is passed on and not taken: {} stands, and keeps tern on the build it \
             runs until its maker or its own socket asks one of it",
            path.display(),
            mark.display()
        ))
    );
    assert_eq!(tern.restarts.load(Ordering::SeqCst), 0);
    assert_eq!(tern.linked(), None, "its link is pointed at nothing");
}
