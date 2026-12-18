//! What a node does of a sworn line that names as left a worker it
//! dialled at a place of the worker's name, which no make of its
//! own booked: it gives by the line under the key of that name
//! alone, with the worker gone, and by nothing else told of it.
//!
//! A node dials each machine a line of its ways names so and books
//! none of them, so its book keeps no make of such a worker to read
//! a way from. The cases keep skiff a book of no make, and swear
//! each line under the key of a name alone, hashed here as it is
//! written under words of this file's own.

use super::*;

/// What the key of a worker at a place of its name is derived
/// under, of a machine's secret.
const PLACED_CONTEXT: &str =
    "mycelium 2026-12-18 the key a worker at a place of its name swears its carries by";

/// The key a machine whose secret is `secret` says the worker
/// `holder`, one it dialled at a place of its name that no make
/// booked: the worker's name alone, hashed under what the secret
/// derives for such a worker.
pub(super) fn placed_key(secret: &str, holder: &str) -> blake3::Hash {
    let secret = blake3::Hash::from_hex(secret).expect("a secret is 64 hex digits");
    let under = blake3::derive_key(PLACED_CONTEXT, secret.as_bytes());
    hashed(&blake3::Hash::from_bytes(under), &[holder])
}

/// The line `from` swears under the key skiff said it as a worker
/// at a place of its name.
pub(super) fn sworn_placed(from: &str, to: &str, quest: &str) -> Value {
    sworn_by(&placed_key(SECRET, from), from, to, quest)
}

/// Skiff as [`skiff_that_made_two`] leaves it, keeping [`SECRET`]
/// and a book of no make, as a node that dialled tern and osprey
/// each at a place of its name does, once tern is gone: its link
/// ended, its machine let go, and nothing told under its name.
fn skiff_whose_placed_tern_is_gone(dir: &Path) -> (Shared<Memory>, Memory, Places) {
    let (skiff, store, shares) = skiff_that_made_two(dir);
    fs::create_dir_all(&shares.state).expect("its state");
    fs::write(shares.state.join("sworn-secret"), format!("{SECRET}\n")).expect("its secret");
    store.mark_worker("tern", false);
    store.remove_machine("tern").expect("tern is let go");
    (skiff, store, shares)
}

// A node dials each machine a line of its ways names at a place
// that is the machine's name, and books none of them. Such a
// worker carries a session to the worker beside it while the node
// that dialled both is silent, and is stopped before that node
// answers again: its line was judged under no key, since the book
// keeps no make of it, so what the session wrote where it landed
// came home by no road.
#[tokio::test]
async fn a_carry_a_gone_worker_at_a_place_of_its_name_swore_to_gives_a_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _store, shares) = skiff_whose_placed_tern_is_gone(dir.path());
    tells_sworn(&shares, "osprey", &[sworn_placed("tern", "osprey", QUEST)]);
    a_minute_until(&skiff, || {
        shares.given_a_session_for_a_carry("osprey", QUEST)
    })
    .await;
    assert!(
        !shares.given_to_write("osprey", QUEST) && !shares.given_attachments("osprey", QUEST),
        "osprey is given the carry's own session and not the hypha whole"
    );
}

// What the gift is for: the record the session writes where its
// carry landed comes home over that worker's own link, though the
// worker it left, one at a place of its name, is gone.
#[tokio::test]
async fn what_a_session_writes_where_a_placed_workers_sworn_carry_landed_comes_home() {
    const PLANNED: &str = "plans/PLAN-20261203-WRITES.md";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _store, shares) = skiff_whose_placed_tern_is_gone(dir.path());
    let ospreys = ospreys_with_a_plan(dir.path(), PLANNED);
    let talk = || comes_home(&shares, &ospreys, PLANNED);
    assert_eq!(
        talk(),
        None,
        "a worker given nothing of a quest has nothing it wrote of it taken"
    );
    tells_sworn(&shares, "osprey", &[sworn_placed("tern", "osprey", QUEST)]);
    a_minute_until(&skiff, || shares.given_a_session("osprey", QUEST)).await;
    assert_eq!(
        talk().as_deref(),
        Some("# A plan begun on osprey\n"),
        "once osprey told what tern swore, what the session wrote on osprey comes home"
    );
}

// The worker a session went to says so itself, and any worker could
// say so of any quest a worker beside it writes: its word alone
// gives it nothing, and nor does a hash under any key but the one
// skiff said the worker the line names as left. A key of that
// name and a way, as a make of it would be said, is no such key
// where the book keeps no make of it: a line is judged under one
// key, never under both.
#[tokio::test]
async fn a_line_no_key_said_a_worker_at_a_place_of_its_name_vouches_gives_nothing() {
    const BARE: &str = "QEST-20261115-MOORED";
    const UNHASHED: &str = "QEST-20261115-ANCHOR";
    const ANOTHER_KEY: &str = "QEST-20261115-BEACON";
    const OSPREYS_KEY: &str = "QEST-20261115-CHARTS";
    const A_MAKES_KEY: &str = "QEST-20261115-DAVITS";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _store, shares) = skiff_whose_placed_tern_is_gone(dir.path());
    for quest in [BARE, UNHASHED, ANOTHER_KEY, OSPREYS_KEY, A_MAKES_KEY] {
        shares_a_quest(&shares, quest);
        shares.give_to_write("tern", quest).expect("given to tern");
    }
    let mut unhashed = sworn_placed("tern", "osprey", UNHASHED);
    unhashed["sworn"] = json!("0".repeat(64));
    // The key a make of tern at a place of its name would be said.
    let a_makes = key_said(SECRET, "tern", &way_to("tern"));
    let told = [
        left_for("tern", "osprey", BARE),
        unhashed,
        sworn_by(&placed_key(ANOTHERS, "tern"), "tern", "osprey", ANOTHER_KEY),
        // The one key osprey holds is its own.
        sworn_by(&placed_key(SECRET, "osprey"), "tern", "osprey", OSPREYS_KEY),
        sworn_by(&a_makes, "tern", "osprey", A_MAKES_KEY),
        sworn_placed("tern", "osprey", LAST),
    ];
    tells_sworn(&shares, "osprey", &told);
    a_minute_until(&skiff, || shares.given_a_session("osprey", LAST)).await;
    for (quest, what) in [
        (BARE, "a carry's line that bears no hash"),
        (UNHASHED, "a line whose hash is of nothing"),
        (ANOTHER_KEY, "a line sworn under a key skiff never said"),
        (OSPREYS_KEY, "a line osprey hashed under its own key"),
        (A_MAKES_KEY, "a line under a make's key of that name"),
    ] {
        assert!(
            !given(&shares, "osprey", quest),
            "{what} gives osprey nothing of it"
        );
    }
}

// A line is sworn of one carry: to one machine, of one quest. Told
// by another machine, or with either word changed, it is a line
// nobody swore, whatever held the worker that swore it to its name.
#[tokio::test]
async fn a_placed_workers_line_for_another_machine_or_another_hypha_gives_nothing() {
    const TO_KESTREL: &str = "QEST-20261115-MOORED";
    const RENAMED: &str = "QEST-20261115-ANCHOR";
    const REQUESTED: &str = "QEST-20261115-BEACON";
    const UNGIVEN: &str = "QEST-20261115-CHARTS";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store, shares) = skiff_whose_placed_tern_is_gone(dir.path());
    let gull = facts::measure("gull", &facts::Sources::nowhere());
    store.put_machine(&gull).expect("the machine is known");
    store.mark_worker("gull", true);
    shares_a_quest(&shares, UNGIVEN);
    for quest in [TO_KESTREL, RENAMED, REQUESTED] {
        shares_a_quest(&shares, quest);
        shares.give_to_write("tern", quest).expect("given to tern");
    }
    // A line tern swore of a carry to gull, as osprey tells it, and
    // again with osprey written where it went.
    let to_gull = sworn_placed("tern", "gull", RENAMED);
    let mut renamed = to_gull.clone();
    renamed["to"] = json!("osprey");
    // A line tern swore of one quest, with another written in.
    let mut requested = sworn_placed("tern", "osprey", QUEST);
    requested["quest"] = json!(REQUESTED);
    let told = [
        to_gull,
        renamed,
        requested,
        sworn_placed("tern", "osprey", UNGIVEN),
        sworn_placed("tern", "osprey", LAST),
    ];
    tells_sworn(&shares, "osprey", &told);
    // One kestrel tells, which is no worker of skiff's.
    let kestrels = sworn_placed("tern", "kestrel", TO_KESTREL);
    tells_sworn(&shares, "kestrel", &[kestrels]);
    a_minute_until(&skiff, || shares.given_a_session("osprey", LAST)).await;
    for (to, quest, what) in [
        ("osprey", RENAMED, "a line sworn of a carry to gull"),
        ("gull", RENAMED, "a line osprey tells of a carry to gull"),
        ("osprey", REQUESTED, "a line sworn of another hypha"),
        ("osprey", UNGIVEN, "a line of a quest tern was never given"),
        ("kestrel", TO_KESTREL, "a line told by no worker of skiff's"),
    ] {
        assert!(
            !given(&shares, to, quest),
            "{what} gives {to} nothing of it"
        );
    }
}

// A person's word that took the quest back from a worker is newer
// than any line, however often the worker tells it: a line a worker
// at a place of its name swore, told again after
// `mycelium unshare --from`, gives nothing.
#[tokio::test]
async fn a_placed_workers_line_told_again_after_a_person_took_it_back_gives_nothing() {
    const NEXT: &str = "QEST-20261115-MOORED";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _store, shares) = skiff_whose_placed_tern_is_gone(dir.path());
    shares_a_quest(&shares, NEXT);
    shares.give_to_write("tern", NEXT).expect("given to tern");
    let line = sworn_placed("tern", "osprey", QUEST);
    tells_sworn(&shares, "osprey", std::slice::from_ref(&line));
    a_minute_until(&skiff, || shares.given_a_session("osprey", QUEST)).await;
    shares.take_back("osprey", QUEST).expect("taken back");
    tells_sworn(
        &shares,
        "osprey",
        &[line.clone(), sworn_placed("tern", "osprey", LAST)],
    );
    a_minute_until(&skiff, || shares.given_a_session("osprey", LAST)).await;
    assert!(
        !given(&shares, "osprey", QUEST),
        "the quest stays taken back from osprey, whatever it tells"
    );
    let again = [line, sworn_placed("tern", "osprey", NEXT)];
    tells_sworn(&shares, "osprey", &again);
    a_minute_until(&skiff, || shares.given_a_session("osprey", NEXT)).await;
    assert!(
        !given(&shares, "osprey", QUEST),
        "and at the minute after, told again"
    );
}

// The line is the word of the worker that left, and gives no more
// than that worker holds: a quest a person took back from a name
// gives nothing by what the machine under it swore before, which
// is what stops the lines of a machine gone giving once another
// stands at a place of its name.
#[tokio::test]
async fn a_line_of_a_hypha_taken_back_from_the_placed_worker_that_swore_it_gives_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _store, shares) = skiff_whose_placed_tern_is_gone(dir.path());
    shares.take_back("tern", QUEST).expect("taken back");
    let told = [
        sworn_placed("tern", "osprey", QUEST),
        sworn_placed("tern", "osprey", LAST),
    ];
    tells_sworn(&shares, "osprey", &told);
    a_minute_until(&skiff, || shares.given_a_session("osprey", LAST)).await;
    assert!(
        !given(&shares, "osprey", QUEST),
        "a quest tern holds no longer gives osprey nothing by tern's word"
    );
}
