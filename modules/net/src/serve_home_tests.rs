//! The tests of Home as the daemon serves it: its rows as records of their
//! own kind, kept in their order across rounds and heard only by a watch
//! that names them, none without the launcher's words, and what a done
//! act changed served at once, over a round's reading taken before it.

use super::*;

use daemon_serve::asks::Ask;

use crate::homekit::thermostat::{self, Mode, Running, Sensor, Writes};
use crate::model::{Lock, Role, ScreenApp, Thermostat};

const THERMOSTAT: &str = "mac:02:00:00:00:00:0d";

/// When the golden record read its thermostat.
const READ_AT: u64 = 1_794_702_033;

/// The golden record, its thermostat heating to 22°C and its TV on.
fn golden() -> Network {
    serde_json::from_str(include_str!("../tests/network.json")).expect("the record reads")
}

/// The daemon's serving, in the launcher's words or none.
fn serving(words: Option<Words>) -> Arc<Served> {
    Served::new(Shared::new(DOMAIN, Box::new(|_: &Value| None)), words)
}

/// Every record served now.
fn served_now(served: &Served) -> Vec<Value> {
    let held = served.held.lock().unwrap_or_else(PoisonError::into_inner);
    held.whole()
}

/// The served row of `key`.
fn row_of(records: &[Value], key: &str) -> Value {
    records
        .iter()
        .find(|record| record["key"] == key)
        .unwrap_or_else(|| panic!("no record is keyed {key}"))["row"]
        .clone()
}

/// The thermostat as `HomeKit` would say it just after its heat was set
/// to `heat` at `read_at`.
fn heat_set(heat: f64, read_at: u64) -> Reading {
    let thermostat = thermostat::Thermostat {
        name: Some("thermostat 1".to_owned()),
        temperature_c: Some(21.9),
        humidity: Some(47.0),
        running: Some(Running::Heating),
        mode: Some(Mode::Heat),
        target_c: Some(heat),
        heat_below_c: Some(20.0),
        cool_above_c: Some(25.0),
        fahrenheit: Some(false),
        sensors: vec![Sensor {
            name: "Bedroom".to_owned(),
            temperature_c: Some(20.5),
            occupied: Some(false),
        }],
        writes: Writes::default(),
    };
    Reading {
        thermostat,
        read_at,
    }
}

#[test]
fn homes_rows_are_records_of_their_own_kind_kept_in_order_across_rounds() {
    let served = serving(Some(Words::launchers()));
    served
        .held
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .uplink = Some(json!({"key": "uplink", "kind": "uplink"}));
    served.network(&golden());
    let first = served_now(&served);
    let rows: Vec<&Value> = first
        .iter()
        .filter(|record| record["kind"] == "row")
        .collect();
    assert!(
        rows.len() > 20,
        "too few of Home's rows were served: {rows:#?}"
    );
    for record in &rows {
        let key = record["key"].as_str().unwrap_or_default();
        assert!(
            key.starts_with("row:home:") && record["row"]["place"] == "home",
            "a row wasn't keyed and placed in Home: {record}"
        );
    }
    assert_eq!(
        first.last().map(|record| &record["key"]),
        Some(&json!("uplink")),
        "the uplink's record didn't come last, after Home's rows"
    );
    served.network(&golden());
    let order = |records: &[Value]| -> Vec<(Value, Value)> {
        records
            .iter()
            .filter(|record| record["kind"] == "row")
            .map(|record| (record["key"].clone(), record["row"]["order"].clone()))
            .collect()
    };
    assert_eq!(
        order(&served_now(&served)),
        order(&first),
        "a second round moved Home's rows"
    );
}

#[test]
fn a_watch_naming_no_kind_hears_no_row_and_no_words_serves_none() {
    let Ask::Watch { kinds, .. } = DOMAIN.ask(r#"{"id":1,"ask":"watch"}"#) else {
        panic!("a watch of every kind wasn't read as a watch");
    };
    assert!(
        !kinds.iter().any(|kind| kind == "row"),
        "a watch naming no kind would hear Home's rows: {kinds:?}"
    );
    let served = serving(None);
    served.network(&golden());
    assert!(
        served_now(&served)
            .iter()
            .all(|record| record["kind"] != "row"),
        "rows were served without the launcher's words"
    );
}

#[test]
fn a_done_change_is_served_as_its_row_drew_it_until_a_later_round_reads_it() {
    let served = serving(Some(Words::launchers()));
    served.network(&golden());
    let heat = format!("row:home:{THERMOSTAT}:heat");
    let drawn = row_of(&served_now(&served), &format!("{heat}:21.5"))["acts"][0]["becomes"].clone();
    served.mended(
        THERMOSTAT,
        Mend::Thermostat(Box::new(heat_set(21.5, READ_AT + 10))),
    );
    let mended = row_of(&served_now(&served), &heat);
    assert_eq!(
        (&mended["key"], &mended["side"]),
        (&drawn["key"], &drawn["side"]),
        "the heat row wasn't served as the level's act drew it"
    );
    served.network(&golden());
    assert_eq!(
        row_of(&served_now(&served), &heat)["side"],
        drawn["side"],
        "a round that read before the change served the old heat again"
    );
    served.network(&later());
    assert_eq!(
        row_of(&served_now(&served), &heat)["side"],
        json!([{"said": "23.0 °C"}]),
        "a round that read after the change wasn't served"
    );
    let held = served.held.lock().unwrap_or_else(PoisonError::into_inner);
    assert!(held.set.is_empty(), "the change was kept past a later read");
}

/// The golden record with each of its thermostats as `change` leaves it,
/// or taken away where it gives none back, its device then the plain
/// client eero lists, since only a thermostat heard gives it the role.
fn golden_with(change: impl Fn(Thermostat) -> Option<Thermostat>) -> Network {
    let mut network = golden();
    for device in &mut network.devices {
        let Some(said) = device.thermostat.take() else {
            continue;
        };
        device.thermostat = change(said);
        if device.thermostat.is_none() {
            device.roles = vec![Role::Client];
        }
    }
    network
}

/// The golden record as a round says it once its thermostat was read at
/// 23 °C after every change, at `READ_AT` + 20.
fn later() -> Network {
    golden_with(|said| {
        Some(Thermostat {
            read_at: Some(READ_AT + 20),
            target_c: Some(23.0),
            ..said
        })
    })
}

/// The golden record as a round says it when its thermostat stays silent,
/// carrying the last reading it had, from before any act.
fn silent() -> Network {
    golden_with(|said| {
        Some(Thermostat {
            answering: false,
            ..said
        })
    })
}

/// The golden record as rounds list no thermostat device: one that
/// couldn't read eero's record, listing only the modem and the switch, and
/// one where eero lists the thermostat off the network.
fn unlisted() -> [Network; 2] {
    let [mut unread, mut away] = [golden(), golden()];
    unread
        .devices
        .retain(|device| device.source != crate::sources::eero::NAME);
    away.devices.retain(|device| device.id != THERMOSTAT);
    let listed = |round: &Network| round.devices.iter().any(|device| device.id == THERMOSTAT);
    assert!(
        !unread.devices.is_empty() && away.devices.len() > unread.devices.len(),
        "an unread round lists its modem and switch, and one off the network its other devices"
    );
    assert!(
        !listed(&unread) && !listed(&away),
        "a round said to list no thermostat lists it"
    );
    [unread, away]
}

/// Whether the served thermostat answers, and the heat it's said to hold.
fn thermostat_now(served: &Served) -> Option<(bool, Option<f64>)> {
    served
        .house()
        .and_then(|now| {
            now.devices
                .into_iter()
                .find(|device| device.id == THERMOSTAT)
        })
        .and_then(|device| device.thermostat)
        .map(|said| (said.answering, said.target_c))
}

#[test]
fn a_change_is_kept_over_a_round_in_its_own_second() {
    let served = serving(Some(Words::launchers()));
    served.network(&golden());
    // A tie only while the golden record read its thermostat at READ_AT.
    assert_eq!(
        served.house().and_then(|house| {
            let mut devices = house.devices.into_iter();
            devices.find_map(|device| device.thermostat?.read_at)
        }),
        Some(READ_AT),
        "the golden record no longer reads its thermostat at READ_AT"
    );
    served.mended(
        THERMOSTAT,
        Mend::Thermostat(Box::new(heat_set(21.5, READ_AT))),
    );
    served.network(&golden());
    assert_eq!(
        thermostat_now(&served),
        Some((true, Some(21.5))),
        "a round in the change's own second served the old heat"
    );
}

#[test]
fn a_change_is_kept_said_not_answering_while_the_thermostat_stays_silent() {
    let served = serving(Some(Words::launchers()));
    served.network(&golden());
    served.mended(
        THERMOSTAT,
        Mend::Thermostat(Box::new(heat_set(21.5, READ_AT + 10))),
    );
    for round in ["first", "second"] {
        served.network(&silent());
        assert_eq!(
            thermostat_now(&served),
            Some((false, Some(21.5))),
            "the {round} silent round wasn't said, or lost the change"
        );
    }
}

#[test]
fn a_change_says_a_silent_thermostat_answers_at_once() {
    let served = serving(Some(Words::launchers()));
    served.network(&silent());
    served.mended(
        THERMOSTAT,
        Mend::Thermostat(Box::new(heat_set(21.5, READ_AT + 10))),
    );
    assert_eq!(
        thermostat_now(&served),
        Some((true, Some(21.5))),
        "a thermostat that just answered a change was still said silent"
    );
}

#[test]
fn a_change_is_kept_through_a_round_that_lists_no_such_device() {
    for round in unlisted() {
        let served = serving(Some(Words::launchers()));
        served.network(&golden());
        served.mended(
            THERMOSTAT,
            Mend::Thermostat(Box::new(heat_set(21.5, READ_AT + 10))),
        );
        served.network(&round);
        served.network(&silent());
        assert_eq!(
            thermostat_now(&served),
            Some((false, Some(21.5))),
            "a round that didn't list the thermostat lost the change"
        );
    }
}

// The act's write can take seconds, so a round that lists no thermostat
// may be served while it runs: the change it ends with is kept for the
// next round that lists the thermostat, not lost, and judged there as any
// other: given up on a later read, or on a pairing forgotten meanwhile.
#[test]
fn a_change_done_while_no_such_device_is_listed_is_kept_for_its_return() {
    for round in unlisted() {
        let kept = || {
            let served = serving(Some(Words::launchers()));
            served.network(&round);
            served.mended(
                THERMOSTAT,
                Mend::Thermostat(Box::new(heat_set(21.5, READ_AT + 10))),
            );
            served
        };
        let served = kept();
        let meanwhile = thermostat_now(&served);
        served.network(&silent());
        let back = thermostat_now(&served);
        served.network(&later());
        let read = thermostat_now(&served);
        let held = served
            .held
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .set
            .len();
        let served = kept();
        served.network(&golden_with(|_| None));
        let forgotten = thermostat_now(&served);
        served.network(&golden());
        assert_eq!(
            (
                meanwhile,
                back,
                read,
                held,
                forgotten,
                thermostat_now(&served)
            ),
            (
                None,
                Some((false, Some(21.5))),
                Some((true, Some(23.0))),
                0,
                None,
                Some((true, Some(22.0)))
            ),
            "a change done while the thermostat went unlisted was served unlisted, lost, held \
             over a later read, or kept past a forget"
        );
    }
}

#[test]
fn a_change_is_given_up_once_its_thermostat_is_forgotten() {
    let served = serving(Some(Words::launchers()));
    served.network(&golden());
    served.mended(
        THERMOSTAT,
        Mend::Thermostat(Box::new(heat_set(21.5, READ_AT + 10))),
    );
    served.network(&golden_with(|_| None));
    assert_eq!(
        thermostat_now(&served),
        None,
        "a thermostat no longer paired was put back"
    );
    served.network(&golden());
    assert_eq!(
        thermostat_now(&served),
        Some((true, Some(22.0))),
        "a change given up came back with its pairing"
    );
}

#[test]
fn a_change_done_after_its_pairing_was_forgotten_puts_no_thermostat_back() {
    let served = serving(Some(Words::launchers()));
    served.network(&golden_with(|_| None));
    served.mended(
        THERMOSTAT,
        Mend::Thermostat(Box::new(heat_set(21.5, READ_AT + 10))),
    );
    assert_eq!(
        thermostat_now(&served),
        None,
        "an act that finished after a forget put the thermostat back"
    );
    served.network(&golden());
    assert_eq!(
        thermostat_now(&served),
        Some((true, Some(22.0))),
        "an act on a forgotten pairing was kept for when it's paired again"
    );
}

#[test]
fn a_done_tv_change_is_served_at_once() {
    let served = serving(Some(Words::launchers()));
    let house = golden();
    served.network(&house);
    let television = house
        .devices
        .iter()
        .find(|device| device.television.is_some())
        .expect("the golden record holds a TV");
    served.mended(&television.id, Mend::Television(Box::new(to_standby)));
    let power = television_now(&served, &television.id).and_then(|said| said.power);
    assert_eq!(
        power.as_deref(),
        Some("standby"),
        "the TV wasn't served in standby"
    );
}

#[test]
fn a_tv_change_keeps_what_a_round_served_while_its_act_ran() {
    let served = serving(Some(Words::launchers()));
    served.network(&golden());
    // The minute's round lands while the act runs, and finds an app on
    // screen the house the act began on didn't hold.
    let mut round = golden();
    let id = with_television(&mut round, |said| {
        said.app = Some(ScreenApp {
            id: "111299001912".to_owned(),
            name: "YouTube".to_owned(),
        });
    });
    served.network(&round);
    served.mended(&id, Mend::Television(Box::new(to_standby)));
    let now = television_now(&served, &id).expect("the TV is served");
    assert_eq!(
        (now.power.as_deref(), now.app.map(|app| app.name)),
        (Some("standby"), Some("YouTube".to_owned())),
        "the act's change put back the house it began on over the round since"
    );
}

#[test]
fn a_tv_change_done_after_a_round_lost_its_tv_puts_no_tv_back() {
    let served = serving(Some(Words::launchers()));
    served.network(&golden());
    let mut round = golden();
    let id = with_television(&mut round, |_| {});
    for device in &mut round.devices {
        device.television = None;
    }
    served.network(&round);
    served.mended(&id, Mend::Television(Box::new(to_standby)));
    assert!(
        television_now(&served, &id).is_none(),
        "an act that finished after a round lost the TV put it back"
    );
}

// A round asks its TVs as it begins and is served once every read is in,
// so an act can end between: each figure the act changed stands over that
// round alone, and an act ended before a round asked keeps nothing over
// it. The TV is asleep and silent, and the act opens an app on it.
#[test]
fn a_tv_change_stands_over_the_one_round_that_asked_its_tvs_before_the_act_ended() {
    let served = serving(Some(Words::launchers()));
    let mut asleep = golden();
    let id = with_television(&mut asleep, |said| {
        said.power = Some("standby".to_owned());
        said.answering = false;
    });
    served.network(&asleep);
    let figures = |served: &Served| {
        let now = television_now(served, &id).expect("the TV is served");
        (now.power, now.answering, now.app.map(|app| app.name))
    };
    let asked = Instant::now();
    served.mended(&id, Mend::Television(Box::new(to_youtube)));
    let mut said = Vec::new();
    served.round(&asleep, asked);
    said.push(figures(&served));
    served.round(&asleep, asked);
    said.push(figures(&served));
    served.mended(&id, Mend::Television(Box::new(to_youtube)));
    served.round(&asleep, Instant::now());
    said.push(figures(&served));
    let opened = (Some("on".to_owned()), true, Some("YouTube".to_owned()));
    let read = (Some("standby".to_owned()), false, None);
    assert_eq!(
        said,
        [opened, read.clone(), read],
        "a round asked before the act put back a figure it changed, a second round still had \
         the act laid over it, or a round asked after the act didn't end its hold"
    );
}

// A round that couldn't read eero's record lists no TV, and an act ended
// while it read puts none back. A change that vouched for nothing is
// served, but keeps nothing over a round.
#[test]
fn a_tv_change_puts_no_tv_back_and_one_vouching_for_nothing_holds_nothing() {
    let served = serving(Some(Words::launchers()));
    served.network(&golden());
    let asked = Instant::now();
    let mut lost = golden();
    let id = with_television(&mut lost, |_| {});
    lost.devices.retain(|device| device.id != id);
    served.mended(&id, Mend::Television(Box::new(to_standby)));
    served.round(&lost, asked);
    let gone = television_now(&served, &id).is_none();
    let served = serving(Some(Words::launchers()));
    served.network(&golden());
    let unvouched = |said: &mut Television| {
        said.power = Some("standby".to_owned());
        Vouched::default()
    };
    served.mended(&id, Mend::Television(Box::new(unvouched)));
    let power = |served: &Served| television_now(served, &id).and_then(|said| said.power);
    let changed = power(&served);
    served.round(&golden(), asked);
    assert_eq!(
        (gone, changed.as_deref(), power(&served).as_deref()),
        (true, Some("standby"), Some("on")),
        "a round without the TV had it put back, or a change that vouched for nothing wasn't \
         served, or was held over a round"
    );
}

// A round asked before the acts ended still heard what they didn't vouch
// for later than the house they were made on: a wake keeps the app such a
// round heard, and a second act keeps what the first vouched for.
#[test]
fn a_tv_change_holds_only_what_its_acts_vouched_for() {
    let served = serving(Some(Words::launchers()));
    served.network(&golden());
    let asked = Instant::now();
    let id = with_television(&mut golden(), |_| {});
    let woken = |said: &mut Television| powered_to(said, "on");
    served.mended(&id, Mend::Television(Box::new(woken)));
    let unanswered = |said: &mut Television| {
        said.answering = false;
        Vouched {
            answering: true,
            ..Vouched::default()
        }
    };
    served.mended(&id, Mend::Television(Box::new(unanswered)));
    let mut round = golden();
    with_television(&mut round, |said| {
        said.power = Some("standby".to_owned());
        said.app = Some(youtube());
    });
    served.round(&round, asked);
    let now = television_now(&served, &id).expect("the TV is served");
    assert_eq!(
        (
            now.power.as_deref(),
            now.answering,
            now.app.map(|app| app.name)
        ),
        (Some("on"), false, Some("YouTube".to_owned())),
        "an act held a figure it didn't vouch for over a round, or a later act dropped an \
         earlier one's"
    );
}

// Each figure is held from the act that last vouched for it: an app an
// open vouched for isn't laid over a round that asked the TV after the
// open, though a wake that says nothing of the app ends after that round
// asked. The round heard Netflix, put on by the TV's own remote.
#[test]
fn a_later_act_carries_no_earlier_acts_word_over_a_round_asked_between() {
    let served = serving(Some(Words::launchers()));
    served.network(&golden());
    let id = with_television(&mut golden(), |_| {});
    served.mended(&id, Mend::Television(Box::new(to_youtube)));
    let asked = Instant::now();
    let woken = |said: &mut Television| powered_to(said, "on");
    served.mended(&id, Mend::Television(Box::new(woken)));
    let mut round = golden();
    with_television(&mut round, |said| {
        said.power = Some("standby".to_owned());
        said.app = Some(ScreenApp {
            id: "3201907018807".to_owned(),
            name: "Netflix".to_owned(),
        });
    });
    served.round(&round, asked);
    let now = television_now(&served, &id).expect("the TV is served");
    assert_eq!(
        (now.power.as_deref(), now.app.map(|app| app.name)),
        (Some("on"), Some("Netflix".to_owned())),
        "a wake carried an earlier open's app over a round that asked the TV after the open, or \
         didn't hold its own power"
    );
}

// A standby takes the TV's apps away with its app, so a round that asked
// it while it was on, and heard its apps, offers none to open on a TV
// served in standby.
#[test]
fn a_tv_standby_holds_the_apps_it_took_away() {
    let served = serving(Some(Words::launchers()));
    served.network(&golden());
    let asked = Instant::now();
    let id = with_television(&mut golden(), |_| {});
    let standing = |said: &mut Television| {
        said.power = Some("standby".to_owned());
        said.app = None;
        said.apps.clear();
        Vouched {
            power: true,
            app: true,
            apps: true,
            ..Vouched::default()
        }
    };
    served.mended(&id, Mend::Television(Box::new(standing)));
    let mut round = golden();
    with_television(&mut round, |said| {
        said.app = Some(youtube());
        said.apps = vec![youtube()];
    });
    served.round(&round, asked);
    let now = television_now(&served, &id).expect("the TV is served");
    assert_eq!(
        (now.power.as_deref(), now.app.is_some(), now.apps.len()),
        (Some("standby"), false, 0),
        "a standby left the apps a round heard before it on a TV served in standby"
    );
}

// An act that finds the TV as a stale house served it still holds what it
// heard: a TV served on that went to standby by its own remote, woken, is
// served on over the round that asked it before the wake, and as the next
// round heard it after.
#[test]
fn a_tv_act_holds_what_it_vouched_for_though_the_house_said_it_already() {
    let served = serving(Some(Words::launchers()));
    let mut on = golden();
    let id = with_television(&mut on, |said| said.power = Some("on".to_owned()));
    served.network(&on);
    let mut asleep = on.clone();
    with_television(&mut asleep, |said| said.power = Some("standby".to_owned()));
    let woken = |said: &mut Television| powered_to(said, "on");
    let mut said = Vec::new();
    for before in [true, false] {
        let earlier = Instant::now();
        served.mended(&id, Mend::Television(Box::new(woken)));
        let asked = if before { earlier } else { Instant::now() };
        served.round(&asleep, asked);
        said.push(television_now(&served, &id).and_then(|now| now.power));
    }
    assert_eq!(
        said,
        [Some("on".to_owned()), Some("standby".to_owned())],
        "a wake of a TV the house already said was on held nothing over a round asked before \
         it, or held past one asked after"
    );
}

/// A TV's figures once its power was set to standby.
fn to_standby(said: &mut Television) -> Vouched {
    powered_to(said, "standby")
}

/// A TV's figures once its power was set `to`, vouching for that alone,
/// so each figure's hold is seen apart; Home's own power set vouches for
/// more, as its own cases pin.
fn powered_to(said: &mut Television, to: &str) -> Vouched {
    said.power = Some(to.to_owned());
    Vouched {
        power: true,
        ..Vouched::default()
    }
}

/// A TV's figures once `YouTube` was opened on it.
fn to_youtube(said: &mut Television) -> Vouched {
    said.power = Some("on".to_owned());
    said.answering = true;
    said.app = Some(youtube());
    Vouched {
        power: true,
        answering: true,
        app: true,
        apps: false,
    }
}

/// The TV's `YouTube`, as it names the app.
fn youtube() -> ScreenApp {
    ScreenApp {
        id: "111299001912".to_owned(),
        name: "YouTube".to_owned(),
    }
}

/// The id of `network`'s TV, its figures changed by `change`.
fn with_television(network: &mut Network, change: impl FnOnce(&mut Television)) -> String {
    let device = network
        .devices
        .iter_mut()
        .find(|device| device.television.is_some())
        .expect("the golden record holds a TV");
    change(device.television.as_mut().expect("its figures"));
    device.id.clone()
}

/// The TV `id` as served now, where it's served.
/// The made-up house's one lock, read a minute before the golden
/// record's thermostat, its bolt `bolt`.
fn front_door(bolt: &str) -> Lock {
    Lock {
        id: "mac:02:00:00:00:00:0a".to_owned(),
        name: "Front Door".to_owned(),
        answering: true,
        read_at: Some(READ_AT - 60),
        bolt: Some(bolt.to_owned()),
        battery: Some("high".to_owned()),
        mode: Some("normal".to_owned()),
        muted: Some(false),
        auto_lock_s: None,
        reason: None,
    }
}

/// The golden record with its front door locked.
fn locked() -> Network {
    Network {
        locks: vec![front_door("locked")],
        ..golden()
    }
}

/// The bolt served now of the lock `id`, as its record tells it.
fn bolt_now(served: &Served, id: &str) -> Option<Value> {
    let key = format!("lock:{id}");
    let records = served_now(served);
    let record = records.iter().find(|record| record["key"] == key.as_str());
    record.map(|record| record["bolt"].clone())
}

#[test]
fn a_lock_as_its_act_left_it_is_served_at_once_by_the_id_the_house_knows() {
    let served = serving(Some(Words::launchers()));
    served.network(&locked());
    let id = "mac:02:00:00:00:00:0a";
    let kept = Lock {
        id: "mac:02:00:00:00:00:0A".to_owned(),
        read_at: Some(READ_AT),
        ..front_door("unlocked")
    };
    served.mended(id, Mend::Lock(Box::new(kept)));
    assert_eq!(
        bolt_now(&served, id),
        Some(json!("unlocked")),
        "the lock wasn't served as its act left it, by the id the house knows it by"
    );
    served.network(&locked());
    assert_eq!(
        bolt_now(&served, id),
        Some(json!("locked")),
        "a lock's act was held over a round, which reads its file anew"
    );
}

#[test]
fn a_lock_the_house_no_longer_holds_isnt_put_back() {
    let served = serving(Some(Words::launchers()));
    served.network(&golden());
    let id = "mac:02:00:00:00:00:0a";
    served.mended(id, Mend::Lock(Box::new(front_door("unlocked"))));
    assert_eq!(
        bolt_now(&served, id),
        None,
        "a lock the house doesn't hold was served"
    );
}

fn television_now(served: &Served, id: &str) -> Option<Television> {
    served
        .house()
        .and_then(|now| now.devices.into_iter().find(|device| device.id == id))
        .and_then(|device| device.television)
}

/// The house page's made-up house (home-site/tests/house.json) holds its
/// thermostat, its TV, its printer, its console away and its locks as net
/// tells them: each read into net's own and told again is as written, so a
/// field net doesn't serve, or says otherwise, fails here rather than on
/// the page live.
#[test]
fn the_house_pages_made_up_devices_are_told_as_net_tells_them() {
    let page: Value = serde_json::from_str(include_str!("../home-site/tests/house.json"))
        .expect("the page's house reads");
    let mut blocks = 0;
    let devices = page["devices"].as_array().expect("its devices");
    let others = page["others"].as_array().expect("its printer and box");
    for device in devices.iter().chain(others) {
        if let Some(said) = device.get("thermostat") {
            let parsed: crate::model::Thermostat =
                serde_json::from_value(said.clone()).expect("net reads the thermostat");
            assert_eq!(&json!(parsed), said, "net tells the thermostat otherwise");
            blocks += 1;
        }
        if let Some(said) = device.get("television") {
            let parsed: Television =
                serde_json::from_value(said.clone()).expect("net reads the TV");
            assert_eq!(&json!(parsed), said, "net tells the TV otherwise");
            blocks += 1;
        }
        if let Some(said) = device.get("printer") {
            let parsed: crate::model::Printer =
                serde_json::from_value(said.clone()).expect("net reads the printer");
            assert_eq!(&json!(parsed), said, "net tells the printer otherwise");
            blocks += 1;
        }
    }
    assert_eq!(
        blocks, 3,
        "the page's house holds a thermostat, a TV and a printer"
    );
    let locks = page["locks"].as_array().expect("its locks");
    assert!(!locks.is_empty(), "the page's house holds no lock");
    for written in locks {
        let parsed: Lock = serde_json::from_value(written.clone()).expect("net reads the lock");
        let key = written["key"].as_str().expect("its key");
        assert_eq!(
            &record("lock", key, &parsed),
            written,
            "net tells it otherwise"
        );
    }
    for written in page["away"].as_array().expect("its consoles away") {
        let parsed: crate::model::Offline =
            serde_json::from_value(written.clone()).expect("net reads the console away");
        let key = written["key"].as_str().expect("its key");
        assert_eq!(
            &record("away", key, &parsed),
            written,
            "net tells it otherwise"
        );
    }
}
