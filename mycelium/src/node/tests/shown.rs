//! A session carried off a machine nothing made, which goes only
//! where it is shown to be the realm's work: the cases of the one
//! judge of what leaves a machine, asked of a carry, and the
//! fixture that shows the sessions of the cases that stood before
//! that rule to be so.

use super::super::worker::tests::presence;
use super::*;

mod chosen;
mod documents;
mod lines;
mod runs;

/// The quests the sessions of [`harbour_dialling`]'s node are on,
/// HARBOR's last.
const QUESTS: [&str; 3] = [
    "QEST-20261007-WCJQSG",
    "QEST-20261108-OSPHT4",
    "QEST-20261115-HARBOR",
];

/// The ending of the file beside a socket's folder that says its
/// node keeps no store.
const STORELESS: &str = "storeless";

/// `socket`, said to be that of a node that keeps no store of
/// quests, so [`work`] gives it none: for a case of what such a
/// node refuses.
pub(super) fn storeless(socket: PathBuf) -> PathBuf {
    let beside = socket.parent().expect("the socket's folder");
    fs::write(beside.with_extension(STORELESS), "").expect("its word is kept");
    socket
}

/// Where a machine keeps the quests it shares, under `places`.
pub(in crate::node::tests) fn shares_in(places: &Path) -> Places {
    Places {
        quests: places.join("quests"),
        scratch: places.join("scratch"),
        home: places.join("home"),
        state: places.join("state"),
    }
}

/// `places`, each of [`QUESTS`] that has no README there laid one
/// that names `realm`, so the sessions on them are shown to be
/// that realm's work, as a carry asks of them; a README a case
/// laid itself is kept.
pub(super) fn laid(places: Places, realm: &str) -> Places {
    for quest in QUESTS {
        let folder = places.quests.join(quest);
        if !folder.join("README.md").exists() {
            let readme = format!("---\nrealm: {realm}\n---\n");
            fs::create_dir_all(&folder).expect("the quest's folder");
            fs::write(folder.join("README.md"), readme).expect("its README");
        }
    }
    places
}

/// `given`, its node keeping a store of quests whose READMEs show
/// its sessions to be the work of `work`, the realm every node of
/// these tests is of ([`laid`]): the store it was given, or one
/// beside the folder `socket` is in where it was given none.
/// Beside that folder and not in it, since a node makes the folder
/// its socket goes in for itself, closed to others. A node whose
/// case said it keeps no store ([`storeless`]) is given none.
pub(in crate::node::tests) fn work(mut given: Given, socket: &Path) -> Given {
    let beside = socket.parent().expect("the socket's folder");
    if beside.with_extension(STORELESS).exists() {
        return given;
    }
    let (shown, state) = (beside.with_extension("shown"), given.state.clone());
    let places = given.sharing.take().unwrap_or_else(|| Places {
        quests: shown.join("quests"),
        scratch: shown.join("scratch"),
        home: shown.join("home"),
        state,
    });
    given.sharing = Some(laid(places, "work"));
    given
}

/// What skiff's node refuses the carry of the session at `address`
/// with where nothing shows it to be its realm's work, ending on
/// `way`: one line, whatever the reason, as the day's record alone
/// says which.
fn not_carried(address: &str, way: &str) -> String {
    format!(
        "skiff doesn't carry {address}: its node finds it on no hypha its realm shares, so \
         nothing shows its words may leave: {way}"
    )
}

/// [`not_carried`] to tern, as every asker but the person's own
/// login is refused.
pub(in crate::node::tests) fn stays(address: &str) -> String {
    not_carried(address, "start a new session on tern instead")
}

/// What the folder `leaves` keeps of what its node's judge of what
/// leaves the machine answered: the road, the session and the
/// answer of each line, in the order of its days and their lines.
pub(in crate::node::tests) fn judged_in(leaves: &Path) -> Vec<Value> {
    kept_in(leaves, &["road", "session", "answer"])
}

/// What each line the folder `leaves` keeps says under each of
/// `keys`, in the order of its days and their lines.
fn kept_in(leaves: &Path, keys: &[&str]) -> Vec<Value> {
    let days = fs::read_dir(leaves).into_iter().flatten().flatten();
    let mut days: Vec<PathBuf> = days.map(|day| day.path()).collect();
    days.sort();
    let mut answers = Vec::new();
    for day in days {
        for line in fs::read_to_string(&day).expect("a day's file").lines() {
            let line: Value = serde_json::from_str(line).expect("a line is JSON");
            answers.push(keys.iter().map(|key| line[*key].clone()).collect());
        }
    }
    answers
}

/// READMEs that show no work of the realm `work`, each with the
/// answer the judge's record keeps for a session on its quest.
const UNSHOWN: [(&str, &str); 3] = [
    ("# A quest whose README names no realm\n", "not-shown"),
    ("---\nrealm: personal\n---\n", "not-shown"),
    ("---\nrealm: work\ndocuments: home\n---\n", "kept-home"),
];

/// Lays `readme` as the README of HARBOR's quest in the store
/// [`work`] gives the node on `socket`, before that node is made,
/// so it is the one the node reads.
fn harbours_readme(socket: &Path, readme: &str) {
    let beside = socket.parent().expect("the socket's folder");
    let quest = beside
        .with_extension("shown")
        .join("quests")
        .join(QUESTS[2]);
    fs::create_dir_all(&quest).expect("the quest's folder");
    fs::write(quest.join("README.md"), readme).expect("its README");
}

// The term of 16 December 2026 (WCJQSG f6b8ce88, by KP0L6A): no
// session leaves a machine a person works at unless it is shown to
// be its realm's work, judged by the one judge every such road
// passes, failing closed. Three changes in three hours had taken
// «the node lists it» for «it is work», and it is not: a session
// begun with no realm named presents to the first. A node easing
// itself chose such a session as any other and told it to go.
#[tokio::test]
async fn a_node_eases_itself_of_no_session_not_shown_to_be_its_realms_work() {
    for (readme, answer) in UNSHOWN {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("skiff").join("work.sock");
        harbours_readme(&socket, readme);
        let shared = easing_skiff(&socket, &["remote"]).await;
        let _stops = Stops(shared.stopped.clone());
        let acted = shared.act_to_ease(true, harbour_chosen_to_tern()).await;
        assert_eq!(
            (&acted["refused"], &acted["kept"]),
            (&json!(stays("HARBOR")), &json!(false)),
            "a quest that says {readme:?} shows no work, so its session stays: {acted}"
        );
        assert_eq!(
            (
                carries_kept(&socket),
                held_in(&inboxes(&socket).join("HARBOR"))
            ),
            (Vec::new(), Vec::new()),
            "no carry is kept, and its session is told nothing"
        );
        assert_eq!(
            judged_in(&socket.with_file_name("leaves")),
            [json!(["carry", "s-harbour", answer])],
            "and the day's record says by which road it would have left and why it stayed"
        );
    }
}

// An orchestrator's order is a carry the node keeps and tells, so it
// passes the same judge: refused where the quest's README names
// another realm and where the node keeps no store to show it by, and
// made, and counted as one that may leave, where the README names
// the node's realm.
#[tokio::test]
async fn an_ordered_carry_takes_only_a_session_shown_to_be_its_realms_work() {
    let rows = [
        (Some(UNSHOWN[1].0), false, "not-shown"),
        (None, true, "no-store"),
        (None, false, "may-leave"),
    ];
    for (readme, keeps_no_store, answer) in rows {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut socket = dir.path().join("skiff").join("work.sock");
        if keeps_no_store {
            socket = storeless(socket);
        }
        if let Some(readme) = readme {
            harbours_readme(&socket, readme);
        }
        let (_stop, _node, _client) = orchestrated(&socket, &orchestrations(), &[]).await;
        steward_claims(&socket).await;
        asks_below(&socket, P7001);
        let order = json!({"act": ordered::ACT, "to": "tern", "why": "it needs the camera"});
        let asked = ask(socket.clone(), Request::Steer(Tell::to("harbor", order))).await;
        let goes = answer == "may-leave";
        assert_eq!(
            asked.as_ref().err().cloned(),
            (!goes).then(|| stays("HARBOR")),
            "ordered where its record says {answer}: {asked:?}"
        );
        assert_eq!(
            (
                held_in(&inboxes(&socket).join("HARBOR")).len(),
                socket.with_file_name("carries.jsonl").exists(),
            ),
            (usize::from(goes), goes),
            "its session is told, and its carry kept, only where it goes"
        );
        assert_eq!(
            judged_in(&socket.with_file_name("leaves")),
            [json!(["carry", "s-harbour", answer])],
            "and the day's record keeps the judge's answer either way"
        );
    }
}

// Two more doors a session leaves by: its own asking, and the
// person's typed carry, which the node only tells and the session's
// own steps make, so it is judged as it is told. Neither takes a
// session nothing shows to be work to a machine the node doesn't
// hold as the person's own.
//
// The steward's ruling of 16 December 2026 (WCJQSG 9893e521) on the
// person's own: it stays judged, so a slip takes nothing off their
// machines, but the refusal is no dead end, since many a quest that
// is work never said its realm. One word carries it all the same,
// and it is theirs alone: taken only where this node saw their own
// login ask, one carry a use, each use a line of the day's record.
// Said by a session of itself, or by an agent telling a carry as
// the person tells one, the word changes nothing.
#[tokio::test]
async fn only_the_persons_own_word_carries_a_session_not_shown_to_be_work() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    harbours_readme(&socket, UNSHOWN[0].0);
    let store = Memory::default();
    let (_stop, _node, _client) = orchestrated_in(&store, &socket, &orchestrations(), &[]).await;
    let tells = |steer: Value| ask(socket.clone(), Request::Steer(Tell::to("harbor", steer)));
    let typed = |though: bool| {
        let mut steer = json!({"act": "carry", "to": "tern", "from": "person"});
        if though {
            steer["though_unshown"] = json!(true);
        }
        tells(steer)
    };
    let own = |though: bool| {
        let mut steer = json!({"act": "self-carry", "to": "tern", "why": "memory"});
        steer["though_unshown"] = json!(though);
        steer
    };
    asks_below(&socket, P7003);
    for though in [false, true] {
        assert_eq!(
            tells(own(though)).await,
            Err(stays("HARBOR")),
            "its own carry is refused, whatever it adds ({though})"
        );
        let claimed = typed(though).await.expect_err("an agent tells a carry");
        assert!(
            claimed.ends_with("only the person's own login says what they say"),
            "and an agent that tells one is refused as it always was ({though}): {claimed}"
        );
    }
    assert_eq!(
        judged_in(&socket.with_file_name("leaves")),
        [json!(["carry", "s-harbour", "not-shown"])],
        "the day's record keeps the one answer once, and no word of the person's"
    );
    asks_as_the_person(&socket);
    assert_eq!(
        typed(false).await,
        Err(not_carried(
            "HARBOR",
            "ask again with --though-unshown to carry it all the same"
        )),
        "the carry the person types is refused too, in words that end on their door"
    );
    assert_eq!(
        (
            held_in(&inboxes(&socket).join("HARBOR")),
            socket.with_file_name("carries.jsonl").exists(),
        ),
        (Vec::new(), false),
        "the session is told nothing, and no carry is kept"
    );
    let leaves = socket.with_file_name("leaves");
    let unshown = json!(["carry", "s-harbour", "not-shown"]);
    let theirs = json!(["carry", "s-harbour", "persons-word"]);
    for uses in 1..=2 {
        let told = typed(true).await;
        assert!(
            matches!(told, Ok(Response::Steered { .. })),
            "asked again with their word, it is told: {told:?}"
        );
        let mut kept = vec![unshown.clone()];
        kept.resize(1 + uses, theirs.clone());
        assert_eq!(
            judged_in(&leaves),
            kept,
            "and each use of it is a line of the day's record"
        );
    }
    // Once a link has spoken of tern this run, as no worker, it is
    // another of the person's own machines: the carry they type
    // takes nothing off them, so it is told with no word asked.
    let now = jiff::Timestamp::now().as_millisecond();
    store.mark_linked("tern", now).expect("standing");
    let told = typed(false).await;
    assert!(
        matches!(told, Ok(Response::Steered { .. })),
        "typed to another of the person's own machines, it is told: {told:?}"
    );
    assert_eq!(judged_in(&leaves).len(), 3, "and nothing more is kept");
}

// KP0L6A's ruling of 16 December 2026 on that term: a carry between
// two machines nothing made passes, whoever asks it. What the term
// keeps is that nothing of a person's own leaves their own machines,
// and from one of them to another nothing does, so a refusal there
// gives nothing. A machine is one of theirs only by what this node
// itself holds: a link spoke of it since the node began, so it holds
// how the machine was reached, and it declares no cost. One unheard
// this run is judged whatever its record says, since the record
// outlives the node and a session may write it. One paid for is none
// of theirs either; a carry of this strict session there is refused
// sooner, as a worker takes none, so only how the node holds it is
// read.
#[tokio::test]
async fn a_carry_to_another_of_the_persons_own_machines_is_asked_nothing_of_the_judge() {
    for (heard, paid) in [(true, false), (false, false), (true, true)] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("skiff").join("work.sock");
        harbours_readme(&socket, UNSHOWN[0].0);
        let shared = easing_skiff(&socket, &["remote"]).await;
        let _stops = Stops(shared.stopped.clone());
        let now = jiff::Timestamp::now();
        let mut tern = fenced("tern", &["remote"]);
        if paid {
            let said = tern.declared.get_or_insert_default();
            said.costs_money = true;
            said.leaves_at = Some(now + jiff::SignedDuration::from_hours(24));
        }
        shared
            .store
            .put_machine(&tern)
            .expect("what it said is kept");
        if heard {
            let linked = shared.store.mark_linked("tern", now.as_millisecond());
            linked.expect("standing");
        }
        let goes = heard && !paid;
        assert_eq!(
            shared.is_the_persons_own("tern"),
            goes,
            "tern heard this run ({heard}) and paid for ({paid})"
        );
        if paid {
            continue;
        }
        let carried = shared
            .carry_to_ease(&chose("s-harbour", "tern"), None)
            .await;
        assert_eq!(
            (carried, judged_in(&socket.with_file_name("leaves")).len()),
            (
                if goes { Ok(()) } else { Err(stays("HARBOR")) },
                usize::from(!goes)
            ),
            "tern heard this run ({heard}): only one of the person's \
             own is carried to with the judge asked nothing"
        );
    }
}

// Where the judge is asked: only on a machine nothing made. One made
// to work runs what the realm's own nodes started there or what was
// judged as it left another, and its store holds a quest's README
// only once its share has crossed, so a judge there would refuse the
// carries that empty it. A machine is one made only where its store
// names its maker and it declares itself a worker: a record of a
// maker alone doesn't spare it, since an end that says first that it
// made a person's machine writes one.
#[tokio::test]
async fn only_a_machine_made_to_work_carries_a_session_the_judge_wasnt_asked_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = carries_itself::skiff_worker_machine(dir.path(), &store);
    store.start_here("01b2", presence("01b2", "7WRKR1"), true);
    machine.read_sessions();
    let target = carries_itself::listed(&machine, "01b2");
    let said = json!({"act": ordered::ACT, "to": "tern", "why": "skiff is short of memory"});
    let carried = || async {
        let by = ("7WRKR1", ForWhom::AHold(None, crate::declared::Kind::Fence));
        let judged = machine.carry_judged_from_here(&target, "7WRKR1", &said, by, json!({}));
        judged.await.map(|_| ())
    };
    let leaves = machine.carries.with_file_name("leaves");
    assert_eq!(
        (carried().await, judged_in(&leaves)),
        (Ok(()), Vec::new()),
        "a worker that keeps which machine made it carries a session on a quest whose README \
         it doesn't hold, and its judge is asked nothing"
    );
    let made_by = dir.path().join("places").join("state").join("made-by");
    let maker = fs::read(&made_by).expect("its maker is kept");
    fs::remove_file(&made_by).expect("its record of a maker goes");
    assert_eq!(
        carried().await,
        Err(stays("7WRKR1")),
        "one that keeps no record of a maker is judged"
    );
    fs::write(&made_by, maker).expect("its maker is kept again");
    let declared = dir.path().join("declared.json");
    let mut says: Value =
        serde_json::from_slice(&fs::read(&declared).expect("it declares")).expect("it is JSON");
    says["costs_money"] = json!(false);
    fs::write(&declared, serde_json::to_vec(&says).expect("it is JSON")).expect("declared anew");
    assert_eq!(
        carried().await,
        Err(stays("7WRKR1")),
        "and so is one that keeps a maker and declares itself no worker"
    );
    assert_eq!(
        judged_in(&leaves),
        [json!(["carry", "01b2", "not-shown"])],
        "each refusal the same answer, kept once"
    );
}
