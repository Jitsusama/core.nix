//! A window joined back, asked over a link: what skiff's end does
//! with the other end's ask.
//!
//! A window on a machine whose link another dialled reaches nothing
//! by itself, so its node asks the dialler to open a stream to it.
//! That stream runs a command on the window's machine by the
//! dialler's key and types into a session what the window types.
//! These tests say the ask by its words, as a build from before it
//! would hear them, and hold the answering end to this: it hands
//! the ask to its own node, naming the other end as the window's
//! machine, only where it dialled the link itself, and only by
//! words shaped as what they name.

use super::*;

/// The token a window waits by, as these tests say one.
const TOKEN: &str = "0123456789abcdef";

/// The line that asks, as the ask numbered `ask`, to join back the
/// window that waits by `token` to the session held as `held` on
/// `machine`.
fn joining(ask: u64, machine: &str, held: &str, token: &str) -> String {
    let join = json!({"ask": ask, "machine": machine, "held": held, "token": token});
    format!("{}\n", json!({ "JoinBack": join }))
}

// Only the end that dialled a link has a way to the machine at its
// far end, and the stream is started over that way: so an end the
// other machine dialled hands its node nothing, whatever key let
// that link in, and the one that dialled hands the ask on with the
// other end's own name as the window's machine, which the asker
// never chooses.
#[tokio::test]
async fn an_ask_to_join_a_window_back_is_handed_to_its_node_by_the_end_that_dialled_alone() {
    let answered = json!({"Ok": {"Stays": {"machine": "skiff", "stands": "as skiff read it"}}});
    let asked = joining(1, "skiff", "ab12", TOKEN);
    let (answers, handed) = stands_asked_of_skiff(Carrier::Line, &asked, &[1]).await;
    assert_eq!(
        answers,
        std::slice::from_ref(&answered),
        "what its node answered goes back as it answered"
    );
    let join = json!({"machine": "skiff", "held": "ab12", "token": TOKEN, "from": "kestrel"});
    assert_eq!(
        handed,
        [json!({ "JoinBack": join })],
        "its node is asked by the words said, the window's machine the one its dial reached"
    );

    let why = "skiff joins a window back only over a link it dialled itself by a way that \
               keeps the name of the machine it reaches, which this one isn't";
    let refused = json!({ "Err": why });
    for carrier in [Carrier::Maker, Carrier::Peer, Carrier::Unkeyed] {
        let before = crate::lines::said().len();
        let twice = format!("{asked}{}", joining(2, "skiff", "ab12", TOKEN));
        let (answers, handed) = stands_asked_of_skiff(carrier, &twice, &[1, 2]).await;
        assert_eq!(
            answers,
            [refused.clone(), refused.clone()],
            "{carrier:?}: an end the other machine dialled is refused"
        );
        assert_eq!(
            handed,
            [Value::Null; 0],
            "{carrier:?}: its node is asked nothing"
        );
        let said = crate::lines::said().into_iter().skip(before);
        let said: Vec<_> = said.filter(|line| line.contains(why)).collect();
        assert_eq!(
            said.len(),
            1,
            "{carrier:?}: said once in its log for the two: {said:?}"
        );
    }
}

// A worker is lent, and told of sessions it may type into none of:
// a stream for it would reach a terminal of the person's from a
// machine that isn't theirs. So it is refused as a worker, before
// anything else is weighed, and the node is handed nothing.
#[tokio::test]
async fn a_worker_that_asks_to_have_a_window_joined_back_is_refused_as_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let here = quests_given_to_tern(dir.path(), &["QEST-20261210-HARBOR"]);
    let starting = steering(dir.path());
    let mut node = braking_node(&starting.node);
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    tokio::spawn(async move {
        let worker = Connection {
            worker: true,
            ..connection(reading, writing)
        };
        let (store, here, starting) = (Memory::default(), Some(here), Some(starting));
        run(store, &realm("skiff"), worker, here, starting).await
    });
    let (far_reading, mut far_writing) = tokio::io::split(far);
    says(&mut far_writing, &tern_opens_taking(true)).await;
    let asked = joining(1, "skiff", "ab12", TOKEN);
    (far_writing.write_all(asked.as_bytes()).await).expect("it asks");
    let mut lines = BufReader::new(far_reading).lines();
    let mut answers = started_for(&mut lines, &[1]).await;
    let why = "skiff joins no window back for a worker, which is lent and opens no session's \
               window: open it from a machine of the person's own";
    assert_eq!(answers.remove(&1), Some(Err(why.to_owned())));
    assert!(node.try_recv().is_err(), "and its node is handed nothing");
}

// Each word of the ask is a word of a command the stream runs, on
// this machine or over SSH, and the other end chooses them: one
// shaped as other than a machine's name, a hold's id and a token is
// refused at the end in one fixed line that says none of it back,
// its node asked nothing.
#[tokio::test]
async fn an_ask_to_join_a_window_back_by_words_shaped_as_no_such_thing_is_refused_at_the_end() {
    let unshaped = [
        joining(1, "-oProxyCommand=sh", "ab12", TOKEN),
        joining(2, "skiff", "ab12; reboot", TOKEN),
        joining(3, "skiff", "ab12", "../ab12.sock"),
        joining(4, "skiff", "ab12", "0123456789ABCDEF"),
    ];
    let before = crate::lines::said().len();
    let (answers, handed) =
        stands_asked_of_skiff(Carrier::Line, &unshaped.concat(), &[1, 2, 3, 4]).await;
    let why = "skiff joins a window back only by a machine's name, a hold's id and a window's \
               token, and was given words shaped as none of them";
    for (ask, answer) in answers.iter().enumerate() {
        assert_eq!(*answer, json!({ "Err": why }), "ask {} is refused", ask + 1);
    }
    assert_eq!(handed, [Value::Null; 0], "and its node is asked nothing");
    let said = crate::lines::said().into_iter().skip(before);
    let said: Vec<_> = said.filter(|line| line.contains(why)).collect();
    assert_eq!(said.len(), 1, "said once in its log for the four: {said:?}");
}

// An end from before this ask reads its frame as nothing it knows
// and answers nothing, so a window would wait out the whole ask. An
// end that didn't say it joins windows back as it connected is sent
// none, and the node reads why in the words it tells a build from
// before by, so the window joins by the words it had before.
#[tokio::test]
async fn an_end_that_never_said_it_joins_windows_back_is_asked_nothing() {
    let mut unsaid = serde_json::to_value(realm("tern").hello()).expect("a hello writes");
    let flags = unsaid.as_object_mut().expect("a hello's words");
    assert_eq!(
        flags.remove("joins_back"),
        Some(json!(true)),
        "this build says it joins windows back"
    );
    let older: Hello = serde_json::from_value(unsaid).expect("an older hello reads");
    assert!(!older.joins_back, "a hello from before says none of it");
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_lines, _far_writing, asks) = skiff_asking_tern(dir.path(), older).await;
    let join = crate::wire::JoinBack {
        machine: "tern".to_owned(),
        held: "ab12".to_owned(),
        token: TOKEN.to_owned(),
        from: None,
    };
    let why = "tern's mycelium is too old to join a window back";
    assert_eq!(
        asks.join_back("tern", join).await,
        Ok(Err(why.to_owned())),
        "the ask is answered here, and nothing is sent"
    );
    assert!(
        crate::wire::join_back::from_before("tern", why),
        "which a node reads as a build from before the ask"
    );
}
