//! What a node does of a carry between two workers it made where
//! the worker the session left is gone before the node hears it:
//! it gives by the line that worker swore to, which the worker the
//! session went to tells it, and by nothing else that worker says.
//!
//! The cases lay what skiff's end of osprey's link keeps of what
//! osprey told, as that end writes it, and skiff's secret, as its
//! node keeps it, and swear each line as a worker's end does: so
//! they hold the file's place, the line's words and the hash to
//! what a machine running other code than this writes.

use super::*;

/// Skiff's secret, by which each worker it made is said a key.
const SECRET: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

/// A secret skiff never kept.
const ANOTHERS: &str = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";

/// What a key is derived under, of a machine's secret.
const CONTEXT: &str = "mycelium 2026-12-17 the key a made worker swears its carries by";

/// A line that says a session on `quest` left `from` for `to`,
/// hashed under the key a machine whose secret is `secret` says
/// the worker `holder`.
fn sworn_under((secret, holder): (&str, &str), from: &str, to: &str, quest: &str) -> Value {
    let secret = blake3::Hash::from_hex(secret).expect("a secret is 64 hex digits");
    let under = blake3::derive_key(CONTEXT, secret.as_bytes());
    let key = blake3::keyed_hash(&under, holder.as_bytes());
    let words = [from, to, quest, "s1", "2026-11-16T08:05:00Z"];
    let mut hasher = blake3::Hasher::new_keyed(key.as_bytes());
    for word in words {
        hasher.update(&(word.len() as u64).to_le_bytes());
        hasher.update(word.as_bytes());
    }
    json!({
        "from": from, "to": to, "quest": quest, "session": words[3], "at": words[4],
        "sworn": hasher.finalize().to_hex().as_str(),
    })
}

/// The line `from` swears under the key skiff said it.
fn sworn(from: &str, to: &str, quest: &str) -> Value {
    sworn_under((SECRET, from), from, to, quest)
}

/// Keeps `lines` as the sworn lines `teller` told skiff of, as
/// skiff's end of that machine's link keeps them.
fn tells_sworn(shares: &Places, teller: &str, lines: &[Value]) {
    let folder = shares.state.join("sworn-told");
    fs::create_dir_all(&folder).expect("its folder");
    fs::write(folder.join(teller), Value::from(lines.to_vec()).to_string())
        .expect("what it told is kept");
}

/// Skiff as [`skiff_that_made_two`] leaves it, keeping [`SECRET`],
/// once tern is gone: its link ended, its machine let go, and
/// nothing told under its name.
fn skiff_whose_tern_is_gone(dir: &Path) -> (Shared<Memory>, Memory, Places) {
    let (skiff, store, shares) = skiff_that_made_two(dir);
    fs::create_dir_all(&shares.state).expect("its state");
    fs::write(shares.state.join("sworn-secret"), format!("{SECRET}\n")).expect("its secret");
    store.mark_worker("tern", false);
    store.remove_machine("tern").expect("tern is let go");
    (skiff, store, shares)
}

/// Whether skiff gave `to` anything of `quest`.
fn given(shares: &Places, to: &str, quest: &str) -> bool {
    shares.given(to, quest) || shares.given_a_session(to, quest) || shares.given_to_write(to, quest)
}

// A worker carries a session to the worker beside it while the
// machine that made both is silent, and is stopped before that
// machine answers again: nobody is left to tell of the carry but
// the worker it went to, so what the session wrote there came home
// by no road.
#[tokio::test]
async fn a_carry_a_gone_worker_swore_to_gives_the_worker_it_went_to_a_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _store, shares) = skiff_whose_tern_is_gone(dir.path());
    tells_sworn(&shares, "osprey", &[sworn("tern", "osprey", QUEST)]);
    a_minute_until(&skiff, || {
        shares.given_a_session_for_a_carry("osprey", QUEST)
    })
    .await;
    assert!(
        !shares.given_to_write("osprey", QUEST) && !shares.given_attachments("osprey", QUEST),
        "osprey is given a session, the carry's own, and not the quest whole"
    );
}

// What the gift is for: the record the session writes where its
// carry landed comes home over that worker's own link, though the
// worker it left is gone.
#[tokio::test]
async fn what_a_session_writes_where_a_sworn_carry_landed_comes_home() {
    const PLANNED: &str = "plans/PLAN-20261203-WRITES.md";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _store, shares) = skiff_whose_tern_is_gone(dir.path());
    let ospreys = shares_in(&dir.path().join("ospreys"));
    shares_a_quest(&ospreys, QUEST);
    let plan = ospreys.record(QUEST).join(PLANNED);
    fs::create_dir_all(plan.parent().expect("a file has a folder")).expect("its folder");
    fs::write(plan, "# A plan begun on osprey\n").expect("the session writes");
    // Skiff's end of its link with osprey and osprey's, each looking
    // and hearing the other until neither has more to say.
    let talk = || {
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
        fs::read_to_string(shares.record(QUEST).join(PLANNED)).ok()
    };
    assert_eq!(
        talk(),
        None,
        "a worker given nothing of a quest has nothing it wrote of it taken"
    );
    tells_sworn(&shares, "osprey", &[sworn("tern", "osprey", QUEST)]);
    a_minute_until(&skiff, || shares.given_a_session("osprey", QUEST)).await;
    assert_eq!(
        talk().as_deref(),
        Some("# A plan begun on osprey\n"),
        "once osprey told what tern swore, what the session wrote on osprey comes home"
    );
}

// The worker a session went to says so itself, and any worker could
// say so of any quest a worker beside it writes: its word alone
// gives it nothing, and nor does a hash no key of skiff's made.
#[tokio::test]
async fn a_workers_bare_claim_of_a_carry_to_it_gives_it_nothing() {
    const BARE: &str = "QEST-20261115-MOORED";
    const UNHASHED: &str = "QEST-20261115-ANCHOR";
    const ANOTHER_KEY: &str = "QEST-20261115-BEACON";
    const OSPREYS_KEY: &str = "QEST-20261115-CHARTS";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _store, shares) = skiff_whose_tern_is_gone(dir.path());
    for quest in [BARE, UNHASHED, ANOTHER_KEY, OSPREYS_KEY] {
        shares_a_quest(&shares, quest);
        shares.give_to_write("tern", quest).expect("given to tern");
    }
    let mut unhashed = sworn("tern", "osprey", UNHASHED);
    unhashed["sworn"] = json!("0".repeat(64));
    let told = [
        left_for("tern", "osprey", BARE),
        unhashed,
        sworn_under((ANOTHERS, "tern"), "tern", "osprey", ANOTHER_KEY),
        // The one key osprey holds is its own.
        sworn_under((SECRET, "osprey"), "tern", "osprey", OSPREYS_KEY),
        sworn("tern", "osprey", LAST),
    ];
    tells_sworn(&shares, "osprey", &told);
    a_minute_until(&skiff, || shares.given_a_session("osprey", LAST)).await;
    for (quest, what) in [
        (BARE, "a carry's line that bears no hash"),
        (UNHASHED, "a line whose hash is of nothing"),
        (ANOTHER_KEY, "a line sworn under a key skiff never said"),
        (OSPREYS_KEY, "a line osprey hashed under its own key"),
    ] {
        assert!(
            !given(&shares, "osprey", quest),
            "{what} gives osprey nothing of it"
        );
    }
}

// A line is sworn of one carry: to one machine, of one quest. Told
// by another machine, or with either word changed, it is a line
// nobody swore.
#[tokio::test]
async fn a_line_sworn_for_another_machine_or_another_quest_gives_nothing() {
    const TO_KESTREL: &str = "QEST-20261115-MOORED";
    const RENAMED: &str = "QEST-20261115-ANCHOR";
    const REQUESTED: &str = "QEST-20261115-BEACON";
    const UNGIVEN: &str = "QEST-20261115-CHARTS";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store, shares) = skiff_whose_tern_is_gone(dir.path());
    let gull = facts::measure("gull", &facts::Sources::nowhere());
    store.put_machine(&gull).expect("the machine is known");
    store.mark_worker("gull", true);
    for quest in [TO_KESTREL, RENAMED, REQUESTED] {
        shares_a_quest(&shares, quest);
        shares.give_to_write("tern", quest).expect("given to tern");
    }
    shares_a_quest(&shares, UNGIVEN);
    // A line tern swore of a carry to gull, as osprey tells it, and
    // again with osprey written where it went.
    let to_gull = sworn("tern", "gull", RENAMED);
    let mut renamed = to_gull.clone();
    renamed["to"] = json!("osprey");
    // A line tern swore of one quest, with another written in.
    let mut requested = sworn("tern", "osprey", QUEST);
    requested["quest"] = json!(REQUESTED);
    let told = [
        to_gull,
        renamed,
        requested,
        sworn("tern", "osprey", UNGIVEN),
        sworn("tern", "osprey", LAST),
    ];
    tells_sworn(&shares, "osprey", &told);
    // One kestrel tells, which is no worker of skiff's.
    tells_sworn(&shares, "kestrel", &[sworn("tern", "kestrel", TO_KESTREL)]);
    a_minute_until(&skiff, || shares.given_a_session("osprey", LAST)).await;
    for (to, quest, what) in [
        ("osprey", RENAMED, "a line sworn of a carry to gull"),
        ("gull", RENAMED, "a line osprey tells of a carry to gull"),
        ("osprey", REQUESTED, "a line sworn of another quest"),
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
// than any line, however often the worker tells it: a line told
// again after `mycelium unshare --from` gives nothing.
#[tokio::test]
async fn a_sworn_line_told_again_after_a_person_took_the_quest_back_gives_nothing() {
    const NEXT: &str = "QEST-20261115-MOORED";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _store, shares) = skiff_whose_tern_is_gone(dir.path());
    shares_a_quest(&shares, NEXT);
    shares.give_to_write("tern", NEXT).expect("given to tern");
    let line = sworn("tern", "osprey", QUEST);
    tells_sworn(&shares, "osprey", std::slice::from_ref(&line));
    a_minute_until(&skiff, || shares.given_a_session("osprey", QUEST)).await;
    shares.take_back("osprey", QUEST).expect("taken back");
    tells_sworn(
        &shares,
        "osprey",
        &[line.clone(), sworn("tern", "osprey", LAST)],
    );
    a_minute_until(&skiff, || shares.given_a_session("osprey", LAST)).await;
    assert!(
        !given(&shares, "osprey", QUEST),
        "the quest stays taken back from osprey, whatever it tells"
    );
    tells_sworn(&shares, "osprey", &[line, sworn("tern", "osprey", NEXT)]);
    a_minute_until(&skiff, || shares.given_a_session("osprey", NEXT)).await;
    assert!(
        !given(&shares, "osprey", QUEST),
        "and at the minute after, told again"
    );
}

// The line is the word of the worker that left, and gives no more
// than that worker holds: a quest a person took back from it gives
// nothing by what it swore before.
#[tokio::test]
async fn a_line_of_a_quest_taken_back_from_the_worker_that_swore_it_gives_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _store, shares) = skiff_whose_tern_is_gone(dir.path());
    shares.take_back("tern", QUEST).expect("taken back");
    let told = [
        sworn("tern", "osprey", QUEST),
        sworn("tern", "osprey", LAST),
    ];
    tells_sworn(&shares, "osprey", &told);
    a_minute_until(&skiff, || shares.given_a_session("osprey", LAST)).await;
    assert!(
        !given(&shares, "osprey", QUEST),
        "a quest tern holds no longer gives osprey nothing by tern's word"
    );
}
