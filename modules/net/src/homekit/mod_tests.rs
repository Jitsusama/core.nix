//! The command's own decisions: the code as typed, what a set point
//! writes, and what Joel is told once a thermostat answers, played over a
//! session against scripted answers sealed as an accessory seals them.

use std::io::Cursor;

use super::session::tests::{keys, mirrored};
use super::*;

#[test]
fn a_code_is_taken_as_typed_and_said_in_haps_form() {
    for typed in ["12345678", "123-45-678", "1234 5678", "1234-5678"] {
        assert_eq!(code(typed).as_deref(), Some("123-45-678"), "{typed}");
    }
    for typed in ["1234567", "123456789", "1234567a", ""] {
        assert_eq!(code(typed), None, "{typed}");
    }
}

#[test]
fn a_read_that_ran_out_is_said_as_the_wait_it_was() {
    assert_eq!(
        because(&io::Error::from(io::ErrorKind::WouldBlock)),
        "it didn't answer in time"
    );
    assert_eq!(
        because(&io::Error::new(
            io::ErrorKind::TimedOut,
            "its answer wasn't whole"
        )),
        "its answer wasn't whole",
        "a timeout with its own words keeps them"
    );
}

fn device(id: &str, name: &str) -> Device {
    serde_json::from_value(json!({
        "id": id,
        "name": name,
        "roles": ["client"],
        "source": "eero",
        "macs": ["02:00:00:00:a0:00"],
        "addresses": ["10.0.0.30"],
        "ports": [],
        "radios": [],
    }))
    .expect("a device")
}

#[test]
fn a_try_line_names_the_device_as_one_shell_word() {
    let device = device("mac:02:00:00:00:a0:00; rm -rf ~", "living room");
    assert_eq!(word_for(&device), "'mac:02:00:00:00:a0:00; rm -rf ~'");
}

#[test]
fn only_a_pairing_that_wont_open_as_one_is_offered_forgetting() {
    let device = device("mac:02:00:00:00:a0:00", "living-room");
    for why in [Unopened::Unsealed, Unopened::Unread] {
        assert_eq!(
            unopened_for(&device, &why).then.as_deref(),
            Some("net devices mac:02:00:00:00:a0:00 forget"),
            "a damaged pairing"
        );
    }
    assert_eq!(
        unopened_for(&device, &Unopened::Unserved).then,
        None,
        "one that can't be opened just now is still good"
    );
}

fn unreached() -> Unverified {
    Unverified::Unreached(Failure::new(
        Exit::Unavailable,
        "living-room can't be reached",
    ))
}

fn broke_off() -> Missed {
    Missed::Unreached(io::Error::from(io::ErrorKind::ConnectionReset))
}

#[test]
fn forget_takes_here_alone_after_it() {
    assert_eq!(here(&[]), Some(false), "plain forget asks the accessory");
    assert_eq!(
        here(&["here"]),
        Some(true),
        "forget here forgets here alone"
    );
    for words in [&["there"][..], &["here", "now"]] {
        assert_eq!(here(words), None, "forget took {words:?}");
    }
}

#[test]
fn forget_forgets_here_only_where_the_accessory_cant_still_hold_the_pairing() {
    let device = device("mac:02:00:00:00:a0:00", "living-room");
    let forgets = |asked, here| forgetting(&device, asked, here);
    assert_eq!(
        forgets(Ok(()), false).expect("it forgets"),
        Forgot::Both,
        "an accessory that forgot this machine isn't said to have kept it"
    );
    assert_eq!(
        forgets(Err(Unverified::Missed(Missed::Forgotten)), false).expect("it forgets here"),
        Forgot::Before,
        "one that proved itself and refused this machine holds nothing net can use"
    );
    for (unasked, what) in [
        (unreached(), "one that can't be reached"),
        (Unverified::Missed(broke_off()), "one that broke off"),
        (
            Unverified::Missed(Missed::Forged),
            "an impostor signing as another",
        ),
        (
            Unverified::Missed(Missed::Said(Missed::AUTHENTICATION)),
            "an impostor refusing before it proves itself",
        ),
        (
            Unverified::Removing(Missed::Said(Missed::AUTHENTICATION)),
            "one that proved itself and refused to forget",
        ),
        (
            Unverified::Removing(broke_off()),
            "one whose answer to forgetting was lost",
        ),
    ] {
        let kept = forgets(Err(unasked), false);
        assert!(kept.is_err(), "{what} made net forget: {kept:?}");
    }
    let here = forgets(Err(unreached()), true).expect("told to forget here");
    assert!(
        matches!(&here, Forgot::Here(why) if why.contains("can't be reached")),
        "forget here says why the accessory didn't forget: {here:?}"
    );
}

#[test]
fn a_kept_pairing_says_by_its_exit_and_its_offer_what_kept_it() {
    let device = device("mac:02:00:00:00:a0:00", "living-room");
    let here = Some("net devices mac:02:00:00:00:a0:00 forget here");
    let again = Some("net devices mac:02:00:00:00:a0:00 forget");
    for (unasked, exit, offered, what) in [
        (unreached(), Exit::Unavailable, here, "unreached"),
        (
            Unverified::Missed(broke_off()),
            Exit::TryAgain,
            here,
            "broke off",
        ),
        (
            Unverified::Missed(Missed::Forged),
            Exit::Refused,
            None,
            "forged",
        ),
        (
            Unverified::Missed(Missed::Unlike("its answer isn't TLV8")),
            Exit::Refused,
            None,
            "unlike HAP",
        ),
        (
            Unverified::Missed(Missed::Said(Missed::BUSY)),
            Exit::TryAgain,
            again,
            "busy",
        ),
        (
            Unverified::Removing(broke_off()),
            Exit::TryAgain,
            again,
            "answer lost",
        ),
        (
            Unverified::Removing(Missed::Said(Missed::AUTHENTICATION)),
            Exit::Refused,
            here,
            "refused to forget",
        ),
    ] {
        let kept = kept_because(&device, unasked);
        assert_eq!(
            (kept.exit, kept.then.as_deref()),
            (exit, offered),
            "{what} exits or offers otherwise: {kept}"
        );
        assert!(
            kept.to_string().contains("so its pairing is kept"),
            "{what} doesn't say the pairing is kept: {kept}"
        );
    }
}

#[test]
fn a_pairing_is_removed_inside_the_session() {
    let removed = tlv::Items::new().with(tlv::kind::STATE, &[2]).bytes();
    let mut answer = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/pairing+tlv8\r\n\
         Content-Length: {}\r\n\r\n",
        removed.len()
    )
    .into_bytes();
    answer.extend(removed);
    let mut session = scripted(&[answer]);
    let controller = Controller::new(&SystemRandom::new()).expect("a controller");
    pairing::remove(&mut session, &controller).expect("removed");
    let heard = session.heard();
    assert!(
        heard.starts_with("POST /pairings HTTP/1.1\r\n"),
        "remove-pairing went sealed to /pairings: {heard}"
    );
    assert!(
        heard.contains(&controller.id),
        "it named this machine to forget: {heard}"
    );
}

#[test]
fn a_set_point_must_be_one_a_home_is_kept_at() {
    assert!(
        matches!(asked(&["heat", "21"]), Ok(Asked::Heat(21.0))),
        "21 is taken"
    );
    assert!(
        matches!(asked(&["cool", "24.5°C"]), Ok(Asked::Cool(24.5))),
        "°C is fine"
    );
    for word in ["70", "-3", "warm"] {
        assert!(asked(&["heat", word]).is_err(), "{word} is refused");
    }
    assert!(
        matches!(asked(&["mode", "Auto"]), Ok(Asked::Mode(Mode::Auto))),
        "a mode"
    );
    assert!(asked(&["mode", "eco"]).is_err(), "no such mode");
    assert!(asked(&["fan", "on"]).is_err(), "no such ask");
}

fn set(mode: Mode) -> Thermostat {
    let at = |iid| Some(At { aid: 1, iid });
    Thermostat {
        name: None,
        temperature_c: Some(20.0),
        humidity: None,
        running: None,
        mode: Some(mode),
        target_c: Some(20.0),
        heat_below_c: Some(19.0),
        cool_above_c: Some(25.0),
        fahrenheit: None,
        sensors: Vec::new(),
        writes: thermostat::Writes {
            mode: at(18),
            target: at(20),
            heat_below: at(23),
            cool_above: at(22),
        },
    }
}

/// `writes` as instance ids and values, to compare whole.
fn written(thermostat: &Thermostat, asked: &Asked) -> Option<Vec<(u64, Value)>> {
    writes(thermostat, asked).map(|writes| {
        writes
            .into_iter()
            .map(|(at, value)| (at.iid, value))
            .collect()
    })
}

#[test]
fn a_set_point_goes_to_the_target_too_only_in_its_own_mode() {
    let (heat, cool) = (json!(21.0), json!(24.0));
    for (mode, asked, wanted, case) in [
        (
            Mode::Heat,
            Asked::Heat(21.0),
            vec![(23, heat.clone()), (20, heat.clone())],
            "heat in heat",
        ),
        (
            Mode::Auto,
            Asked::Heat(21.0),
            vec![(23, heat.clone())],
            "heat in auto",
        ),
        (
            Mode::Cool,
            Asked::Heat(21.0),
            vec![(23, heat.clone())],
            "heat in cool",
        ),
        (
            Mode::Off,
            Asked::Heat(21.0),
            vec![(23, heat)],
            "heat while off",
        ),
        (
            Mode::Cool,
            Asked::Cool(24.0),
            vec![(22, cool.clone()), (20, cool.clone())],
            "cool in cool",
        ),
        (
            Mode::Auto,
            Asked::Cool(24.0),
            vec![(22, cool.clone())],
            "cool in auto",
        ),
        (
            Mode::Heat,
            Asked::Cool(24.0),
            vec![(22, cool)],
            "cool in heat",
        ),
        (
            Mode::Heat,
            Asked::Mode(Mode::Off),
            vec![(18, json!(0))],
            "a mode",
        ),
    ] {
        assert_eq!(written(&set(mode), &asked), Some(wanted), "{case}");
    }
    assert_eq!(
        written(&set(Mode::Auto), &Asked::Read),
        Some(Vec::new()),
        "a read"
    );
}

#[test]
fn a_set_point_goes_where_the_thermostat_offers_one() {
    let mut no_range = set(Mode::Heat);
    no_range.writes.heat_below = None;
    assert_eq!(
        written(&no_range, &Asked::Heat(21.0)),
        Some(vec![(20, json!(21.0))]),
        "heating with no range: its target alone"
    );
    no_range.mode = Some(Mode::Auto);
    assert_eq!(
        written(&no_range, &Asked::Heat(21.0)),
        None,
        "in auto with no range, nowhere"
    );
    let mut no_mode = set(Mode::Heat);
    no_mode.writes.mode = None;
    assert_eq!(
        written(&no_mode, &Asked::Mode(Mode::Cool)),
        None,
        "no mode to write"
    );
}

/// The thermostat's `/accessories`, in `mode`, holding to `target`, with
/// its auto range only where `ranged`.
fn accessories(mode: Mode, target: f64, ranged: bool) -> String {
    let mut characteristics = vec![
        json!({"iid": 17, "type": "0F", "value": 0}),
        json!({"iid": 18, "type": "33", "value": mode.value()}),
        json!({"iid": 19, "type": "11", "value": 20.5}),
        json!({"iid": 20, "type": "35", "value": target}),
    ];
    if ranged {
        characteristics.push(json!({"iid": 22, "type": "0D", "value": 25.0}));
        characteristics.push(json!({"iid": 23, "type": "12", "value": 19.0}));
    }
    json!({"accessories": [{"aid": 1, "services": [
        {"iid": 16, "type": "4A", "characteristics": characteristics}
    ]}]})
    .to_string()
}

fn http(status: &str, body: &str) -> Vec<u8> {
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/hap+json\r\nContent-Length: {}\r\n\r\n\
         {body}",
        body.len()
    )
    .into_bytes()
}

/// A connection that answers what's scripted, and keeps what net sends.
struct Scripted {
    answers: Cursor<Vec<u8>>,
    sent: Vec<u8>,
}

impl Read for Scripted {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.answers.read(buffer)
    }
}

impl Write for Scripted {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.sent.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A session whose accessory answers `responses` in turn.
fn scripted(responses: &[Vec<u8>]) -> Session<Scripted> {
    let mut accessory = Session::new(Cursor::new(Vec::new()), mirrored());
    for response in responses {
        accessory.send(response).expect("sealed");
    }
    let mut answers = accessory.into_stream();
    answers.set_position(0);
    Session::new(
        Scripted {
            answers,
            sent: Vec::new(),
        },
        keys(),
    )
}

impl Session<Scripted> {
    /// What net sent, opened as the accessory reads it.
    fn heard(self) -> String {
        let mut accessory = Session::new(Cursor::new(self.into_stream().sent), mirrored());
        let mut plain = Vec::new();
        loop {
            let frame = accessory.receive().expect("a frame");
            if frame.is_empty() {
                break;
            }
            plain.extend(frame);
        }
        String::from_utf8(plain).expect("text")
    }
}

#[test]
fn a_set_point_is_written_and_what_it_holds_after_is_said() {
    let mut session = scripted(&[
        http("200 OK", &accessories(Mode::Heat, 20.0, true)),
        http("204 No Content", ""),
        http("200 OK", &accessories(Mode::Heat, 21.0, true)),
    ]);
    let now = told("hall", &mut session, &Asked::Heat(21.0)).expect("told");
    assert_eq!(now.target_c, Some(21.0), "what it says after the write");
    let heard = session.heard();
    assert_eq!(
        heard.matches("GET /accessories").count(),
        2,
        "read, then read again: {heard}"
    );
    assert!(
        heard.contains(
            r#"{"characteristics":[{"aid":1,"iid":23,"value":21.0},{"aid":1,"iid":20,"value":21.0}]}"#
        ),
        "its range's low end and its target: {heard}"
    );
}

#[test]
fn a_refused_change_says_what_the_thermostat_holds_now() {
    let mut session = scripted(&[
        http("200 OK", &accessories(Mode::Heat, 20.0, true)),
        http(
            "207 Multi-Status",
            r#"{"characteristics":[{"aid":1,"iid":20,"status":-70404}]}"#,
        ),
        http("200 OK", &accessories(Mode::Heat, 20.0, true)),
    ]);
    let failure = told("hall", &mut session, &Asked::Heat(21.0)).expect_err("refused");
    assert_eq!(failure.exit, Exit::Refused, "{failure}");
    assert_eq!(
        failure.why.as_deref(),
        Some("it answered HTTP 207; it says now: Heating to 20.0°C."),
        "{failure}"
    );
}

#[test]
fn what_offers_nothing_to_write_is_refused_before_anything_is_sent() {
    let mut session = scripted(&[http("200 OK", &accessories(Mode::Auto, 20.0, false))]);
    let failure = told("hall", &mut session, &Asked::Heat(21.0)).expect_err("nowhere to write");
    assert_eq!(failure.exit, Exit::Usage, "{failure}");
    let heard = session.heard();
    assert!(!heard.contains("PUT"), "nothing was written: {heard}");
}

#[test]
fn an_answer_that_isnt_a_thermostat_is_said_as_such() {
    let mut session = scripted(&[http("200 OK", "not json")]);
    let failure = told("hall", &mut session, &Asked::Read).expect_err("not a thermostat");
    assert_eq!(
        (failure.exit, failure.what.as_str()),
        (Exit::Usage, "hall isn't a thermostat")
    );
}

#[test]
fn the_view_says_what_its_doing_and_set_to() {
    let device = device("mac:02:00:00:00:a0:00", "living-room");
    let mut auto = set(Mode::Auto);
    auto.humidity = Some(38.0);
    auto.running = Some(thermostat::Running::Idle);
    auto.sensors.push(thermostat::Sensor {
        name: "Bedroom".to_owned(),
        temperature_c: Some(18.9),
        occupied: Some(false),
    });
    assert_eq!(
        view(&device, &auto),
        "living-room\n  It's 20.0°C, 38% humidity, idle.\n  Auto: heats below 19.0°C, \
         cools above 25.0°C.\n  Bedroom: 18.9°C, empty\n",
        "its temperature, its range, and each room's sensor"
    );
}

#[test]
fn names_the_accessory_gives_reach_the_terminal_as_plain_words() {
    // The escape is built rather than spelled, since commands-agree reads
    // a spelled one in the source as net drawing its own colours.
    let escape = char::from(0x1b);
    let device = device("mac:02:00:00:00:a0:00", &format!("living{escape}[2Jroom"));
    let mut heating = set(Mode::Heat);
    heating.sensors.push(thermostat::Sensor {
        name: "Bed\nroom".to_owned(),
        temperature_c: None,
        occupied: None,
    });
    let view = view(&device, &heating);
    assert!(
        !view.contains(escape),
        "no escape reaches the terminal: {view:?}"
    );
    assert!(
        view.contains("  Bed room: unknown\n"),
        "a sensor's name is one line: {view:?}"
    );
}
