//! Cases of approval.rs: what a landing's approval is served as, which
//! saying of one is held, when its record carries the ask, and what the
//! node is asked for his Withdraw or why it isn't.

use std::collections::HashMap;

use super::*;
use crate::acts;
use crate::carried::Carried;
use crate::feedback::Landings;
use crate::feedback::tests::{hearing, held, running};
use crate::landed::tests::landed;
use crate::landed::{APPROVAL_FACTS, Reading, drawn};
use crate::row::Words;
use crate::said::{LAUNCHERS, Said};
use crate::session::Session;

/// An hour after the landing was said, in milliseconds since 1970.
const SOON: i64 = 1_797_225_120_000 + 3_600_000;

/// When the landing was said, as its session wrote it.
const AT: &str = "2026-12-14T05:12:00.000Z";

/// A landing as its session says it, its approval bearing `more`.
fn said(more: &Value) -> Value {
    let mut approval = json!({"change": "https://example.org/core/pull/7", "author": "kelp",
        "review": 4411, "on": "approve it once the checks pass"});
    for (field, value) in more.as_object().into_iter().flatten() {
        approval[field.as_str()] = value.clone();
    }
    json!({"ref": "core.nix#7", "at": AT, "what": "Approved core.nix#7", "person": "",
        "approval": approval})
}

/// The same as Landed serves it, by the session SKIFF, with its ask.
fn served(more: &Value) -> Value {
    let one = said(more);
    let approval = of(&one).expect("an approval");
    json!({"ref": one["ref"], "at": one["at"], "what": one["what"], "approval": approval,
        "session": {"address": "SKIFF", "title": "The Kelp Quest"}})
}

#[test]
fn an_approval_is_served_with_its_words_cut_then_blanked_and_none_without_a_change() {
    assert_eq!(
        of(&said(&json!({}))),
        Some(
            json!({"change": "https://example.org/core/pull/7", "author": "kelp",
            "review": "4411", "on": "approve it once the checks pass"})
        ),
        "the change, its author, the review's id as text and the words it went on"
    );
    let long = format!("ke\tlp{}", "x".repeat(100));
    assert_eq!(
        of(&said(&json!({"author": long, "review": null, "on": [7]})))
            .expect("an approval")
            .as_object()
            .map(|approval| (approval["author"].clone(), approval.len())),
        Some((json!(format!("ke lp{}", "x".repeat(75))), 2)),
        "a word is cut at its most and then blanked, and one of another shape is left out"
    );
    for none in [
        json!({"change": ""}),
        json!({"change": null}),
        json!({"change": "\t"}),
    ] {
        assert_eq!(of(&said(&none)), None, "{none} names no change");
    }
    let unsaid = json!({"ref": "core.nix#7", "at": AT, "approval": "yes"});
    assert_eq!(of(&unsaid), None, "an approval that is no record is none");
}

#[test]
fn a_withdrawal_says_when_and_whether_it_was_taken_back_and_the_hosts_words_where_not() {
    let withdrawn = |how: &str| {
        let said = said(&json!({"withdrawn": {"at": "2026-12-14T05:20:00.000Z", "how": how}}));
        of(&said).expect("an approval")["withdrawn"].clone()
    };
    assert_eq!(
        withdrawn("dismissed"),
        json!({"at": 1_797_225_600_000_i64, "taken": true}),
        "one dismissed was taken back, and says when"
    );
    assert_eq!(
        withdrawn("the host lets only\tits owner dismiss a review"),
        json!({"at": 1_797_225_600_000_i64, "taken": false,
            "why": "the host lets only its owner dismiss a review"}),
        "any other word is the host's refusal, blanked, and nothing was taken back"
    );
    assert_eq!(
        of(&said(&json!({"withdrawn": {"how": "dismissed"}}))).expect("an approval")["withdrawn"],
        json!({"at": null, "taken": true}),
        "one saying no time says none"
    );
    assert_eq!(
        of(&said(&json!({"withdrawn": true})))
            .expect("an approval")
            .get("withdrawn"),
        None,
        "and a withdrawal that is no record is none"
    );
}

#[test]
fn a_saying_stands_further_once_answered_and_furthest_once_taken_back() {
    let stood = |more: Value| stands(&said(&more));
    let refused = |at: &str| stood(json!({"withdrawn": {"at": at, "how": "no"}}));
    let dismissed = stood(json!({"withdrawn": {"at": "2026-12-14T05:20:00.000Z",
        "how": "dismissed"}}));
    let mut plain = said(&json!({}));
    plain["approval"] = Value::Null;
    assert_eq!(
        (
            stands(&plain),
            stood(json!({})),
            refused("2026-12-14T05:20:00.000Z"),
            dismissed
        ),
        (
            (0, 0),
            (1, 0),
            (2, 1_797_225_600_000),
            (3, 1_797_225_600_000)
        ),
        "no approval, one unanswered, one the host refused and one taken back, each \
         answer with its own time"
    );
    assert!(
        refused("2026-12-14T05:19:00.000Z") < refused("2026-12-14T05:21:00.000Z")
            && refused("2026-12-14T05:21:00.000Z") < dismissed,
        "a later refusal stands past an earlier one, and none past a taking back, \
         however late it says it was"
    );
    assert_eq!(
        stood(json!({"withdrawn": {"how": "dismissed"}})),
        (3, 0),
        "one taken back that says no time still stands past any refusal"
    );
}

#[test]
fn a_landing_that_says_no_time_it_landed_serves_no_approval() {
    for at in [json!("soon"), json!(""), Value::Null] {
        let mut timeless = said(&json!({}));
        timeless["at"] = at.clone();
        assert_eq!(
            (of(&timeless), stands(&timeless)),
            (None, (0, 0)),
            "its time is what names it to its session, and {at} names nothing"
        );
    }
}

#[test]
fn a_landings_record_carries_the_ask_only_while_its_approval_can_be_taken_back() {
    let asks = |more: Value, lives: bool| {
        let approval = of(&said(&more)).expect("an approval");
        withdraw("s core.nix#7 at", &approval, lives)
    };
    let ask = json!({"ask": "withdraw-review", "landing": "s core.nix#7 at"});
    let refused = json!({"withdrawn": {"at": AT, "how": "the host said no"}});
    let dismissed = json!({"withdrawn": {"at": AT, "how": "dismissed"}});
    assert_eq!(
        (
            asks(json!({}), true),
            asks(refused, true),
            asks(dismissed, true),
            asks(json!({}), false)
        ),
        (Some(ask.clone()), Some(ask), None, None),
        "while its session lives and it isn't taken back, also once the host refused; \
         never once taken back, nor for a session that has ended"
    );
    let offers = |more: Value, lives: bool| {
        let approval = of(&said(&more)).expect("an approval");
        let offered = offered("s core.nix#7 at", approval, lives);
        (
            offered.get("withdraw").cloned(),
            offered.get("ended").cloned(),
        )
    };
    let dismissed = json!({"withdrawn": {"at": AT, "how": "dismissed"}});
    let itself = json!({"withdraw": {"ask": "stop"}, "ended": true});
    let ask = json!({"ask": "withdraw-review", "landing": "s core.nix#7 at"});
    assert_eq!(
        [
            offers(json!({}), true),
            offers(json!({}), false),
            offers(itself.clone(), false),
            offers(itself, true),
            offers(dismissed, true)
        ],
        [
            (Some(ask.clone()), None),
            (None, None),
            (None, None),
            (Some(ask), None),
            (None, None)
        ],
        "as served it bears the ask while one can be sent, and never a word that its \
         session ended, which one not held here may not have; an ask or such a word its \
         session wrote there itself is never served"
    );
}

#[test]
fn his_withdraw_is_an_answer_steered_to_the_session_that_approved() {
    let landings = held(&served(&json!({})));
    let routes = hearing(&[running("SKIFF", "QEST-1-KELP", "The Kelp Quest")]);
    let ask = json!({"ask": "withdraw-review", "landing": "landed:agents:s 7 at"});
    assert_eq!(
        steer_of(&ask, &landings, &routes, 1_797_225_600_000),
        Some(Ok(json!({"ask": "steer", "address": "SKIFF", "steer": {
            "act": "answer", "want": format!("approval:{AT}"), "value": "withdraw",
            "from": "joel", "at": "2026-12-14T05:20:00.000Z"}}))),
        "an answer of withdraw to the approval its landing's own time names, as Joel, \
         with when he gave it; no address, change or review came from the ask"
    );
    let pause = json!({"ask": "pause", "address": "SKIFF"});
    assert_eq!(
        steer_of(&pause, &landings, &routes, 7),
        None,
        "any other ask isn't its"
    );
    let lister = json!({"standing": "running", "presence": {"addresses": ["KELP", "SKIFF"],
        "owns": ["QEST-1-KELP"], "questInfo": {"id": "QEST-1-KELP", "title": "The Kelp Quest"}}});
    let lists = hearing(std::slice::from_ref(&lister));
    assert_eq!(
        (
            lists.by_address("SKIFF").map(|heard| heard.to),
            steer_of(&ask, &landings, &lists, 7).map(|steer| steer.is_err())
        ),
        (Some("KELP".to_owned()), Some(true)),
        "a session that only lists the address is found by it, approved nothing, and is \
         steered nothing"
    );
    let both = hearing(&[lister, running("SKIFF", "QEST-1-KELP", "The Kelp Quest")]);
    let steer = steer_of(&ask, &landings, &both, 7).and_then(Result::ok);
    assert_eq!(
        steer.map(|steer| steer["address"].clone()),
        Some(json!("SKIFF")),
        "beside one that lists the address, the session whose own it is wasn't steered"
    );
    let asked = |said: &Value| acts::steer_for(said, (&landings, &routes), 1_797_225_600_000);
    assert_eq!(
        (asked(&ask), asked(&pause), asked(&json!({"ask": "read"}))),
        (
            steer_of(&ask, &landings, &routes, 1_797_225_600_000),
            acts::steer_of(&pause, 7),
            None
        ),
        "a row's act is asked one way: his Withdraw, else a session's own act, else none"
    );
}

#[test]
fn a_withdraw_it_cant_send_says_why_and_what_takes_the_review_back() {
    let routes = hearing(&[running("SKIFF", "QEST-1-KELP", "The Kelp Quest")]);
    let ask = json!({"ask": "withdraw-review", "landing": "landed:agents:s 7 at"});
    let why = |landing: &Value, routes: &Routes| {
        steer_of(&ask, &held(landing), routes, 7).and_then(Result::err)
    };
    let mut plain = served(&json!({}));
    plain["approval"] = Value::Null;
    let taken = served(&json!({"withdrawn": {"at": AT, "how": "dismissed"}}));
    assert_eq!(
        [
            steer_of(
                &json!({"ask": "withdraw-review", "landing": "gone"}),
                &held(&plain),
                &routes,
                7
            )
            .and_then(Result::err),
            why(&plain, &routes),
            why(&taken, &routes),
            why(&served(&json!({})), &Routes::default()),
        ],
        [
            "no landing \"gone\" is held here now, so no review was taken back: where its \
             row still stands once Landed is read again, Withdraw there takes it back",
            "the landing \"landed:agents:s 7 at\" says no review approved, so there is \
             none to take back: no press mends it, and what sent the ask must send it only \
             as a landing's record carries it",
            "the review on https://example.org/core/pull/7 was taken back already, so \
             nothing was sent: its row as it reads now says when",
            "the session that approved https://example.org/core/pull/7 isn't reached now, \
             ended or on a machine out of reach, and only it could take its review back, so \
             nothing was sent: open the change and dismiss the review on its page"
        ]
        .map(|why| Some(why.to_owned())),
        "each says what was wrong and what he can do from where he stands"
    );
    let unsent = why(&taken, &routes).unwrap_or_default();
    assert_eq!(
        (
            acts::nodeless(Err(unsent.clone())),
            acts::nodeless(Ok(json!({})))["error"]["message"].as_str()
        ),
        (
            json!({"error": {"code": "unsteered", "message": unsent}}),
            Some("this machine runs no node to steer it through")
        ),
        "on a machine with no node, why it wasn't asked is still what he is told, and \
         an act that could be asked says there is no node"
    );
}

#[test]
fn the_ask_a_listed_record_carries_steers_the_session_that_said_its_landing() {
    for spelt in ["SKIFF", "skiff"] {
        let one = said(&json!({}));
        let mut session = presence(std::slice::from_ref(&one));
        session["presence"]["addresses"] = json!([spelt]);
        let sessions = [Session(&session)];
        let (records, _) = landed(std::iter::empty(), &sessions, &Reading::default(), SOON);
        let landings = Landings::default();
        landings.hold(records.iter().cloned());
        let routes = hearing(&[running("SKIFF", "QEST-1-KELP", "The Kelp Quest")]);
        let ask = listed(&records)[0]["approval"]["withdraw"].clone();
        let steer = steer_of(&ask, &landings, &routes, 1_797_225_600_000);
        let steer = steer.and_then(Result::ok).unwrap_or_default();
        assert_eq!(
            (&steer["address"], &steer["steer"]["want"]),
            (&json!("SKIFF"), &json!(format!("approval:{AT}"))),
            "the record's own ask, sent whole, finds the landing as Landed holds it and \
             steers its session by the landing's time, its presence spelling its address \
             {spelt}: {ask}"
        );
    }
}

#[test]
fn a_saying_that_bears_the_approval_is_listed_past_a_copy_that_dropped_it() {
    for reference in ["core.nix#7", "a change with no number"] {
        let mut one = said(&json!({}));
        one["ref"] = json!(reference);
        let mut bare = kept(&one);
        bare["approval"] = Value::Null;
        let session = presence(std::slice::from_ref(&one));
        let (sessions, node) = ([Session(&session)], [bare]);
        let (records, held) = landed(node.iter(), &sessions, &Reading::default(), SOON);
        let listing = listed(&records);
        assert_eq!(
            (
                listing.len(),
                held.len(),
                listing.first().map(|one| &one["approval"]["change"])
            ),
            (1, 1, Some(&json!("https://example.org/core/pull/7"))),
            "one landing, with its approval, though the node's copy of {reference} says none"
        );
    }
}

/// The session `s`, going by SKIFF, whose presence says `landings`.
fn presence(landings: &[Value]) -> Value {
    json!({"standing": "running", "presence": {"session": "s", "addresses": ["SKIFF"],
        "landings": landings}})
}

/// `one` as the node or the daemon's own file keeps it, by its session;
/// posted.rs's cases keep a landing so too.
pub(crate) fn kept(one: &Value) -> Value {
    let mut kept = one.clone();
    kept["session"] = json!("s");
    kept["address"] = json!("SKIFF");
    kept
}

/// The landings among `records`, as served.
fn listed(records: &[Value]) -> Vec<&Value> {
    let landings = records.iter().filter(|one| one["kind"] == "landed");
    landings.map(|one| &one["landed"]).collect()
}

#[test]
fn its_return_opens_the_change_it_approved_ahead_of_a_page_its_landing_names() {
    let one = said(&json!({}));
    let session = presence(std::slice::from_ref(&one));
    let (records, _) = landed(
        std::iter::empty(),
        &[Session(&session)],
        &Reading::default(),
        SOON,
    );
    assert_eq!(
        listed(&records)[0]["url"],
        json!("https://example.org/core/pull/7"),
        "the page of the change it approved, its landing naming no page of its own"
    );
    let mut paged = said(&json!({"change": "core.nix#7"}));
    let session = presence(std::slice::from_ref(&paged));
    let (records, _) = landed(
        std::iter::empty(),
        &[Session(&session)],
        &Reading::default(),
        SOON,
    );
    let unpaged = listed(&records)[0]["url"].clone();
    let urls = |paged: &Value| {
        let session = presence(std::slice::from_ref(paged));
        let sessions = [Session(&session)];
        let (records, _) = landed(std::iter::empty(), &sessions, &Reading::default(), SOON);
        listed(&records)[0]["url"].clone()
    };
    paged["url"] = json!("https://example.org/its/own/page");
    let own = urls(&paged);
    paged["approval"]["change"] = json!("https://example.org/core/pull/7");
    assert_eq!(
        (unpaged, own, urls(&paged)),
        (
            json!(""),
            json!("https://example.org/its/own/page"),
            json!("https://example.org/core/pull/7")
        ),
        "a change named by no page a browser opens gives none, or its landing's own page \
         where that names one; the page of the change it approved stands ahead of that"
    );
}

#[test]
fn a_review_approved_for_him_is_listed_with_its_ask_and_never_waits_in_to_try() {
    let mut one = said(&json!({}));
    one["person"] = json!("After the next switch, open Agents.");
    let session = presence(std::slice::from_ref(&one));
    let sessions = [Session(&session)];
    let (records, _) = landed(std::iter::empty(), &sessions, &Reading::default(), SOON);
    let mut approval = of(&one).expect("an approval");
    let key = format!("s core.nix#7 {AT}");
    approval["withdraw"] = json!({"ask": "withdraw-review", "landing": key});
    let tries = records.iter().filter(|one| one["kind"] == "try").count();
    let listing = listed(&records);
    assert_eq!(
        (
            listing.len(),
            &listing[0]["approval"],
            &listing[0]["tries"],
            tries
        ),
        (1, &approval, &json!(false), 0),
        "listed once with the ask that takes it back, asking him nothing though its line would"
    );
    let mut ended = [kept(&one)];
    ended[0]["ref"] = json!("a change with no number");
    ended[0]["person"] = json!("");
    let (records, _) = landed(ended.iter(), &[], &Reading::default(), SOON);
    assert_eq!(
        (
            listed(&records).len(),
            listed(&records)[0]["approval"].get("withdraw"),
            listed(&records)[0]["approval"].get("ended")
        ),
        (1, None, None),
        "one that names no change merged and says nothing to him is listed all the same, \
         and with its session not held here carries no ask, since nothing steers it, and \
         no word that it ended"
    );
    one["approval"] = Value::Null;
    let session = presence(std::slice::from_ref(&one));
    let sessions = [Session(&session)];
    let (records, _) = landed(std::iter::empty(), &sessions, &Reading::default(), SOON);
    assert_eq!(
        (
            listed(&records)[0].get("approval"),
            &listed(&records)[0]["tries"]
        ),
        (None, &json!(true)),
        "the same landing approving nothing serves no approval and waits in To Try"
    );
}

#[test]
fn the_saying_that_answers_his_withdraw_is_the_one_listed_whichever_holds_it() {
    let unanswered = said(&json!({}));
    let answered = said(&json!({"withdrawn": {"at": "2026-12-14T05:20:00.000Z",
        "how": "dismissed"}}));
    let refused = said(&json!({"withdrawn": {"at": "2026-12-14T05:30:00.000Z",
        "how": "the host said no"}}));
    for (node, says) in [
        (&unanswered, &answered),
        (&answered, &unanswered),
        (&answered, &refused),
        (&refused, &answered),
    ] {
        let session = presence(std::slice::from_ref(says));
        let (sessions, node) = ([Session(&session)], [kept(node)]);
        let (records, held) = landed(node.iter(), &sessions, &Reading::default(), SOON);
        let listing = listed(&records);
        assert_eq!(
            (
                listing.len(),
                held.len(),
                &listing[0]["approval"]["withdrawn"]["taken"],
                listing[0]["approval"].get("withdraw")
            ),
            (1, 1, &json!(true), None),
            "one landing, taken back and with no ask left, whether the node's copy or the \
             presence says so, and whatever the other says, a later refusal too"
        );
    }
}

#[test]
fn the_launchers_words_name_each_fact_an_approvals_drawer_draws() {
    let launchers = Said::names_under(LAUNCHERS, "agents").expect("the launcher's names read");
    let unnamed: Vec<&str> = APPROVAL_FACTS
        .into_iter()
        .filter(|id| launchers.word(id).is_empty())
        .collect();
    assert!(
        unnamed.is_empty(),
        "a fact the launcher's words don't name is drawn on no drawer: {unnamed:?} unnamed"
    );
}

#[test]
fn its_drawer_says_its_author_his_words_and_how_taking_it_back_went() {
    let vocabulary = r#"{"things": [
        {"id": "agents:approval-author", "name": "Author"},
        {"id": "agents:approval-withdrawn", "name": "Taken Back"},
        {"id": "agents:approval-not-withdrawn", "name": "Not Taken Back"},
        {"id": "agents:landed", "said": {"approvedOn": "It went on your words: {words}"}}]}"#;
    let words = Words {
        names: Said::names_under(vocabulary, "agents").expect("the names read"),
        landed: Said::of_thing(vocabulary, "agents:landed").expect("the words read"),
        ..Words::default()
    };
    let drawer = |more: Value, words: &Words| {
        let session = presence(&[said(&more)]);
        let sessions = [Session(&session)];
        let (mut records, _) = landed(std::iter::empty(), &sessions, &Reading::default(), SOON);
        drawn(
            &mut records,
            (words, &str::to_owned),
            &HashMap::<&str, &str>::new(),
            &Carried::default(),
        );
        let drawers = records.iter().filter(|one| one["kind"] == "landed-drawer");
        let drawer = drawers.map(|one| one["drawer"].clone()).next();
        drawer.expect("its drawer")
    };
    // Each drawer's first fact is when it landed, as any landing's.
    let after = |drawer: &Value| drawer["facts"].as_array().expect("its facts")[1..].to_vec();
    let author = json!({"label": "Author", "value": "kelp"});
    let plain = drawer(json!({}), &words);
    assert_eq!(
        (&plain["title"], &plain["body"], after(&plain)),
        (
            &json!("Approved core.nix#7"),
            &json!("It went on your words: approve it once the checks pass"),
            vec![author.clone()]
        ),
        "what was approved, the words of his it went on, and who wrote the change"
    );
    let stamp = "2026-12-14T05:20:00.000Z";
    let dismissed = drawer(
        json!({"withdrawn": {"at": stamp, "how": "dismissed"}}),
        &words,
    );
    let refused = drawer(
        json!({"withdrawn": {"at": stamp, "how": "the host said no"}}),
        &words,
    );
    assert_eq!(
        (after(&dismissed), after(&refused)),
        (
            vec![
                author.clone(),
                json!({"label": "Taken Back", "value": "",
                "at": {"at": 1_797_225_600_000_i64, "as": "dated"}})
            ],
            vec![
                author,
                json!({"label": "Not Taken Back", "value": "the host said no"})
            ]
        ),
        "once answered: when it was taken back, or the host's words why it wasn't"
    );
    let mut asking = said(&json!({}));
    asking["person"] = json!("After the next switch, open Agents.");
    let session = presence(&[asking]);
    let sessions = [Session(&session)];
    let (mut records, _) = landed(std::iter::empty(), &sessions, &Reading::default(), SOON);
    let (ids, carried) = (HashMap::<&str, &str>::new(), Carried::default());
    drawn(&mut records, (&words, &str::to_owned), &ids, &carried);
    let asks = records.iter().find(|one| one["kind"] == "landed-drawer");
    let asks = asks.map(|one| one["drawer"].clone()).unwrap_or_default();
    assert_eq!(
        (&asks["title"], &asks["body"], after(&asks).first()),
        (
            &json!("Approved core.nix#7"),
            &json!(
                "It went on your words: approve it once the checks pass\n\nAfter the next \
                 switch, open Agents."
            ),
            Some(&json!({"label": "Author", "value": "kelp"}))
        ),
        "one whose line would ask him to try is drawn as an approval all the same, its \
         line after the words it went on"
    );
    let unworded = drawer(json!({}), &Words::default());
    assert_eq!(
        (after(&unworded), &unworded["body"]),
        (Vec::new(), &json!("approve it once the checks pass")),
        "a vocabulary from before these words draws no fact with no label, and his words bare"
    );
}
