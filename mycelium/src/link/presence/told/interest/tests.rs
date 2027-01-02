//! The tests of `../interest.rs`, its `tests` module, kept beside it so
//! the file that says what a worker reads stays short. Most say a
//! session's body and what a reading cuts of it; the rest ask which
//! sessions a worker works with.

use serde_json::json;

use super::*;
use crate::link::tests::makers::mission;
use crate::store::Presence;

/// A presence of `machine`'s, or this machine's where it is `None`.
fn presence(session: &str, machine: Option<&str>, body: Value) -> Presence {
    Presence {
        session: session.to_owned(),
        body: Arc::new(body),
        elsewhere: machine.map(str::to_owned),
        lives: true,
        unreachable_since: None,
    }
}

/// A reading of tern's lane, in the quest under kestrel's hub's, and a
/// session of osprey's in another.
fn reading() -> Reading {
    Reading::new(vec![
        presence(
            "lane",
            Some("tern"),
            json!({"quest": "QEST-B", "groups": ["#quest/a/b", "#repo/basin", "#estuary"],
                   "orchestratedBy": "ORCH01", "stewardedBy": "steward"}),
        ),
        presence(
            "other",
            Some("osprey"),
            json!({"quest": "QEST-C", "groups": ["#quest/c"]}),
        ),
    ])
}

#[test]
fn a_worker_reads_whole_the_cells_of_its_quests_and_those_above_and_below() {
    let interest = Interest::of(&reading(), "tern");

    let hub = json!({"quest": "QEST-A", "groups": ["#quest/a"]});
    let beside = json!({"quest": "QEST-B", "groups": []});
    let below = json!({"groups": ["#QUEST/a/b/d"]});
    let named_alike = json!({"groups": ["#quest/a/bc"]});
    let steward = json!({"session": "steward", "groups": ["#quest/s"]});
    let elsewhere = json!({"quest": "QEST-C", "groups": ["#quest/c", "#repo/basin", "#estuary"]});

    assert!(interest.wants(&hub), "the hub's quest is above the lane's");
    assert!(interest.wants(&beside), "the same quest");
    assert!(interest.wants(&below), "a quest under the lane's");
    assert!(interest.wants(&steward), "its steward, named by its id");
    assert!(
        !interest.wants(&named_alike),
        "a group named alike is another quest"
    );
    assert!(
        !interest.wants(&elsewhere),
        "another worker's quest, and groups no quest's, aren't the worker's"
    );

    // A machine beside this one reads whole what one of its own leads as
    // well; a worker by its way in is told as ever.
    let stewarded = json!({"stewardedBy": "LaNe", "groups": []});
    let beside = Interest::beside(&reading(), "tern");
    assert!(beside.wants(&stewarded), "one it stewards, however spelled");
    assert!(
        beside.works_with(&elsewhere, Some("Lane")),
        "one it started, by the node's book"
    );
    assert!(
        !beside.works_with(&elsewhere, Some("other")) && !beside.works_with(&elsewhere, None),
        "one osprey's session started, or nobody, is as it was"
    );
    assert!(
        !interest.works_with(&elsewhere, Some("lane")),
        "a worker by its way in reads no more for what it started"
    );
    assert!(beside.wants(&hub) && !beside.wants(&elsewhere));
    assert!(!interest.wants(&stewarded) && !interest.leads("lane"));
}

// Only a session started on a harness from before it stopped
// writing `orchestratedBy` says the word, and it draws nothing
// whole by it: the cell it names goes as a stub, which holds all
// that routing reads of it.
#[test]
fn a_cell_named_as_what_orchestrates_a_session_is_read_whole_for_that_no_more() {
    let interest = Interest::of(&reading(), "tern");
    let orchestrator = json!({"addresses": ["orch01"], "groups": ["#quest/o"]});
    assert!(
        !interest.wants(&orchestrator),
        "tern's lane says ORCH01 orchestrates it, and tern read that cell whole for it"
    );

    let led = json!({"orchestratedBy": "lane", "groups": []});
    let beside = Interest::beside(&reading(), "tern");
    assert!(
        !beside.wants(&led),
        "a session says tern's lane orchestrates it, and tern read it whole for that"
    );
    let stewarded = json!({"stewardedBy": "lane", "groups": []});
    assert!(
        beside.wants(&stewarded),
        "one that names tern's lane as its steward is read whole as before"
    );
}

// Our round on #850 (F33): a link matched a listed group as the
// mesh reads it, yet read a session's quest groups by their
// letters to cut its stub, so a quest spelled with dots was one
// group to the first and none to the second, and its session
// went to the worker cut.
#[test]
fn a_quest_group_is_read_as_the_mesh_reads_it_however_it_is_spelled() {
    let dotted = Reading::new(vec![presence(
        "lane",
        Some("tern"),
        json!({"groups": ["#Quest.a.b"]}),
    )]);
    let interest = Interest::of(&dotted, "tern");
    let hub = json!({"groups": ["#quest/a"]});
    let below = json!({"groups": ["#QUEST.a.b.d"]});
    let named_alike = json!({"groups": ["#quest.a.bc"]});
    assert!(interest.wants(&hub), "the quest above the lane's");
    assert!(interest.wants(&below), "a quest under the lane's");
    assert!(!interest.wants(&named_alike), "another quest");

    let slashed = Interest::of(&reading(), "tern");
    assert!(slashed.wants(&below), "a dotted quest under a slashed");
}

/// A body holding a field of each kind: one a stub keeps, one only
/// the launcher reads, and one a session's whole body keeps besides.
fn body() -> Value {
    json!({
        "session": "s", "addresses": ["P9R1KI"], "stops": ["B0B0B0B0"],
        "worksOn": "much", "fence": "strict", "wake": {}, "driven": true,
        "trees": ["big"], "usage": {"turns": 9}, "hosted": {"host": "h"},
        "cwd": "/x", "orchestrates": "QEST-1", "joined": ["#harness"],
        "doing": "reading", "events": [],
    })
}

#[test]
fn a_wanted_session_goes_whole_but_for_the_launchers_fields() {
    assert_eq!(
        cut(&body(), Reads::Whole),
        json!({
            "session": "s", "addresses": ["P9R1KI"], "stops": ["B0B0B0B0"],
            "worksOn": "much", "wake": {}, "driven": true,
            "cwd": "/x", "orchestrates": "QEST-1", "joined": ["#harness"],
            "doing": "reading", "events": [],
        })
    );

    // A machine beside this one is told two things more of it: whether it
    // is paused and when its last turn ended.
    let mut said = body();
    said["paused"] = json!(true);
    said["usage"] = json!({"context": 3, "turns": {"today": 9, "last": {"at": "then"}}});
    let mut beside = cut(&body(), Reads::Whole);
    beside["paused"] = json!(true);
    beside["usage"] = json!({"turns": {"last": {"at": "then"}}});
    assert_eq!(cut(&said, Reads::Beside), beside);
    assert_eq!(
        cut(&body(), Reads::Beside),
        cut(&body(), Reads::Whole),
        "usage that says no last turn says nothing to a room beside"
    );
    assert_eq!(Reads::Whole.beside(), Reads::Beside);
    // What a machine's node acts on goes with a stub as well.
    let mut waiting = said.clone();
    waiting["waits"] = json!(["a build"]);
    let mut stub = cut(&body(), Reads::Stub);
    stub["paused"] = json!(true);
    stub["waits"] = json!(["a build"]);
    stub["usage"] = json!({"turns": {"last": {"at": "then"}}});
    assert_eq!(cut(&waiting, Reads::StubBeside), stub);
    assert_eq!(Reads::Stub.beside(), Reads::StubBeside);
    assert_eq!(Reads::Home.beside(), Reads::Home, "and names nothing");
}

#[test]
fn a_stub_keeps_what_routing_carries_and_wakes_read() {
    assert_eq!(
        cut(&body(), Reads::Stub),
        json!({
            "session": "s", "addresses": ["P9R1KI"], "stops": ["B0B0B0B0"],
            "worksOn": "much", "wake": {}, "driven": true,
            "cwd": "/x", "orchestrates": "QEST-1", "joined": ["#harness"],
        })
    );
}

// What a session has standing to its person goes in its `wants`,
// and the emptying judge (`stands`, in the core repository's
// `modules/mycelium/empties/judges.sh`) reads that of a far session
// to know a machine holds an ask of the person's before it is
// emptied. On a worker such a session is told as a stub, so a stub
// cut of the field would blind the judge there and say nothing.
#[test]
fn a_stub_keeps_what_its_session_wants_of_its_person_as_the_session_said_it() {
    let wants = json!({
        "id": "question@2026-01-02T03:04:05Z", "kind": "question",
        "since": "2026-01-02T03:04:05Z", "said": "the near shore or the far?",
        "asked": "Two ways lie open.\n\nThe near shore or the far?",
        "ask": {"choices": [], "allowOther": true, "raised": 2},
    });
    let mut said = body();
    said["wants"] = wants.clone();
    for reads in [Reads::Stub, Reads::StubBeside] {
        assert_eq!(
            cut(&said, reads)["wants"],
            wants,
            "{reads:?} keeps it whole, each field as the session said it"
        );
    }
}

// A session the person opened and types in says `ownWindow`, and
// whoever puts a question to it is told by that word to send it to
// the person. On a worker such a session is told as a stub, and a
// stub cut of the word said nothing there: a session on a worker
// put a question to such a window on another machine, was told
// nothing, and waited two hours on a turn the window never takes.
#[test]
fn a_stub_says_its_session_is_the_persons_own_window() {
    let own = json!({"session": "s", "ownWindow": true});
    for reads in [Reads::Stub, Reads::StubBeside] {
        assert_eq!(cut(&own, reads), own, "{reads:?} keeps the word");
    }
}

// A stub goes to machines its session never chose, and what a
// presence holds under `ownWindow` is its harness's to write: a
// stub says the one word a harness writes there and nothing else
// under that name. A stub of a session on a quest kept home says
// none, until whoever owns that risk names it; a body told whole
// says it as its session did.
#[test]
fn a_stub_says_of_its_own_window_the_one_word_and_one_kept_home_none() {
    let said = |own: Value| json!({"session": "s", "ownWindow": own});
    let unsaid = json!({"session": "s"});
    let others = [json!(false), json!("true"), json!(1), json!({"own": true})];
    for other in others {
        for reads in [Reads::Stub, Reads::StubBeside, Reads::Home] {
            assert_eq!(
                cut(&said(other.clone()), reads),
                unsaid,
                "{reads:?} says nothing of a window said as {other}"
            );
        }
        for reads in [Reads::Whole, Reads::Beside] {
            assert_eq!(
                cut(&said(other.clone()), reads),
                said(other.clone()),
                "{reads:?} keeps a window said as {other}"
            );
        }
    }
    assert_eq!(
        cut(&said(json!(true)), Reads::Home),
        unsaid,
        "a stub of a quest kept home says no window"
    );
}

// Why a session exists and what ends it is counted from presences on
// every machine, and most sessions a worker machine hears of are told
// it as stubs, so a stub that says no mission has a count there
// read most cells as stating none. A stub goes to machines its
// session never chose, so it says the mission only where it is of
// the one shape a node keeps, as it was said, and nothing of one of
// any other.
#[test]
fn a_stub_says_its_sessions_mission_as_it_was_said_where_it_is_one_and_none_where_not() {
    for reads in [Reads::Stub, Reads::StubBeside] {
        let mut said = body();
        said["mission"] = mission();
        assert_eq!(
            cut(&said, reads)["mission"],
            mission(),
            "{reads:?} says a mission whole"
        );

        let mut wider = mission();
        wider["aside"] = json!("a sixth key");
        let mut unended = mission();
        unended.as_object_mut().expect("an object").remove("end");
        for other in [wider, unended, json!("to keep the lights lit"), json!(null)] {
            said["mission"] = other.clone();
            assert_eq!(
                cut(&said, reads).get("mission"),
                None,
                "{reads:?} says nothing of {other}"
            );
        }
    }

    // A whole body says what its session wrote, judged by whoever
    // lists it; a hypha kept home says none of its session's words.
    let mut said = body();
    said["mission"] = json!("to keep the lights lit");
    for reads in [Reads::Whole, Reads::Beside] {
        assert_eq!(cut(&said, reads)["mission"], said["mission"], "{reads:?}");
    }
    said["mission"] = mission();
    assert_eq!(
        cut(&said, Reads::Home).get("mission"),
        None,
        "a stub of a hypha kept home says its session's mission"
    );
}

// A stub is told again only as what it says moves, so a mission that
// stands sends nothing and one stated anew sends the stub once.
#[test]
fn a_sessions_mission_moves_its_stub_only_where_the_mission_moved() {
    let mut cuts = Cuts::default();
    let mut said = body();
    said["mission"] = mission();
    let first = cuts.of("s", &Arc::new(said.clone()), Reads::Stub);

    said["doing"] = json!("writing");
    let same = cuts.of("s", &Arc::new(said.clone()), Reads::Stub);
    assert!(Arc::ptr_eq(&first, &same), "a mission that stands");

    said["mission"]["changes"] = json!(3);
    let moved = cuts.of("s", &Arc::new(said), Reads::Stub);
    assert_eq!(moved["mission"]["changes"], 3, "one stated anew");
}

#[test]
fn a_sessions_footer_goes_to_no_worker() {
    // The status line a session says in parts for a viewer to draw
    // moves as its step does, and no worker draws another machine's.
    let saying = |meter: &str| {
        let mut said = body();
        said["footer"] = json!({"drawn": true, "left": [],
                                "right": [{"text": meter, "rank": 10}]});
        said
    };
    let each = [Reads::Whole, Reads::Beside, Reads::Stub, Reads::StubBeside];
    for reads in each.into_iter().chain([Reads::Home]) {
        assert_eq!(
            cut(&saying("12%"), reads),
            cut(&body(), reads),
            "a footer went to a worker that reads its session as {reads:?}"
        );
    }

    let mut cuts = Cuts::default();
    let (said, ticked) = (Arc::new(saying("12%")), Arc::new(saying("13%")));
    let before = cuts.of("s", &said, Reads::Whole);
    let after = cuts.of("s", &ticked, Reads::Whole);
    assert!(
        Arc::ptr_eq(&before, &after),
        "a footer that ticked alone made a new cut: {after}"
    );
}

/// What a session's harness says of the code it runs, with why
/// it waits, in the follower's own words.
fn code() -> Value {
    json!({
        "runs": "0a1b2c3", "follow": "waiting", "since": "2026-12-07T00:00:00Z",
        "loaded": "2026-12-06T23:00:00Z", "why": "a turn is mid-run",
    })
}

// What tells which build of its harness a session runs (`code`)
// went only with a whole body, so a watch on a room could count
// the builds of none but the sessions its own worked with (XL4N3E
// 0223d4c8, UCG59E 64f0699d, 8 December 2026). A stub says the
// build, whether the session follows its install, and the two
// times: a word, a word of three and two times. Why a session
// waits is the follower's own words and goes with no stub, and a
// key no build of this node knows goes with none. A stub of a
// session on a quest kept home still keeps only what it is named
// to.
#[test]
fn a_stub_says_the_code_its_session_runs_and_not_why() {
    let mut said = body();
    said["code"] = code();
    said["code"]["later"] = json!("a key no build of this node knows");
    let mut told = code();
    told.as_object_mut().expect("an object").remove("why");
    let mut stub = cut(&body(), Reads::Stub);
    stub["code"] = told.clone();
    assert_eq!(cut(&said, Reads::Stub), stub);
    let mut beside = cut(&body(), Reads::StubBeside);
    beside["code"] = told;
    assert_eq!(cut(&said, Reads::StubBeside), beside);
    assert_eq!(
        cut(&said, Reads::Home),
        cut(&body(), Reads::Home),
        "a quest kept home says only what it is named to"
    );
    // Council 000118 (F20 and F24): and a whole body says it as
    // written, its `why` and a later key with it.
    for whole in [Reads::Whole, Reads::Beside] {
        assert_eq!(
            cut(&said, whole)["code"],
            said["code"],
            "a whole body said other than its code as written"
        );
    }
}

// Council 000116 (F6, F10 and F16), the same day: a stub goes to
// machines the session's own never chose, and what a presence
// holds under `code` is its harness's to write, so each key is
// held to its shape and one out of it goes with no stub: a build
// of one line and no longer than the harness cuts it to, a word
// of the three a follower says, and a time. Council 000118 and
// HBZALA effabf4e, the same day: a time goes as the instant it
// names, said one way, so nothing a parser lets ride with one
// goes and a time spelled anew moves no stub; a build is of
// letters a reader sees, as a commit and a folder's name are,
// since a watch on another machine shows it; and a `code` that
// says no build of that shape says none, since a build is what
// the watch counts.
#[test]
fn a_stub_says_of_its_sessions_code_only_what_is_of_its_shape() {
    let told = |code: Value| {
        let mut said = body();
        said["code"] = code;
        cut(&said, Reads::Stub).get("code").cloned()
    };
    let runs = json!({"runs": "0a1b2c3"});
    for (name, out) in [
        ("follow", json!("its own word")),
        ("follow", json!(3)),
        ("since", json!("yesterday")),
        ("since", json!("2026-12-07T00:00:00Z and its own words")),
        ("loaded", json!("yesterday")),
        ("loaded", json!({"at": "2026-12-07T00:00:00Z"})),
    ] {
        let mut said = runs.clone();
        said[name] = out;
        assert_eq!(
            told(said),
            Some(runs.clone()),
            "{name} out of its shape went"
        );
    }
    let cut_long = format!("{}...", "x".repeat(200));
    assert_eq!(
        told(json!({"runs": cut_long})),
        Some(json!({"runs": cut_long})),
        "a build as long as the harness cuts one to goes"
    );
    for (name, spelled) in [
        ("since", "2026-12-07T05:00:00+05:00"),
        ("since", "2026-12-07 00:00:00z"),
        ("loaded", "2026-12-07T00:00:00.000Z"),
        (
            "loaded",
            "2026-12-07T00:00:00Z[Its_own/words][x=and-more-of-them]",
        ),
    ] {
        let mut said = runs.clone();
        said[name] = json!(spelled);
        let mut one_way = runs.clone();
        one_way[name] = json!("2026-12-07T00:00:00Z");
        let told = told(said);
        assert!(
            told == Some(one_way) || told == Some(runs.clone()),
            "{name} spelled {spelled} went as {told:?}"
        );
    }
    let mut offset = runs.clone();
    offset["since"] = json!("2026-12-07T05:00:00+05:00");
    assert_eq!(
        told(offset),
        Some(json!({"runs": "0a1b2c3", "since": "2026-12-07T00:00:00Z"})),
        "a time went other than as the instant it names"
    );
    for out in [
        json!({"runs": "x".repeat(204)}),
        json!({"runs": "two\nlines"}),
        json!({"runs": "two\u{2028}lines"}),
        json!({"runs": "turned\u{202e}about"}),
        json!({"runs": "hid\u{200b}den"}),
        json!({"runs": "caf\u{e9}"}),
        json!({"runs": "a\ttab"}),
        json!({"runs": ""}),
        json!({"runs": 7, "follow": "waiting"}),
        json!({"follow": "waiting", "since": "2026-12-07T00:00:00Z"}),
        json!({"why": "its own words"}),
        json!("0a1b2c3"),
        json!({}),
    ] {
        assert_eq!(told(out.clone()), None, "{out} said a code");
    }
    for follow in ["following", "waiting", "cannot"] {
        let said = json!({"runs": "0a1b2c3", "follow": follow});
        assert_eq!(
            told(said.clone()),
            Some(said),
            "{follow} is a follower's word"
        );
    }
}

// The same council (F7 and F15): a stub goes again whenever its
// cut moves, to every link told it, so what moves under `code`
// and is cut away moves nothing, and a build said again as it
// was gives the cut before.
#[test]
fn a_sessions_code_moves_its_stub_only_where_what_a_stub_says_of_it_moved() {
    let mut cuts = Cuts::default();
    let saying = |code: Value| Arc::new(json!({"session": "s", "code": code}));
    let first = cuts.of("s", &saying(code()), Reads::Stub);
    let again = cuts.of("s", &saying(code()), Reads::Stub);
    assert!(
        Arc::ptr_eq(&first, &again),
        "a code said again made a new cut"
    );
    let mut why = code();
    why["why"] = json!("another turn is mid-run");
    let reworded = cuts.of("s", &saying(why), Reads::Stub);
    assert!(
        Arc::ptr_eq(&first, &reworded),
        "why it waits moving alone made a new cut"
    );
    // Council 000118 (F18 and F27): nor does a key no build of
    // this node knows, nor a time spelled another way.
    let mut later = code();
    later["later"] = json!("a key no build of this node knows");
    later["since"] = json!("2026-12-07T00:00:00.000+00:00");
    let respelled = cuts.of("s", &saying(later), Reads::Stub);
    assert!(
        Arc::ptr_eq(&first, &respelled),
        "a later key and a time spelled anew made a new cut"
    );
    let mut follows = code();
    follows["follow"] = json!("following");
    let moved = cuts.of("s", &saying(follows), Reads::Stub);
    assert!(
        !Arc::ptr_eq(&first, &moved),
        "a session come to follow its install made no new cut"
    );
}

// A link's last word of a park its node says ended says when it
// ended, as `ended`, in place of its `state`, so a stub keeps it
// or a far end reads the word as a session running. Each stub says
// it as the instant it names, as a code's times go, and one that
// names no time goes with none.
#[test]
fn a_stub_says_when_its_session_ended_as_the_instant_it_names() {
    let ended = |at: &str| json!({"session": "s", "ended": at});
    for reads in [Reads::Stub, Reads::StubBeside, Reads::Home] {
        let each = [
            ("2026-12-13T10:17:45.396Z", Some("2026-12-13T10:17:45.396Z")),
            ("2026-12-13T05:17:45-05:00", Some("2026-12-13T10:17:45Z")),
            ("once the oars are stowed", None),
        ];
        for (said, told) in each {
            let told = told.map_or_else(|| json!({"session": "s"}), ended);
            assert_eq!(
                cut(&ended(said), reads),
                told,
                "{reads:?} holds an end said as {said:?} as {told}"
            );
        }
    }
}

#[test]
fn a_stub_of_a_quest_kept_home_keeps_these_nineteen_and_none_of_its_own_words() {
    // Every field a stub keeps, and some no stub does: what a quest
    // kept home leaves of them is the row below, whole. A field
    // taken out of the list, or one of the session's own words put
    // in it, fails here.
    let said = json!({
        "session": "s", "machine": "kestrel", "addresses": ["P9R1KI"],
        "groups": ["#quest/a"], "stops": ["B0B0B0B0"], "driven": true,
        "wake": {"at": "then"}, "state": "busy", "busy": true,
        "since": "2026-01-02T03:04:05Z", "at": "2026-01-02T03:04:06Z",
        "quest": "QEST-1", "owns": ["QEST-1"], "orchestratedBy": "ORCH01",
        "stewardedBy": "steward", "orchestrates": "QEST-2",
        "joined": ["#harness"], "signsSince": "2026-01-02T03:04:04Z",
        "ended": "2026-01-02T03:04:07Z",
        "title": "the matter", "worksOn": "the matter", "subjects": ["the matter"],
        "wants": [{"what": "the matter"}], "cwd": "/the/matter", "code": code(),
        "doing": "the matter", "fence": "strict", "usage": {"turns": 9},
    });

    assert_eq!(
        cut(&said, Reads::Home),
        json!({
            "session": "s", "machine": "kestrel", "addresses": ["P9R1KI"],
            "groups": ["#quest/a"], "stops": ["B0B0B0B0"], "driven": true,
            "wake": {"at": "then"}, "state": "busy", "busy": true,
            "since": "2026-01-02T03:04:05Z", "at": "2026-01-02T03:04:06Z",
            "quest": "QEST-1", "owns": ["QEST-1"], "orchestratedBy": "ORCH01",
            "stewardedBy": "steward", "orchestrates": "QEST-2",
            "joined": ["#harness"], "signsSince": "2026-01-02T03:04:04Z",
            "ended": "2026-01-02T03:04:07Z",
        })
    );
    assert_eq!(HOME.len(), 19, "a field joined or left the list");
}

#[test]
fn a_body_moved_only_in_what_is_cut_away_gives_the_cut_before() {
    let mut cuts = Cuts::default();
    let first = Arc::new(json!({"session": "s", "usage": {"turns": 1}}));
    let ticked = Arc::new(json!({"session": "s", "usage": {"turns": 2}}));
    let moved = Arc::new(json!({"session": "s", "state": "busy", "doing": "x"}));

    let a = cuts.of("s", &first, Reads::Whole);
    let again = cuts.of("s", &first, Reads::Whole);
    let b = cuts.of("s", &ticked, Reads::Whole);
    let c = cuts.of("s", &moved, Reads::Whole);
    let d = cuts.of("s", &moved, Reads::Stub);

    assert!(Arc::ptr_eq(&a, &again), "the same body, the same cut");
    assert!(
        Arc::ptr_eq(&a, &b),
        "the launcher's usage moving moves nothing"
    );
    assert!(
        !Arc::ptr_eq(&b, &c),
        "what a worker reads moving makes a new one"
    );
    assert_eq!(*c, json!({"session": "s", "state": "busy", "doing": "x"}));
    assert_eq!(
        *d,
        json!({"session": "s", "state": "busy"}),
        "turned back to a stub, it loses what only the whole keeps"
    );

    // A fence is told no worker, so one that moves alone moves
    // nothing a worker reads, whole or as a stub.
    let loose = Arc::new(json!({"session": "f", "fence": "none", "doing": "x"}));
    let strict = Arc::new(json!({"session": "f", "fence": "strict", "doing": "x"}));
    let each = [Reads::Whole, Reads::Beside, Reads::Stub, Reads::StubBeside];
    for reads in each.into_iter().chain([Reads::Home]) {
        let before = cuts.of("f", &loose, reads);
        let after = cuts.of("f", &strict, reads);
        assert!(
            Arc::ptr_eq(&before, &after),
            "a fence moving alone made a new cut ({reads:?})"
        );
    }
}

// Every link of a machine is handed the one body its store keeps of a
// session, and the links that read it alike are told the same of it.
// A machine of forty links once kept a cut of every session forty
// times over, so what is cut of a body is kept once for them all.
#[test]
fn links_that_read_a_body_alike_keep_one_cut_of_it() {
    let (mut tern, mut wren, mut heron) = (Cuts::default(), Cuts::default(), Cuts::default());
    let body = Arc::new(json!({"session": "s", "state": "busy", "doing": "x"}));
    let ours = tern.of("s", &body, Reads::Whole);
    let theirs = wren.of("s", &body, Reads::Whole);
    assert!(
        Arc::ptr_eq(&ours, &theirs),
        "two links that read a body whole kept a cut of it each"
    );
    assert_eq!(
        *heron.of("s", &body, Reads::Stub),
        json!({"session": "s", "state": "busy"}),
        "a link that reads it as a stub was given what a whole reading cut"
    );

    let ticked = json!({"session": "s", "state": "busy", "doing": "x", "usage": {"turns": 2}});
    let ticked = Arc::new(ticked);
    let ours_after = tern.of("s", &ticked, Reads::Whole);
    let theirs_after = wren.of("s", &ticked, Reads::Whole);
    assert!(
        Arc::ptr_eq(&ours, &ours_after) && Arc::ptr_eq(&ours, &theirs_after),
        "a body moved only in what is cut away gave a link another cut than the one before"
    );

    // The status line goes only to a link whose viewers show the
    // session, so that link's cut is its own.
    let said = Arc::new(json!({"session": "v", "doing": "x", "footer": {"drawn": true}}));
    let mut gull = Cuts::default();
    gull.watches(BTreeSet::from(["v".to_owned()]));
    let plain = tern.of("v", &said, Reads::Whole);
    let drawn = gull.of("v", &said, Reads::Whole);
    assert_eq!(
        (plain.get(FOOTER), drawn.get(FOOTER)),
        (None, said.get(FOOTER)),
        "a footer goes to the link whose viewers show its session, and to no other"
    );

    // Nothing but the links that hold a cut keeps it.
    let kept = Arc::downgrade(&ours);
    drop((tern, wren, heron, gull));
    drop((ours, theirs, ours_after, theirs_after));
    assert!(
        kept.upgrade().is_none(),
        "a cut no link holds is still kept"
    );
}
