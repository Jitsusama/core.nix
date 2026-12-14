//! What an end keeps of the holds a far session stood in before, and
//! of how bringing it back stands.
//!
//! On 10 December 2026 the person's buffers of sessions on another
//! machine could not be opened after that machine booted: each named
//! a hold the boot had ended, and only that machine's own row of the
//! session said which hold stood in its place. So an end says the
//! two beside the session's presence, as words of its frame, and the
//! end that hears them lays them in the body it keeps under names of
//! the link's own. These tests say each frame by its words, as a
//! build from before them would hear it, and hold the hearing end to
//! what a node says of its own machine: the words are the frame's
//! and never the body's, each hold an id a hold could have, and a
//! word this build can't read costs that word and never the
//! presence.

use super::*;

/// The name the holds before are kept under in a presence's body, as
/// it is ruled, spelt here so these tests name nothing that came
/// with it.
const BEFORE_AS: &str = "heldBeforeAs";

/// The name a return is kept under, spelt here likewise.
const RETURNING_AS: &str = "returningAs";

/// The line that says `session` as kestrel says a presence, its
/// body `body` with its id, and `beside` the frame's other words.
fn presence_of(session: &str, mut body: Value, beside: &Value) -> String {
    body["session"] = json!(session);
    let mut said = json!({"session": session, "body": body});
    for (word, value) in beside.as_object().expect("the frame's words") {
        said[word] = value.clone();
    }
    format!("{}\n", json!({"Presence": said}))
}

/// The body skiff keeps of each session once kestrel, the far end of
/// its link, has said each of `lines` after its hello, by its id.
async fn kept_once_said(lines: &[String]) -> BTreeMap<String, Value> {
    kept_once_said_to(Memory::default(), false, lines).await
}

/// As [`kept_once_said`], skiff's store being `skiff`, with whatever
/// sessions of its own it holds, and kestrel being a worker of
/// skiff's where `worker`.
async fn kept_once_said_to(
    skiff: Memory,
    worker: bool,
    lines: &[String],
) -> BTreeMap<String, Value> {
    let shaped = move |connection| Connection {
        worker,
        ..connection
    };
    let (_skiff_end, _far_reading, mut far_writing) = skiff_over(skiff.clone(), shaped, None);
    let have = Frame::Have {
        messages: Vec::new(),
        living: Some(Vec::new()),
    };
    says(
        &mut far_writing,
        &[Frame::Hello(realm("kestrel").hello()), have],
    )
    .await;
    // One more session is said after the rest, so all before it is
    // taken once it is kept.
    let last = presence_of("last01", json!({}), &json!({}));
    for line in lines.iter().chain(std::iter::once(&last)) {
        far_writing
            .write_all(line.as_bytes())
            .await
            .expect("the far end speaks");
    }
    let kept = |store: &Memory, session: &str| {
        (store.presences().iter()).any(|presence| presence.session == session)
    };
    until(&skiff, |store| kept(store, "last01")).await;
    (skiff.presences().into_iter())
        .map(|presence| (presence.session, (*presence.body).clone()))
        .collect()
}

/// A return as a node says it of a session a boot ended in hold01,
/// with its own sentence.
fn a_return() -> Value {
    json!({
        "state": "waits",
        "was": "hold01",
        "hold": "hold02",
        "why": "its machine booted, and it is asked again in a minute",
        "said": "kestrel's node keeps its line in a folder of its own",
    })
}

// The row of 10 December: a window that kept hold01 finds the
// session by the holds its machine says it stood in before. They
// are the frame's word, as the held id is, so what the body says
// under the link's name is no word of them.
#[tokio::test]
async fn the_holds_a_far_session_stood_in_before_are_kept_as_its_frame_says_them() {
    let body = json!({"addresses": ["LANE01"], BEFORE_AS: ["forged"], RETURNING_AS: {"x": 1}});
    let beside = json!({"held": "hold03", "held_before": ["hold02", "hold01"]});
    let kept = kept_once_said(&[presence_of("lane01", body, &beside)]).await;
    let lane = &kept["lane01"];
    assert_eq!(
        lane[BEFORE_AS],
        json!(["hold02", "hold01"]),
        "the holds its frame says, newest first, in place of the body's own: {lane}"
    );
    assert!(
        lane.get(RETURNING_AS).is_none(),
        "and no return the frame didn't say: {lane}"
    );
    assert_eq!(
        lane["addresses"],
        json!(["LANE01"]),
        "the rest of its body stands: {lane}"
    );
}

// A worker's node is whoever runs on the machine lent, so its word
// of a starter is no book's and is kept of no session this machine
// shows as its own, as the one here is: whom it may name is held in
// `lent_machine_starter.rs`. Its word of its own holds grants nothing
// a join of them doesn't meet a judge for, and a worker machine is
// where the person's sessions run, so it is kept as its held id is.
#[tokio::test]
async fn a_workers_word_of_its_sessions_holds_is_kept_as_its_held_id_is() {
    let skiff = Memory::default();
    skiff.start_here(
        "home",
        json!({"session": "home", "addresses": ["OAR001"], "groups": []}),
        true,
    );
    let beside = json!({
        "held": "hold03",
        "started_by": "OAR001",
        "held_before": ["hold02"],
        "returning": a_return(),
    });
    let kept = kept_once_said_to(skiff, true, &[presence_of("lane01", json!({}), &beside)]).await;
    let lane = &kept["lane01"];
    assert_eq!(lane[BEFORE_AS], json!(["hold02"]), "its holds: {lane}");
    assert_eq!(lane[RETURNING_AS]["was"], "hold01", "its return: {lane}");
    assert_eq!(lane["heldAs"], "hold03", "as its held id: {lane}");
    assert!(
        lane.get("startedByAs").is_none(),
        "and never its starter: {lane}"
    );
}

// What is kept is held to what a node says of its own machine: each
// an id a hold could have, never the hold it is held by now, none
// twice, and eight at most, the first said being the newest. A
// session its frame says no hold keeps has stood in none worth a
// join's reading.
#[tokio::test]
async fn only_holds_a_node_could_say_are_kept_and_only_of_a_session_held() {
    let said = json!([
        "hold09",
        "hold08",
        "hold08",
        "not an id",
        7,
        "self",
        "hold07",
        "hold06",
        "hold05",
        "hold04",
        "hold03",
        "hold02",
        "hold01",
        "hold00"
    ]);
    let held = json!({"held": "hold09", "held_before": said});
    let unheld = json!({"held_before": ["hold02", "hold01"]});
    let kept = kept_once_said(&[
        presence_of("lane01", json!({}), &held),
        presence_of("lane02", json!({}), &unheld),
    ])
    .await;
    assert_eq!(
        kept["lane01"][BEFORE_AS],
        json!([
            "hold08", "hold07", "hold06", "hold05", "hold04", "hold03", "hold02", "hold01"
        ]),
        "each an id, once, without the hold it is held by, the newest eight: {}",
        kept["lane01"]
    );
    assert!(
        kept["lane02"].get(BEFORE_AS).is_none(),
        "none of a session its frame says is unheld: {}",
        kept["lane02"]
    );
}

// A return is kept as its node says it but for the node's own
// sentence, which names what is on its machine and stays there.
#[tokio::test]
async fn a_return_is_kept_without_its_nodes_own_sentence() {
    let beside = json!({"returning": a_return()});
    let kept = kept_once_said(&[presence_of("lane01", json!({}), &beside)]).await;
    let mut without = a_return();
    without.as_object_mut().expect("a return").remove("said");
    assert_eq!(
        kept["lane01"][RETURNING_AS], without,
        "its state, its holds and its reason, and no sentence: {}",
        kept["lane01"]
    );
}

// A return names the hold a boot ended its session in, and one
// whose `was` is no id a hold could have is no return a join can
// lean on, so none is kept. The hold that resumes it is left out
// where it is no such id: the rest stands. Its reason is kept as
// the one line a row reads of it. The change that first heard a
// return kept 240 bytes where its node says 160 and a row cuts at
// 160, and left out a reason of two lines where a row takes the
// control letters out (our councils 000148 F17, 000150 F36, F37,
// F41; the keepers of the page and of the tests): one length now,
// the row's, and the link's own cleaning, which takes out with the
// controls a letter that steers how a line shows. A row's reading
// leaves such a letter in still, of a body the link never laid.
#[tokio::test]
async fn a_return_is_kept_only_of_a_hold_that_could_be_and_with_a_reason_of_one_line() {
    let with = |word: &str, value: Value| {
        let mut returning = a_return();
        returning[word] = value;
        json!({"held": "hold03", "held_before": ["hold02"], "returning": returning})
    };
    let kept = kept_once_said(&[
        presence_of("lane01", json!({}), &with("was", json!("not an id"))),
        presence_of("lane02", json!({}), &with("hold", json!("../hold02"))),
        presence_of("lane03", json!({}), &with("why", json!("x".repeat(160)))),
        presence_of("lane04", json!({}), &with("why", json!("x".repeat(161)))),
        presence_of(
            "lane05",
            json!({}),
            &with("why", json!("one line\nand\tanother")),
        ),
        presence_of(
            "lane06",
            json!({}),
            &with("why", json!("\u{e9}".repeat(81))),
        ),
        presence_of(
            "lane07",
            json!({}),
            &with("why", json!("turned\u{202e}back\u{2028}on")),
        ),
    ])
    .await;
    assert_eq!(
        kept["lane01"][BEFORE_AS],
        json!(["hold02"]),
        "the holds before stand: {}",
        kept["lane01"]
    );
    assert!(
        kept["lane01"].get(RETURNING_AS).is_none(),
        "no return of a hold that could be none: {}",
        kept["lane01"]
    );
    let returning = &kept["lane02"][RETURNING_AS];
    assert_eq!(returning["was"], "hold01", "the return stands: {returning}");
    assert_eq!(returning["state"], "waits", "as it was said: {returning}");
    assert!(
        returning.get("hold").is_none(),
        "without a hold that could be none: {returning}"
    );
    let reasons = [
        ("lane03", "x".repeat(160), "160 bytes are one line"),
        ("lane04", "x".repeat(160), "a byte more is cut"),
        (
            "lane05",
            "one lineandanother".to_owned(),
            "a control is taken out",
        ),
        (
            "lane06",
            "\u{e9}".repeat(80),
            "it is cut where a letter ends",
        ),
        (
            "lane07",
            "turnedbackon".to_owned(),
            "what steers a line is taken out",
        ),
    ];
    for (lane, why, what) in reasons {
        let returning = &kept[lane][RETURNING_AS];
        assert_eq!(returning["was"], "hold01", "{lane}: the return stands");
        assert_eq!(returning["why"], json!(why), "{lane}: {what}");
    }
}

// A reason of nothing a line keeps, or of nothing at all, is no
// reason. The change that kept a far reason as one line kept such
// a one as an empty line, and a join that says a return draws its
// reason after a colon: a colon and nothing (KP0L6A 52b53475).
// The return stands, with no reason.
#[tokio::test]
async fn a_reason_of_nothing_a_line_keeps_is_kept_as_none() {
    let with = |why: &str| {
        let mut returning = a_return();
        returning["why"] = json!(why);
        json!({"held": "hold03", "returning": returning})
    };
    let kept = kept_once_said(&[
        presence_of("lane01", json!({}), &with("")),
        presence_of("lane02", json!({}), &with("\n\u{202e}\u{2028}")),
        presence_of("lane03", json!({}), &with("\nbooted")),
    ])
    .await;
    for lane in ["lane01", "lane02"] {
        let returning = &kept[lane][RETURNING_AS];
        assert_eq!(returning["was"], "hold01", "{lane}: the return stands");
        assert!(
            returning.get("why").is_none(),
            "{lane}: with no reason where no letter of one is kept: {returning}"
        );
    }
    assert_eq!(
        kept["lane03"][RETURNING_AS]["why"], "booted",
        "a reason with a letter left is kept as that: {}",
        kept["lane03"]
    );
}

// Our council 000155 (F13), 11 December 2026: a reason of blanks
// alone passed for one with a letter left, since only an empty line
// was kept as none, and was drawn as a colon and nothing all the
// same; a far end stepped round the rule with one space. A reason
// is kept without the blanks at its ends, and one of blanks alone
// is none.
#[tokio::test]
async fn a_reason_is_kept_without_the_blanks_at_its_ends_and_as_none_where_blanks_alone() {
    let with = |why: &str| {
        let mut returning = a_return();
        returning["why"] = json!(why);
        json!({"held": "hold03", "returning": returning})
    };
    let kept = kept_once_said(&[
        presence_of("lane01", json!({}), &with(" ")),
        presence_of("lane02", json!({}), &with("\u{a0}\t\u{3000} \n")),
        presence_of("lane03", json!({}), &with("  booted  late \u{a0}")),
    ])
    .await;
    for lane in ["lane01", "lane02"] {
        let returning = &kept[lane][RETURNING_AS];
        assert_eq!(returning["was"], "hold01", "{lane}: the return stands");
        assert!(
            returning.get("why").is_none(),
            "{lane}: with no reason where blanks alone are left of one: {returning}"
        );
    }
    assert_eq!(
        kept["lane03"][RETURNING_AS]["why"], "booted  late",
        "a reason is kept without the blanks at its ends, those inside it standing: {}",
        kept["lane03"]
    );
}

// Our council 000156 (F1, F7, F13, F18), 11 December 2026: a reason
// was cut to the 160 bytes a row reads before the blanks at its ends
// came off, so blanks at its head spent the length: 160 of them kept
// a real reason as none, and fewer cost its tail. The blanks at its
// head go first, the cut comes next, and then those at its end.
#[tokio::test]
async fn a_reasons_blanks_at_its_head_go_before_it_is_cut_to_a_rows_length() {
    let with = |why: String| {
        let mut returning = a_return();
        returning["why"] = json!(why);
        json!({"held": "hold03", "returning": returning})
    };
    let long = "a".repeat(159);
    let kept = kept_once_said(&[
        presence_of(
            "lane01",
            json!({}),
            &with(format!("{}booted late", " ".repeat(200))),
        ),
        presence_of(
            "lane02",
            json!({}),
            &with(format!("\u{a0}\t {long}b and more")),
        ),
        presence_of("lane03", json!({}), &with(format!("{long} b"))),
    ])
    .await;
    assert_eq!(
        kept["lane01"][RETURNING_AS]["why"], "booted late",
        "blanks at its head spend none of a reason's length: {}",
        kept["lane01"]
    );
    assert_eq!(
        kept["lane02"][RETURNING_AS]["why"],
        format!("{long}b"),
        "it is cut to a row's length from its first letter"
    );
    assert_eq!(
        kept["lane03"][RETURNING_AS]["why"], long,
        "and a blank the cut leaves at its end goes after it"
    );
}

// Our council 000148 (F13, F18, F24): the holds before were kept
// beside any `held` the frame said, an id a hold could have or not,
// where the page said «only where the frame names a `held` id»
// then, says «only where the frame's `held` is an id a hold could
// have» now, and a node says them only of a session that stands in
// a hold.
#[tokio::test]
async fn the_holds_before_are_kept_only_beside_a_held_id_a_hold_could_have() {
    let said = |held: &str| json!({"held": held, "held_before": ["hold02", "hold01"]});
    let kept = kept_once_said(&[
        presence_of("lane01", json!({}), &said("not an id")),
        presence_of("lane02", json!({}), &said("")),
        presence_of("lane03", json!({}), &said("hold03")),
    ])
    .await;
    for lane in ["lane01", "lane02"] {
        assert!(
            kept[lane].get(BEFORE_AS).is_none(),
            "{lane}: none beside a held that is no hold's id: {}",
            kept[lane]
        );
    }
    assert_eq!(
        kept["lane03"][BEFORE_AS],
        json!(["hold02", "hold01"]),
        "and those beside one that is: {}",
        kept["lane03"]
    );
}

// A later build may say either word in a shape this one can't read:
// a state it has no name for, holds that are no list. Such a word
// is read as none said. It costs neither the presence nor the word
// beside it, where a frame that can't be read ends its link.
#[tokio::test]
async fn a_word_in_a_shape_this_build_cant_read_costs_that_word_and_never_the_presence() {
    let later = json!({"state": "a-later-word", "was": "hold01"});
    let kept = kept_once_said(&[
        presence_of(
            "lane01",
            json!({}),
            &json!({"held": "hold03", "held_before": "hold02", "returning": a_return()}),
        ),
        presence_of(
            "lane02",
            json!({}),
            &json!({"held": "hold03", "held_before": ["hold02"], "returning": later}),
        ),
        presence_of(
            "lane03",
            json!({}),
            &json!({"held": "hold03", "held_before": ["hold02"], "returning": "soon"}),
        ),
    ])
    .await;
    assert!(
        kept["lane01"].get(BEFORE_AS).is_none(),
        "holds that are no list are none: {}",
        kept["lane01"]
    );
    assert_eq!(
        kept["lane01"][RETURNING_AS]["state"], "waits",
        "and the return beside them stands: {}",
        kept["lane01"]
    );
    for lane in ["lane02", "lane03"] {
        assert!(
            kept[lane].get(RETURNING_AS).is_none(),
            "{lane}: a return this build can't read is none: {}",
            kept[lane]
        );
        assert_eq!(
            kept[lane][BEFORE_AS],
            json!(["hold02"]),
            "{lane}: and the holds beside it stand: {}",
            kept[lane]
        );
    }
}

// A patch says the two as a presence does, whole each time: what
// moved of the body is laid over the body heard, and the holds and
// the return are those its own frame says, so a patch that says
// none leaves none kept.
#[tokio::test]
async fn a_patch_says_the_holds_before_and_the_return_as_a_presence_does() {
    let patch = |beside: Value| {
        let mut said = json!({"session": "lane01", "set": {"note": "moved"}});
        for (word, value) in beside.as_object().expect("the frame's words") {
            said[word] = value.clone();
        }
        format!("{}\n", json!({"Patch": said}))
    };
    let first = presence_of("lane01", json!({}), &json!({"held": "hold03"}));
    let with = json!({"held": "hold03", "held_before": ["hold02"], "returning": a_return()});
    let kept = kept_once_said(&[first.clone(), patch(with.clone())]).await;
    let lane = &kept["lane01"];
    assert_eq!(lane["note"], "moved", "the patch is laid: {lane}");
    assert_eq!(
        lane[BEFORE_AS],
        json!(["hold02"]),
        "with the holds its frame says: {lane}"
    );
    assert_eq!(
        lane[RETURNING_AS]["was"], "hold01",
        "and the return: {lane}"
    );

    let kept = kept_once_said(&[first, patch(with), patch(json!({"held": "hold03"}))]).await;
    let lane = &kept["lane01"];
    assert!(
        lane.get(BEFORE_AS).is_none() && lane.get(RETURNING_AS).is_none(),
        "a patch that says neither leaves neither kept: {lane}"
    );
}

// Our council 000148 (F11, F15): the case of a word in a shape this
// build can't read said presences alone. A patch's words are read
// by the same hand, so one misread costs that word and never the
// patch: what moved is laid, and the word beside it stands.
#[tokio::test]
async fn a_patchs_word_in_a_shape_this_build_cant_read_costs_that_word_and_never_the_patch() {
    let patch = |note: &str, beside: Value| {
        let mut said = json!({"session": "lane01", "set": {"note": note}});
        for (word, value) in beside.as_object().expect("the frame's words") {
            said[word] = value.clone();
        }
        format!("{}\n", json!({"Patch": said}))
    };
    let first = presence_of("lane01", json!({}), &json!({"held": "hold03"}));
    let later = json!({"state": "a-later-word", "was": "hold01"});
    let unread = json!({"held": "hold03", "held_before": ["hold02"], "returning": later});
    let kept = kept_once_said(&[first.clone(), patch("one", unread)]).await;
    let lane = &kept["lane01"];
    assert_eq!(lane["note"], "one", "the patch is laid: {lane}");
    assert!(
        lane.get(RETURNING_AS).is_none(),
        "a return this build can't read is none: {lane}"
    );
    assert_eq!(
        lane[BEFORE_AS],
        json!(["hold02"]),
        "and the holds beside it stand: {lane}"
    );

    let unread = json!({"held": "hold03", "held_before": "hold02", "returning": a_return()});
    let kept = kept_once_said(&[first, patch("two", unread)]).await;
    let lane = &kept["lane01"];
    assert_eq!(lane["note"], "two", "the patch is laid: {lane}");
    assert!(
        lane.get(BEFORE_AS).is_none(),
        "holds that are no list are none: {lane}"
    );
    assert_eq!(
        lane[RETURNING_AS]["state"], "waits",
        "and the return beside them stands: {lane}"
    );
}

// Who begins a session again, why, and the fence it ran in are its
// own machine's words alone: one that begins sessions there acts
// on them. A worker's node is whoever runs on the machine lent,
// and `hand` kept on a row here would say «somebody else begin
// this» of its session, so none of the three is kept of any end.
#[tokio::test]
async fn a_return_is_kept_without_who_begins_it_or_the_fence_it_ran_in() {
    let mut said = a_return();
    said["begins"] = json!("hand");
    said["cause"] = json!("begins-none");
    said["ran"] = json!("none");
    let beside = json!({"returning": said});
    let kept = kept_once_said(&[presence_of("lane01", json!({}), &beside)]).await;
    let mut without = a_return();
    without.as_object_mut().expect("a return").remove("said");
    assert_eq!(
        kept["lane01"][RETURNING_AS], without,
        "its state, its holds and its reason, and no word of who begins it: {}",
        kept["lane01"]
    );
}
