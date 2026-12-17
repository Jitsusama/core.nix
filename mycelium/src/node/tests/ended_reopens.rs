//! A session that ended on a machine whose node speaks for its
//! sessions is reopened there. Such a node lets a session's presence
//! go as its hold ends, so none of its sessions says the session
//! ended; its own record of every end is what says so.
//!
//! A reopening goes to its machine though that machine's work disk
//! takes no new work: it is taken there weighed ahead, and asked of
//! it tolerating the one key that disk lays. What a start there is
//! held to whatever it reopens stays: one whose disk guard says
//! critically full takes none, new work on a session is kept off it,
//! and a reopening where the work disk reads under its line says no
//! toleration.

use super::every_end::{began, ended, looks};
use super::told_lost::{ended_here, started};
use super::*;

/// Whether skiff takes a reopening of `id` relayed to it, or why not.
fn reopened(skiff: &Shared<Memory>, id: &str) -> Result<(), String> {
    skiff.reopenable(&[id.to_owned()], &[], true).map(|_| ())
}

/// Why skiff refuses a reopening of `id` that never ended there.
fn never_ended(id: &str) -> Result<(), String> {
    Err(format!(
        "no session {id} ended on skiff, so nothing is reopened here"
    ))
}

// A session lay parked in a hold on a worker machine and the hold was
// ended. Its log lay there still, and every reopening of it relayed
// to that machine was refused as of a session that never ended there:
// the node had let its presence go with the hold, and a reopening
// asked the node's sessions alone for one that ended. The node's own
// record of every end kept it all the while. One that went on to
// another machine is that machine's, and one never here is nobody's.
#[tokio::test]
async fn a_session_whose_hold_ended_here_is_reopened_here_by_the_record_of_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let held = dir.path().join("held");
    let mut let_go = LetGo::default();
    let held_each = [
        ("0e81", "5e551081"),
        ("0e82", "5e551082"),
        ("0e83", "5e551083"),
    ];
    let says = |id: &str, hold: &str, state: &str| {
        let says = json!({"session": id, "addresses": [id.to_ascii_uppercase()],
                          "groups": [], "busy": false, "state": state,
                          "at": jiff::Timestamp::now().to_string(),
                          "owner": {"pid": std::process::id()},
                          "wake": held.join(format!("{hold}.wake"))});
        store.start_here(id, says, true);
    };
    for (id, hold) in held_each {
        let (holder, program) = holds_for_real(&held, hold);
        let_go.0.extend([holder, program]);
        says(id, hold, "listening");
    }
    let skiff = started(dir.path(), &store);
    // The second parks in its hold, and the node sees it lie there.
    says("0e82", "5e551082", "parked");
    looks(&skiff);
    for (id, _) in held_each {
        let live = reopened(&skiff, id);
        assert!(live.is_err(), "{id} is reopened while it stands: {live:?}");
    }

    // Each hold ends as asked, and the node lets its presence go; the
    // third stands on kestrel after, as one carried there does.
    for (id, hold) in held_each {
        fs::remove_file(held.join(format!("{hold}.json"))).expect("its record goes");
        ended_here(dir.path(), hold, 0, &json!({"code": 0, "asked": true}));
        store.remove_own_presence(id).expect("its presence goes");
    }
    let later = jiff::Timestamp::now() + jiff::SignedDuration::from_secs(5);
    let there = json!({"session": "0e83", "addresses": ["0E83"], "groups": [],
                       "busy": false, "state": "listening", "at": later.to_string()});
    store.start_elsewhere("0e83", "kestrel", there);
    looks(&skiff);
    assert_eq!(
        ended(&skiff),
        ["0e81", "0e82"],
        "the two whose holds are over ended here, and not the one that went on"
    );
    for id in ["0e81", "0e82"] {
        assert_eq!(
            reopened(&skiff, id),
            Ok(()),
            "{id} ended here by the node's own record, and is refused its reopening"
        );
    }
    assert_eq!(
        reopened(&skiff, "0e83"),
        never_ended("0e83"),
        "one that went on to another machine is reopened where it left"
    );
    assert_eq!(
        reopened(&skiff, "0e84"),
        never_ended("0e84"),
        "one that never stood here is reopened here"
    );
}

/// The session the reopenings below name, as pi's bare resume of it.
const CLOSED: [&str; 3] = ["pi", "--session", "s-closed"];

/// `name`, linked and with room, its work disk `used` hundredths used.
fn with_a_work_disk(name: &str, used: u64) -> facts::Machine {
    let mut one = reaching_basin(name, false, true);
    one.work_disk = Some(facts::WorkDisk {
        size: 1000 << 30,
        free: ((100 - used) * 10) << 30,
    });
    one
}

/// A start of `command` on the one machine osprey.
fn on_osprey(command: &[&str]) -> Start {
    Start {
        work: work(vec![Need::Machine("osprey".to_owned())]),
        command: command.iter().map(|&word| word.to_owned()).collect(),
        ..bare_start()
    }
}

/// What tern, asked by the person and knowing `osprey`, answers a
/// start of `command` there that is weighed ahead of being asked.
async fn weighed_ahead(osprey: facts::Machine, command: &[&str]) -> Reply {
    let home = tempfile::tempdir().expect("a temporary folder");
    let tern = tern_asked_by_the_person(home.path());
    tern.store.put_machine(&osprey).expect("its word is kept");
    tern.would_take(&Taking::of(vec![on_osprey(command)])).await
}

/// How a start on osprey is refused for its work disk `used`
/// hundredths used.
fn takes_no_new_work(used: u64) -> Reply {
    Err(format!(
        "nowhere: osprey refuses: its work disk is {used}% used and takes no new work from \
         70% (work that frees it may tolerate disk-full); work that names no machine goes \
         wherever one takes it"
    ))
}

/// What skiff's node, linked to `osprey`, whose stand-in answers a
/// start relayed to it as begun, answers the person's start of
/// `command` there, with what each start relayed to osprey said it
/// tolerates.
async fn asked_of_osprey(osprey: facts::Machine, command: &[&str]) -> (Reply, Vec<Value>) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let processes = Processes::Folder("/nowhere/proc".into());
    let skiff = holding_skiff(dir.path(), store.clone(), None, processes);
    let began = Started {
        folder: dir.path().to_owned(),
        ..Started::held_on("osprey".to_owned(), "5e55".to_owned(), Vec::new())
    };
    let answers = vec![Ok(Response::Started(Box::new(began)))];
    linked_to_one_answering((&skiff, &store), dir.path(), osprey, answers).await;
    let by = (By::Person, None);
    let answered = skiff
        .counted(by, on_osprey(command), 0, Whither::Placed, None)
        .await;
    let tolerated = relayed_to(dir.path(), "osprey")
        .iter()
        .map(|asked| asked["Relayed"]["start"]["work"]["tolerates"].clone())
        .collect();
    (answered, tolerated)
}

// A machine whose work disk is seven tenths used takes no new work.
// A session that ended there is no new work: its log lies on that
// disk and pi finds it nowhere else, so its reopening names that
// machine alone, and was refused in the words that keep new work
// off it, which left the session closed until its disk was cleared.
// A reopening weighed ahead of its ask is told it would be taken
// there.
#[tokio::test]
async fn a_reopening_weighed_ahead_is_taken_where_the_work_disk_takes_no_new_work() {
    let answered = weighed_ahead(with_a_work_disk("osprey", 70), &CLOSED).await;
    let Ok(Response::Placement(Placement::Placed { machine, .. })) = &answered else {
        panic!("a reopening on osprey, whose work disk is 70% used, is refused: {answered:?}");
    };
    assert_eq!(machine, "osprey", "it is taken by another machine");
}

// And the reopening itself is asked of that machine, tolerating the
// one key its work disk lays, so the machine's own node, which holds
// a reopening to a session that ended there, takes it past that key
// as the node asking does.
#[tokio::test]
async fn a_reopening_is_asked_of_its_machine_though_the_work_disk_takes_no_new_work() {
    let (answered, tolerated) =
        Box::pin(asked_of_osprey(with_a_work_disk("osprey", 70), &CLOSED)).await;
    let Ok(Response::Started(started)) = &answered else {
        panic!("a reopening on osprey, whose work disk is 70% used, is refused: {answered:?}");
    };
    assert_eq!(started.machine, "osprey", "it began on another machine");
    assert_eq!(
        tolerated,
        [json!(["disk-full"])],
        "osprey is asked it once, tolerating the key its work disk lays and no other"
    );
}

// What stays as it was. A disk its guard says critically full takes
// no write, a reopened session's either, so a reopening there is
// refused in the guard's words whatever its work disk reads.
#[tokio::test]
async fn a_reopening_is_refused_where_the_disk_guard_says_critically_full() {
    let mut osprey = with_a_work_disk("osprey", 70);
    osprey.disk_band = Some(crate::disk::Band::CriticallyFull);
    assert_eq!(
        weighed_ahead(osprey, &CLOSED).await,
        Err(
            "nowhere: osprey refuses: its disk guard says its disk is critically full, so \
             what it starts would fail to write (work that frees it may tolerate disk-full); \
             work that names no machine goes wherever one takes it"
                .to_owned()
        ),
        "a reopening on a machine whose guard says critically full is taken, or refused in \
         other words than the guard's"
    );
}

// Only pi's bare resume is a reopening. A fresh session is new work,
// and so is a resume that says more, whose words give the session
// work as it comes back: each is kept off a work disk seven tenths
// used as before.
#[tokio::test]
async fn new_work_is_refused_where_the_work_disk_takes_no_new_work() {
    let resumed_saying = ["pi", "--session", "s-closed", "clear the disk"];
    for command in [["pi"].as_slice(), resumed_saying.as_slice()] {
        assert_eq!(
            weighed_ahead(with_a_work_disk("osprey", 70), command).await,
            takes_no_new_work(70),
            "{command:?} is new work on osprey, and is taken there or refused in other words"
        );
    }
}

// A reopening on a machine whose work disk reads under seven tenths
// is asked of it as it was, tolerating nothing.
#[tokio::test]
async fn a_reopening_under_seven_tenths_of_the_work_disk_tolerates_nothing() {
    let (answered, tolerated) =
        Box::pin(asked_of_osprey(with_a_work_disk("osprey", 69), &CLOSED)).await;
    assert!(
        matches!(&answered, Ok(Response::Started(started)) if started.machine == "osprey"),
        "a reopening on osprey, whose work disk is 69% used, isn't begun there: {answered:?}"
    );
    assert_eq!(
        tolerated,
        [json!([])],
        "osprey is asked it once, and it says no toleration"
    );
}
