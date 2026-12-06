//! What an answering end does with what it finds as it lays its
//! mark: it holds the laying while it takes, and makes the lock its
//! account's alone to open; what stands where the lock goes holds no
//! end; a folder of the account's alone is passed over, and its
//! first closed opening is still to come, in the end's own store
//! too; a folder it can't open as one is marked as taken with
//! nothing taken, and a fault that may pass marks nothing; and an
//! end that faults has opened only what it reached.

use super::*;

/// Lets its owner alone write the folder `path`, or its group too.
fn shared(path: &Path, shared: bool) {
    let mode = if shared { 0o770 } else { 0o755 };
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("its mode");
}

/// Has an end answer over two hundred lines an end from before
/// relayed, trying the lock all the while: how often the test
/// looked while a taking was marked and no mark stood, and how
/// often it had the lock then.
fn looks_while_an_end_takes(mesh: &Path, claims: &Path) -> (usize, usize) {
    use std::sync::atomic::{AtomicBool, Ordering};
    for line in 0..200 {
        relayed(&mesh.join("messages"), &format!("h{line}"));
    }
    let ended = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let answering = scope.spawn(|| {
            let (_end, laid) = end_serves(mesh, claims);
            ended.store(true, Ordering::Relaxed);
            laid
        });
        let marked = || claims.join(MARK).exists();
        let (mut looked, mut free) = (0, 0);
        while !ended.load(Ordering::Relaxed) {
            let taking = claims.join("messages.first-closed").exists() && !marked();
            let Some(laying) = (taking.then(|| fs::File::open(claims.join(LOCK)).ok())).flatten()
            else {
                std::thread::yield_now();
                continue;
            };
            let had = laying.try_lock().is_ok();
            // Looked while a taking was marked and no mark stood yet.
            if !marked() {
                looked += 1;
                free += usize::from(had);
            }
        }
        let laid = answering.join().expect("the end answers");
        laid.expect("it lays its mark");
        (looked, free)
    })
}

/// The end that takes holds the laying while it takes: whenever a
/// taking is marked and no mark stands, nobody else can have it. An
/// end can run ahead of every look, so the test tries again until
/// one lands while it takes, and says so where none does. The lock
/// is the account's alone to open, since an account that may open a
/// file may hold its lock.
#[test]
fn an_end_holds_the_laying_while_it_takes() {
    for _ in 0..20 {
        let (_dir, mesh, claims) = unmarked();
        let (looked, free) = looks_while_an_end_takes(&mesh, &claims);
        assert_eq!(free, 0, "the laying was never free while it took");
        if looked > 0 {
            let lock = mode_of(&claims.join(LOCK));
            assert_eq!(lock, 0o600, "and the lock is its alone to open");
            return;
        }
    }
    panic!("no look landed while an end was taking");
}

/// A lock that stands looser than this build makes it, as one made
/// under another mask, is made the account's alone to open as an
/// end takes it.
#[test]
fn an_end_makes_a_lock_that_stands_its_accounts_alone_to_open() {
    let (_dir, mesh, claims) = unmarked();
    fs::write(claims.join(LOCK), "").expect("a lock from before");
    fs::set_permissions(claims.join(LOCK), fs::Permissions::from_mode(0o666)).expect("loose");
    end_answers(&mesh, &claims).expect("an end answers");
    assert!(claims.join(MARK).is_file(), "it lays its mark");
    let lock = mode_of(&claims.join(LOCK));
    assert_eq!(lock, 0o600, "and the lock is its alone to open");
}

/// What an end that answers says of its mark, given a second to
/// wait for the lock: none where it hasn't answered five seconds
/// on, as an end held by what stands where its lock goes.
fn end_returns(mesh: &Path, claims: &Path) -> Option<std::io::Result<()>> {
    let (says, said) = std::sync::mpsc::channel();
    let (mesh, claims) = (mesh.to_owned(), claims.to_owned());
    std::thread::spawn(move || {
        let (_end, laid) = end_waits(&mesh, &claims, std::time::Duration::from_secs(1));
        let _ = says.send(laid);
    });
    said.recv_timeout(std::time::Duration::from_secs(5)).ok()
}

/// What stands where the lock goes holds no end: a FIFO there is
/// never waited on for a reader, one with a reader is no plain file,
/// and a link is never followed, so the end makes no file where it
/// points. Each way it lays no mark, names the lock, and serves as
/// it is.
#[test]
fn a_lock_that_is_no_plain_file_holds_no_end_and_lays_no_mark() {
    use rustix::fs::{Mode, OFlags};
    let (dir, mesh, claims) = unmarked();
    let made = std::process::Command::new("mkfifo")
        .arg(claims.join(LOCK))
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "the FIFO is made");
    let laid = end_returns(&mesh, &claims).expect("no FIFO holds it");
    let why = laid.expect_err("a FIFO is no lock").to_string();
    assert!(why.contains(LOCK), "{why}");
    let flags = OFlags::RDONLY | OFlags::NONBLOCK;
    let reader = rustix::fs::open(claims.join(LOCK), flags, Mode::empty());
    let reader = reader.expect("a reader of the FIFO");
    let laid = end_returns(&mesh, &claims).expect("nor one with a reader");
    let why = laid.expect_err("a FIFO is no lock").to_string();
    assert!(why.contains("is no plain file"), "{why}");
    drop(reader);
    assert!(!claims.join(MARK).exists(), "so no mark is laid");
    fs::remove_file(claims.join(LOCK)).expect("the FIFO goes");
    let elsewhere = dir.path().join("elsewhere");
    std::os::unix::fs::symlink(&elsewhere, claims.join(LOCK)).expect("a link");
    let laid = end_returns(&mesh, &claims).expect("no link holds it");
    let why = laid.expect_err("a link is no lock").to_string();
    assert!(why.contains(LOCK), "{why}");
    assert!(!elsewhere.exists(), "and nothing is made where it points");
    assert!(!claims.join(MARK).exists(), "so no mark is laid");
}

/// A folder that is the account's alone holds nothing to take: an
/// end that answers over such folders lays its mark and marks no
/// taking, so where one is given to others later its first closed
/// opening takes what stands then, the end's own store's too.
#[test]
fn an_end_over_folders_of_the_accounts_alone_lays_its_mark() {
    let (_dir, mesh, claims) = unmarked();
    let messages = mesh.join("messages");
    fs::create_dir_all(mesh.join("leases")).expect("the folder");
    for own in ["messages", "presence", "leases"] {
        shared(&mesh.join(own), false);
    }
    let (end, laid) = end_serves(&mesh, &claims);
    laid.expect("with nothing to take");
    assert!(claims.join(MARK).is_file(), "it lays the mark");
    for kind in ["messages", "presence", "leases"] {
        let taking = claims.join(format!("{kind}.first-closed"));
        assert!(!taking.exists(), "{kind}: nothing is marked as taken");
    }
    shared(&messages, true);
    let (id, said) = relayed(&messages, "o1");
    assert_eq!(end.message(&id), Some(said), "its first closing takes");
    let taking = marker(&claims, "messages.first-closed");
    assert!(taking.get("done").is_some(), "and marks that it did");
}

/// A marker an end before left of a folder that is the account's
/// alone now says nothing of its next closing: the end that passes
/// the folder over takes the marker away, so the first closed
/// opening takes what the account wrote since. What the marker said
/// of other accounts' files, that they were judged, stands under a
/// marker of its own, so nothing of theirs is taken as it stands.
#[test]
fn an_end_takes_away_the_marker_of_a_folder_that_is_the_accounts_alone_now() {
    let (_dir, mesh, claims) = unmarked();
    let messages = mesh.join("messages");
    let done = json!({"began": now(), "done": now()});
    fs::write(claims.join("messages.first-closed"), done.to_string()).expect("taken before");
    shared(&messages, false);
    let (end, laid) = end_serves(&mesh, &claims);
    laid.expect("with nothing to take there");
    assert!(claims.join(MARK).is_file(), "it lays the mark");
    let taking = claims.join("messages.first-closed");
    assert!(!taking.exists(), "the marker from before goes");
    // The whole line, since core reads the node's log by its words.
    let told = lines_saying(
        "the message folder is this node's account's alone to write in now, so the marker an \
         end before left of a taking of it is taken away: its first closed opening takes \
         what stands then",
    );
    assert_eq!(told, 1, "and the log says so");
    let judged = marker(&claims, "messages.first-judged");
    assert!(
        judged.get("done").is_some(),
        "what it said of theirs stands"
    );
    shared(&messages, true);
    let (id, said) = relayed(&messages, "p1");
    let forged = sent_by("TERN0001", 3_000, "p2");
    let words = says(&forged, "TERN0001", "as a cell held nowhere here");
    lay(&messages, &forged, &words, true);
    assert_eq!(end.message(&id), Some(said), "its first closing takes");
    assert_eq!(end.message(&forged), None, "and nothing of theirs");
    assert!(!claims.join("messages-own").join(file(&forged)).exists());
}

/// Puts in the place of the folder `presence`, which goes, what an
/// account that may write the mesh's own folder can put there: a
/// link to a folder or a folder nobody may open, which a store still
/// opens over, and a file or nothing, which only a store opened
/// before finds.
fn stands_instead(presence: &Path, way: &str) {
    fs::remove_dir_all(presence).expect("the folder goes");
    match way {
        "a link" => {
            let elsewhere = presence.with_file_name("elsewhere");
            fs::create_dir(&elsewhere).expect("a folder elsewhere");
            std::os::unix::fs::symlink(&elsewhere, presence).expect("a link");
        }
        "a folder shut" => {
            fs::create_dir(presence).expect("a folder");
            fs::set_permissions(presence, fs::Permissions::from_mode(0o000)).expect("shut");
        }
        "a file" => fs::write(presence, "no folder").expect("a file"),
        _ => {}
    }
}

/// Puts a folder other accounts may write in back where `presence`
/// goes, whatever stands there.
fn stands_again(presence: &Path) {
    if fs::remove_file(presence).is_err() && presence.exists() {
        shared(presence, true);
        fs::remove_dir_all(presence).expect("what stood there goes");
    }
    fs::create_dir(presence).expect("the folder");
    shared(presence, true);
}

/// A folder an end can't open as one holds no mark off, or an
/// account that may put a link or a folder of its own in its place
/// would hold the stricter close off for every folder: the end marks
/// it as taken with nothing taken, keeps why in the marker, says so,
/// and lays its mark, so no store's later opening takes what stands
/// there as it stands. The account that runs every test as root may
/// open any folder, so a folder shut is tried only as another.
#[test]
fn an_end_marks_a_folder_it_cant_open_as_taken_with_nothing_taken() {
    for way in ["a link", "a folder shut", "a file", "nothing"] {
        if way == "a folder shut" && rustix::process::geteuid().is_root() {
            continue;
        }
        let (_dir, mesh, claims) = unmarked();
        let presence = mesh.join("presence");
        // A file or nothing stands there only once a store is open.
        let store = Folders::open(&mesh, &claims).expect("the folders open");
        stands_instead(&presence, way);
        let told = lines_saying("the presence folder couldn't be opened");
        let laid = match way {
            "a file" | "nothing" => end_marks(&store),
            _ => end_answers(&mesh, &claims),
        };
        laid.unwrap_or_else(|fault| panic!("{way}: it answers all the same: {fault}"));
        assert!(claims.join(MARK).is_file(), "{way}: and lays the mark");
        let taking = marker(&claims, "presence.first-closed");
        assert!(taking.get("done").is_some(), "{way}: marked as taken");
        assert!(taking.get("unopened").is_some(), "{way}: and why");
        let told = lines_saying("the presence folder couldn't be opened") - told;
        assert_eq!(told, 1, "{way}: and the log says nothing in it was");
        stands_again(&presence);
        let present = json!({"session": "s-heron", "addresses": ["HERON001"],
                             "groups": [], "state": "listening"});
        lay_as(&presence, "s-heron.json", &present, 0o660);
        let after = Folders::open(&mesh, &claims).expect("a store opened after");
        assert!(after.presences().is_empty(), "{way}: what stands is judged");
        let left = mode_of(&presence.join("s-heron.json"));
        assert_eq!(left, 0o660, "{way}: and nothing is taken as it stands");
    }
}

/// A fault of opening a folder that may pass, and that no other
/// account can cause, marks nothing: where the account's own copies
/// can't be had the end lays no mark and no marker of that folder,
/// and the next end, once they can, takes what stood as it stood.
#[test]
fn an_end_that_cant_have_its_own_copies_marks_nothing_and_the_next_takes() {
    let (_dir, mesh, claims) = unmarked();
    let presence = mesh.join("presence");
    let present = json!({"session": "s-heron", "addresses": ["HERON001"],
                         "groups": [], "state": "listening"});
    lay_as(&presence, "s-heron.json", &present, 0o660);
    let own = claims.join("presence-own");
    fs::write(&own, "no folder").expect("a file where the copies go");
    let fault = end_answers(&mesh, &claims).expect_err("it faults");
    let why = fault.to_string();
    assert!(why.contains("the next end tries again"), "{why}");
    assert!(!claims.join(MARK).exists(), "and lays no mark");
    let taking = claims.join("presence.first-closed");
    assert!(!taking.exists(), "nor a marker of the folder");
    fs::remove_file(&own).expect("the file goes");
    let (end, laid) = end_serves(&mesh, &claims);
    laid.expect("the next end answers");
    assert!(claims.join(MARK).is_file(), "and lays the mark");
    assert_eq!(end.presences().len(), 1, "having taken what stood");
}

/// A marker that can't be taken away holds the mark off, and says
/// what couldn't be done: of the messages `messages.first-judged` is
/// laid before the marker is tried, so what it said of other
/// accounts' files stands whether or not it goes.
#[test]
fn an_end_that_cant_take_a_marker_away_lays_no_mark() {
    let (_dir, mesh, claims) = unmarked();
    let taking = claims.join("messages.first-closed");
    fs::create_dir(&taking).expect("a folder where the marker stands");
    shared(&mesh.join("messages"), false);
    let fault = end_answers(&mesh, &claims).expect_err("it faults");
    let why = fault.to_string();
    assert!(why.contains("couldn't be taken away"), "{why}");
    assert!(!claims.join(MARK).exists(), "and lays no mark");
    let judged = marker(&claims, "messages.first-judged");
    assert!(judged.get("done").is_some(), "theirs is said first");
}

/// An end that faults part-way has opened only the folders it
/// reached. One it never reached, the account's alone until after
/// another end laid the mark, is taken at this end's own first
/// closed opening of it, as any store's would take it.
#[test]
fn an_end_that_faults_has_opened_only_the_folders_it_reached() {
    let (_dir, mesh, claims) = unmarked();
    let leases = mesh.join("leases");
    fs::create_dir_all(&leases).expect("the folder");
    shared(&leases, false);
    let taking = claims.join("presence.first-closed");
    fs::create_dir(&taking).expect("a folder where the marker goes");
    let (end, laid) = end_serves(&mesh, &claims);
    laid.expect_err("it faults at the presences");
    fs::remove_dir(&taking).expect("the marker can be laid");
    end_answers(&mesh, &claims).expect("the next end answers");
    assert!(claims.join(MARK).is_file(), "and lays the mark");
    let passed = claims.join("leases.first-closed");
    assert!(!passed.exists(), "having passed the holdings over");
    shared(&leases, true);
    let change = json!({"kind": "change", "subject": "core.nix:flake.nix"});
    let holding = json!({"session": "s-heron", "leases": [change]});
    lay_as(&leases, "s-heron.json", &holding, 0o660);
    assert_eq!(end.holdings(), [holding], "its first closing takes");
}
