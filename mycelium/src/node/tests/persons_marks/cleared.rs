//! A clearing passed on, at the node that passes it: the person
//! clears, on wren, an ask of a session living on heron, which wren
//! knows only by the stub skiff's node told it. A clearing ends its
//! ask with no yes and no no and grants nothing, so skiff's node
//! passes it on as it does a pick and no wider: for the end of its
//! own link with wren, which it dialled by name, where wren's node
//! saw the person's own login clear and proved the surface that did.
//! In place of a shown choice it holds the clearing to an ask whose
//! open panel takes one, by the raising it names. The steer sent on
//! bears the surface wren's node proved, since its session takes a
//! clearing only on a mark that bears one. Each refusal and each
//! line of the log says a clearing by its own word.

use super::passed::{
    ON_HERON, WANT, asking, handed_to, passed, skiff_ending_wrens_link, turned_back, worded,
    worded_of,
};
use super::*;

/// What heron's session says of itself where its ask's open panel
/// takes a clearing.
fn asking_what_clears() -> Value {
    let mut says = asking();
    says["wants"]["ask"]["clears"] = json!(true);
    says
}

/// The person's clearing of the want as it was shown the third
/// time, as wren's node sends it across.
fn clearing() -> Value {
    json!({"act": "answer", "want": WANT, "raised": 3, "cleared": true, "from": "joel",
           "id": "talk-1"})
}

/// [`clearing`] saying `given` as its `word` too, or in place of
/// what it says there.
fn clearing_with(word: &str, given: Value) -> Value {
    let mut said = clearing();
    said[word] = given;
    said
}

/// What the log says of a clearing, each line that opens `ended`.
fn logged(ended: &str) -> Vec<String> {
    crate::lines::said_holding(&format!("relayed clearing {ended}: "))
}

/// Says each of `refused`, an ask to pass a steer on with the words
/// it is refused in and what it is, to a skiff that ends wren's
/// link and holds heron's session as `says`: each is refused in its
/// words, nothing is sent to heron and the log says no clearing
/// vouched.
async fn each_refused(says: &Value, refused: Vec<(Value, &str, &str)>) {
    turned_back(says, refused, "what skiff couldn't vouch").await;
    assert_eq!(
        logged("vouched"),
        Vec::<String>::new(),
        "wanted the log to say it vouched no clearing"
    );
}

// His Clear, pressed on the laptop for a cloud session the laptop
// knows by home's stub, was refused at home as no pick of a shown
// choice, so the ask stood on his list until he reached that
// session's window. Home's node now vouches a clearing as it does a
// pick and sends it to the session's machine, bearing the surface
// the laptop's node proved: the session's harness takes a clearing
// only on a mark that bears one. The log says one line of it,
// opening as no pick's does, and never what it cleared.
#[tokio::test]
async fn a_clearing_made_on_a_machine_this_node_dialled_by_name_is_sent_on_bearing_its_surface() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_ending_wrens_link(&dir, &asking_what_clears());
    let handed = skiff.asks.steering_as("heron");
    assert_eq!(
        said(&skiff, &passed(&clearing(), &json!({}))).await,
        json!({"Ok": {"Steered": {"machine": "heron"}}}),
        "wanted the clearing told on heron"
    );
    let handed = handed_to(&handed);
    let [cleared] = handed.as_slice() else {
        panic!("wanted heron's link handed the one clearing: {handed:?}");
    };
    assert_eq!(
        (
            cleared.checked,
            cleared.asked_as().0.as_deref(),
            cleared.passes_to()
        ),
        (true, Some("launcher"), None),
        "wanted it sent as one the person asked, by the surface wren proved, for heron itself"
    );
    assert_eq!(
        (
            &cleared.body["want"],
            &cleared.body["raised"],
            &cleared.body["cleared"],
            cleared.body.get("value"),
        ),
        (&json!(WANT), &json!(3), &json!(true), None),
        "wanted it sent as it was cleared, giving no choice"
    );
    assert_eq!(
        logged("vouched"),
        ["relayed clearing vouched: made on wren by its launcher, for HERON1 on heron"],
        "wanted one line of the log for the clearing vouched, opening as a clearing's"
    );
    assert_eq!(
        crate::lines::said_holding("relayed pick"),
        Vec::<String>::new(),
        "wanted the log to say a clearing as no pick"
    );
}

// A clearing takes down an open panel, and only an ask that says
// its panel takes one is cleared: a gate kept to its window, a row
// held for the person's word, several questions at once, and every
// ask of a harness from before the word say none. Sent on all the
// same, such a clearing would be set aside where it lands and the
// person told nothing, so the node turns it back in words that say
// where the ask is answered.
#[tokio::test]
async fn a_clearing_is_passed_on_only_for_an_ask_whose_open_panel_takes_one() {
    let mut said_false = asking();
    said_false["wants"]["ask"]["clears"] = json!(false);
    let mut said_in_words = asking();
    said_in_words["wants"]["ask"]["clears"] = json!("true");
    let mut no_ask = asking_what_clears();
    no_ask["wants"]
        .as_object_mut()
        .expect("a want is an object")
        .remove("ask");
    let takes_none = [
        (asking(), "an ask that says nothing of clearing"),
        (said_false, "an ask that says it takes none"),
        (said_in_words, "an ask that says so in any word but true"),
        (no_ask, "a want that says no ask"),
    ];
    for (says, what) in takes_none {
        let refused = vec![(passed(&clearing(), &json!({})), words::NO_CLEARING, what)];
        each_refused(&says, refused).await;
    }
}

// The raising a clearing names is the showing the person saw. An
// ask raised anew since, or asked no more, is not the one they
// cleared, and neither is a session the node holds no more: each is
// refused in words that say what to do now, and nothing is sent.
#[tokio::test]
async fn a_clearing_of_what_its_session_asks_no_more_is_refused_saying_what_to_do() {
    let bare = json!({});
    let of_another = clearing_with("want", json!("question@2026-12-17T08:00:00.000Z"));
    let refused = vec![
        (
            passed(&clearing_with("raised", json!(2)), &bare),
            words::CHANGED_CLEARING,
            "an ask raised anew",
        ),
        (
            passed(&of_another, &bare),
            words::CHANGED_CLEARING,
            "an ask it asks no more",
        ),
        (
            passed(&clearing(), &json!({"address": "HERON2"})),
            words::GONE,
            "a session it holds none of",
        ),
        (
            passed(&clearing(), &json!({"on": "gull"})),
            words::GONE,
            "a machine its session doesn't live on",
        ),
    ];
    each_refused(&asking_what_clears(), refused).await;
    let turned_back = logged("turned back");
    assert!(
        turned_back.len() == 4
            && turned_back
                .iter()
                .all(|line| line.contains("made on wren, for HERON") && !line.contains(WANT)),
        "wanted one line of the log for each clearing turned back, with why and never \
         what it cleared: {turned_back:?}"
    );
}

// Each term the node vouches a clearing by that the machine it was
// made on answers for, missing, is refused as a pick's is, in a
// clearing's own words: the person who pressed Clear is never told
// of a pick. And what says more than a clearing says, a choice, a
// look, words beside it or that it was typed, is no clearing and
// no pick.
#[tokio::test]
async fn a_clearing_the_node_cant_vouch_is_refused_in_a_clearings_own_words() {
    let bare = json!({});
    let mut of_a_look = clearing();
    let cleared = of_a_look.as_object_mut().expect("a clearing is an object");
    cleared.remove("want");
    cleared.insert("look".to_owned(), json!("L1"));
    let refused = vec![
        (
            passed(&clearing(), &json!({"dialled": false})),
            words::UNDIALLED_CLEARING,
            "a machine it didn't dial by name",
        ),
        (
            passed(&clearing(), &json!({"checked": false})),
            words::UNSEEN_CLEARING,
            "a clearing wren's node saw nobody make",
        ),
        (
            passed(&clearing_with("from", json!("OSPREY")), &bare),
            words::UNSEEN_CLEARING,
            "another writer's",
        ),
        (
            passed(&clearing(), &json!({"surface": null})),
            words::UNPROVED_SURFACE_CLEARING,
            "a clearing whose frame says no surface",
        ),
        (
            passed(&clearing_with("value", json!("ebb")), &bare),
            words::NO_PICK,
            "a clearing that gives a choice too",
        ),
        (
            passed(&clearing_with("other", json!("neap")), &bare),
            words::NO_PICK,
            "a clearing that gives words too",
        ),
        (
            passed(&clearing_with("by", json!("WCJQSG")), &bare),
            words::NO_PICK,
            "a word no clearing says",
        ),
        // A typed line's time is laid only where this node saw it
        // typed, and a surface another node proved is no such sight.
        (
            passed(&clearing_with("typed", json!(true)), &bare),
            words::NO_PICK,
            "a clearing that says it was typed",
        ),
        (passed(&of_a_look, &bare), words::NO_PICK, "a look cleared"),
    ];
    each_refused(&asking_what_clears(), refused).await;
    // A steer is read with no `typed` of another's saying, so one
    // that says it is a clearing still, turned back for the word.
    assert_eq!(
        logged("turned back").len(),
        5,
        "wanted one line of the log for each clearing turned back, the one that says it \
         was typed among them, and what is none said as none"
    );
}

// A refusal names up to three machines, each cut at 64 characters:
// a machine named past the cut is said back cut, in a clearing's
// words. Where each machine's name is 34, as a worker machine's
// is, each of a clearing's own is still one line under 240
// characters that ends on a way, and the longest, which names all
// three, ends on its way whole.
#[tokio::test]
async fn a_clearings_refusals_stay_under_240_characters_at_worker_machines_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_ending_wrens_link(&dir, &asking_what_clears());
    let long = |letter: &str| letter.repeat(64);
    let past_the_cut = "h".repeat(80);
    let ask = passed(&clearing(), &json!({"on": past_the_cut, "surface": null}));
    let said_cut = worded_of(words::UNPROVED_SURFACE_CLEARING, ON_HERON, &long("h"));
    refused_as(
        &said(&skiff, &ask).await,
        &said_cut,
        "a clearing by no surface for a machine named past the cut",
    );
    let worker = |letter: &str| letter.repeat(34);
    let at_workers = |refusal: &str| {
        refusal
            .replace("THERE", &worker("h"))
            .replace("HERE", &worker("s"))
            .replace("MACHINE", &worker("w"))
    };
    let own = [
        words::UNDIALLED_CLEARING,
        words::UNSEEN_CLEARING,
        words::UNPROVED_SURFACE_CLEARING,
        words::CHANGED_CLEARING,
        words::NO_CLEARING,
    ];
    for refusal in own {
        let said = at_workers(refusal);
        let way = said.rsplit_once(": ").map(|(_, way)| way);
        assert!(
            said.len() < 240 && way.is_some_and(|way| !way.is_empty()),
            "wanted one line under 240 characters that ends on a way, at names of 34: {said}"
        );
    }
    let longest = at_workers(words::UNPROVED_SURFACE_CLEARING);
    assert!(
        longest.len() == 239 && longest.ends_with(&format!(" or answer on {}", worker("h"))),
        "wanted the longest whole at three names of 34, its way last: {}",
        longest.len()
    );
}

// An approval's yes is given where it is asked, and no other
// machine's word passes one on. A clearing is the one answer to an
// approval that is safe to pass: it refuses the call its guard
// stopped and grants nothing. So an approval whose open panel takes
// a clearing is cleared from another machine, and a pick of the
// same ask is refused as before.
#[tokio::test]
async fn an_approval_whose_open_panel_takes_a_clearing_is_cleared_from_another_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut says = asking_what_clears();
    says["wants"]["kind"] = json!("approval");
    says["wants"]["ask"]["choices"] = json!([{"value": "yes"}, {"value": "no"}]);
    let skiff = skiff_ending_wrens_link(&dir, &says);
    let handed = skiff.asks.steering_as("heron");
    let yes = json!({"act": "answer", "want": WANT, "value": "yes", "raised": 3,
                     "from": "joel", "id": "talk-1"});
    let answer = said(&skiff, &passed(&yes, &json!({}))).await;
    refused_as(&answer, &worded(words::APPROVAL), "a yes to an approval");
    assert_eq!(
        said(&skiff, &passed(&clearing(), &json!({}))).await,
        json!({"Ok": {"Steered": {"machine": "heron"}}}),
        "wanted the approval's clearing told on heron"
    );
    let handed = handed_to(&handed);
    assert!(
        matches!(handed.as_slice(), [cleared] if cleared.body["cleared"] == json!(true)
            && cleared.body["act"] == json!("answer")
            && !cleared.body.contains_key("value")),
        "wanted heron sent the clearing alone, an answer that runs no act and gives no yes: \
         {handed:?}"
    );
}

// A clearing for a machine out of this node's reach was written
// nowhere, so it is no refusal of it: the node says it handed the
// clearing nowhere, in the words a pick's is said so by, and the
// machine it was made on keeps it to make again. The log says it
// as a clearing passed nowhere.
#[tokio::test]
async fn a_clearing_for_a_machine_out_of_reach_is_answered_as_handed_nowhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_ending_wrens_link(&dir, &asking_what_clears());
    let ask = passed(&clearing(), &json!({}));
    assert_eq!(
        said(&skiff, &ask).await,
        json!({"Err": "passed nowhere: no link reaches heron now"}),
        "wanted a clearing for a machine no link reaches said handed nowhere"
    );
    assert_eq!(
        logged("passed nowhere"),
        [
            "relayed clearing passed nowhere: made on wren, for HERON1 on heron: passed \
          nowhere: no link reaches heron now"
        ],
        "wanted the log to say the clearing passed nowhere, and why"
    );
}
