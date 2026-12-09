//! wifid joins Wi-Fi networks and finds the ones that want a sign-in.
//!
//! It starts by giving networkd a file for every network the launcher
//! saved, then gives wpa_supplicant every saved network on every card and
//! lets it choose which to join. It gives a card networkd finds later the
//! same, and every card again whenever wpa_supplicant starts again. A card
//! that already holds a network as wanted keeps it, so wifid starting
//! again never takes a card off the network it's on. A card that's been
//! looking for networks too long with a saved one in range is told to join
//! it (stall.rs). A card moved between a network's access points is
//! followed until it's there, somewhere else or lost, and how long that took
//! said (arrive.rs). Each change of access point begun during a call, by
//! wifid, Joel, the point or wpa_supplicant, is said with how long the
//! card's traffic stopped for it (cost.rs).
//!
//! Once a card's network reaches beyond itself, as networkd sees it, wifid
//! checks whether it really does or wants a sign-in first. It checks again
//! whenever the card moves to another network or is handed other DNS
//! servers, as the machine wakes, when asked, and on a timer the verdict
//! sets.
//!
//! It answers the shell over varlink, as io.jitsusama.Wifi (service.rs),
//! with what it knows of each card, every saved network and the networks in
//! the air, which wpa_supplicant says as it hears them. It serves the
//! launcher its Wi-Fi rows ready, worded in the launcher's own vocabulary,
//! on a second socket (face.rs, rows.rs), so the shell only draws them.

mod acts;
mod address;
mod air;
mod arrive;
mod boot;
mod calling;
mod card;
mod check;
mod choose;
mod cli;
mod cost;
mod detail;
mod echo;
mod face;
mod fading;
mod frequencies;
mod learn;
mod link;
mod look;
mod lookup;
mod measure;
mod moves;
mod network;
mod nl80211;
mod others;
mod page;
mod parts;
mod radio;
mod rfkill;
mod rows;
mod scans;
mod secret;
mod seen;
mod service;
mod stall;
mod state;
mod store;
mod supplicant;
mod syntax;
mod transition;
mod vault;
mod warned;
mod words;
mod worse;

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::error::Error;
use std::fs::{self, OpenOptions};
use std::future;
use std::io::{self, Read, Write};
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use futures_util::StreamExt;
use tokio::sync::{mpsc, watch};
use tokio::time::{Duration, Instant, MissedTickBehavior, sleep_until};
use zbus::fdo::{DBusProxy, NameOwnerChanged, PropertiesProxy};
use zbus::names::{InterfaceName, WellKnownName};
use zbus::proxy::CacheProperties;
use zbus::zvariant::{self, ObjectPath, OwnedObjectPath, OwnedValue};
use zbus::{Connection, MatchRule, MessageStream, proxy};
use zlink::Server;

use address::AddressKey;
use air::AccessPoint;
use arrive::{Arrivals, Short, Unreached};
use card::Card;
use check::{Checker, Settings, Verdict};
use cost::Costs;
use detail::Polled;
use face::Face;
use frequencies::Avoided;
use learn::Learned;
use link::Link;
use look::{Again, Ended, Looked, Looks, Since};
use network::{Account, Address, Inner, Method, Network, Security};
use others::Others;
use scans::Scans;
use secret::{Credentials, Secrets};
use seen::Seen;
use service::{Ask, Refused, Scanning, Stage, Wifi};
use stall::Stalls;
use state::{Progress, Reach, State, Trouble};
use store::{Saved, Store};
use supplicant::{InterfaceProxy, Join, JoinableProxy, Step, SupplicantProxy};
use transition::{Heed, Request};
use warned::{Boot, Warned};
use worse::Worse;

/// Where wifid keeps what it must remember between starts.
const STATE: &str = "/var/lib/wifid";

/// Where wifid keeps what it must remember between starts but never past
/// the machine's: its runtime folder, which systemd keeps as it restarts.
const KEPT: &str = "/run/wifid/kept";

/// What every card wpa_supplicant is given starts from.
const CARD_SETTINGS: &str = "/etc/wpa_supplicant/interface.conf";

/// The bits of the card's own address a look for networks keeps, laid over
/// it by the driver: only that the address is one card's, as the kernel
/// insists, and how it's given out. The rest is new for every look.
const LOOKING_MASK: [u8; 6] = [0x03, 0, 0, 0, 0, 0];

/// How long a card has to join a network the shell asked for.
const JOINING: Duration = Duration::from_secs(45);

/// How many accounts that let wpa_supplicant's name go are passed over,
/// the newest kept: their queued signals drain within a tick or two.
const DEPARTED: usize = 4;

/// What wpa_supplicant answers a disconnect with for a card it isn't
/// joining or on (`dbus_new_handlers.c`, 2.12).
const NOT_CONNECTED: &str = "fi.w1.wpa_supplicant1.NotConnected";

/// What wpa_supplicant answers a move to an access point it no longer
/// holds, having not heard it for 180 s (`wpas_dbus_handler_roam` in
/// hostap's `dbus_new_handlers.c`): the name every bad argument shares,
/// and words only this case says.
const INVALID_ARGS: &str = "fi.w1.wpa_supplicant1.InvalidArgs";
const BSS_FORGOTTEN: &str = "Target BSS not found";

/// wpa_supplicant's name on the bus.
const SUPPLICANT: WellKnownName<'static> =
    WellKnownName::from_static_str_unchecked("fi.w1.wpa_supplicant1");

/// Which pages the check asks.
const SETTINGS: &str = "/etc/wifid/wifid.conf";

/// The frequencies each network's cards are kept off (frequencies.rs).
const AVOIDED: &str = "/etc/wifid/avoid.json";

/// The certificate authorities the machine trusts.
const CERTIFICATES: &str = "/etc/ssl/certs/ca-certificates.crt";

/// logind, which says when the machine sleeps and wakes.
#[proxy(
    interface = "org.freedesktop.login1.Manager",
    default_service = "org.freedesktop.login1",
    default_path = "/org/freedesktop/login1"
)]
trait Login {
    #[zbus(signal)]
    fn prepare_for_sleep(&self, start: bool) -> zbus::Result<()>;
}

fn main() -> ExitCode {
    terminal_kit::main(&cli::help(), env!("CARGO_PKG_VERSION"), |context| {
        cli::words(&context.args)?;
        // The runtime #[tokio::main(flavor = "current_thread")] builds,
        // which the work main.rs spawns leans on.
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|error| stopped(&error))?
            .block_on(run())
            .map_err(|error| stopped(&*error))
    })
}

/// How a run that stopped ends: 1, saying why.
fn stopped(error: &dyn std::error::Error) -> terminal_kit::Failure {
    terminal_kit::Failure::new(terminal_kit::Exit::Failed, "wifid stopped")
        .because(error.to_string())
}

/// A stream read on a task of its own, so zbus always has room for what it
/// hears. zbus stops reading the bus while any stream it feeds is full, and
/// so stops handing back replies, so a loop waiting on a reply while its own
/// streams go unread would wait forever.
fn drained<S>(stream: S) -> mpsc::UnboundedReceiver<S::Item>
where
    S: futures_util::Stream + Send + 'static,
    S::Item: Send + 'static,
{
    let (sending, drained) = mpsc::unbounded_channel();
    tokio::spawn(async move {
        let mut stream = std::pin::pin!(stream);
        while let Some(item) = stream.next().await {
            // Nobody reads any more once wifid is stopping.
            if sending.send(item).is_err() {
                return;
            }
        }
    });
    drained
}

async fn run() -> Result<(), Box<dyn Error>> {
    let store = Store {
        declared: PathBuf::from("/etc/systemd/network"),
        saved: Path::new(STATE).join("networks"),
        runtime: PathBuf::from("/run/systemd/network"),
        defaults: PathBuf::from("/etc/systemd/network/90-wifi.network"),
    };
    fs::create_dir_all(&store.saved)?;
    fs::create_dir_all(&store.runtime)?;
    // Nothing wifid can do without stops it: a network it can't give
    // networkd a file for still joins, under the Wi-Fi defaults.
    if let Err(error) = store.give_networkd_all() {
        eprintln!("<3>can't give networkd the saved networks' files: {error}");
    }
    let key = AddressKey::kept_in(&Path::new(STATE).join("address-key")).or_else(|error| {
        eprintln!("<3>{error}; every network sees a new address until wifid starts again");
        AddressKey::for_now()
    })?;
    let secrets = Secrets::new(Credentials::system(), &Path::new(STATE).join("vault.cred"));
    let seen = RefCell::new(Seen::kept_in(&Path::new(STATE).join("seen")));
    // The vault's key is the one thing opened through the TPM, however
    // many networks are saved. The TPM takes a second or two over each
    // sealed secret and takes them in turns, so two asked at once both
    // finish late, and the login keyring asks for its own as the session
    // starts. So wifid asks the moment it starts, beside everything else it
    // sets up, rather than once it has a card to give networks to.
    let ((), served) = tokio::join!(secrets.ready(&store), serve(&store, &key, &secrets, &seen));
    served
}

/// The account holding wpa_supplicant's name, asked of the bus itself,
/// which starts nothing; none while it isn't running, or where the bus
/// can't say, which is said.
async fn supplicant_owner(owners: &DBusProxy<'_>) -> Option<String> {
    match owners.get_name_owner(SUPPLICANT.into()).await {
        Ok(owner) => Some(owner.to_string()),
        Err(zbus::fdo::Error::NameHasNoOwner(_)) => None,
        Err(error) => {
            eprintln!("<4>can't ask the bus who runs wpa_supplicant: {error}");
            None
        }
    }
}

/// Joins the bus, gives wpa_supplicant the cards and follows them, and
/// answers the shell, until there's nothing left to hear.
async fn serve(
    store: &Store,
    key: &AddressKey,
    secrets: &Secrets,
    seen: &RefCell<Seen>,
) -> Result<(), Box<dyn Error>> {
    let bus = Connection::system().await?;
    // networkd reads the files anyway when it next starts.
    if let Err(error) = reload_networkd(&bus).await {
        eprintln!("<4>can't ask networkd to read its files again: {error}");
    }

    let owners = DBusProxy::new(&bus).await?;
    let changes = drained(owners.receive_name_owner_changed().await?);
    let supplicant = SupplicantProxy::new(&bus).await?;
    let state = watch::Sender::new(State::default());
    // Whether Joel's on a call, as his session tells the rows socket.
    let calling = watch::Sender::<calling::Calling>::default();
    let arrivals = RefCell::new(Arrivals::default());
    // A switch restarts wifid, and the hand-over below would hold a card
    // to the point it's on, so each warning still lasting is taken in
    // first: one forgotten held the card to a point about to drop it.
    let warned = RefCell::new(take_in_warnings(
        &Path::new(KEPT).join("warned"),
        clocks_now(),
        &arrivals,
        &state,
    ));
    let wifid = Wifid {
        bus: &bus,
        supplicant: &supplicant,
        store,
        key,
        secrets,
        avoided: &avoided(),
        seen,
        arrivals: &arrivals,
        costs: &RefCell::new(Costs::new(calling.subscribe())),
        warned: &warned,
        state: &state,
        picked: RefCell::default(),
        held: RefCell::default(),
        readied: RefCell::default(),
        astray: RefCell::default(),
        alone: RefCell::default(),
        stopped: RefCell::default(),
        leaving: RefCell::default(),
        scans: RefCell::new(Scans::new(scans::machine())),
    };
    wifid.add_cards().await;

    // Followed before the access points are first read, so none heard
    // meanwhile is missed. Any account on the laptop may send a signal
    // under wpa_supplicant's path, as the system bus lets any broadcast
    // one through, so each is taken only from wpa_supplicant as it runs
    // now (`Air::take_in`), but for a card beginning to look, since the VM
    // test says a card is scanning so, no radio there ever hanging a look
    // (2026-11-20). That's taken only of a card holding no network and in
    // no move, so such an account can have a card it says has looked too
    // long told to join a network it saved, and nothing more: not one Joel
    // took off its network, which `nudge` leaves be until it joins again.
    let rule = MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .path_namespace("/fi/w1/wpa_supplicant1")?
        .build();
    let signals = drained(MessageStream::for_match_rule(rule, &bus, None).await?);
    let owner = supplicant_owner(&owners).await;
    let mut air = Air::new(state.clone(), seen, &arrivals, wifid.costs, owner);
    air.hear_all(&bus, &supplicant).await;
    wifid.settle_joins().await;

    let rule = MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .interface("org.freedesktop.DBus.Properties")?
        .member("PropertiesChanged")?
        .path_namespace("/org/freedesktop/network1/link")?
        .build();
    let links = drained(MessageStream::for_match_rule(rule, &bus, None).await?);
    let sleeps = drained(
        LoginProxy::new(&bus)
            .await?
            .receive_prepare_for_sleep()
            .await?,
    );
    let mut networks = Networks::new(state.clone());
    let (asks, taken) = mpsc::channel(1);
    if let Err(error) = learn::let_go_of_before(Path::new(STATE)) {
        eprintln!("<4>can't let go of the hours learned before: {error}");
    }
    if let Err(error) = worse::let_go_of_before(Path::new(KEPT)) {
        eprintln!("<4>can't let go of the points found worse before: {error}");
    }
    // How well each access point carries, measured from where the machine
    // is, and the card moved to one carrying better (moves.rs), with what
    // each carried at each hour kept for a trusted network (learn.rs), and
    // the points found worse on one kept past a restart (worse.rs).
    let measuring = tokio::spawn(measure::follow(
        state.subscribe(),
        calling.subscribe(),
        asks.clone(),
        Learned::kept_in(&Path::new(STATE).join(learn::FILE)),
        found_worse_before(&Path::new(KEPT).join(worse::FILE)),
    ));
    let watching = watch::Sender::new(0);
    let wifi = Wifi {
        state: state.subscribe(),
        asked: networks.asked.clone(),
        asks,
        watching: watching.clone(),
        calling,
    };
    // Every card there is now was given wpa_supplicant above.
    networks.follow_all(all_links(&bus).await);
    let heard = Heard {
        owners: changes,
        signals,
        links,
        sleeps,
        asks: taken,
        watching: watching.subscribe(),
    };
    tokio::select! {
        result = follow(&wifid, air, networks, heard) => result,
        result = answer(wifi) => result,
        why = measuring_stopped(measuring) => Err(why),
    }
}

/// Why wifid stops once its measuring does. `measure::follow` runs as long
/// as wifid does, so it ends only by panicking, as `learn::booted` does
/// where the boot clock can't be read. Left running without it, wifid would
/// never move a card again and nothing would say so; stopping says why in
/// the journal, and systemd starts it again (`Restart`).
async fn measuring_stopped(measuring: tokio::task::JoinHandle<()>) -> Box<dyn Error> {
    match measuring.await {
        Ok(()) => "measuring the access points ended".into(),
        Err(error) => format!("measuring the access points stopped: {error}").into(),
    }
}

/// What wifid hears, each read on a task of its own, and what the shell
/// asks of it.
struct Heard {
    /// Names on the bus changing hands, as wpa_supplicant or networkd
    /// starts again.
    owners: mpsc::UnboundedReceiver<NameOwnerChanged>,
    /// Every signal of wpa_supplicant's.
    signals: mpsc::UnboundedReceiver<zbus::Result<zbus::Message>>,
    /// networkd's links changing.
    links: mpsc::UnboundedReceiver<zbus::Result<zbus::Message>>,
    /// The machine going to sleep and waking.
    sleeps: mpsc::UnboundedReceiver<PrepareForSleep>,
    /// What only wifid's main loop can do for the shell.
    asks: mpsc::Receiver<Ask>,
    /// How many are asking for a network in detail.
    watching: watch::Receiver<u32>,
}

/// Follows everything wifid hears and is asked until there's nothing left
/// to hear: the cards, their networks, the radios and the shell's joins.
async fn follow(
    wifid: &Wifid<'_>,
    mut air: Air<'_>,
    mut networks: Networks,
    heard: Heard,
) -> Result<(), Box<dyn Error>> {
    let Heard {
        mut owners,
        mut signals,
        mut links,
        mut sleeps,
        mut asks,
        mut watching,
    } = heard;
    let (bus, state) = (wifid.bus, wifid.state);
    let mut joining: Option<Joining> = None;
    let mut watched = state.subscribe();
    let mut switched = switches();
    let mut radios = rfkill::Switches::default();
    let mut polling = tokio::time::interval(POLLING);
    polling.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let mut kernel: Option<nl80211::Nl80211> = None;
    loop {
        let deadline = joining.as_ref().map(|joining| joining.deadline);
        let stalled = air.stalls.due();
        let unreached = wifid.arrivals.borrow().due();
        let unlooked = air.looks.due();
        tokio::select! {
            Some(change) = owners.recv() => {
                wifid.owner_changed(&change, &mut air, &mut networks).await;
            }
            Some(Ok(message)) = links.recv() => wifid.link_changed(&message, &mut networks).await,
            Some(Ok(message)) = signals.recv() => {
                take_signal(wifid, &mut air, joining.as_ref(), &message).await;
            }
            Some(event) = switched.recv() => {
                let was = radios.on();
                radios.take_in(event);
                change(state, |state| state.radio(radios.on()));
                // However the radio went off, each card went off the air
                // as asked, so no step it takes then is a change of point.
                if was && !radios.on() {
                    let cards = wifid.cards_on(None);
                    let said = wifid.costs.borrow_mut().radio_off(cards, Instant::now());
                    cost::told(said);
                }
                // The kernel takes every card's link down as its radio
                // goes off, and wpa_supplicant brings them back up only
                // when it can trace every Wi-Fi switch to its radio, so
                // networkd sets each up again however the radios came
                // back on.
                if !was && radios.on() {
                    for card in &all_links(bus).await.cards {
                        if let Err(error) = reconfigure(bus, card.index).await {
                            eprintln!("<4>can't have networkd bring {} up: {error}", card.name);
                        }
                    }
                }
            }
            Some(ask) = asks.recv() => wifid.take(ask, &mut joining, &networks, &air).await,
            Ok(()) = watched.changed(), if joining.is_some() => {
                if let Some(ongoing) = joining.take() {
                    joining = wifid.advance(ongoing).await;
                }
            }
            () = until(deadline), if joining.is_some() => {
                if let Some(late) = joining.take() {
                    wifid.settle(late, Err(Refused::TimedOut)).await;
                }
            }
            // A join the shell asked for is followed on its own.
            () = until(stalled), if stalled.is_some() => {
                for (card, looked) in air.stalls.nudge(Instant::now()) {
                    if joining.is_none() {
                        wifid.nudge(&card, looked, &mut air).await;
                    }
                }
            }
            // A warned card whose look never ends is let go in time,
            // rather than kept to a point that drops it. What wpa_supplicant
            // has said is taken in first, as for a move's time below: a
            // look's end still queued would otherwise be judged too late,
            // and the card let go rather than moved to what it heard.
            () = until(unlooked), if unlooked.is_some() => {
                take_queued(wifid, &mut air, joining.as_ref(), &mut signals).await;
                let joining = joining.as_ref().map(|joining| joining.card.as_str());
                looks_lapsed(wifid, &mut air, joining).await;
            }
            () = until(unreached), if unreached.is_some() => {
                // What wpa_supplicant has said is taken in before a move's
                // time is judged: a move that completed as its time ran
                // out, the signal still queued, would otherwise be sent
                // back off the point it reached. One still on its way
                // across the bus isn't taken in, so `overdue`
                // asks wpa_supplicant where each card is before acting.
                take_queued(wifid, &mut air, joining.as_ref(), &mut signals).await;
                let joining = joining.as_ref().map(|joining| joining.card.as_str());
                wifid.overdue(joining, Instant::now()).await;
            }
            _ = polling.tick(), if *watching.borrow() > 0 => {
                poll(bus, wifid.supplicant, &mut kernel, state).await;
            }
            Ok(()) = watching.changed() => {
                if *watching.borrow_and_update() == 0 {
                    change(state, State::unpolled);
                } else {
                    polling.reset_immediately();
                }
            }
            Some(sleep) = sleeps.recv() => {
                let keep_offs = (wifid.warned, wifid.arrivals, wifid.state);
                take_sleep(&sleep, keep_offs, &networks.asked);
            }
            else => return Ok(()),
        }
    }
}

/// Whether logind's word of sleep says the machine is waking: it says
/// `start` as the machine goes to sleep, and its end as it wakes.
fn wakes(sleep: &PrepareForSleep) -> bool {
    sleep.args().is_ok_and(|args| !args.start)
}

/// Where a keep-off is timed again as the machine wakes: the warnings
/// kept, what the moves keep off and what the chooser keeps off.
type KeepOffs<'a> = (
    &'a RefCell<Warned>,
    &'a RefCell<Arrivals>,
    &'a watch::Sender<State>,
);

/// Takes in logind's word that the machine goes to sleep or wakes: as it
/// wakes, each keep-off is timed again by its warning and every network
/// is checked again (`asked`); either way, which cables reached is
/// forgotten, so none falls across a sleep (`State::slept`). Over
/// the parts it touches rather than `Wifid`, which holds the buses, so a
/// test can drive it.
fn take_sleep(sleep: &PrepareForSleep, keep_offs: KeepOffs<'_>, asked: &watch::Sender<u64>) {
    change(keep_offs.2, State::slept);
    if wakes(sleep) {
        retime_warnings(keep_offs, clocks_now());
        asked.send_modify(|asked| *asked += 1);
    }
}

/// Times each keep-off again by the warning kept of it, as the machine
/// wakes, `clocks` being now on both clocks as `clocks_now` reads them. A
/// point's warning runs by the point's own clock, which went on as the
/// laptop slept, but an `Instant` stops then, so a keep-off timed by one
/// outlasted the point's word by the sleep, and ended later than the same
/// warning read back after a restart (warned.rs). A keep-off whose warning
/// couldn't be kept stays as it was.
fn retime_warnings((warned, arrivals, state): KeepOffs<'_>, clocks: io::Result<(Instant, Boot)>) {
    let (now, boot) = match clocks {
        Ok(clocks) => clocks,
        Err(error) => {
            eprintln!(
                "<4>can't time the keep-offs again as wifid wakes, as it can't read the boot \
                 clock: {error}"
            );
            return;
        }
    };
    for (card, point, until) in warned.borrow().ends(now, boot) {
        arrivals.borrow_mut().retimed(&card, &point, until);
        change(state, |state| state.retimed(&card, &point, until));
        let left = until.saturating_duration_since(now);
        if !left.is_zero() {
            let left = minutes_more(left);
            println!("<7>{card} keeps off {point} for {left}, timed as it woke");
        }
    }
}

/// Takes in every signal of wpa_supplicant's queued now, once the tasks
/// that read the bus have had their turn. Only what's queued now is, so
/// signals coming without end can't hold off what waits on them.
async fn take_queued(
    wifid: &Wifid<'_>,
    air: &mut Air<'_>,
    joining: Option<&Joining>,
    signals: &mut mpsc::UnboundedReceiver<zbus::Result<zbus::Message>>,
) {
    tokio::task::yield_now().await;
    for _ in 0..signals.len() {
        if let Ok(Ok(message)) = signals.try_recv() {
            take_signal(wifid, air, joining, &message).await;
        }
    }
}

/// Lets go each warned card whose look has run past its time while it's
/// still on the point that warned, and says of one that moved off it as it
/// looked that what it asked is past.
async fn looks_lapsed(wifid: &Wifid<'_>, air: &mut Air<'_>, joining: Option<&str>) {
    let lapsed = {
        let state = wifid.state.borrow();
        air.looks
            .lapsed(Instant::now(), |card| state.point_of(card))
    };
    for (card, ended) in lapsed {
        match ended {
            Ended::Moved(from) => left_as_it_looked(&card, from.as_deref()),
            Ended::Lapsed => wifid.look_lapsed(&card, joining).await,
            Ended::Unwaited | Ended::Earlier | Ended::Heed(..) => {}
        }
    }
}

/// Takes in a signal of wpa_supplicant's, then each card it says came off
/// its network, settled on one or went. A card in a join the shell asked
/// for isn't free, as the join turns its networks on as it ends.
async fn take_signal(
    wifid: &Wifid<'_>,
    air: &mut Air<'_>,
    joining: Option<&Joining>,
    message: &zbus::Message,
) {
    air.take_in(wifid.bus, message).await;
    let free = |card: &str| joining.is_none_or(|joining| joining.card != card);
    for card in std::mem::take(&mut air.tried) {
        wifid.take_off(&card, free(&card)).await;
    }
    for card in std::mem::take(&mut air.left) {
        // Dropped already, so what its point asked is past following.
        air.looks.forget(&card);
        wifid.came_off(&card, free(&card)).await;
    }
    for card in std::mem::take(&mut air.settled) {
        wifid.settled(&card, free(&card)).await;
    }
    for card in std::mem::take(&mut air.gone) {
        air.looks.forget(&card);
        wifid.gone(&card);
    }
    let joining = joining.map(|joining| joining.card.as_str());
    for card in std::mem::take(&mut air.lapsed) {
        wifid.look_lapsed(&card, joining).await;
    }
    for (card, request, looked, since) in std::mem::take(&mut air.asked) {
        if let Some(look) = wifid.asked(&card, &request, joining, looked).await {
            let begun = (look.looked, look.after);
            let first = (since, Instant::now());
            air.looks.wait(&card, request, look.from, begun, first);
        }
    }
}

/// Answers on the sockets systemd holds, for as long as wifid runs: varlink
/// on one, the launcher's rows on the other. Run by hand, with no socket,
/// it answers nobody.
async fn answer(wifi: Wifi) -> Result<(), Box<dyn Error>> {
    let service::Handed { varlink, rows } = service::handed()?;
    let face = Face::new(
        wifi.state.clone(),
        wifi.asks.clone(),
        wifi.watching.clone(),
        wifi.calling.clone(),
    );
    let rows = async move {
        let Some(listener) = rows else {
            eprintln!("<4>systemd passed no rows socket, so the launcher draws no Wi-Fi");
            return future::pending().await;
        };
        face.serve(listener).await
    };
    let Some(listener) = varlink else {
        eprintln!("<4>systemd passed no socket, so nobody can ask wifid anything");
        rows.await?;
        return Err("stopped serving rows on the socket".into());
    };
    // Ending wifid has systemd start it again, which leaves every card on
    // its network and gives the shell its answers back.
    tokio::select! {
        served = Server::new(listener, wifi).run() => served?,
        served = rows => served?,
    }
    Err("stopped answering on a socket".into())
}

/// The pages wifid.conf names; Google's, said in the journal, when it
/// can't be read.
fn settings() -> Settings {
    let read = fs::read_to_string(SETTINGS).map_err(|error| error.to_string());
    match read.and_then(|text| Settings::read(&text)) {
        Ok(settings) => settings,
        Err(reason) => {
            let missing = fs::exists(SETTINGS).is_ok_and(|exists| !exists);
            if !missing {
                eprintln!("<4>{SETTINGS}: {reason}; asking Google's pages instead");
            }
            Settings::default()
        }
    }
}

/// The frequencies avoid.json keeps each network's cards off; none, said
/// in the journal when it's there but can't be read, so every network
/// keeps every channel rather than one being lost.
fn avoided() -> Avoided {
    match fs::read_to_string(AVOIDED) {
        Ok(text) => Avoided::read(&text).unwrap_or_else(|reason| {
            eprintln!("<4>{AVOIDED}: {reason}; keeping every network on every channel");
            Avoided::default()
        }),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Avoided::default(),
        Err(error) => {
            eprintln!("<4>{AVOIDED}: {error}; keeping every network on every channel");
            Avoided::default()
        }
    }
}

/// What TLS trusts; nothing, said in the journal, when the certificates
/// can't be read, which leaves only the plain check.
fn trusted() -> Option<Arc<rustls::ClientConfig>> {
    page::trusting(Path::new(CERTIFICATES))
        .inspect_err(|error: &io::Error| {
            eprintln!("<4>{CERTIFICATES}: {error}; only the plain check will run");
        })
        .ok()
}

/// Every Wi-Fi card's network, each followed by a task of its own.
struct Networks {
    checker: Arc<Checker>,
    /// Counted up as the machine wakes and when someone asks, for every
    /// task to check its network again.
    asked: watch::Sender<u64>,
    state: watch::Sender<State>,
    followed: HashMap<i32, watch::Sender<Link>>,
}

impl Networks {
    /// None followed yet, each checked with the settings and certificates
    /// the laptop has now.
    fn new(state: watch::Sender<State>) -> Self {
        Networks {
            checker: Arc::new(Checker {
                settings: settings(),
                tls: trusted(),
            }),
            asked: watch::Sender::new(0),
            state,
            followed: HashMap::new(),
        }
    }

    /// Hands the link to its card's task, starting one for a card new to
    /// wifid, and says whether it was.
    fn follow(&mut self, link: Link) -> bool {
        change(&self.state, |state| state.follow(&link));
        if let Some(followed) = self.followed.get(&link.index) {
            followed.send_replace(link);
            return false;
        }
        let index = link.index;
        let (followed, link) = watch::channel(link);
        let checker = Arc::clone(&self.checker);
        let (asked, state) = (self.asked.subscribe(), self.state.clone());
        tokio::spawn(check_network(link, asked, checker, state));
        self.followed.insert(index, followed);
        true
    }

    /// The DNS servers the network of the card of that name handed out,
    /// unless wifid follows no such card.
    fn servers(&self, card: &str) -> Option<Vec<IpAddr>> {
        let links = self.followed.values().map(|followed| followed.borrow());
        links
            .filter(|link| link.name == card)
            .map(|link| link.dns.clone())
            .next()
    }

    /// Follows these, every Wi-Fi card there is, and stops following any
    /// other, whose task ends with it. Gives the names of the cards new to
    /// wifid.
    fn follow_all(&mut self, links: Links) -> Vec<String> {
        let Links {
            cards: links,
            cables,
        } = links;
        let mut fell = None;
        change(&self.state, |state| {
            fell = state.cables(&cables, boot::Instant::now());
        });
        if let Some(cable) = fell {
            println!(
                "<6>{cable} is still there but its cable no longer reaches beyond the machine, \
                 so for {} s no card leaves a link it hears well for the echoes it loses",
                moves::FELL_LATELY.as_secs()
            );
        }
        let there: Vec<i32> = links.iter().map(|link| link.index).collect();
        self.followed.retain(|index, _| there.contains(index));
        change(&self.state, |state| state.keep_only(&there));
        let mut new = Vec::new();
        for link in links {
            let card = link.name.clone();
            if self.follow(link) {
                new.push(card);
            }
        }
        new
    }
}

/// A name's addresses from the first of the network's servers to answer.
async fn look_up(
    card: &str,
    servers: Option<Vec<IpAddr>>,
    name: &str,
) -> Result<Vec<IpAddr>, Refused> {
    let servers = servers.ok_or(Refused::NotJoined)?;
    let mut reason = format!("{card}'s network handed out no DNS servers");
    for server in servers {
        match lookup::addresses(card, server, name).await {
            Ok(found) => return Ok(found),
            Err(error) => reason = error.to_string(),
        }
    }
    Err(Refused::Failed { reason })
}

/// Waits until then, or forever.
async fn until(deadline: Option<Instant>) {
    match deadline {
        Some(deadline) => sleep_until(deadline).await,
        None => future::pending().await,
    }
}

/// A join the shell asked for, followed until the network's reach is
/// known or the card couldn't join it.
struct Joining {
    name: String,
    card: String,
    /// Whether the join saved the network, so it's forgotten again if the
    /// card couldn't join it.
    new: bool,
    progress: mpsc::Sender<Result<Stage, Refused>>,
    said: Option<Stage>,
    deadline: Instant,
    /// How many attempts the card had made as the join began, so trouble
    /// from those is never taken for its own.
    since: u64,
}

/// What's asked of a network to keep: anything not given stays as it was,
/// or as a new network starts.
struct Wanted {
    name: String,
    security: Option<Security>,
    password: Option<String>,
    hidden: Option<bool>,
    priority: Option<i32>,
    address: Option<Address>,
    account: Option<Account>,
}

/// How wifid joins a network said to be joined so.
fn joined_by(security: state::Security) -> Security {
    match security {
        state::Security::Open => Security::Open,
        state::Security::Personal => Security::Personal,
        state::Security::Enterprise => Security::Enterprise,
    }
}

/// An account as the shell gives it: the machine's authorities prove the
/// server, and the password goes through the tunnel as the method usually
/// sends it unless the shell says otherwise.
fn given(account: service::Account) -> Account {
    let method = match account.method {
        service::Method::Peap => Method::Peap,
        service::Method::Ttls => Method::Ttls,
    };
    let inner = match (account.inner, method) {
        (Some(service::Inner::Mschapv2), _) | (None, Method::Peap) => Inner::Mschapv2,
        (Some(service::Inner::Pap), _) | (None, Method::Ttls) => Inner::Pap,
    };
    Account {
        method,
        identity: account.identity,
        anonymous_identity: account.anonymous_identity,
        server_domain: account.server_domain,
        authority: None,
        inner,
    }
}

/// The access points every card hears, kept as wpa_supplicant last
/// described each.
struct Air<'a> {
    /// By the access point's path.
    points: HashMap<String, AccessPoint>,
    state: watch::Sender<State>,
    /// Each card's name, and how far wpa_supplicant last said it had got
    /// joining a network, by its path.
    cards: HashMap<String, (String, String)>,
    seen: &'a RefCell<Seen>,
    /// The moves on their way, followed to where they end.
    arrivals: &'a RefCell<Arrivals>,
    /// What each change of access point during a call cost.
    costs: &'a RefCell<Costs>,
    /// Which cards have been looking for networks too long.
    stalls: Stalls,
    /// The cards that have just come off a network, by name, for their
    /// other networks to be turned on again.
    left: Vec<String>,
    /// The cards that have just joined a network, by name, for one that
    /// went astray as it was let go to look again.
    settled: Vec<String>,
    /// The cards that have just begun a try at a network, by name, for one
    /// Joel left between tries to be taken off it.
    tried: Vec<String>,
    /// The cards wpa_supplicant has just let go of, by name, for what a
    /// move kept of them to be forgotten.
    gone: Vec<String>,
    /// The cards their access point has just asked to move, by name, with
    /// what it asked, how far each has looked for the points it names, and
    /// since when it has looked for them, if it has.
    asked: Vec<(String, Request, Looked, Option<Since>)>,
    /// The cards whose look for what their point asked ended too late to
    /// heed it, by name, for each to be let go.
    lapsed: Vec<String>,
    /// The cards looking for the points a request names, by name, each
    /// heeding it again as its look ends.
    looks: Looks,
    /// The access point each card was last said to be at, by the card's
    /// path and the point's, as wpa_supplicant said them in turn. A join
    /// is credited to the point it was said at, since by the time wifid
    /// reads its signal the card can be on its way to another: one sent
    /// back said it reached a point it was still authenticating with
    /// (2026-11-20).
    at: HashMap<String, String>,
    /// The account holding wpa_supplicant's name now, from the bus as
    /// wifid started and from each change of hands since, so its own
    /// signals are told from another's without asking the bus each time.
    owner: Option<String>,
    /// The last few accounts that held wpa_supplicant's name and let it
    /// go, whose signals still queued are passed over: they name paths a
    /// new wpa_supplicant numbers again from nought. Those drain within a
    /// tick or two, so older ones needn't be kept.
    departed: VecDeque<String>,
    /// The cards a look another account said of was passed over for, at
    /// the step each was last said at, so a flood of such looks says one
    /// line rather than crowding wifid's own out of the journal.
    passed: HashSet<String>,
}

impl<'a> Air<'a> {
    /// Hears nothing yet, wpa_supplicant held by its owner as wifid starts,
    /// if it runs.
    fn new(
        state: watch::Sender<State>,
        seen: &'a RefCell<Seen>,
        arrivals: &'a RefCell<Arrivals>,
        costs: &'a RefCell<Costs>,
        owner: Option<String>,
    ) -> Self {
        Air {
            points: HashMap::new(),
            state,
            cards: HashMap::new(),
            seen,
            arrivals,
            costs,
            stalls: Stalls::default(),
            left: Vec::new(),
            settled: Vec::new(),
            tried: Vec::new(),
            gone: Vec::new(),
            asked: Vec::new(),
            lapsed: Vec::new(),
            looks: Looks::default(),
            at: HashMap::new(),
            owner,
            departed: VecDeque::new(),
            passed: HashSet::new(),
        }
    }

    /// Reads every access point wpa_supplicant already hears, as it does
    /// when wifid starts while it runs.
    async fn hear_all(&mut self, bus: &Connection, supplicant: &SupplicantProxy<'_>) {
        let cards = match supplicant.interfaces().await {
            Ok(cards) => cards,
            Err(error) => return eprintln!("<4>wpa_supplicant didn't list its cards: {error}"),
        };
        for card in cards {
            let points = match interface(bus, card).await {
                Ok(interface) => interface.access_points().await,
                Err(error) => Err(error),
            };
            for point in points.into_iter().flatten() {
                // One gone since it was listed needs no saying.
                if let Ok(properties) = described(bus, &point).await {
                    self.heard(point.as_str(), properties);
                }
            }
        }
    }

    /// The card hearing the network most strongly, as wpa_supplicant's path
    /// for it.
    fn strongest(&self, name: &str) -> Option<String> {
        let heard = self.points.iter().filter_map(|(path, point)| {
            let heard = point.heard().filter(|heard| heard.name == name)?;
            let (card, _) = path.split_once("/BSSs/")?;
            Some((heard.signal, card))
        });
        heard.max().map(|(_, card)| card.to_string())
    }

    /// Takes the end of a card's look, as wpa_supplicant says it. What the
    /// card heard is said before it says it's done looking, so a warned
    /// card waiting on this look hears its points by now.
    async fn looked(&mut self, bus: &Connection, path: &ObjectPath<'_>, message: &zbus::Message) {
        let Some(card) = self.named(bus, path).await else {
            return;
        };
        self.arrivals.borrow_mut().looked(&card, Instant::now());
        let succeeded = message.body().deserialize::<bool>().unwrap_or(false);
        if succeeded {
            println!("<7>{card} is done looking");
            change(&self.state, |state| state.looked(&card));
        } else {
            println!("<7>{card}'s look failed");
            change(&self.state, State::look_ended);
        }
        let serial = message.primary_header().serial_num().get();
        let on = self.state.borrow().point_of(&card);
        let ended = (serial, Instant::now());
        match self.looks.ended(&card, ended, on.as_deref(), succeeded) {
            Ended::Unwaited => {}
            Ended::Earlier => {
                println!("<7>{card} waits on its own look, as the one ended began before");
            }
            Ended::Moved(from) => left_as_it_looked(&card, from.as_deref()),
            Ended::Lapsed => self.lapsed.push(card),
            Ended::Heed(request, looked, since) => {
                self.asked.push((card, request, looked, Some(since)));
            }
        }
    }

    /// Takes in a signal of wpa_supplicant's: an access point heard, heard
    /// differently or no longer heard, a card going, a card's join going
    /// wrong, or its access point asking it to move.
    async fn take_in(&mut self, bus: &Connection, message: &zbus::Message) {
        let header = message.header();
        let (Some(path), Some(member)) = (header.path(), header.member()) else {
            return;
        };
        let sender = header.sender().map(zbus::names::UniqueName::as_str);
        if sender.is_some_and(|sender| self.departed.iter().any(|gone| gone == sender)) {
            return;
        }
        if !self.own(bus, sender).await {
            return self.said_by_another(bus, message).await;
        }
        // A change during a call that ran out its time, or outlived the
        // call, is said as wpa_supplicant next says anything.
        let lapsed = self.costs.borrow_mut().lapsed(Instant::now());
        cost::told(lapsed);
        let body = message.body();
        match member.as_str() {
            "BSSAdded" => {
                if let Ok((point, properties)) = body.deserialize::<(OwnedObjectPath, _)>() {
                    self.heard(point.as_str(), properties);
                }
            }
            "BSSRemoved" => {
                if let Ok(point) = body.deserialize::<OwnedObjectPath>() {
                    self.points.remove(point.as_str());
                    let now = boot::Instant::now();
                    change(&self.state, |state| state.heard(point.as_str(), None, now));
                }
            }
            "InterfaceRemoved" => {
                let Ok(card) = body.deserialize::<OwnedObjectPath>() else {
                    return;
                };
                self.gone_under(&format!("{}/", card.as_str()));
            }
            // Said by core.nix's patch alone (say-transition-requests.patch),
            // and taken, like every signal here, from wpa_supplicant alone.
            // One of another signature is a patch wifid wasn't built for.
            "BSSTransitionRequested" => match body.deserialize::<HashMap<String, OwnedValue>>() {
                Ok(args) => self.asked_to_move(bus, path, &args).await,
                Err(error) => println!(
                    "<4>{path} was asked to move as {}, not the a{{sv}} wifid reads: {error}",
                    body.signature()
                ),
            },
            "PskMismatch" => self.troubled(bus, path, Trouble::WrongPassword).await,
            "ScanDone" => self.looked(bus, path, message).await,
            // How an enterprise network's join went: the server proving
            // itself, then the account taken or not.
            "EAP" => {
                let Ok((status, parameter)) = body.deserialize::<(String, String)>() else {
                    return;
                };
                let trouble = match (status.as_str(), parameter.as_str()) {
                    ("remote certificate verification", "success") => return,
                    ("remote certificate verification", _) => Trouble::ServerUnproven,
                    ("completion", "failure") => Trouble::WrongPassword,
                    _ => return,
                };
                self.troubled(bus, path, trouble).await;
            }
            // Each object also says its changes under its own interface, in
            // a shape of its own, which this passes over.
            "PropertiesChanged"
                if header
                    .interface()
                    .is_some_and(|interface| interface == "org.freedesktop.DBus.Properties") =>
            {
                let changed =
                    body.deserialize::<(String, HashMap<String, OwnedValue>, Vec<String>)>();
                let Ok((interface, changed, _)) = changed else {
                    return;
                };
                match interface.as_str() {
                    "fi.w1.wpa_supplicant1.BSS" => {
                        let Some(point) = self.points.get_mut(path.as_str()) else {
                            return;
                        };
                        point.changed(changed);
                        let heard = point.heard();
                        let now = boot::Instant::now();
                        change(&self.state, |state| state.heard(path.as_str(), heard, now));
                    }
                    "fi.w1.wpa_supplicant1.Interface" => {
                        self.card_changed(bus, path, &changed).await;
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    /// Takes in another account's signal only as a card beginning to look
    /// (`serve`), and only its step, of a card holding no network and in
    /// no move, so it can't end a move, lift a hold or let a card's other
    /// networks on.
    async fn said_by_another(&mut self, bus: &Connection, message: &zbus::Message) {
        let header = message.header();
        let Some(path) = header.path() else { return };
        let changed = message
            .body()
            .deserialize::<(String, HashMap<String, OwnedValue>, Vec<String>)>();
        if header
            .member()
            .is_some_and(|member| member == "PropertiesChanged")
            && header
                .interface()
                .is_some_and(|interface| interface == "org.freedesktop.DBus.Properties")
            && let Ok((interface, changed, _)) = changed
            && begins_looking(&interface, &changed)
        {
            // A path that's none of the cards' is anyone's to make up, so
            // nothing is said of it.
            let Some((card, step)) = self.cards.get(path.as_str()) else {
                return;
            };
            let moving = self.arrivals.borrow().moving(card);
            let new = says_a_stranger_looked(step, self.stalls.counting(card));
            if let Some(changed) = stranger_look(changed, step, moving) {
                // Said apart, so the journal shows a look wpa_supplicant
                // never said, as the stall it can set off is read there.
                if new {
                    println!("<7>another account says {card} is scanning");
                }
                self.card_changed(bus, path, &changed).await;
            } else if self.passed.insert(card.clone()) {
                // Said once a step, so a look passed over as its card still
                // held a network, or was moving, shows why nothing followed.
                println!("<7>passed over a look another account said of {card}");
            }
        }
    }

    /// Whether a signal from this sender is wpa_supplicant's own. Knowing
    /// nobody, as where the ask failed as wifid started, it asks the bus
    /// again. Knowing the owner, it never does: one started since is
    /// read in its change of hands, which forgets all its signals said
    /// before, and asking for each of another account's signals would let
    /// any account slow the loop judging a move.
    async fn own(&mut self, bus: &Connection, sender: Option<&str>) -> bool {
        if said_by(sender, self.owner.as_deref()) {
            return true;
        }
        if sender.is_none() || self.owner.is_some() {
            return false;
        }
        let Ok(owners) = DBusProxy::new(bus).await else {
            return false;
        };
        if let Some(owner) = supplicant_owner(&owners).await {
            self.owner = Some(owner);
        }
        said_by(sender, self.owner.as_deref())
    }

    /// Takes in what the card at this path was asked by its access point.
    async fn asked_to_move(
        &mut self,
        bus: &Connection,
        path: &ObjectPath<'_>,
        args: &HashMap<String, OwnedValue>,
    ) {
        let Some(card) = self.named(bus, path).await else {
            return;
        };
        let Some(request) = Request::from_args(args) else {
            println!("<4>{card} was asked to move in a shape wifid can't read");
            return;
        };
        // Heeded by wpa_supplicant or a move of wifid's, the card's next
        // change is the point's.
        self.costs
            .borrow_mut()
            .asked(&card, cost::Way::Steered, Instant::now());
        // A point warns again until the card is gone, so one asked again
        // as it looks for the points named takes the newer ask as the look
        // ends, rather than stopping the look it's waiting on.
        let (from, heard, link) = hearing(&self.state.borrow(), &card);
        // One heeded without a look, as its whole network drops the card or
        // it names a point the card hears, is heeded at once rather than
        // once a look it doesn't need ends.
        let at_once = !request.needs_look(from.as_deref(), &heard, link);
        let now = Instant::now();
        let again = self
            .looks
            .asked_again(&card, &request, from.as_deref(), at_once, now);
        // Heeded as looked, the ask isn't said where it's heeded, so it's
        // said here.
        if again == Again::Lapsed {
            println!("<6>{}", request.said(&card, from.as_deref()));
            println!("<4>{card}'s look never ended in time, so this ask is heeded as looked");
        }
        match again {
            Again::Fresh | Again::Lapsed => {
                let looked = again.heeds().unwrap_or(Looked::Not);
                self.asked.push((card, request, looked, None));
            }
            Again::Kept => {
                println!("<6>{}", request.said(&card, from.as_deref()));
                println!("<7>{card} keeps to the warning it looks for, as this one warns nothing");
            }
            Again::Taken => {
                println!("<6>{}", request.said(&card, from.as_deref()));
                println!("<7>{card} heeds the newer ask once its look ends");
            }
        }
    }

    /// Takes in a join of the card at this path that landed on a signal's
    /// step, at `point` beside it where one came, and ends the move that
    /// brought it there.
    async fn join_landed(
        &mut self,
        bus: &Connection,
        path: &ObjectPath<'_>,
        card: &str,
        point: Option<&zvariant::Value<'_>>,
        now: Instant,
    ) {
        // A point beside the step is where the join landed, so it's taken
        // in as it lands rather than after.
        let at = match point {
            Some(zvariant::Value::ObjectPath(said)) => Some(joined_to(said)),
            _ => None,
        };
        change(&self.state, |state| match at {
            Some(at) => state.landed_at(card, at),
            None => state.landed(card),
        });
        let said = credited(point, self.at.get(path.as_str()).map(String::as_str));
        let on = self.joined(bus, path, said.as_deref()).await;
        self.cost_landed(card, on.as_deref(), now);
        let arrived = self.arrivals.borrow_mut().joined(card, on.as_deref(), now);
        if let Some(arrived) = arrived {
            println!("{}", arrived.said(card));
        }
        self.settled.push(card.to_owned());
    }

    /// Takes in what wpa_supplicant says changed of the card at this path:
    /// how far it's got joining a network, the access point it's at, and
    /// any status that ends its join. The access point is taken only as
    /// one of the card's own.
    async fn card_changed(
        &mut self,
        bus: &Connection,
        path: &ObjectPath<'_>,
        changed: &HashMap<String, OwnedValue>,
    ) {
        let point = changed
            .get("CurrentBSS")
            .map(|point| &**point)
            .filter(|point| of_card(path.as_str(), point));
        // Taken as wifid reads the signal, before it asks the bus anything,
        // so the time a move took isn't the time wifid took to ask what it
        // reached. Anything wifid was busy with as the signal came still
        // counts in it.
        let now = Instant::now();
        let step = changed.get("State").map(|step| &**step);
        // Whether this signal's step ended a join, so a point it names in
        // the same signal doesn't end the move again.
        let mut landed = false;
        if let Some(zvariant::Value::Str(step)) = step {
            let step = step.to_string();
            if let Some(card) = self.named(bus, path).await {
                let before = self.cards.get(path.as_str());
                let before = before.map(|(_, step)| step.clone()).unwrap_or_default();
                let join = supplicant::join_at(&before, &step);
                let left = supplicant::left_its_network(&before, &step);
                match join {
                    Join::Begins => {
                        change(&self.state, |state| state.attempting(&card));
                        self.tried.push(card.clone());
                    }
                    Join::Short => change(&self.state, |state| state.joining(&card)),
                    Join::Lands | Join::Stays => {}
                }
                if join == Join::Lands {
                    landed = true;
                    self.join_landed(bus, path, &card, point, now).await;
                } else if step != before
                    && let Some(lost) = self.arrivals.borrow_mut().step(&card, &step, now)
                {
                    println!("{}", lost.said(&card));
                }
                // Each step said, so a join that dawdles shows where.
                if step != before {
                    println!("<7>{card} is {step}");
                    self.passed.remove(&card);
                    self.cost_stepped(&card, &step, now);
                }
                self.stalls.step(&card, &step, Instant::now());
                if left {
                    self.left.push(card.clone());
                }
                self.cards.insert(path.to_string(), (card, step));
            }
        }
        let scanning = changed.get("Scanning").map(|scanning| &**scanning);
        if let Some(&zvariant::Value::Bool(scanning)) = scanning
            && let Some(card) = self.named(bus, path).await
        {
            change(&self.state, |state| state.scanning(&card, scanning));
        }
        if let Some(zvariant::Value::ObjectPath(said)) = point {
            // wpa_supplicant says only where a card's steps have got to when
            // it sends, so a move can come as a new point alone, the card
            // joined throughout.
            let bssid = self
                .points
                .get(said.as_str())
                .and_then(air::AccessPoint::heard);
            let point = joined_to(said);
            if let Some(card) = self.named(bus, path).await {
                // Kept only for a card, so a path no card has adds nothing.
                self.at.insert(path.to_string(), said.to_string());
                change(&self.state, |state| state.at(&card, point));
                let joined = self.cards.get(path.as_str());
                let joined = !landed && joined.is_some_and(|(_, step)| step == "completed");
                if let Some(heard) = bssid.as_ref().filter(|_| joined) {
                    self.cost_landed(&card, Some(&heard.bssid), now);
                }
                let arrived = bssid.filter(|_| joined).and_then(|heard| {
                    self.arrivals
                        .borrow_mut()
                        .joined(&card, Some(&heard.bssid), now)
                });
                // A move landing so ends as one landing on a completed
                // step does, its other networks on again.
                if let Some(arrived) = arrived {
                    println!("{}", arrived.said(&card));
                    self.settled.push(card.clone());
                }
            }
        }
        let steps = [
            ("AuthStatusCode", Step::Authentication),
            ("AssocStatusCode", Step::Association),
        ];
        for (property, step) in steps {
            let code = changed.get(property).map(|code| &**code);
            let Some(&zvariant::Value::I32(code)) = code else {
                continue;
            };
            // Only a status that ends a join is trouble, and the network's
            // kind only matters to WPA3.
            let said = supplicant::Trouble::from_status(step, code, Security::Personal);
            let trouble = match said {
                Some(supplicant::Trouble::WrongPassword) => Trouble::WrongPassword,
                Some(supplicant::Trouble::Refused(_)) => Trouble::TurnedAway,
                None => continue,
            };
            self.troubled(bus, path, trouble).await;
        }
    }

    /// Takes in a step the card newly took for what a change of access
    /// point during a call costs, from the point it was last said at. Taken
    /// before this signal's point, so a step off it names the point left.
    fn cost_stepped(&self, card: &str, step: &str, now: Instant) {
        let at = self.state.borrow().point_of(card);
        let mut costs = self.costs.borrow_mut();
        costs.stepped(card, step, at.as_deref(), now);
    }

    /// Takes in the card's join landing on `to` for what a change of access
    /// point during a call costs, saying the change it ends.
    fn cost_landed(&self, card: &str, to: Option<&str>, now: Instant) {
        let moved = self.costs.borrow_mut().landed(card, to, now);
        cost::told(moved);
    }

    /// Says what went wrong on the card wpa_supplicant has at this path.
    async fn troubled(&mut self, bus: &Connection, card: &ObjectPath<'_>, trouble: Trouble) {
        if let Some(name) = self.named(bus, card).await {
            change(&self.state, |state| state.troubled(&name, Some(trouble)));
        }
    }

    /// Notes the channel the card joined its network on, so a card looks
    /// there first when it next has no network, and says the access point
    /// it joined, where it's heard: the one wpa_supplicant said, by its
    /// path, or where it said none or one not heard, the one it's at now.
    async fn joined(
        &self,
        bus: &Connection,
        card: &ObjectPath<'_>,
        said: Option<&str>,
    ) -> Option<String> {
        // A point said but not yet heard, or since forgotten, is asked for
        // again rather than leave the join unnamed.
        let said = said.and_then(|point| self.points.get(point));
        let point = if let Some(point) = said {
            point
        } else {
            let current = match interface(bus, card.to_owned().into()).await {
                Ok(interface) => interface.current_access_point().await.ok(),
                Err(_) => None,
            };
            current.and_then(|point| self.points.get(point.as_str()))?
        };
        let heard = point.heard()?;
        if let Some(frequency) = point.frequency()
            && let Err(error) = self.seen.borrow_mut().joined(&heard.name, frequency)
        {
            let name = heard.name.escape_debug();
            eprintln!("<4>can't keep where {name} was joined: {error}");
        }
        Some(heard.bssid)
    }

    /// The name of the card wpa_supplicant has at this path.
    async fn named(&self, bus: &Connection, card: &ObjectPath<'_>) -> Option<String> {
        if let Some((name, _)) = self.cards.get(card.as_str()) {
            return Some(name.clone());
        }
        let named = match interface(bus, card.to_owned().into()).await {
            Ok(interface) => interface.ifname().await,
            Err(error) => Err(error),
        };
        named
            .inspect_err(|error| eprintln!("<4>can't tell which card {card} is: {error}"))
            .ok()
    }

    fn heard(&mut self, path: &str, properties: HashMap<String, OwnedValue>) {
        let point = AccessPoint::new(properties);
        let heard = point.heard();
        self.points.insert(path.into(), point);
        let now = boot::Instant::now();
        change(&self.state, |state| state.heard(path, heard, now));
    }

    /// The saved network of these the card hears most strongly, if it hears
    /// any.
    fn best_heard(&self, card: &str, saved: &[&str]) -> Option<String> {
        let (at, _) = self.cards.iter().find(|(_, (named, _))| named == card)?;
        let under = format!("{at}/BSSs/");
        let heard = self
            .points
            .iter()
            .filter(|(path, _)| path.starts_with(&under));
        let heard = heard.filter_map(|(_, point)| point.heard());
        let heard = heard.filter(|heard| saved.contains(&heard.name.as_str()));
        heard
            .max_by_key(|heard| heard.signal)
            .map(|heard| heard.name)
    }

    /// Forgets every card and access point whose path starts so. A card's
    /// own path is matched with a slash after it, as the paths under it are,
    /// so one gone takes its moves, its steps and where it was with it.
    fn gone_under(&mut self, path: &str) {
        for (card, (name, _)) in &self.cards {
            if under(card, path) {
                self.stalls.gone(name);
                self.arrivals.borrow_mut().forget(name);
                let moved = self.costs.borrow_mut().forget(name, Instant::now());
                cost::told(moved);
                // A look it was in when wpa_supplicant let it go never says
                // it ended, and would hide the next one begun.
                change(&self.state, |state| state.scanning(name, false));
                self.gone.push(name.clone());
            }
        }
        self.cards.retain(|card, _| !under(card, path));
        self.at.retain(|card, _| !under(card, path));
        self.points.retain(|point, _| !point.starts_with(path));
        change(&self.state, |state| state.unheard_under(path));
    }
}

/// What a card hears of its network: the point it's on, each point it
/// hears as its address, signal and security, and how its network is
/// joined, as it's saved (`State::link_of`) rather than as the point
/// advertises, which anyone in range can change. One not saved is taken
/// as open, the network least proven, so nothing unproven moves it.
fn hearing(
    state: &State,
    card: &str,
) -> (
    Option<String>,
    Vec<(String, i16, state::Security)>,
    state::Security,
) {
    let heard: Vec<(String, i16, state::Security)> = state
        .around(card)
        .into_iter()
        .map(|heard| (heard.bssid, heard.signal, heard.security))
        .collect();
    let from = state.point_of(card);
    let link = state.link_of(card).unwrap_or(state::Security::Open);
    (from, heard, link)
}

/// Says a warned card left the point that warned it as it looked, moved
/// by its chooser or Joel, so what that point asked is past.
fn left_as_it_looked(card: &str, from: Option<&str>) {
    let from = from.unwrap_or("its point");
    println!("<6>{card} has left {from} as it looked, so what it asked is past");
}

/// A look a card waits on for what a request names: the point that asked,
/// how far it's looked, and the number of the answer that began it.
struct Look {
    from: Option<String>,
    looked: Looked,
    after: u32,
}

/// A call of a card's that wpa_supplicant refused, or never answered, so
/// with no `serial`.
struct Refusal {
    error: zbus::Error,
    serial: Option<u32>,
}

/// Calls a method of the card's at this path, saying the number of
/// wpa_supplicant's answer. It numbers all it sends, its signals among
/// them, in the order it sends them, and the bus keeps that order, so a
/// signal numbered below an answer was sent before the call was taken.
async fn answered<B>(
    bus: &Connection,
    path: &OwnedObjectPath,
    method: &str,
    body: &B,
) -> Result<u32, Refusal>
where
    B: serde::Serialize + zvariant::DynamicType,
{
    let interface = "fi.w1.wpa_supplicant1.Interface";
    match bus
        .call_method(Some(SUPPLICANT), path, Some(interface), method, body)
        .await
    {
        Ok(reply) => Ok(reply.primary_header().serial_num().get()),
        Err(error) => {
            let serial = match &error {
                zbus::Error::MethodError(_, _, reply) => {
                    Some(reply.primary_header().serial_num().get())
                }
                _ => None,
            };
            Err(Refusal { error, serial })
        }
    }
}

/// Whether a signal is wpa_supplicant's own: its sender is the account
/// that holds wpa_supplicant's name now. With no sender named, or nobody
/// holding the name, it isn't.
fn said_by(sender: Option<&str>, owner: Option<&str>) -> bool {
    sender
        .zip(owner)
        .is_some_and(|(sender, owner)| sender == owner)
}

/// Whether another account may say a card at this step, in a move or not,
/// began to look: only one holding no network and in no move, for whom a
/// look made up can't end a join or a move, or let its networks on.
fn may_be_said_looking(step: &str, moving: bool) -> bool {
    !supplicant::holds_a_network(step) && !moving
}

/// What wifid takes of another account's look at a card at this step, in a
/// move or not: its step alone, so it can't name a point to credit a join
/// to or end one, and only of a card that may be said looking.
fn stranger_look(
    mut changed: HashMap<String, OwnedValue>,
    step: &str,
    moving: bool,
) -> Option<HashMap<String, OwnedValue>> {
    may_be_said_looking(step, moving).then(|| {
        changed.retain(|property, _| property == "State");
        changed
    })
}

/// Whether another account's look taken at a card at this step, its stall
/// counted or not, is said: only as it changes the card's step or starts a
/// stall's count, as one taken again changes nothing, so a flood can't
/// crowd wifid's own lines out. A card at rest after a nudge keeps
/// "scanning" as its step, so a look that starts its count again is new.
fn says_a_stranger_looked(step: &str, counting: bool) -> bool {
    step != "scanning" || !counting
}

/// Whether another account's signal says only what wifid takes from any:
/// a card beginning to look, among whatever else it says.
fn begins_looking(interface: &str, changed: &HashMap<String, OwnedValue>) -> bool {
    interface == "fi.w1.wpa_supplicant1.Interface"
        && matches!(
            changed.get("State").map(|step| &**step),
            Some(zvariant::Value::Str(step)) if step.as_str() == "scanning"
        )
}

/// Whether a point wpa_supplicant says a card is at is one of that card's,
/// under its path, or none, the root.
fn of_card(card: &str, point: &zvariant::Value<'_>) -> bool {
    match point {
        zvariant::Value::ObjectPath(point) => {
            point.as_str() == "/" || point.as_str().starts_with(&format!("{card}/BSSs/"))
        }
        _ => false,
    }
}

/// The path of the access point a card's completed join is credited to:
/// the one the same signal names, or else the last one said, or where
/// neither is, none, so wpa_supplicant is asked.
fn credited(said: Option<&zvariant::Value<'_>>, at: Option<&str>) -> Option<String> {
    match said {
        Some(zvariant::Value::ObjectPath(point)) => Some(point.to_string()),
        _ => at.map(str::to_owned),
    }
}

/// Whether a card's path is the one given, with a slash after it, or lies
/// under it.
fn under(card: &str, path: &str) -> bool {
    format!("{card}/").starts_with(path)
}

/// Everything wpa_supplicant says of an access point.
async fn described(
    bus: &Connection,
    point: &OwnedObjectPath,
) -> zbus::Result<HashMap<String, OwnedValue>> {
    let properties = PropertiesProxy::builder(bus)
        .destination("fi.w1.wpa_supplicant1")?
        .path(point.clone())?
        .cache_properties(CacheProperties::No)
        .build()
        .await?;
    let bss = InterfaceName::from_static_str_unchecked("fi.w1.wpa_supplicant1.BSS");
    Ok(properties.get_all(bss).await?)
}

/// One card, as wpa_supplicant drives it.
async fn interface(bus: &Connection, card: OwnedObjectPath) -> zbus::Result<InterfaceProxy<'_>> {
    InterfaceProxy::builder(bus)
        .path(card)?
        .cache_properties(CacheProperties::No)
        .build()
        .await
}

/// The access point a card is joined to, from wpa_supplicant's path for
/// it, which is the root while it's joined to none.
fn joined_to(point: &ObjectPath<'_>) -> Option<String> {
    (point.as_str() != "/").then(|| point.to_string())
}

/// Whether a card read twice, its step then its access point each time,
/// stayed joined to one point throughout. A move that left for another
/// point and failed back between the reads reads completed both times,
/// but at two points: taken as landed at the first, the card would count
/// as having left a point that warned it, and the landing back there
/// would forget the warning. A point that couldn't be read is none: a
/// card landed nowhere would count as having left every point.
fn joined_throughout(steps: [&str; 2], points: [Option<&str>; 2]) -> bool {
    steps == ["completed"; 2] && points[0].is_some() && points[0] == points[1]
}

/// Whether a card has landed, and the access point it's at, if any. Its
/// step and its point are each read twice, as a move could leave for
/// another point and fail back between two reads. The point is the later
/// read's: where the reads disagree, the first is where the card was, and
/// recorded or held there it would be pinned to a point it has left.
async fn landing(interface: &InterfaceProxy<'_>) -> zbus::Result<(bool, Option<OwnedObjectPath>)> {
    let before = interface.state().await?;
    let first = interface.current_access_point().await.ok();
    let after = interface.state().await?;
    let later = interface.current_access_point().await.ok();
    Ok(landed_from(
        [before.as_str(), after.as_str()],
        [first, later],
    ))
}

/// Whether a card read twice, its step then its point each time, has
/// landed, as `joined_throughout` says, and the point it's at: the later
/// read's, as `landing` says why.
fn landed_from(
    steps: [&str; 2],
    points: [Option<OwnedObjectPath>; 2],
) -> (bool, Option<OwnedObjectPath>) {
    let [first, later] = points.map(|point| point.filter(|point| joined_to(point).is_some()));
    let [first, joined] = [&first, &later].map(|point| point.as_ref().map(ToString::to_string));
    let landed = joined_throughout(steps, [first.as_deref(), joined.as_deref()]);
    (landed, later)
}

/// Reads again each card still joining as wpa_supplicant's signals are
/// first followed: one handed over partway through a join that landed
/// before then says so in no signal wifid hears, and would stay joining,
/// its warnings never settled, until it next moved. `landing_of` reads
/// whether a card has landed and the point it's at, as `landing` does, or
/// says why it couldn't; each card it couldn't read is said once, as it's
/// left joining, by a journal line, its priority with it, so the caller
/// only writes each out. Unused, the lines would be lost without a word,
/// so the compiler refuses a caller that drops them.
#[must_use]
async fn settle_joins_by(
    state: &watch::Sender<State>,
    landing_of: impl AsyncFn(&str) -> Result<(bool, Option<String>), String>,
) -> Vec<String> {
    let joining = state.borrow().still_joining();
    let mut said = Vec::new();
    for card in joining {
        match landing_of(&card).await {
            Ok((true, point)) => change(state, |state| state.landed_at(&card, point)),
            Ok((false, _)) => {}
            Err(error) => said.push(format!(
                "<4>can't read how far {card} has joined, so it's left joining: {error}"
            )),
        }
    }
    said
}

/// Turns every Wi-Fi radio on or off.
fn radio(on: bool) -> Result<(), Refused> {
    let turned = OpenOptions::new()
        .write(true)
        .open(rfkill::DEVICE)
        .and_then(|mut device| device.write_all(&rfkill::turning(on)));
    turned.map_err(|error| Refused::Failed {
        reason: format!("{}: {error}", rfkill::DEVICE),
    })
}

/// Every event of the radios' switches, read on a thread of its own, since
/// the device is read by waiting on it. Without the device, Wi-Fi is shown
/// on, as nothing could turn it off.
fn switches() -> mpsc::UnboundedReceiver<rfkill::Event> {
    let (sender, events) = mpsc::unbounded_channel();
    std::thread::spawn(move || {
        let mut device = match fs::File::open(rfkill::DEVICE) {
            Ok(device) => device,
            Err(error) => return eprintln!("<4>{}: {error}", rfkill::DEVICE),
        };
        let mut event = [0; 8];
        // Each read gives one event, as much of it as was asked for.
        while device.read_exact(&mut event).is_ok() && sender.send(event).is_ok() {}
    });
    events
}

/// What the shell is told of a change to the saved networks failing.
fn refused(failure: store::Failure) -> Refused {
    match failure {
        store::Failure::Declared => Refused::Declared,
        store::Failure::NotSaved => Refused::NotSaved,
        store::Failure::Unwritable(key) => Refused::Failed {
            reason: format!("its {key} holds a line break, control character or closing backslash"),
        },
        store::Failure::Io(error) => Refused::Failed {
            reason: error.to_string(),
        },
    }
}

/// What a move wpa_supplicant refused is answered with. One to a point it
/// forgot is out of reach as one wifid doesn't hear is, so the roam looks
/// for it once (`acts::roam`), and one still forgotten after that is kept
/// off by a chooser as never reached rather than taken as never asked and
/// asked again.
fn refused_move(card: &str, bssid: &str, error: &zbus::Error) -> Refused {
    let forgotten = matches!(
        error,
        zbus::Error::MethodError(name, _, reply) if forgot(name.as_str(), reply)
    );
    if forgotten {
        println!("<6>{card} didn't move to {bssid}, which wpa_supplicant no longer holds");
        return Refused::NotNearby;
    }
    Refused::Failed {
        reason: format!("{card} didn't move to {bssid}: {error}"),
    }
}

/// Whether wpa_supplicant refused a move as it no longer holds the access
/// point asked for: a bad argument saying so in its reply's second string.
/// Every bad argument shares the name, and hostap's reply to one gives the
/// same words first and what was wrong only after them
/// (`wpas_dbus_error_invalid_args`, 2.12), so the words zbus takes from
/// the first string never tell a forgotten point.
fn forgot(name: &str, reply: &zbus::Message) -> bool {
    name == INVALID_ARGS
        && reply
            .body()
            .deserialize::<(String, String)>()
            .is_ok_and(|(_, wrong)| wrong == BSS_FORGOTTEN)
}

/// Whether a card was held before a move asked of it now, given what
/// `Wifid::ready` kept when it readied the card (`readied`) and whether
/// it's held now. Readied, every card is held for its move, so one that
/// was free would be pinned where it is by a refused move: no move frees a
/// held card until it comes off its network. A move asked with no ready,
/// as a warned one or one asked again after a look, finds the card as the
/// refusal before it left it, which is as it was before.
fn held_before_the_move(readied: Option<bool>, held: bool) -> bool {
    readied.unwrap_or(held)
}

/// The cards `Wifid::ready` held for a move, each with whether it was held
/// before and the points it was readied for, until a move of it is asked
/// and taken, so every move a ready was taken for, refused or not, puts the
/// card's hold back as it was (`held_before_the_move`).
#[derive(Debug, Default)]
struct Readies(HashMap<String, Readied>);

#[derive(Debug)]
struct Readied {
    held_before: bool,
    /// The points it was readied for, so a move refused because its point
    /// is no longer heard, which names no card, still finds this one.
    to: Vec<String>,
}

impl Readies {
    /// Takes in that the card was held for a move to that point. A card
    /// readied again before its move keeps whether it was held before the
    /// first: by the second it's held by the first, which would read as
    /// held before though it had been free.
    fn readied(&mut self, card: &str, bssid: &str, held_before: bool) {
        let readied = self.0.entry(card.to_owned()).or_insert(Readied {
            held_before,
            to: Vec::new(),
        });
        readied.to.push(bssid.to_owned());
    }

    /// Takes the card's ready for the move asked of it now, whatever point
    /// it's to, so none is read by a later move it wasn't kept for.
    fn taken(&mut self, card: &str) -> Option<bool> {
        self.0.remove(card).map(|readied| readied.held_before)
    }

    /// Takes the ready of the card readied for a move to that point, with
    /// whether it was held before, for a move refused before its card is
    /// known.
    fn taken_for(&mut self, bssid: &str) -> Option<(String, bool)> {
        let card = self.0.iter().find_map(|(card, readied)| {
            let to = |point: &String| point.eq_ignore_ascii_case(bssid);
            readied.to.iter().any(to).then(|| card.clone())
        })?;
        let held_before = self.taken(&card)?;
        Some((card, held_before))
    }
}

/// The point a card whose move was refused is held to again: the one it's
/// on, where it was held before the move (`held_before_the_move`). None
/// where it wasn't held, no point is known, or its point warned it drops
/// the card (`holds`), so it's let go as before.
fn kept_on(
    held_before: bool,
    on: Option<String>,
    holds: impl FnOnce(&str) -> bool,
) -> Option<String> {
    on.filter(|on| held_before && holds(on))
}

/// How often a card on a network reads its link while someone asks for a
/// network in detail.
const POLLING: Duration = Duration::from_secs(2);

/// Reads the link of each card on a network, as wpa_supplicant polls it
/// and as the kernel says the rest. A card wpa_supplicant can't answer for
/// in a second is left unread, and one the kernel can't is read without
/// it, rather than holding wifid up.
async fn poll(
    bus: &Connection,
    supplicant: &SupplicantProxy<'_>,
    kernel: &mut Option<nl80211::Nl80211>,
    state: &watch::Sender<State>,
) {
    let cards = state.borrow().on_networks();
    for card in cards {
        let reading = async {
            let interface = interface(bus, supplicant.get_interface(&card).await?).await?;
            let point = interface.current_access_point().await?;
            let said = interface.signal_poll().await?;
            let said = match &*said {
                zvariant::Value::Value(inside) => inside.try_to_owned()?,
                _ => said,
            };
            let said: HashMap<String, OwnedValue> = said.try_into()?;
            zbus::Result::Ok(Polled::read(point.to_string(), &said))
        };
        let polled = match tokio::time::timeout(Duration::from_secs(1), reading).await {
            Ok(Ok(polled)) => {
                let (station, tuning) = station(kernel, &card).await;
                Some(Polled {
                    station,
                    tuning,
                    ..polled
                })
            }
            Ok(Err(error)) => {
                eprintln!("<7>can't read {card}'s link: {error}");
                None
            }
            Err(_) => {
                eprintln!("<7>can't read {card}'s link: wpa_supplicant didn't answer in time");
                None
            }
        };
        change(state, |state| state.polled(&card, polled));
    }
}

/// What the kernel says of a card's station and tuning, opening its socket
/// first if none is open. A socket that errs or doesn't answer in a second
/// is let go, to be opened again at the next poll.
async fn station(
    kernel: &mut Option<nl80211::Nl80211>,
    card: &str,
) -> (Option<nl80211::Station>, Option<nl80211::Tuning>) {
    let reading = async {
        if kernel.is_none() {
            *kernel = Some(nl80211::Nl80211::open().await?);
        }
        let Some(socket) = kernel.as_mut() else {
            return Ok((None, None));
        };
        let station = socket.station(card).await?;
        io::Result::Ok((station, Some(socket.tuning(card).await?)))
    };
    match tokio::time::timeout(Duration::from_secs(1), reading).await {
        Ok(Ok(read)) => read,
        Ok(Err(error)) => {
            eprintln!("<7>can't read {card}'s station from the kernel: {error}");
            *kernel = None;
            (None, None)
        }
        Err(_) => {
            eprintln!("<7>can't read {card}'s station: the kernel didn't answer in time");
            *kernel = None;
            (None, None)
        }
    }
}

/// Takes in each warning a wifid before kept in that file that still
/// lasts, so the moves and the chooser keep off its point as they did
/// then, and says any it forgot, as a restart that forgets them would
/// otherwise read as one that had none. `clocks` is now on both clocks,
/// as `clocks_now` reads them.
fn take_in_warnings(
    file: &Path,
    clocks: io::Result<(Instant, Boot)>,
    arrivals: &RefCell<Arrivals>,
    state: &watch::Sender<State>,
) -> Warned {
    let (now, boot) = match clocks {
        Ok(clocks) => clocks,
        Err(error) => {
            eprintln!(
                "<4>wifid forgets the warnings it kept, as it can't read the boot clock: \
                 {error}; no point warned before the restart is kept off, and it reads them \
                 again before it keeps a warning over them"
            );
            return Warned::unread(file);
        }
    };
    let (warned, forgotten) = Warned::kept_in(file, boot);
    for said in forgotten {
        eprintln!("<4>wifid {said}");
    }
    let mut kept_off = Vec::new();
    change(state, |state| {
        let now = (now, boot);
        kept_off = keep_off_as_warned(&warned, &mut arrivals.borrow_mut(), state, now);
    });
    for said in kept_off {
        println!("<6>{said}");
    }
    warned
}

/// The access points found worse that a wifid before kept in that file,
/// saying where it forgot them, as a restart that forgets them would
/// otherwise read as one that had none. Each card's chooser takes in its
/// own as it's first made (`Worse::take_in`).
fn found_worse_before(file: &Path) -> Worse {
    let (worse, forgotten) = Worse::kept_in(file);
    if let Some(said) = forgotten {
        eprintln!("<4>wifid {said}");
    }
    worse
}

/// Now, by an `Instant` and on the boot clock, read together, as a
/// warning's end is carried from one to the other by the gap between them.
fn clocks_now() -> io::Result<(Instant, Boot)> {
    Boot::now().map(|boot| (Instant::now(), boot))
}

/// Now, by an `Instant` and on the boot clock, read together as
/// `clocks_now` reads them, but the `Instant` read all the same where the
/// boot clock can't be, as a point is kept off by the moves and the
/// chooser without it.
fn now_on_either_clock() -> (Instant, io::Result<Boot>) {
    match clocks_now() {
        Ok((now, boot)) => (now, Ok(boot)),
        Err(error) => (Instant::now(), Err(error)),
    }
}

/// Keeps the moves and the chooser off each point whose warning a wifid
/// before kept and that still lasts at `now`, `boot` on the boot clock,
/// and says each for the journal: a move from there is let join what it
/// hears (`Arrivals::drops`), and the chooser hears nothing of it
/// (`State::warned_from`).
fn keep_off_as_warned(
    warned: &Warned,
    arrivals: &mut Arrivals,
    state: &mut State,
    (now, boot): (Instant, Boot),
) -> Vec<String> {
    let mut said = Vec::new();
    for (card, point, until) in warned.lasting(now, boot) {
        arrivals.warned(&card, &point, until);
        state.kept_off(&card, &point, until);
        let left = minutes_more(until.saturating_duration_since(now));
        said.push(format!(
            "{card} keeps off {point} for {left}, as it warned before"
        ));
    }
    said
}

/// The time a keep-off has left, for the journal, in minutes rounded up
/// from the milliseconds, as a warning lasts until it has none left, so
/// even its last second reads as a minute.
fn minutes_more(left: Duration) -> String {
    let minutes = left.as_millis().div_ceil(60_000);
    let unit = if minutes == 1 { "minute" } else { "minutes" };
    format!("{minutes} more {unit}")
}

/// Forgets a network saved for a join that didn't happen, from the store
/// and from the saved networks the state shows. The state takes the store's
/// listing afresh rather than dropping the name itself, so it holds what
/// the store holds, as it does after every other change, and the next time
/// the cards are given their networks changes nothing in it.
fn forget_unjoined(store: &Store, state: &watch::Sender<State>, name: &str) {
    if let Err(error) = store.forget(name) {
        // A network's name is its own words, so it's escaped wherever wifid
        // logs it, as `Verdict::said` says why.
        let name = name.escape_debug();
        eprintln!("<4>can't forget {name} again: {error:?}");
    }
    match store.networks() {
        Ok(listing) => change(state, |state| state.saved(&listing.saved)),
        Err(error) => eprintln!("<3>can't read the saved networks: {error}"),
    }
}

/// Tells everyone listening what changed, if anything did.
fn change(state: &watch::Sender<State>, change: impl FnOnce(&mut State)) {
    state.send_if_modified(|state| {
        let before = state.clone();
        change(state);
        *state != before
    });
}

/// Checks a card's network whenever it newly reaches beyond itself, then
/// again when the last verdict says to, the machine wakes or someone asks.
/// A verdict is said in the journal when it's news.
async fn check_network(
    mut link: watch::Receiver<Link>,
    mut asked: watch::Receiver<u64>,
    checker: Arc<Checker>,
    state: watch::Sender<State>,
) {
    let mut last_standing = None;
    let mut said = None;
    let mut due = None;
    loop {
        let now = link.borrow_and_update().clone();
        if let Some(standing) = now.standing() {
            let reached = last_standing.as_ref() != Some(&standing);
            if reached || due.is_some_and(|due| Instant::now() >= due) {
                change(&state, |state| state.checking(now.index));
                let (verdict, after) = checker
                    .check(&now.name, &now.dns, now.portal.as_deref(), reached)
                    .await;
                // A card can move to another network while the check is
                // out, and then the verdict is of the one it left: taken
                // in, it would end a join to the new one as that one's
                // reach. It goes unsaid, and the next turn checks afresh.
                if link.borrow().standing().as_ref() != Some(&standing) {
                    continue;
                }
                if reached || said.as_ref() != Some(&verdict) {
                    say(&now, &verdict);
                }
                change(&state, |state| state.judged(now.index, &verdict));
                said = Some(verdict);
                last_standing = Some(standing);
                due = Some(Instant::now() + after);
            }
        } else {
            (last_standing, said, due) = (None, None, None);
        }
        let timer = async {
            match due {
                Some(due) => sleep_until(due).await,
                None => future::pending().await,
            }
        };
        tokio::select! {
            changed = link.changed() => if changed.is_err() { return },
            Ok(()) = asked.changed() => due = due.map(|_| Instant::now()),
            () = timer => {}
        }
    }
}

fn say(link: &Link, verdict: &Verdict) {
    let network = link.ssid.as_deref().unwrap_or("The network");
    println!("{}", verdict.said(network, &link.name));
}

/// What networkd describes: every Wi-Fi card's link, and each cable with
/// whether it reaches beyond the machine (`link::cables`).
struct Links {
    cards: Vec<Link>,
    cables: BTreeMap<String, bool>,
}

async fn all_links(bus: &Connection) -> Links {
    let described = bus
        .call_method(
            Some("org.freedesktop.network1"),
            "/org/freedesktop/network1",
            Some("org.freedesktop.network1.Manager"),
            "Describe",
            &(),
        )
        .await;
    let Some(described) = json(described) else {
        return Links {
            cards: Vec::new(),
            cables: BTreeMap::new(),
        };
    };
    let links = described["Interfaces"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    Links {
        cards: links.iter().filter_map(Link::described).collect(),
        cables: link::cables(links),
    }
}

/// One link, as networkd describes it, if it's a Wi-Fi card's.
/// A link that has gone can't be described, which needs no saying.
async fn one_link(bus: &Connection, path: &ObjectPath<'_>) -> Option<Link> {
    let described = bus
        .call_method(
            Some("org.freedesktop.network1"),
            path,
            Some("org.freedesktop.network1.Link"),
            "Describe",
            &(),
        )
        .await
        .ok()?;
    Link::described(&json(Ok(described))?)
}

/// The JSON a Describe call answered with; none, said in the journal,
/// when it failed.
fn json(answer: zbus::Result<zbus::Message>) -> Option<serde_json::Value> {
    let read = answer.and_then(|message| message.body().deserialize::<String>());
    match read.map(|text| serde_json::from_str(&text)) {
        Ok(Ok(described)) => Some(described),
        Ok(Err(error)) => {
            eprintln!("<4>networkd described a link oddly: {error}");
            None
        }
        Err(error) => {
            eprintln!("<4>networkd didn't describe its links: {error}");
            None
        }
    }
}

/// Has networkd set a link up again, as its files say.
async fn reconfigure(bus: &Connection, index: i32) -> zbus::Result<()> {
    bus.call_method(
        Some("org.freedesktop.network1"),
        "/org/freedesktop/network1",
        Some("org.freedesktop.network1.Manager"),
        "ReconfigureLink",
        &(index,),
    )
    .await
    .map(|_| ())
}

/// Asks networkd to read its files again, so it has wifid's.
async fn reload_networkd(bus: &Connection) -> zbus::Result<()> {
    bus.call_method(
        Some("org.freedesktop.network1"),
        "/org/freedesktop/network1",
        Some("org.freedesktop.network1.Manager"),
        "Reload",
        &(),
    )
    .await
    .map(|_| ())
}

/// Where a move that misses its point leaves the card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Missed {
    /// Back on the point it left, held there, its other networks kept off
    /// meanwhile, as `go_back` says.
    GoesBack,
    /// Free to join whatever it hears, its other networks on: for a move
    /// away from a point that warned it drops the card, where going back
    /// would only have it dropped there.
    LetJoin,
}

/// What wifid works with once it has started.
struct Wifid<'a> {
    bus: &'a Connection,
    supplicant: &'a SupplicantProxy<'a>,
    store: &'a Store,
    key: &'a AddressKey,
    secrets: &'a Secrets,
    avoided: &'a Avoided,
    seen: &'a RefCell<Seen>,
    /// The moves on their way, followed to where they end.
    arrivals: &'a RefCell<Arrivals>,
    /// What each change of access point during a call cost.
    costs: &'a RefCell<Costs>,
    /// The warnings still keeping a point off, kept for the next wifid.
    warned: &'a RefCell<Warned>,
    state: &'a watch::Sender<State>,
    /// The cards on a network Joel picked in the launcher, which keep
    /// their others off until they come off it.
    picked: RefCell<HashSet<String>>,
    /// The cards moved to an access point, each with the network it's
    /// held to that point on, until the card comes off it.
    held: RefCell<HashMap<String, OwnedObjectPath>>,
    /// The cards `Wifid::ready` held for a move, until the move is asked
    /// (`Readies`).
    readied: RefCell<Readies>,
    /// The cards that took another network as they were let go, each with
    /// the network they were held on, to look again once joined.
    astray: RefCell<HashMap<String, OwnedObjectPath>>,
    /// The cards moving with their other networks off, until they've
    /// joined again, or are let join whatever they hear.
    alone: RefCell<HashSet<String>>,
    /// The cards Joel took off their network, never nudged to join one:
    /// until they've joined again, he's asked one to join, or
    /// wpa_supplicant has let them go, as a new one starts every card with
    /// every network on. It's held in memory alone, so a wifid started
    /// again forgets it: a look another account says then can have such a
    /// card nudged onto a saved network.
    stopped: RefCell<HashSet<String>>,
    /// The cards Joel left between tries, which wpa_supplicant wouldn't
    /// disconnect as they held no network, each with when he left it, to
    /// be taken off the next try they begin. wpa_supplicant names the
    /// network of a try before it says the try's first step, so a
    /// disconnect then holds, and keeps the card off as one Joel asked
    /// does. Its networks stay as they were until then, so a way back's
    /// next try is to the network he left rather than any it hears; a card
    /// with every network on, as one that fell off with no move, can still
    /// reach another for the moment before the disconnect lands. One left
    /// with no network on, as when a failed join forgets the one it was
    /// trying, begins no try and stays off. Held in memory alone, so a
    /// wifid started again before that try forgets it, and the card
    /// rejoins.
    leaving: RefCell<HashMap<String, Instant>>,
    /// The pair every card looks by, written whole to each card and
    /// network wifid gives wpa_supplicant, so a card never forgets sooner
    /// than it looks.
    scans: RefCell<Scans>,
}

impl Wifid<'_> {
    /// Gives wpa_supplicant every card, each with every saved network. A card
    /// or network that can't be added is said in the journal and passed over,
    /// so one bad file never keeps the machine off every network.
    async fn add_cards(&self) {
        self.add(|_| true).await;
    }

    /// Gives wpa_supplicant the card of that name, as `add_cards` does.
    async fn add_card_named(&self, name: &str) {
        self.add(|card| card.name == name).await;
    }

    /// Each card is handed over and listening first, and given its
    /// networks once their passwords will open, so a card that appears as
    /// wifid starts is heard from while the vault's key is opened.
    async fn add(&self, wanted: impl Fn(&Card) -> bool) {
        let cards = match card::all(Path::new("/sys")) {
            Ok(cards) => cards,
            Err(error) => return eprintln!("<3>can't list the Wi-Fi cards: {error}"),
        };
        let mut handed = Vec::new();
        for card in cards.into_iter().filter(wanted) {
            match self.hand_over(&card).await {
                Ok(interface) => handed.push((card, interface)),
                Err(error) => eprintln!("<3>can't add {}: {error}", card.name),
            }
        }
        // With no card to give them to, the networks are read for the
        // shell without waiting for the vault.
        if !handed.is_empty() {
            self.secrets.ready(self.store).await;
        }
        let networks = match self.store.networks() {
            Ok(listing) => {
                for (file, reason) in listing.unreadable {
                    eprintln!("<4>{}: {reason}", file.display());
                }
                change(self.state, |state| state.saved(&listing.saved));
                listing.saved
            }
            Err(error) => return eprintln!("<3>can't read the saved networks: {error}"),
        };
        let names = networks.iter().map(|saved| saved.network.name.as_str());
        if let Err(error) = self.seen.borrow_mut().keep_only(names) {
            eprintln!("<4>can't forget where forgotten networks were joined: {error}");
        }
        for (card, interface) in handed {
            if let Err(error) = self.give_networks(&card, &interface, &networks).await {
                eprintln!("<3>can't add {}: {error}", card.name);
            }
        }
    }

    /// Gives wpa_supplicant the card with every saved network, and says
    /// where it holds each, by name.
    async fn add_card(
        &self,
        card: &Card,
        networks: &[Saved],
    ) -> zbus::Result<Vec<(String, OwnedObjectPath)>> {
        let interface = self.hand_over(card).await?;
        self.secrets.ready(self.store).await;
        self.give_networks(card, &interface, networks).await
    }

    /// Gives wpa_supplicant the card, if it hasn't it already, and has a
    /// card on no network look for one, so the networks given it a moment
    /// later are joined from what it heard rather than after another look.
    /// Changes none of the networks it holds, so a card on one stays.
    async fn hand_over(&self, card: &Card) -> zbus::Result<InterfaceProxy<'_>> {
        let supplicant = self.supplicant;
        let path = if let Ok(path) = supplicant.get_interface(&card.name).await {
            path
        } else {
            let args = HashMap::from([
                ("Ifname", zvariant::Value::from(card.name.as_str())),
                ("ConfigFile", zvariant::Value::from(CARD_SETTINGS)),
            ]);
            supplicant.create_interface(args).await?
        };
        let interface = interface(self.bus, path).await?;
        // A card found partway through a join, as wifid starts mid-move,
        // hasn't left a point that warned it until that join lands, so the
        // warning taken in from before stays if the join fails. A card kept
        // on its network as wifid restarts says nothing of the access point
        // it's at until it moves, so it's asked.
        let (landed, point) = landing(&interface).await?;
        let joined = point.as_ref().map(ToString::to_string);
        change(self.state, |state| {
            if landed {
                state.landed_at(&card.name, joined);
            } else {
                state.joining(&card.name);
                state.at(&card.name, joined);
            }
        });
        // A card in a move, or on its way back, keeps the hold the move
        // gave it, as networks saved meanwhile hand every card over again:
        // held where it is mid-way, it could join any point of its network.
        if !self.arrivals.borrow().moving(&card.name) {
            self.hold_where_it_is(&card.name, &interface, point).await;
        }
        // The driver makes up each address, so the card's own link stays up
        // as it looks, as it wouldn't were its address changed for a look.
        let masks = HashMap::from([("scan", LOOKING_MASK.to_vec())]);
        if let Err(error) = interface.set_looking_masks(masks).await {
            eprintln!(
                "<4>{} looks for networks from its own address: {error}",
                card.name
            );
        }
        // Both halves of the pair, as the card may be new, or held over
        // from a wifid or an act before.
        let now = self.scans.borrow().now();
        if let Some(scanning) = now
            && let Err(error) = self.look_by(&interface, scanning).await
        {
            eprintln!("<4>{} may not look by its pair: {error}", card.name);
        }
        if matches!(
            interface.state().await?.as_str(),
            "disconnected" | "inactive"
        ) {
            let mut looking = HashMap::from([("Type", zvariant::Value::from("active"))]);
            // Only where a saved network was joined: should none answer,
            // wpa_supplicant looks everywhere as each network is given it.
            let channels = self.seen.borrow().channels();
            if !channels.is_empty() {
                let channels: Vec<(u32, u32)> = channels
                    .into_iter()
                    .map(|frequency| (frequency, 20))
                    .collect();
                looking.insert("Channels", zvariant::Value::from(channels));
            }
            // A card already looking, or whose radio is off, is refused,
            // and either way it looks once its networks are given it.
            if let Err(error) = interface.scan(looking).await {
                println!("<7>{} didn't look for networks: {error}", card.name);
            }
        }
        Ok(interface)
    }

    /// Reads again each card still joining as wpa_supplicant's signals
    /// are first followed, as `settle_joins_by` says, through wpa_supplicant.
    async fn settle_joins(&self) {
        let landing_of = async |card: &str| {
            let path = self
                .supplicant
                .get_interface(card)
                .await
                .map_err(|error| format!("wpa_supplicant can't find it: {error}"))?;
            let read = match interface(self.bus, path).await {
                Ok(interface) => landing(&interface).await,
                Err(error) => Err(error),
            };
            let (landed, point) = read.map_err(|error| error.to_string())?;
            Ok((landed, point.as_ref().map(ToString::to_string)))
        };
        for said in settle_joins_by(self.state, landing_of).await {
            eprintln!("{said}");
        }
    }

    /// Holds a card on its network as it's handed over to the access point
    /// it's on, and lets go of any other of its networks held before.
    /// wifid forgets what it held as it stops: 10 s after a switch
    /// restarted it on 15 Nov 2026, wpa_supplicant moved the card on its
    /// own, the gateway silent 291 ms, and a hold kept from before was
    /// never let go, so once its point went the card couldn't rejoin its
    /// network elsewhere. A card let go of a point that warned it drops
    /// the card isn't held back to it, as `ready` holds none there: cards
    /// are handed over again as networks are saved, or networkd restarts,
    /// and one held back would wait there until it's dropped. The same
    /// holds as wifid starts again, as a switch restarts it, since each
    /// warning still lasting is kept past it (warned.rs).
    async fn hold_where_it_is(
        &self,
        card: &str,
        interface: &InterfaceProxy<'_>,
        point: Option<OwnedObjectPath>,
    ) {
        let held = async {
            let on = match point {
                Some(point) if interface.state().await? == "completed" => {
                    let heard = AccessPoint::new(described(self.bus, &point).await?).heard();
                    let network = interface.current_network().await?;
                    heard.map(|heard| (network, heard.bssid))
                }
                _ => None,
            };
            let on = on.filter(|(_, bssid)| self.holds_to(card, bssid));
            for network in interface.networks().await? {
                if on.as_ref().is_some_and(|(held, _)| *held == network) {
                    continue;
                }
                let fields = self.joinable(&network).await?.properties().await?;
                if fields.contains_key("bssid") {
                    self.hold(&network, "any").await?;
                    println!("<7>{card} may join a network held before at any access point");
                }
            }
            if let Some((network, bssid)) = on {
                self.hold(&network, &bssid).await?;
                self.held.borrow_mut().insert(card.to_owned(), network);
                println!("<7>{card} keeps to {bssid}, which it was on as wifid started");
            }
            zbus::Result::Ok(())
        };
        if let Err(error) = held.await {
            eprintln!("<4>{card} isn't held where it is: {error}");
        }
    }

    /// Gives the card every saved network it hasn't, takes away any it holds
    /// that aren't, and says where it holds each, by name.
    async fn give_networks(
        &self,
        card: &Card,
        interface: &InterfaceProxy<'_>,
        networks: &[Saved],
    ) -> zbus::Result<Vec<(String, OwnedObjectPath)>> {
        let mut added: Vec<&str> = Vec::new();
        let mut wanted = Vec::new();
        // Read now, as a write of the card's age may have failed as it was
        // handed over.
        let age = match interface.forget_after().await {
            Ok(age) => Some(age),
            Err(error) => {
                let name = &card.name;
                eprintln!("<4>{name}'s networks look as the machine says, its age unread: {error}");
                None
            }
        };
        let now = scans::look_under(self.scans.borrow().now(), age);
        for saved in networks {
            let name = saved.network.name.as_str();
            // Nix's networks come first, and win over the launcher's of the
            // same name.
            if added.contains(&name) {
                continue;
            }
            let password = match self.secrets.password(&saved.network).await {
                Ok(password) => password,
                Err(error) => {
                    // A network's name is its own words, so it's quoted
                    // where it opens a line, as `Verdict::said` says why.
                    eprintln!("<4>{name:?}: can't read its password: {error}");
                    continue;
                }
            };
            let address = self.key.address(card.address, name);
            let password = password.as_deref().map(String::as_str);
            let mut fields = match supplicant::properties(&saved.network, password, address) {
                Ok(fields) => fields,
                Err(unjoinable) => {
                    eprintln!("<4>{name:?}: {}", unjoinable.0);
                    continue;
                }
            };
            // Part of the fields, so a network given another list is taken
            // away and given again as wifid next starts.
            if let Some(kept) = self.avoided.list(name) {
                fields.push(("freq_list", supplicant::Value::Text(kept)));
            }
            wanted.push(scans::given(fields, self.key, now));
            added.push(name);
        }
        let marks: Vec<String> = wanted.iter().map(|(mark, _)| mark.clone()).collect();
        let named = |mark: &str| {
            let at = marks.iter().position(|wanted| wanted == mark)?;
            Some(added[at].to_string())
        };

        let mut held = Vec::new();
        for network in interface.networks().await? {
            let fields = self.joinable(&network).await?.properties().await?;
            let mark = fields
                .get("id_str")
                .and_then(|field| <&str>::try_from(field).ok());
            let mark = mark.and_then(supplicant::unquoted).map(str::to_string);
            held.push((network, mark));
        }
        let (gone, new) = supplicant::changes(&held, &marks);
        for network in &gone {
            interface.remove_network(&network.as_ref()).await?;
        }
        let mut joinable: Vec<(String, OwnedObjectPath)> = held
            .iter()
            .filter(|(network, _)| !gone.contains(&network))
            .filter_map(|(network, mark)| Some((named(mark.as_deref()?)?, network.clone())))
            .collect();
        for i in new {
            let (mark, fields) = std::mem::take(&mut wanted[i]);
            let network = interface
                .add_network(supplicant::dictionary(fields))
                .await?;
            joinable.extend(named(&mark).map(|name| (name, network)));
        }
        // Turning on one already on changes nothing. One left off, as a
        // join from the launcher leaves the others, is on again once the
        // card is off the network Joel picked; while it's on it, they stay
        // off, or its next look could move it (supplicant::holds_a_network).
        // wpa_supplicant adds a network off, so one newly saved is on.
        // A card in a move keeps them off until the move ends, whatever its
        // step, as a Keep, Forget or Trust can come meanwhile. One Joel left
        // between tries keeps them as they are until its next try is taken
        // off, and is marked alone so they come on then (`leaving`).
        let picked = self.picked.borrow().contains(&card.name);
        let alone = self.alone.borrow().contains(&card.name);
        let leaving = self.leaving.borrow().contains_key(&card.name);
        // The step is read only where it can change what's done.
        let step = if picked && !alone && !leaving {
            interface.state().await?
        } else {
            String::new()
        };
        match others::others_given(alone, leaving, picked, &step) {
            Others::Kept => {}
            Others::KeptTillTakenOff => {
                self.alone.borrow_mut().insert(card.name.clone());
            }
            // Each is turned on alone, as in turn_on_networks, so one that
            // won't doesn't leave the rest off.
            Others::On => {
                for (_, network) in &joinable {
                    let on = async { self.joinable(network).await?.set_enabled(true).await };
                    if let Err(error) = on.await {
                        let (card, network) = (&card.name, network.as_str());
                        eprintln!("<4>can't turn {card}'s {network} on again: {error}");
                    }
                }
            }
        }
        Ok(joinable)
    }

    /// Turns on every network the card holds, the others a join from the
    /// launcher left off among them, so a card come off its network can
    /// join whichever it hears.
    /// Each is turned on alone, so one that won't doesn't leave the rest
    /// off. One that won't is said and not tried again: one forgotten
    /// meanwhile needn't be, and every one is turned on again as the card
    /// comes off the network it's on (`free`), or is handed its networks
    /// (`give_networks`) at a change to what's saved or by a stall's nudge
    /// 20 s into looking off every network.
    async fn turn_on_networks(&self, card: &str) {
        let listed = async {
            let at = self.supplicant.get_interface(card).await?;
            interface(self.bus, at).await?.networks().await
        };
        let networks = match listed.await {
            Ok(networks) => networks,
            Err(error) => {
                eprintln!("<4>can't turn {card}'s networks on again: {error}");
                return;
            }
        };
        for network in networks {
            let on = async { self.joinable(&network).await?.set_enabled(true).await };
            if let Err(error) = on.await {
                let network = network.as_str();
                eprintln!(
                    "<4>can't turn {card}'s {network} on again, so it may join only what's \
                     on until it next comes off its network or is handed its networks: \
                     {error}"
                );
            }
        }
    }

    /// Starts over with wpa_supplicant or networkd as either starts again.
    async fn owner_changed(
        &self,
        change: &NameOwnerChanged,
        air: &mut Air<'_>,
        networks: &mut Networks,
    ) {
        let Ok(args) = change.args() else { return };
        let started = args.new_owner().is_some();
        match args.name().as_str() {
            // Stopped, it holds none of the cards, networks or points it
            // had, whether or not it comes back; started again, it hears
            // nothing yet, and says each access point as it hears it.
            "fi.w1.wpa_supplicant1" => {
                if let Some(old) = Option::as_ref(args.old_owner()) {
                    air.departed.push_back(old.to_string());
                    if air.departed.len() > DEPARTED {
                        air.departed.pop_front();
                    }
                }
                air.owner = Option::as_ref(args.new_owner()).map(ToString::to_string);
                air.gone_under("");
                // Its asks and looks went with it: a look of the old one's
                // would never be said to end, and keep the card's next
                // warning waiting on it.
                air.looks.clear();
                air.asked.clear();
                air.lapsed.clear();
                // Forgotten now, not as the next signal comes, which would
                // take the holds the cards handed over below have since.
                for card in std::mem::take(&mut air.gone) {
                    self.gone(&card);
                }
                self.forget_all();
                self.scans.borrow_mut().supplicant_started();
                if started {
                    self.add_cards().await;
                }
            }
            "org.freedesktop.network1" if started => {
                for card in networks.follow_all(all_links(self.bus).await) {
                    self.add_card_named(&card).await;
                }
            }
            _ => {}
        }
    }

    /// Follows the link networkd says changed, giving wpa_supplicant its
    /// card when it's new to wifid.
    async fn link_changed(&self, message: &zbus::Message, networks: &mut Networks) {
        let header = message.header();
        let Some(path) = header.path() else { return };
        match one_link(self.bus, path).await {
            Some(link) => {
                let card = link.name.clone();
                if networks.follow(link) {
                    self.add_card_named(&card).await;
                }
            }
            // Not a card, or one going: whichever, networkd's own list says
            // which cards are left.
            None => {
                for card in networks.follow_all(all_links(self.bus).await) {
                    self.add_card_named(&card).await;
                }
            }
        }
    }

    /// Does what the shell asked of wifid's main loop. A join asked for
    /// takes the place of the one before it, if that's still going.
    async fn take(
        &self,
        ask: Ask,
        joining: &mut Option<Joining>,
        networks: &Networks,
        air: &Air<'_>,
    ) {
        match ask {
            Ask::Join {
                name,
                password,
                account,
                progress,
            } => {
                if let Some(before) = joining.take() {
                    let instead = Refused::Failed {
                        reason: format!("joining {name} instead"),
                    };
                    self.settle(before, Err(instead)).await;
                }
                let account = account.map(given);
                *joining = self.join(name, password, account, progress, air).await;
            }
            // A server slow to answer mustn't hold anything else up.
            Ask::Lookup { card, name, done } => {
                let servers = networks.servers(&card);
                tokio::spawn(async move {
                    let found = look_up(&card, servers, &name).await;
                    if let Err(refused) = &found {
                        let name = name.escape_debug();
                        eprintln!("<4>can't look {name} up through {card}: {refused:?}");
                    }
                    let _ = done.send(found);
                });
            }
            ask => {
                let joining = joining.as_ref().map(|joining| joining.card.as_str());
                self.answer(ask, joining).await;
            }
        }
    }

    /// Starts joining the network as the shell asked, saving it first when
    /// it's new or given a password, and says so through progress. Gives
    /// back the join to follow, or nothing once it's said why it couldn't.
    async fn join(
        &self,
        name: String,
        password: Option<String>,
        account: Option<Account>,
        progress: mpsc::Sender<Result<Stage, Refused>>,
        air: &Air<'_>,
    ) -> Option<Joining> {
        match self.start(&name, password, account, air).await {
            Ok((card, new, since)) => {
                // The join turns the card's networks on as it ends,
                // however it ends.
                self.alone.borrow_mut().remove(&card);
                let joining = Joining {
                    name,
                    card,
                    new,
                    progress,
                    said: None,
                    deadline: Instant::now() + JOINING,
                    since,
                };
                self.advance(joining).await
            }
            Err(refused) => {
                let _ = progress.send(Err(refused)).await;
                None
            }
        }
    }

    /// Saves the network as the join needs and has a card join it. Gives
    /// the card's name, and whether the network is new.
    async fn start(
        &self,
        name: &str,
        password: Option<String>,
        account: Option<Account>,
        air: &Air<'_>,
    ) -> Result<(String, bool, u64), Refused> {
        let failed = |reason: String| Refused::Failed { reason };
        let listing = self
            .store
            .networks()
            .map_err(|error| failed(error.to_string()))?;
        let saved = listing.saved.iter().any(|saved| saved.network.name == name);
        // A network not saved is joined the way the air says it's joined.
        let security = if saved {
            None
        } else {
            let heard = self.state.borrow().described().nearby;
            let heard = heard.into_iter().find(|nearby| nearby.name == name);
            Some(joined_by(heard.ok_or(Refused::NotNearby)?.security))
        };
        let new = self
            .keep(Wanted {
                name: name.to_string(),
                security,
                password,
                hidden: None,
                priority: None,
                address: None,
                account,
            })
            .await?;

        let card = self.card_for(name, air).await?;
        let since = self.state.borrow().attempts(&card.name);
        change(self.state, |state| state.troubled(&card.name, None));
        let networks = self
            .store
            .networks()
            .map_err(|error| failed(error.to_string()))?;
        let joinable = self.add_card(&card, &networks.saved).await;
        let joinable = joinable.map_err(|error| failed(error.to_string()))?;
        let Some((_, path)) = joinable.into_iter().find(|(held, _)| held == name) else {
            return Err(failed(format!("wpa_supplicant wasn't given {name}")));
        };
        // Joel's pick ends any move or way back the card was on, which,
        // stranded later, would let go of the join he asked for, and lets
        // go of its hold first, so the join isn't aimed at a point gone.
        self.arrivals.borrow_mut().forget(&card.name);
        let was_stopped = self.stopped.borrow_mut().remove(&card.name);
        self.let_go(&card.name, false).await;
        // Marked before it's asked, as the card can leave its point before
        // the ask returns, and unmarked where it's refused.
        let asked = Instant::now();
        self.costs
            .borrow_mut()
            .asked(&card.name, cost::Way::Joel, asked);
        let selected = match self.supplicant.get_interface(&card.name).await {
            Ok(at) => match interface(self.bus, at).await {
                Ok(interface) => interface.select_network(&path.as_ref()).await,
                Err(error) => Err(error),
            },
            Err(error) => Err(error),
        };
        if let Err(error) = selected {
            self.costs.borrow_mut().unasked(&card.name, asked);
            // Left off its network still, a card Joel left stays so.
            if was_stopped {
                self.stopped.borrow_mut().insert(card.name.clone());
            }
            // The move it ended kept the card's other networks off, and
            // with no join to turn them on as it ends, they come on now,
            // unless Joel left it between tries (`together`).
            self.together(&card.name, true).await;
            return Err(failed(format!("wpa_supplicant didn't join it: {error}")));
        }
        // Joel's join ends his Leave: wpa_supplicant tries the network
        // he picked, which isn't to be taken off.
        self.leaving.borrow_mut().remove(&card.name);
        let name = name.escape_debug();
        println!("<6>joining {name} on {}, as asked", card.name);
        Ok((card.name, new, since))
    }

    /// Keeps the network as asked, sealing a password it's given beside its
    /// file, and gives networkd and every card the networks as they now
    /// stand. Anything not asked for stays as it was, or as a new network
    /// starts. Says whether the network is new.
    async fn keep(&self, wanted: Wanted) -> Result<bool, Refused> {
        let failed = |reason: String| Refused::Failed { reason };
        // The networks are read once the vault's open, and any password
        // moved into it, so a password is sealed there and nowhere else.
        self.secrets.ready(self.store).await;
        let listing = self
            .store
            .networks()
            .map_err(|error| failed(error.to_string()))?;
        let saved = listing
            .saved
            .into_iter()
            .find(|saved| saved.network.name == wanted.name);
        let declared = saved.as_ref().is_some_and(|saved| saved.declared);
        let new = saved.is_none();
        let mut network = match saved {
            Some(saved) => saved.network,
            None => Network {
                name: wanted.name.clone(),
                security: wanted.security.ok_or(Refused::NotNearby)?,
                secret: None,
                priority: 0,
                hidden: false,
                address: Address::Network,
                trusted: false,
                account: None,
            },
        };
        if let Some(security) = wanted.security {
            network.security = security;
        }
        // An open network has no use for a password it's given, nor any but
        // an enterprise network for an account.
        let password = wanted
            .password
            .filter(|_| network.security != Security::Open);
        let account = wanted
            .account
            .filter(|_| network.security == Security::Enterprise);
        let changing = wanted.security.is_some()
            || password.is_some()
            || account.is_some()
            || wanted.hidden.is_some()
            || wanted.priority.is_some()
            || wanted.address.is_some();
        if declared && changing {
            return Err(Refused::Declared);
        }
        network.hidden = wanted.hidden.unwrap_or(network.hidden);
        network.priority = wanted.priority.unwrap_or(network.priority);
        network.address = wanted.address.unwrap_or(network.address);
        if network.security == Security::Enterprise {
            network.account = account.or(network.account);
            if network.account.is_none() {
                return Err(Refused::NeedsAccount);
            }
        } else {
            network.account = None;
        }
        let before = network.secret.clone();
        match (network.security, password) {
            (Security::Personal | Security::Enterprise, Some(password)) => {
                // Only WPA2's and WPA3's passwords have a shape to keep to.
                if network.security == Security::Personal {
                    supplicant::psk(&password).map_err(|unjoinable| failed(unjoinable.0.into()))?;
                }
                // Refused for a network its file can't keep, before a
                // password is sealed beside a file never written.
                let file = self.store.password_file(&network).map_err(refused)?;
                let sealed_as = file.file_stem().unwrap_or_default().to_string_lossy();
                let sealed = self.secrets.seal(&sealed_as, &password);
                let sealed =
                    sealed.map_err(|error| failed(format!("can't seal the password: {error}")))?;
                Store::keep_password(&file, &sealed).map_err(|error| failed(error.to_string()))?;
                network.secret = Some(file);
            }
            (Security::Personal | Security::Enterprise, None) if network.secret.is_none() => {
                return Err(Refused::NeedsPassword);
            }
            (Security::Open, _) => network.secret = None,
            _ => {}
        }
        if new || changing {
            self.store.save(&network).map_err(refused)?;
        }
        // A password the network no longer names, since it's open now or
        // its password is kept another way, is taken away.
        if let Some(before) = before.filter(|before| network.secret.as_ref() != Some(before))
            && let Err(error) = self.store.let_go_of_password(&before)
        {
            let name = &network.name;
            eprintln!("<4>{name:?}: can't take away its old password: {error}");
        }
        self.given_everything().await?;
        Ok(new)
    }

    /// The card hearing the network most strongly, or the first there is
    /// when none hears it, as when it hides its name.
    async fn card_for(&self, name: &str, air: &Air<'_>) -> Result<Card, Refused> {
        let failed = |reason: String| Refused::Failed { reason };
        let cards = card::all(Path::new("/sys")).map_err(|error| failed(error.to_string()))?;
        if let Some(at) = air.strongest(name) {
            let at = OwnedObjectPath::try_from(at).map_err(|error| failed(error.to_string()))?;
            let named = match interface(self.bus, at).await {
                Ok(interface) => interface.ifname().await.ok(),
                Err(_) => None,
            };
            if let Some(card) = cards.iter().find(|card| Some(&card.name) == named.as_ref()) {
                return Ok(card.clone());
            }
        }
        cards
            .into_iter()
            .next()
            .ok_or_else(|| failed("there's no Wi-Fi card".into()))
    }

    /// Has a card that's been looking for networks too long, with a saved
    /// one in range, join what it can: wpa_supplicant is asked to join as a
    /// join from the launcher asks, which got a card on a laptop going again
    /// once Joel joined by hand, from what it heard last if that's fresh and
    /// from a new look if not. It picks among every saved network, all turned on
    /// first, rather than this naming one: a network still heard of may
    /// have gone, and joining only it would hold the card there.
    async fn nudge(&self, name: &str, looked: Duration, air: &mut Air<'_>) {
        // A card Joel left looks only as another account says it does, as
        // it has nothing to join, so that's no stall to end. It's no
        // longer counted as looking, as wpa_supplicant says no step to end
        // it, but keeps its wait, so a stream of such looks is said no
        // more often than a card nudged.
        if self.stopped.borrow().contains(name) {
            air.stalls.rest(name);
            return println!("<7>{name} was taken off its network, so isn't asked to join one");
        }
        let listing = match self.store.networks() {
            Ok(listing) => listing,
            Err(error) => return eprintln!("<4>can't list the saved networks: {error}"),
        };
        let names: Vec<&str> = listing
            .saved
            .iter()
            .map(|saved| saved.network.name.as_str())
            .collect();
        let Some(network) = air.best_heard(name, &names) else {
            return;
        };
        let cards = card::all(Path::new("/sys")).unwrap_or_default();
        let Some(card) = cards.into_iter().find(|card| card.name == name) else {
            return;
        };
        if let Err(error) = self.add_card(&card, &listing.saved).await {
            return eprintln!("<4>can't give {name} its networks: {error}");
        }
        let asked = match self.supplicant.get_interface(name).await {
            Ok(at) => match interface(self.bus, at).await {
                Ok(interface) => interface.reassociate().await,
                Err(error) => Err(error),
            },
            Err(error) => Err(error),
        };
        match asked {
            Ok(()) => println!(
                "<5>{name} looked for networks for {} s with {} in range; asking it to join",
                looked.as_secs(),
                network.escape_debug()
            ),
            Err(error) => eprintln!("<4>{name} wasn't asked to join: {error}"),
        }
    }

    /// Says how far the join has got, if that's news, and settles it once
    /// the card is done. Gives back a join still going.
    async fn advance(&self, mut joining: Joining) -> Option<Joining> {
        let progress = (self.state.borrow()).progress(&joining.card, &joining.name, joining.since);
        let stage = match progress {
            Progress::Joining => Stage::Joining,
            Progress::GettingAddress => Stage::GettingAddress,
            Progress::Checking | Progress::Reached(Reach::Checking) => Stage::Checking,
            Progress::Reached(Reach::Online) => Stage::Online,
            Progress::Reached(Reach::SignIn) => Stage::SignIn,
            Progress::Reached(Reach::Limited) => Stage::Limited,
            Progress::Troubled(Trouble::WrongPassword) => {
                self.settle(joining, Err(Refused::WrongPassword)).await;
                return None;
            }
            Progress::Troubled(Trouble::TurnedAway) => {
                self.settle(joining, Err(Refused::TurnedAway)).await;
                return None;
            }
            Progress::Troubled(Trouble::ServerUnproven) => {
                self.settle(joining, Err(Refused::ServerUnproven)).await;
                return None;
            }
            Progress::Gone => {
                let gone = Refused::Failed {
                    reason: format!("{} has gone", joining.card),
                };
                self.settle(joining, Err(gone)).await;
                return None;
            }
        };
        if joining.said != Some(stage) {
            // Whoever asked may have stopped listening, which changes nothing.
            let _ = joining.progress.send(Ok(stage)).await;
            joining.said = Some(stage);
        }
        if stage.is_final() {
            self.settle(joining, Ok(())).await;
            return None;
        }
        Some(joining)
    }

    /// Ends the join: says why it couldn't, forgets a network it saved that
    /// the card couldn't join, and turns the card's other networks back on
    /// when it couldn't. Joined, they stay off while the card is on it, and
    /// come on again as it leaves.
    async fn settle(&self, joining: Joining, outcome: Result<(), Refused>) {
        let Joining {
            name, card, new, ..
        } = &joining;
        match outcome {
            Ok(()) => {
                println!("<6>joined {} on {card}", name.escape_debug());
                self.picked.borrow_mut().insert(card.clone());
                self.add_card_named(card).await;
            }
            Err(refused) => {
                let named = name.escape_debug();
                println!("<5>{card} couldn't join {named}: {refused:?}");
                self.picked.borrow_mut().remove(card);
                // Forgotten from the store and from what Describe reads
                // before the refusal is said, so whoever asked finds it
                // saved nowhere once told. The state used to change only
                // as the cards were given their networks again, after the
                // refusal and networkd's reload, so a test's Describe read
                // the network still saved 0.1 s after it (2026-11-27).
                if *new {
                    forget_unjoined(self.store, self.state, name);
                }
                let _ = joining.progress.send(Err(refused)).await;
                if *new {
                    let _ = self.given_everything().await;
                } else {
                    self.add_card_named(card).await;
                }
                // wpa_supplicant may still be trying the network it was
                // asked to join, so the others are turned on whatever step
                // the card is at, as it's no longer picked. A move begun
                // during the join keeps them off till it ends, and a card
                // Joel left between the join's tries till its next is taken
                // off.
                let alone = self.alone.borrow().contains(card);
                let leaving = self.leaving.borrow().contains_key(card);
                match others::others_given(alone, leaving, false, "") {
                    Others::Kept => {}
                    Others::KeptTillTakenOff => {
                        self.alone.borrow_mut().insert(card.clone());
                    }
                    Others::On => self.turn_on_networks(card).await,
                }
            }
        }
    }

    /// Changes the saved networks as asked, and says how it went once
    /// networkd and wpa_supplicant have every network as it now stands.
    async fn answer(&self, ask: Ask, joining: Option<&str>) {
        let (changed, done) = match ask {
            Ask::Join { .. } | Ask::Lookup { .. } => {
                unreachable!("the main loop answers joins and lookups itself")
            }
            Ask::Scan { done } => {
                let _ = done.send(self.scan().await);
                return;
            }
            Ask::Ready { bssid, done } => {
                let _ = done.send(self.ready(&bssid).await);
                return;
            }
            Ask::Roam { bssid, way, done } => {
                let _ = done.send(self.roam(&bssid, joining, Missed::GoesBack, way).await);
                return;
            }
            Ask::Leave { name, done } => {
                let _ = done.send(self.leave(&name).await);
                return;
            }
            Ask::Save { saving, done } => {
                let wanted = Wanted {
                    name: saving.name,
                    security: Some(joined_by(saving.security)),
                    password: saving.password,
                    hidden: saving.hidden,
                    priority: saving.priority,
                    address: saving.address.map(|address| match address {
                        service::Address::Network => Address::Network,
                        service::Address::Card => Address::Card,
                        service::Address::Random => Address::Random,
                    }),
                    account: saving.account.map(given),
                };
                let _ = done.send(self.keep(wanted).await.map(|_| ()));
                return;
            }
            Ask::Radio { on, done } => {
                let _ = done.send(self.turn_radio(on));
                return;
            }
            Ask::Scanning { scanning, done } => {
                let _ = done.send(self.look_as(scanning).await);
                return;
            }
            Ask::Forget { name, done } => {
                let _ = done.send(self.forget(&name).await);
                return;
            }
            Ask::Trust {
                name,
                trusted,
                done,
            } => (self.store.trust(&name, trusted), done),
        };
        let answer = match changed {
            Ok(()) => self.given_everything().await,
            Err(failure) => Err(refused(failure)),
        };
        // Whoever asked may have stopped waiting, which changes nothing.
        let _ = done.send(answer);
    }

    /// The cards on a network, or on any where `name` is none.
    fn cards_on(&self, name: Option<&str>) -> Vec<String> {
        self.state
            .borrow()
            .described()
            .cards
            .into_iter()
            .filter(|card| {
                card.network.is_some()
                    && name.is_none_or(|name| card.network.as_deref() == Some(name))
            })
            .map(|card| card.name)
            .collect()
    }

    /// Forgets the network. Its cards go off the air as Joel asked, so the
    /// disconnect it makes is no change of point for what one during a
    /// call costs, said so before it's asked, and taken back where it's
    /// refused.
    async fn forget(&self, name: &str) -> Result<(), Refused> {
        let cards = self.cards_on(Some(name));
        let now = Instant::now();
        for card in &cards {
            self.costs.borrow_mut().left(card, now);
        }
        let forgot = match self.store.forget(name) {
            Ok(_) => self.given_everything().await,
            Err(failure) => Err(refused(failure)),
        };
        if forgot.is_err() {
            for card in &cards {
                self.costs.borrow_mut().unleft(card);
            }
        }
        forgot
    }

    /// Turns every Wi-Fi radio on or off. Turned off, each card on a
    /// network goes off the air as Joel asked, which is no change of point
    /// for what one during a call costs, said so before it's asked.
    fn turn_radio(&self, on: bool) -> Result<(), Refused> {
        let cards = if on { Vec::new() } else { self.cards_on(None) };
        let now = Instant::now();
        for card in &cards {
            self.costs.borrow_mut().left(card, now);
        }
        let turned = radio(on);
        if turned.is_err() {
            for card in &cards {
                self.costs.borrow_mut().unleft(card);
            }
        }
        turned
    }

    /// Takes every card on the network off it.
    async fn leave(&self, name: &str) -> Result<(), Refused> {
        let cards = self.cards_on(Some(name));
        if cards.is_empty() {
            return Err(Refused::NotJoined);
        }
        // Each card is left whether or not one before it would, so a card
        // that won't leave doesn't keep the rest on, and the refusal says
        // which didn't.
        let mut unleft = Vec::new();
        for card in cards {
            if let Err(error) = self.leave_card(&card).await {
                unleft.push(format!("{card} didn't leave {name}: {error}"));
            } else {
                println!("<6>{card} left {}, as asked", name.escape_debug());
            }
        }
        if unleft.is_empty() {
            return Ok(());
        }
        Err(Refused::Failed {
            reason: unleft.join("; "),
        })
    }

    /// Takes the card off its network. Left mid-move, a card isn't sent
    /// back to the network it left, and one that won't leave keeps its
    /// move.
    async fn leave_card(&self, card: &str) -> zbus::Result<()> {
        // A leave is no change of point for what one during a call costs,
        // said so before it's asked, as the card can step off its point
        // before the disconnect returns.
        self.costs.borrow_mut().left(card, Instant::now());
        // Between one try and the next, as a way back is or a card that
        // fell off, wpa_supplicant refuses a disconnect and would join at
        // its next try, so the card is taken off that try as it begins
        // (`leaving`). networkd can still say it's on that network until
        // it hears it fell off.
        let disconnected = async {
            let at = self.supplicant.get_interface(card).await?;
            interface(self.bus, at).await?.disconnect().await
        };
        let between = match disconnected.await {
            Ok(()) => false,
            Err(zbus::Error::MethodError(error, _, _)) if error.as_str() == NOT_CONNECTED => true,
            Err(error) => {
                self.costs.borrow_mut().unleft(card);
                return Err(error);
            }
        };
        self.arrivals.borrow_mut().forget(card);
        self.stopped.borrow_mut().insert(card.to_owned());
        if between {
            self.leaving
                .borrow_mut()
                .insert(card.to_owned(), Instant::now());
            println!("<6>{card} is between tries, so is taken off its next");
        } else {
            // What a move kept off is freed, as a card left between a way
            // back's tries says no step leaving one. Turned on, its
            // networks aren't joined after this, as wpa_supplicant keeps a
            // card it disconnected off until asked to join.
            self.leaving.borrow_mut().remove(card);
            self.together(card, true).await;
        }
        self.let_go(card, false).await;
        Ok(())
    }

    /// Takes a card Joel left between tries off the try it's begun, now
    /// wpa_supplicant holds a network to disconnect it from. A try that
    /// ended before the disconnect reached it leaves the card to be taken
    /// off its next. A card in a join the shell asked for isn't free, as
    /// the join turns its networks on as it ends.
    async fn take_off(&self, card: &str, free: bool) {
        let Some(asked) = self.leaving.borrow().get(card).copied() else {
            return;
        };
        // Said again before it's asked, as the leave's first say is let go
        // of once `GIVES_UP` passes with no step, as tries can take
        // (`Costs::left`).
        self.costs.borrow_mut().left(card, Instant::now());
        let left = async {
            interface(self.bus, self.supplicant.get_interface(card).await?)
                .await?
                .disconnect()
                .await
        };
        match left.await {
            Ok(()) => {
                // Said with how long since Joel left it, so a try begun
                // long after, as one asked by hand, shows why it's undone.
                let since = asked.elapsed().as_secs();
                println!("<6>{card} was taken off its next try, {since} s after it was left");
                self.leaving.borrow_mut().remove(card);
                self.together(card, free).await;
            }
            Err(zbus::Error::MethodError(error, _, _)) if error.as_str() == NOT_CONNECTED => {
                println!("<7>{card} had no try under way to take off, so its next is");
            }
            // Tried again only at the try's end (`settled`), so said in
            // full: the card may stay on a network Joel left.
            Err(error) => {
                self.costs.borrow_mut().unleft(card);
                println!(
                    "<4>{card} wasn't taken off its next try, so may join the network Joel \
                     left: {error}"
                );
            }
        }
    }

    /// Whether wpa_supplicant says the card is on a network now, rather
    /// than in a signal it may have sent before Joel left it.
    async fn completed(&self, card: &str) -> bool {
        let step = async {
            interface(self.bus, self.supplicant.get_interface(card).await?)
                .await?
                .state()
                .await
        };
        match step.await {
            Ok(step) => step == "completed",
            // Kept left on a read that fails, as a stale join would, but
            // said, as it then keeps a stuck look from being nudged.
            Err(error) => {
                println!("<4>{card} stays marked left, as its step couldn't be read: {error}");
                false
            }
        }
    }

    /// Moves the card on an access point's network to it, for the chooser
    /// or for whoever compares one access point with another.
    ///
    /// The network is held to that point until the card comes off it.
    /// Left free, wpa_supplicant took the card back to the point it
    /// preferred within a minute, three times on 15 Nov 2026, and each
    /// move went silent for 200 to 800 ms. It's held before the move, so
    /// what the card hears meanwhile can't take it back, and let go if
    /// the move fails.
    ///
    /// Held, wpa_supplicant can take the card there itself on what it
    /// hears, and a card on its way or there already isn't asked again,
    /// which would join it over.
    ///
    /// A card on its way back isn't moved: the way back would follow the
    /// new point, and a card reaching the one it went back to would be
    /// counted elsewhere and let go. A card in the join the shell asked
    /// for, `joining`, has its networks turned on by the join as it ends.
    /// One that misses its point goes where `missed` says. The card's next
    /// change is marked as made `way` before it's asked, as it can leave
    /// its point before the ask returns, and unmarked where it's refused
    /// (cost.rs).
    async fn roam(
        &self,
        bssid: &str,
        joining: Option<&str>,
        missed: Missed,
        way: cost::Way,
    ) -> Result<(), Refused> {
        let roamer = self.state.borrow().roamer(bssid);
        let card = match roamer {
            Ok(card) => card,
            Err(refused) => {
                // Most often the point readied for went unheard before the
                // move was asked, as wpa_supplicant forgot it. The card is
                // found by its ready, as the refusal names none, and put back
                // as it was, so a card that was free isn't left held there.
                let readied = self.readied.borrow_mut().taken_for(bssid);
                if let Some((card, held_before)) = readied {
                    self.kept_where_it_is(&card, held_before).await;
                }
                return Err(refused);
            }
        };
        let asked = Instant::now();
        self.costs.borrow_mut().asked(&card, way, asked);
        let moved = self.roam_card(&card, bssid, joining, missed).await;
        if moved.is_err() {
            self.costs.borrow_mut().unasked(&card, asked);
        }
        moved
    }

    /// Moves that card to the access point, as `roam` says: for a caller
    /// that knows the card, as one its point asked to move does, so a point
    /// another card hears too still moves this one.
    ///
    /// A card on a move away from a point that warned it drops the card
    /// isn't moved for anyone else until it lands, and one that's warned
    /// is moved whatever step it's at: its point can warn it mid-rekey,
    /// which isn't a join on its way to the point it's sent to.
    ///
    /// `missed` says where a move that misses goes, and so whether it's a
    /// warned move, the only kind that lets the card join what it hears:
    /// that also decides whether a move under way refuses it, whether a
    /// look is stopped for it and whether it's timed from the point left.
    async fn roam_card(
        &self,
        card: &str,
        bssid: &str,
        joining: Option<&str>,
        missed: Missed,
    ) -> Result<(), Refused> {
        let card = card.to_owned();
        // Taken by every move, refused or not, so none is read by a later
        // move it wasn't kept for.
        let readied = self.readied.borrow_mut().taken(&card);
        let held_before = held_before_the_move(readied, self.held.borrow().contains_key(&card));
        let busy = self
            .arrivals
            .borrow()
            .busy(&card, missed == Missed::LetJoin);
        // Its hold is left as it is: `ready` refuses a busy card, so a
        // readied one found busy here began its way back or warned move
        // since, which held it to that move's point in place of the ready.
        // Put back as it was before the ready, it would be let go or held
        // where it is partway into that move.
        if let Some(busy) = busy {
            return Err(Refused::Failed {
                reason: format!("{card} {}", busy.why()),
            });
        }
        // A move already under way is put back as it stood if this ask
        // fails, held to its point again, so its timer still sends the card
        // back, other networks off, should it reach neither point.
        let before = self.arrivals.borrow().saved(&card);
        let moving = before.is_some();
        let roamed = async {
            let interface =
                interface(self.bus, self.supplicant.get_interface(&card).await?).await?;
            let network = interface.current_network().await?;
            self.hold(&network, bssid).await?;
            self.held.borrow_mut().insert(card.clone(), network.clone());
            let step = interface.state().await?;
            if missed == Missed::GoesBack && self.on_its_way(&card, bssid, &step) {
                println!("<7>{card} is {step} on its own, held to {bssid}");
                // Held, wherever it joins is judged by this point. One
                // already in a move has it aimed here, keeping its way back.
                if step != "completed" {
                    self.arrivals
                        .borrow_mut()
                        .heading(&card, bssid, Instant::now());
                }
                Ok(())
            } else {
                // A card with no gateway yet is still on its point.
                let from = self.state.borrow().point_of(&card);
                if from.is_none() && missed == Missed::GoesBack {
                    println!("<4>{card} moves to {bssid} with no point known to go back to");
                }
                // A failed move that doesn't go back is let join what it
                // hears, so it keeps nothing off (`Arrivals::returns`).
                let warned = missed == Missed::LetJoin;
                let returns =
                    self.arrivals
                        .borrow()
                        .returns(&card, from.as_deref(), warned, Instant::now());
                if returns {
                    self.keep_alone(&card, &interface, &network).await;
                }
                // A move asked while the card looks waits for the look,
                // asked last, so one begun as its networks were turned off
                // is seen.
                let mut looking = interface.scanning().await.unwrap_or(false);
                // A look over every channel takes 5 to 6 s, as long as a
                // point that drops the card may give it, so a warned move
                // ends the look rather than wait for it. That's whoever's
                // look it is: one the launcher or the chooser asked for
                // ends short, with what it heard so far, and says nothing
                // of why, a fair trade with a drop seconds away.
                if looking && warned {
                    match interface.abort_scan().await {
                        Ok(()) => {
                            println!("<6>{card} stops looking to move before it's dropped");
                            looking = false;
                        }
                        // wpa_supplicant refuses alike a look it can't stop
                        // and one that ended since it was asked, which
                        // brings no end of look to wait for: so it's asked
                        // again whether the card still looks.
                        Err(error) => {
                            looking = interface.scanning().await.unwrap_or(true);
                            if looking {
                                println!(
                                    "<4>{card} moves once its look ends, not stopped: {error}"
                                );
                            }
                        }
                    }
                }
                {
                    let mut arrivals = self.arrivals.borrow_mut();
                    // Timed from the point it's on all the same, so one that
                    // never leaves it, or falls short, is let go in time.
                    match from.as_deref().filter(|_| !returns) {
                        Some(left) => arrivals.asked_away(&card, left, bssid, Instant::now()),
                        None => arrivals.asked(&card, from.as_deref(), bssid, Instant::now()),
                    }
                    if looking {
                        arrivals.looking(&card);
                    }
                }
                let roamed = interface.roam(bssid).await;
                // Forgotten only here, since a failure before the ask is
                // none of a move already on its way.
                if roamed.is_err() && !moving {
                    self.arrivals.borrow_mut().forget(&card);
                }
                roamed
            }
        };
        if let Err(error) = roamed.await {
            if let Some(before) = before {
                let to = before.to().to_owned();
                println!("<6>{card} keeps on its move to {to}, as the move to {bssid} failed");
                // A move with nowhere to go back to kept nothing off, so
                // what this ask turned off comes on again.
                let alone = before.goes_back();
                self.resume(&card, before).await;
                if !alone {
                    self.together(&card, joining != Some(card.as_str())).await;
                }
            } else {
                self.together(&card, joining != Some(card.as_str())).await;
                self.kept_where_it_is(&card, held_before).await;
            }
            return Err(refused_move(&card, bssid, &error));
        }
        println!("<6>{card} moved to {bssid}, as asked");
        println!("<7>{card} keeps to {bssid} until it comes off its network");
        Ok(())
    }

    /// Sends a card back to the access point it left, held there, where
    /// its move hasn't reached the point it was asked to in time, so it's
    /// on its network again rather than looking for the one it missed, as
    /// it did for 18 s on 16 Nov 2026. It's moved there as any move is;
    /// where wpa_supplicant refuses that, as for a card off its network,
    /// that network alone is selected, the only point it may join being
    /// the one it left. wpa_supplicant carries on with whatever join it
    /// had queued, and took the Roadside Inn so when only asked to join
    /// again (2026-11-20), so the card's other networks stay off until it's
    /// joined. One that never left its point is held to it again and left
    /// there, and a card in a join Joel asked for is left to it. One whose
    /// point warned it drops the card isn't sent back there: it's let join
    /// what it hears, its other networks on.
    ///
    /// Says whether the way back was asked, or the card left where it got
    /// to, so a caller lets the card's network go otherwise, and it can
    /// join wherever it's heard.
    async fn go_back(
        &self,
        Unreached {
            card,
            from,
            to,
            why,
            returns,
        }: Unreached,
        free: bool,
    ) -> bool {
        if !free {
            println!("<6>{card} is left to the join asked for, short of {to}");
            self.alone.borrow_mut().remove(&card);
            return false;
        }
        if why == Short::Unstarted {
            if self.under_way(&card, &from).await {
                println!("<7>{card} has left {from} for {to} after all, so goes on");
                return true;
            }
            if self.waits_on_look(&card, &from).await {
                println!("<7>{card} hasn't left {from} for {to}, as it's looking, so waits");
                return true;
            }
        }
        if !returns {
            let short = match why {
                Short::Late { after } => {
                    format!("didn't reach {to} within {} ms", after.as_millis())
                }
                Short::Off => format!("came off its network short of {to}"),
                Short::Unstarted => format!("never left {from} for {to}"),
            };
            println!("<4>{card} {short}, and {from} drops it, so it may join any point again");
            self.arrivals.borrow_mut().forget(&card);
            self.together(&card, free).await;
            return false;
        }
        let held = self.held.borrow().get(&card).cloned();
        match why {
            Short::Late { after } => println!(
                "<4>{card} didn't reach {to} within {} ms, so goes back to {from}",
                after.as_millis()
            ),
            Short::Off => {
                println!("<4>{card} came off its network short of {to}, so goes back to {from}");
            }
            Short::Unstarted => return self.stays(&card, &from, &to, held, free).await,
        }
        let gone_back = async {
            let interface =
                interface(self.bus, self.supplicant.get_interface(&card).await?).await?;
            let network = match held {
                Some(network) => network,
                None => interface.current_network().await?,
            };
            self.hold(&network, &from).await?;
            self.held.borrow_mut().insert(card.clone(), network.clone());
            self.arrivals
                .borrow_mut()
                .back(&card, &from, Instant::now());
            match interface.roam(&from).await {
                Ok(()) => Ok(()),
                Err(refused) => {
                    println!("<7>{card} joins {from} alone, as it couldn't move: {refused}");
                    self.alone.borrow_mut().insert(card.clone());
                    interface.select_network(&network.as_ref()).await
                }
            }
        };
        let Err(error) = gone_back.await else {
            return true;
        };
        self.arrivals.borrow_mut().forget(&card);
        println!("<4>{card} couldn't go back to {from}: {error}");
        self.together(&card, free).await;
        false
    }

    /// Whether a card whose move hasn't left its point, as wifid last
    /// heard, has left it after all, asked of wpa_supplicant, and so has
    /// its move carry on: the step saying so can be on its way across the
    /// bus as the move's time runs out, and ended there, the move would
    /// carry on unfollowed with the card's networks on. A card further on,
    /// in a handshake or done, is asked which point it's on too, as a
    /// rekey on its own point passes through the same steps; one whose
    /// point can't be named is said so and judged by its step alone
    /// (`arrive::has_left_for`). One whose step can't be read is said so
    /// and taken as never having left.
    async fn under_way(&self, card: &str, from: &str) -> bool {
        let read = async {
            let interface = interface(self.bus, self.supplicant.get_interface(card).await?).await?;
            let step = interface.state().await?;
            zbus::Result::Ok((interface, step))
        };
        let (interface, step) = match read.await {
            Ok(read) => read,
            Err(error) => {
                println!(
                    "<4>{card}'s step couldn't be read, so its move is taken as never begun: \
                     {error}"
                );
                return false;
            }
        };
        let mut on = None;
        if arrive::needs_point(&step) {
            let point = async {
                let point = interface.current_access_point().await?;
                zbus::Result::Ok(AccessPoint::new(described(self.bus, &point).await?).heard())
            };
            match point.await {
                Ok(Some(heard)) => on = Some(heard.bssid),
                Ok(None) => println!("<7>{card} is at {step} on a point wifid can't name"),
                Err(error) => {
                    println!("<7>{card} is at {step} on a point that couldn't be read: {error}");
                }
            }
        }
        arrive::has_left_for(&step, on.as_deref(), from)
            && self
                .arrivals
                .borrow_mut()
                .under_way(card, from, Instant::now())
    }

    /// Whether a card whose move hasn't left its point is looking, asked
    /// of wpa_supplicant, and so has its move wait on the look, once: one
    /// begun between the move's asking whether it looked and its ask has
    /// the move queued behind it, which ending the move wouldn't stop.
    async fn waits_on_look(&self, card: &str, from: &str) -> bool {
        let looking = async {
            let interface = interface(self.bus, self.supplicant.get_interface(card).await?).await?;
            interface.scanning().await
        };
        looking.await.unwrap_or(false) && self.arrivals.borrow_mut().waits_on_look(card, from)
    }

    /// Holds a card whose move never left the point it's on to that point
    /// again, and ends the move there: sent back, it would only rejoin the
    /// point it's on. Says whether it was held. A move still queued behind
    /// a look past `LOOK_ENDS` runs once it ends, unfollowed with the
    /// card's networks on, as every move ran before ways back: holding the
    /// network to its point doesn't stop it, as wpa_supplicant 2.12 checks
    /// only that the point and network are still there (sme.c,
    /// `sme_auth_start_cb`). A look over every channel takes 5 to 6 s.
    async fn stays(
        &self,
        card: &str,
        from: &str,
        to: &str,
        held: Option<OwnedObjectPath>,
        free: bool,
    ) -> bool {
        println!("<4>{card} never left {from} for {to}, so stays there");
        let kept = async {
            let network = match held {
                Some(network) => network,
                None => {
                    interface(self.bus, self.supplicant.get_interface(card).await?)
                        .await?
                        .current_network()
                        .await?
                }
            };
            self.hold(&network, from).await?;
            self.held.borrow_mut().insert(card.to_owned(), network);
            zbus::Result::Ok(())
        };
        let kept = kept.await;
        self.arrivals.borrow_mut().forget(card);
        self.together(card, free).await;
        if let Err(error) = &kept {
            println!("<4>{card} couldn't be kept to {from}: {error}");
        }
        kept.is_ok()
    }

    /// Forgets what a move kept of a card wpa_supplicant has let go of: a
    /// card handed over again holds new networks, which a move it no
    /// longer makes would keep off.
    fn gone(&self, card: &str) {
        self.astray.borrow_mut().remove(card);
        self.alone.borrow_mut().remove(card);
        self.held.borrow_mut().remove(card);
        self.picked.borrow_mut().remove(card);
        self.stopped.borrow_mut().remove(card);
        self.leaving.borrow_mut().remove(card);
    }

    /// Puts back a card's move an ask meant to replace failed, held to the
    /// point it was going to again, as the ask held it to its own first.
    async fn resume(&self, card: &str, before: arrive::Saved) {
        let network = self.held.borrow().get(card).cloned();
        if let Some(network) = network
            && let Err(error) = self.hold(&network, before.to()).await
        {
            println!(
                "<4>{card} couldn't be held to {} again: {error}",
                before.to()
            );
        }
        self.arrivals.borrow_mut().resume(card, before);
    }

    /// Forgets every card's move, hold and pick as wpa_supplicant stops or
    /// starts again, cards it never said a step for included: one that's
    /// been on its network since wifid started has said none. The paths
    /// they name were the old wpa_supplicant's, which a new one numbers
    /// again from nought, and it starts on no network, with every network
    /// on.
    fn forget_all(&self) {
        self.astray.borrow_mut().clear();
        self.alone.borrow_mut().clear();
        self.held.borrow_mut().clear();
        self.picked.borrow_mut().clear();
        self.stopped.borrow_mut().clear();
        self.leaving.borrow_mut().clear();
        self.arrivals.borrow_mut().clear();
    }

    /// Takes in a card come off its network. One that falls off partway
    /// into a move goes back, held, before wpa_supplicant takes another
    /// network. Otherwise it's let go, and its networks turned on where
    /// it's free: a join the shell asked for turns the others back on as
    /// it ends, however it ends, so a card in one is left to it.
    async fn came_off(&self, card: &str, free: bool) {
        let back = self.arrivals.borrow_mut().fell_off(card);
        if let Some(back) = back
            && self.go_back(back, free).await
        {
            return;
        }
        // Selected alone, wpa_supplicant starts its join over, saying the
        // card off its network meanwhile, so a way back is given its time.
        if free && self.arrivals.borrow().going_back(card) {
            return;
        }
        self.release(card, free).await;
    }

    /// Lets a card off its network join whatever it hears: no longer on
    /// the network Joel picked, its other networks on where it's free, and
    /// its network let go.
    async fn release(&self, card: &str, free: bool) {
        self.free(card, free).await;
        self.let_go(card, free).await;
    }

    /// Takes a card off the network Joel picked and out of a move's
    /// keeping alone, with its other networks on where it's free.
    async fn free(&self, card: &str, free: bool) {
        self.picked.borrow_mut().remove(card);
        // A card Joel left between tries keeps its networks as they are
        // until it's taken off its next (`leaving`).
        if self.leaving.borrow().contains_key(card) {
            return;
        }
        self.alone.borrow_mut().remove(card);
        if free {
            self.turn_on_networks(card).await;
        }
    }

    /// Sends each card whose move is late back to the point it left, and
    /// lets each whose way back is late join whatever it hears. A card in
    /// the join the shell asked for, `joining`, is left to it.
    async fn overdue(&self, joining: Option<&str>, now: Instant) {
        let free = |card: &str| joining != Some(card);
        let unreached = self.arrivals.borrow_mut().unreached(now);
        for late in unreached {
            let card = late.card.clone();
            if self
                .arrived(&card, &late.to, free(&card), late.why.left(), None)
                .await
            {
                continue;
            }
            if !self.go_back(late, free(&card)).await {
                self.let_go(&card, false).await;
            }
        }
        let stranded = self.arrivals.borrow_mut().stranded(now);
        // A way back is sent only from a move that left, so has left too.
        for (card, to, going) in stranded {
            if !self
                .arrived(&card, &to, free(&card), true, Some(going))
                .await
            {
                self.stranded(&card, &to, going, free(&card)).await;
            }
        }
    }

    /// Whether a card whose move's time has run out is on the point it was
    /// moving to after all, asked of wpa_supplicant: its reply comes after
    /// every signal it sent before, so a join completed as the time ran
    /// out, its signal not yet read, is seen. One that is ends its move as
    /// any arrival does. One done on a point wifid can't name is there
    /// only once its move has `left`, on the network the move holds
    /// (`arrive::reached`). Where wpa_supplicant can't say, it isn't,
    /// said so that a verdict from a failed read is told from a miss. A
    /// way back already handed back as stranded is said found there as
    /// its time, `going`, ran out, since when it got there isn't known.
    async fn arrived(
        &self,
        card: &str,
        to: &str,
        free: bool,
        left: bool,
        going: Option<Duration>,
    ) -> bool {
        let held = self.held.borrow().get(card).cloned();
        let there = async {
            let interface = interface(self.bus, self.supplicant.get_interface(card).await?).await?;
            if interface.state().await? != "completed" {
                return zbus::Result::Ok(None);
            }
            let point = interface.current_access_point().await?;
            let heard = AccessPoint::new(described(self.bus, &point).await?).heard();
            let on = heard.map(|heard| heard.bssid);
            // Only a point that can't be named, of a move that left, needs
            // its network asked.
            let on_its_network =
                on.is_none() && left && Some(interface.current_network().await?) == held;
            Ok(Some((on, on_its_network)))
        };
        let (on, on_its_network) = match there.await {
            Ok(Some(on)) => on,
            Ok(None) => return false,
            Err(error) => {
                println!("<7>{card}'s step or point couldn't be read, so isn't at {to}: {error}");
                return false;
            }
        };
        if !arrive::reached(on.as_deref(), to, left, on_its_network) {
            // One that never left is said so as it's judged where it is
            // (`under_way`).
            if on.is_none() && left {
                println!(
                    "<7>{card} is done on a point wifid can't name, not on the network its move \
                     holds, so isn't taken as at {to}"
                );
            }
            return false;
        }
        let arrived = self
            .arrivals
            .borrow_mut()
            .joined(card, on.as_deref(), Instant::now());
        let at = on.as_deref().unwrap_or("a point wifid can't name");
        match (arrived, going) {
            (Some(arrived), _) => println!("{}", arrived.said(card)),
            (None, Some(going)) => println!(
                "<6>{card} was found at {at} as its {} ms ran out, so isn't let go",
                going.as_millis()
            ),
            (None, None) => println!("<6>{card} reached {at} as its time ran out"),
        }
        self.settled(card, free).await;
        true
    }

    /// Lets a card that hasn't got back to the point it left within its
    /// time join whatever it hears, its other networks on again, so one
    /// whose point has gone too isn't held to it. It's off the network
    /// Joel picked, if that was the one, as a card come off it is.
    async fn stranded(&self, card: &str, to: &str, going: Duration, free: bool) {
        println!(
            "<4>{card} didn't get back to {to} within {} ms, so may join any network",
            going.as_millis()
        );
        self.free(card, free).await;
        // Not to look again once it's taken another network, as a card
        // let go of a hold does: that look had it leave the Roadside Inn
        // for the point that wouldn't answer, 0.2 s after joining (VM,
        // 2026-11-20).
        self.let_go(card, false).await;
    }

    /// Turns off the card's networks but the one it's moving on, so
    /// wpa_supplicant can't take another as the point it's moving to
    /// fails. Left on, it was joining the Roadside Inn as wifid heard
    /// the move had failed, and turning that join down as the card went
    /// back had it blame the point the card went back to, ignore it for
    /// ten seconds and look 800 ms for another (2026-11-20). The move
    /// doesn't need them off, and a way back still works with one on, so
    /// a network that won't turn off, as one forgotten meanwhile, is said
    /// and the move goes on.
    async fn keep_alone(
        &self,
        card: &str,
        interface: &InterfaceProxy<'_>,
        network: &OwnedObjectPath,
    ) {
        self.alone.borrow_mut().insert(card.to_owned());
        let others = match interface.networks().await {
            Ok(others) => others,
            Err(error) => {
                println!("<4>{card} moves with its networks on, unlisted: {error}");
                return;
            }
        };
        for other in others.iter().filter(|other| *other != network) {
            let off = async { self.joinable(other).await?.set_enabled(false).await };
            if let Err(error) = off.await {
                let other = other.as_str();
                println!("<4>{card} moves with {other} on, as it wouldn't turn off: {error}");
            }
        }
    }

    /// Turns the card's other networks on again where a move kept them
    /// off. A card on the network Joel picked keeps them off while it's
    /// on it, and one in a join the shell asked for has them turned on as
    /// the join ends, however it ends. One Joel left between tries keeps
    /// them as they are until it's taken off its next (`leaving`).
    async fn together(&self, card: &str, free: bool) {
        if self.leaving.borrow().contains_key(card) {
            return;
        }
        let alone = self.alone.borrow_mut().remove(card);
        if alone && free && !self.picked.borrow().contains(card) {
            println!("<7>{card}'s other networks are on again");
            self.turn_on_networks(card).await;
        }
    }

    /// Whether the card, at this step, is joining the access point it's
    /// held to or is on it already. Any join while held is to that point.
    fn on_its_way(&self, card: &str, bssid: &str, step: &str) -> bool {
        let there = self
            .state
            .borrow()
            .joined()
            .iter()
            .any(|joined| joined.card == card && joined.point.eq_ignore_ascii_case(bssid));
        supplicant::holds_a_network(step) && (step != "completed" || there)
    }

    /// Holds the card's network to the access point it's on, then has it
    /// look over the channel alone of the one it's about to move to. The
    /// kernel keeps what it hears 30 s, and looks for a point it's
    /// forgotten as the move begins: 145 ms of the 401 ms one move went
    /// silent (2026-11-15), the replies held for the card meanwhile lost
    /// as it left straight after. Looked for beforehand, they're given it
    /// as it comes back.
    ///
    /// Held where it is, what the look hears can't take the card anywhere,
    /// so the look is apart from the move. Held to the next point instead,
    /// wpa_supplicant moved on what the look heard, and the two went
    /// silent as one, 253 ms with 57 of them the look's (2026-11-15).
    async fn ready(&self, bssid: &str) -> Result<(), Refused> {
        let card = self.state.borrow().roamer(bssid)?;
        let held_before = self.held.borrow().contains_key(&card);
        // Held anew, a way back couldn't reach the point it went back to,
        // and a card leaving a point that drops it would be held back to
        // that point partway into the move.
        let busy = self.arrivals.borrow().busy(&card, false);
        if let Some(busy) = busy {
            return Err(Refused::Failed {
                reason: format!("{card} {}", busy.why()),
            });
        }
        let frequency = self
            .state
            .borrow()
            .around(&card)
            .iter()
            .find(|point| point.bssid.eq_ignore_ascii_case(bssid))
            .map(|point| point.frequency)
            .filter(|&frequency| frequency != 0);
        let held = async {
            let interface =
                interface(self.bus, self.supplicant.get_interface(&card).await?).await?;
            let network = interface.current_network().await?;
            let point = interface.current_access_point().await?;
            let on = AccessPoint::new(described(self.bus, &point).await?).heard();
            let on = on.map(|heard| heard.bssid);
            // Should the move asked next never come, a card held back to a
            // point that warned it would wait there until it's dropped.
            let on = on.filter(|on| self.holds_to(&card, on));
            if let Some(on) = &on {
                self.hold(&network, on).await?;
                self.held.borrow_mut().insert(card.clone(), network);
            }
            zbus::Result::Ok((interface, on))
        };
        let (interface, on) = match held.await {
            Ok(held) => {
                self.readied.borrow_mut().readied(&card, bssid, held_before);
                held
            }
            Err(error) => {
                self.let_go(&card, false).await;
                return Err(Refused::Failed {
                    reason: format!("{card} couldn't be held where it is: {error}"),
                });
            }
        };
        // Looking over every channel takes 5 to 6 s, longer than a move
        // waits, so one whose channel isn't known moves as it did.
        let Some(frequency) = frequency else {
            println!("<7>{card} moves to {bssid} without looking, its channel unknown");
            return Ok(());
        };
        let looking = HashMap::from([
            ("Type", zvariant::Value::from("active")),
            ("Channels", zvariant::Value::from(vec![(frequency, 20_u32)])),
        ]);
        let kept = on.map_or_else(|| "held nowhere".to_owned(), |on| format!("kept to {on}"));
        println!("<7>{card} looks over {frequency} MHz for {bssid}, {kept} until it moves");
        // A card already looking is refused, and the move waits for that
        // look instead.
        if let Err(error) = interface.scan(looking).await {
            println!("<7>{card} didn't look before moving: {error}");
        }
        Ok(())
    }

    /// Whether a card on that access point may be held to it: not while
    /// the point is one that warned it drops the card (`Arrivals::drops`),
    /// which is said, as whatever holds it would leave it there to be.
    fn holds_to(&self, card: &str, bssid: &str) -> bool {
        let dropping = self.arrivals.borrow().drops(card, bssid, Instant::now());
        if dropping {
            println!("<7>{card} isn't held to {bssid}, as it warned it drops the card");
        }
        !dropping
    }

    /// Holds a card whose move was refused, with none under way before it,
    /// to the point it's on again, where it was held there when the move
    /// was asked (`kept_on`). Let go, a look asked next for a point
    /// wpa_supplicant forgot runs with the card free, and what it hears
    /// may take the card to any point of its network (`acts::roam`).
    async fn kept_where_it_is(&self, card: &str, held_before: bool) {
        let on = self.state.borrow().point_of(card);
        let network = self.held.borrow().get(card).cloned();
        let kept = kept_on(held_before, on, |on| self.holds_to(card, on));
        if let (Some(on), Some(network)) = (kept, network) {
            match self.hold(&network, &on).await {
                Ok(()) => {
                    println!("<7>{card} keeps to {on}, as its move was refused");
                    return;
                }
                Err(error) => println!("<4>{card} couldn't be held to {on} again: {error}"),
            }
        }
        self.let_go(card, false).await;
    }

    /// Has wpa_supplicant join the network only at that access point, or at
    /// any, given `any`.
    async fn hold(&self, network: &OwnedObjectPath, bssid: &str) -> zbus::Result<()> {
        let fields = HashMap::from([("bssid", zvariant::Value::from(bssid))]);
        self.joinable(network).await?.set_properties(fields).await
    }

    /// Lets go of a warned card that looked for the points asked as long
    /// as it may with no end said in time (`Looks::lapsed`), so it rejoins
    /// wherever it's heard once dropped, as one that heard none of them
    /// is, rather than waiting held to be.
    async fn look_lapsed(&self, card: &str, joining: Option<&str>) {
        // One moved meanwhile, by its chooser or Joel, is held to where
        // it's going, and its move lets it go if it misses: going from a
        // point that warned it, it never goes back there.
        if self.arrivals.borrow().moving(card) {
            println!("<6>{card}'s look for the points asked never ended in time, as it moves");
            return;
        }
        println!("<4>{card}'s look for the points asked never ended in time, so may join any");
        // The look was the warning's heed, so a call waits on it no more.
        let on = self.state.borrow().point_of(card);
        self.heed_ended(card, on.as_deref());
        self.let_go(card, joining != Some(card)).await;
    }

    /// Lets the network the card was held to join at any access point
    /// again, so it can rejoin wherever it's heard once the one it was
    /// held to goes.
    ///
    /// wpa_supplicant can pick again from what it heard before it's let
    /// go, and with that network held to a point that's gone it takes
    /// another network, as it did 110 ms ahead of wifid in a test
    /// (2026-11-15). So a card that's free, not in a join from the
    /// launcher, and on its way to another network by then is marked to
    /// look again once there, in `settled`.
    async fn let_go(&self, card: &str, free: bool) {
        let Some(network) = self.held.borrow_mut().remove(card) else {
            return;
        };
        // A network taken away with the card's others, as wpa_supplicant
        // starts again or the store changes, is gone with its hold.
        match self.hold(&network, "any").await {
            Ok(()) => println!("<7>{card} may join any access point of its network again"),
            Err(error) => println!("<7>{card}'s network wasn't let go: {error}"),
        }
        if free && self.elsewhere(card, &network, true).await {
            println!("<7>{card} took another network while held, and looks again once on it");
            self.astray.borrow_mut().insert(card.to_owned(), network);
        }
    }

    /// Says what the card's access point asked of it, and follows an ask
    /// that warns the point drops the card (transition.rs).
    ///
    /// Only a card held to its point is moved: wpa_supplicant follows an
    /// ask for one that isn't itself, and keeps a held one where it is,
    /// since only that point matches. Held, it goes to the point the ask
    /// would rather of those it hears, or is let go when it hears none,
    /// so it can rejoin wherever it's heard once dropped.
    ///
    /// Neither that move, nor one already under way from the point, goes
    /// back to the point that drops the card should it miss: the card is
    /// let join what it hears instead, its other networks on. A way back
    /// `roam` refuses for keeps its hold and its timer. A card already
    /// leaving the point on such a move keeps to it, as the point warns
    /// again until the card is gone, and one whose whole network drops it
    /// is let go. A card in the join the shell asked for, `joining`, has
    /// its networks turned on by the join as it ends.
    ///
    /// A card hearing none of the points named looks over their channels
    /// first. Says the look it waits on, if any, so the request is heeded
    /// again as the look ends, with what it heard.
    async fn asked(
        &self,
        card: &str,
        request: &Request,
        joining: Option<&str>,
        looked: Looked,
    ) -> Option<Look> {
        let (from, heard, link) = hearing(&self.state.borrow(), card);
        if looked == Looked::Not {
            println!("<6>{}", request.said(card, from.as_deref()));
        }
        let held = self.held.borrow().contains_key(card);
        let leaving = self.arrivals.borrow().leaves_a_drop(card);
        let followed = request.heed(from.as_deref(), &heard, held, leaving, looked.over(), link);
        // Said once kept, so the line stands for what the chooser and the
        // moves now hold, not only for what was decided.
        if let Some(from) = from.as_deref() {
            let lasts = request.keeps_off(&followed);
            // The boot clock is read with `now`, as the kept copy of the
            // warning's end is carried between them by their gap.
            let (now, boot) = now_on_either_clock();
            let until = lasts.map(|lasts| now + lasts);
            self.arrivals
                .borrow_mut()
                .heeded(card, from, &followed, until);
            if let (Some(lasts), Some(until)) = (lasts, until) {
                change(self.state, |state| {
                    followed.keep_warned(state, (card, from), leaving, (now, until));
                });
                let kept = boot.and_then(|boot| {
                    self.warned
                        .borrow_mut()
                        .warned(card, from, until, (now, boot))
                });
                match kept {
                    Ok(forgotten) => {
                        for said in forgotten {
                            eprintln!("<4>wifid {said}");
                        }
                    }
                    Err(error) => {
                        eprintln!(
                            "<4>can't keep {from}'s warning to {card} past a restart: {error}"
                        );
                    }
                }
                let minutes = lasts.as_secs() / 60;
                println!(
                    "<7>{card}'s chooser keeps off {from} for {minutes} minutes, as it warned"
                );
            }
        }
        match followed {
            Heed::Stay => println!("<7>{card} stays where it is, as the ask warns nothing"),
            Heed::Unheld => {
                println!("<6>{card} isn't held to its point, so the ask is left to wpa_supplicant");
            }
            Heed::Leaving => {
                let from = from.as_deref().unwrap_or("its point");
                println!("<6>{card} is already leaving {from}, so its move stands");
            }
            Heed::NetworkDrops => {
                println!("<6>{card}'s whole network drops it, so it may join any point again");
                self.let_go(card, joining != Some(card)).await;
            }
            Heed::Unproven => {
                println!(
                    "<6>{card} was warned unprotected on an open network, so may join any again"
                );
                // A move under way from the point won't go back there
                // should it miss (`Arrivals::heeded`).
                self.let_go(card, joining != Some(card)).await;
            }
            Heed::Move(bssid) => match self.roam_card(card, &bssid, joining, Missed::LetJoin).await
            {
                Ok(()) => println!("<6>{card} moves to {bssid} before it's dropped"),
                Err(refused) => {
                    println!("<4>{card} couldn't move to {bssid} before it's dropped: {refused:?}");
                    if let Some(from) = from.as_deref() {
                        let arrivals = self.arrivals.borrow();
                        change(self.state, |state| {
                            Heed::move_refused(state, &arrivals, (card, from));
                        });
                    }
                }
            },
            Heed::Look(channels) => {
                if let Some((looked, after)) = self.look_for_asked(card, &channels, looked).await {
                    return Some(Look {
                        from,
                        looked,
                        after,
                    });
                }
                println!("<6>{card} can't look for the points asked, so may join any again");
                self.heed_ended(card, from.as_deref());
                self.let_go(card, joining != Some(card)).await;
            }
            Heed::LetGo if looked == Looked::Failed => {
                println!("<6>{card}'s look for the points asked failed, so may join any again");
                self.let_go(card, joining != Some(card)).await;
            }
            Heed::LetGo => {
                println!("<6>{card} hears none of the points asked, so may join any again");
                // Kept above as a let-go, the look this warning began, its
                // heed, has ended (`Heed::keep_warned`).
                self.let_go(card, joining != Some(card)).await;
            }
        }
        None
    }

    /// Ends the heed of the warning from the point a card is on, as
    /// wifid's look first couldn't start or lapsed, so a call's give-way
    /// doesn't wait on it (`State::heed_ended`). A refused move's heed
    /// ends by `Heed::move_refused`.
    fn heed_ended(&self, card: &str, from: Option<&str>) {
        if let Some(from) = from {
            change(self.state, |state| state.heed_ended(card, from));
        }
    }

    /// Has a card look over these channels for the points a request names,
    /// saying how far it's looked once the look is asked, and the number
    /// of wpa_supplicant's answer, so a look's end said before it is known
    /// for another's (`Looks::ended`). A look already under way may be
    /// over other channels, as the chooser's are, so it's stopped the
    /// first time and this one asked as it ends; asked whoever began it,
    /// it ends short, as a warned move's does (`roam_card`).
    async fn look_for_asked(
        &self,
        card: &str,
        channels: &[u32],
        looked: Looked,
    ) -> Option<(Looked, u32)> {
        let path = self.supplicant.get_interface(card).await.ok()?;
        let interface = interface(self.bus, path.clone()).await.ok()?;
        let over: Vec<(u32, u32)> = channels.iter().map(|&frequency| (frequency, 20)).collect();
        let looking = HashMap::from([
            ("Type", zvariant::Value::from("active")),
            ("Channels", zvariant::Value::from(over)),
        ]);
        let asked = (&looking,);
        let scan = || answered(self.bus, &path, "Scan", &asked);
        let mhz: Vec<String> = channels.iter().map(ToString::to_string).collect();
        let mhz = mhz.join(", ");
        let said = |card: &str, after: u32| {
            println!("<6>{card} hears none of the points asked, so looks over {mhz} MHz");
            Some((Looked::Done, after))
        };
        match scan().await {
            Ok(after) => said(card, after),
            Err(_) if looked == Looked::Not && interface.scanning().await.unwrap_or(false) => {
                match answered(self.bus, &path, "AbortScan", &()).await {
                    Ok(after) => {
                        println!("<6>{card} stops looking to look over {mhz} MHz");
                        Some((Looked::Stopped, after))
                    }
                    // A look that ended as it was stopped is refused alike,
                    // so one that's over is asked for again at once.
                    Err(_) if !interface.scanning().await.unwrap_or(true) => match scan().await {
                        Ok(after) => said(card, after),
                        Err(refused) => {
                            println!("<4>{card} didn't look over {mhz} MHz: {}", refused.error);
                            None
                        }
                    },
                    // Still under way as the refusal came, so its end is
                    // said after it.
                    Err(refused) => {
                        let error = &refused.error;
                        println!("<4>{card} looks over {mhz} MHz once its look ends: {error}");
                        refused.serial.map(|after| (Looked::Stopped, after))
                    }
                }
            }
            Err(refused) => {
                println!("<4>{card} didn't look over {mhz} MHz: {}", refused.error);
                None
            }
        }
    }

    /// Has a card that went astray as it was let go pick again, now it's
    /// joined. Picking again partway into that join had wpa_supplicant's
    /// next try refused, and the network it was held on ignored for ten
    /// seconds (2026-11-15), so it waits until the join is done. A card
    /// that moved with its other networks off has them on again, unless a
    /// way back is still followed past a join elsewhere: it ends that, as
    /// the card reaches its point or is stranded.
    ///
    /// A card Joel left between tries is taken off the network it joined,
    /// as its first step may have come too soon for it. One he left is
    /// joined again only once wpa_supplicant says so now: a join it said
    /// before the Leave can be read after it.
    async fn settled(&self, card: &str, free: bool) {
        if self.leaving.borrow().contains_key(card) {
            return self.take_off(card, free).await;
        }
        let stopped = self.stopped.borrow().contains(card);
        if !stopped || self.completed(card).await {
            self.stopped.borrow_mut().remove(card);
        }
        if !self.arrivals.borrow().moving(card) {
            self.together(card, free).await;
        }
        let Some(held) = self.astray.borrow_mut().remove(card) else {
            return;
        };
        if !free || !self.elsewhere(card, &held, false).await {
            return;
        }
        let looked = async {
            interface(self.bus, self.supplicant.get_interface(card).await?)
                .await?
                .reassociate()
                .await
        };
        match looked.await {
            Ok(()) => println!("<6>{card} looks again, having taken another network while held"),
            Err(error) => eprintln!("<4>{card} can't look again once let go: {error}"),
        }
    }

    /// Whether the card is on, or on its way to, another network than
    /// that one; only on it, unless `on_its_way` will do.
    async fn elsewhere(&self, card: &str, network: &OwnedObjectPath, on_its_way: bool) -> bool {
        let asked = async {
            let interface = interface(self.bus, self.supplicant.get_interface(card).await?).await?;
            let step = interface.state().await?;
            let on = if on_its_way {
                supplicant::holds_a_network(&step)
            } else {
                step == "completed"
            };
            zbus::Result::Ok(on && interface.current_network().await? != *network)
        };
        asked.await.unwrap_or_else(|error| {
            eprintln!("<4>can't read which network {card} is on: {error}");
            false
        })
    }

    /// Has every card wpa_supplicant drives look for networks now.
    async fn scan(&self) -> Result<(), Refused> {
        let failed = |error: zbus::Error| Refused::Failed {
            reason: format!("wpa_supplicant didn't list its cards: {error}"),
        };
        for card in self.supplicant.interfaces().await.map_err(failed)? {
            let looking = HashMap::from([("Type", zvariant::Value::from("active"))]);
            let asked = match interface(self.bus, card.clone()).await {
                Ok(interface) => interface.scan(looking).await,
                Err(error) => Err(error),
            };
            // A card already looking is refused, and the shell hears what
            // that look finds anyway, as often as every ten seconds, so
            // only something else is worth a line for whoever is debugging.
            match asked {
                Err(zbus::Error::MethodError(name, _, _))
                    if name.as_str() == "fi.w1.wpa_supplicant1.Interface.ScanError" => {}
                Err(error) => println!("<7>{} didn't look for networks: {error}", card.as_str()),
                Ok(()) => {}
            }
        }
        Ok(())
    }

    /// Has every card look as often as `scanning` says below -70 dBm, and
    /// keep an access point it no longer hears as long, now, with no join
    /// again: wpa_supplicant takes a network's background look afresh as
    /// it's changed on the network a card is on, and keeps the age for the
    /// card. Both hold till it or wifid starts again, which takes up the
    /// machine's own from `modules/wpa_supplicant`, and every card and
    /// network given it afterwards looks by it too (`scans.rs`). It's taken only once
    /// every card has, so one refused partway is asked again.
    async fn look_as(&self, scanning: Scanning) -> Result<(), Refused> {
        let failed = |error: zbus::Error| Refused::Failed {
            reason: format!(
                "wpa_supplicant didn't take how to look, so some cards may; ask again: {error}"
            ),
        };
        let refused = self.scans.borrow().refuses(scanning);
        if let Some(reason) = refused {
            return Err(Refused::Failed { reason });
        }
        for card in self.supplicant.interfaces().await.map_err(failed)? {
            let interface = interface(self.bus, card.clone()).await.map_err(failed)?;
            self.look_by(&interface, scanning).await.map_err(failed)?;
            let name = interface
                .ifname()
                .await
                .unwrap_or_else(|_| card.to_string());
            let (every, forget) = (scanning.every, scanning.forget);
            println!(
                "<6>{name} looks every {every} s on a weak link, keeping unheard points {forget} s"
            );
        }
        self.scans.borrow_mut().asked(scanning);
        Ok(())
    }

    /// Has the card keep an access point it no longer hears as long as the
    /// pair says, and each network it holds look as often, both halves at
    /// once, in the order that keeps each network looking sooner than its
    /// card forgets should a write fail partway (`scans::writes`).
    async fn look_by(
        &self,
        interface: &InterfaceProxy<'_>,
        scanning: Scanning,
    ) -> zbus::Result<()> {
        let background = scanning.background();
        for half in scans::writes(interface.forget_after().await?, scanning) {
            match half {
                scans::Half::Age => interface.set_forget_after(scanning.forget).await?,
                scans::Half::Looks => {
                    for network in interface.networks().await? {
                        let fields =
                            HashMap::from([("bgscan", zvariant::Value::from(background.as_str()))]);
                        self.joinable(&network)
                            .await?
                            .set_properties(fields)
                            .await?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Has networkd read its files again and gives wpa_supplicant every
    /// card's networks again, as the store now holds them.
    async fn given_everything(&self) -> Result<(), Refused> {
        let reloaded = reload_networkd(self.bus).await;
        self.add_cards().await;
        reloaded.map_err(|error| Refused::Failed {
            reason: format!("networkd didn't read its files again: {error}"),
        })
    }

    async fn joinable(&self, network: &OwnedObjectPath) -> zbus::Result<JoinableProxy<'_>> {
        JoinableProxy::builder(self.bus)
            .path(network.clone())?
            .cache_properties(CacheProperties::No)
            .build()
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// wpa_supplicant's refusal of a roam, as it sends one: an error by
    /// this name replying to the call, with these two strings.
    fn refusal(name: &str, said: &(&str, &str)) -> zbus::Error {
        let roam = zbus::Message::method_call("/fi/w1/wpa_supplicant1/Interfaces/0", "Roam")
            .and_then(|call| call.build(&"02:00:00:00:0a:00"))
            .expect("a roam to a made-up point couldn't be built");
        let reply = zbus::Message::error(&roam.header(), name)
            .and_then(|error| error.build(said))
            .expect("a refusal of the roam couldn't be built");
        zbus::Error::from(reply)
    }

    /// A network the launcher saves, open, so it keeps no password.
    fn open(name: &str) -> network::Network {
        network::Network {
            name: name.to_owned(),
            security: network::Security::Open,
            secret: None,
            priority: 0,
            hidden: false,
            address: network::Address::Network,
            trusted: false,
            account: None,
        }
    }

    // That the refusal is said only after this is seen in the joins-when-
    // asked VM test alone, whose wrong password reaches wpa_supplicant.
    #[test]
    fn a_network_saved_for_a_join_that_didn_t_happen_is_saved_nowhere_once_forgotten() {
        let root = tempfile::TempDir::new().expect("no directory for the store");
        let store = Store {
            declared: root.path().join("etc"),
            saved: root.path().join("var"),
            runtime: root.path().join("run"),
            defaults: root.path().join("etc/90-wifi.network"),
        };
        for directory in [&store.declared, &store.saved, &store.runtime] {
            fs::create_dir(directory).expect("no directory in the store");
        }
        fs::write(&store.defaults, "[Match]\nType=wlan\n").expect("no defaults");
        for name in ["Lantern", "Roadside Inn"] {
            store
                .save(&open(name))
                .expect("a network couldn't be saved");
        }
        let (state, _shell) = watch::channel(State::default());
        let listing = store.networks().expect("the store couldn't be read");
        change(&state, |state| state.saved(&listing.saved));

        forget_unjoined(&store, &state, "Lantern");

        assert_eq!(
            state.borrow().saved_names(),
            vec!["Roadside Inn".to_owned()],
            "a network whose join was refused still read as saved once forgotten, \
             so Describe would show it saved after the refusal"
        );
        assert!(
            !store.saved.join("lantern.network").exists(),
            "the refused network's file was kept"
        );
    }

    #[test]
    fn a_refused_move_keeps_a_held_card_to_its_point_unless_that_point_warned() {
        let on = || Some("02:00:00:00:01:00".to_owned());
        let holds = |_: &str| true;
        let warned = |_: &str| false;

        assert_eq!(
            kept_on(true, on(), holds),
            on(),
            "a card held where it was before a refused move was let go, so a look \
             asked next could take it anywhere"
        );
        assert_eq!(
            kept_on(false, on(), holds),
            None,
            "a card that was free before the refused move was held all the same"
        );
        assert_eq!(
            kept_on(true, on(), warned),
            None,
            "a card was held back to a point that warned it drops the card"
        );
        assert_eq!(
            kept_on(true, None, holds),
            None,
            "a card on no known point was held to one"
        );
    }

    #[test]
    fn a_refused_move_reads_whether_the_card_was_held_before_it_was_readied() {
        assert!(
            !held_before_the_move(Some(false), true),
            "a card free before ready held it for the move was taken as held, so a \
             refused move would pin it where it is"
        );
        assert!(
            held_before_the_move(Some(true), true),
            "a card held before it was readied was taken as free"
        );
        assert!(
            held_before_the_move(None, true),
            "a held card moved with no ready, as a warned one is, was taken as free"
        );
        assert!(
            !held_before_the_move(None, false),
            "a free card moved again after a look was taken as held"
        );
    }

    // What no test reaches: that `roam` takes a ready when it refuses a
    // point no longer heard, that `roam_card` takes it before its busy
    // return, and that `kept_where_it_is` holds or lets go by what's taken.
    // Each runs against wpa_supplicant over D-Bus, which nothing here
    // stands in for, and no VM test has a roam refused.
    #[test]
    fn a_card_readied_twice_before_its_move_keeps_how_it_was_before_the_first() {
        let mut readies = Readies::default();
        readies.readied("wlan0", "02:00:00:00:01:00", false);
        readies.readied("wlan0", "02:00:00:00:02:00", true);

        assert_eq!(
            readies.taken("wlan0"),
            Some(false),
            "a card free before two readies read as held, held there by the first, so \
             a refused move would pin it where it is"
        );
    }

    #[test]
    fn a_move_refused_before_its_card_is_known_finds_the_card_by_its_ready() {
        let mut readies = Readies::default();
        readies.readied("wlan0", "02:00:00:00:01:00", false);
        readies.readied("wlan1", "02:00:00:00:02:00", true);

        assert_eq!(
            readies.taken_for("02:00:00:00:02:00".to_uppercase().as_str()),
            Some(("wlan1".to_owned(), true)),
            "a move refused as its point went unheard didn't find the card readied for \
             it, so the card stayed held as the ready left it"
        );
        assert_eq!(
            readies.taken("wlan1"),
            None,
            "a refused move left its ready behind, for a later move to read"
        );
        assert_eq!(
            readies.taken_for("02:00:00:00:03:00"),
            None,
            "a move to a point no card was readied for took another card's ready"
        );
        assert_eq!(
            readies.taken("wlan0"),
            Some(false),
            "one card's refused move took another's ready"
        );
    }

    #[test]
    fn a_move_takes_its_card_s_ready_whatever_point_it_s_to() {
        let mut readies = Readies::default();
        readies.readied("wlan0", "02:00:00:00:01:00", false);

        assert_eq!(
            readies.taken("wlan0"),
            Some(false),
            "a move of the readied card didn't find its ready"
        );
        assert_eq!(
            readies.taken_for("02:00:00:00:01:00"),
            None,
            "a ready outlived the move of its card, for a later refusal to read"
        );
    }

    #[test]
    fn a_move_to_a_point_wpa_supplicant_forgot_is_told_from_other_bad_asks() {
        // hostap's own words for every bad argument, said first, and those
        // it says second of a point it no longer holds, written out rather
        // than read from BSS_FORGOTTEN, so a change to those words fails.
        let bad = "Did not receive correct message arguments.";
        let forgotten = "Target BSS not found";
        let refused = |name: &str, said: (&str, &str)| {
            refused_move("wlan0", "02:00:00:00:0a:00", &refusal(name, &said))
        };
        assert_eq!(
            refused(INVALID_ARGS, (bad, forgotten)),
            Refused::NotNearby,
            "a move to a forgotten point wasn't refused as out of reach"
        );
        assert!(
            matches!(
                refused(INVALID_ARGS, (bad, "Invalid hardware address format")),
                Refused::Failed { .. }
            ),
            "a malformed address was taken for a forgotten point"
        );
        assert!(
            matches!(
                refused(NOT_CONNECTED, (bad, forgotten)),
                Refused::Failed { .. }
            ),
            "another refusal was taken for a forgotten point"
        );
    }

    #[test]
    fn a_card_handed_over_has_landed_only_if_it_stayed_on_one_point_throughout() {
        const DESK: &str = "/fi/w1/wpa_supplicant1/Interfaces/1/BSSs/3";
        const HALL: &str = "/fi/w1/wpa_supplicant1/Interfaces/1/BSSs/4";
        let completed = ["completed"; 2];
        assert!(
            joined_throughout(completed, [Some(DESK), Some(DESK)]),
            "a card joined to one point throughout wasn't taken as landed there"
        );
        assert!(
            !joined_throughout(completed, [Some(HALL), Some(DESK)]),
            "a move that failed back between the reads was taken as landed at its target"
        );
        assert!(
            !joined_throughout(["completed", "associating"], [Some(DESK), Some(DESK)]),
            "a card that began a join between the reads was taken as landed"
        );
        assert!(
            !joined_throughout(["4way_handshake", "completed"], [Some(HALL), Some(HALL)]),
            "a join that ended between the reads was taken as landed before its signal"
        );
        assert!(
            !joined_throughout(completed, [None, None]),
            "a card whose point couldn't be read was taken as landed nowhere"
        );
    }

    #[test]
    fn a_warning_kept_before_a_restart_keeps_the_moves_and_the_chooser_off_its_point() {
        const DESK: &str = "02:00:00:00:01:00";
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("warned");
        // An hour on from the `Instant` read now, so a take-in that timed
        // the warning by its own read of the clock, rather than by the
        // pair it's handed, would end it an hour early.
        let now = Instant::now() + Duration::from_secs(3600);
        let boot = Boot::now().expect("the boot clock");
        let until = now + Duration::from_secs(600);
        Warned::none(&file)
            .warned("wlan2", DESK, until, (now, boot))
            .expect("kept");
        let arrivals = RefCell::new(Arrivals::default());
        let state = watch::Sender::new(State::default());

        let warned = take_in_warnings(&file, Ok((now, boot)), &arrivals, &state);

        // To the millisecond of its end, as it was kept and read by the
        // same pair of clocks.
        let last = until - Duration::from_millis(1);
        assert!(
            arrivals.borrow().drops("wlan2", DESK, last),
            "a move from a point that warned before a restart would go back there"
        );
        assert_eq!(
            state.borrow().warned_from("wlan2", last),
            Some(DESK),
            "the chooser heard a point that warned before a restart"
        );
        assert!(
            !arrivals.borrow().drops("wlan2", DESK, until),
            "a warning taken in after a restart kept the way back off past its end"
        );
        assert_eq!(
            state.borrow().warned_from("wlan2", until),
            None,
            "a warning taken in after a restart kept the chooser off past its end"
        );
        let (mut arrivals, mut state) = (Arrivals::default(), State::default());
        let said = keep_off_as_warned(&warned, &mut arrivals, &mut state, (now, boot));
        assert_eq!(
            said,
            vec![format!(
                "wlan2 keeps off {DESK} for 10 more minutes, as it warned before"
            )],
            "a point kept off as it warned before a restart wasn't said so"
        );
    }

    #[test]
    fn warnings_kept_as_the_boot_clock_can_t_be_read_are_never_written_over() {
        const DESK: &str = "02:00:00:00:01:00";
        const HALL: &str = "02:00:00:00:02:00";
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("warned");
        let (now, boot) = clocks_now().expect("the boot clock");
        let hall = now + Duration::from_secs(600);
        Warned::none(&file)
            .warned("wlan3", HALL, hall, (now, boot))
            .expect("kept");
        let arrivals = RefCell::new(Arrivals::default());
        let state = watch::Sender::new(State::default());
        let unreadable = io::Error::from_raw_os_error(libc::EINVAL);

        let mut warned = take_in_warnings(&file, Err(unreadable), &arrivals, &state);

        assert!(
            !arrivals.borrow().drops("wlan3", HALL, now),
            "a warning was taken in by a boot clock that couldn't be read"
        );
        // The clock reads again by the next warning.
        let desk = now + Duration::from_secs(60);
        warned
            .warned("wlan2", DESK, desk, (now, boot))
            .expect("kept");
        assert_eq!(
            Warned::kept_in(&file, boot).0.lasting(now, boot),
            vec![
                ("wlan2".to_owned(), DESK.to_owned(), desk),
                ("wlan3".to_owned(), HALL.to_owned(), hall)
            ],
            "a warning kept once the boot clock couldn't be read at the start wrote over another \
             card's"
        );
    }

    #[tokio::test]
    async fn a_card_found_joining_as_wifid_starts_is_settled_once_landed_or_said_unread() {
        const DESK: &str = "/fi/w1/wpa_supplicant1/Interfaces/1/BSSs/3";
        const DESK_ADDRESS: &str = "02:00:00:00:03:00";
        let state = watch::Sender::new(State::default());
        change(&state, |state| {
            let desk = air::Heard {
                name: "Lantern".to_owned(),
                security: state::Security::Personal,
                signal: -50,
                bssid: DESK_ADDRESS.to_owned(),
                frequency: 2437,
                age: 0,
                radio: radio::Radio::default(),
            };
            state.heard(DESK, Some(desk), boot::Instant::now());
            for card in ["wlan2", "wlan3", "wlan4"] {
                state.joining(card);
            }
        });

        let said = settle_joins_by(&state, async |card: &str| match card {
            "wlan2" => Ok((true, Some(DESK.to_owned()))),
            "wlan3" => Ok((false, Some(DESK.to_owned()))),
            _ => Err("wpa_supplicant can't find it".to_owned()),
        })
        .await;

        assert_eq!(
            state.borrow().still_joining(),
            vec!["wlan3".to_owned(), "wlan4".to_owned()],
            "a card found landed as wifid started was left joining, or one still joining or \
             unread was taken as landed"
        );
        assert_eq!(
            state.borrow().point_of("wlan2").as_deref(),
            Some(DESK_ADDRESS),
            "a card found landed as wifid started wasn't put at the point it landed on"
        );
        assert_eq!(
            said,
            vec![
                "<4>can't read how far wlan4 has joined, so it's left joining: wpa_supplicant \
                 can't find it"
                    .to_owned()
            ],
            "a card whose join couldn't be read wasn't said once, as left joining"
        );
    }

    #[test]
    fn a_card_handed_over_is_at_the_point_its_later_read_names() {
        let path = |path: &str| OwnedObjectPath::try_from(path).expect("a path");
        let desk = path("/fi/w1/wpa_supplicant1/Interfaces/1/BSSs/3");
        let hall = path("/fi/w1/wpa_supplicant1/Interfaces/1/BSSs/4");
        let completed = ["completed"; 2];
        assert_eq!(
            landed_from(completed, [Some(desk.clone()), Some(desk.clone())]),
            (true, Some(desk.clone())),
            "a card on one point throughout wasn't landed there"
        );
        assert_eq!(
            landed_from(completed, [Some(desk.clone()), Some(hall.clone())]),
            (false, Some(hall)),
            "a card that moved between the reads was put at the point it left"
        );
        assert_eq!(
            landed_from(completed, [Some(desk), Some(path("/"))]),
            (false, None),
            "a card that left its point between the reads was put at one"
        );
    }

    /// logind's word that the machine goes to sleep, or wakes.
    fn sleep_said(start: bool) -> PrepareForSleep {
        let message = zbus::Message::signal(
            "/org/freedesktop/login1",
            "org.freedesktop.login1.Manager",
            "PrepareForSleep",
        )
        .and_then(|signal| signal.build(&start))
        .expect("logind's word of sleep couldn't be built");
        PrepareForSleep::from_message(message).expect("not logind's word of sleep")
    }

    #[test]
    fn a_cable_that_reached_before_a_sleep_is_no_fall_as_it_begins_or_ends() {
        let eth0 = |reaches| BTreeMap::from([("eth0".to_owned(), reaches)]);
        let folder = tempfile::tempdir().expect("a folder");
        let warned = RefCell::new(Warned::none(&folder.path().join("warned")));
        let arrivals = RefCell::new(Arrivals::default());
        let (state, asked) = (watch::Sender::new(State::default()), watch::Sender::new(0));
        let now = boot::Instant::now();
        let fell_across = |start: bool| {
            let mut fell = None;
            change(&state, |state| fell = state.cables(&eth0(true), now));
            take_sleep(&sleep_said(start), (&warned, &arrivals, &state), &asked);
            change(&state, |state| fell = state.cables(&eth0(false), now));
            fell
        };

        assert_eq!(
            (fell_across(true), fell_across(false)),
            (None, None),
            "a cable unplugged as the machine slept, or as it woke, was taken as a fall"
        );
    }

    #[test]
    fn the_keep_offs_are_timed_again_as_the_machine_wakes_not_as_it_sleeps() {
        const DESK: &str = "02:00:00:00:01:00";
        let said = sleep_said;
        let folder = tempfile::tempdir().expect("a folder");
        let (now, boot) = clocks_now().expect("the boot clock");
        let mut warned = Warned::none(&folder.path().join("warned"));
        warned
            .warned("wlan2", DESK, now + Duration::from_secs(600), (now, boot))
            .expect("kept");
        let warned = RefCell::new(warned);
        // Kept off a minute, sooner than the warning ends, as a keep-off
        // timed before a sleep differs from its warning once it wakes.
        let minute = now + Duration::from_secs(60);
        let arrivals = RefCell::new(Arrivals::default());
        arrivals.borrow_mut().warned("wlan2", DESK, minute);
        let state = watch::Sender::new(State::default());
        change(&state, |state| state.kept_off("wlan2", DESK, minute));
        let asked = watch::Sender::new(0);
        let later = now + Duration::from_secs(120);
        let kept_off_later = || {
            (
                arrivals.borrow().drops("wlan2", DESK, later),
                state.borrow().warned_from("wlan2", later).is_some(),
                *asked.borrow(),
            )
        };

        take_sleep(&said(true), (&warned, &arrivals, &state), &asked);
        assert_eq!(
            kept_off_later(),
            (false, false, 0),
            "going to sleep timed a keep-off again by its warning, or checked the networks again"
        );
        take_sleep(&said(false), (&warned, &arrivals, &state), &asked);

        assert_eq!(
            kept_off_later(),
            (true, true, 1),
            "waking didn't time the moves' or the chooser's keep-off again by its warning, or \
             check the networks again"
        );
    }

    #[test]
    fn a_warning_kept_with_under_a_second_left_says_a_minute_more() {
        const DESK: &str = "02:00:00:00:01:00";
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("warned");
        let now = Instant::now();
        let boot = Boot::now().expect("the boot clock");
        Warned::none(&file)
            .warned("wlan2", DESK, now + Duration::from_millis(500), (now, boot))
            .expect("kept");
        let (warned, _) = Warned::kept_in(&file, boot);
        let (mut arrivals, mut state) = (Arrivals::default(), State::default());

        let said = keep_off_as_warned(&warned, &mut arrivals, &mut state, (now, boot));

        assert_eq!(
            said,
            vec![format!(
                "wlan2 keeps off {DESK} for 1 more minute, as it warned before"
            )],
            "a warning with under a second left wasn't said to last a minute more"
        );
    }

    #[test]
    fn a_card_is_gone_under_its_own_path_or_any_above_it_alone() {
        let card = "/fi/w1/wpa_supplicant1/Interfaces/1";
        assert!(under(card, ""), "a restart takes every card");
        assert!(under(card, &format!("{card}/")), "a card gone takes itself");
        assert!(
            under(card, "/fi/w1/wpa_supplicant1/Interfaces/"),
            "a parent's path takes every card under it, so only wpa_supplicant is heard on it"
        );
        assert!(
            !under("/fi/w1/wpa_supplicant1/Interfaces/10", &format!("{card}/")),
            "but not another card whose number starts the same"
        );
    }

    #[test]
    fn a_signal_is_taken_whole_only_from_the_wpa_supplicant_running_now() {
        assert!(
            said_by(Some(":1.7"), Some(":1.7")),
            "wpa_supplicant's own signal is taken"
        );
        assert!(
            !said_by(Some(":1.7"), Some(":1.9")),
            "one from a wpa_supplicant since replaced, or forged, isn't"
        );
        assert!(
            !said_by(Some(":1.7"), None),
            "nor one with nobody holding the name, which its going forgets anyway"
        );
        assert!(!said_by(None, Some(":1.7")), "nor one naming no sender");
    }

    #[test]
    fn a_join_is_credited_to_the_point_its_own_signal_names_before_the_last_said() {
        let named = ObjectPath::try_from("/fi/w1/wpa_supplicant1/Interfaces/1/BSSs/4")
            .expect("the path is one");
        let said = zvariant::Value::ObjectPath(named);
        let last = "/fi/w1/wpa_supplicant1/Interfaces/1/BSSs/2";

        assert_eq!(
            credited(Some(&said), Some(last)).as_deref(),
            Some("/fi/w1/wpa_supplicant1/Interfaces/1/BSSs/4"),
            "a point named with the join is the one joined"
        );
        assert_eq!(
            credited(None, Some(last)).as_deref(),
            Some(last),
            "a join naming none is credited to the last point said"
        );
        // The root, said of a card on no point, names nothing `joined`
        // knows, so it asks wpa_supplicant where the card is.
        let root = zvariant::Value::ObjectPath(ObjectPath::try_from("/").expect("the root is one"));
        assert_eq!(
            credited(Some(&root), Some(last)).as_deref(),
            Some("/"),
            "the root is passed on, never taken for the last point said"
        );
        assert_eq!(
            credited(None, None),
            None,
            "with none said either, wpa_supplicant is asked"
        );
    }

    #[test]
    fn another_account_is_heard_only_saying_a_card_begins_to_look() {
        let step = |step: &str| {
            HashMap::from([(
                "State".to_owned(),
                OwnedValue::from(zvariant::Str::from(step.to_owned())),
            )])
        };
        let interface = "fi.w1.wpa_supplicant1.Interface";

        assert!(
            begins_looking(interface, &step("scanning")),
            "a card beginning to look"
        );
        assert!(
            !begins_looking(interface, &step("completed")),
            "not a card said joined, which would end a move"
        );
        assert!(
            !begins_looking("fi.w1.wpa_supplicant1.BSS", &step("scanning")),
            "nor anything said of an access point"
        );
        assert!(
            !begins_looking(interface, &HashMap::new()),
            "nor a change saying no step"
        );
    }

    #[test]
    fn another_account_may_say_only_a_card_off_every_network_and_in_no_move_looks() {
        assert!(
            may_be_said_looking("disconnected", false),
            "a card stopped where it stands"
        );
        assert!(
            !may_be_said_looking("completed", false),
            "not one joined, which would be taken as leaving its network"
        );
        assert!(
            !may_be_said_looking("authenticating", false),
            "nor one joining"
        );
        assert!(
            !may_be_said_looking("disconnected", true),
            "nor one in a move, which would be sent back"
        );
    }

    #[test]
    fn another_accounts_look_is_taken_as_its_step_alone() {
        // A look said with a point beside it, which a forger could aim
        // the next join's credit at.
        let said = || {
            let point = ObjectPath::try_from("/fi/w1/wpa_supplicant1/Interfaces/1/BSSs/4")
                .expect("the path is one");
            HashMap::from([
                (
                    "State".to_owned(),
                    OwnedValue::from(zvariant::Str::from("scanning")),
                ),
                ("CurrentBSS".to_owned(), OwnedValue::from(point)),
            ])
        };
        let properties = |taken: Option<HashMap<String, OwnedValue>>| {
            taken.map(|taken| taken.into_keys().collect::<Vec<_>>())
        };

        let off = stranger_look(said(), "disconnected", false);
        let joined = stranger_look(said(), "completed", false);

        assert_eq!(
            properties(off),
            Some(vec!["State".to_owned()]),
            "of a card off every network, its step alone, never a point"
        );
        assert_eq!(properties(joined), None, "of one joined, nothing");
    }

    #[test]
    fn another_accounts_look_is_said_only_as_it_changes_something() {
        assert!(
            says_a_stranger_looked("disconnected", false),
            "said as it changes the card's step"
        );
        assert!(
            !says_a_stranger_looked("scanning", true),
            "unsaid while the card's look is counted already"
        );
        assert!(
            says_a_stranger_looked("scanning", false),
            "said as it starts the count of a card at rest"
        );
        // A count runs only while the stored step is "scanning", so this
        // row guards the step's half should the two ever drift apart.
        assert!(
            says_a_stranger_looked("disconnected", true),
            "said as it changes the card's step, whatever is counted"
        );
    }

    #[test]
    fn a_card_is_said_at_only_a_point_of_its_own_or_none() {
        let card = "/fi/w1/wpa_supplicant1/Interfaces/1";
        let at = |path: &'static str| {
            let path = ObjectPath::try_from(path).expect("the path is one");
            of_card(card, &zvariant::Value::ObjectPath(path))
        };

        assert!(
            at("/fi/w1/wpa_supplicant1/Interfaces/1/BSSs/4"),
            "its own point"
        );
        assert!(at("/"), "or none");
        assert!(
            !at("/fi/w1/wpa_supplicant1/Interfaces/2/BSSs/4"),
            "not another card's point"
        );
        assert!(
            !at("/fi/w1/wpa_supplicant1/Interfaces/12/BSSs/4"),
            "nor one whose card's number only starts as its own"
        );
        assert!(
            !of_card(card, &zvariant::Value::U32(4)),
            "nor anything but a path"
        );
    }

    // zbus hands a stream each message only once the one before has been
    // taken, as a channel with room for one does, so nothing it says after
    // that gets through, replies included, until somebody reads.
    #[tokio::test]
    async fn measuring_that_panics_stops_wifid_saying_why() {
        let measuring = tokio::spawn(async { panic!("the boot clock can't be read") });

        let why = measuring_stopped(measuring).await.to_string();
        assert!(
            why.starts_with("measuring the access points stopped: ")
                && why.contains("the boot clock can't be read"),
            "a panic in measuring didn't say it was measuring that stopped, and why: {why}"
        );
    }

    #[tokio::test]
    async fn a_drained_stream_is_read_while_nobody_reads_what_it_gave() {
        let (feeding, fed) = mpsc::channel(1);
        let stream = futures_util::stream::unfold(fed, |mut fed| async move {
            fed.recv().await.map(|said| (said, fed))
        });
        let mut drained = drained(stream);

        let feeder = async {
            for said in 0..100 {
                feeding.send(said).await.unwrap();
            }
        };
        let kept_up = tokio::time::timeout(Duration::from_secs(5), feeder).await;

        assert!(kept_up.is_ok(), "the stream stopped taking messages");
        drop(feeding);
        let mut heard = Vec::new();
        while let Some(said) = drained.recv().await {
            heard.push(said);
        }
        assert_eq!(heard, (0..100).collect::<Vec<_>>());
    }
}
