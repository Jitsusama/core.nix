//! The tests of the asks Home's rows send back: which are changes or
//! presses, and what one is answered where nothing can be changed, over
//! the golden house as the daemon serves it. None reaches a device: what's
//! asked of a TV that would is refused first, and a thermostat's change
//! out of its bounds is refused before its pairing is opened.

use super::*;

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
        (press("pause"), pressed("pause")),
        (app("open", "3201907018807"), opened("3201907018807", true)),
        (app("close", "111299001912"), opened("111299001912", false)),
        // An id a URL's path wouldn't carry as it is reaches no TV.
        (app("open", "../apps"), None),
        (app("open", ""), None),
        // A key no row presses, the power key above all, is no ask of a
        // row's: power is set, as on or standby.
        (press("power"), None),
        (press("up"), None),
        (press(""), None),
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

#[test]
fn a_tv_in_standby_already_is_left_as_it_is() {
    let mut house = golden();
    for device in &mut house.devices {
        if let Some(television) = device.television.as_mut() {
            television.power = Some("standby".into());
        }
    }
    let served = serving(Some(&house));
    // Pressed, its power key would turn it on, which no case may do.
    assert_eq!(
        answered(&served, &Acting::default(), &set_power("standby")),
        json!({"done": true}),
        "a TV already in standby wasn't left as it is"
    );
}

#[test]
fn a_rows_power_runs_the_power_line_but_a_standby_the_act_before_left() {
    let mut house = golden();
    let television = house
        .devices
        .iter_mut()
        .find(|device| device.id == TELEVISION)
        .expect("the golden record holds its TV");
    let mut runs = |power: Option<&str>| {
        if let Some(said) = television.television.as_mut() {
            said.power = power.map(str::to_owned);
        }
        ["on", "standby"].map(|to| power_line(television, to).map(|line| line.join(" ")))
    };
    let line = |to: &str| Some(format!("devices {TELEVISION} power {to}"));
    // What the record last said is never what presses the key: the line
    // asks the TV now. Only a standby the act before left holds it back.
    assert_eq!(
        runs(Some("on")),
        [line("on"), line("standby")],
        "a TV the record says is on didn't run the power line as asked"
    );
    assert_eq!(
        runs(None),
        [line("on"), line("standby")],
        "a TV the record says nothing of didn't run the power line as asked"
    );
    assert_eq!(
        runs(Some("standby")),
        [line("on"), None],
        "a TV left in standby wasn't left alone, or wasn't woken"
    );
}

#[test]
fn what_the_power_line_sent_and_heard_is_read_from_its_answer_alone() {
    let answer = |sent: bool, heard: bool| {
        json!({
            "schema": "net.powered/1", "device": TELEVISION, "power": "on",
            "sent": sent, "heard": heard,
        })
        .to_string()
    };
    // A wake sent to a TV with no address to hear it at is sent, not heard.
    for (was_sent, was_heard, read) in [
        (true, true, Some(true)),
        (true, false, Some(false)),
        (false, false, None),
    ] {
        assert_eq!(
            sent(&answer(was_sent, was_heard)),
            Ok(read),
            "sent {was_sent} and heard {was_heard} weren't read from the power line's answer"
        );
    }
    let unread = Err((
        "failed",
        "net couldn't read what its power line said".to_owned(),
    ));
    for said in [
        String::new(),
        "Living Room went to standby.\n".to_owned(),
        json!({"schema": "net.woken/1", "sent": true}).to_string(),
        json!({"schema": "net.powered/1"}).to_string(),
        json!({"schema": "net.powered/1", "sent": true}).to_string(),
    ] {
        assert_eq!(
            sent(&said),
            unread,
            "{said:?} was read as the power line's answer"
        );
    }
}

/// The TV's power set to `to`.
fn set_power(to: &str) -> Value {
    json!({
        "ask": "home", "do": "set", "device": TELEVISION, "control": "power", "to": to,
    })
}

#[test]
fn each_value_a_row_offers_is_an_ask_the_daemon_reads() {
    // The TV holds apps.txt's browser, the id with dots in it that an app
    // row's ask must carry, and has it on screen, so it closes too.
    let mut house = golden();
    for device in &mut house.devices {
        if let Some(television) = device.television.as_mut() {
            television.apps = vec![ScreenApp {
                id: "org.tizen.browser".to_owned(),
                name: "Internet".to_owned(),
            }];
            television.app = television.apps.first().cloned();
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
    for act in ["open", "close"] {
        assert!(
            asks.iter().any(|ask| ask["do"] == act),
            "no row offers an app's {act}: {asks:#?}"
        );
    }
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
    // Each from the TV showing Netflix: an app it has is named as its
    // apps name it, one it doesn't by its id, and a close of an app
    // that isn't on screen leaves the one that is.
    for (asked, open, now) in [
        ("111299001912", true, Some(youtube)),
        ("99", true, Some(app("99", "99"))),
        ("3201907018807", false, None),
        ("111299001912", false, Some(netflix.clone())),
    ] {
        let mut said = television.clone();
        said.app = Some(netflix.clone());
        shown(&mut said, asked, open);
        assert_eq!(
            said.app, now,
            "opening ({open}) {asked} left the wrong app on screen"
        );
    }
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
fn a_waiting_act_decides_on_the_house_the_act_before_it_left() {
    let served = serving(Some(&golden()));
    let acting = Acting::default();
    let television = acting.of(TELEVISION);
    let turn = television.lock().expect("the TV's turn");
    std::thread::scope(|scope| {
        let waiting = scope.spawn(|| answered(&served, &acting, &set_power("standby")));
        // Long enough for the act to start and wait its turn.
        std::thread::sleep(std::time::Duration::from_millis(200));
        let before = served.house().expect("a round was served");
        let on = before
            .devices
            .iter()
            .find(|device| device.id == TELEVISION)
            .expect("the golden record holds its TV");
        mended(&served, on, |said| set_to(said, "standby", true));
        drop(turn);
        // Decided on the house from before the mend, the act would press
        // the power key, which turns the TV on and which no case may do.
        assert_eq!(
            waiting.join().expect("the waiting act ended"),
            json!({"done": true}),
            "a waiting standby didn't find the TV as the act before it left it"
        );
    });
}

#[test]
fn a_tv_woken_from_a_standby_it_doesnt_answer_in_is_served_as_its_row_drew_it() {
    let mut asleep = golden();
    for device in &mut asleep.devices {
        if let Some(said) = device.television.as_mut() {
            said.power = None;
            said.answering = false;
            said.app = None;
        }
    }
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
    let woken = asleep
        .devices
        .iter()
        .find(|device| device.id == TELEVISION)
        .expect("the golden record holds its TV");
    mended(&served, woken, |said| set_to(said, "on", true));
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
    // Sent a wake nobody heard, it stays as silent as the round found it.
    let served = serving(Some(&asleep));
    mended(&served, woken, |said| set_to(said, "on", false));
    let unheard = rows(&served.house().expect("a round was served"), &words);
    assert!(
        keyed(&unheard, &format!("row:home:{TELEVISION}"))["side"]
            .to_string()
            .contains(&silent),
        "a TV sent a wake nobody heard was said to answer"
    );
}
