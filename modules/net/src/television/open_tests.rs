//! Opening and closing a TV's app as net names, proves, sends and waits
//! on it, with no TV reached.
//!
//! Long because every case plays one made-up TV through the same
//! helpers, which split files would each need again.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;

use super::super::tests::app;
use super::*;
use crate::sources::samsung::tests as tv;

/// Time enough for any made-up TV's answers.
const AMPLE: Duration = Duration::from_secs(60);

/// Netflix's ids, as the TV lists them, the later year's first.
const NETFLIX: &str = "3201907018807";
const OLD_NETFLIX: &str = "11101200001";

/// One of Disney+'s, as the TV lists it.
const DISNEY: &str = "3201901017640";

/// A TV with three of the apps net knows, none running.
fn apps() -> Vec<App> {
    vec![
        app(NETFLIX, "Netflix", false, false),
        app("111299001912", "YouTube", false, false),
        app("3201512006785", "Prime Video", false, false),
    ]
}

/// A sweep that heard of `apps` alone.
fn sweep_of(apps: Vec<App>) -> Sweep {
    Sweep {
        apps,
        ..Sweep::default()
    }
}

/// The page the contract's TV gives, on and itself.
fn the_tv() -> Paged {
    Paged::Page(tv::answer())
}

/// `act` on the app Joel calls `app`, of the TV the contract's page is
/// from, at home.
fn asking(act: Act, app: &str) -> Asking<'_> {
    Asking {
        act,
        app,
        mac: tv::MAC,
        away: false,
    }
}

/// What `acted` did with the TV's `pages`, said in turn and its own
/// after them, its `sweep`, and the answers to the act and to the reads
/// after it: how it ended, what it asked before acting, each act it sent
/// and each app it read after.
struct Acting {
    ended: Result<(App, Ended), Unacted>,
    asked: Vec<&'static str>,
    sends: Vec<(String, Act)>,
    settles: Vec<String>,
}

fn acting(
    asking: &Asking,
    pages: Vec<Paged>,
    sweep: Sweep,
    send: Result<(), Missed>,
    stood: Stood,
) -> Acting {
    let asked = RefCell::new(Vec::new());
    let pages = RefCell::new(VecDeque::from(pages));
    let mut sends = Vec::new();
    let mut settles = Vec::new();
    let ended = acted(
        asking,
        || {
            asked.borrow_mut().push("page");
            pages.borrow_mut().pop_front().unwrap_or_else(the_tv)
        },
        || {
            asked.borrow_mut().push("sweep");
            sweep
        },
        |app, act| {
            sends.push((app.id.clone(), act));
            send
        },
        |id| {
            settles.push(id.to_owned());
            stood
        },
    );
    Acting {
        ended,
        asked: asked.into_inner(),
        sends,
        settles,
    }
}

/// What a TV of `apps` did with an open of `word`, the act taken and the
/// app standing after: how it ended and the ids it was sent.
fn opening(word: &str, apps: Vec<App>) -> (Result<(App, Ended), Unacted>, Vec<String>) {
    let acted = acting(
        &asking(Act::Open, word),
        vec![],
        sweep_of(apps),
        Ok(()),
        Stood::Yes,
    );
    let sent = acted.sends.into_iter().map(|(id, _)| id).collect();
    (acted.ended, sent)
}

#[test]
fn an_act_is_named_by_its_word_in_any_case() {
    for (word, act) in [
        ("open", Some(Act::Open)),
        ("OPEN", Some(Act::Open)),
        ("Close", Some(Act::Close)),
        ("install", None),
        ("", None),
    ] {
        assert_eq!(Act::named(word), act, "{word:?} names another act");
    }
}

#[test]
fn an_app_is_named_by_its_id_or_by_its_name_in_any_case() {
    let apps = apps();
    for (word, want) in [
        ("netflix", vec![NETFLIX]),
        (NETFLIX, vec![NETFLIX]),
        ("YOUTUBE", vec!["111299001912"]),
        ("prime  video", vec!["3201512006785"]),
        (" Prime Video ", vec!["3201512006785"]),
        ("Netfli", vec![]),
        ("../../ws/api", vec![]),
        ("", vec![]),
    ] {
        let named: Vec<&str> = named(&apps, word)
            .into_iter()
            .map(|app| app.id.as_str())
            .collect();
        assert_eq!(named, want, "{word:?} names other apps");
    }
}

// A row's act asks the TV first of the apps a look heard that its word
// names, with the other ids apps.txt lists under the same name, in
// apps.txt's order, each once, and none the record holds that isn't
// plain.
#[test]
fn an_act_asks_first_of_the_heard_apps_its_word_names_and_their_other_ids() {
    let mut buggy = crate::television::tests::device("Buggy", &["television"], &["10.0.0.21"]);
    let heard = |id: &str, name: &str| ScreenApp {
        id: id.to_owned(),
        name: name.to_owned(),
    };
    buggy.television = Some(crate::model::Television {
        power: Some("on".to_owned()),
        answering: true,
        app: None,
        apps: vec![
            heard(NETFLIX, "Netflix"),
            heard("111299001912", "YouTube"),
            heard("99", "Ninety Nine"),
            heard("99", "Ninety Nine"),
            heard(NETFLIX, "Netflix"),
            heard("3201907018784", "Internet"),
            heard("../../ws/api", "Netflix"),
            heard("../../ws/api", "Api"),
        ],
    });
    for (word, ids) in [
        ("netflix", vec![OLD_NETFLIX, NETFLIX]),
        (NETFLIX, vec![OLD_NETFLIX, NETFLIX]),
        ("111299001912", vec!["111299001912"]),
        (" ninety nine ", vec!["99"]),
        (
            "internet",
            vec!["org.tizen.browser", "3201907018784", "3202010022079"],
        ),
        ("api", vec![]),
        ("Plex", vec![]),
        (DISNEY, vec![]),
    ] {
        assert_eq!(heard_ids(&buggy, word), ids, "{word:?} asks the wrong apps");
    }
    buggy.television = None;
    assert!(
        heard_ids(&buggy, "netflix").is_empty(),
        "a TV no look heard asks its heard apps"
    );
}

// Which way an act looks among the apps, and whose answer it acts on: the
// heard ids alone where the TV says anything of them, its having the app
// or not having it, and every app listed where none were heard or the TV
// said nothing to them, so one lost ask isn't the TV's silence.
#[test]
fn an_act_lists_every_app_only_where_no_heard_app_was_said() {
    let answering: fn() -> Sweep = || sweep_of(apps());
    let silent: fn() -> Sweep = || Sweep {
        unasked: vec![NETFLIX.to_owned()],
        ..Sweep::default()
    };
    let hasnt: fn() -> Sweep = || Sweep {
        missing: 1,
        ..Sweep::default()
    };
    let every = || sweep_of(apps()[1..].to_vec());
    for (case, heard, answer, lists) in [
        ("a heard app said", vec![NETFLIX], answering, false),
        ("a heard app the TV hasn't", vec![NETFLIX], hasnt, false),
        (
            "a heard app unsaid, as just woken",
            vec![NETFLIX],
            silent,
            true,
        ),
        ("no app heard", vec![], answering, true),
    ] {
        let heard: Vec<String> = heard.into_iter().map(str::to_owned).collect();
        let (asked, listed) = (RefCell::new(Vec::new()), Cell::new(false));
        let ask = |ids: &[&str]| {
            asked
                .borrow_mut()
                .extend(ids.iter().map(|id| (*id).to_owned()));
            answer()
        };
        let list = || {
            listed.set(true);
            every()
        };
        let sweep = swept(&heard, ask, list);
        let used = if lists { every() } else { answer() };
        assert_eq!(
            (asked.into_inner(), listed.get(), sweep),
            (heard, lists, used),
            "{case}: the wrong apps were asked, listed otherwise, or the wrong answer kept"
        );
    }
}

// Who waits how long on a TV just woken: someone shown the wait, up to the
// list's own minute, and the daemon under the TV's turn, one list at most,
// as its caller stopped waiting at five seconds.
#[test]
fn a_tv_just_woken_is_waited_on_only_by_who_is_shown_the_wait() {
    assert_eq!(
        (Patience::Shown.warms(), Patience::Turn.warms()),
        (WARMS, Duration::ZERO),
        "the daemon's turn would wait a minute, or a terminal not at all"
    );
}

#[test]
fn an_app_opened_is_on_screen_and_one_closed_is_neither_running_nor_on_screen() {
    for (act, running, on_screen, done) in [
        (Act::Open, true, true, true),
        (Act::Open, true, false, false),
        (Act::Open, false, false, false),
        (Act::Close, false, false, true),
        (Act::Close, true, false, false),
        (Act::Close, true, true, false),
        (Act::Close, false, true, false),
    ] {
        let it = app(NETFLIX, "Netflix", running, on_screen);
        assert_eq!(
            act.done(&it),
            done,
            "{act:?} on an app running {running} and on screen {on_screen} is said otherwise"
        );
    }
}

#[test]
fn away_from_home_or_naming_no_app_an_act_asks_the_tv_nothing() {
    let away = Asking {
        away: true,
        ..asking(Act::Open, "Netflix")
    };
    for (case, asking, want) in [
        ("away", away, Unacted::Away),
        ("no app named", asking(Act::Close, " "), Unacted::Unsaid),
    ] {
        let acted = acting(&asking, vec![], sweep_of(apps()), Ok(()), Stood::Yes);
        assert_eq!(
            (acted.ended, acted.asked, acted.sends),
            (Err(want), vec![], vec![]),
            "{case}: the TV was asked something, or it ended otherwise"
        );
    }
}

#[test]
fn an_act_goes_on_only_where_the_tvs_own_page_gives_its_hardware_address_and_says_on() {
    let page = |from: &str, to: &str| Paged::Page(tv::answer().replace(from, to));
    let silent = |why: &str| Paged::Silent(why.to_owned());
    for (case, pages, want, asked) in [
        (
            "a page unanswered twice",
            vec![silent("timed out"), silent("timed out again")],
            Unacted::Silent("timed out again".to_owned()),
            vec!["page", "page"],
        ),
        (
            "a page answered with a status",
            vec![Paged::Otherwise("it answered 404".to_owned())],
            Unacted::Stranger(Some("it answered 404".to_owned())),
            vec!["page"],
        ),
        (
            "another box's page",
            vec![page(tv::MAC, "02:00:00:00:00:91")],
            Unacted::Stranger(None),
            vec!["page"],
        ),
        (
            "a cabled TV's page",
            vec![page("wifiMac", "wiredMac")],
            Unacted::Stranger(None),
            vec!["page"],
        ),
        (
            "a page that isn't a TV's, as a gateway's",
            vec![Paged::Page(
                "<html><title>Gateway</title></html>".to_owned(),
            )],
            Unacted::Stranger(Some("it answered a page that isn't a TV's".to_owned())),
            vec!["page"],
        ),
        (
            "a page of another kind of box, giving the TV's hardware address",
            vec![page("Samsung SmartTV", "Samsung Speaker")],
            Unacted::Stranger(Some("it answered a page that isn't a TV's".to_owned())),
            vec!["page"],
        ),
        (
            "a page in standby",
            vec![page(
                "\"PowerState\": \"on\"",
                "\"PowerState\": \"standby\"",
            )],
            Unacted::Standby,
            vec!["page"],
        ),
        (
            "a page saying no power",
            vec![page("\"PowerState\": \"on\",", "")],
            Unacted::Unpowered,
            vec!["page"],
        ),
        (
            "a page saying another power",
            vec![page("\"PowerState\": \"on\"", "\"PowerState\": \"off\"")],
            Unacted::Unpowered,
            vec!["page"],
        ),
        (
            "a page itself, then unanswered twice before the act",
            vec![the_tv(), silent("timed out"), silent("timed out again")],
            Unacted::Silent("timed out again".to_owned()),
            vec!["page", "sweep", "page", "page"],
        ),
        (
            "a page itself, then another box's before the act",
            vec![the_tv(), page(tv::MAC, "02:00:00:00:00:91")],
            Unacted::Stranger(None),
            vec!["page", "sweep", "page"],
        ),
    ] {
        let acted = acting(
            &asking(Act::Open, "Netflix"),
            pages,
            sweep_of(apps()),
            Ok(()),
            Stood::Yes,
        );
        assert_eq!(
            (acted.ended, acted.asked, acted.sends),
            (Err(want), asked, vec![]),
            "{case}: the TV was asked otherwise, sent the act, or it ended otherwise"
        );
    }
}

#[test]
fn a_page_unanswered_once_is_asked_again_and_the_act_goes_on() {
    let acted = acting(
        &asking(Act::Open, "Netflix"),
        vec![Paged::Silent("timed out".to_owned())],
        sweep_of(apps()),
        Ok(()),
        Stood::Yes,
    );
    assert_eq!(
        (
            acted.ended.map(|(_, ended)| ended),
            acted.asked,
            acted.sends.len()
        ),
        (Ok(Ended::Settled), vec!["page", "page", "sweep", "page"], 1),
        "a page lost once stopped the act, or was asked otherwise"
    );
}

#[test]
fn an_app_the_tv_doesnt_say_it_has_is_sent_nothing_and_worth_trying_again_only_if_unsaid() {
    let unsure_by = |id: &str, why: &str| Sweep {
        unsure: vec![(id.to_owned(), why.to_owned())],
        missing: 1,
        ..sweep_of(apps())
    };
    let unsure = || unsure_by(DISNEY, "timed out");
    for (case, word, sweep, want) in [
        (
            "an app it hasn't",
            "Disney+",
            sweep_of(apps()),
            Unacted::Unnamed(0),
        ),
        (
            "a path for a name",
            "../../ws/api",
            sweep_of(apps()),
            Unacted::Unnamed(0),
        ),
        (
            "an app unanswered",
            "disney+",
            unsure(),
            Unacted::Unnamed(1),
        ),
        (
            "an app's id unanswered",
            DISNEY,
            unsure(),
            Unacted::Unnamed(1),
        ),
        (
            "another app beside one unanswered",
            "Hulu",
            unsure(),
            Unacted::Unnamed(0),
        ),
        (
            "an id it said it hasn't beside one unanswered",
            "3201601007625",
            unsure(),
            Unacted::Unnamed(0),
        ),
        (
            "an app's id spaced out, answered with no app's page, as a TV just woken may",
            " 3201901017640 ",
            unsure_by(DISNEY, "it answered otherwise than a TV does"),
            Unacted::Unnamed(1),
        ),
        (
            "an app net lists, typed spaced out, refused, saying nothing of whether it has it",
            " hbo   MAX ",
            unsure_by("3201601007230", "it refused to say: 403"),
            Unacted::Unnamed(1),
        ),
        (
            "an app's id left unasked",
            DISNEY,
            Sweep {
                unasked: vec![DISNEY.to_owned()],
                ..sweep_of(apps())
            },
            Unacted::Unnamed(1),
        ),
        (
            "a name net doesn't list beside one refused, one timed out and one left unasked",
            "Tubi",
            Sweep {
                unsure: vec![
                    (
                        "3201601007625".to_owned(),
                        "it refused to say: 403".to_owned(),
                    ),
                    (DISNEY.to_owned(), "timed out".to_owned()),
                ],
                unasked: vec![OLD_NETFLIX.to_owned()],
                missing: 1,
                ..sweep_of(apps())
            },
            Unacted::Unnamed(2),
        ),
        (
            "a list unanswered",
            "Netflix",
            Sweep {
                unasked: vec![NETFLIX.to_owned()],
                ..Sweep::default()
            },
            Unacted::Quiet("it didn't say its apps within 10 seconds".to_owned(), false),
        ),
    ] {
        let acted = acting(&asking(Act::Open, word), vec![], sweep, Ok(()), Stood::Yes);
        assert_eq!(
            (acted.ended, acted.sends),
            (Err(want), vec![]),
            "{case}: an act was sent, or ended otherwise"
        );
    }
}

// A TV whose page says it's on but that refused every app it was asked,
// in a way it gives at each ask, is sent nothing, and its silence is said
// as refused for good, so its failure offers no retry.
#[test]
fn an_act_on_a_tv_refusing_every_app_for_good_is_sent_nothing_and_said_refused() {
    let sweep = Sweep {
        unsure: vec![(NETFLIX.to_owned(), "it refused to say: 403".to_owned())],
        unasked: vec![OLD_NETFLIX.to_owned()],
        ..Sweep::default()
    };
    let acted = acting(
        &asking(Act::Open, "Netflix"),
        vec![],
        sweep,
        Ok(()),
        Stood::Yes,
    );
    assert_eq!(
        (acted.ended, acted.sends),
        (
            Err(Unacted::Quiet("it refused to say: 403".to_owned(), true)),
            vec![]
        ),
        "an act on a TV refusing every app was sent, or its silence not said as refused"
    );
}

#[test]
fn a_word_net_doesnt_list_waits_on_an_id_refused_only_where_the_tv_put_it_off() {
    let refused = |status: u16| format!("it refused to say: {status}");
    for (why, unheard) in [
        (refused(400), 0),
        (refused(401), 0),
        (refused(408), 1),
        (refused(425), 1),
        (refused(429), 1),
        (refused(499), 0),
        (refused(500), 1),
        (refused(503), 1),
        ("it answered otherwise than a TV does".to_owned(), 0),
    ] {
        let sweep = Sweep {
            unsure: vec![(DISNEY.to_owned(), why.clone())],
            missing: 1,
            ..sweep_of(apps())
        };
        let acted = acting(
            &asking(Act::Open, "Tubi"),
            vec![],
            sweep,
            Ok(()),
            Stood::Yes,
        );
        assert_eq!(
            acted.ended,
            Err(Unacted::Unnamed(unheard)),
            "an id answered {why:?} was waited on otherwise than as a put-off"
        );
    }
}

#[test]
fn one_apps_ids_of_one_name_are_one_app_and_the_one_standing_is_taken() {
    let netflix = |id: &str, running: bool, on_screen: bool| app(id, "Netflix", running, on_screen);
    for (case, apps, sent, ended) in [
        (
            "neither running",
            vec![
                netflix(OLD_NETFLIX, false, false),
                netflix(NETFLIX, false, false),
            ],
            vec![OLD_NETFLIX],
            Ended::Settled,
        ),
        (
            "the later one running",
            vec![
                netflix(OLD_NETFLIX, false, false),
                netflix(NETFLIX, true, false),
            ],
            vec![NETFLIX],
            Ended::Settled,
        ),
        (
            "the later one on screen",
            vec![
                netflix(OLD_NETFLIX, true, false),
                netflix(NETFLIX, true, true),
            ],
            vec![],
            Ended::Already,
        ),
    ] {
        let (acted, sends) = opening("netflix", apps);
        assert_eq!(
            (acted.map(|(_, ended)| ended), sends),
            (Ok(ended), sent.into_iter().map(str::to_owned).collect()),
            "{case}: Netflix's two ids weren't taken as one app, or the wrong one was sent"
        );
    }
}

#[test]
fn a_close_of_an_app_found_idle_waits_on_its_other_ids_unsaid() {
    let idle = |unsure: &str, why: &str, unasked: &[&str]| Sweep {
        unsure: vec![(unsure.to_owned(), why.to_owned())],
        unasked: unasked.iter().map(|id| (*id).to_owned()).collect(),
        ..sweep_of(vec![app(OLD_NETFLIX, "Netflix", false, false)])
    };
    let untold = || Err(Unacted::Unsure("Netflix".to_owned(), 1));
    for (case, word, sweep, want) in [
        (
            "one timed out",
            "netflix",
            idle(NETFLIX, "timed out", &[]),
            untold(),
        ),
        (
            "one left unasked",
            "netflix",
            idle(DISNEY, "timed out", &[NETFLIX]),
            untold(),
        ),
        (
            "one refused, saying nothing of whether it runs",
            "netflix",
            idle(NETFLIX, "it refused to say: 403", &[]),
            untold(),
        ),
        (
            "one timed out, the app named by its own id spaced out",
            " 11101200001 ",
            idle(NETFLIX, "timed out", &[]),
            Ok(Ended::Already),
        ),
        (
            "one answered with no app's page, as a TV just woken may",
            "netflix",
            idle(NETFLIX, "it answered otherwise than a TV does", &[]),
            untold(),
        ),
        (
            "another app's timed out",
            "netflix",
            idle(DISNEY, "timed out", &[]),
            Ok(Ended::Already),
        ),
        (
            "one timed out, the app named by its own id",
            OLD_NETFLIX,
            idle(NETFLIX, "timed out", &[]),
            Ok(Ended::Already),
        ),
    ] {
        let acted = acting(&asking(Act::Close, word), vec![], sweep, Ok(()), Stood::Yes);
        assert_eq!(
            (acted.ended.map(|(_, ended)| ended), acted.sends),
            (want, vec![]),
            "{case}: a close of an idle app was sent, or ended otherwise"
        );
    }
}

#[test]
fn an_app_found_open_or_opened_beside_another_of_its_ids_unheard_is_acted_on() {
    let found = |running: bool, on_screen: bool| Sweep {
        unsure: vec![(NETFLIX.to_owned(), "timed out".to_owned())],
        missing: 1,
        ..sweep_of(vec![app(OLD_NETFLIX, "Netflix", running, on_screen)])
    };
    for (case, act, running, on_screen, want, sent) in [
        (
            "an open of one idle",
            Act::Open,
            false,
            false,
            Ended::Settled,
            1,
        ),
        (
            "a close of one running",
            Act::Close,
            true,
            false,
            Ended::Settled,
            1,
        ),
        (
            "a close of one on screen",
            Act::Close,
            false,
            true,
            Ended::Settled,
            1,
        ),
        (
            "an open of one on screen",
            Act::Open,
            false,
            true,
            Ended::Already,
            0,
        ),
    ] {
        let acted = acting(
            &asking(act, "netflix"),
            vec![],
            found(running, on_screen),
            Ok(()),
            Stood::Yes,
        );
        assert_eq!(
            (acted.ended.map(|(_, ended)| ended), acted.sends.len()),
            (Ok(want), sent),
            "{case}: an act was sent otherwise, or ended otherwise"
        );
    }
}

#[test]
fn two_apps_of_one_name_are_sent_nothing_and_said_by_their_ids() {
    for (case, other) in [
        ("an app listed under another name", "111299001912"),
        ("an id net doesn't list", "3201907018808"),
    ] {
        let apps = vec![
            app(NETFLIX, "Netflix", false, false),
            app(other, "Netflix", false, false),
        ];
        let (acted, sends) = opening("netflix", apps);
        assert_eq!(
            (acted, sends),
            (
                Err(Unacted::Several(vec![NETFLIX.to_owned(), other.to_owned()])),
                vec![]
            ),
            "{case}: two apps of one name were taken as one"
        );
    }
}

#[test]
fn an_app_already_as_asked_is_sent_nothing() {
    for (act, running, on_screen) in [(Act::Open, true, true), (Act::Close, false, false)] {
        let it = app(NETFLIX, "Netflix", running, on_screen);
        let acted = acting(
            &asking(act, "Netflix"),
            vec![],
            sweep_of(vec![it.clone()]),
            Ok(()),
            Stood::Yes,
        );
        assert_eq!(
            (acted.ended, acted.asked, acted.sends, acted.settles),
            (
                Ok((it, Ended::Already)),
                vec!["page", "sweep"],
                vec![],
                vec![]
            ),
            "{act:?} on an app already so was sent, or ended otherwise"
        );
    }
}

#[test]
fn an_act_is_sent_once_by_the_listed_id_and_settled_on_by_how_the_tv_answers() {
    let unsettled = |unanswered: Option<&str>, heard: bool| {
        Ok(Ended::Unsettled {
            unanswered: unanswered.map(str::to_owned),
            heard,
        })
    };
    let unanswered = || Err(Missed::Unanswered("timed out".to_owned()));
    for (case, act, word, send, stood, want) in [
        (
            "an open taken and settled",
            Act::Open,
            "netflix",
            Ok(()),
            Stood::Yes,
            Ok(Ended::Settled),
        ),
        (
            "a close taken and settled",
            Act::Close,
            "disney+",
            Ok(()),
            Stood::Yes,
            Ok(Ended::Settled),
        ),
        (
            "an open taken, never on screen",
            Act::Open,
            "netflix",
            Ok(()),
            Stood::No,
            unsettled(None, true),
        ),
        (
            "an open taken, then unheard",
            Act::Open,
            "netflix",
            Ok(()),
            Stood::Unheard,
            unsettled(None, false),
        ),
        (
            "an open unanswered, then settled",
            Act::Open,
            "netflix",
            unanswered(),
            Stood::Yes,
            Ok(Ended::Settled),
        ),
        (
            "an open unanswered, then never on screen",
            Act::Open,
            "netflix",
            unanswered(),
            Stood::No,
            unsettled(Some("timed out"), true),
        ),
        (
            "an open unanswered, then unheard",
            Act::Open,
            "netflix",
            unanswered(),
            Stood::Unheard,
            unsettled(Some("timed out"), false),
        ),
        (
            "an open refused",
            Act::Open,
            "netflix",
            Err(Missed::Refused(401)),
            Stood::Yes,
            Err(Unacted::Missed("Netflix".to_owned(), Missed::Refused(401))),
        ),
    ] {
        let mut listed = apps();
        listed.push(app(DISNEY, "Disney+", true, true));
        let acted = acting(&asking(act, word), vec![], sweep_of(listed), send, stood);
        let id = if act == Act::Open { NETFLIX } else { DISNEY };
        let settles = if want.is_err() {
            vec![]
        } else {
            vec![id.to_owned()]
        };
        assert_eq!(
            (
                acted.ended.map(|(_, ended)| ended),
                acted.asked,
                acted.sends,
                acted.settles
            ),
            (
                want,
                vec!["page", "sweep", "page"],
                vec![(id.to_owned(), act)],
                settles
            ),
            "{case}: the act was sent otherwise, or ended otherwise"
        );
    }
}

#[test]
fn an_app_is_asked_after_until_it_stands_as_asked() {
    let answers = RefCell::new(vec![
        Ok(Some(app(NETFLIX, "Netflix", true, true))),
        Ok(Some(app(NETFLIX, "Netflix", true, false))),
        Ok(None),
        Err("timed out".to_owned()),
    ]);
    let stood = settled(Act::Open, Instant::now() + AMPLE, Duration::ZERO, || {
        answers.borrow_mut().pop().unwrap_or(Ok(None))
    });
    assert_eq!(
        stood,
        Stood::Yes,
        "an app that came on screen wasn't said to"
    );
    assert!(
        answers.borrow().is_empty(),
        "the asks stopped before the app came on screen"
    );
}

#[test]
fn an_app_not_standing_as_asked_in_time_is_said_so_after_one_last_ask() {
    for (answer, want) in [
        (Ok(Some(app(NETFLIX, "Netflix", true, false))), Stood::No),
        (Err("timed out".to_owned()), Stood::Unheard),
    ] {
        let asks = RefCell::new(0);
        let stood = settled(Act::Close, Instant::now(), Duration::ZERO, || {
            *asks.borrow_mut() += 1;
            answer.clone()
        });
        assert_eq!(
            (stood, *asks.borrow()),
            (want, 1),
            "an act past its time was said otherwise, or asked after again"
        );
    }
}

#[test]
fn any_ask_answered_while_an_app_settles_is_the_tv_heard_though_later_ones_fail() {
    for (case, first) in [
        ("its page", Ok(Some(app(NETFLIX, "Netflix", true, false)))),
        ("no such app", Ok(None)),
    ] {
        let asks = RefCell::new(0);
        // A second leaves room for a second ask on a loaded builder.
        let until = Instant::now() + Duration::from_secs(1);
        let stood = settled(Act::Open, until, Duration::from_millis(5), || {
            *asks.borrow_mut() += 1;
            if *asks.borrow() == 1 {
                first.clone()
            } else {
                Err("timed out".to_owned())
            }
        });
        assert_eq!(
            (stood, *asks.borrow() > 1),
            (Stood::No, true),
            "a TV answering {case} first, then nothing, was said unheard, or asked once"
        );
    }
}
