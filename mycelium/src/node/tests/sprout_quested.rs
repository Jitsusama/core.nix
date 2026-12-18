//! The tests of the hypha a new session is asked onto at the node's
//! own socket: the quest a sprout names, held to a quest's id before
//! anything of it is judged, and that hypha, or the one a start's
//! new pi is told to load, held to one session, so a second is
//! refused before anything starts and told to sprout naming none.
//!
//! The lead's term of 12 December 2026 on the words: a refusal ends
//! on the call that shows its asker what works where it stands, and
//! one a socket makes names its node's own realm in that call.

use super::sprout_said::logged_by;
use super::*;
use crate::declared::Kind;

/// The hypha the sessions of these cases extend.
const HYPHA: &str = "QEST-20261106-HARBOR";

/// What the log says of a sprout refused for the hypha it names.
const EXTENDED: &str =
    "a sprout is refused at the node's socket: the hypha it names is one a session extends\n";

/// Stands in `skiff`'s store the session `id` on `machine`, saying
/// it goes by `address` and works on [`HYPHA`], with `more` of its
/// presence, living or not where it is skiff's own; and has the
/// node read it.
fn works(skiff: &Shared<Memory>, (id, address, machine): (&str, &str, &str), more: &Value) {
    let mut said = json!({"session": id, "addresses": [address], "groups": [],
                          "busy": false, "state": "listening", "quest": HYPHA,
                          "at": jiff::Timestamp::now().to_string()});
    for (field, value) in more.as_object().into_iter().flatten() {
        said[field] = value.clone();
    }
    if machine == "skiff" {
        let lives = said["ended"].is_null();
        skiff.store.start_here(id, said, lives);
    } else {
        skiff.store.start_elsewhere(id, machine, said);
    }
    skiff.read_sessions();
}

/// A person's sprout on skiff, begun in `dir`'s harbour, that names
/// `hypha` as the one its session works.
fn sprout_onto(dir: &Path, hypha: &str) -> Sprout {
    let mut asked = serde_json::to_value(sprout_on_skiff(dir)).expect("a sprout said");
    asked["quest"] = json!(hypha);
    serde_json::from_value(asked).expect("a sprout may name its quest")
}

/// A person's start on skiff, in `dir`'s harbour, of `command`.
fn start_of(dir: &Path, command: &[&str]) -> Start {
    let folder = dir.join("harbour");
    fs::create_dir_all(&folder).expect("a folder to work in");
    Start {
        work: work(vec![Need::Machine("skiff".to_owned())]),
        folder: Some(folder),
        command: command.iter().map(|word| (*word).to_owned()).collect(),
        ..bare_start()
    }
}

/// The command of a harness's held spawn that opens a new pi told
/// to load `hypha`.
fn loading(hypha: &str) -> [String; 3] {
    let loads = format!("QUEST_WORKFLOW_AUTOLOAD_ID={hypha}");
    ["env".to_owned(), loads, "pi".to_owned()]
}

/// What `asking` answers, where it answers with the holder in `dir`
/// given nothing: a case fails in words as soon as its holder is
/// given a start, and hangs on none.
async fn answered_unstarted<T>(dir: &Path, asking: impl Future<Output = T>) -> T {
    let given = dir.join("given");
    tokio::pin!(asking);
    let answered = tokio::time::timeout(PATIENCE, async {
        loop {
            tokio::select! {
                answered = &mut asking => break answered,
                () = tokio::time::sleep(Duration::from_millis(10)) => {}
            }
            assert!(
                !given.exists(),
                "a second session was started on a hypha a session extends"
            );
        }
    });
    let answered = answered.await.expect("it is answered within patience");
    assert!(
        !given.exists(),
        "its holder was given a start though it was refused"
    );
    assert_eq!(
        fs::read_dir(dir.join("held")).map_or(0, Iterator::count),
        0,
        "and nothing was held for it"
    );
    answered
}

/// The hold the holder in `dir` is given once `asking` starts a
/// session, held for real until what is answered with it is let
/// go: the proof that the ask was refused nothing.
async fn started<T: std::fmt::Debug>(dir: &Path, asking: impl Future<Output = T>) -> LetGo {
    tokio::pin!(asking);
    let given = holder_given(dir, &mut asking).await;
    let held = given_after(&given, "--id").to_owned();
    let mut let_go = LetGo::default();
    let (holder, program) = holds_for_real(&dir.join("held"), &held);
    let_go.0.extend([holder, program]);
    let_go
}

/// What refuses a second session on `hypha` at skiff, which
/// `address` extends.
fn refusal(hypha: &str, address: &str) -> String {
    format!(
        "skiff starts no second session on hypha {hypha}, which {address} extends, so nothing \
         was started: a sprout that names no hypha starts a session that makes a hypha of \
         its own"
    )
}

/// A session that extends [`HYPHA`]: what it is, the address it
/// goes by and its machine, what more its presence says, the word
/// the hypha is asked by, and the name the refusal says it by.
type Extender = (
    &'static str,
    (&'static str, &'static str),
    Value,
    &'static str,
    String,
);

/// Each session that extends [`HYPHA`], in a case of its own.
fn extenders() -> [Extender; 5] {
    let long = "s-0123456789-0123456789-0123456789-0123456789-0123456789";
    [
        (
            "a session here that listens",
            ("4UHC5Q", "skiff"),
            json!({}),
            HYPHA,
            "4UHC5Q".to_owned(),
        ),
        (
            "a session here that is busy, asked by the hypha's tag",
            ("4UHC5Q", "skiff"),
            json!({"busy": true, "state": "working"}),
            "HARBOR",
            "4UHC5Q".to_owned(),
        ),
        (
            "a session a link carries from another machine",
            ("OAR001", "kestrel"),
            json!({}),
            HYPHA,
            "OAR001".to_owned(),
        ),
        (
            "a session parked on another machine in a hold kept there",
            ("OAR001", "kestrel"),
            json!({"state": "parked", mesh::HELD_AS: "5e551011"}),
            HYPHA,
            "OAR001".to_owned(),
        ),
        (
            "a session that goes by its id, said by its first letters",
            (long, "kestrel"),
            json!({"addresses": []}),
            HYPHA,
            long[..12].to_owned(),
        ),
    ]
}

// Seven sessions stood on one hypha under one title, and nobody
// could tell the lead from a lane: a sprout that named the hypha a
// session extended started a second session of it. A hypha has one
// session. A second is refused before anything starts, whoever
// asks, in words that name the session that extends it and end on
// the way that works; the log says one line of it, and no letter
// of the hypha or the session.
#[tokio::test]
async fn a_sprout_naming_a_hypha_a_live_session_extends_is_refused_and_told_to_name_none() {
    for (what, (address, machine), more, asked_by, named) in extenders() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut skiff = forking_skiff(dir.path(), &[], By::Person);
        let logged = logged_by(&mut skiff);
        let id = if address.starts_with("s-") {
            address
        } else {
            "s-lead"
        };
        works(&skiff, (id, address, machine), &more);
        let asked = sprout_onto(dir.path(), asked_by);

        let asking = skiff.sprouted_within(asked, PATIENCE);
        let answered = Box::pin(answered_unstarted(dir.path(), asking)).await;

        let Answer::Err(why) = answered else {
            panic!("{what}: a second session of its hypha is refused in words: {answered:?}");
        };
        assert_eq!(
            why,
            refusal(asked_by, &named),
            "{what}: the machine first, then who extends the hypha, ending on the way that works"
        );
        assert_eq!(
            logged(),
            EXTENDED,
            "{what}: the log says one line, the socket and a clause"
        );
    }
    // As long as a worker machine's name and a hypha's id each run
    // and a session's address is said: 34, 40 and 12 characters.
    let longest = refusal(&"h".repeat(40), &"a".repeat(12)).replace("skiff", &"m".repeat(34));
    assert!(
        longest.len() < 240,
        "in under 240 bytes at its longest: {}",
        longest.len()
    );
}

// A harness's held spawn asks no sprout: it asks a start whose
// command opens a new pi told which hypha to load, and five of the
// seven began so. That start, a cell's, is held to the same: a
// second session of a hypha a session extends is refused in the
// same words before anything starts.
#[tokio::test]
async fn a_start_whose_new_pi_loads_a_hypha_a_live_session_extends_is_refused_the_same() {
    for (what, (address, machine), more, asked_by, named) in extenders() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = forking_skiff(dir.path(), &[], By::Agent(Kind::None));
        let id = if address.starts_with("s-") {
            address
        } else {
            "s-lead"
        };
        works(&skiff, (id, address, machine), &more);
        let command = loading(asked_by);
        let command: Vec<&str> = command.iter().map(String::as_str).collect();
        let asked = start_of(dir.path(), &command);

        let asking = answered(&skiff, Ok(Request::Start(asked)));
        let answered = Box::pin(answered_unstarted(dir.path(), asking)).await;

        let Answer::Err(why) = answered else {
            panic!("{what}: a second session of its hypha is refused in words: {answered:?}");
        };
        assert_eq!(
            why,
            refusal(asked_by, &named),
            "{what}: in the words a sprout onto it is refused in"
        );
    }
}

// An inoculate that says why its session stays, and one whose
// spawner's realm was chosen or whose fence stages its spawns, each
// set one more variable before the same new pi. The node read such a
// start as no new pi, so it was told no hypha of it, and a second
// session began on a hypha a sprouted session extended. Each is a
// harness's held spawn still, refused in the same words.
#[tokio::test]
async fn a_start_whose_new_pi_is_told_why_it_stays_is_refused_a_hypha_a_session_extends() {
    let stays = r#"PI_SESSION_STAYS={"why":"only this machine holds the screen","by":"4UHC5Q"}"#;
    let chosen = "PI_REALM_CHOSEN_BY=inoculate";
    let staged = "PI_FENCE_STAGE=01937a2e-5b7c-7d3e-9f4a-0123456789ab";
    for (what, sets) in [
        ("one that says why its session stays", vec![stays]),
        ("one whose spawner's realm was chosen", vec![chosen]),
        ("one the fence's stage lists", vec![staged]),
        (
            "all three, as an inoculate that says `stays` writes them",
            vec![staged, "PI_SANDBOX=fence", chosen, stays],
        ),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = forking_skiff(dir.path(), &[], By::Agent(Kind::None));
        works(&skiff, ("s-lead", "4UHC5Q", "skiff"), &json!({}));
        let loads = format!("QUEST_WORKFLOW_AUTOLOAD_ID={HYPHA}");
        let mut command = vec!["env", &loads];
        command.extend(sets);
        command.extend(["sh", "-c", "pi"]);
        let asked = start_of(dir.path(), &command);

        let asking = answered(&skiff, Ok(Request::Start(asked)));
        let answered = Box::pin(answered_unstarted(dir.path(), asking)).await;

        let Answer::Err(why) = answered else {
            panic!("{what}: a second session of its hypha is refused in words: {answered:?}");
        };
        assert_eq!(
            why,
            refusal(HYPHA, "4UHC5Q"),
            "{what}: in the words a sprout onto it is refused in"
        );
    }
}

// A gift is a worker machine's to make, for a lane it begins on a
// worker machine beside it. The node's own socket makes none, and a
// session begun as if it had would stand where its hypha isn't
// held, so a sprout that asks one there starts nothing and is told
// the ask that does.
#[tokio::test]
async fn a_sprout_that_asks_a_gift_at_the_nodes_own_socket_is_refused_and_told_to_ask_without() {
    let told = "skiff gives no hypha on a sprout at its own socket, so nothing was started: ask \
                again without `give`, and its session is told the hypha all the same";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = forking_skiff(dir.path(), &[], By::Person);
    let logged = logged_by(&mut skiff);
    let mut asked = serde_json::to_value(sprout_on_skiff(dir.path())).expect("a sprout said");
    asked["quest"] = json!(HYPHA);
    asked["give"] = json!(true);
    let asked: Sprout = serde_json::from_value(asked).expect("a sprout may ask a gift");

    let asking = skiff.sprouted_within(asked, PATIENCE);
    let answered = Box::pin(answered_unstarted(dir.path(), asking)).await;

    let Answer::Err(why) = answered else {
        panic!("a gift asked at the node's own socket is refused in words: {answered:?}");
    };
    assert_eq!(
        why, told,
        "the machine first, ending on the ask that starts"
    );
    assert_eq!(
        logged(),
        format!("a sprout is refused at the node's socket: {told}\n"),
        "the log says one line, the socket and the refusal, which says no word back"
    );
    let longest = told.replace("skiff", &"m".repeat(34));
    assert!(
        longest.len() < 240,
        "in under 240 bytes at its longest: {}",
        longest.len()
    );
}

// A handover is no second session: the session that extended the
// hypha ended, or its machine is out of reach, and nothing says it
// runs. A sprout onto its hypha starts, as it did before a second
// session was refused.
#[tokio::test]
async fn pin_that_a_sprout_naming_a_hypha_whose_session_ended_or_is_out_of_reach_starts() {
    let ended = json!({"ended": "2026-11-06T07:00:00Z"});
    let parked = json!({"state": "parked"});
    for (what, machine, more, unreached) in [
        ("a session that ended here", "skiff", &ended, false),
        (
            "one parked in no hold the node knows",
            "kestrel",
            &parked,
            false,
        ),
        ("one on a machine out of reach", "kestrel", &json!({}), true),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = forking_skiff(dir.path(), &[], By::Person);
        works(&skiff, ("s-lead", "4UHC5Q", machine), more);
        if unreached {
            let now = jiff::Timestamp::now().as_second();
            (skiff
                .store
                .mark_unreachable("s-lead", machine, now, None, now))
            .expect("marked out of reach");
            skiff.read_sessions();
        }

        let asking = skiff.sprouted_within(sprout_onto(dir.path(), HYPHA), PATIENCE);
        let _let_go = Box::pin(started(dir.path(), asking)).await;

        assert!(
            dir.path().join("given").exists(),
            "{what}: its hypha takes a new session"
        );
    }
}

// A sprout that names no hypha is new work, whatever the sessions
// beside it extend, and one that names a hypha no session extends
// is that hypha's first.
#[tokio::test]
async fn pin_that_a_sprout_naming_no_hypha_or_one_no_session_extends_starts() {
    let other = "QEST-20261107-TIDES1";
    for (what, asked) in [
        ("no hypha named", None),
        ("another hypha named", Some(other)),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = forking_skiff(dir.path(), &[], By::Person);
        works(&skiff, ("s-lead", "4UHC5Q", "skiff"), &json!({}));
        let asked = asked.map_or_else(
            || sprout_on_skiff(dir.path()),
            |hypha| sprout_onto(dir.path(), hypha),
        );

        let asking = skiff.sprouted_within(asked, PATIENCE);
        let _let_go = Box::pin(started(dir.path(), asking)).await;

        assert!(
            dir.path().join("given").exists(),
            "{what}: a session is started beside one that extends a hypha"
        );
    }
}

// A start that reopens a session opens no new pi, whatever hypha it
// is told to load: a regrow and a session the node brings back each
// name the session they reopen, and a carry's arrival runs the
// script that takes its session up again. Each is a handover of a
// session that stands, and starts beside a session that extends
// its hypha as it did before.
#[tokio::test]
async fn pin_that_a_start_that_reopens_a_session_starts_beside_one_on_its_hypha() {
    let loads = format!("QUEST_WORKFLOW_AUTOLOAD_ID={HYPHA}");
    let moved = crate::carry::Done {
        session: "s-moved".to_owned(),
        started_before: None,
    };
    let arrival = crate::carry::arriving(HYPHA, "kestrel", "skiff", &moved, None).command;
    let commands: [(&str, Vec<&str>); 3] = [
        (
            "a regrow, or a session brought back",
            vec!["pi", "--session", "s-moved"],
        ),
        (
            "a session reopened and told its hypha",
            vec!["env", &loads, "pi", "--session", "s-moved"],
        ),
        (
            "a carry's arrival",
            arrival.iter().map(String::as_str).collect(),
        ),
    ];
    for (what, command) in commands {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = forking_skiff(dir.path(), &[], By::Person);
        works(&skiff, ("s-lead", "4UHC5Q", "skiff"), &json!({}));
        let asked = start_of(dir.path(), &command);

        let asking = answered(&skiff, Ok(Request::Start(asked)));
        let _let_go = Box::pin(started(dir.path(), asking)).await;

        assert!(
            dir.path().join("given").exists(),
            "{what}: a session that stands is taken up again"
        );
    }
}

// A new pi told to load a hypha whose session ended is that hypha's
// one session, and one told to load none is new work.
#[tokio::test]
async fn pin_that_a_start_whose_new_pi_loads_a_hypha_no_live_session_extends_starts() {
    let ended = json!({"ended": "2026-11-06T07:00:00Z"});
    let loads = loading(HYPHA);
    let loads: Vec<&str> = loads.iter().map(String::as_str).collect();
    for (what, more, command) in [
        ("a hypha whose session ended", &ended, loads.clone()),
        ("no hypha told", &json!({}), vec!["pi"]),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = forking_skiff(dir.path(), &[], By::Person);
        works(&skiff, ("s-lead", "4UHC5Q", "skiff"), more);
        let asked = start_of(dir.path(), &command);

        let asking = answered(&skiff, Ok(Request::Start(asked)));
        let _let_go = Box::pin(started(dir.path(), asking)).await;

        assert!(
            dir.path().join("given").exists(),
            "{what}: a new pi is started"
        );
    }
}

// An asker that hears no answer asks again under the name it gave
// its start, and by then the session that start began is the one
// that extends the hypha. The ask again is answered that session,
// a sprout's and a start's alike, and is no second one to refuse:
// refused, its asker would sprout again naming no hypha, and a
// second cell would begin for the one piece of work.
#[tokio::test]
async fn pin_that_an_ask_again_under_its_name_is_answered_the_session_its_first_began() {
    let loads = loading(HYPHA);
    let loads: Vec<&str> = loads.iter().map(String::as_str).collect();
    for sprouted in [true, false] {
        let what = if sprouted { "a sprout" } else { "a start" };
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = forking_skiff(dir.path(), &[], By::Person);
        let asks = || async {
            if sprouted {
                let mut asked = sprout_onto(dir.path(), HYPHA);
                asked.once = Some("01J-harbour".to_owned());
                skiff.sprouted_within(asked, PATIENCE).await
            } else {
                let mut asked = start_of(dir.path(), &loads);
                asked.once = Some("01J-harbour".to_owned());
                answered(&skiff, Ok(Request::Start(asked))).await
            }
        };
        let held_by = |answer: Answer| match answer {
            Answer::Ok(Response::Started(started)) => started.held,
            other => panic!("{what}: it is answered a session: {other:?}"),
        };
        let first = asks();
        tokio::pin!(first);
        let given = holder_given(dir.path(), &mut first).await;
        fs::remove_file(dir.path().join("given")).expect("what the holder was given");
        let held = given_after(&given, "--id").to_owned();
        let (holder, program) = holds_for_real(&dir.path().join("held"), &held);
        let _let_go = LetGo(vec![holder, program]);
        // The session its first ask began says the hypha it works.
        let runs = json!({"owner": {"pid": program}});
        works(&skiff, ("s-lane", "LANE01", "skiff"), &runs);
        let first = tokio::time::timeout(PATIENCE, first).await;
        let first = held_by(first.expect("the first is answered within patience"));

        let again = tokio::time::timeout(PATIENCE, Box::pin(asks())).await;

        let again = held_by(again.expect("the ask again is answered within patience"));
        assert_eq!(first, held, "{what}: the first is answered its session");
        assert_eq!(again, held, "{what}: asked again, the same session");
        assert!(
            !dir.path().join("given").exists(),
            "{what}: one holder is started for the two asks"
        );
    }
}

// The refusal ends on a sprout, which a cell takes and a hand at a
// launcher can't: the person's own start of a new pi onto a hypha
// a session extends is started as it was, so nothing he does where
// he stands is met with a way he can't take.
#[tokio::test]
async fn pin_that_a_start_the_person_asks_himself_starts_beside_a_session_on_its_hypha() {
    let loads = loading(HYPHA);
    let loads: Vec<&str> = loads.iter().map(String::as_str).collect();
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = forking_skiff(dir.path(), &[], By::Person);
    works(&skiff, ("s-lead", "4UHC5Q", "skiff"), &json!({}));
    let asked = start_of(dir.path(), &loads);

    let asking = answered(&skiff, Ok(Request::Start(asked)));
    let _let_go = Box::pin(started(dir.path(), asking)).await;

    assert!(
        dir.path().join("given").exists(),
        "the person's own start is refused nothing"
    );
}

#[tokio::test]
async fn a_quest_that_is_no_id_is_refused_at_the_nodes_own_socket_naming_its_realms_list() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = forking_skiff(dir.path(), &[], By::Person);
    let mut asked = serde_json::to_value(sprout_on_skiff(dir.path())).expect("a sprout said");
    asked["quest"] = json!("not a quest");
    let asked: Sprout = serde_json::from_value(asked).expect("a sprout may name its quest");

    let answered = skiff.sprouted_within(asked, PATIENCE).await;

    let Answer::Refused(refused) = answered else {
        panic!("a quest that is no id is refused by a code: {answered:?}");
    };
    assert_eq!(
        (refused.code, refused.why.as_str()),
        (
            flow::Code::NotACell,
            "\"not a quest\" isn't a hypha's id, so nothing was started: the key quest takes \
             one to 40 letters, digits and dashes with no dash first, as a hypha's id is \
             written: `mycelium --realm work hyphae list` lists them"
        ),
        "by the code a launcher knows, ending on the call that lists them in its realm"
    );
    assert_eq!(
        fs::read_dir(dir.path().join("held")).map_or(0, Iterator::count),
        0,
        "and nothing was held for it"
    );
}
