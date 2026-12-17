//! What a worker's message carries for its harness alone: one `omni`
//! object, kept as said within its bounds, in which the node reads
//! nothing. And what its harness says it `bears`, kept only as the
//! one word a node knows.

use super::*;

/// A question to a peer that carries `omni`.
fn carrying(omni: Value) -> Value {
    let mut said = message(NOW, &["@P9R1KI"], "question");
    said["omni"] = omni;
    said
}

/// An `omni` the node writes in exactly `bytes`, with what a count by
/// characters, or of its words before they are written, gets wrong: a
/// letter of two bytes, and a quote and a line's end, each written as
/// two.
fn of_bytes(bytes: usize) -> Value {
    let padded = |pad: usize| json!({"pad": format!("é\"\n{}", "x".repeat(pad))});
    let bare = padded(0).to_string().len();
    padded(bytes - bare)
}

/// An `omni` that nests `deep` objects and lists, itself counted: an
/// object in a list in an object, and so on down, itself an object.
/// Each holds a word beside what it nests, and the innermost a word
/// alone, which a count of words as levels, or of the shallowest a
/// level holds, gets wrong. A list holds what it nests last and the
/// next list down holds it first, which a count of a list's first or
/// of its last alone gets wrong (round 000026 on #1066, S7).
fn of_depth(deep: usize) -> Value {
    let innermost = json!({"a": "leaf"});
    (1..deep).fold(innermost, |within, level| match (deep - level) % 4 {
        0 => json!(["leaf", within]),
        2 => json!([within, "leaf"]),
        _ => json!({"a": "leaf", "nested": within}),
    })
}

/// How the refusal of a message for an `omni` that is no object ends
/// as a worker's session is told it: what isn't refused so, and whom
/// to tell where the session didn't write it. Until 12 December 2026
/// each refusal ended at why, and a session told so had nothing to do
/// next.
const ENDS: &str = "A message that says no omni isn't refused so; where its harness writes the \
     omni and not the session, mending that is neither the session's nor the person's: tell \
     your orchestrator, as a finding";

/// How the refusal of one past its most bytes ends: what isn't refused
/// so, what the session does where its own words made it so, as a long
/// question does of the record its harness keeps, and whom to tell
/// where they didn't. Ended as one that is no object is, it sent a
/// session that could have said less to its orchestrator, and read
/// beside a bound as leave to send the text without its record
/// (round 000312 on #2803, F4 and F5).
const ENDS_LONG: &str = "One within the bound isn't refused so. Where what the session itself \
     said made it so, saying that in less is the session's to do; where its harness made it \
     so, mending that is neither the session's nor the person's: tell your orchestrator, as \
     a finding";

/// How the refusal of one that nests past its bound ends: what isn't
/// refused so, what the session does where what it gave nests it so,
/// and whom to tell where its harness does. Ended as one past its
/// bytes is, it told a session that saying less was its to do, and
/// one that said less was refused the same (round 000315 on #2823,
/// F3, F8 and F13). Ended by saying flat that the nesting is its
/// harness's making, it said what a node can't know, since a harness
/// may nest what its session gave it (round 000318 on #2846, F2, F7
/// and F9).
const ENDS_DEEP: &str = "One that nests no deeper than the bound isn't refused so. Where what \
     the session itself gave nests it so, giving that flatter is the session's to do; where \
     its harness nests it so, mending that is neither the session's nor the person's: tell \
     your orchestrator, as a finding";

/// What a worker is told of `said`, a message its node refuses.
fn refused(said: &Value) -> String {
    rebuilt(said, &holding(), PID, NOW).expect_err("a message a worker can't say")
}

// F0BKO3's plan has a question to the person carry its whole record,
// and each later state of it ride an fyi (XL4N3E's c00d22d1, 5
// December): from a room none of it was kept, since the node writes a
// worker's message again with the fields the mesh reads alone.
#[test]
fn a_workers_message_keeps_its_omni_as_said_and_nothing_is_read_in_it() {
    let ask = json!({
        "ask": {
            "schema": "omni.ask/1",
            "from": "P9R1KI",
            "title": "Review it",
            "choices": ["Keep It", "Roll It Back"],
            "blocks": true,
        },
        // Names the node reads at a message's top, and here doesn't.
        "intent": "hold",
        "endsHold": true,
        "to": ["#machine"],
        "from": "P9R1KI",
        "re": "1-P9R1KI-1-a",
        "supersedes": "1-P9R1KI-1-a",
        "invite": ["@P9R1KI"],
        "hosted": true,
        "pid": 1,
    });
    let (_, body) =
        rebuilt(&carrying(ask.clone()), &holding(), PID, NOW).expect("a message a worker may say");
    assert_eq!(body["omni"], ask, "kept as said, whatever it names");
    assert_eq!(
        (&body["intent"], &body["to"], &body["from"], &body["pid"]),
        (
            &json!("question"),
            &json!(["@P9R1KI"]),
            &json!("7WRKR1"),
            &json!(PID)
        ),
        "the message's own are what it said beside it, never what its omni names"
    );
    for unsaid in ["re", "supersedes", "invite", "hosted", "endsHold"] {
        assert_eq!(body.get(unsaid), None, "nor does it say {unsaid} by it");
    }
    assert_eq!(
        (
            mesh::steers(&body, |_| None),
            mesh::goes_beyond_a_worker(&body),
            mesh::withdraws_anothers(&body)
        ),
        (None, None, false),
        "so it steers nothing, reaches no further and withdraws nothing"
    );
    let heard = mesh::message(&body).expect("a message of the mesh's");
    assert_eq!(
        (heard.rest.get("omni"), heard.from.as_str(), heard.ends_hold),
        (Some(&ask), "7WRKR1", false),
        "and is read as its sender's, its omni among what the mesh doesn't read"
    );

    let most = of_bytes(8 * 1024);
    let (_, body) = rebuilt(&carrying(most.clone()), &holding(), PID, NOW).expect("at its bound");
    assert_eq!(body["omni"], most, "one of the most bytes is kept whole");
    let deepest = of_depth(8);
    let (_, body) = rebuilt(&carrying(deepest.clone()), &holding(), PID, NOW).expect("as deep");
    assert_eq!(body["omni"], deepest, "and one as deep as any may be");
    let (_, body) = rebuilt(&carrying(json!({})), &holding(), PID, NOW).expect("an empty one");
    assert_eq!(body["omni"], json!({}), "and an empty one as said");
    for none in [carrying(Value::Null), message(NOW, &["@P9R1KI"], "fyi")] {
        let (_, body) = rebuilt(&none, &holding(), PID, NOW).expect("a message with none");
        assert_eq!(body.get("omni"), None, "one that says none carries none");
    }
}

#[test]
fn an_omni_that_is_no_object_or_past_a_bound_refuses_the_message() {
    for unlike in [
        json!(["an ask in a list"]),
        json!("an ask in words"),
        json!(7),
        json!(true),
    ] {
        assert_eq!(
            refused(&carrying(unlike.clone())),
            format!("its omni isn't an object. {ENDS}"),
            "{unlike} is refused, and nothing of it said"
        );
    }
    assert_eq!(
        refused(&carrying(of_bytes(8 * 1024 + 1))),
        format!(
            "its omni is 8193 bytes as the node writes it, and a worker says one of at most \
             8192. {ENDS_LONG}"
        ),
        "it says what it took and its bound, and nothing of what it held"
    );
    // Whichever of what a level holds nests deepest, the first here
    // and the last there, is the one counted.
    for deep in [of_depth(9), json!({"deep": of_depth(8), "z": "leaf"})] {
        assert_eq!(
            refused(&carrying(deep)),
            format!("its omni nests 9 deep, and a worker says one at most 8 deep. {ENDS_DEEP}"),
            "it says how deep it nests and its bound, and nothing of what it held"
        );
    }
    // Past both bounds, it is told of the one that saying less
    // doesn't mend.
    let both = json!({"deep": of_depth(9), "pad": "x".repeat(8 * 1024)});
    assert_eq!(
        refused(&carrying(both)),
        format!("its omni nests 10 deep, and a worker says one at most 8 deep. {ENDS_DEEP}"),
        "one past both is refused for how deep it nests"
    );
}

// A worker's message was written again with only the fields the
// mesh reads, so what it said it bears was let go and it went on as
// one that bore nothing. The one word known is kept, for the judge
// of what leaves a machine to be asked of where it lands, and any
// other refuses the message, which no link would carry.
#[test]
fn a_worker_says_what_its_message_bears_only_by_the_one_word_a_node_knows() {
    let said = |bears: Value| {
        let mut message = message(NOW, &["@P9R1KI"], "question");
        message["bears"] = bears;
        rebuilt(&message, &holding(), PID, NOW).map(|(_, body)| body["bears"].clone())
    };
    assert_eq!(said(json!("typed-line")), Ok(json!("typed-line")));
    assert_eq!(said(Value::Null), Ok(Value::Null), "none said is none kept");
    for other in [json!("voice-note"), json!(true)] {
        let refused = said(other.clone()).expect_err("a word unknown is refused");
        assert_eq!(
            refused,
            "its `bears` says a word this node's build doesn't know, and no link carries a \
             message so: say it without `bears`, or once this machine's node is of a later \
             build",
            "{other}"
        );
    }
}
