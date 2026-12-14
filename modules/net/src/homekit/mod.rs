//! `HomeKit` accessories on the home network, paired with this machine
//! directly rather than through an Apple home: the ecobee thermostat first.
//!
//! - `discover`: where an accessory listens, asked of it over mDNS.
//! - `tlv`, `srp`, `pairing`: pair-setup once, with the code on its screen,
//!   and pair-verify at each connection.
//! - `kept`: the pairing, sealed for this account.
//! - `http`, `session`: HTTP inside the encrypted session.
//! - `thermostat`: what a thermostat says, and how it's told.
//! - `heard`: what the daemon reads of each paired one each minute.
//!
//! An accessory takes one pairing at a time from a controller outside an
//! Apple home, so pairing here needs it disconnected from any home first;
//! its own app, which goes through its maker's servers, is untouched.

pub mod discover;
pub mod heard;
pub mod http;
pub mod kept;
pub mod pairing;
pub mod session;
pub mod srp;
pub mod thermostat;
pub mod tlv;

use std::fmt::Write as _;
use std::io::{self, Read, Write};
use std::net::{IpAddr, SocketAddr, TcpStream};
use std::time::Duration;

use ring::rand::SystemRandom;
use serde_json::{Value, json};
use terminal_kit::{Context, Exit, Failure};

use crate::model::Device;
use crate::television::kept::Unopened;
use kept::Pairing;
use pairing::{Controller, Exchange, Missed};
use session::Session;
use thermostat::{At, Mode, Thermostat};

/// How long an accessory has to take the connection and answer each ask:
/// an ecobee answers in well under a second, and pair-setup's SRP step,
/// worked on its small processor, in a few.
const ANSWERED: Duration = Duration::from_secs(20);

/// The connection before verify: HTTP in the clear, as pairing is.
struct Plain<'a>(&'a mut TcpStream);

impl Exchange for Plain<'_> {
    fn post(&mut self, path: &str, body: &[u8]) -> io::Result<Vec<u8>> {
        let request = http::request("POST", path, Some("application/pairing+tlv8"), body);
        self.0.write_all(&request)?;
        let stream = &mut *self.0;
        let response = http::response(|| {
            let mut buffer = vec![0; 4096];
            let read = stream.read(&mut buffer)?;
            buffer.truncate(read);
            Ok(buffer)
        })?;
        if response.status != 200 {
            return Err(io::Error::other(format!(
                "it answered {path} with HTTP {}",
                response.status
            )));
        }
        Ok(response.body)
    }
}

/// The setup code in HAP's form, `123-45-678`, from its eight digits as
/// typed, with or without dashes or spaces; none for anything else.
pub fn code(typed: &str) -> Option<String> {
    let digits: String = typed.chars().filter(|c| !matches!(c, '-' | ' ')).collect();
    (digits.len() == 8 && digits.chars().all(|c| c.is_ascii_digit()))
        .then(|| format!("{}-{}-{}", &digits[..3], &digits[3..5], &digits[5..]))
}

/// The accessory's address now, from eero.
fn address(device: &Device) -> Result<IpAddr, Failure> {
    device
        .addresses
        .iter()
        .find_map(|address| address.parse::<IpAddr>().ok().filter(IpAddr::is_ipv4))
        .ok_or_else(|| {
            Failure::new(
                Exit::Unavailable,
                format!("eero gives {} no address now", device.name),
            )
        })
}

fn mac(device: &Device) -> Result<&str, Failure> {
    device.macs.first().map(String::as_str).ok_or_else(|| {
        Failure::new(
            Exit::Unavailable,
            format!("eero gives {} no hardware address", device.name),
        )
    })
}

/// Where the accessory listens now, refused where it says nothing.
fn advertised(name: &str, address: IpAddr) -> Result<discover::Advertised, Failure> {
    discover::ask(address).map_err(|error| {
        Failure::new(
            Exit::Unavailable,
            format!("{name} didn't answer as a HomeKit accessory"),
        )
        .because(error.to_string())
    })
}

/// Why an exchange failed, said for Joel: a read's deadline passing as
/// the wait it was, rather than the system's "resource temporarily
/// unavailable".
fn because(error: &io::Error) -> String {
    match error.kind() {
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut if error.get_ref().is_none() => {
            format!("it didn't answer within {} seconds", ANSWERED.as_secs())
        }
        _ => error.to_string(),
    }
}

/// The device as a try line names it: by its id, which `views::find`
/// takes first, made a single word for the shell.
fn word_for(device: &Device) -> String {
    terminal_kit::failure::shell_word(&device.id).into_owned()
}

fn connected(name: &str, address: IpAddr, port: u16) -> Result<TcpStream, Failure> {
    let unreached = |error: io::Error| {
        Failure::new(Exit::Unavailable, format!("{name} can't be reached")).because(because(&error))
    };
    let stream =
        TcpStream::connect_timeout(&SocketAddr::new(address, port), ANSWERED).map_err(unreached)?;
    stream.set_read_timeout(Some(ANSWERED)).map_err(unreached)?;
    stream
        .set_write_timeout(Some(ANSWERED))
        .map_err(unreached)?;
    Ok(stream)
}

/// Why a pairing exchange with the accessory `name` didn't end, said for
/// Joel.
fn missed(name: &str, missed: Missed) -> Failure {
    match missed {
        Missed::Unreached(error) => {
            Failure::new(Exit::TryAgain, format!("{name} broke off")).because(because(&error))
        }
        Missed::Said(Missed::AUTHENTICATION) => Failure::new(
            Exit::Refused,
            format!("{name} refused: the code isn't its own, or it no longer knows this machine"),
        ),
        Missed::Said(Missed::UNAVAILABLE) => Failure::new(
            Exit::Refused,
            format!("{name} is paired with another HomeKit home"),
        )
        .because("an accessory takes one; disconnect it from HomeKit on its own screen first"),
        Missed::Said(Missed::MAX_PEERS) => Failure::new(
            Exit::Refused,
            format!("{name} holds as many pairings as it takes"),
        )
        .because("disconnect it from HomeKit on its own screen to clear them"),
        Missed::Said(Missed::MAX_TRIES | Missed::BACKOFF) => Failure::new(
            Exit::TryAgain,
            format!("{name} has had too many tries, and waits before taking another"),
        ),
        Missed::Said(Missed::BUSY) => Failure::new(
            Exit::TryAgain,
            format!("{name} is pairing with something else just now"),
        ),
        Missed::Said(code) => Failure::new(
            Exit::Refused,
            format!("{name} refused, with HomeKit's error {code}"),
        ),
        Missed::Unlike(why) => Failure::new(
            Exit::Failed,
            format!("{name} doesn't speak HomeKit as net does"),
        )
        .because(why),
        Missed::Forged => Failure::new(
            Exit::Refused,
            format!("what answered at {name}'s address isn't the accessory it says it is"),
        ),
        Missed::Unrandom | Missed::Unkept => Failure::new(
            Exit::Failed,
            format!("net couldn't make or open its HomeKit key for {name}"),
        ),
    }
}

fn unopened(name: &str, why: &Unopened) -> Failure {
    let because = match why {
        Unopened::Unseen(error) | Unopened::Unrun(error) => error.to_string(),
        Unopened::Unserved => {
            "systemd-creds can't open anything for this account now; a fenced session may be \
             kept from it"
                .to_owned()
        }
        Unopened::Unsealed => "it was sealed elsewhere, or it's damaged".to_owned(),
        Unopened::Unread => "it doesn't hold a pairing".to_owned(),
    };
    Failure::new(
        Exit::Failed,
        format!("net couldn't open its pairing with {name}"),
    )
    .because(because)
}

fn said(context: &Context, answer: &Value, line: &str) -> Result<(), Failure> {
    let written = if context.format().is_json() {
        context.answer(answer)
    } else {
        context.say(line)
    };
    written.map_err(|error| {
        Failure::new(Exit::Failed, "net couldn't write its answer").because(error.to_string())
    })
}

/// `net devices NAME pair CODE`: pairs this machine with the accessory by
/// the code on its screen, and keeps the pairing.
pub fn pair(context: &Context, device: &Device, typed: &str) -> Result<(), Failure> {
    let code = code(typed).ok_or_else(|| {
        Failure::new(Exit::Usage, "a HomeKit code is eight digits")
            .because("it shows on the accessory's own screen, or its label, as 123-45-678")
    })?;
    let mac = mac(device)?;
    if kept::open(mac)
        .map_err(|why| unopened(&device.name, &why))?
        .is_some()
    {
        return Err(Failure::new(
            Exit::Usage,
            format!("{} is already paired with this machine", device.name),
        ));
    }
    kept::can_keep(mac).map_err(|error| {
        Failure::new(
            Exit::Failed,
            format!(
                "net can't keep a pairing with {} here, so it didn't pair",
                device.name
            ),
        )
        .because(error.to_string())
    })?;
    let address = address(device)?;
    let advertised = advertised(&device.name, address)?;
    if !advertised.pairable {
        return Err(missed(&device.name, Missed::Said(Missed::UNAVAILABLE)));
    }
    let random = SystemRandom::new();
    let controller = Controller::new(&random).map_err(|why| missed(&device.name, why))?;
    let mut stream = connected(&device.name, address, advertised.port)?;
    let waiting = context.wait(&format!("pairing with {}", device.name)).ok();
    let paired = pairing::setup(&mut Plain(&mut stream), &code, &controller, &random);
    let accessory = match paired {
        Ok(accessory) => accessory,
        Err(why) => {
            let failure = missed(&device.name, why);
            if let Some(waiting) = waiting {
                let _ = waiting.failed(&format!("{} didn't pair", device.name));
            }
            return Err(failure);
        }
    };
    if let Some(waiting) = waiting {
        let _ = waiting.done(&format!("{} paired", device.name));
    }
    let pairing = Pairing {
        controller,
        accessory,
    };
    kept::keep(mac, &pairing).map_err(|error| {
        Failure::new(
            Exit::Failed,
            format!("{} paired, but net couldn't keep the pairing", device.name),
        )
        .because(format!(
            "{error}; the accessory now holds a pairing net can't use, so disconnect it from \
             HomeKit on its screen before pairing again"
        ))
    })?;
    said(
        context,
        &json!({"schema": "net.paired/1", "device": device.id, "accessory": pairing.accessory.id}),
        &format!("Paired with {}.\n", device.name),
    )
}

/// A verified session with the paired accessory `device`.
fn session(device: &Device) -> Result<Session<TcpStream>, Failure> {
    let mac = mac(device)?;
    let pairing = kept::open(mac)
        .map_err(|why| unopened(&device.name, &why))?
        .ok_or_else(|| {
            Failure::new(
                Exit::Usage,
                format!("{} isn't paired with this machine", device.name),
            )
            .try_this(format!("net devices {} pair <code>", word_for(device)))
        })?;
    verified(&device.name, &pairing, address(device)?)
}

/// A verified session with the accessory `name` at `address`, by
/// `pairing`.
fn verified(name: &str, pairing: &Pairing, address: IpAddr) -> Result<Session<TcpStream>, Failure> {
    let advertised = advertised(name, address)?;
    let mut stream = connected(name, address, advertised.port)?;
    let keys = pairing::verify(
        &mut Plain(&mut stream),
        &pairing.controller,
        &pairing.accessory,
        &SystemRandom::new(),
    )
    .map_err(|why| missed(name, why))?;
    Ok(Session::new(stream, keys))
}

fn broke(name: &str, error: &io::Error) -> Failure {
    Failure::new(Exit::TryAgain, format!("{name} broke off")).because(because(error))
}

/// The thermostat the accessory `name` says it is now, over `session`.
fn read(name: &str, session: &mut Session<TcpStream>) -> Result<Thermostat, Failure> {
    let response = session
        .ask("GET", "/accessories", None)
        .map_err(|error| broke(name, &error))?;
    if response.status != 200 {
        return Err(Failure::new(
            Exit::Unavailable,
            format!(
                "{name} answered its accessory list with HTTP {}",
                response.status
            ),
        ));
    }
    serde_json::from_slice(&response.body)
        .ok()
        .as_ref()
        .and_then(thermostat::read)
        .ok_or_else(|| Failure::new(Exit::Usage, format!("{name} isn't a thermostat")))
}

/// The lowest and highest set point taken, in °C: wider than any home
/// is kept, so only a slip of the keys is refused before the accessory.
const COLDEST: f64 = 5.0;
const HOTTEST: f64 = 35.0;

/// What `net devices NAME thermostat [...]` asks: to read it, or to set
/// its mode or one of its set points.
enum Asked {
    Read,
    Mode(Mode),
    Heat(f64),
    Cool(f64),
}

fn asked(words: &[&str]) -> Result<Asked, Failure> {
    let degrees = |word: &str| {
        word.trim_end_matches("°C")
            .trim_end_matches('C')
            .parse::<f64>()
            .ok()
            .filter(|degrees| (COLDEST..=HOTTEST).contains(degrees))
            .ok_or_else(|| {
                Failure::new(
                    Exit::Usage,
                    format!("a set point is degrees Celsius from {COLDEST} to {HOTTEST}"),
                )
            })
    };
    match words {
        [] => Ok(Asked::Read),
        ["mode", word] => Mode::from_word(word).map(Asked::Mode).ok_or_else(|| {
            Failure::new(Exit::Usage, format!("a thermostat has no mode {word}"))
                .because("its modes are off, heat, cool and auto")
        }),
        ["heat", word] => degrees(word).map(Asked::Heat),
        ["cool", word] => degrees(word).map(Asked::Cool),
        _ => Err(
            Failure::new(Exit::Usage, "a thermostat takes mode, heat or cool")
                .try_this("net devices <name> thermostat heat 21"),
        ),
    }
}

/// The writes `asked` makes of `thermostat`: a heat or cool point goes to
/// its auto range's own end, and to its one target too where the mode is
/// that one, so the thermostat holds to it now.
fn writes(thermostat: &Thermostat, asked: &Asked) -> Vec<(Option<At>, Value)> {
    let at = thermostat.writes;
    match *asked {
        Asked::Read => Vec::new(),
        Asked::Mode(mode) => vec![(at.mode, json!(mode.value()))],
        Asked::Heat(degrees) => {
            let mut out = vec![(at.heat_below, json!(degrees))];
            if thermostat.mode == Some(Mode::Heat) {
                out.push((at.target, json!(degrees)));
            }
            out
        }
        Asked::Cool(degrees) => {
            let mut out = vec![(at.cool_above, json!(degrees))];
            if thermostat.mode == Some(Mode::Cool) {
                out.push((at.target, json!(degrees)));
            }
            out
        }
    }
}

/// `net devices NAME thermostat [mode M | heat °C | cool °C]`.
pub fn thermostat(context: &Context, device: &Device, words: &[&str]) -> Result<(), Failure> {
    let asked = asked(words)?;
    let mut session = session(device)?;
    let mut now = read(&device.name, &mut session)?;
    let writes = writes(&now, &asked);
    if !writes.is_empty() {
        let values: Option<Vec<(At, Value)>> = writes
            .into_iter()
            .map(|(at, value)| at.map(|at| (at, value)))
            .collect();
        let values = values.ok_or_else(|| {
            Failure::new(
                Exit::Usage,
                format!("{} doesn't take that from HomeKit", device.name),
            )
        })?;
        let body = thermostat::written(&values).to_string();
        let response = session
            .ask("PUT", "/characteristics", Some(body.as_bytes()))
            .map_err(|error| broke(&device.name, &error))?;
        if !matches!(response.status, 200 | 204) {
            return Err(
                Failure::new(Exit::Refused, format!("{} refused the change", device.name))
                    .because(String::from_utf8_lossy(&response.body).into_owned()),
            );
        }
        now = read(&device.name, &mut session)?;
    }
    said(context, &answer(device, &now), &view(device, &now))
}

/// `net.thermostat/1`: what the thermostat says now, in °C.
pub fn answer(device: &Device, thermostat: &Thermostat) -> Value {
    json!({
        "schema": "net.thermostat/1",
        "device": device.id,
        "temperature_c": thermostat.temperature_c,
        "humidity": thermostat.humidity,
        "running": thermostat.running.map(thermostat::Running::word),
        "mode": thermostat.mode.map(Mode::word),
        "target_c": thermostat.target_c,
        "heat_below_c": thermostat.heat_below_c,
        "cool_above_c": thermostat.cool_above_c,
        "sensors": thermostat.sensors.iter().map(|sensor| json!({
            "name": sensor.name,
            "temperature_c": sensor.temperature_c,
            "occupied": sensor.occupied,
        })).collect::<Vec<_>>(),
    })
}

/// A temperature as Joel reads it: Celsius to a tenth.
fn degrees(celsius: Option<f64>) -> String {
    celsius.map_or_else(|| "unknown".to_owned(), |celsius| format!("{celsius:.1}°C"))
}

/// The thermostat as lines: where it is, what it's doing and set to, and
/// each room sensor.
pub fn view(device: &Device, thermostat: &Thermostat) -> String {
    let mut out = format!("{}\n", device.name);
    let humidity = thermostat
        .humidity
        .map(|humidity| format!(", {humidity:.0}% humidity"))
        .unwrap_or_default();
    let _ = write!(
        out,
        "  It's {}{humidity}",
        degrees(thermostat.temperature_c)
    );
    if let Some(running) = thermostat.running {
        let _ = write!(out, ", {}", running.word());
    }
    out.push_str(".\n");
    let set = match thermostat.mode {
        Some(Mode::Off) => "Off.".to_owned(),
        Some(Mode::Heat) => format!("Heating to {}.", degrees(thermostat.target_c)),
        Some(Mode::Cool) => format!("Cooling to {}.", degrees(thermostat.target_c)),
        Some(Mode::Auto) => format!(
            "Auto: heats below {}, cools above {}.",
            degrees(thermostat.heat_below_c),
            degrees(thermostat.cool_above_c)
        ),
        None => "Its mode isn't said.".to_owned(),
    };
    let _ = writeln!(out, "  {set}");
    for sensor in &thermostat.sensors {
        let occupied = match sensor.occupied {
            Some(true) => ", someone there",
            Some(false) => ", empty",
            None => "",
        };
        let _ = writeln!(
            out,
            "  {}: {}{occupied}",
            sensor.name,
            degrees(sensor.temperature_c)
        );
    }
    out
}

#[cfg(test)]
mod tests {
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
            "it didn't answer within 20 seconds"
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

    #[test]
    fn a_try_line_names_the_device_as_one_shell_word() {
        let device: Device = serde_json::from_value(json!({
            "id": "mac:02:00:00:00:a0:00; rm -rf ~",
            "name": "living room",
            "roles": ["client"],
            "source": "eero",
            "macs": [],
            "addresses": [],
            "ports": [],
            "radios": [],
        }))
        .expect("a device");
        assert_eq!(word_for(&device), "'mac:02:00:00:00:a0:00; rm -rf ~'");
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

    #[test]
    fn a_heat_point_goes_to_the_target_too_only_while_heating() {
        let iids = |thermostat: &Thermostat, asked: Asked| -> Vec<u64> {
            writes(thermostat, &asked)
                .into_iter()
                .filter_map(|(at, _)| at.map(|at| at.iid))
                .collect()
        };
        assert_eq!(
            iids(&set(Mode::Heat), Asked::Heat(21.0)),
            [23, 20],
            "heating: both"
        );
        assert_eq!(
            iids(&set(Mode::Auto), Asked::Heat(21.0)),
            [23],
            "auto: its low end"
        );
        assert_eq!(
            iids(&set(Mode::Cool), Asked::Cool(24.0)),
            [22, 20],
            "cooling: both"
        );
        assert_eq!(
            iids(&set(Mode::Heat), Asked::Mode(Mode::Off)),
            [18],
            "a mode"
        );
    }

    #[test]
    fn the_view_says_what_its_doing_and_set_to() {
        let device: Device = serde_json::from_value(json!({
            "id": "mac:02:00:00:00:a0:00",
            "name": "living-room",
            "roles": ["client"],
            "source": "eero",
            "macs": ["02:00:00:00:a0:00"],
            "addresses": ["10.0.0.30"],
            "ports": [],
            "radios": [],
        }))
        .expect("a device");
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
}
