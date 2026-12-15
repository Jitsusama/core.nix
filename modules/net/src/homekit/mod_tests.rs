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

/// A made-up accessory, which forget's tests (`forget_tests.rs`) name
/// too.
pub(super) fn device(id: &str, name: &str) -> Device {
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
            Some("home devices mac:02:00:00:00:a0:00 forget"),
            "a damaged pairing"
        );
    }
    assert_eq!(
        unopened_for(&device, &Unopened::Unserved).then,
        None,
        "one that can't be opened just now is still good"
    );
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
fn an_http_refusal_inside_the_session_is_the_accessorys_own_answer() {
    let mut session = scripted(&[http("470 Connection Authorization Required", "")]);
    let controller = Controller::new(&SystemRandom::new()).expect("a controller");
    let refused = pairing::remove(&mut session, &controller);
    assert!(
        matches!(&refused, Err(Missed::Answered { path, status: 470 }) if path == "/pairings"),
        "a sealed refusal isn't read as the accessory's: {refused:?}"
    );
}

/// HAP's state 2 with `error`, as an accessory answers a step it
/// refuses, as the text `http` carries.
fn refusing(error: u8) -> String {
    String::from_utf8(
        tlv::Items::new()
            .with(tlv::kind::STATE, &[2])
            .with(tlv::kind::ERROR, &[error])
            .bytes(),
    )
    .expect("a TLV of small numbers is text")
}

#[test]
fn a_refusals_body_is_read_for_haps_error_inside_the_session_and_in_the_clear() {
    let controller = Controller::new(&SystemRandom::new()).expect("a controller");
    let sealed = refusing(Missed::AUTHENTICATION);
    let mut session = scripted(&[http("470 Connection Authorization Required", &sealed)]);
    assert_eq!(
        pairing::remove(&mut session, &controller).map_err(|why| format!("{why:?}")),
        Err(format!("{:?}", Missed::Said(Missed::AUTHENTICATION))),
        "a sealed refusal's body isn't read for its error"
    );
    let mut stream = Scripted {
        answers: Cursor::new(http("400 Bad Request", &refusing(Missed::BUSY))),
        sent: Vec::new(),
    };
    let clear = pairing::remove(&mut Plain(&mut stream, Duration::from_secs(1)), &controller);
    assert_eq!(
        clear.map_err(|why| format!("{why:?}")),
        Err(format!("{:?}", Missed::Said(Missed::BUSY))),
        "a refusal's body in the clear isn't read for its error"
    );
}

#[test]
fn an_http_refusal_in_the_clear_is_the_accessorys_answer() {
    let mut stream = Scripted {
        answers: Cursor::new(http("429 Too Many Requests", "")),
        sent: Vec::new(),
    };
    let controller = Controller::new(&SystemRandom::new()).expect("a controller");
    let refused = pairing::remove(&mut Plain(&mut stream, Duration::from_secs(1)), &controller);
    assert!(
        matches!(&refused, Err(why @ Missed::Answered { status: 429, .. }) if why.passing()),
        "a refusal in the clear isn't read as the accessory putting it off: {refused:?}"
    );
}

#[test]
fn an_answer_that_isnt_http_is_a_broken_connection_not_a_refusal() {
    // Something at the address that doesn't speak HTTP, or a status
    // that isn't three digits from 100, reads as a break, so the pairing
    // is kept and the ask may be made again. 600 to 999 are refusals,
    // in the next case.
    for answer in [
        b"SSH-2.0-OpenSSH\r\n\r\n".to_vec(),
        b"HTTP/1.1 abc\r\n\r\n".to_vec(),
        b"HTTP/1.1 99\r\n\r\n".to_vec(),
        b"HTTP/1.1 +99\r\n\r\n".to_vec(),
        b"HTTP/1.1 099\r\n\r\n".to_vec(),
        b"HTTP/1.1 007\r\n\r\n".to_vec(),
        b"HTTP/1.1 000\r\n\r\n".to_vec(),
        b"HTTP/1.1 1000\r\n\r\n".to_vec(),
        b"HTTP/1.1 65535\r\n\r\n".to_vec(),
        b"HTTP/1.1 99999\r\n\r\n".to_vec(),
        b"ICY 200 OK\r\n\r\n".to_vec(),
        b"EVENT/1.0 200 OK\r\n\r\n".to_vec(),
        // A version without its number, a line opening blank, HTTP in
        // lower case, and a status after a lone CR or LF, which ends a
        // line to some readers, are no status line either.
        b"HTTP/ 200\r\n\r\n".to_vec(),
        b"HTTP/x 200\r\n\r\n".to_vec(),
        b" HTTP/1.1 200 OK\r\n\r\n".to_vec(),
        b"http/1.1 200 OK\r\n\r\n".to_vec(),
        b"HTTP/1.1\n200\r\n\r\n".to_vec(),
        b"HTTP/1.1\r200\r\n\r\n".to_vec(),
        b"HTTP/1.1\x0c200\r\n\r\n".to_vec(),
    ] {
        let shown = String::from_utf8_lossy(&answer).into_owned();
        let mut stream = Scripted {
            answers: Cursor::new(answer),
            sent: Vec::new(),
        };
        let controller = Controller::new(&SystemRandom::new()).expect("a controller");
        let missed = pairing::remove(&mut Plain(&mut stream, Duration::from_secs(1)), &controller);
        assert!(
            matches!(
                &missed,
                Err(Missed::Unreached(error)) if error.kind() == io::ErrorKind::InvalidData
            ),
            "{shown:?} reads as {missed:?}"
        );
    }
}

#[test]
fn any_three_digit_status_from_100_is_an_answer_even_past_http_s_own() {
    for status in [100, 600, 999] {
        let mut stream = Scripted {
            answers: Cursor::new(http(&format!("{status} Odd"), "")),
            sent: Vec::new(),
        };
        let controller = Controller::new(&SystemRandom::new()).expect("a controller");
        let refused = pairing::remove(&mut Plain(&mut stream, Duration::from_secs(1)), &controller);
        assert!(
            matches!(
                &refused,
                Err(why @ Missed::Answered { status: got, .. }) if *got == status && !why.passing()
            ),
            "HTTP {status} isn't read as an answer refusing: {refused:?}"
        );
    }
}

#[test]
fn an_http_answer_is_said_with_its_path_and_put_off_only_where_a_second_ask_may_land() {
    let refused = |status| format!("hall refused /pair-verify, answering HTTP {status}");
    let put_off = |status| format!("hall put off answering /pair-verify, with HTTP {status}");
    for (status, exit, what) in [
        (404, Exit::Refused, refused(404)),
        (470, Exit::Refused, refused(470)),
        (499, Exit::Refused, refused(499)),
        (429, Exit::TryAgain, put_off(429)),
        (500, Exit::TryAgain, put_off(500)),
        (501, Exit::TryAgain, put_off(501)),
        (503, Exit::TryAgain, put_off(503)),
        (599, Exit::TryAgain, put_off(599)),
        (600, Exit::Refused, refused(600)),
    ] {
        let answered = Missed::Answered {
            path: "/pair-verify".to_owned(),
            status,
        };
        let said = missed("hall", answered);
        assert_eq!((said.exit, said.what), (exit, what), "HTTP {status}");
    }
}

#[test]
fn pair_says_a_refused_code_as_one_and_other_misses_as_what_answered_said() {
    let wrong = unpaired("hall", Missed::Said(Missed::AUTHENTICATION));
    assert_eq!(
        (wrong.exit, wrong.what.as_str()),
        (
            Exit::Refused,
            "hall refused the code: it isn't the one on its screen"
        ),
        "a wrong code isn't said as one"
    );
    let busy = unpaired("hall", Missed::Said(Missed::BUSY));
    assert_eq!(
        (busy.exit, busy.what.as_str()),
        (
            Exit::TryAgain,
            "hall is pairing with something else just now"
        ),
        "pair says busy otherwise than as a put-off"
    );
    let spent = unpaired("hall", Missed::Said(Missed::MAX_TRIES));
    assert_eq!(
        (spent.exit, spent.what.as_str()),
        (
            Exit::Refused,
            "what answered at hall's address says it takes no more tries"
        ),
        "pair says too many tries as one to ask again"
    );
    for (code, what) in [
        (
            Missed::UNAVAILABLE,
            "says it's paired with another HomeKit home",
        ),
        (
            Missed::MAX_PEERS,
            "says it holds as many pairings as it takes",
        ),
    ] {
        let said = unpaired("hall", Missed::Said(code));
        assert_eq!(
            (said.exit, said.what),
            (
                Exit::Refused,
                format!("what answered at hall's address {what}")
            ),
            "pair says HomeKit's error {code} as the accessory's own word, before anything \
             proved itself"
        );
    }
}

#[test]
fn pair_goes_on_only_where_the_advert_says_it_takes_a_pairing_and_says_why_not_as_its_word() {
    assert!(
        open("hall", Pairable::Open).is_ok(),
        "an advert open to pairing was turned away"
    );
    let closed_now = open("hall", Pairable::Closed).expect_err("refused");
    assert_eq!(
        (closed_now.exit, closed_now.what.as_str()),
        (Exit::Refused, "hall's advert says it takes no pairing now"),
        "an advert saying sf=0 isn't said as the advert's word"
    );
    let why = closed_now.why.as_deref().unwrap_or_default();
    assert!(
        why.contains("with this machine before") && why.ends_with("on its own screen first"),
        "an advert closed to pairing doesn't say where it's opened again: {why:?}"
    );
    assert!(
        !why.contains("another HomeKit home"),
        "an advert closed to pairing names a home as all that could hold it: {why:?}"
    );
    // Flags that aren't there, or aren't a byte in digits, say so at
    // every ask, so asking again won't help; a TXT that never came may
    // come at the next.
    for (said, because) in [
        (
            Pairable::Unsaid,
            "its TXT carries no status flags, which a HomeKit accessory's does",
        ),
        (
            Pairable::Unread,
            "its status flags aren't a number from 0 to 255 written in digits",
        ),
    ] {
        let refused = open("hall", said).expect_err("refused");
        assert_eq!(
            (
                refused.exit,
                refused.what.as_str(),
                refused.why.as_deref().unwrap_or_default()
            ),
            (
                Exit::Refused,
                "hall's advert doesn't say whether it takes a pairing",
                because
            ),
            "an advert read as {said:?} is said otherwise"
        );
    }
    // Each is the advert's word, never hedged as what answered, which
    // HAP's errors are.
    for said in [
        Pairable::Closed,
        Pairable::Unsaid,
        Pairable::Unread,
        Pairable::Untold,
    ] {
        let why = open("hall", said).expect_err("not open").to_string();
        assert!(
            !why.contains("what answered"),
            "an advert {said:?} is said as what answered: {why:?}"
        );
    }
    let untold = open("hall", Pairable::Untold).expect_err("put off");
    assert_eq!(
        (
            untold.exit,
            untold.what.as_str(),
            untold.why.as_deref().unwrap_or_default()
        ),
        (
            Exit::TryAgain,
            "hall's advert didn't say whether it takes a pairing now",
            "its TXT didn't come though net asked for it; if it keeps on, \
             restarting the accessory has it advertise afresh"
        ),
        "an advert whose TXT never came is said otherwise, or without a way out"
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
pub(super) struct Scripted {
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
pub(super) fn scripted(responses: &[Vec<u8>]) -> Session<Scripted> {
    over(sealed(responses))
}

/// The bytes on the wire of an accessory answering `responses` in turn,
/// sealed in the session's frames.
pub(super) fn sealed(responses: &[Vec<u8>]) -> Cursor<Vec<u8>> {
    let mut accessory = Session::new(Cursor::new(Vec::new()), mirrored());
    for response in responses {
        accessory.send(response).expect("sealed");
    }
    let mut answers = accessory.into_stream();
    answers.set_position(0);
    answers
}

/// A session over the wire `answers`.
pub(super) fn over(answers: Cursor<Vec<u8>>) -> Session<Scripted> {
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
