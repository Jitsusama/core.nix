//! What the machine a carried session left does with the carry's
//! trees where the arrival handed with an ask to take its scratch
//! names the archive it laid by its sum: skiff is the machine left,
//! tern the one that asks, and the `pi-carry` the test writes
//! answers a settling of the whole carry one way and the taking of
//! its scratch another.

use super::landed::{
    LEFT_FOR_ANOTHER, RUNS_HERE, TAKES_ONE, asked_to_take, one_taken, ran, skiff_left_its_scratch,
};
use super::*;

/// A sum as a landing says one.
const SUM: &str = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08";

/// The ask tern's node makes of the scratch HARBOR's session left,
/// its arrival naming the archive it laid as `sum`.
fn summed(sum: &str) -> Value {
    let taken = json!({"file": "s-harbour.tar", "bytes": 4096, "sha256": sum});
    let arrival = json!({"whole": true, "session": "s-harbour", "scratchTaken": taken});
    json!({"session": "s-harbour", "arrival": arrival, "from": MAKER})
}

/// What a stand-in answers that does `whole` asked to settle the
/// whole carry, and takes one entry of its scratch and keeps
/// another asked to take that.
fn trees_then_scratch(whole: &str) -> String {
    format!("case \"$*\" in\n*--landed) {TAKES_ONE} ;;\n*) {whole} ;;\nesac")
}

/// What a stand-in says that settles a carry, letting two trees go.
const SETTLES: &str = r#"echo '{"kind":"settled","session":"s-harbour","let":2}'"#;

/// The words `pi-carry` is asked in to settle HARBOR's whole carry,
/// and to take the scratch it left.
fn whole_then_landed() -> [String; 2] {
    let whole = format!("settle {HARBOUR} --session s-harbour");
    let landed = format!("{whole} --landed");
    [whole, landed]
}

/// A landing whose word is no sum hurries nothing: its carry waits
/// its day, and its scratch is judged as the ask alone judges it.
async fn a_word_that_is_no_sum_leaves_its_carry_to_its_day() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_left_its_scratch(dir.path(), &trees_then_scratch(SETTLES));
    assert_eq!(
        asked_to_take(&machine, summed("laid")).await,
        Ok(one_taken()),
        "the scratch is judged"
    );
    let [_, landed] = whole_then_landed();
    assert_eq!(given(dir.path()), [landed], "and no settling is asked");
    assert_eq!(
        kept_of_settling(dir.path()),
        Vec::<Value>::new(),
        "so no line of one is kept"
    );
}

// The day's settling waits a day from a carry's order, and the
// record a machine keeps of a session it carried says it whole only
// once a settling of its whole carry is known: so no record says
// whole inside the day, and a machine emptied can't be stopped by
// its records. A landing that names the archive it laid by its sum
// holds what left by more than its word, so its carry is settled
// whole at once, by the run its ask makes, its line kept as the
// day's is, and the scratch is taken only after; an ask made again
// settles nothing twice. A word that is no sum does none of it.
#[tokio::test]
async fn only_a_landing_that_hands_a_sum_has_the_carry_settled_whole_before_its_scratch() {
    a_word_that_is_no_sum_leaves_its_carry_to_its_day().await;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_left_its_scratch(dir.path(), &trees_then_scratch(SETTLES));
    assert_eq!(
        asked_to_take(&machine, summed(SUM)).await,
        Ok(one_taken()),
        "the scratch is answered as its pi-carry spoke of it"
    );
    let [whole, landed] = whole_then_landed();
    assert_eq!(
        given(dir.path()),
        [whole.clone(), landed.clone()],
        "the whole carry settled first, and the scratch taken after"
    );
    assert_eq!(
        ran(dir.path()).last().map(String::as_str),
        Some("none in /"),
        "the taking through the words declared for a run in no fence"
    );
    assert_eq!(
        kept_of_settling(dir.path()),
        [json!({"did": "settled", "let": 2})],
        "and the line the day's settling would keep is kept"
    );
    assert_eq!(
        asked_to_take(&machine, summed(SUM)).await,
        Ok(one_taken()),
        "asked again, the scratch is judged again"
    );
    assert_eq!(
        given(dir.path()),
        [whole, landed.clone(), landed],
        "and the carry, its answer kept, is settled no second time"
    );
}

// A sum takes no scratch of a carry that isn't settled. A settling
// that keeps no answer leaves the scratch where it is: nothing
// says the trees were judged, so nothing of the scratch is taken,
// and the ask is made again. And a carry the day's settling would
// not settle is settled by no sum either.
#[tokio::test]
async fn a_sum_takes_no_scratch_of_a_carry_that_isnt_settled() {
    a_sum_settles_nothing_of_a_session_back_here_or_carried_on_elsewhere().await;
    a_sum_settles_nothing_of_a_carry_kept_for_good().await;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_left_its_scratch(dir.path(), &trees_then_scratch("exit 64"));
    assert_eq!(
        asked_to_take(&machine, summed(SUM)).await,
        Err(
            "skiff settles a carry's trees before it takes the scratch it left, and no answer \
             of that settling could be kept, so the scratch stays; it is asked again"
                .to_owned()
        ),
        "its pi-carry refused the settling as put"
    );
    let [whole, _] = whole_then_landed();
    assert_eq!(given(dir.path()), [whole], "and nothing of the scratch ran");
    assert_eq!(
        kept_of_settling(dir.path()),
        Vec::<Value>::new(),
        "a settling refused as put keeps no line"
    );
}

/// Only what the day's settling would settle is settled so: the
/// newest carry of its session from here, whose session isn't seen
/// back here. A session that stands here, and one carried back and
/// on again to another machine than the one that asks, have nothing
/// settled and nothing taken, whatever sum the arrival names:
/// `pi-carry settle` would let go of trees the session works in.
async fn a_sum_settles_nothing_of_a_session_back_here_or_carried_on_elsewhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_left_its_scratch(dir.path(), &trees_then_scratch(SETTLES));
    seen_on(&machine, "s-harbour", "skiff");
    assert_eq!(
        asked_to_take(&machine, summed(SUM)).await,
        Err(RUNS_HERE.to_owned()),
        "its session stands on skiff"
    );
    carried(
        &machine,
        "s-harbour",
        ("skiff", BESIDE),
        Duration::from_secs(30),
    );
    seen_on(&machine, "s-harbour", MAKER);
    assert_eq!(
        asked_to_take(&machine, summed(SUM)).await,
        Err(LEFT_FOR_ANOTHER.to_owned()),
        "carried back and on again, its newest carry left for another machine than tern"
    );
    assert_eq!(
        given(dir.path()),
        Vec::<String>::new(),
        "and neither refusal ran a pi-carry"
    );
    assert_eq!(
        kept_of_settling(dir.path()),
        Vec::<Value>::new(),
        "so no line of a settling is kept"
    );
}

/// A carry whose trees are kept for good is settled no more by a
/// sum than by a session's ask, and its scratch is refused as it is
/// with no sum.
async fn a_sum_settles_nothing_of_a_carry_kept_for_good() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_left_its_scratch(dir.path(), &trees_then_scratch(SETTLES));
    let carries = kept::read(&machine.carries, jiff::Timestamp::MIN).expect("its carries read");
    let [carry] = carries.as_slice() else {
        panic!("skiff keeps the one carry, not {carries:?}");
    };
    let at = jiff::Timestamp::now().to_string();
    let why = "its trees are named amiss";
    let line = json!({"carry": carry.id, "at": at, "did": "kept", "why": why});
    fs::write(dir.path().join("settles.jsonl"), format!("{line}\n")).expect("its line is kept");
    assert_eq!(
        asked_to_take(&machine, summed(SUM)).await,
        Err(
            "skiff keeps that carry's trees for good (its trees are named amiss); they stay \
             until that session, carried back to skiff, lets them go there itself"
                .to_owned()
        ),
        "refused as a taking of it is with no sum"
    );
    assert_eq!(
        given(dir.path()),
        Vec::<String>::new(),
        "and no pi-carry ran"
    );
}
