//! Which starts a node keeps as a rehearsal: one that makes its own
//! hypha, and no other. A rehearsal's asks are kept from the person,
//! so a start that said the word of work that stands would hide what
//! that work asks of them. A sprout says which hypha its session
//! works in the seed its command hands over, so the node reads the
//! command: a sprout's own whose seed names no hypha to work and no
//! id for one is kept, and every other start that bears the word is
//! refused and begins nothing, whoever said the word, the node of a
//! rehearsal's hold among them.

use super::*;

/// What a start that bears the word is told where it `is` none that
/// makes its own hypha.
fn refused_as(is: &str) -> String {
    format!(
        "a start is kept as a rehearsal only where it makes its own hypha, and this one {is}, \
         so nothing was started: a rehearsal's asks are kept from the person, so none is \
         started onto work that stands. It says it is a rehearsal, or was asked from a \
         rehearsal's hold, whose node says so of every start asked from it. What starts as \
         one is a sprout that names no hypha to work and no id for one"
    )
}

/// What it is told where its command is no sprout's own.
const NO_SPROUT: &str = "is no sprout's own command";

/// A sprout's own command, handing its session a seed that says
/// `more` beside the words it is to work.
pub(super) fn a_sprouts(more: &Value) -> Vec<String> {
    let mut seed = json!({"v": 1, "words": "make tea", "id": "0123abcd"});
    for (word, value) in more.as_object().into_iter().flatten() {
        seed[word] = value.clone();
    }
    sprout::command("make tea", Some(&seed.to_string()))
}

/// `fenced`, declaring no fence, running `command` and saying its
/// session is a rehearsal.
fn rehearsing_by(fenced: &Start, command: Vec<String>) -> Start {
    a_rehearsal(&Start {
        command,
        ..declaring_none(fenced)
    })
}

/// Holds the start a sprout becomes as it is relayed to the machine
/// it lands on to being kept as a rehearsal where its seed names no
/// hypha, whichever relay says it, proved or not: it makes its own.
async fn a_relayed_sprout_that_makes_its_own_hypha_is_booked_as_a_rehearsal() {
    for marked in [
        (MAKER, true, true),
        (BESIDE, true, false),
        (MAKER, false, true),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
        let said = rehearsing_by(&fenced, a_sprouts(&json!({})));
        let began = relayed_as(&link, dir.path(), marked, said).await;
        assert!(began.is_ok(), "{marked:?}'s relay begins: {began:?}");
        let booked = booked_last(dir.path());
        assert_eq!(
            booked.get(WORD),
            Some(&json!(true)),
            "{marked:?}'s relay of a sprout that makes its hypha, as it is booked: {booked}"
        );
    }
}

// Every other start that bears the word is refused, saying what it
// is and what starts as a rehearsal, and begins nothing: a sprout
// that names the hypha its session works, as one onto a standing
// hypha or a ramus given beside it does; one that names an id for
// its hypha, which no node can tell from one that stands; one
// seeded with a link, which may be a link to work a hypha that
// stands holds; one that hands over no seed; and any command that
// is no sprout's own. A sprout that makes its own hypha is kept,
// and the same start without the word begins as it ever did.
#[tokio::test]
async fn a_relayed_start_that_makes_no_hypha_of_its_own_is_refused_as_a_rehearsal() {
    let seedless = sprout::command("make tea", None);
    let cases = [
        (
            a_sprouts(&json!({"quest": QUEST})),
            "names the hypha its session works",
        ),
        (
            a_sprouts(&json!({"quest_as": QUEST})),
            "names an id for its hypha",
        ),
        (
            a_sprouts(&json!({"link": "https://example.com/pull/7"})),
            "is seeded with a link, which a hypha that stands may hold",
        ),
        (
            seedless,
            "hands its session no seed, so nothing says which hypha it makes",
        ),
        (vec!["pi".to_owned()], NO_SPROUT),
    ];
    for (command, is) in cases {
        for marked in [(MAKER, true, true), (BESIDE, true, false)] {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let (link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
            let said = rehearsing_by(&fenced, command.clone());
            let began = relayed_as(&link, dir.path(), marked, said).await;
            assert_eq!(
                began,
                Err(refused_as(is)),
                "{marked:?}'s relay of a start that {is}, saying the word"
            );
            assert!(
                !dir.path().join("given").exists(),
                "and no holder was begun for one that {is}"
            );
        }
    }
    a_relayed_sprout_that_makes_its_own_hypha_is_booked_as_a_rehearsal().await;
    a_relayed_start_that_says_nothing_of_a_rehearsal_is_refused_by_none_of_it().await;
}

/// Holds the same start without the word to beginning as it ever
/// did: the rule reads only a start that bears it.
async fn a_relayed_start_that_says_nothing_of_a_rehearsal_is_refused_by_none_of_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
    let plain = Start {
        command: a_sprouts(&json!({"quest": QUEST})),
        ..declaring_none(&fenced)
    };
    let began = relayed_as(&link, dir.path(), (MAKER, true, true), plain).await;
    assert!(began.is_ok(), "a sprout onto a hypha begins: {began:?}");
    let booked = booked_last(dir.path());
    assert_eq!(
        booked.get(WORD),
        None,
        "and is booked with no word of a rehearsal: {booked}"
    );
}

// What a rehearsal's hold itself starts bears the word by the node's
// own saying, so a start onto anything but a hypha of its own is
// refused there, never begun unmarked: a plain start asked from the
// hold goes to no machine, a gate asked from it, which begins no
// session, goes saying nothing, and once a newer start of that hold
// says nothing a start asked from it goes.
#[tokio::test]
async fn a_start_asked_from_a_rehearsals_hold_is_refused_and_a_gate_is_not() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, relayed) = asked_from_a_hold(dir.path()).await;
    booked_here(&skiff, &booked_just_now(true));
    let began = asks_tern(&skiff, &["pi"]).await;
    assert_eq!(
        began.err(),
        Some(refused_as(NO_SPROUT)),
        "a plain start asked from a rehearsal's hold"
    );
    drop(asks_tern(&skiff, &["nix-offload", "answer", QUEST, COMMIT]).await);
    booked_here(&skiff, &booked_just_now(false));
    let began = asks_tern(&skiff, &["pi"]).await;
    assert!(began.is_ok(), "and the one after: {began:?}");
    let relayed = relayed.lock().expect("no test panicked holding it").clone();
    assert_eq!(
        words_of(&relayed),
        [None, None],
        "tern is asked the gate and the start once the hold is none, each saying nothing \
         of a rehearsal, and never the start from the rehearsal's hold: {relayed:?}"
    );
}

/// The sprout [`sprout_on_skiff`] makes of `dir`, naming the hypha
/// its session works.
fn a_sprout_onto_a_hypha(dir: &Path) -> Sprout {
    Sprout {
        quest: Some(QUEST.to_owned()),
        ..sprout_on_skiff(dir)
    }
}

// A rehearsal starts nothing onto work that stands: a sprout asked
// from a hold the book keeps as a rehearsal's, naming the hypha its
// session works and saying no word itself, is refused, where the
// same sprout from a hold that is none begins.
#[tokio::test]
async fn a_sprout_onto_a_hypha_asked_from_a_rehearsals_hold_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = forking_skiff(dir.path(), &[], By::Person);
    booked_here(&skiff, &booked_just_now(true));
    skiff.vouched = Some(Arc::new(Vouched {
        by: By::Person,
        charged: None,
        unfenced: None,
        sprouted_from: Some(HELD.to_owned()),
    }));
    let asked = a_sprout_onto_a_hypha(dir.path());
    let sprouting = skiff.sprouted_within(asked, Duration::from_millis(20));
    let answered = tokio::time::timeout(PATIENCE, sprouting).await;
    let why = match answered.expect("the sprout is answered") {
        Answer::Ok(began) => panic!("a rehearsal's sprout onto a hypha began: {began:?}"),
        Answer::Err(why) => why,
        Answer::Refused(refused) => refused.why,
    };
    assert!(
        why.contains("names the hypha its session works"),
        "it is refused as a start onto a hypha that stands: {why}"
    );
    assert!(
        !dir.path().join("given").exists(),
        "and no holder was begun for it"
    );
}

// A fork joins its source's hypha, so the fork of a rehearsal makes
// no hypha of its own and is refused, where the fork of any other
// session is booked with no word.
#[tokio::test]
async fn a_fork_of_a_session_in_a_rehearsals_hold_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    logged(dir.path(), "s-here");
    let skiff = forking_skiff(dir.path(), &[("s-here", "HERE01", "skiff")], By::Person);
    booked_here(&skiff, &booked_just_now(true));
    let held = Some(HELD.to_owned());
    let source = Session {
        held,
        ..listed(&skiff, "s-here")
    };
    skiff.lock().state.set_sessions(vec![source]);
    let forked = skiff.forked(fork_of("s-here"), Duration::from_millis(20));
    let forked = tokio::time::timeout(PATIENCE, forked).await;
    let why = forked.expect("the fork is answered").err();
    assert!(
        why.as_ref().is_some_and(|why| why.contains(NO_SPROUT)),
        "the fork of a rehearsal is refused as no sprout's own: {why:?}"
    );
    assert!(
        !dir.path().join("given").exists(),
        "and no holder was begun for it"
    );
}

// The arrival of a carry is a session that stands, begun again
// where it lands. The machine it lands on kept no line of that
// carry, so it keeps the word only as a relay a link's key proved
// passes it on, which read its own line; one no key proved is
// refused, and begins nothing.
#[tokio::test]
async fn a_relayed_arrival_is_kept_as_a_rehearsal_of_a_proved_relay_alone() {
    let done = crate::carry::Done {
        session: "s-kelp".to_owned(),
        started_before: None,
    };
    let unproved = "is the arrival of a carry relayed by an end no key proved";
    for (marked, kept) in [((MAKER, true, true), true), ((MAKER, false, true), false)] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
        let arrival = crate::carry::arriving(QUEST, MAKER, "skiff", &done, None);
        let said = rehearsing_by(&fenced, arrival.command);
        let began = relayed_as(&link, dir.path(), marked, said).await;
        let refused = began.as_ref().is_err_and(|why| why.contains(unproved));
        assert_eq!(
            !refused, kept,
            "{marked:?}'s relay of an arrival that says the word: {began:?}"
        );
    }
}

/// The lines the log holds of a hold begun as a rehearsal.
fn begun_said() -> Vec<String> {
    crate::lines::said_holding("rehearsal starts: ")
}

// Each hold begun as a rehearsal is said in the node's log as its
// id is minted, in a line that opens as every such line does, so
// what reads a machine's log counts them: with the hold's id, which
// its session's row says beside its address, and who asked the
// start. A start that says no word says no such line.
#[test]
fn a_hold_begun_as_a_rehearsal_is_said_in_the_log_with_its_id_and_who_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = starts::Starts::at(dir.path().join("starts.jsonl"));
    let mut plain = serde_json::to_value(start_of_skiff()).expect("a start is JSON");
    drop(book.mints(&start_of_skiff()).minted("0a11".to_owned()));
    assert!(
        begun_said().is_empty(),
        "a start that says nothing of a rehearsal says no such line"
    );
    let askers = [
        (json!({"cell": "HARBOR"}), "the cell HARBOR"),
        (json!("person"), "the person"),
    ];
    for (at, (by, who)) in askers.into_iter().enumerate() {
        plain["asked"] = json!({"by": by, "at": 1, "words": "0".repeat(64)});
        let said: Start = serde_json::from_value(rehearsing(plain.clone()))
            .expect("a start reads that says who asked it");
        let held = book.mints(&said).minted(format!("5e55101{at}"));
        assert_eq!(
            begun_said().last().map(String::as_str),
            Some(&*format!(
                "rehearsal starts: the hold {held} begins here as a rehearsal, asked by {who}"
            )),
            "the line of a hold begun as a rehearsal, asked by {who}"
        );
    }
    assert_eq!(begun_said().len(), 2, "one line for each hold begun so");
}
