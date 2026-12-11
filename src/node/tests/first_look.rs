//! Whether this boot's first look at the sessions the boot before
//! it ended is over, as this machine's own record says it.
//!
//! A shell that brings its person's sessions back begins the ones
//! its node won't. A session its node keeps no line of says
//! nothing of a return, so on 11 December 2026 such a shell could
//! not tell one its node would never begin from one the node had
//! not read yet. These hold the node to saying on its machine's
//! own record when its first look of this boot is over: not
//! before, once every row says its return, and at once where a
//! node started again in the same boot finds it kept.

use super::begins_again::{asked, begun, booted, left_by_a_boot};
use super::*;

/// What skiff's own record, as the daemon interface holds it, says
/// of this boot's first look.
fn over(skiff: &Shared<Memory>) -> Value {
    let key = format!("machine:{}", skiff.machine);
    if !skiff.machine_records().contains_key(&key) {
        // Measured once, as a node is by its first minute.
        skiff.keep_measured(&skiff.measure());
    }
    let machines = skiff.machine_records();
    let own = machines.get(&key);
    let own = own.unwrap_or_else(|| panic!("its own record among {:?}", machines.keys()));
    own["first_look_over"].clone()
}

/// Waits until skiff's own record says its first look is over.
async fn is_over(skiff: &Shared<Memory>) {
    tokio::time::timeout(PATIENCE, async {
        while over(skiff) != json!(true) {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("its record says its first look is over");
}

/// What the row skiff holds of `session` says of its return.
fn returns(skiff: &Shared<Memory>, session: &str) -> Value {
    let sessions = skiff.lock().state.sessions();
    let one = sessions.iter().find(|one| easing::id(one) == session);
    let one = serde_json::to_value(one.expect("its row")).expect("a row in JSON");
    one["returning"].clone()
}

// The mark that a boot's first look is over lies beside the lines
// of the node's holds, under a name no hold's line has. A build
// from before the mark reads that folder too, as where the
// person's machine goes back to one: it reads the mark as no line,
// tells of it nothing, and begins the one session a line is kept
// of.
#[tokio::test]
async fn a_mark_beside_the_kept_lines_is_read_as_no_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "m1", ("s-one", "LANE01"), &none);
    let kept = dir.path().join("comes-back");
    fs::write(kept.join("first-look"), "an-earlier-boot\n").expect("a mark");
    fs::write(kept.join(".first-look.new"), "half").expect("a mark half written");
    let asks: Request = serde_json::from_value(json!("HoldsKept")).expect("an ask");
    let told = serde_json::to_value(skiff.answer(asks)).expect("an answer in JSON");
    let told = told["Ok"]["HoldsKept"].as_array().expect("a list").clone();
    assert_eq!(told.len(), 1, "one line is told, and no mark: {told:?}");
    assert_eq!(told[0]["session"], "s-one", "{told:?}");
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    asked(dir.path(), "m1").await;
    assert_eq!(given_after(&given[0], "--session"), "s-one", "{given:?}");
    assert!(
        kept.join("first-look").exists(),
        "and the mark is left there"
    );
}
