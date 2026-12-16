//! `HomeKit` accessories on the home network, paired with this machine
//! directly rather than through an Apple home: the ecobee thermostat first.
//!
//! - `discover`: where an accessory listens, asked of it over mDNS.
//! - `tlv`, `srp`, `pairing`: pair-setup once, with the code on its screen,
//!   and pair-verify at each connection.
//! - `kept`: the pairing, sealed for this account.
//! - `http`, `session`: HTTP inside the encrypted session.
//! - `thermostat`: what a thermostat says, and how it's told.
//! - `forget`: unpairing one, and what net forgets here by its answer.
//! - `heard`: what the daemon reads of each paired one each minute.
//!
//! An accessory takes one pairing at a time from a controller outside an
//! Apple home, so pairing here needs it disconnected from any home first;
//! its own app, which goes through its maker's servers, is untouched.

pub mod discover;
mod forget;
pub mod heard;
pub mod http;
pub mod kept;
pub mod pairing;
pub mod session;
pub mod srp;
pub mod thermostat;
pub mod tlv;

use std::fmt::Write as _;
use std::io::{self, BufRead, Read, Write};
use std::net::{IpAddr, SocketAddr, TcpStream};
use std::time::Duration;

use ring::rand::SystemRandom;
use serde_json::{Value, json};
use terminal_kit::layout::spaced;
use terminal_kit::{Context, Exit, Failure};

use crate::model::Device;
use crate::television::kept::Unopened;
use discover::Pairable;
use forget::Unverified;
pub use forget::{forget, here};
use kept::{Pairing, Shelf};
use pairing::{Controller, Exchange, Missed, Refusal};
use session::Session;
use thermostat::{At, Mode, Thermostat};

/// How long an accessory has to take the connection and answer each ask:
/// an ecobee answers in well under a second, and pair-setup's SRP step,
/// worked on its small processor, in a few.
pub(crate) const ANSWERED: Duration = Duration::from_secs(20);

/// How long the daemon's minute waits on an accessory at each step: as
/// long as it waits on a modem page, so one that stalls costs the round
/// no more than any other source does. Pair-verify and a read are quick
/// work for an accessory; only pair-setup, which only the command does,
/// needs `ANSWERED`.
pub const HEARD: Duration = Duration::from_secs(2);

/// How long a whole answer may take where each read waits `wait`: a few
/// reads' worth, so a peer trickling a byte inside each is still bounded.
pub(crate) fn whole(wait: Duration) -> Duration {
    wait * 3
}

/// The connection before verify: HTTP in the clear, as pairing is, each
/// answer whole within its second field.
struct Plain<'a, S>(&'a mut S, Duration);

impl<S: Read + Write> Exchange for Plain<'_, S> {
    fn post(&mut self, path: &str, body: &[u8]) -> io::Result<Vec<u8>> {
        let request = http::request("POST", path, Some("application/pairing+tlv8"), body);
        self.0.write_all(&request)?;
        let stream = &mut *self.0;
        let more = || {
            let mut buffer = vec![0; 4096];
            let read = stream.read(&mut buffer)?;
            buffer.truncate(read);
            Ok(buffer)
        };
        let response = http::response(more, self.1)?;
        if response.status != 200 {
            return Err(io::Error::other(Refusal {
                path: path.to_owned(),
                status: response.status,
                body: response.body,
            }));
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
pub(crate) fn address(device: &Device) -> Result<IpAddr, Failure> {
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

pub(crate) fn mac(device: &Device) -> Result<&str, Failure> {
    device.macs.first().map(String::as_str).ok_or_else(|| {
        Failure::new(
            Exit::Unavailable,
            format!("eero gives {} no hardware address", device.name),
        )
    })
}

/// The refusal of an act on the accessory `name`, which didn't say over
/// mDNS where it listens, for the reason `error`.
fn unadvertised(name: &str, error: &io::Error) -> Failure {
    Failure::new(
        Exit::Unavailable,
        format!("{name} didn't answer as a HomeKit accessory"),
    )
    .because(error.to_string())
}

/// Why an exchange failed, said for Joel: a read's deadline passing as
/// the wait it was, rather than the system's "resource temporarily
/// unavailable".
fn because(error: &io::Error) -> String {
    match error.kind() {
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut if error.get_ref().is_none() => {
            "it didn't answer in time".to_owned()
        }
        _ => error.to_string(),
    }
}

/// The device as a try line names it: by its id, which `views::find_at`
/// takes first, made a single word for the shell. The id alone, without
/// `views::naming`'s word for a shared one, since an accessory's id is
/// its hardware address (`mac:`), one to a device; only eero's nodes,
/// which are never accessories, share an id.
pub(crate) fn word_for(device: &Device) -> String {
    terminal_kit::failure::shell_word(&device.id).into_owned()
}

/// A connection to the accessory `name`, each connect, read and write on
/// it given `wait`.
pub(crate) fn connected(
    name: &str,
    address: IpAddr,
    port: u16,
    wait: Duration,
) -> Result<TcpStream, Failure> {
    let unreached = |error: io::Error| {
        Failure::new(Exit::Unavailable, format!("{name} can't be reached")).because(because(&error))
    };
    let stream =
        TcpStream::connect_timeout(&SocketAddr::new(address, port), wait).map_err(unreached)?;
    stream.set_read_timeout(Some(wait)).map_err(unreached)?;
    stream.set_write_timeout(Some(wait)).map_err(unreached)?;
    Ok(stream)
}

/// Whether the accessory `name` is asked to pair, by what its advert
/// `said` of taking a pairing, and why not, said for Joel. The advert is
/// unproven mDNS, so it's said as the advert's word. Its flags say it's
/// held while something holds the accessory, an Apple home or this
/// machine's own pairing left behind, which only its own screen clears.
/// One whose TXT never came though net asked for it may send it at the
/// next ask; one whose TXT carries no flags, or flags that aren't a
/// byte in digits, says so at every ask, so asking again won't help.
fn open(name: &str, said: Pairable) -> Result<(), Failure> {
    match said {
        Pairable::Open => Ok(()),
        Pairable::Closed => Err(Failure::new(
            Exit::Refused,
            format!("{name}'s advert says it takes no pairing now"),
        )
        .because(
            "if it's paired already, with a HomeKit home or with this machine before, \
             disconnect it from HomeKit on its own screen first",
        )),
        Pairable::Unsaid => Err(Failure::new(
            Exit::Refused,
            format!("{name}'s advert doesn't say whether it takes a pairing"),
        )
        .because("its TXT carries no status flags, which a HomeKit accessory's does")),
        Pairable::Unread => Err(Failure::new(
            Exit::Refused,
            format!("{name}'s advert doesn't say whether it takes a pairing"),
        )
        .because("its status flags aren't a number from 0 to 255 written in digits")),
        Pairable::Untold => Err(Failure::new(
            Exit::TryAgain,
            format!("{name}'s advert didn't say whether it takes a pairing now"),
        )
        .because(
            "its TXT didn't come though net asked for it; if it keeps on, \
             restarting the accessory has it advertise afresh",
        )),
    }
}

/// Why pair-setup with the accessory `name` didn't end, said for Joel:
/// HAP's error 2 there is the code refused, since the code is all
/// setup proves. An accessory refusing this machine's signature at M6
/// says the same error, and is said so too, though only a fault in
/// net's own signing would bring it.
pub(crate) fn unpaired(name: &str, why: Missed) -> Failure {
    match why {
        Missed::Said(Missed::AUTHENTICATION) => Failure::new(
            Exit::Refused,
            format!("{name} refused the code: it isn't the one on its screen"),
        ),
        other => missed(name, other),
    }
}

/// Why a pairing exchange with the accessory `name` didn't end, said for
/// Joel. HAP's error 2 is said as verify says it, before the accessory
/// proved itself; a step that knows otherwise says it itself, as
/// `unpaired` and forget's remove-pairing do.
pub(crate) fn missed(name: &str, missed: Missed) -> Failure {
    let passing = missed.passing();
    match missed {
        Missed::Unreached(error) => {
            Failure::new(Exit::TryAgain, format!("{name} broke off")).because(because(&error))
        }
        Missed::Said(Missed::AUTHENTICATION) => Failure::new(
            Exit::Refused,
            format!("{name} refused this machine before proving it's the accessory"),
        ),
        Missed::Answered { path, status } if passing => Failure::new(
            Exit::TryAgain,
            format!("{name} put off answering {path}, with HTTP {status}"),
        ),
        Missed::Answered { path, status } => Failure::new(
            Exit::Refused,
            format!("{name} refused {path}, answering HTTP {status}"),
        ),
        // Another home's pairing, a full list and too many tries steer
        // Joel to clear the accessory on its own screen, and come here
        // from pair-setup or verify, where nothing may have proved
        // itself yet, so each is said as what answered says. Forget says
        // remove-pairing's, inside the session, as the proven
        // accessory's.
        Missed::Said(Missed::UNAVAILABLE) => Failure::new(
            Exit::Refused,
            format!("what answered at {name}'s address says it's paired with another HomeKit home"),
        )
        .because("an accessory takes one; disconnect it from HomeKit on its own screen first"),
        Missed::Said(Missed::MAX_PEERS) => Failure::new(
            Exit::Refused,
            format!("what answered at {name}'s address says it holds as many pairings as it takes"),
        )
        .because("disconnect it from HomeKit on its own screen to clear them"),
        Missed::Said(Missed::MAX_TRIES) => Failure::new(
            Exit::Refused,
            format!("what answered at {name}'s address says it takes no more tries"),
        )
        .because("the accessory takes them again once it's reset on its own screen"),
        Missed::Said(Missed::BACKOFF) => Failure::new(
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
        Missed::Forgotten => Failure::new(
            Exit::Refused,
            format!("{name} no longer knows this machine"),
        )
        .because("it was reset or paired again since; forget it, then pair it anew"),
        Missed::Unrandom => Failure::new(
            Exit::Failed,
            format!("net couldn't make a HomeKit key for {name}"),
        ),
        Missed::Unkept => Failure::new(
            Exit::Failed,
            format!("the HomeKit key net keeps for {name} doesn't open"),
        )
        .because("forgetting its pairing here and pairing anew draws another"),
        Missed::Unsealed => Failure::new(
            Exit::Failed,
            format!("net couldn't draw a key or seal a message for {name}"),
        ),
    }
}

pub(crate) fn unopened(name: &str, why: &Unopened) -> Failure {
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

/// `unopened`, said at a command naming `device`, which offers to forget
/// a pairing only where that helps: one that won't open as one.
fn unopened_for(device: &Device, why: &Unopened) -> Failure {
    let failure = unopened(&device.name, why);
    match why {
        Unopened::Unsealed | Unopened::Unread => {
            failure.try_this(format!("home devices {} forget", word_for(device)))
        }
        _ => failure,
    }
}

pub(crate) fn said(context: &Context, answer: &Value, line: &str) -> Result<(), Failure> {
    let written = if context.format().is_json() {
        context.answer(answer)
    } else {
        context.say(line)
    };
    written.map_err(|error| {
        Failure::new(Exit::Failed, "net couldn't write its answer").because(error.to_string())
    })
}

/// The code typed in on stdin, asked for as `asked` names it where stdin
/// is a terminal.
pub(crate) fn typed_in(context: &Context, asked: &str, name: &str) -> Result<String, Failure> {
    if context.can_ask() {
        eprint!("The {asked} on {}'s screen: ", spaced(name));
    }
    let mut line = String::new();
    io::stderr()
        .flush()
        .and_then(|()| io::stdin().lock().read_line(&mut line))
        .map_err(|error| {
            Failure::new(Exit::Failed, "net couldn't read the code").because(error.to_string())
        })?;
    Ok(line.trim().to_owned())
}

/// `home devices NAME pair [CODE]`: pairs this machine with the accessory
/// by the code on its screen, and keeps the pairing. With no code it's
/// read from stdin, so it needn't sit in the shell's history.
pub fn pair(context: &Context, device: &Device, typed: Option<&str>) -> Result<(), Failure> {
    let typed = match typed {
        Some(typed) => typed.to_owned(),
        None => typed_in(context, "HomeKit code", &device.name)?,
    };
    let code = code(&typed).ok_or_else(|| {
        Failure::new(Exit::Usage, "a HomeKit code is eight digits")
            .because("it shows on the accessory's own screen, or its label, as 123-45-678")
    })?;
    let mac = unshelved(device, Shelf::HOMEKIT)?;
    let address = address(device)?;
    let advertised =
        discover::advert(address).map_err(|error| unadvertised(&device.name, &error))?;
    open(&device.name, advertised.pairable)?;
    let random = SystemRandom::new();
    let controller = Controller::new(&random).map_err(|why| missed(&device.name, why))?;
    let mut stream = connected(&device.name, address, advertised.port, ANSWERED)?;
    let waiting = context.wait(&format!("pairing with {}", device.name)).ok();
    let paired = pairing::setup(
        &mut Plain(&mut stream, whole(ANSWERED)),
        &code,
        &controller,
        &random,
    );
    let accessory = match paired {
        Ok(accessory) => accessory,
        Err(why) => {
            let failure = unpaired(&device.name, why);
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
    shelved(context, device, (Shelf::HOMEKIT, mac), &pairing)
}

/// The hardware address `device`'s pairing goes on `shelf` by, where it
/// has none there yet and one can be kept, so nothing is paired that
/// can't be.
pub(crate) fn unshelved(device: &Device, shelf: Shelf) -> Result<&str, Failure> {
    let mac = mac(device)?;
    if shelf
        .open(mac)
        .map_err(|why| unopened_for(device, &why))?
        .is_some()
    {
        return Err(Failure::new(
            Exit::Usage,
            format!("{} is already paired with this machine", device.name),
        ));
    }
    shelf.can_keep(mac).map_err(|error| {
        Failure::new(
            Exit::Failed,
            format!(
                "net can't keep a pairing with {} here, so it didn't pair",
                device.name
            ),
        )
        .because(error.to_string())
    })?;
    Ok(mac)
}

/// Keeps `pairing` with `device` on the shelf, by the hardware address
/// `unshelved` gave, and says it's paired.
pub(crate) fn shelved(
    context: &Context,
    device: &Device,
    (shelf, mac): (Shelf, &str),
    pairing: &Pairing,
) -> Result<(), Failure> {
    shelf.keep(mac, pairing).map_err(|error| {
        Failure::new(
            Exit::Failed,
            format!("{} paired, but net couldn't keep the pairing", device.name),
        )
        .because(format!(
            "{error}; {} now holds a pairing net can't use, so remove this machine on its \
             own screen before pairing again",
            device.name
        ))
    })?;
    said(
        context,
        &json!({"schema": "net.paired/1", "device": device.id, "accessory": pairing.accessory.id}),
        &format!("Paired with {}.\n", spaced(&device.name)),
    )
}

/// A verified session with the paired accessory `device`.
fn session(device: &Device) -> Result<Session<TcpStream>, Failure> {
    let mac = mac(device)?;
    let pairing = Shelf::HOMEKIT
        .open(mac)
        .map_err(|why| unopened_for(device, &why))?
        .ok_or_else(|| {
            Failure::new(
                Exit::Usage,
                format!("{} isn't paired with this machine", device.name),
            )
            .try_this(format!("home devices {} pair <code>", word_for(device)))
        })?;
    verified(&device.name, &pairing, address(device)?, ANSWERED)
}

/// A verified session with the accessory `name` at `address`, by
/// `pairing`, each step on it given `wait`.
fn verified(
    name: &str,
    pairing: &Pairing,
    address: IpAddr,
    wait: Duration,
) -> Result<Session<TcpStream>, Failure> {
    verifying(name, pairing, address, wait).map_err(|why| why.said(name))
}

/// `verified`, saying why not as what a caller decides by.
fn verifying(
    name: &str,
    pairing: &Pairing,
    address: IpAddr,
    wait: Duration,
) -> Result<Session<TcpStream>, Unverified> {
    let port = discover::listening(address)
        .map_err(|error| Unverified::Unreached(unadvertised(name, &error)))?;
    let mut stream = connected(name, address, port, wait).map_err(Unverified::Unreached)?;
    let keys = pairing::verify(
        &mut Plain(&mut stream, whole(wait)),
        &pairing.controller,
        &pairing.accessory,
        &SystemRandom::new(),
    )
    .map_err(Unverified::Missed)?;
    Ok(Session::new(stream, keys).whole_within(whole(wait)))
}

fn broke(name: &str, error: &io::Error) -> Failure {
    Failure::new(Exit::TryAgain, format!("{name} broke off")).because(because(error))
}

/// The thermostat the accessory `name` says it is now, over `session`.
fn read<S: Read + Write>(name: &str, session: &mut Session<S>) -> Result<Thermostat, Failure> {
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
pub const COLDEST: f64 = 5.0;
pub const HOTTEST: f64 = 35.0;

/// What `home devices NAME read|mode|heat|cool` asks: to read it, or to set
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
                .try_this("home devices <name> heat 21"),
        ),
    }
}

/// The writes `asked` makes of `thermostat`, none where it offers nothing
/// to write it to: a heat or cool point goes to its auto range's own end
/// where it has one, and to its one target too where the mode is that
/// one, so the thermostat holds to it now.
fn writes(thermostat: &Thermostat, asked: &Asked) -> Option<Vec<(At, Value)>> {
    let at = thermostat.writes;
    let point = |end: Option<At>, mode: Mode, degrees: f64| {
        let held = at.target.filter(|_| thermostat.mode == Some(mode));
        let out: Vec<(At, Value)> = [end, held]
            .into_iter()
            .flatten()
            .map(|at| (at, json!(degrees)))
            .collect();
        (!out.is_empty()).then_some(out)
    };
    match *asked {
        Asked::Read => Some(Vec::new()),
        Asked::Mode(mode) => at.mode.map(|at| vec![(at, json!(mode.value()))]),
        Asked::Heat(degrees) => point(at.heat_below, Mode::Heat, degrees),
        Asked::Cool(degrees) => point(at.cool_above, Mode::Cool, degrees),
    }
}

/// What the accessory `name` is once told `asked` over `session`: read,
/// written, and read again, so what's said is what it holds, even where
/// it refused.
fn told<S: Read + Write>(
    name: &str,
    session: &mut Session<S>,
    asked: &Asked,
) -> Result<Thermostat, Failure> {
    let now = read(name, session)?;
    let writes = writes(&now, asked).ok_or_else(|| {
        Failure::new(
            Exit::Usage,
            format!("{name} doesn't take that from HomeKit"),
        )
    })?;
    if writes.is_empty() {
        return Ok(now);
    }
    let body = thermostat::written(&writes).to_string();
    let response = session
        .ask("PUT", "/characteristics", Some(body.as_bytes()))
        .map_err(|error| broke(name, &error))?;
    if matches!(response.status, 200 | 204) {
        return read(name, session);
    }
    // HAP answers 207 where any one write failed, with each one's status.
    let mut why = format!("it answered HTTP {}", response.status);
    if let Ok(after) = read(name, session) {
        let _ = write!(why, "; it says now: {}", set_to(&after));
    }
    Err(Failure::new(Exit::Refused, format!("{name} refused the change")).because(why))
}

/// `home devices NAME read`, `mode M`, `heat °C` or `cool °C`.
pub fn thermostat(context: &Context, device: &Device, words: &[&str]) -> Result<(), Failure> {
    let now = set(device, words)?;
    said(context, &answer(device, &now), &view(device, &now))
}

/// What the thermostat holds once told `words` (none, to read it, or
/// `mode M`, `heat °C` or `cool °C`), as a command or a Home row asks it.
pub fn set(device: &Device, words: &[&str]) -> Result<Thermostat, Failure> {
    let asked = asked(words)?;
    let mut session = session(device)?;
    told(&device.name, &mut session, &asked)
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

/// What the thermostat is set to, as a sentence.
fn set_to(thermostat: &Thermostat) -> String {
    match thermostat.mode {
        Some(Mode::Off) => "Off.".to_owned(),
        Some(Mode::Heat) => format!("Heating to {}.", degrees(thermostat.target_c)),
        Some(Mode::Cool) => format!("Cooling to {}.", degrees(thermostat.target_c)),
        Some(Mode::Auto) => format!(
            "Auto: heats below {}, cools above {}.",
            degrees(thermostat.heat_below_c),
            degrees(thermostat.cool_above_c)
        ),
        None => "Its mode isn't said.".to_owned(),
    }
}

/// The thermostat as lines: where it is, what it's doing and set to, and
/// each room sensor. Names are the accessory's own, so each is made one
/// line of plain words before it reaches the terminal.
pub fn view(device: &Device, thermostat: &Thermostat) -> String {
    let mut out = format!("{}\n", spaced(&device.name));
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
    let _ = writeln!(out, "  {}", set_to(thermostat));
    for sensor in &thermostat.sensors {
        let occupied = match sensor.occupied {
            Some(true) => ", someone there",
            Some(false) => ", empty",
            None => "",
        };
        let _ = writeln!(
            out,
            "  {}: {}{occupied}",
            spaced(&sensor.name),
            degrees(sensor.temperature_c)
        );
    }
    out
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
