//! A steer for a session that lives on another machine than the
//! one its link reaches: a pick the person makes of a session a
//! stub told them of, which goes to the node that told the stub
//! for that node to pass on. Its frame names the machine the
//! session lives on, and none of its own words do. The end that
//! hears one writes it into no inbox of its own machine, whatever
//! it then does with it, and refuses in words one for a session it
//! told no stub of from that machine. Only a pick goes this way,
//! and only to an end whose hello says it passes one on: every
//! other steer stays on the machine it was asked on.
//!
//! The words cross here as a line of JSON, as the cases beside
//! these say theirs.

use super::*;

/// The address wren's one session goes by, as skiff's stub of it
/// says.
const ON_WREN: &str = "WREN01";

/// A choice the person picked of those an ask showed, as the node
/// that saw them pick sends it across.
fn pick() -> Value {
    json!({"act": "answer", "want": "ask-1", "value": "keep", "from": "joel", "at": "t"})
}

/// Each file in an inbox of skiff's under `kept`, whichever
/// session's, one still being written among them.
fn written(kept: &std::path::Path) -> Vec<String> {
    let inboxes = std::fs::read_dir(kept.join("inboxes"));
    let of_each = (inboxes.into_iter().flatten().flatten())
        .flat_map(|inbox| std::fs::read_dir(inbox.path()).into_iter().flatten());
    let mut written: Vec<String> = of_each
        .flatten()
        .map(|entry| entry.path().display().to_string())
        .collect();
    written.sort();
    written
}

/// Skiff's link with tern under `kept`, skiff linking wren itself
/// and holding its one session, once tern was told that session
/// lives on wren.
async fn told_of_wren(kept: &std::path::Path) -> SkiffsLink {
    let skiff = skiff_beside_wren(&["wren01"]);
    let (end, mut lines, writing) = skiff_linking(&skiff, (kept, true), HOME).await;
    let stub = |frame: &Frame| presence_of(frame, "wren01");
    let told = heard_until(&mut lines, stub).await;
    assert_eq!(
        told.last().and_then(said_to_live_on),
        Some("wren"),
        "wanted tern told that the session lives on wren: {told:?}"
    );
    (end, lines, writing)
}

/// What skiff's end answers tern for `said` to `address` as the
/// steer numbered `ask`, its frame saying `on` as the machine the
/// session lives on.
async fn answered_on(
    link: (&mut FarLines, &mut WriteHalf<DuplexStream>),
    (ask, address, on): (u64, &str, &Value),
    said: &Value,
) -> Result<Response, String> {
    let steer = json!({"ask": ask, "address": address, "steer": said, "checked": true, "on": on});
    answered(link, ask, &json!({ "Steer": steer })).await
}

// The person's laptop lists a session that lives on a machine it
// links through another node alone, by the stub that node told it,
// and sends that node the pick they make there. The node's end
// holds the pick for the machine its frame names: the session has
// no inbox on the node's own machine, so a pick written there is
// read by nobody and its asker is answered that it reached. Until
// the node passes one on, its end says so and writes nothing.
#[tokio::test]
async fn a_pick_for_a_session_this_end_told_a_stub_of_is_written_into_no_inbox_here() {
    let kept = tempfile::tempdir().expect("a folder");
    let (_end, mut lines, mut writing) = told_of_wren(kept.path()).await;
    let link = (&mut lines, &mut writing);
    let answer = answered_on(link, (7, ON_WREN, &json!("wren")), &pick()).await;
    assert_eq!(
        answer,
        Err(
            "skiff passes no steer on to wren yet, so this pick for WREN01 is said to no \
             session: make the pick on that machine"
                .to_owned()
        ),
        "wanted a pick for a session living on wren held from skiff's own inboxes, its \
         asker told that none is passed on"
    );
    assert_eq!(
        written(kept.path()),
        Vec::<String>::new(),
        "wanted nothing of a pick for wren's session written on skiff"
    );
}

// The machine a steer's frame names is the far end's word. An end
// passes on only what it told that end itself: a session by that
// address, living on that machine. Any other is refused in words
// that say what this end told, and written nowhere, so no end
// reaches through a node to a session the node never showed it.
// A word in any other shape than a name, a null among them, is
// read, never taken for one left out, and refused as the name of
// no machine: the link hears the frame whole and carries on.
#[tokio::test]
async fn a_pick_for_a_session_this_end_told_no_stub_of_is_refused_and_written_nowhere() {
    let kept = tempfile::tempdir().expect("a folder");
    let (_end, mut lines, mut writing) = told_of_wren(kept.path()).await;
    let untold = [
        (
            7,
            ON_WREN,
            json!("gull"),
            "gull",
            "a machine it told no session of",
        ),
        (
            8,
            TO,
            json!("wren"),
            "wren",
            "an address it told no stub of",
        ),
        (9, ON_WREN, json!("skiff"), "skiff", "its own machine"),
        (
            10,
            ON_WREN,
            json!(["wren"]),
            "[\"wren\"]",
            "a word that is no name",
        ),
        (11, ON_WREN, json!(null), "null", "a null said as it"),
    ];
    for (ask, address, on, shown, what) in untold {
        let link = (&mut lines, &mut writing);
        let answer = answered_on(link, (ask, address, &on), &pick()).await;
        let refusal = format!(
            "skiff told tern of no session {address} living on {shown}, so it passes no \
             steer there and writes none here: make the pick on that machine"
        );
        assert_eq!(
            answer,
            Err(refusal),
            "wanted a pick that names {what} refused, saying what skiff told"
        );
    }
    assert_eq!(
        written(kept.path()),
        Vec::<String>::new(),
        "wanted nothing written on skiff of a pick for a session it told no stub of"
    );
}

// What the person types stays on the machine they typed it on, and
// a node passes on for another only the choice they picked of
// those shown. An end that hears words said for another machine,
// the person's or anybody's, or an answer in the person's own
// words, refuses it as it refuses any steer it doesn't pass on,
// and writes nothing: the far end's word that it sent a pick is
// believed by none.
#[tokio::test]
async fn words_said_for_a_session_on_another_machine_are_refused_and_written_nowhere() {
    let kept = tempfile::tempdir().expect("a folder");
    let (_end, mut lines, mut writing) = told_of_wren(kept.path()).await;
    let no_picks = [
        (7, persons_words(), "the person's words"),
        (
            8,
            json!({"text": "the build is done", "from": "LANE01"}),
            "words another writer says",
        ),
        (
            9,
            json!({"act": "answer", "want": "ask-1", "other": "roll it back", "from": "joel"}),
            "an answer in the person's own words",
        ),
    ];
    for (ask, said, what) in no_picks {
        let link = (&mut lines, &mut writing);
        let answer = answered_on(link, (ask, ON_WREN, &json!("wren")), &said).await;
        assert_eq!(
            answer,
            Err(
                "skiff passes on only a pick, a choice an ask or a look shows, and this \
                 steer for WREN01 on wren is none: say it on that machine"
                    .to_owned()
            ),
            "wanted {what} said for a session on wren refused as no pick"
        );
    }
    assert_eq!(
        written(kept.path()),
        Vec::<String>::new(),
        "wanted nothing written on skiff of words said for a session on wren"
    );
}

/// Tern's hello where its end says it passes a steer on to the
/// machine its frame names.
fn passing_on() -> Hello {
    let mut says = serde_json::to_value(realm("tern").hello()).expect("a hello is written");
    says["steers_on"] = json!(true);
    serde_json::from_value(says).expect("a hello is read")
}

/// A steer saying `said` to [`ON_WREN`] as skiff's node hands it
/// to its link with tern, checked, for tern to pass on to wren:
/// bearing the machine under the key the node lays it by.
fn handed_for_wren(said: &Value) -> steer::Steer {
    let mut steer = steer::Steer::new(ON_WREN, said).expect("a steer");
    steer.checked = true;
    steer.body.insert("on".to_owned(), json!("wren"));
    steer
}

/// Why skiff's end keeps `steer` on skiff, as its node is answered
/// that asked tern for it. No frame of a steer crosses meanwhile.
async fn kept_here(lines: &mut FarLines, asks: &starts::Asks, steer: steer::Steer) -> String {
    let asks = asks.clone();
    let asking = tokio::spawn(async move { asks.steer("tern", steer).await });
    let steers = |frame: &Frame| matches!(frame, Frame::Steer { .. });
    tokio::select! {
        answer = asking => answer
            .expect("the ask ends")
            .expect_err("wanted the steer kept on skiff, and tern answered it"),
        crossed = heard_until(lines, steers) => {
            panic!("wanted the steer kept on skiff, and it crossed: {crossed:?}")
        }
    }
}

// The node lays the machine a pick is for on the steer it hands its
// link's end, under a key no steer's own words lay. The end says it
// as a word of the frame and takes the key out of the steer's
// words, which cross as the person picked: the session that reads
// them is told nothing of the road they came by.
#[tokio::test]
async fn a_pick_for_another_machine_names_it_on_its_frame_and_in_none_of_its_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, _far_writing, asks) = skiff_asking_tern(dir.path(), passing_on()).await;
    let said = said_of(&mut lines, &asks, handed_for_wren(&pick())).await;
    assert_eq!(
        (said.get("on"), &said["address"], &said["steer"]),
        (Some(&json!("wren")), &json!(ON_WREN), &pick()),
        "wanted the machine said as the frame's own word, and the pick's words as the \
         person picked: {said}"
    );
}

// An end from before a steer's frame named a machine drops the
// word unread and writes the steer into an inbox of its own
// machine, where no session reads it, answering that it reached.
// So a steer for another machine goes only to an end whose hello
// says it passes one on, and its asker is told why it stayed.
#[tokio::test]
async fn a_pick_for_another_machine_stays_here_where_the_other_end_passes_none_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut older = serde_json::to_value(realm("tern").hello()).expect("a hello is written");
    (older.as_object_mut().expect("a hello is an object")).remove("steers_on");
    let older: Hello = serde_json::from_value(older).expect("an older hello is read");
    let (mut lines, _far_writing, asks) = skiff_asking_tern(dir.path(), older).await;
    assert_eq!(
        kept_here(&mut lines, &asks, handed_for_wren(&pick())).await,
        "tern's mycelium is too old to pass a steer on",
        "wanted a pick for wren kept from an end that doesn't say it passes one on"
    );
}

// What the person types stays on the machine they typed it on: an
// end hands another node only a pick to pass on, whatever that
// node's hello says it passes. Words asked for another machine,
// and an answer in the person's own words, stay where they were
// asked and cross no link, and their asker is told the way.
#[tokio::test]
async fn words_for_another_machine_stay_here_whatever_the_other_end_passes_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, _far_writing, asks) = skiff_asking_tern(dir.path(), passing_on()).await;
    let no_picks = [
        (persons_words(), "the person's words"),
        (
            json!({"act": "answer", "want": "ask-1", "other": "roll it back", "from": "joel"}),
            "an answer in the person's own words",
        ),
    ];
    for (said, what) in no_picks {
        assert_eq!(
            kept_here(&mut lines, &asks, handed_for_wren(&said)).await,
            "skiff passes on only a pick, a choice an ask or a look shows, and this steer \
             for WREN01 on wren is none: say it on that machine",
            "wanted {what} for a session on wren kept on skiff"
        );
    }
}

// A steer for a session of the other end's own machine crosses as
// it did before a frame could name a machine: its frame says none,
// so an end from before the word reads the line it always read.
#[tokio::test]
async fn a_steer_for_the_other_ends_own_machine_names_no_machine_on_its_frame() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, _far_writing, asks) =
        skiff_asking_tern(dir.path(), realm("tern").hello()).await;
    let said = said_of(&mut lines, &asks, handed(true, Some("launcher"))).await;
    let said = said.as_object().expect("a steer's frame is an object");
    let mut words: Vec<&str> = said.keys().map(String::as_str).collect();
    words.sort_unstable();
    assert_eq!(
        words,
        ["address", "ask", "checked", "steer", "surface"],
        "wanted a steer for tern's own session to say the words it said before, and no \
         machine: {said:?}"
    );
}
