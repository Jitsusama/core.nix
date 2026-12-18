//! A pick passed on, at the node that passes it: the person picks,
//! on wren, an answer for a session living on heron, which wren
//! knows only by the stub skiff's node told it. The end of skiff's
//! link with wren hands skiff's node the pick, and skiff's node
//! sends it on to heron as the person's own only where it can hold
//! to all of it: the asker is that link's end by the kernel's
//! marks, skiff dialled wren itself by a line that names it,
//! wren's node saw the person's own login make the pick and proved
//! the surface that made it, and the pick gives one of the choices
//! the session's ask shows now, or `seen` of a look it shows. Any other is refused in one line
//! that ends on where the person answers, and a pick for a machine
//! out of skiff's reach is handed nowhere, in words that open so.

use super::super::carried::ends_link;
use super::*;

/// The address heron's session goes by.
pub(super) const ON_HERON: &str = "HERON1";

/// The want heron's session asks its person by.
pub(super) const WANT: &str = "question@2026-12-17T09:30:00.000Z";

/// What heron's session says of itself, as skiff's node holds it:
/// it asks its person to pick one of two, shown for the third
/// time, and shows them a look, for the second.
pub(super) fn asking() -> Value {
    json!({
        "session": "h-1", "addresses": [ON_HERON], "groups": [],
        "busy": false, "state": "listening", "at": jiff::Timestamp::now().to_string(),
        "wants": {
            "id": WANT, "kind": "question", "since": "2026-12-17T09:30:00.000Z",
            "said": "Which tide?",
            "ask": {"choices": [{"value": "ebb"}, {"value": "flood"}], "raised": 3},
        },
        "looks": [{
            "id": "L1", "title": "The chart", "kind": "file",
            "target": "/work/chart.md", "at": "2026-12-17T09:10:00.000Z", "raised": 2,
        }],
    })
}

/// Skiff's node under `dir`, holding heron's session as `says`
/// and reaching heron by no link yet, as it answers the end of
/// its own link with wren.
pub(super) fn skiff_ending_wrens_link(dir: &Path, says: &Value) -> Shared<Memory> {
    let mut skiff = forking_skiff(dir, &[], By::Person);
    (skiff.store)
        .put_presence("h-1", "heron", says)
        .expect("heron's session is kept");
    skiff.read_sessions();
    skiff.steers = dir.join("steer");
    let mut end = ends_link(&skiff, "wren");
    let own = i32::try_from(std::process::id()).expect("a pid");
    (end.client, end.client_started) = (Some(own), Some(4242));
    end
}

/// The person's pick of `value` for the want as it was shown the
/// third time, as wren's node sends it across.
fn pick(value: &str) -> Value {
    json!({"act": "answer", "want": WANT, "value": value, "raised": 3, "from": "joel",
           "id": "talk-1"})
}

/// The ask to pass `steer` on, made on wren for heron's session,
/// which wren's node checked and proved its launcher made and
/// skiff dialled wren for by name, each word of `other` said in
/// place of what it would say.
pub(super) fn passed(steer: &Value, other: &Value) -> Value {
    let mut passed = json!({"from": "wren", "address": ON_HERON, "steer": steer,
                            "on": "heron", "checked": true, "dialled": true,
                            "surface": "launcher"});
    for (word, said) in other.as_object().into_iter().flatten() {
        passed[word] = said.clone();
    }
    json!({ "SteerPassed": passed })
}

/// `refusal` as skiff says it of a pick made on wren for
/// `address` on the machine `on`.
pub(super) fn worded_of(refusal: &str, address: &str, on: &str) -> String {
    // THERE holds HERE's letters, so it is named first.
    let named = [
        ("THERE", on),
        ("HERE", "skiff"),
        ("MACHINE", "wren"),
        ("ADDRESS", address),
    ];
    let name = |said: String, (word, named): (&str, &str)| said.replace(word, named);
    named.into_iter().fold(refusal.to_owned(), name)
}

/// `refusal` as skiff says it of a pick made on wren for
/// [`ON_HERON`] on heron.
pub(super) fn worded(refusal: &str) -> String {
    worded_of(refusal, ON_HERON, "heron")
}

/// The steers `handed` holds, as heron's link was handed them.
pub(super) fn handed_to(handed: &Mutex<Vec<Steer>>) -> Vec<Steer> {
    handed.lock().expect("the steers handed on").clone()
}

// The person picked on the laptop, for a cloud session the laptop
// knows by home's stub, and home's link's end refused the pick as
// one it passes on to nobody yet. Home's node now takes it from
// that end, vouches it and sends it to the session's machine as a
// steer the person asked at home is: checked, and by no surface,
// since the surface that made it is another machine's. The log
// says it vouched one, with where it was made and by what, and
// never what was picked.
#[tokio::test]
async fn a_pick_made_on_a_machine_this_node_dialled_by_name_is_vouched_and_sent_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_ending_wrens_link(&dir, &asking());
    let handed = skiff.asks.steering_as("heron");
    let launched = passed(&pick("ebb"), &json!({}));
    assert_eq!(
        said(&skiff, &launched).await,
        json!({"Ok": {"Steered": {"machine": "heron"}}}),
        "wanted the pick told on heron, by no surface of skiff's"
    );
    let seen = json!({"act": "answer", "look": "L1", "value": "seen", "raised": 2,
                      "from": "joel", "id": "talk-2"});
    assert_eq!(
        said(&skiff, &passed(&seen, &json!({"surface": "page"}))).await,
        json!({"Ok": {"Steered": {"machine": "heron"}}}),
        "wanted a look said seen told on heron too"
    );
    let handed = handed_to(&handed);
    let [picked, looked] = handed.as_slice() else {
        panic!("wanted heron's link handed the two picks: {handed:?}");
    };
    assert_eq!(
        (picked.checked, picked.asked_as().0, picked.passes_to()),
        (true, None, None),
        "wanted it sent as one the person asked, by no surface and for heron itself"
    );
    assert_eq!(
        (
            &picked.body["want"],
            &picked.body["value"],
            &looked.body["look"]
        ),
        (&json!(WANT), &json!("ebb"), &json!("L1")),
        "wanted each sent as it was picked"
    );
    let vouched = crate::lines::said_holding("relayed pick vouched: ");
    assert_eq!(
        vouched,
        [
            "relayed pick vouched: made on wren by its launcher, for HERON1 on heron",
            "relayed pick vouched: made on wren by its page, for HERON1 on heron",
        ],
        "wanted one line of the log for each pick vouched, naming no choice"
    );
}

// A session's process reaches the node's socket too and can say a
// link's words, and what a link's end says of itself proves
// nothing. So the node passes a pick on only for the process the
// kernel marks the end of its own link with the machine the pick
// was made on: not for a session's process, nor for the end of
// its link with another machine.
#[tokio::test]
async fn a_pick_is_passed_on_only_for_the_end_of_the_link_with_the_machine_it_was_made_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let wrens = skiff_ending_wrens_link(&dir, &asking());
    let handed = wrens.asks.steering_as("heron");
    let unproved = worded(words::UNPROVED_PASSER);
    let ask = passed(&pick("ebb"), &json!({}));
    let own = i32::try_from(std::process::id()).expect("a pid");
    let mut session = wrens.clone();
    (session.client, session.client_started) = (Some(own), None);
    let answer = said(&session, &ask).await;
    refused_as(&answer, &unproved, "an asker whose start nothing tells");
    let from_tern = passed(&pick("ebb"), &json!({"from": "tern"}));
    let answer = said(&wrens, &from_tern).await;
    refused_as(
        &answer,
        &unproved,
        "the end of its link with another machine",
    );
    assert_eq!(
        handed_to(&handed),
        Vec::<Steer>::new(),
        "wanted nothing sent to heron for an asker that isn't proved"
    );
}

// A machine's node tells the person's own login by less than it
// proves a surface by: on a Mac a process an agent's session left
// behind reads as that login. So what a node passes on for another
// machine is only a pick that machine's node proved a surface of
// the person's made. One whose frame bears none, as a bare
// command's does, is turned back to the desk's row, whatever else
// holds of it, and nothing is sent.
#[tokio::test]
async fn a_pick_that_bears_no_proved_surface_is_turned_back_to_the_desks_row() {
    let unsaid = json!({"from": "wren", "address": ON_HERON, "steer": pick("ebb"),
                        "on": "heron", "checked": true, "dialled": true});
    let refused = vec![
        (
            json!({ "SteerPassed": unsaid }),
            words::UNPROVED_SURFACE,
            "a pick whose frame says no surface",
        ),
        (
            passed(&pick("ebb"), &json!({"surface": null})),
            words::UNPROVED_SURFACE,
            "a pick whose frame says its surface is none",
        ),
        (
            passed(&pick("neap"), &json!({"surface": null})),
            words::UNPROVED_SURFACE,
            "a pick by no surface, of a choice the ask doesn't show",
        ),
    ];
    assert!(
        words::UNPROVED_SURFACE.contains(": pick it on the desk's row, or answer on "),
        "wanted the line's way to open on the desk's row"
    );
    each_refused(refused).await;
}

/// Says each of `refused`, a passed pick with the words it is
/// refused in and what it is, to a skiff that ends wren's link and
/// holds heron's asking session: each is refused in its words,
/// nothing is sent to heron and the log says no pick vouched.
async fn each_refused(refused: Vec<(Value, &str, &str)>) {
    turned_back(&asking(), refused, "a pick skiff couldn't vouch").await;
    assert_eq!(
        crate::lines::said_holding("relayed pick vouched: "),
        Vec::<String>::new(),
        "wanted the log to say it vouched none"
    );
}

/// Says each of `refused`, an ask to pass a steer on with the words
/// it is refused in and what it is, to a skiff that ends wren's
/// link and holds heron's session as `says`: each is refused in its
/// words and nothing is sent to heron, of `unvouched` as a failure
/// names it.
pub(super) async fn turned_back(says: &Value, refused: Vec<(Value, &str, &str)>, unvouched: &str) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_ending_wrens_link(&dir, says);
    let handed = skiff.asks.steering_as("heron");
    for (ask, why, what) in refused {
        let of = |word: &str| ask["SteerPassed"][word].as_str().unwrap_or_default();
        let named = worded_of(why, of("address"), of("on"));
        refused_as(&said(&skiff, &ask).await, &named, what);
    }
    assert_eq!(
        handed_to(&handed),
        Vec::<Steer>::new(),
        "wanted nothing sent to heron of {unvouched}"
    );
}

// Each term the node vouches a pick by that the machine it was
// made on answers for, missing: a machine it didn't dial by name,
// a pick that machine's node didn't see the person make, and what
// is no pick. Each is refused in the page's words, one line that
// ends on where the person answers, and nothing is sent.
#[tokio::test]
async fn a_pick_the_node_cant_vouch_is_refused_saying_where_the_person_answers() {
    let bare = json!({});
    let mut in_words = pick("ebb");
    in_words["other"] = json!("neap");
    let mut with_words = pick("ebb");
    with_words["text"] = json!("and hurry");
    let mut by_order = pick("ebb");
    by_order["by"] = json!("WCJQSG");
    let mut anothers = pick("ebb");
    anothers["from"] = json!("OSPREY");
    let unsaid = |says: Value| {
        let mut ask = json!({"from": "wren", "address": ON_HERON, "steer": pick("ebb"),
                             "on": "heron"});
        for (word, said) in says.as_object().into_iter().flatten() {
            ask[word] = said.clone();
        }
        json!({ "SteerPassed": ask })
    };
    let refused = vec![
        (
            passed(&pick("ebb"), &json!({"dialled": false})),
            words::UNDIALLED,
            "a machine it didn't dial by name",
        ),
        (
            passed(&pick("ebb"), &json!({"dialled": "yes"})),
            words::UNDIALLED,
            "a dial said in any word but true",
        ),
        (
            unsaid(json!({"checked": true})),
            words::UNDIALLED,
            "a dial its end left unsaid",
        ),
        (
            passed(&pick("ebb"), &json!({"checked": false})),
            words::UNSEEN,
            "a pick wren's node saw nobody make",
        ),
        (
            unsaid(json!({"dialled": true})),
            words::UNSEEN,
            "a pick nothing says wren's node saw made",
        ),
        (passed(&anothers, &bare), words::UNSEEN, "another writer's"),
        (
            passed(&in_words, &bare),
            words::NO_PICK,
            "the person's words",
        ),
        (
            passed(&with_words, &bare),
            words::NO_PICK,
            "words beside it",
        ),
        (
            passed(&by_order, &bare),
            words::NO_PICK,
            "a word no pick says",
        ),
        (
            passed(&json!({"text": "carry on", "from": "joel"}), &bare),
            words::NO_PICK,
            "words alone",
        ),
    ];
    each_refused(refused).await;
}

// And each term the session itself answers for, missing: a choice
// the ask doesn't show, an ask or a look raised anew or gone, and
// a session the node holds no more. Each is refused in the page's
// words, saying what to do now, and nothing is sent.
#[tokio::test]
async fn a_pick_of_what_its_session_shows_no_more_is_refused_saying_what_to_do() {
    let bare = json!({});
    let mut raised_before = pick("ebb");
    raised_before["raised"] = json!(2);
    let mut of_another = pick("ebb");
    of_another["want"] = json!("question@2026-12-17T08:00:00.000Z");
    let seen = |look: &str, value: &str, raised: u64| {
        json!({"act": "answer", "look": look, "value": value, "raised": raised,
               "from": "joel"})
    };
    let refused = vec![
        (
            passed(&pick("neap"), &bare),
            words::UNSHOWN,
            "no shown choice",
        ),
        (
            passed(&raised_before, &bare),
            words::CHANGED,
            "an ask raised anew",
        ),
        (
            passed(&of_another, &bare),
            words::CHANGED,
            "an ask it asks no more",
        ),
        (
            passed(&seen("L1", "seen", 1), &bare),
            words::CHANGED,
            "a look shown anew",
        ),
        (
            passed(&seen("L9", "seen", 2), &bare),
            words::CHANGED,
            "a look it shows no more",
        ),
        (
            passed(&seen("L1", "kept", 2), &bare),
            words::UNSHOWN,
            "a look answered by more than seen",
        ),
        (
            passed(&pick("ebb"), &json!({"address": "HERON2"})),
            words::GONE,
            "a session it holds none of",
        ),
        (
            passed(&pick("ebb"), &json!({"on": "gull"})),
            words::GONE,
            "a machine its session doesn't live on",
        ),
    ];
    each_refused(refused).await;
}

// A yes to an approval, or to a call held for the person, is
// given where it is asked: no other machine's word passes one on,
// whatever choices the ask shows.
#[tokio::test]
async fn a_yes_to_an_approval_is_passed_on_from_no_other_machine() {
    for held in [false, true] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let dir = fs::canonicalize(dir.path()).expect("its whole path");
        let mut says = asking();
        if held {
            says["wants"]["held"] = json!(true);
        } else {
            says["wants"]["kind"] = json!("approval");
        }
        says["wants"]["ask"]["choices"] = json!([{"value": "yes"}, {"value": "no"}]);
        let skiff = skiff_ending_wrens_link(&dir, &says);
        let handed = skiff.asks.steering_as("heron");
        let answer = said(&skiff, &passed(&pick("yes"), &json!({}))).await;
        refused_as(&answer, &worded(words::APPROVAL), "a yes to an approval");
        assert_eq!(
            handed_to(&handed),
            Vec::<Steer>::new(),
            "wanted no yes sent to heron"
        );
    }
}

// A pick for a machine out of this node's reach was written
// nowhere, so it is no refusal of the person's answer: the node
// says it handed the pick nowhere, in words that open so, and the
// machine it was made on keeps it to make again. So where the
// session is listed only as out of reach, and where no link
// reaches its machine.
#[tokio::test]
async fn a_pick_for_a_machine_out_of_reach_is_answered_as_handed_nowhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_ending_wrens_link(&dir, &asking());
    let ask = passed(&pick("ebb"), &json!({}));
    assert_eq!(
        said(&skiff, &ask).await,
        json!({"Err": "passed nowhere: no link reaches heron now"}),
        "wanted a pick for a machine no link reaches said handed nowhere"
    );
    let handed = skiff.asks.steering_as("heron");
    let since = jiff::Timestamp::now().as_millisecond() - 60_000;
    skiff.store.miss_unreachable("h-1", "heron", since, None);
    skiff.read_sessions();
    assert_eq!(
        said(&skiff, &ask).await,
        json!({"Err": "passed nowhere: heron is out of reach, so HERON1 can't be told now"}),
        "wanted a pick for a session listed only as out of reach said handed nowhere"
    );
    assert_eq!(
        handed_to(&handed),
        Vec::<Steer>::new(),
        "wanted nothing handed to heron's link for a session out of reach"
    );
}

// An ask of the wrong shape is refused in the page's words, as
// each ask of a mark is, and never in a parser's.
#[tokio::test]
async fn a_pick_passed_on_in_the_wrong_shape_is_refused_in_the_pages_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_ending_wrens_link(&dir, &asking());
    let bare = json!({});
    let wrong = [
        (json!({"SteerPassed": {"from": "wren"}}), words::PASSED_ALL),
        (passed(&json!("ebb"), &bare), words::PASSED_STEER),
        (
            passed(&json!({"value": "c".repeat(16_373)}), &bare),
            words::PASSED_STEER,
        ),
        (
            passed(&pick("ebb"), &json!({"on": "../heron"})),
            words::PASSED_ON,
        ),
        (
            passed(&pick("ebb"), &json!({"from": "../wren"})),
            words::FROM,
        ),
        (
            passed(&pick("ebb"), &json!({"address": "HER ON"})),
            words::ADDRESS,
        ),
    ];
    for (ask, why) in wrong {
        refused_as(&said(&skiff, &ask).await, why, &ask.to_string());
    }
}
