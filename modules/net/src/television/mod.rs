//! A TV's own acts: pressing one of its remote's keys, listing, opening
//! and closing its apps, and waking it from standby. Each is asked of a
//! device the record holds as a television,
//! at the address eero gives it, so net reaches only a TV its own answer
//! named one (sources/samsung.rs), or one that has allowed this machine.
//!
//! - `remote`: its keys, over the TV's own channel, after one Allow.
//! - `apps`: which apps it has, which are running and which is on screen,
//!   each asked after on its open page; `apps::open` opens or closes one
//!   of them there.
//! - `kept`: what the TV allowed, sealed for this account.
//! - `wake`: Wake-on-LAN to its hardware address.
//! - `power`: its power set on or to standby, from what it says now.
//!
//! Only the keys below are sent; any other word is refused before the TV
//! is reached, so nothing else of the TV's (its settings, its text input)
//! goes through this door, and of its apps only those it says it has are
//! opened or closed, never installed.

pub mod apps;
pub mod kept;
pub mod power;
pub mod remote;
pub mod wake;

use std::net::IpAddr;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use terminal_kit::{Context, Exit, Failure};

use crate::model::{Device, Network, Role, Source, SourceState};
use crate::sources::{modem, samsung, switch};

/// Each key Joel can press, by the word he types for it, and what Samsung
/// calls it.
pub const KEYS: [(&str, &str); 14] = [
    ("power", "KEY_POWER"),
    ("volume-up", "KEY_VOLUP"),
    ("volume-down", "KEY_VOLDOWN"),
    ("mute", "KEY_MUTE"),
    ("home", "KEY_HOME"),
    ("source", "KEY_SOURCE"),
    ("back", "KEY_RETURN"),
    ("ok", "KEY_ENTER"),
    ("up", "KEY_UP"),
    ("down", "KEY_DOWN"),
    ("left", "KEY_LEFT"),
    ("right", "KEY_RIGHT"),
    ("play", "KEY_PLAY"),
    ("pause", "KEY_PAUSE"),
];

/// What Samsung calls the key Joel calls `word`, in any case.
pub fn code(word: &str) -> Option<&'static str> {
    KEYS.iter()
        .find(|(said, _)| said.eq_ignore_ascii_case(word))
        .map(|(_, code)| *code)
}

/// The words for every key, as one line.
fn words() -> String {
    KEYS.iter()
        .map(|(word, _)| *word)
        .collect::<Vec<_>>()
        .join(", ")
}

/// How long a woken TV has to answer before the wake is said not heard:
/// Joel's Q70C answers its page about 5 s after leaving standby.
const WOKEN: Duration = Duration::from_secs(15);

/// How long one ask of a waking TV's page may take, and how long apart
/// the asks are; neither runs past `WOKEN`.
const ASKED: Duration = Duration::from_secs(2);
const APART: Duration = Duration::from_secs(1);

/// The TV called `device`, by its hardware address: one the record holds
/// as a television, or one that has allowed this machine, since a TV in
/// standby says nothing on its page and the daemon may have started
/// since it last did. `allowed` says whether a TV with a hardware address
/// has allowed this machine.
fn television(device: &Device, allowed: impl Fn(&str) -> bool) -> Result<&str, Failure> {
    let mac = device.macs.first().map(String::as_str);
    let known = device.roles.contains(&Role::Television) || mac.is_some_and(&allowed);
    if !known {
        return Err(Failure::new(
            Exit::Usage,
            format!("{} isn't a TV net has heard from", device.name),
        )
        .because(
            "net knows a TV once it answers as one on its own page or allows this machine, \
             and one in standby since net's daemon started says nothing",
        )
        .try_this("home devices"));
    }
    mac.ok_or_else(|| {
        Failure::new(
            Exit::Unavailable,
            format!("eero gives {} no hardware address", device.name),
        )
    })
}

/// Whether the TV with hardware address `mac` has allowed this machine:
/// what it allowed is kept.
fn allowed_before(mac: &str) -> bool {
    kept::folder().is_ok_and(|folder| kept::file_in(&folder, mac).exists())
}

/// The address eero gives `device` now, if any.
fn address(device: &Device) -> Option<IpAddr> {
    device
        .addresses
        .iter()
        .find_map(|address| address.parse::<IpAddr>().ok().filter(IpAddr::is_ipv4))
}

/// The address a key goes to, refused where eero gives none.
fn reached(device: &Device) -> Result<IpAddr, Failure> {
    address(device).ok_or_else(|| {
        Failure::new(
            Exit::Unavailable,
            format!("eero gives {} no address now", device.name),
        )
        .because("a TV switched off at the wall leaves the network")
    })
}

/// How old, in seconds, a record may be for it to say where this machine
/// is: net's daemon writes one a minute, so an older one is from a daemon
/// that stopped, or from before a suspend, and says nothing of now.
const FRESH: u64 = 2 * 60;

/// How long, in seconds, the modem and the switch must have gone unheard
/// for this machine to be taken as away: one minute's read the modem
/// misses is a hiccup, two in a row is the home network gone. A source's
/// `since` is the first miss's minute, so the second miss is a minute on.
const UNHEARD: u64 = 60;

/// Whether this machine is likely off the home network, at `now` in
/// seconds since the epoch: the modem and the switch answer net only over
/// it, and a fresh record names at least one of them and has none heard
/// for `UNHEARD`. A switch read as signed out counts as unheard, since
/// the reader says so of any web server at its address that doesn't show
/// the switch's status, which away from home is a stranger's; at home it
/// costs only a first press while the modem is out too. A stale record
/// says nothing, so nothing is said of being away. A TV that didn't answer
/// while none was heard may be fine, and isn't blamed.
pub fn off_home(network: &Network, now: u64) -> bool {
    now.saturating_sub(network.collected_at) <= FRESH
        && unheard(&network.sources, network.collected_at)
}

/// Whether `sources`, as a minute collected at `at` said them, name the
/// modem or the switch and have neither heard for `UNHEARD`; how fresh
/// that minute must be is the caller's to say.
#[must_use]
pub fn unheard(sources: &[Source], at: u64) -> bool {
    let mut home = sources
        .iter()
        .filter(|source| source.name == modem::ID || source.name == switch::NAME)
        .peekable();
    home.peek().is_some()
        && home.all(|source| {
            matches!(
                source.state,
                SourceState::Unreachable | SourceState::SignedOut
            ) && source
                .since
                .is_some_and(|since| at.saturating_sub(since) >= UNHEARD)
        })
}

/// Whether this machine is likely off the home network now.
pub(crate) fn off_home_now(network: &Network) -> bool {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    off_home(network, now)
}

/// Why a TV wasn't heard while this machine is likely off the home
/// network, `what` saying what wasn't heard.
pub(crate) fn away(what: String) -> Failure {
    Failure::new(Exit::Unavailable, what)
        .because(
            "the modem and the switch don't answer net either, so this machine is likely away \
             from home, or the home network is down",
        )
        .try_this("net")
}

/// The name the TV's Allow prompt shows: net, and the machine asking,
/// read as it runs.
pub(crate) fn asker() -> String {
    let host = std::fs::read_to_string("/proc/sys/kernel/hostname")
        .ok()
        .map(|host| host.trim().to_owned())
        .filter(|host| !host.is_empty());
    match host {
        Some(host) => format!("net on {host}"),
        None => "net".to_owned(),
    }
}

/// `home devices <name> press <key>`: presses the key on the TV, asking it
/// to allow this machine the first time. `network` is the record the TV
/// was found in, which says whether this machine is home.
pub fn press(
    context: &Context,
    network: &Network,
    device: &Device,
    word: &str,
) -> Result<(), Failure> {
    let first = pressed(context, network, device, word)?;
    said(
        context,
        &pressed_answer(device, word, first),
        &format!(
            "Pressed {} on {}.\n",
            spoken(word),
            terminal_kit::layout::spaced(&device.name)
        ),
    )
}

/// Presses the key `word` names on the TV, as `press` does but saying
/// nothing of it once it went. Whether this machine was allowed now.
fn pressed(
    context: &Context,
    network: &Network,
    device: &Device,
    word: &str,
) -> Result<bool, Failure> {
    let code = code(word).ok_or_else(|| {
        Failure::new(Exit::Usage, format!("a TV has no key net calls {word}"))
            .because(format!("the keys are {}", words()))
            .try_this(format!("home devices {} press volume-up", word_for(device)))
    })?;
    let mac = television(device, allowed_before)?;
    let address = reached(device)?;
    let kept = kept::open(mac).map_err(|unopened| unopened_as(device, word, unopened))?;
    // Away from home, whatever answers at the TV's address is a
    // stranger's, and a first press would trust its certificate, so none
    // is made. A press with a certificate kept still goes, since the TV
    // answers on the home network while only the modem is off.
    let away_now = off_home_now(network);
    if away_now && kept.is_none() {
        return Err(away(format!("{} can't be reached", device.name)));
    }
    let first = kept.as_ref().is_none_or(|kept| kept.token.is_none());
    let mut waiting = first
        .then(|| {
            context
                .wait(&format!("press Allow on {}'s screen", device.name))
                .ok()
        })
        .flatten();
    let pressed = remote::press(address, &asker(), code, kept.as_ref());
    let kept_now = match pressed {
        Ok(kept_now) => {
            if let Some(waiting) = waiting.take() {
                let _ = waiting.done(&format!("{} allowed this machine", device.name));
            }
            kept_now
        }
        Err(missed) => {
            if let Some(waiting) = waiting.take() {
                let _ = waiting.failed(&unallowed(device, &missed.why));
            }
            let forgetting = matches!(missed.why, remote::Why::Forgotten);
            let unkept = missed.kept.as_ref().and_then(|kept_now| {
                keep_now(
                    context,
                    device,
                    mac,
                    kept.as_ref(),
                    kept_now,
                    Keeping::Missed { forgetting },
                )
                .err()
            });
            // A stranger answering at the address fails the kept
            // certificate, which away from home isn't a reset TV.
            if away_now
                && matches!(
                    missed.why,
                    remote::Why::Unreachable(_) | remote::Why::NotTheTv
                )
            {
                return Err(away(format!("{} didn't answer", device.name)));
            }
            if let Some(error) = unkept.filter(|_| forgetting) {
                return Err(unforgotten(device, word, &error));
            }
            return Err(refused(device, word, missed.why));
        }
    };
    let _ = keep_now(
        context,
        device,
        mac,
        kept.as_ref(),
        &kept_now,
        Keeping::Went,
    );
    Ok(first)
}

/// Why what the TV allowed is being kept: the key went, or it didn't and
/// the TV either refused its token (`forgetting`) or handed what it
/// allowed before the key failed to go.
#[derive(Clone, Copy)]
enum Keeping {
    Went,
    Missed { forgetting: bool },
}

/// The kit's mark for what's told when what a TV handed can't be kept.
const UNKEPT_MARK: &str = "caution";

/// Keeps what the TV allowed now, where it differs from what was kept,
/// answering why it couldn't be. What can't be kept is warned of, since
/// the TV will ask again, or its certificate is trusted afresh; a refused
/// token that can't be forgotten is said by the failure alone, with why,
/// as it's carried again.
fn keep_now(
    context: &Context,
    device: &Device,
    mac: &str,
    kept: Option<&kept::Kept>,
    kept_now: &kept::Kept,
    keeping: Keeping,
) -> Result<(), String> {
    if kept == Some(kept_now) {
        return Ok(());
    }
    let Err(error) = kept::keep(mac, kept_now) else {
        return Ok(());
    };
    let name = &device.name;
    let key = match keeping {
        Keeping::Missed { forgetting: true } => return Err(error.to_string()),
        Keeping::Went => "the key went, but ",
        Keeping::Missed { forgetting: false } => "",
    };
    let lost = if kept_now.token.is_some() {
        format!("what {name} allowed couldn't be kept, so it will ask again")
    } else {
        format!("{name}'s certificate couldn't be kept, so the next press trusts it afresh")
    };
    let _ = context.tell(UNKEPT_MARK, "warning", &format!("{key}{lost}: {error}"));
    Err(error.to_string())
}

/// Why a key wasn't pressed when the TV refused the token it handed and
/// net couldn't forget it. Pressing again tries the forgetting again and
/// keeps the certificate the TV just proved it holds, which removing the
/// file would lose.
fn unforgotten(device: &Device, word: &str, error: &str) -> Failure {
    let name = &device.name;
    Failure::new(
        Exit::Refused,
        format!("{name} no longer allows this machine"),
    )
    .because(format!(
        "it refused the token it handed, and net couldn't forget it: {error}; the next press \
         tries again to forget it, keeping its certificate, and once it's forgotten asks \
         Allow on its screen"
    ))
    .try_this(again(device, word))
}

/// `net.pressed/1`: which key went to which TV, and whether the TV was
/// asked to allow this machine for it.
fn pressed_answer(device: &Device, word: &str, first: bool) -> Value {
    json!({
        "schema": "net.pressed/1",
        "device": device.id,
        "key": key_word(word),
        "allowed_now": first,
    })
}

/// What the wait for Allow ends on, by why the key didn't go: only a TV
/// that refused or stopped asking didn't allow this machine.
fn unallowed(device: &Device, why: &remote::Why) -> String {
    let name = &device.name;
    match why {
        remote::Why::Refused | remote::Why::Unanswered => {
            format!("{name} didn't allow this machine")
        }
        remote::Why::Forgotten => format!("{name} no longer allows this machine"),
        remote::Why::Unreachable(_) => format!("{name} didn't answer"),
        remote::Why::NotTheTv => format!("{name}'s address answered as another box"),
        remote::Why::Broke(_) | remote::Why::Unlike(_) => format!("{name} broke off"),
    }
}

/// Why what the TV allowed can't be opened, with forgetting it as the
/// way out only where its file won't open as a TV's: a file net can't
/// look at, or a systemd-creds that won't run or seals nothing now, isn't
/// helped by losing the TV's token and pin.
fn unopened_as(device: &Device, word: &str, unopened: kept::Unopened) -> Failure {
    let name = &device.name;
    let file = kept_file(device);
    let its = file.as_deref().unwrap_or("its file");
    let forget = |failure: Failure| match &file {
        Some(file) => failure.try_this(format!("rm {file} && {}", again(device, word))),
        None => failure,
    };
    match unopened {
        kept::Unopened::Unseen(error) => Failure::new(
            Exit::Failed,
            format!("what {name} allowed can't be looked at"),
        )
        .because(format!("{its}: {error}")),
        kept::Unopened::Unrun(error) => Failure::new(
            Exit::Failed,
            format!("net couldn't run systemd-creds to open what {name} allowed"),
        )
        .because(format!(
            "{error}; systemd-creds comes with systemd, and opens the TV's token for this \
             account alone"
        )),
        kept::Unopened::Unserved => Failure::new(
            Exit::Failed,
            format!("net couldn't open what {name} allowed"),
        )
        .because(format!(
            "systemd-creds can't seal or open anything for this account now, so {its} isn't to \
             blame; a fenced session may be kept from the credential service, so press from \
             outside it"
        )),
        kept::Unopened::Unsealed => forget(
            Failure::new(Exit::Failed, format!("what {name} allowed can't be opened")).because(
                format!(
                    "systemd-creds couldn't open {its}, so it was sealed on another machine or for \
                 another account, or it's damaged; removing it means pressing Allow on the TV \
                 again"
                ),
            ),
        ),
        kept::Unopened::Unread => forget(
            Failure::new(
                Exit::Failed,
                format!("what {name} allowed doesn't read as a TV's"),
            )
            .because(format!(
                "{its} opened but holds no token and pin; removing it means pressing Allow on \
                 the TV again"
            )),
        ),
    }
}

/// Where what the TV allowed is kept, as a word for the shell.
fn kept_file(device: &Device) -> Option<String> {
    let mac = device.macs.first()?;
    let file = kept::file_in(&kept::folder().ok()?, mac);
    Some(terminal_kit::failure::shell_word(&file.display().to_string()).into_owned())
}

/// Pressing the same key again, as a try line.
fn again(device: &Device, word: &str) -> String {
    format!("home devices {} press {}", word_for(device), key_word(word))
}

/// Why a key wasn't pressed, in the three parts every failure has.
fn refused(device: &Device, word: &str, why: remote::Why) -> Failure {
    let name = &device.name;
    let again = again(device, word);
    match why {
        remote::Why::Unreachable(error) => {
            Failure::new(Exit::Unavailable, format!("{name} didn't answer"))
                .because(format!("it's asleep or off ({error})"))
                .try_this(format!("home devices {} wake", word_for(device)))
        }
        // No command is offered: forgetting the pin trusts whatever answers
        // next, which is right only once the TV itself was reset.
        remote::Why::NotTheTv => {
            let what = format!("what answered at {name}'s address isn't the TV that allowed this");
            let its = kept_file(device).unwrap_or_else(|| "its file".to_owned());
            Failure::new(Exit::Refused, what).because(format!(
                "its certificate isn't the one kept in {its}; a TV reset to its factory \
                 settings makes a new one, so remove that file only once the TV was reset, \
                 since forgetting it trusts whatever answers next"
            ))
        }
        remote::Why::Refused => Failure::new(Exit::Refused, format!("{name} refused this machine"))
            .because(
                "it was told Deny; it asks again once this machine is taken off its Device \
                 Connection Manager's list",
            )
            .try_this(again),
        remote::Why::Forgotten => Failure::new(
            Exit::Refused,
            format!("{name} no longer allows this machine"),
        )
        .because(
            "it refused the token it handed, so net forgot it and the next press asks \
                     Allow on its screen again; if it was told Deny, take this machine off its \
                     Device Connection Manager's list first",
        )
        .try_this(again),
        remote::Why::Unanswered => {
            Failure::new(Exit::Refused, format!("{name} didn't allow this machine"))
                .because(format!(
                    "it asks on its own screen, and nobody pressed Allow before it stopped \
                     asking, or it said nothing for {} s",
                    remote::ALLOWED.as_secs()
                ))
                .try_this(again)
        }
        remote::Why::Broke(error) => Failure::new(Exit::TryAgain, format!("{name} broke off"))
            .because(error)
            .try_this(again),
        remote::Why::Unlike(error) => Failure::new(
            Exit::Failed,
            format!("what answered at {name}'s address doesn't speak as a Samsung TV does"),
        )
        .because(error),
    }
}

/// `home devices <name> wake`: wakes the TV from standby, waiting until it
/// answers as awake or `WOKEN` passes. A TV eero gives no address is sent
/// its wake all the same, by its hardware address alone, but can't be
/// heard waking. `network` is the record the TV was found in, which says
/// whether this machine is home; away, nothing is sent.
pub fn wake(context: &Context, network: &Network, device: &Device) -> Result<(), Failure> {
    let heard = woken(context, network, device)?;
    said(
        context,
        &woken_answer(device, heard),
        &woken_line(device, heard),
    )
}

/// What a terminal is told of `device`'s wake, by whether it was heard.
fn woken_line(device: &Device, heard: bool) -> String {
    let name = terminal_kit::layout::spaced(&device.name);
    if heard {
        format!("{name} is awake.\n")
    } else {
        format!("Sent {name} its wake; eero gives it no address, so net can't hear it wake.\n")
    }
}

/// Wakes the TV, as `wake` does but saying nothing of it once it woke.
/// Whether it was heard waking, by its own page: one eero gives no
/// address can't be, and another box's page saying on isn't it.
fn woken(context: &Context, network: &Network, device: &Device) -> Result<bool, Failure> {
    let mac = television(device, allowed_before)?;
    let address = address(device);
    let away_now = off_home_now(network);
    let name = &device.name;
    let waiting = (address.is_some() && !away_now)
        .then(|| context.wait(&format!("waking {name}")).ok())
        .flatten();
    let came = waking(
        away_now,
        mac,
        address,
        Instant::now() + WOKEN,
        || wake::send(mac, address),
        paged,
    );
    let woke = match came {
        Ok(Waking::Unaddressed) => Ok(false),
        Ok(Waking::Heard) => Ok(true),
        Ok(Waking::Unheard { stranger }) => Err(unwoken(device, stranger)),
        Err(Unsent::Away) => Err(away(format!("{name} can't be sent its wake"))),
        Err(Unsent::Failed(error)) => Err(Failure::new(
            Exit::Failed,
            format!("{name} couldn't be sent its wake"),
        )
        .because(error.to_string())),
    };
    if let Some(waiting) = waiting {
        let _ = match &woke {
            Ok(_) => waiting.done(&format!("{name} is awake")),
            Err(_) => waiting.failed(&format!("{name} didn't wake")),
        };
    }
    woke
}

/// Why `device` sent its wake wasn't heard waking: it answered nothing,
/// or a `stranger` answered at its address.
fn unwoken(device: &Device, stranger: bool) -> Failure {
    let failure = Failure::new(Exit::Unavailable, format!("{} didn't wake", device.name));
    if stranger {
        return failure
            .because(
                "what answered at its address isn't it: another box eero has given the address \
                 to, or the TV on a cable, whose page gives only its Wi-Fi hardware address",
            )
            .try_this("net");
    }
    failure
        .because(format!(
            "it answered nothing for {} s; a TV on Wi-Fi hears a wake only with Power On with \
             Mobile on, in its network settings",
            WOKEN.as_secs()
        ))
        .try_this(format!("home devices {} wake", word_for(device)))
}

/// What a wake sent came to: no address to hear it at, heard by the TV's
/// own page, or unheard, `stranger` where another box answered at its
/// address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Waking {
    Unaddressed,
    Heard,
    Unheard { stranger: bool },
}

/// Why no wake was sent.
#[derive(Debug)]
enum Unsent {
    /// This machine is likely away from home.
    Away,
    /// The first send failed, as said.
    Failed(std::io::Error),
}

/// The wake for the TV with hardware address `mac`, at eero's last
/// `address` for it. Nothing is sent while this machine is likely `away`,
/// as a standby presses nothing then: a stranger's network would carry
/// the TV's hardware address, and a stranger's box answer at its address.
/// Otherwise `send` goes and `page` is asked at the address until `until`,
/// as `heard_waking` asks, the wake heard only by a page `on_as` the TV.
fn waking(
    away: bool,
    mac: &str,
    address: Option<IpAddr>,
    until: Instant,
    mut send: impl FnMut() -> std::io::Result<()>,
    mut page: impl FnMut(IpAddr, Duration) -> Option<String>,
) -> Result<Waking, Unsent> {
    if away {
        return Err(Unsent::Away);
    }
    send().map_err(Unsent::Failed)?;
    let Some(address) = address else {
        return Ok(Waking::Unaddressed);
    };
    let mut stranger = false;
    let heard = heard_waking(
        until,
        |longest| {
            page(address, longest).is_some_and(|said| {
                stranger |= !samsung::answered_by(&said, mac);
                on_as(&said, mac)
            })
        },
        // The first send's failure was said; one failing later leaves the
        // sends before it standing.
        || {
            let _ = send();
        },
    );
    Ok(if heard {
        Waking::Heard
    } else {
        Waking::Unheard { stranger }
    })
}

/// Asks `awake` until the TV says it's on or `until` passes, each ask at
/// most `ASKED` and about `APART` after the last, calling `again` before
/// every ask but the first. A magic packet is one broadcast frame, which
/// Wi-Fi sends unacknowledged, so one can be lost on its way to a TV in
/// standby: Joel's TV slept through a single wake on 13 Dec and woke to
/// the same packet sent again.
fn heard_waking(
    until: Instant,
    mut awake: impl FnMut(Duration) -> bool,
    mut again: impl FnMut(),
) -> bool {
    loop {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return false;
        }
        if awake(left.min(ASKED)) {
            return true;
        }
        std::thread::sleep(until.saturating_duration_since(Instant::now()).min(APART));
        again();
    }
}

/// `net.woken/1`: which TV was sent its wake, and whether it was heard
/// waking.
fn woken_answer(device: &Device, heard: bool) -> Value {
    json!({"schema": "net.woken/1", "device": device.id, "heard": heard})
}

/// Whether `page` is the TV with hardware address `mac` saying it's on.
/// Another box at its address, another Samsung TV among them, says
/// nothing of it, as the round holds the same page to the same address.
fn on_as(page: &str, mac: &str) -> bool {
    samsung::answered_by(page, mac) && samsung::on_now(page)
}

/// The page at a TV's `address`, asked as the daemon asks it, for
/// `longest` at most and following no redirect; none where nothing
/// answered it whole.
fn paged(address: IpAddr, longest: Duration) -> Option<String> {
    let agent: ureq::Agent = crate::sources::unproxied()
        .timeout_global(Some(longest))
        .max_redirects(0)
        .build()
        .into();
    agent
        .get(&samsung::url(&address.to_string()))
        .call()
        .and_then(|mut answer| {
            answer
                .body_mut()
                .with_config()
                .limit(samsung::LONGEST)
                .read_to_string()
        })
        .ok()
}

/// Why a TV's apps weren't listed, or one opened or closed, when the TV
/// didn't answer: likely in standby, which waking ends.
fn unanswered(device: &Device, why: &str) -> Failure {
    Failure::new(Exit::Unavailable, format!("{} didn't answer", device.name))
        .because(format!("{why}; a TV in standby answers nothing"))
        .try_this(format!("home devices {} wake", word_for(device)))
}

/// Why a TV wasn't acted on, or its apps not listed, where what answers
/// at its address isn't it: `what` it answered where a TV gives its page,
/// or none where its page doesn't give the hardware address eero lists
/// the TV by.
fn stranger(device: &Device, what: Option<String>) -> Failure {
    let name = &device.name;
    Failure::new(
        Exit::Unavailable,
        format!("what answers at {name}'s address isn't it"),
    )
    .because(what.map_or_else(
        || {
            "it doesn't give the hardware address eero lists the TV by, so it may be another \
             box given that address; a TV on a cable gives only its Wi-Fi one"
                .to_owned()
        },
        |what| format!("{what} where a TV gives its page, so it may be another box"),
    ))
    .try_this(format!("home devices {}", word_for(device)))
}

/// The answer as JSON when asked for, and otherwise the line.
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

/// The key's own word, as the list has it, for a word typed in any case.
fn key_word(word: &str) -> String {
    word.to_ascii_lowercase()
}

/// The key as a sentence says it: volume up, not volume-up.
fn spoken(word: &str) -> String {
    key_word(word).replace('-', " ")
}

/// The device as a try line names it: by its id, which `views::find_at`
/// takes first, so the line reaches this device even where another
/// shares its name. The id alone, without `views::naming`'s word for a
/// shared one, since a TV's id is its hardware address (`mac:`), one to
/// a device; only eero's nodes, which are never TVs, share an id.
fn word_for(device: &Device) -> String {
    terminal_kit::failure::shell_word(&device.id).into_owned()
}

#[cfg(test)]
#[path = "mod_tests.rs"]
pub(crate) mod tests;
