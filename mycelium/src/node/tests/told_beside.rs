//! What a node does of a carry a worker it made told it of, one that
//! worker made to a worker beside it: it gives the worker the session
//! went to a session on the quest, so what is written there comes
//! home, and gives nothing the worker that told of it doesn't hold
//! by this node's own marks.
//!
//! A worker tells so too of a quest a sprout of its gave the worker
//! beside it, in a line named by the sprout's id where a carry's
//! names its session: the node gives by it as by a carry, and its
//! log says a sprout where it says a carry of the other.
//!
//! A gift is made off the node's thread and tells nothing as it is,
//! so a case that asks what a minute left ungiven has the worker
//! tell, last, of a carry that does give, and looks once that gift
//! stands: what a worker told is judged in the order it told it,
//! worker by worker in the order of their names.

use super::shown::shares_in;
use super::*;
use crate::share::exchange::Exchange;

// What a machine told stands while a link carries it, whatever its
// mark.
mod link_stands;
// And what a worker's node owes the machine that made it of such a
// carry past its day.
mod owed_home;
// A carry heard of by the line the worker it left swore to, once
// that worker is gone.
mod sworn;

/// The quest skiff gave tern to write, of which tern carried a
/// session to osprey.
const QUEST: &str = "QEST-20261115-HARBOR";

/// Another skiff gave tern to write, whose carry to osprey gives, so
/// a case knows by its gift that all told before it was judged.
const LAST: &str = "QEST-20261115-JETTYS";

/// Shares `quest` from the machine of `shares`, its record a README
/// alone.
fn shares_a_quest(shares: &Places, quest: &str) {
    fs::create_dir_all(shares.record(quest)).expect("its record");
    fs::write(shares.record(quest).join("README.md"), "# A quest\n").expect("its README");
    shares.offer(quest, &[]).expect("shared");
}

/// Osprey's own shares, kept under `dir`: its copy of the record of
/// [`QUEST`] as a carry left it there, and in it at `planned` what
/// the session it carried wrote.
fn ospreys_with_a_plan(dir: &Path, planned: &str) -> Places {
    let ospreys = shares_in(&dir.join("ospreys"));
    shares_a_quest(&ospreys, QUEST);
    let plan = ospreys.record(QUEST).join(planned);
    fs::create_dir_all(plan.parent().expect("a file has a folder")).expect("its folder");
    fs::write(plan, "# A plan begun on osprey\n").expect("the session writes");
    ospreys
}

/// What skiff's record of [`QUEST`] holds at `planned` once skiff's
/// end of its link with osprey and osprey's have each looked and
/// heard the other until neither has more to say: nothing where
/// skiff took none of what osprey wrote there.
fn comes_home(shares: &Places, ospreys: &Places, planned: &str) -> Option<String> {
    let near = Exchange::new(shares.clone(), "skiff".to_owned(), "osprey".to_owned());
    let far = Exchange::new(ospreys.clone(), "osprey".to_owned(), "skiff".to_owned());
    let (mut near, mut far) = (near.for_worker(), far);
    let mut to_far = near.look().expect("skiff looks");
    let mut to_near = far.look().expect("osprey looks");
    for _ in 0..20 {
        let mut next_far = Vec::new();
        for say in to_near.drain(..) {
            next_far.extend(near.hear(say).expect("skiff hears"));
        }
        let mut next_near = Vec::new();
        for say in to_far.drain(..) {
            next_near.extend(far.hear(say).expect("osprey hears"));
        }
        (to_far, to_near) = (next_far, next_near);
        if to_far.is_empty() && to_near.is_empty() {
            break;
        }
    }
    fs::read_to_string(shares.record(QUEST).join(planned)).ok()
}

/// Skiff's node, its store and what it shares, all it keeps under
/// `dir`. It shares [`QUEST`] and [`LAST`] and gave tern each to
/// write. Tern and osprey are each a worker by its link with skiff,
/// which stands; kestrel is linked as one of the person's own. Its
/// book of the machines it made is kept under `dir` too, and holds
/// nothing until a case keeps a make there.
fn skiff_that_made_two(dir: &Path) -> (Shared<Memory>, Memory, Places) {
    let shares = shares_in(&dir.join("skiffs"));
    let store = Memory::default();
    let now = jiff::Timestamp::now().as_millisecond();
    for (name, worker) in [("tern", true), ("osprey", true), ("kestrel", false)] {
        let linked = facts::measure(name, &facts::Sources::nowhere());
        store.put_machine(&linked).expect("the machine is known");
        store.mark_worker(name, worker);
        store.mark_linked(name, now).expect("its link is marked");
    }
    for quest in [QUEST, LAST] {
        shares_a_quest(&shares, quest);
        shares.give_to_write("tern", quest).expect("given to tern");
    }
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (to_dial, _) = mpsc::unbounded_channel();
    let given = Given {
        state: shares.state.clone(),
        sharing: Some(shares.clone()),
        book: Book::at(dir.join("made.jsonl")),
        ..bare(dir.join("steer"), None)
    };
    let hello = (membership.hello(), dir.join("node"));
    let (node, _) = Shared::of(store.clone(), hello, given, to_dial);
    (node, store, shares)
}

/// A line the node of `from` tells of a carry it made: a session on
/// `quest` left for `to`.
fn left_for(from: &str, to: &str, quest: &str) -> Value {
    json!({
        "at": jiff::Timestamp::now().to_string(), "by": "WCJQSG", "session": "s1",
        "address": "QN3P7B", "quest": quest, "from": from, "to": to,
        "why": "it needs the camera", "left": true,
    })
}

/// The id of the sprout tern tells of.
const SPROUT: &str = "sprout-1797510000000-0a1b2c3d";

/// A line the node of `from` tells of a gift a sprout of its made:
/// `quest`, given `to` for the lane it sprouted there.
fn gave_for_a_lane(from: &str, to: &str, quest: &str) -> Value {
    json!({
        "at": jiff::Timestamp::now().to_string(), "sprout": SPROUT,
        "quest": quest, "from": from, "to": to, "left": true,
    })
}

/// What skiff's log says as it gives by the carries told it, in one
/// minute's look made on a thread of its own that no runtime runs:
/// there the node gives on the thread that looks, and a log's lines
/// are kept for a test on the thread that said them.
fn said_giving(skiff: &Shared<Memory>) -> Vec<String> {
    let skiff = skiff.clone();
    let looked = std::thread::spawn(move || {
        skiff.carries_each_minute();
        crate::lines::said()
    });
    looked.join().expect("the look ends")
}

/// Keeps `told` as what `teller`'s node told skiff of its carries,
/// as skiff's end of that machine's link keeps it.
fn tells(store: &Memory, teller: &str, told: &[Value]) {
    store
        .put_told_carries(teller, told)
        .expect("what it told is kept");
}

/// Skiff's minute, and after it the wait until `stands`, which a
/// gift the minute makes brings about.
async fn a_minute_until(skiff: &Shared<Memory>, stands: impl Fn() -> bool) {
    skiff.each_minute();
    // Nothing tells a test when a gift is marked, so it looks again
    // every few milliseconds until it is.
    let waited = tokio::time::timeout(PATIENCE, async {
        while !stands() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await;
    assert!(
        waited.is_ok(),
        "the minute after a worker tells of a carry that gives, its gift stands"
    );
}

// Two workers carry a session between them over their own link,
// whether the node that made them answers or not, and that node
// takes nothing a worker says of a quest it never gave it: so what
// the session wrote where it landed came home by no road.
#[tokio::test]
async fn a_worker_tells_of_a_carry_to_the_worker_beside_it_which_is_given_a_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store, shares) = skiff_that_made_two(dir.path());
    tells(&store, "tern", &[left_for("tern", "osprey", QUEST)]);
    a_minute_until(&skiff, || {
        shares.given_a_session_for_a_carry("osprey", QUEST)
    })
    .await;
    assert!(
        !shares.given_to_write("osprey", QUEST) && !shares.given_attachments("osprey", QUEST),
        "osprey is given a session, the carry's own, and not the quest whole"
    );
    assert!(
        shares.given_to_write("tern", QUEST),
        "and tern holds what it was given"
    );
}

// A worker's sprout gives the worker beside it the quest its lane
// works on its own word, and what the lane writes there came home
// by no road: the worker tells of the gift as of a carry that left
// it, named by the sprout's id, and the log says which it was.
#[tokio::test]
async fn a_worker_tells_of_a_sprouts_gift_to_the_worker_beside_it_which_is_given_a_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store, shares) = skiff_that_made_two(dir.path());
    tells(&store, "tern", &[gave_for_a_lane("tern", "osprey", QUEST)]);
    let said = said_giving(&skiff);
    assert!(
        shares.given_a_session_for_a_carry("osprey", QUEST),
        "osprey is given a session on the quest, marked as a carry's own is"
    );
    assert!(
        !shares.given_to_write("osprey", QUEST) && shares.given_to_write("tern", QUEST),
        "not the quest whole, and tern holds what it was given"
    );
    let gave = format!(
        "mycelium: osprey is given a session on {QUEST}, the sprout's own, since tern told \
         this node it sprouted a lane of it there, {SPROUT}; it stays so until the hypha \
         ends or `mycelium unshare {QUEST} --from osprey`"
    );
    assert!(
        said.contains(&gave),
        "the log says a sprout of it: {said:?}"
    );
}

// A sprout's gift gives no more than a carry does: nothing of a
// quest the worker that tells of it isn't given here to write.
#[tokio::test]
async fn a_told_sprouts_gift_gives_nothing_the_worker_that_told_of_it_doesnt_hold() {
    const UNGIVEN: &str = "QEST-20261115-MOORED";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store, shares) = skiff_that_made_two(dir.path());
    shares_a_quest(&shares, UNGIVEN);
    let told = [
        gave_for_a_lane("tern", "osprey", UNGIVEN),
        gave_for_a_lane("tern", "osprey", LAST),
    ];
    tells(&store, "tern", &told);
    let said = said_giving(&skiff);
    assert!(
        shares.given_a_session("osprey", LAST),
        "a quest tern was given is given, so all told before it was judged"
    );
    assert!(
        !shares.given("osprey", UNGIVEN) && !shares.given_a_session("osprey", UNGIVEN),
        "a quest tern was never given gives osprey nothing of it"
    );
    let withheld = format!(
        "mycelium: tern told of a sprout of a hypha it isn't given here to write, {UNGIVEN} \
         to osprey, so its word gives none of it"
    );
    assert!(
        said.contains(&withheld),
        "the log says a sprout of it: {said:?}"
    );
}

// What the gift is for: the record a session writes where its carry
// landed comes home over that worker's own link.
#[tokio::test]
async fn what_a_session_writes_where_a_told_carry_landed_comes_home() {
    const PLANNED: &str = "plans/PLAN-20261203-WRITES.md";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store, shares) = skiff_that_made_two(dir.path());
    let ospreys = ospreys_with_a_plan(dir.path(), PLANNED);
    let talk = || comes_home(&shares, &ospreys, PLANNED);
    assert_eq!(
        talk(),
        None,
        "a worker given nothing of a quest has nothing it wrote of it taken"
    );
    tells(&store, "tern", &[left_for("tern", "osprey", QUEST)]);
    a_minute_until(&skiff, || shares.given_a_session("osprey", QUEST)).await;
    assert_eq!(
        talk().as_deref(),
        Some("# A plan begun on osprey\n"),
        "once tern told of the carry, what the session wrote on osprey comes home"
    );
}

// A person who gave the worker the quest to read gave it by hand, so
// the session it becomes is theirs, as it is for a carry this node
// asks: no carry that lands nowhere takes it back.
#[tokio::test]
async fn a_gift_to_read_becomes_a_persons_session_on_a_told_carry() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store, shares) = skiff_that_made_two(dir.path());
    shares.give("osprey", QUEST).expect("given to read");
    tells(&store, "tern", &[left_for("tern", "osprey", QUEST)]);
    a_minute_until(&skiff, || shares.given_a_session("osprey", QUEST)).await;
    assert!(
        !shares.given_a_session_for_a_carry("osprey", QUEST),
        "the session is marked as the person's, as the gift to read was"
    );
}

// The word is a worker's: it gives no more than this node's own
// marks say that worker holds, and only between workers by this
// node's own word of them.
#[tokio::test]
async fn a_told_carry_gives_nothing_the_worker_that_told_of_it_doesnt_hold() {
    const UNGIVEN: &str = "QEST-20261115-MOORED";
    const UNSHARED: &str = "QEST-20261115-ADRIFT";
    const ORDERED: &str = "QEST-20261115-ANCHOR";
    const REFUSED: &str = "QEST-20261115-BEACON";
    const ANOTHERS: &str = "QEST-20261115-CHARTS";
    const KESTRELS: &str = "QEST-20261115-DINGHY";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store, shares) = skiff_that_made_two(dir.path());
    shares_a_quest(&shares, UNGIVEN);
    for quest in [ORDERED, REFUSED, ANOTHERS, KESTRELS] {
        shares_a_quest(&shares, quest);
        shares.give_to_write("tern", quest).expect("given to tern");
    }
    shares
        .give_to_write("kestrel", KESTRELS)
        .expect("given to kestrel");
    let mut ordered = left_for("tern", "osprey", ORDERED);
    ordered["left"] = json!(false);
    let mut refused = left_for("tern", "osprey", REFUSED);
    refused["refused"] = json!("osprey has no fence for it");
    tells(
        &store,
        "kestrel",
        &[left_for("kestrel", "osprey", KESTRELS)],
    );
    let told = [
        left_for("tern", "osprey", UNGIVEN),
        left_for("tern", "osprey", UNSHARED),
        ordered,
        refused,
        left_for("osprey", "tern", ANOTHERS),
        left_for("kestrel", "osprey", ANOTHERS),
        left_for("tern", "kestrel", QUEST),
        left_for("tern", "tern", QUEST),
        left_for("tern", "osprey", LAST),
    ];
    tells(&store, "tern", &told);
    a_minute_until(&skiff, || shares.given_a_session("osprey", LAST)).await;
    let given = |to: &str, quest: &str| {
        shares.given(to, quest)
            || shares.given_a_session(to, quest)
            || shares.given_to_write(to, quest)
    };
    for (quest, what) in [
        (UNGIVEN, "a quest tern was never given"),
        (UNSHARED, "a quest skiff doesn't share"),
        (ORDERED, "a carry only ordered, which may yet be refused"),
        (REFUSED, "a carry osprey refused"),
        (
            ANOTHERS,
            "a carry that names another machine than tern as where it left",
        ),
        (
            KESTRELS,
            "a carry told by kestrel, which is no worker of skiff's",
        ),
    ] {
        assert!(!given("osprey", quest), "{what} gives osprey nothing of it");
    }
    assert!(
        !given("kestrel", QUEST),
        "a carry to kestrel, no worker of skiff's, gives it nothing"
    );

    // Judged again each minute by what stands kept: a quest tern is
    // given after it told of its carry gives then.
    shares
        .give_to_write("tern", UNGIVEN)
        .expect("given to tern");
    a_minute_until(&skiff, || {
        shares.given_a_session_for_a_carry("osprey", UNGIVEN)
    })
    .await;
}

// A person's word that took the quest back from a worker is newer
// than anything a worker tells, however often it tells it.
#[tokio::test]
async fn a_quest_a_person_took_back_from_a_worker_is_given_it_by_no_told_carry() {
    const NEXT: &str = "QEST-20261115-MOORED";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store, shares) = skiff_that_made_two(dir.path());
    shares_a_quest(&shares, NEXT);
    shares.give_to_write("tern", NEXT).expect("given to tern");
    shares.give("osprey", QUEST).expect("given to read");
    shares.take_back("osprey", QUEST).expect("taken back");
    let given = || {
        shares.given("osprey", QUEST)
            || shares.given_a_session("osprey", QUEST)
            || shares.given_to_write("osprey", QUEST)
    };
    let carried = left_for("tern", "osprey", QUEST);
    tells(
        &store,
        "tern",
        &[carried.clone(), left_for("tern", "osprey", LAST)],
    );
    a_minute_until(&skiff, || shares.given_a_session("osprey", LAST)).await;
    assert!(
        !given(),
        "the quest stays taken back from osprey, whatever tern tells"
    );
    tells(&store, "tern", &[carried, left_for("tern", "osprey", NEXT)]);
    a_minute_until(&skiff, || shares.given_a_session("osprey", NEXT)).await;
    assert!(!given(), "and at the minute after, told again");
}
