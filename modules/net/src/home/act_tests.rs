//! The tests of the asks Home's rows send back: which are changes or
//! presses, and what one is answered where nothing can be changed, over
//! the golden house as the daemon serves it. None reaches a device: a
//! TV's app is opened by a stand-in, and its power set by one, or by its
//! real step only where eero
//! gives the TV no address, so nothing is sent; what else is asked of a
//! TV that would reach it is refused first, and a thermostat's change
//! out of its bounds is refused before its pairing is opened.
//! Long because every ask's cases share the golden house and the stand-ins.

use super::*;

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use daemon_serve::serve::Shared;

use crate::home::rows::rows;
use crate::home::words::Words;
use crate::serve::DOMAIN;

/// A change of `control` to `to` on the thermostat in the golden record.
fn set(control: &str, to: &str) -> Value {
    json!({
        "ask": "home", "do": "set", "device": THERMOSTAT,
        "control": control, "to": to,
    })
}

/// An app on the TV in the golden record opened or closed, by `act`.
fn app(act: &str, id: &str) -> Value {
    json!({"ask": "home", "do": act, "device": TELEVISION, "app": id})
}

/// A key pressed on the TV in the golden record.
fn press(key: &str) -> Value {
    json!({"ask": "home", "do": "press", "device": TELEVISION, "key": key})
}

const THERMOSTAT: &str = "mac:02:00:00:00:00:0d";
const TELEVISION: &str = "mac:02:00:00:00:00:90";

/// The golden record, its thermostat heating to 22°C and its TV on.
fn golden() -> Network {
    serde_json::from_str(include_str!("../../tests/network.json")).expect("the record reads")
}

/// The daemon's serving in the launcher's words, having read `house`
/// where there is one.
fn serving(house: Option<&Network>) -> Arc<Served> {
    let shared = Shared::new(DOMAIN, Box::new(|_: &Value| None));
    let served = Served::new(shared, Some(Words::launchers()));
    if let Some(house) = house {
        served.network(house);
    }
    served
}

/// A refusal as the daemon answers it.
fn refusal(code: &str, said: &str) -> Value {
    json!({"error": {"code": code, "message": said, "said": said}})
}

#[test]
fn a_change_a_row_offers_is_read_and_any_other_is_not() {
    let changed = |control, to| {
        Some(Asked::Set {
            device: THERMOSTAT,
            control,
            to,
        })
    };
    let pressed = |key| {
        Some(Asked::Press {
            device: TELEVISION,
            key,
        })
    };
    let opened = |id, open| {
        Some(Asked::App {
            device: TELEVISION,
            app: id,
            open,
        })
    };
    for (asked, taken) in [
        (set("mode", "cool"), changed("mode", "cool")),
        (set("heat", "21.5"), changed("heat", "21.5")),
        (set("cool", "25"), changed("cool", "25")),
        (set("power", "standby"), changed("power", "standby")),
        (press("volume-up"), pressed("volume-up")),
        (press("up"), pressed("up")),
        (app("open", "3201907018807"), opened("3201907018807", true)),
        (app("close", "111299001912"), opened("111299001912", false)),
        // An id a URL's path wouldn't carry as it is reaches no TV.
        (app("open", "../apps"), None),
        (app("open", ""), None),
        // A power key, a TV's or an Apple TV's, is no ask: power is set,
        // as on or standby, nor is a word no remote has.
        (press("power"), None),
        (press("sleep"), None),
        (press("--yes"), None),
        (set("fan", "on"), None),
        (set("heat", ""), None),
        (
            json!({"ask": "home", "do": "wake", "device": THERMOSTAT}),
            None,
        ),
        (
            json!({"ask": "home", "do": "set", "control": "mode", "to": "off"}),
            None,
        ),
        (
            json!({"ask": "home", "do": "set", "device": 7, "control": "mode", "to": "off"}),
            None,
        ),
    ] {
        assert_eq!(parsed(&asked), taken, "{asked} was read wrongly");
    }
}

#[test]
fn only_homes_asks_are_answered_and_each_says_why_it_was_refused() {
    let served = serving(None);
    let answer = peered(Arc::downgrade(&served));
    // Asked on a connection of the case's own, so the asker read is it.
    let (stream, _other) = UnixStream::pair().expect("a connection to ask on");
    let asks = |asked: &Value| answer(asked, &stream);
    assert_eq!(
        asks(&json!({"ask": "screen", "do": "set"})),
        None,
        "another daemon's ask was taken as Home's"
    );
    assert_eq!(
        asks(&set("fan", "on")),
        Some(refusal("bad-ask", "net doesn't know that change")),
        "a change no row offers wasn't refused as such"
    );
    assert_eq!(
        asks(&set("mode", "off")),
        Some(refusal("no-record", "net hasn't read the house yet")),
        "a change before the first round wasn't refused as such"
    );
    drop(served);
    assert_eq!(
        asks(&set("mode", "off")),
        Some(refusal("stopping", "net is stopping")),
        "a change once the serving had gone wasn't refused as such"
    );
}

#[test]
fn a_failed_command_is_coded_by_how_it_failed_and_says_why() {
    let coded = [
        (Exit::Refused, "refused"),
        (Exit::Usage, "bad-ask"),
        (Exit::BadInput, "bad-ask"),
        (Exit::NotFound, "no-device"),
        (Exit::Unavailable, "unavailable"),
        (Exit::TryAgain, "try-again"),
        (Exit::Failed, "failed"),
        (Exit::Bug, "failed"),
        (Exit::Config, "failed"),
        (Exit::Interrupted, "failed"),
        (Exit::Done, "failed"),
    ];
    assert!(
        Exit::ALL
            .iter()
            .all(|exit| coded.iter().any(|(each, _)| each == exit)),
        "an exit code has no row in the table"
    );
    for (exit, code) in coded {
        assert_eq!(
            why(&Failure::new(exit, "the TV didn't take it")),
            (code, "the TV didn't take it".to_owned()),
            "{exit:?} wasn't coded {code}"
        );
    }
    assert_eq!(
        why(&Failure::new(Exit::Unavailable, "the TV isn't answering").because("it's in standby")),
        (
            "unavailable",
            "the TV isn't answering: it's in standby".to_owned()
        ),
        "a failure's why wasn't said after what failed"
    );
}

#[test]
fn a_device_of_another_kind_or_a_power_word_unknown_is_refused_before_anything_is_sent() {
    let served = serving(Some(&golden()));
    let acting = Acting::default();
    let refused = |asked: &Value, code: &str, said: &str| {
        assert_eq!(
            answered(&served, &acting, asked),
            refusal(code, said),
            "{asked} wasn't refused before anything was sent"
        );
    };
    refused(
        &json!({
            "ask": "home", "do": "set", "device": TELEVISION,
            "control": "mode", "to": "off",
        }),
        "no-device",
        &format!("net knows no thermostat {TELEVISION}"),
    );
    refused(
        &json!({
            "ask": "home", "do": "press", "device": THERMOSTAT, "key": "volume-up",
        }),
        "no-device",
        &format!("net knows no TV {THERMOSTAT}"),
    );
    refused(
        &set("power", "on"),
        "no-device",
        &format!("net knows no TV {THERMOSTAT}"),
    );
    refused(
        &json!({"ask": "home", "do": "open", "device": THERMOSTAT, "app": "3201907018807"}),
        "no-device",
        &format!("net knows no TV {THERMOSTAT}"),
    );
    refused(
        &json!({
            "ask": "home", "do": "set", "device": TELEVISION, "control": "power",
            "to": "off",
        }),
        "bad-ask",
        "a TV's power is on or standby, not off",
    );
}

#[test]
fn a_set_point_out_of_its_bounds_or_a_mode_unknown_is_refused_with_why() {
    let served = serving(Some(&golden()));
    let acting = Acting::default();
    let bounds = "a set point is degrees Celsius from 5 to 35";
    for (control, to) in [
        ("heat", "99"),
        ("heat", "40"),
        ("heat", "4.9"),
        ("cool", "35.1"),
        ("heat", "NaN"),
        ("cool", "inf"),
    ] {
        assert_eq!(
            answered(&served, &acting, &set(control, to)),
            refusal("bad-ask", bounds),
            "{control} {to} wasn't refused as out of bounds"
        );
    }
    assert_eq!(
        answered(&served, &acting, &set("mode", "eco")),
        refusal(
            "bad-ask",
            "a thermostat has no mode eco: its modes are off, heat, cool and auto"
        ),
        "a mode the thermostat hasn't wasn't refused with its modes"
    );
}

/// Each power set a stand-in was asked: the device, the power, and what
/// the house it was given said of the TV's power.
type Sets = Arc<Mutex<Vec<(String, String, Option<String>)>>>;

/// Acts whose TV's power a stand-in sets, reaching no TV: it keeps each
/// set it's asked, and comes to `came`, as sent and heard.
fn standing_in(came: Result<(bool, bool), Refusal>) -> (Acting, Sets) {
    let sets = Sets::default();
    let kept = Arc::clone(&sets);
    let power = move |network: &Network, television: &Device, to: &str| {
        let said = network
            .devices
            .iter()
            .find(|device| device.id == television.id)
            .and_then(|device| device.television.as_ref())
            .and_then(|said| said.power.clone());
        kept.lock()
            .expect("the sets")
            .push((television.id.clone(), to.to_owned(), said));
        came.clone().map(|(sent, heard)| Set {
            sent,
            heard,
            line: String::new(),
        })
    };
    (Acting::powering(Box::new(power)), sets)
}

/// The golden record with its TV's power and answering as given.
fn powered_as(power: Option<&str>, answering: bool) -> Network {
    let mut house = golden();
    for device in &mut house.devices {
        if let Some(said) = device.television.as_mut() {
            said.power = power.map(str::to_owned);
            said.answering = answering;
        }
    }
    house
}

/// The TV's power and answering as `served` serves them now.
fn served_power(served: &Served) -> (Option<String>, bool) {
    let said = served
        .house()
        .expect("a round was served")
        .devices
        .into_iter()
        .find(|device| device.id == TELEVISION)
        .and_then(|device| device.television)
        .expect("the TV is served");
    (said.power, said.answering)
}

#[test]
fn a_rows_power_asks_the_tv_whatever_the_record_says() {
    // What the record last said is a minute old at most, so it decides
    // nothing: the step asks the TV now, a standby the act before left
    // included, as the typed line does.
    for record in [Some("on"), None, Some("standby")] {
        for to in ["on", "standby"] {
            let served = serving(Some(&powered_as(record, true)));
            let (acting, sets) = standing_in(Ok((true, true)));
            assert_eq!(
                answered(&served, &acting, &set_power(to)),
                json!({"done": true}),
                "{to} on a TV the record says is {record:?} wasn't done"
            );
            assert_eq!(
                *sets.lock().expect("the sets"),
                [(
                    TELEVISION.to_owned(),
                    to.to_owned(),
                    record.map(str::to_owned)
                )],
                "{to} on a TV the record says is {record:?} wasn't asked of it once"
            );
            assert_eq!(
                served_power(&served),
                (Some(to.to_owned()), true),
                "{to} sent and heard wasn't served"
            );
        }
    }
}

#[test]
fn what_the_step_came_to_decides_what_is_served() {
    // From a TV the round read as on and answering, and from one it read
    // as saying nothing and answering nothing, as one in standby that
    // doesn't answer in it is read.
    for (round, to, sent, heard, now) in [
        ((None, false), "on", true, true, (Some("on"), true)),
        // A wake nobody heard leaves the TV as the round read it, even
        // one answering in a standby a written on would hide.
        ((None, false), "on", true, false, (None, false)),
        ((Some("on"), true), "on", true, false, (Some("on"), true)),
        (
            (Some("standby"), true),
            "on",
            true,
            false,
            (Some("standby"), true),
        ),
        // Nothing pressed, as the TV's own page said it's in standby.
        (
            (Some("on"), true),
            "standby",
            false,
            true,
            (Some("standby"), true),
        ),
        // Nothing pressed or heard: it may be out of reach, not standing,
        // and it didn't answer, whatever the round read.
        ((None, false), "standby", false, false, (None, false)),
        ((Some("on"), true), "standby", false, false, (None, false)),
    ] {
        let served = serving(Some(&powered_as(round.0, round.1)));
        let (acting, _) = standing_in(Ok((sent, heard)));
        let asked = Instant::now();
        assert_eq!(
            answered(&served, &acting, &set_power(to)),
            json!({"done": true}),
            "{to} sent {sent} and heard {heard} wasn't done"
        );
        let now = (now.0.map(str::to_owned), now.1);
        assert_eq!(
            served_power(&served),
            now,
            "{to} sent {sent} and heard {heard} from {round:?} was served wrong"
        );
        // A round that asked the TV before the act ended, and heard it in
        // standby and silent as no act here leaves it, is laid over by
        // what an act heard, and stands where nothing was heard.
        served.round(&powered_as(Some("standby"), false), asked);
        let mends = heard || !sent;
        let held = if mends {
            now
        } else {
            (Some("standby".to_owned()), false)
        };
        assert_eq!(
            served_power(&served),
            held,
            "{to} sent {sent} and heard {heard} didn't hold what it heard over a round asked \
             before it, or held what it didn't hear"
        );
    }
}

#[test]
fn a_step_that_fails_is_refused_as_it_said_and_serves_nothing() {
    let served = serving(Some(&golden()));
    let (acting, sets) = standing_in(Err((
        "unavailable",
        "Living Room didn't answer: it's asleep or off".to_owned(),
    )));
    assert_eq!(
        answered(&served, &acting, &set_power("standby")),
        refusal(
            "unavailable",
            "Living Room didn't answer: it's asleep or off"
        ),
        "a failed step wasn't refused as it said"
    );
    assert_eq!(
        served_power(&served),
        (Some("on".to_owned()), true),
        "a failed step served a power"
    );
    assert_eq!(
        answered(&served, &acting, &set_power("off")),
        refusal("bad-ask", "a TV's power is on or standby, not off"),
        "a power no row offers wasn't refused"
    );
    assert_eq!(
        sets.lock().expect("the sets").len(),
        1,
        "a power no row offers reached the step"
    );
}

#[test]
fn the_steps_own_answer_and_failure_reach_the_row_through_the_kit() {
    // The real step, run as the daemon runs it, on a TV eero gives no
    // address, which a standby refuses as every TV act does, sending
    // nothing and asking nothing.
    let mut house = powered_as(None, false);
    for device in &mut house.devices {
        if device.id == TELEVISION {
            device.addresses.clear();
        }
    }
    let served = serving(Some(&house));
    let answer = answered(&served, &Acting::default(), &set_power("standby"));
    assert!(
        answer["error"]["code"] == "unavailable"
            && answer["error"]["message"]
                == "eero gives Living Room no address now: a TV switched off at the wall leaves \
                    the network",
        "the step's refusal wasn't read back through the kit: {answer}"
    );
    assert_eq!(
        served_power(&served),
        (None, false),
        "a standby that sent nothing and heard nothing was served"
    );
    // Neither a TV by its role nor by a hardware address it allowed, it's
    // refused by the step itself, before anything is asked of it.
    for device in &mut house.devices {
        if device.id == TELEVISION {
            device.roles.clear();
            device.macs.clear();
        }
    }
    let served = serving(Some(&house));
    let answer = answered(&served, &Acting::default(), &set_power("standby"));
    let said = answer["error"]["said"].as_str().unwrap_or_default();
    assert!(
        answer["error"]["code"] == "bad-ask"
            && said.starts_with("Living Room isn't a TV net has heard from: "),
        "the step's failure didn't reach the row: {answer}"
    );
}

/// The TV's power set to `to`.
fn set_power(to: &str) -> Value {
    json!({
        "ask": "home", "do": "set", "device": TELEVISION, "control": "power", "to": to,
    })
}

#[test]
fn each_value_a_row_offers_is_an_ask_the_daemon_reads_and_its_apps_are_those_the_act_takes() {
    // The TV holds every id the page's case reads too, those the act takes
    // and those it refuses, and has apps.txt's browser on screen, the id
    // with dots in it, so it closes too. Exactly the taken ones are offered,
    // and the act itself refuses each refused one, sent by hand.
    let ids: std::collections::HashMap<String, Vec<String>> =
        serde_json::from_str(include_str!("../../home-site/tests/app-ids.json")).expect("ids");
    let listed = |key: &str| {
        let found = ids.get(key);
        found.unwrap_or_else(|| panic!("home-site/tests/app-ids.json has no {key:?} list"))
    };
    let (taken_ids, refused_ids) = (listed("taken"), listed("refused"));
    for id in refused_ids {
        for act in ["open", "close"] {
            assert!(
                parsed(&app(act, id)).is_none(),
                "the act took {act} of {id:?}, an id it refuses"
            );
        }
    }
    let mut house = golden();
    for device in &mut house.devices {
        if let Some(television) = device.television.as_mut() {
            let every = taken_ids.iter().chain(refused_ids);
            let apps = every.map(|id| ScreenApp {
                id: id.clone(),
                name: "Some App".to_owned(),
            });
            television.apps = apps.collect();
            television.app = Some(ScreenApp {
                id: "org.tizen.browser".to_owned(),
                name: "Internet".to_owned(),
            });
        }
    }
    let rows = crate::home::rows::rows(&house, &Words::launchers());
    let asks: Vec<&Value> = rows
        .iter()
        .flat_map(|row| row["acts"].as_array().into_iter().flatten())
        .map(|offered| &offered["ask"])
        .filter(|ask| ask["ask"] == ASK)
        .collect();
    assert!(
        asks.len() > 20,
        "too few of Home's asks were found to hold: {asks:#?}"
    );
    let offered = |act: &str| -> Vec<&str> {
        let asked = asks.iter().filter(|ask| ask["do"] == act);
        asked.filter_map(|ask| ask["app"].as_str()).collect()
    };
    let taken: Vec<&str> = taken_ids.iter().map(String::as_str).collect();
    assert_eq!(
        (offered("open"), offered("close")),
        (taken, vec!["org.tizen.browser"]),
        "the apps offered aren't exactly those the act takes"
    );
    for ask in asks {
        assert!(
            parsed(ask).is_some(),
            "a row offers {ask}, which isn't read"
        );
    }
}

#[test]
fn an_open_puts_its_app_on_screen_and_a_close_takes_off_only_the_one_there() {
    let app = |id: &str, name: &str| ScreenApp {
        id: id.to_owned(),
        name: name.to_owned(),
    };
    let (netflix, youtube) = (
        app("3201907018807", "Netflix"),
        app("111299001912", "YouTube"),
    );
    let mut television = golden()
        .devices
        .into_iter()
        .find_map(|device| device.television)
        .expect("the record has a TV");
    television.apps = vec![netflix.clone(), youtube.clone()];
    // A round that found the TV silent, as one served while it acted.
    (television.power, television.answering) = (None, false);
    // Each from the TV showing Netflix, with the app the command answered
    // it took: an open shows it as the command named it, listed or not;
    // a close takes off only the app on screen with its id, not one of
    // its name; and either says the TV on and answering.
    let unlisted = app("99", "Ninety Nine");
    let alike = app("foo", "Netflix");
    // The app is vouched for where the act put it on screen or took it
    // off, and not where it closed another, which says nothing of it.
    for (took, open, now, vouched) in [
        (&youtube, true, Some(youtube.clone()), true),
        (&unlisted, true, Some(unlisted.clone()), true),
        (&netflix, false, None, true),
        (&youtube, false, Some(netflix.clone()), false),
        (&alike, false, Some(netflix.clone()), false),
    ] {
        let mut said = television.clone();
        said.app = Some(netflix.clone());
        let held = shown(&mut said, took, open);
        assert_eq!(
            (said.app, held.app),
            (now, vouched),
            "opening ({open}) {took:?} left the wrong app on screen, or vouched for it wrongly"
        );
        assert!(
            held.power && held.answering && !held.apps,
            "opening ({open}) {took:?} didn't vouch for the TV on and answering, or vouched for \
             the apps it owns to, which it didn't hear"
        );
        assert_eq!(
            (said.power.as_deref(), said.answering),
            (Some("on"), true),
            "opening ({open}) {took:?} didn't say the TV on and answering, though it was heard"
        );
    }
}

// A TV put in standby shows no app and owns to none, one woken keeps
// both, and one silent when asked is said not to answer. Each vouches for
// what it set, so a round that asked the TV before is laid over by it:
// the app but after a wake, and the apps after a standby alone.
#[test]
fn a_tv_power_set_says_and_vouches_for_what_it_set() {
    let mut on = powered_as(Some("on"), true)
        .devices
        .into_iter()
        .find_map(|device| device.television)
        .expect("the record has a TV");
    on.app = Some(ScreenApp {
        id: "111299001912".to_owned(),
        name: "YouTube".to_owned(),
    });
    on.apps = on.app.iter().cloned().collect();
    let all = |app, apps| Vouched {
        power: true,
        answering: true,
        app,
        apps,
    };
    for (to, answer, power, shows, vouched) in [
        (
            "standby",
            Answer::As,
            Some("standby"),
            (false, 0),
            all(true, true),
        ),
        ("on", Answer::As, Some("on"), (true, 1), all(false, false)),
        (
            "standby",
            Answer::Silent,
            None,
            (false, 1),
            all(true, false),
        ),
    ] {
        let mut said = on.clone();
        let held = set_to(&mut said, to, answer);
        assert_eq!(
            (
                said.power.as_deref(),
                said.answering,
                (said.app.is_some(), said.apps.len()),
                held
            ),
            (power, answer == Answer::As, shows, vouched),
            "a TV set {to} ({answer:?}) was left with the wrong figures, or vouched for the \
             wrong ones"
        );
    }
}

// A round served while the act runs, as the minute's can be, read what
// the TV had then: the act changes only what it set, on the TV as that
// round served it, not as the act found it. A wake changes no app, so
// the apps the round read are its witness.
#[test]
fn a_round_served_while_a_tv_act_ran_keeps_what_it_read() {
    let served = serving(Some(&powered_as(Some("standby"), true)));
    let mut round = powered_as(Some("standby"), true);
    let found = vec![ScreenApp {
        id: "111299001912".to_owned(),
        name: "YouTube".to_owned(),
    }];
    for device in &mut round.devices {
        if let Some(said) = device.television.as_mut() {
            said.apps.clone_from(&found);
        }
    }
    let during = Arc::clone(&served);
    let power = move |_: &Network, _: &Device, _: &str| {
        during.network(&round);
        Ok(Set {
            sent: true,
            heard: true,
            line: String::new(),
        })
    };
    let acting = Acting::powering(Box::new(power));
    assert_eq!(
        answered(&served, &acting, &set_power("on")),
        json!({"done": true}),
        "the wake wasn't done"
    );
    assert_eq!(
        (served_tv(&served).power.as_deref(), served_tv(&served).apps),
        (Some("on"), found),
        "the act put back the TV it found over the round served since"
    );
}

/// The TV as the house `served` serves it now.
fn served_tv(served: &Served) -> Television {
    let house = served.house().expect("a round was served");
    let tv = house
        .devices
        .into_iter()
        .find_map(|device| device.television);
    tv.expect("the TV is served")
}

// An app opened or closed is served as the command answered it took it,
// on the TV as a round served while it ran read it, which found the TV
// silent and owning to two apps: the app the command named, even by a
// name the round's apps don't give it, on screen or taken off, the TV on
// and answering, and the round's apps standing. One refused serves
// nothing of its own.
#[test]
fn an_app_act_serves_the_app_the_command_took_over_a_round_served_while_it_ran() {
    let screen = |id: &str, name: &str| ScreenApp {
        id: id.to_owned(),
        name: name.to_owned(),
    };
    let (netflix, youtube) = (
        screen("3201907018807", "Netflix"),
        screen("111299001912", "YouTube"),
    );
    let mut round = powered_as(None, false);
    for device in &mut round.devices {
        if let Some(said) = device.television.as_mut() {
            said.apps = vec![netflix.clone(), youtube.clone()];
            said.app = Some(netflix.clone());
        }
    }
    let named_by_the_tv = screen("111299001912", "YouTube TV");
    for (open, took, now) in [
        (true, &named_by_the_tv, Some(named_by_the_tv.clone())),
        (false, &netflix, None),
    ] {
        let served = serving(Some(&powered_as(Some("on"), true)));
        let (during, mid_act, taken) = (Arc::clone(&served), round.clone(), took.clone());
        let apps = move |_: &Network, _: &Device, _: bool, _: &str| -> Result<ScreenApp, Refusal> {
            during.network(&mid_act);
            Ok(taken.clone())
        };
        let acting = Acting::opening(Box::new(apps));
        let asked = app(if open { "open" } else { "close" }, "youtube");
        assert_eq!(
            answered(&served, &acting, &asked),
            json!({"done": true}),
            "the {asked} wasn't done"
        );
        let said = served_tv(&served);
        assert_eq!(
            (said.app, said.power.as_deref(), said.answering),
            (now, Some("on"), true),
            "{asked} wasn't served as the command took it, or the TV wasn't said on and answering"
        );
        assert_eq!(
            said.apps,
            [netflix.clone(), youtube.clone()],
            "{asked} put back the TV it found over the round served since"
        );
    }
    let served = serving(Some(&powered_as(Some("on"), true)));
    let before = served_tv(&served);
    let refusing = |_: &Network, _: &Device, _: bool, _: &str| -> Result<ScreenApp, Refusal> {
        Err(("refused", "Living Room refused it".to_owned()))
    };
    let answer = answered(
        &served,
        &Acting::opening(Box::new(refusing)),
        &app("open", "youtube"),
    );
    assert_eq!(
        (answer["error"]["code"].clone(), served_tv(&served)),
        (json!("refused"), before),
        "a refused open wasn't answered as refused, or served something of its own"
    );
}

#[test]
fn a_devices_acts_take_turns_and_another_devices_dont_wait() {
    let acting = Acting::default();
    let thermostat = acting.of(THERMOSTAT);
    let _turn = thermostat.lock().expect("the thermostat's turn");
    assert!(
        acting.of(THERMOSTAT).try_lock().is_err(),
        "a second act of the thermostat didn't wait its turn"
    );
    assert!(
        acting.of(TELEVISION).try_lock().is_ok(),
        "the TV's act waited on the thermostat's"
    );
}

#[test]
fn a_waiting_act_sets_the_tvs_power_only_once_the_act_before_it_lets_go() {
    // The step asks the TV now and turns it either way, so what a second
    // standby must not do is ask while the first is still under way.
    let served = serving(Some(&golden()));
    let let_go = Arc::new(AtomicBool::new(false));
    let ran: Arc<Mutex<Vec<bool>>> = Arc::default();
    let (seen, kept) = (Arc::clone(&let_go), Arc::clone(&ran));
    let acting = Acting::powering(Box::new(move |_: &Network, _: &Device, _: &str| {
        kept.lock()
            .expect("the steps run")
            .push(seen.load(Ordering::SeqCst));
        Ok(Set {
            sent: true,
            heard: true,
            line: String::new(),
        })
    }));
    let television = acting.of(TELEVISION);
    let turn = television.lock().expect("the TV's turn");
    std::thread::scope(|scope| {
        let waiting = scope.spawn(|| answered(&served, &acting, &set_power("standby")));
        // Long enough for an act that didn't wait its turn to have run its
        // step; one slower than that only makes the case pass unproven.
        std::thread::sleep(std::time::Duration::from_millis(200));
        let_go.store(true, Ordering::SeqCst);
        drop(turn);
        assert_eq!(
            waiting.join().expect("the waiting act ended"),
            json!({"done": true}),
            "the waiting standby wasn't done"
        );
    });
    assert_eq!(
        *ran.lock().expect("the steps run"),
        [true],
        "the waiting standby's step ran while the act before it held the TV, or not once"
    );
}

/// The golden record with its TV in a standby it doesn't answer in, as a
/// round finds Joel's: no power, not answering and no app.
fn asleep() -> Network {
    let mut asleep = golden();
    for device in &mut asleep.devices {
        if let Some(said) = device.television.as_mut() {
            said.power = None;
            said.answering = false;
            said.app = None;
        }
    }
    asleep
}

#[test]
fn a_tv_woken_from_a_standby_it_doesnt_answer_in_is_served_as_its_row_drew_it() {
    let asleep = asleep();
    let served = serving(Some(&asleep));
    let words = Words::launchers();
    let keyed = |among: &[Value], wanted: &str| {
        among
            .iter()
            .find(|row| row["key"] == wanted)
            .cloned()
            .unwrap_or_else(|| panic!("no row is keyed {wanted}"))
    };
    let power = format!("row:home:{TELEVISION}:power");
    let drawn = keyed(&rows(&asleep, &words), &format!("{power}:on"))["acts"][0]["becomes"].clone();
    mended(&served, TELEVISION, |said| set_to(said, "on", Answer::As));
    let after = rows(&served.house().expect("a round was served"), &words);
    assert_eq!(
        keyed(&after, &power)["side"],
        drawn["side"],
        "the woken TV's power wasn't served as its row drew it"
    );
    let silent = words.said("home:television", "silent", &[]);
    assert!(
        !keyed(&after, &format!("row:home:{TELEVISION}"))["side"]
            .to_string()
            .contains(&silent),
        "the woken TV was still said not to answer"
    );
}
