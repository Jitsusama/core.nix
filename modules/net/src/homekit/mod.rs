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
use std::io::{self, BufRead, Read, Write};
use std::net::{IpAddr, SocketAddr, TcpStream};
use std::time::Duration;

use ring::rand::SystemRandom;
use serde_json::{Value, json};
use terminal_kit::layout::spaced;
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

/// How long the daemon's minute waits on an accessory at each step: as
/// long as it waits on a modem page, so one that stalls costs the round
/// no more than any other source does. Pair-verify and a read are quick
/// work for an accessory; only pair-setup, which only the command does,
/// needs `ANSWERED`.
pub const HEARD: Duration = Duration::from_secs(2);

/// How long a whole answer may take where each read waits `wait`: a few
/// reads' worth, so a peer trickling a byte inside each is still bounded.
fn whole(wait: Duration) -> Duration {
    wait * 3
}

/// The connection before verify: HTTP in the clear, as pairing is, each
/// answer whole within its second field.
struct Plain<'a>(&'a mut TcpStream, Duration);

impl Exchange for Plain<'_> {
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
            "it didn't answer in time".to_owned()
        }
        _ => error.to_string(),
    }
}

/// The device as a try line names it: by its id, which `views::find`
/// takes first, made a single word for the shell.
fn word_for(device: &Device) -> String {
    terminal_kit::failure::shell_word(&device.id).into_owned()
}

/// A connection to the accessory `name`, each connect, read and write on
/// it given `wait`.
fn connected(name: &str, address: IpAddr, port: u16, wait: Duration) -> Result<TcpStream, Failure> {
    let unreached = |error: io::Error| {
        Failure::new(Exit::Unavailable, format!("{name} can't be reached")).because(because(&error))
    };
    let stream =
        TcpStream::connect_timeout(&SocketAddr::new(address, port), wait).map_err(unreached)?;
    stream.set_read_timeout(Some(wait)).map_err(unreached)?;
    stream.set_write_timeout(Some(wait)).map_err(unreached)?;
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
            format!("{name} refused: the code isn't its own, or it won't take this machine"),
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
        Missed::Forgotten => Failure::new(
            Exit::Refused,
            format!("{name} no longer knows this machine"),
        )
        .because("it was reset or paired again since; forget it, then pair it anew"),
        Missed::Unrandom | Missed::Unkept => Failure::new(
            Exit::Failed,
            format!("net couldn't make or open its HomeKit key for {name}"),
        ),
        Missed::Unsealed => Failure::new(
            Exit::Failed,
            format!("net couldn't draw a key or seal a message for {name}"),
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

/// `unopened`, said at a command naming `device`, which offers to forget
/// a pairing only where that helps: one that won't open as one.
fn unopened_for(device: &Device, why: &Unopened) -> Failure {
    let failure = unopened(&device.name, why);
    match why {
        Unopened::Unsealed | Unopened::Unread => {
            failure.try_this(format!("net devices {} forget", word_for(device)))
        }
        _ => failure,
    }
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

/// The code typed in on stdin, asked for where stdin is a terminal.
fn typed_in(context: &Context, name: &str) -> Result<String, Failure> {
    if context.can_ask() {
        eprint!("The HomeKit code on {}'s screen: ", spaced(name));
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

/// `net devices NAME pair [CODE]`: pairs this machine with the accessory
/// by the code on its screen, and keeps the pairing. With no code it's
/// read from stdin, so it needn't sit in the shell's history.
pub fn pair(context: &Context, device: &Device, typed: Option<&str>) -> Result<(), Failure> {
    let typed = match typed {
        Some(typed) => typed.to_owned(),
        None => typed_in(context, &device.name)?,
    };
    let code = code(&typed).ok_or_else(|| {
        Failure::new(Exit::Usage, "a HomeKit code is eight digits")
            .because("it shows on the accessory's own screen, or its label, as 123-45-678")
    })?;
    let mac = mac(device)?;
    if kept::open(mac)
        .map_err(|why| unopened_for(device, &why))?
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
        &format!("Paired with {}.\n", spaced(&device.name)),
    )
}

/// Whether the words after `forget` ask it to forget here alone; none
/// for words it doesn't take.
pub fn here(words: &[&str]) -> Option<bool> {
    match words {
        [] => Some(false),
        ["here"] => Some(true),
        _ => None,
    }
}

/// `net devices NAME forget [here]`: asks the accessory to forget this
/// machine, then forgets the pairing here, as `forgetting` decides.
pub fn forget(context: &Context, device: &Device, here: bool) -> Result<(), Failure> {
    let mac = mac(device)?;
    let forgot = match kept::open(mac) {
        Ok(None) => {
            return Err(Failure::new(
                Exit::Usage,
                format!("{} isn't paired with this machine", device.name),
            ));
        }
        Ok(Some(pairing)) => forgetting(device, removed(device, &pairing), here)?,
        // A pairing sealed elsewhere or damaged is no use to anything, so
        // forgetting it helps; one that can't be opened just now isn't.
        Err(why @ (Unopened::Unsealed | Unopened::Unread)) => {
            Forgot::Here(unopened(&device.name, &why).to_string())
        }
        Err(why) => return Err(unopened_for(device, &why)),
    };
    kept::forget(mac).map_err(|error| {
        Failure::new(
            Exit::Failed,
            format!("net couldn't forget its pairing with {}", device.name),
        )
        .because(error.to_string())
    })?;
    let name = spaced(&device.name);
    let line = match &forgot {
        Forgot::Both => format!("Forgot {name}, and it forgot this machine.\n"),
        Forgot::Before => format!("Forgot {name} here; it had already forgotten this machine.\n"),
        Forgot::Here(why) => format!(
            "Forgot {name} here, but it didn't say it forgot this machine: {}.\n  \
             Disconnect it from HomeKit on its own screen before pairing again.\n",
            spaced(why)
        ),
    };
    let why_not = match &forgot {
        Forgot::Here(why) => Some(why),
        Forgot::Both | Forgot::Before => None,
    };
    said(
        context,
        &json!({
            "schema": "net.forgotten/1",
            "device": device.id,
            "accessory_forgot": why_not.is_none(),
            "why_not": why_not,
        }),
        &line,
    )
}

/// What `forget` forgets here, once the accessory was asked.
#[derive(Debug, PartialEq)]
enum Forgot {
    /// It forgot this machine when asked.
    Both,
    /// It had forgotten this machine already, refusing verify's proof
    /// after proving itself.
    Before,
    /// Here alone, for the reason given: told `here`, or the pairing is
    /// no use to anything.
    Here(String),
}

/// Whether `forget` forgets the pairing with `device` here once the
/// accessory was `asked`: where it forgot this machine, then or before;
/// otherwise only when told `here`, since it may still hold the pairing
/// and can be asked again. An impostor at its address can't prove
/// itself, so it can't make net forget.
fn forgetting(
    device: &Device,
    asked: Result<(), Unverified>,
    here: bool,
) -> Result<Forgot, Failure> {
    match asked {
        Ok(()) => Ok(Forgot::Both),
        Err(unasked) if unasked.forgot_us() => Ok(Forgot::Before),
        Err(unasked) if here => Ok(Forgot::Here(unasked.said(&device.name).to_string())),
        Err(unasked) => Err(kept_because(device, unasked)),
    }
}

/// Why `forget` kept the pairing with `device`, said by what kept it.
/// `forget here` is offered only where the accessory couldn't be asked
/// or refused to forget, never where what answered couldn't prove
/// itself, which is the step an impostor would want taken.
fn kept_because(device: &Device, unasked: Unverified) -> Failure {
    let word = word_for(device);
    let here = Some(format!("net devices {word} forget here"));
    let again = Some(format!("net devices {word} forget"));
    let (what, offered) = match &unasked {
        Unverified::Unreached(_) | Unverified::Missed(Missed::Unreached(_) | Missed::Unkept) => {
            ("couldn't be asked to forget this machine", here)
        }
        Unverified::Missed(Missed::Forged | Missed::Unlike(_)) => {
            ("couldn't prove it's the accessory paired here", None)
        }
        Unverified::Missed(_) => ("wasn't asked to forget this machine", again),
        Unverified::Removing(Missed::Unreached(_)) => (
            "was asked to forget this machine, but its answer was lost",
            again,
        ),
        Unverified::Removing(_) => ("refused to forget this machine", here),
    };
    let unlike = matches!(
        unasked,
        Unverified::Missed(Missed::Unlike(_)) | Unverified::Removing(Missed::Unlike(_))
    );
    let why = unasked.said(&device.name);
    // An answer unlike HAP's is what answered, not net, so it's a
    // refusal by forget's exits rather than a fault here.
    let exit = if unlike { Exit::Refused } else { why.exit };
    let kept = Failure::new(
        exit,
        format!("{} {what}, so its pairing is kept", device.name),
    )
    .because(why.to_string());
    match offered {
        Some(command) => kept.try_this(command),
        None => kept,
    }
}

/// Asks the paired accessory `device` to forget this machine.
fn removed(device: &Device, pairing: &Pairing) -> Result<(), Unverified> {
    let address = address(device).map_err(Unverified::Unreached)?;
    let mut session = verifying(&device.name, pairing, address, ANSWERED)?;
    pairing::remove(&mut session, &pairing.controller).map_err(Unverified::Removing)
}

/// Why forget's ask didn't land: the accessory couldn't be found or
/// reached, verify missed, or remove-pairing missed inside the session
/// verify made.
#[derive(Debug)]
enum Unverified {
    Unreached(Failure),
    Missed(Missed),
    Removing(Missed),
}

impl Unverified {
    /// Whether the accessory, having proved itself, said it no longer
    /// knows this machine.
    fn forgot_us(&self) -> bool {
        matches!(self, Unverified::Missed(Missed::Forgotten))
    }

    /// Why, said for Joel, of the accessory `name`.
    fn said(self, name: &str) -> Failure {
        match self {
            Unverified::Unreached(failure) => failure,
            Unverified::Missed(why) | Unverified::Removing(why) => missed(name, why),
        }
    }
}

/// A verified session with the paired accessory `device`.
fn session(device: &Device) -> Result<Session<TcpStream>, Failure> {
    let mac = mac(device)?;
    let pairing = kept::open(mac)
        .map_err(|why| unopened_for(device, &why))?
        .ok_or_else(|| {
            Failure::new(
                Exit::Usage,
                format!("{} isn't paired with this machine", device.name),
            )
            .try_this(format!("net devices {} pair <code>", word_for(device)))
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
    let advertised = advertised(name, address).map_err(Unverified::Unreached)?;
    let mut stream =
        connected(name, address, advertised.port, wait).map_err(Unverified::Unreached)?;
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

/// `net devices NAME thermostat [mode M | heat °C | cool °C]`.
pub fn thermostat(context: &Context, device: &Device, words: &[&str]) -> Result<(), Failure> {
    let asked = asked(words)?;
    let mut session = session(device)?;
    let now = told(&device.name, &mut session, &asked)?;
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
