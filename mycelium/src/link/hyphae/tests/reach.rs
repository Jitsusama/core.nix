//! Proves which quests an end reaches by this machine's own marks: one
//! it was given that is shared still in its own right, and one under
//! such a quest, the walk up reading no README this machine knows may
//! be a worker's word; nothing above a quest. A view is asked of none
//! of them: it is answered of any quest, for a view's word whole.

use serde_json::Value;

use super::*;
use crate::share::exchange::Begun;

// KP0L6A's rulings of 5 December 2026 (07601f76, b40fb479), on HBZALA's
// word that lanes on a room run unfenced: an end reads what it was
// given and what hangs under it, by this machine's own record, never
// by an id it supplies alone; nothing above, until the store keeps a
// record of whose word a README is; and nothing of a quest a person
// stopped sharing, whatever mark stands.
#[test]
fn an_end_reaches_a_quest_it_was_given_and_those_under_it_and_none_above() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kept(dir.path());
    for (id, how) in [
        (GIVEN, "the quest it was given"),
        (UNDER, "one under it, which skiff shares with nobody"),
        (DEEPER, "one under that"),
    ] {
        assert!(reaches(&places, "tern", id), "tern reaches {how}");
    }
    // Folders that are no quest's, each naming the given quest above it.
    for stray in ["notes", "QEST-20261116-under2"] {
        quest(&places, stray, Some(GIVEN));
    }
    for (id, how) in [
        (ABOVE, "the quest above the one it was given"),
        (TOP, "the one above that"),
        (SIBLING, "a sibling of the quest it was given"),
        (STRANGER, "a quest apart from its own"),
        (OSPREYS, "a quest given to another end"),
        (ABSENT, "a quest this machine doesn't hold"),
        ("", "no id"),
        (
            "../QEST-20261116-KESTRL",
            "a path to the quest it was given",
        ),
        ("notes", "a folder that is no quest's, whatever it names"),
        ("QEST-20261116-under2", "an id shaped as no quest's is"),
    ] {
        assert!(!reaches(&places, "tern", id), "tern doesn't reach {how}");
    }
    assert!(
        reaches(&places, "osprey", OSPREYS) && !reaches(&places, "osprey", GIVEN),
        "each end reaches by its own marks"
    );
    assert!(
        !reaches(&places, "kestrel", GIVEN),
        "an end given nothing reaches nothing"
    );
    // A quest under the given one that a person stopped sharing is
    // answered nothing, and nor is what hangs under it.
    shared(&places, UNDER);
    (places.ledgers().stop(UNDER)).expect("stopped by a person");
    assert!(
        reaches(&places, "tern", GIVEN)
            && !reaches(&places, "tern", UNDER)
            && !reaches(&places, "tern", DEEPER),
        "a quest a person stopped sharing is answered to nobody, with what is under it"
    );
    // And the given quest itself, whatever mark stands.
    (places.ledgers().stop(GIVEN)).expect("stopped by a person");
    assert!(places.given("tern", GIVEN), "its mark stands");
    assert!(
        !reaches(&places, "tern", GIVEN),
        "a quest given and shared no longer is answered nothing"
    );
}

// Our council's round of 5 December 2026 broke the first rule three
// ways, each through a README a worker may have written: a quest's
// parent is its README's word. So nothing above a quest is reached,
// and the walk up from one reads no README of a quest the asking end
// was given or any worker began.
#[test]
fn a_readme_a_worker_may_have_written_leads_to_no_quest() {
    const FORGED: &str = "QEST-20261116-FORGED";
    const CHILD: &str = "QEST-20261116-CHILD1";
    const BEGUN: &str = "QEST-20261116-BEGUN1";
    const NAMES: &str = "QEST-20261116-NAMES1";
    const OSPREY_BEGAN: &str = "QEST-20261116-OBEGUN";
    const NAMES_OSPREYS: &str = "QEST-20261116-ONAMES";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kept(dir.path());
    let reached = |id: &str| reaches(&places, "tern", id);

    // A quest tern writes names any quest above it.
    quest(&places, VICTIM, Some(STRANGER));
    quest(&places, WRITTEN, Some(VICTIM));
    shared(&places, WRITTEN);
    (places.give_to_write("tern", WRITTEN)).expect("given to tern to write");
    assert!(reached(WRITTEN), "tern reaches the quest it writes");
    for id in [VICTIM, STRANGER] {
        assert!(
            !reached(id),
            "the parent a quest tern writes names is tern's own word, so {id} isn't reached"
        );
    }

    // A quest tern wrote names the quest tern was given above it, and a
    // person then stops sharing it: its README is tern's word still.
    quest(&places, FORGED, Some(GIVEN));
    quest(&places, CHILD, Some(FORGED));
    shared(&places, FORGED);
    (places.give_to_write("tern", FORGED)).expect("given to tern to write");
    assert!(
        reached(FORGED) && reached(CHILD),
        "while it is shared, it and what is under it are reached"
    );
    (places.ledgers().stop(FORGED)).expect("stopped by a person");
    assert!(
        !reached(FORGED) && !reached(CHILD),
        "once a person stopped sharing it, what its README names above it leads nowhere"
    );

    // A quest tern began is here by tern's word alone, at an id tern
    // chose: it is tern's to read, and anchors nothing that names it.
    assert!(matches!(places.begin_for("tern", BEGUN), Ok(Begun::Taken)));
    quest(&places, BEGUN, Some(GIVEN));
    quest(&places, NAMES, Some(BEGUN));
    assert!(reached(BEGUN), "the quest it began is its own");
    assert!(
        !reached(NAMES),
        "a quest naming one tern began above it is under no quest skiff gave tern"
    );
    // Nor does one another worker began lead to the quest tern was given.
    assert!(matches!(
        places.begin_for("osprey", OSPREY_BEGAN),
        Ok(Begun::Taken)
    ));
    quest(&places, OSPREY_BEGAN, Some(GIVEN));
    quest(&places, NAMES_OSPREYS, Some(OSPREY_BEGAN));
    assert!(
        !reached(OSPREY_BEGAN) && !reached(NAMES_OSPREYS),
        "the README of a quest any worker began is never walked"
    );
}

// Our council's re-read of 5 December 2026 found two more ways in. A
// quest a person stopped sharing has a ledger again, its stop standing,
// once a quest under it is shared: one kept for its README alone, as
// the quest above another. And a quest another worker was given to
// write is none the asking end was given, so its README, that worker's
// word, was walked. A quest's ledger says what a worker wrote of it.
#[test]
fn a_ledger_kept_for_a_readme_alone_anchors_nothing_and_a_readme_a_worker_wrote_is_not_walked() {
    const THEIRS: &str = "QEST-20261116-THEIRS";
    const BELOW: &str = "QEST-20261116-BELOW1";
    const ONCE: &str = "QEST-20261116-ONCE01";
    const AFTER: &str = "QEST-20261116-AFTER1";
    const ENDED: &str = "QEST-20261116-ENDED1";
    const KID: &str = "QEST-20261116-KID001";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kept(dir.path());
    let reached = |id: &str| reaches(&places, "tern", id);
    // What the share keeps once it takes a README `worker` wrote of `id`.
    let wrote = |worker: &str, id: &str| {
        let mut held = places.ledgers().hold(id).expect("its ledger held");
        let written = held.ledger.written.entry(worker.to_owned()).or_default();
        written.insert("README.md".to_owned(), 1);
        held.keep().expect("its ledger kept");
    };

    // A quest under tern's that osprey was given to write.
    quest(&places, THEIRS, Some(GIVEN));
    quest(&places, BELOW, Some(THEIRS));
    shared(&places, THEIRS);
    (places.give_to_write("osprey", THEIRS)).expect("given to osprey to write");
    assert!(
        reached(THEIRS) && reached(BELOW),
        "a quest under tern's is reached while its README is skiff's own word"
    );
    wrote("osprey", THEIRS);
    assert!(
        !reached(THEIRS) && !reached(BELOW),
        "a README the ledger says a worker wrote is that worker's word, and leads nowhere"
    );
    assert!(
        reaches(&places, "osprey", THEIRS),
        "osprey reaches it still, as the quest it was given"
    );

    // A quest tern wrote, naming tern's quest above it, then taken back
    // from tern alone: its README is tern's word still.
    quest(&places, ONCE, Some(GIVEN));
    quest(&places, AFTER, Some(ONCE));
    shared(&places, ONCE);
    (places.give_to_write("tern", ONCE)).expect("given to tern to write");
    wrote("tern", ONCE);
    assert!(reached(ONCE) && reached(AFTER), "while it is given to tern");
    places
        .take_back("tern", ONCE)
        .expect("taken back from tern");
    assert!(
        !reached(ONCE) && !reached(AFTER),
        "a quest taken back from the end that wrote its README is reached no longer, nor \
         is what hangs under it"
    );

    // A quest skiff stopped sharing of its own accord, the mark of its
    // gift standing, has a ledger again for its README alone once a
    // quest under it is shared by name.
    quest(&places, ENDED, None);
    quest(&places, KID, Some(ENDED));
    shared(&places, ENDED);
    places.give("tern", ENDED).expect("given to tern");
    assert!(reached(ENDED) && reached(KID), "while it is shared");
    places.ledgers().end(ENDED).expect("shared no longer");
    places.offer(KID, &[]).expect("the quest under it shared");
    let ledgers = places.ledgers();
    assert!(
        ledgers.shares(ENDED) && !ledgers.unshared(ENDED) && places.given("tern", ENDED),
        "a ledger is kept for the quest above, with no stop of a person's"
    );
    assert!(
        !reached(ENDED) && !reached(KID),
        "a quest shared for its README alone is none shared still, so it anchors nothing"
    );

    // And so has one a person stopped sharing, the stop standing.
    ledgers.stop(GIVEN).expect("stopped by a person");
    places.offer(UNDER, &[]).expect("the quest under it shared");
    assert!(
        ledgers.shares(GIVEN) && ledgers.unshared(GIVEN),
        "the stopped quest has a ledger again, and its stop stands"
    );
    for id in [GIVEN, UNDER, DEEPER] {
        assert!(
            !reached(id),
            "a quest a person stopped sharing is answered nothing, nor is {id} under it, \
             whatever is shared below"
        );
    }
}

// HBZALA's word on the record asked alone (b3a9b5e8): a quest that
// keeps its documents home names them in its record, so it is reached
// only as one given, which the share sends that end already, and it
// anchors nothing under it: what is reached under it would say, by the
// parent it names, that the quest between is kept home (our council's
// round of 5 December). The mark is read on this machine's disk, by
// the node's own reading of it, and one that can't be read is one.
#[test]
fn a_quest_that_keeps_its_documents_home_is_reached_only_as_given() {
    const HOME: &str = "QEST-20261116-HOME01";
    const BELOW: &str = "QEST-20261116-BELOW1";
    const UNREAD: &str = "QEST-20261116-UNREAD";
    const UNDER_IT: &str = "QEST-20261116-UNDRIT";
    const MIDWAY: &str = "QEST-20261116-MIDWAY";
    const MARKED: &str = "QEST-20261116-MARKED";
    const LOWER: &str = "QEST-20261116-LOWER1";
    const LOWEST: &str = "QEST-20261116-LOWEST";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kept(dir.path());
    let reached = |id: &str| reaches(&places, "tern", id);
    let written = |id: &str, readme: String| {
        std::fs::create_dir_all(places.record(id)).expect("the quest made");
        std::fs::write(places.record(id).join("README.md"), readme).expect("its README written");
    };
    written(
        GIVEN,
        format!("---\nparent: {ABOVE}\ndocuments: home\n---\n"),
    );
    written(
        HOME,
        format!("---\nparent: {GIVEN}\ndocuments: home\n---\n"),
    );
    quest(&places, BELOW, Some(HOME));
    assert!(
        reached(GIVEN),
        "a hypha given keeps its documents home and is reached: the share sends its record"
    );
    assert!(
        reached(UNDER) && !reached(HOME),
        "one under it that keeps its documents home is not, beside one that keeps none"
    );
    assert!(
        !reached(BELOW),
        "nor is what hangs under such a quest, which would tell of it"
    );
    // A README that says a parent and holds what no text does can't be
    // read for its mark, so it is one, and for what hangs under it too.
    written(UNREAD, format!("---\nparent: {GIVEN}\n---\n# Not\0text\n"));
    quest(&places, UNDER_IT, Some(UNREAD));
    assert!(
        !reached(UNREAD) && !reached(UNDER_IT),
        "a mark that can't be read is one"
    );
    // Every quest between is read for its mark, not the nearest alone:
    // a marked quest stands neither next to the quest given nor next to
    // the one asked for.
    quest(&places, MIDWAY, Some(GIVEN));
    written(
        MARKED,
        format!("---\nparent: {MIDWAY}\ndocuments: home\n---\n"),
    );
    quest(&places, LOWER, Some(MARKED));
    quest(&places, LOWEST, Some(LOWER));
    assert!(
        reached(MIDWAY) && !reached(MARKED) && !reached(LOWER) && !reached(LOWEST),
        "nothing is reached through a marked quest, however far under it or the quest given"
    );
}

/// Asks `answering` for `quest`'s `document` as dove does, a machine
/// beside skiff, of skiff's node at `socket`.
fn ask_beside(
    answering: &Answering,
    (socket, places): (&Path, &Places),
    (quest, document): (&str, &str),
    replies: &mpsc::UnboundedSender<Reply>,
) {
    let replies = replies.clone();
    answering.answer_beside(
        Ok((socket.to_owned(), places.clone())),
        Between {
            here: "skiff".to_owned(),
            other: "dove".to_owned(),
        },
        Asked {
            quest: quest.to_owned(),
            document: Some(document.to_owned()),
            by: "5e551011".to_owned(),
        },
        move |reply| {
            let _ = replies.send(reply);
        },
    );
}

/// A node serving `socket` that answers a view's word with a view,
/// and any other name with a document's words.
fn viewing_node(socket: &Path) -> mpsc::UnboundedReceiver<Request> {
    let (_opened, open) = watch::channel(true);
    node(socket, open, move |asked| {
        let Request::Hypha(crate::wire::HyphaAsked {
            quest, document, ..
        }) = asked
        else {
            panic!("a link asks its node for a quest alone: {asked:?}");
        };
        let document = match document.as_deref() {
            Some("open") => json!({"Open": {"home": true}}),
            Some(_) => json!({"Said": "a document's own words"}),
            None => json!(null),
        };
        let answer = json!({"Hypha": {"record": {"id": quest}, "document": document}});
        Ok(serde_json::from_value(answer).expect("an answer the wire says"))
    })
}

/// A node serving `socket` that answers every ask with a record
/// naming a document, and `document` beside it.
fn saying_node(socket: &Path, document: Value) -> mpsc::UnboundedReceiver<Request> {
    let (_opened, open) = watch::channel(true);
    node(socket, open, move |asked| {
        let Request::Hypha(crate::wire::HyphaAsked { quest, .. }) = asked else {
            panic!("a link asks its node for a quest alone: {asked:?}");
        };
        let record = json!({"id": quest, "documents": [{"name": "README.md", "size": 40}]});
        let answer = json!({"Hypha": {"record": record, "document": document}});
        Ok(serde_json::from_value(answer).expect("an answer the wire says"))
    })
}

// Our council 000103: an answer of a kind from a later build is read
// as one this build doesn't know. Written on as that, it would end the
// link of an end from before that reading, where the same answer was
// refused in words before. It crosses to no end, under any name.
#[tokio::test]
async fn an_answer_of_a_kind_this_build_doesnt_know_crosses_to_no_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kept(dir.path());
    let later = dir.path().join("later.sock");
    let _asks = saying_node(&later, json!({"Later": {"cells": []}}));
    let answering = Answering::new();
    let (replies, mut answers) = mpsc::unbounded_channel();
    for document in [PLAN, "open"] {
        ask(
            &answering,
            Ok((later.as_path(), &places)),
            (GIVEN, Some(document), "5e551011"),
            &replies,
        );
        assert_eq!(
            next(&mut answers).await,
            Err("skiff's node answered what skiff's link is too old to read".to_owned()),
            "a later kind crosses for no name: {document}"
        );
    }
    // Our council 000105: nothing asked what the log says of it.
    let said = told();
    for which in [
        format!("a document of {GIVEN}"),
        format!("{GIVEN}'s open view"),
    ] {
        let line = format!(
            "mycelium: tern asked skiff for {which}, for \"5e551011\", which its node \
             didn't answer: what it said is of a kind this link doesn't read"
        );
        assert!(said.contains(&line), "the log says why: {said:?}");
    }
}

// Our council 000105: a view too long for a link's line was kept as
// a document too long is, and crossed as a record beside that, where
// only a view crosses for a view's word.
#[tokio::test]
async fn a_view_too_long_to_write_crosses_as_no_record() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kept(dir.path());
    let long = dir.path().join("long.sock");
    let _asks = saying_node(&long, json!({"Open": {"summary": "a".repeat(400 * 1024)}}));
    let answering = Answering::new();
    let (replies, mut answers) = mpsc::unbounded_channel();
    ask(
        &answering,
        Ok((long.as_path(), &places)),
        (ABOVE, Some("open"), "5e551011"),
        &replies,
    );
    assert_eq!(
        next(&mut answers).await,
        Err("the hypha's view is past what a link answers in one line".to_owned()),
        "a view past the most is refused whole"
    );
    let line = format!(
        "mycelium: tern asked skiff for {ABOVE}'s open view, for \"5e551011\", which its \
         node answered past what a link writes"
    );
    let said = told();
    assert!(said.contains(&line), "and the log says so: {said:?}");
}

/// What skiff's link refuses its node's answer to a view's word with
/// where that is no view: in words that send nobody to ask again, since
/// no second ask mends a node's build (our council 000102).
const NO_VIEW: &str = "skiff's node gave no view of the hypha, as one of a build from before \
                       the view gives none";

// Joel, 6 December: "we ultimately need to have a way for any cell to
// be able to get information it needs". An end was answered only for
// a quest it was given, or one under it, so a cell on a room read
// nothing of most of the realm's quests.
#[tokio::test]
async fn a_view_is_answered_of_a_quest_the_end_doesnt_reach_and_no_other_name_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    let mut asks = viewing_node(&socket);
    let answering = Answering::new();
    let (replies, mut answers) = mpsc::unbounded_channel();
    let hands = Ok((socket.as_path(), &places));

    for quest in [STRANGER, ABOVE, ABSENT] {
        ask(
            &answering,
            hands,
            (quest, Some("open"), "5e551011"),
            &replies,
        );
        assert!(
            written(&answering, &mut answers).await.is_ok(),
            "a view of {quest} is the node's to answer"
        );
        assert_eq!(
            json!(asks.recv().await),
            handed(quest, Some("open")),
            "the node hears the view's word, and who asked"
        );
    }
    // Any other name is a document's, and keeps a document's reach.
    for name in ["Open", "open/", "open.md", "plans/open", " open", "opens"] {
        ask(
            &answering,
            hands,
            (STRANGER, Some(name), "5e551011"),
            &replies,
        );
        assert_eq!(
            next(&mut answers).await,
            Err(UNREACHED.to_owned()),
            "{name:?} is no view's word, so it is refused as a document is"
        );
    }
    ask(&answering, hands, (STRANGER, None, "5e551011"), &replies);
    assert_eq!(next(&mut answers).await, Err(UNREACHED.to_owned()));

    // A machine beside this one is answered a view as one it made is.
    ask_beside(&answering, (&socket, &places), (STRANGER, "open"), &replies);
    assert!(
        written(&answering, &mut answers).await.is_ok(),
        "a machine beside is answered a view too"
    );
    ask_beside(&answering, (&socket, &places), (STRANGER, PLAN), &replies);
    assert!(
        next(&mut answers).await.is_err(),
        "and no document of a quest it doesn't reach"
    );
    let said = told();
    assert_eq!(
        said[0],
        format!(
            "mycelium: tern asked skiff for {STRANGER}'s open view, for \"5e551011\", which \
             its node answered"
        ),
        "the log says a view was asked for, of which quest and by whom: {said:?}"
    );

    // No mark is asked of a view, so nothing but a view crosses for
    // one: a node that answered its ask with a document's words has
    // them refused here (our council 000099).
    let wordy = dir.path().join("wordy.sock");
    let _asks = answering_node(&wordy, "a document's own words");
    ask(
        &answering,
        Ok((wordy.as_path(), &places)),
        (STRANGER, Some("open"), "5e551011"),
        &replies,
    );
    assert_eq!(
        next(&mut answers).await,
        Err(NO_VIEW.to_owned()),
        "a document's words cross for no view"
    );

    // Nor does a record alone, or one beside why a document is kept:
    // a node from before the view answers its word of a quest kept
    // home so, its record naming every document (our council 000101).
    for (at, document) in [json!({"Kept": "Home"}), json!(null)]
        .into_iter()
        .enumerate()
    {
        let older = dir.path().join(format!("older-{at}.sock"));
        let _asks = saying_node(&older, document.clone());
        ask(
            &answering,
            Ok((older.as_path(), &places)),
            (STRANGER, Some("open"), "5e551011"),
            &replies,
        );
        assert_eq!(
            next(&mut answers).await,
            Err(NO_VIEW.to_owned()),
            "nothing but a view crosses for one: {document}"
        );
    }
}

/// What skiff's link refuses its node's answer to a cell's view with
/// where that is none.
const NO_CELL: &str = "skiff's node gave no view of a cell, as one of a build from before the \
                       view gives none";

/// A node serving `socket` that answers every ask with the quest's
/// answer `answer`, whatever was asked.
fn saying(socket: &Path, answer: &Value) -> mpsc::UnboundedReceiver<Request> {
    let (_opened, open) = watch::channel(true);
    let answer = json!({"Hypha": answer});
    node(socket, open, move |_asked| {
        Ok(serde_json::from_value(answer.clone()).expect("an answer the wire says"))
    })
}

// KP0L6A's de799426, 7 December 2026: a room reads how a far cell
// stands of the machine it hangs from. A cell's view is of no quest,
// so the record that rides with a quest's view rides with none of
// it, and a machine beside this one, which hangs from the same
// machine, asks that one and not this.
#[tokio::test]
async fn a_cells_view_crosses_only_as_its_own_answer_and_to_no_machine_beside() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (places, socket) = (kept(dir.path()), dir.path().join("node.sock"));
    let cells = json!({"machine": "skiff", "cells": [], "more": false});
    let own = json!({"record": null, "document": {"Cells": cells}});
    let mut asks = saying(&socket, &own);
    let answering = Answering::new();
    let (replies, mut answers) = mpsc::unbounded_channel();
    let hands = Ok((socket.as_path(), &places));

    for (name, word) in [("skiff", "cells"), ("7WRKR1", "cell")] {
        ask(&answering, hands, (name, Some(word), "5e551011"), &replies);
        assert_eq!(
            json!(written(&answering, &mut answers).await),
            json!({"Ok": {"Hypha": own}}),
            "{word} of {name} is the node's to answer, with no mark asked"
        );
        assert_eq!(
            json!(asks.recv().await),
            handed(name, Some(word)),
            "the node hears the view's word, of what, and who asked"
        );
    }
    let said = told();
    assert_eq!(
        said.first().map(String::as_str),
        Some(
            "mycelium: tern asked skiff for the view of a machine's cells, for \"5e551011\", \
             which its node answered"
        ),
        "the log says which view was asked and by whom, never of what: {said:?}"
    );

    // Nothing else crosses for the word: a cell's view beside a
    // record, a quest's open view, why a document is kept, or a
    // record alone.
    let others = [
        json!({"record": {"id": "skiff"}, "document": {"Cells": cells}}),
        json!({"record": null, "document": {"Open": {"home": true}}}),
        json!({"record": {"id": "skiff"}, "document": {"Kept": "Home"}}),
        json!({"record": {"id": "skiff"}}),
    ];
    for (at, other) in others.iter().enumerate() {
        let older = dir.path().join(format!("other-{at}.sock"));
        let _asks = saying(&older, other);
        let hands = Ok((older.as_path(), &places));
        ask(
            &answering,
            hands,
            ("skiff", Some("cells"), "5e551011"),
            &replies,
        );
        assert_eq!(
            next(&mut answers).await,
            Err(NO_CELL.to_owned()),
            "only a cell's view beside no record crosses for one: {other}"
        );
    }

    // One past what a link writes in one line crosses as nothing,
    // in words of its own.
    let long = dir.path().join("long.sock");
    let title = "t".repeat(MOST_WRITTEN);
    let cell = json!({"id": "01a1", "machine": "skiff", "state": "idle", "title": title});
    let cells = json!({"machine": "skiff", "cells": [cell], "more": false});
    let _asks = saying(
        &long,
        &json!({"record": null, "document": {"Cells": cells}}),
    );
    let hands = Ok((long.as_path(), &places));
    ask(
        &answering,
        hands,
        ("skiff", Some("cells"), "5e551011"),
        &replies,
    );
    assert_eq!(
        next(&mut answers).await,
        Err("the view of cells is past what a link answers in one line".to_owned()),
    );

    // A machine beside this one is refused before the node is asked.
    let beside = dir.path().join("beside.sock");
    let mut unasked = saying(&beside, &own);
    ask_beside(
        &answering,
        (beside.as_path(), &places),
        ("skiff", "cells"),
        &replies,
    );
    assert_eq!(
        next(&mut answers).await,
        Err(
            "skiff says how cells stand to its own workers and the machines it made, never to \
             a machine beside it, as dove is"
                .to_owned()
        ),
    );
    assert!(unasked.try_recv().is_err(), "and its node is asked nothing");
}

// Our council 000107: a view of a quest kept home was cut to its id
// by the node alone, and a link's end is a process of its own, so
// one of this build beside a node of the build before let the title
// and who works on the quest cross to any end. A view that says its
// quest is kept home crosses as the id, whatever its node said.
#[tokio::test]
async fn a_view_that_says_its_quest_is_kept_home_crosses_as_its_id_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = kept(dir.path());
    let older = dir.path().join("older.sock");
    let (_opened, open) = watch::channel(true);
    let _asks = node(&older, open, |asked| {
        let Request::Hypha(crate::wire::HyphaAsked { quest, .. }) = asked else {
            panic!("a link asks its node for a quest alone: {asked:?}");
        };
        let record = json!({
            "id": quest, "key": format!("hypha:{quest}"), "kind": "hypha",
            "title": "A Title Kept Home", "status": "active", "priority": "driving",
            "parent": ABOVE, "heard": 1, "documents": [{"name": "README.md", "size": 40}],
        });
        let holder = json!({"address": "7WRKR1", "machine": "tern", "state": "busy"});
        let view = json!({
            "home": true, "summary": "What it is about.", "holders": [holder], "more": true,
        });
        let answer = json!({"Hypha": {"record": record, "document": {"Open": view}}});
        Ok(serde_json::from_value(answer).expect("an answer the wire says"))
    });
    let answering = Answering::new();
    let (replies, mut answers) = mpsc::unbounded_channel();
    ask(
        &answering,
        Ok((older.as_path(), &places)),
        (STRANGER, Some("open"), "5e551011"),
        &replies,
    );
    let crossed = written(&answering, &mut answers).await;
    let record = json!({
        "id": STRANGER, "key": format!("hypha:{STRANGER}"), "kind": "hypha", "documents": [],
    });
    let view = json!({
        "summary": null, "documents": [], "holders": [], "home": true, "more": false,
    });
    assert_eq!(
        json!(crossed),
        json!({"Ok": {"Hypha": {"record": record, "document": {"Open": view}}}}),
        "no title, status, parent, summary or holder crosses"
    );
}
