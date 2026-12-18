//! Keeps the network's queue on this machine, sorted by the slices'
//! classes, so a call, music and what Joel waits on never queue behind the
//! work he started.
//!
//! The queue that fills when this machine uploads isn't its own: it's the
//! modem's or the router's, first come first served, where a call's packets
//! wait behind a build's. So on every link with a default route, the shaper
//! sends and receives a little slower than the connection can take, through CAKE,
//! and the queue forms here instead, short and sorted into CAKE's four
//! tins. How fast "a little slower" is, the one-way controller finds as it
//! goes, from each direction's own delay, as the recorder measures it
//! (src/live.rs); its pings to distant hosts only say each one's quiet
//! round trip (src/trips.rs). Which tin a connection
//! goes to, nftables decides from the cgroup of the socket that opened it
//! (the table in nixos.nix): the shaper keeps that table's sets of cgroups
//! current (src/classes/), and its queues on each uplink (src/qdisc/).
//!
//! `shaper --help`, and each command's, say what each takes
//! (src/commands.rs); `SHAPER_HOSTS` stands for `--hosts`, and
//! `SHAPER_TURN_DOWNLOAD`, set to `1`, keeps every download turned
//! through its IFB, so a test can count what each class received.

mod bars;
mod call;
mod classes;
mod commands;
mod cost;
mod cpu;
mod day;
mod first;
mod held;
mod hops;
mod house;
mod icmp;
mod kernel;
mod lanes;
mod links;
mod live;
mod networks;
mod oneway;
mod pin;
mod probe;
mod proof;
mod qdisc;
mod rate;
mod realtime;
mod record;
mod reflectors;
mod replay;
mod restart;
mod room;
#[cfg(test)]
mod sim;
mod stamp;
mod status;
mod trace;
mod trips;
mod tunnel;
mod vpndelay;
mod waiting;
mod why;

use probe::{Echo, Probes};
use qdisc::steer;
use rate::{Bounds, Direction, float};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Read, Write};
use std::net::SocketAddrV4;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant, SystemTime};
use terminal_kit::{Context, Exit, Failure};

const TABLE: &str = "shaper";
const STEP: Duration = Duration::from_millis(200);

/// A rate each way, in kbit/s.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Held {
    up: u64,
    down: u64,
}

/// Whether the controller holds a link under its most either way now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Resting,
    Holding,
}

/// Where a network with no anchor starts each stay, in kbit/s: under most home
/// connections both ways, so its first seconds of load don't queue at the
/// modem, until the controller's first second leaves it unlimited while
/// no queue stands.
const FIRST: Held = Held {
    up: 10_000,
    down: 50_000,
};
const FLOOR: Held = Held {
    up: 1_000,
    down: 5_000,
};

struct Options {
    hosts: Vec<String>,
    state: PathBuf,
    runtime: PathBuf,
    cgroups: PathBuf,
    /// Where processes are listed, and the accounts' runtime folders,
    /// where the harness says which pi sessions run a turn a person typed.
    proc: PathBuf,
    users: PathBuf,
    vpns: Vec<String>,
    /// Where the recorder writes what the controller sets the rates from
    /// (src/live.rs).
    record: PathBuf,
    /// Where a trial of how the upload finds its line may be written, by
    /// an account that may stop the shaper anyway (src/live.rs).
    trial: PathBuf,
    /// Where each network's declared upload rate is written, its anchor,
    /// which the one-way controller's guard holds the upload near.
    networks: Option<PathBuf>,
    /// Whether what each link receives is turned through its IFB even
    /// while nothing limits the download, so a test can count what each
    /// class received.
    turn_download: bool,
}

/// Whether `SHAPER_TURN_DOWNLOAD`'s value turns every download through its
/// IFB: only `1` does, so `0` or an empty value reads as off.
fn turns_download(value: Option<&str>) -> bool {
    value == Some("1")
}

/// Reads the flags `run`, `status` and `record` take, refusing any other
/// as `shaper {command}` asked wrongly.
fn options(command: &str, args: &[String]) -> Result<Options, Failure> {
    let wrongly =
        |what: String| Failure::new(Exit::Usage, what).try_this(format!("shaper {command} --help"));
    let mut o = Options {
        // Four operators' anycast resolvers, near anywhere, answering ping,
        // and outside the ranges WARP takes.
        hosts: ["1.1.1.1", "8.8.8.8", "9.9.9.9", "1.0.0.1"]
            .map(String::from)
            .to_vec(),
        state: "/var/lib/shaper".into(),
        runtime: "/run/shaper".into(),
        cgroups: "/sys/fs/cgroup".into(),
        proc: "/proc".into(),
        users: "/run/user".into(),
        vpns: Vec::new(),
        record: "/var/lib/shaper-record".into(),
        trial: "/run/shaper-trial/upload.json".into(),
        networks: None,
        turn_download: turns_download(std::env::var("SHAPER_TURN_DOWNLOAD").ok().as_deref()),
    };
    // A network of its own, a test's among them, names its own distant hosts.
    if let Ok(hosts) = std::env::var("SHAPER_HOSTS") {
        o.hosts = hosts.split(',').map(str::to_string).collect();
    }
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        let mut value = || {
            it.next()
                .cloned()
                .ok_or_else(|| wrongly(format!("{arg} needs a value")))
        };
        match arg.as_str() {
            "--hosts" => o.hosts = value()?.split(',').map(str::to_string).collect(),
            "--state" => o.state = value()?.into(),
            "--runtime" => o.runtime = value()?.into(),
            "--cgroups" => o.cgroups = value()?.into(),
            "--proc" => o.proc = value()?.into(),
            "--users" => o.users = value()?.into(),
            "--record" => o.record = value()?.into(),
            "--trial" => o.trial = value()?.into(),
            "--networks" => o.networks = Some(value()?.into()),
            "--vpns" => {
                o.vpns = value()?
                    .split(',')
                    .filter(|t| !t.is_empty())
                    .map(str::to_string)
                    .collect();
            }
            other => return Err(wrongly(format!("{other} isn't a flag it takes"))),
        }
    }
    Ok(o)
}

fn main() -> ExitCode {
    terminal_kit::main(&commands::help(), env!("CARGO_PKG_VERSION"), asked)
}

/// Runs the command its first word names; the kit has refused any other.
fn asked(context: &Context) -> Result<(), Failure> {
    let Some((command, rest)) = context.args.split_first() else {
        return Err(Failure::new(Exit::Usage, "shaper takes a command")
            .because("it does only what one asks")
            .try_this("shaper --help"));
    };
    match command.as_str() {
        "run" => run(&options("run", rest)?),
        "status" => status::status(&options("status", rest)?.runtime, context),
        "stop" => {
            // The kit refuses a stray word; a stray flag is refused here.
            let unit = match rest {
                [] => None,
                [flag, unit] if flag == "--unless-restarting" => Some(unit),
                [flag] if flag == "--unless-restarting" => {
                    return Err(wrongly("stop", format!("{flag} takes the unit's name")));
                }
                [flag, ..] => {
                    return Err(wrongly("stop", format!("{flag} isn't a flag it takes")));
                }
            };
            if let Some(unit) = unit.filter(|unit| restarting(unit)) {
                if restart::queues_stay(true, restart::held_off()) {
                    eprintln!("{unit} is restarting, so its queues stay for it to take back");
                    return Ok(());
                }
                eprintln!(
                    "{unit} is restarting, but {} keeps it off, so its queues go",
                    restart::HELD_OFF
                );
            }
            stop();
            Ok(())
        }
        "record" => {
            let o = options("record", rest)?;
            recording(&o.state, o.networks.as_deref())
        }
        "replay" => replay::command(rest, context.shared.format.is_json()),
        "day" => day::command(rest),
        "proof" => proof::command(rest),
        "proof-call" => call::command(rest),
        _ => Err(Failure::new(Exit::Usage, "shaper takes its command first")
            .because(format!("{command} came before it"))
            .try_this("shaper --help")),
    }
}

/// A command asked wrongly, pointing at its own help.
fn wrongly(command: &str, what: impl Into<String>) -> Failure {
    Failure::new(Exit::Usage, what).try_this(format!("shaper {command} --help"))
}

/// Runs a command, saying what it said when it fails, on one line: the
/// journal splits at each newline, and a line of the command's own apart
/// from what the shaper made of it reads as a failure of its own.
fn sh(words: &[String]) -> Result<String, String> {
    let out = Command::new(&words[0])
        .args(&words[1..])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("{}: {e}", words[0]))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(format!(
            "{}: {}",
            words.join(" "),
            String::from_utf8_lossy(&out.stderr)
                .trim()
                .replace('\n', " ")
        ))
    }
}

/// A device's queues, as `tc -j qdisc show` gives them, read from the
/// kernel (src/kernel/), or nothing when
/// the read says nothing of them, which is said, since a read failing
/// every time would otherwise leave a queue unrepaired without a word.
fn queues_of(device: &str) -> Option<String> {
    let read = kernel::qdiscs(device);
    let seen = seen_queues(read.clone());
    if let (None, Err(e)) = (&seen, &read) {
        eprintln!("{e}: {device}'s queues are left as they are");
    }
    seen
}

/// A device that isn't there has no queues, which reads as none. Any other
/// failure, a `tc` killed partway or one that couldn't start, says nothing
/// of them: taken for none, it put the VPN's turn on again over the one
/// there, and matchall refused it.
fn seen_queues(read: Result<String, String>) -> Option<String> {
    match read {
        Ok(json) => Some(json),
        Err(e) if e.contains("Cannot find device") => Some(String::new()),
        Err(_) => None,
    }
}

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

fn read_number(path: &Path) -> Option<u64> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

/// Whether a limit holds what a link receives, which with agents' cap
/// says how it comes in (`qdisc::Way`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Download {
    /// Turned through its IFB's CAKE, because a limit holds it.
    Turned,
    /// Past its IFB's CAKE, because nothing limits it: straight in, or
    /// through the IFB beside it while agents' cap holds.
    Straight,
    /// Turned through its IFB always, as `Options::turn_download` asks.
    Kept,
}

impl Download {
    fn straight(self) -> bool {
        self == Self::Straight
    }
}

/// One uplink being shaped.
struct Shaped {
    uplink: links::Uplink,
    ifb: String,
    network: String,
    /// What the link is held to each way.
    up: Direction,
    down: Direction,
    /// The pings to distant hosts, and each one's quiet round trip.
    probes: Probes,
    trips: trips::Trips,
    applied: (u64, u64),
    /// What Joel's CAKE was last told, a rate or none (`lanes::joel_cake`),
    /// which waits for the classes' and is told again until it takes, apart
    /// from them (`lanes::joel_rate`). It's untold after an install, which
    /// names no rate: one adopting another shaper's CAKE keeps the rate it
    /// had, with nothing else to change it.
    joel_told: Option<lanes::Cake>,
    state: State,
    /// The link whose rate this one takes, when both reach the same router.
    follows: Option<String>,
    /// Whether the journal has been told of a spell of limits now.
    told: bool,
    /// Whether the spell told is held by a ceiling alone, a trial's, the
    /// network's or its house's, with nothing the controller judged holding it.
    ceiling: bool,
    /// The steady ceiling the upload is held under this step, in kbit/s,
    /// where one holds it (`under`): what its queues hold is never left
    /// over it (`due`).
    under: Option<u64>,
    /// Whether a call's or a screen share's traffic crosses the link, and
    /// whether it did at the last look.
    real_time: realtime::RealTime,
    /// What the upload's CAKE held when last read, and when, and of the
    /// reads since the controller was last told, how many found a queue
    /// in it.
    holding: Option<(held::Holding, Instant)>,
    queued_reads: (u32, u32),
    /// How long what the upload's queues held before the VPN's packets
    /// takes to leave, in microseconds, over those reads together
    /// (`held::ahead_us`).
    ahead_us: u64,
    /// Of the reads of the VPNs riding the link since, how many found a
    /// queue in one: a VPN held under the link holds the queue in its own
    /// CAKE, and one the link's CAKE doesn't see is no router's.
    vpn_reads: (u32, u32),
    /// The share of its lane the VPN riding the link is held to, while it
    /// waits inside its tunnel (src/tunnel.rs).
    vpn_share: f64,
    /// The share at or under which the VPN's CAKE on this link stays at its
    /// floor for what goes ahead of bulk (src/lanes.rs's `vpn_least`), or
    /// none while no VPN rides it.
    vpn_least: f64,
    /// The share of their split agents straight on the link are held to,
    /// while the VPN's flow waits beside what they send.
    agents_share: f64,
    /// The share agents' class was split at when last changed, which the
    /// queues hold until the next split changes it, up to a second later
    /// or never, so a trace says the share the class holds.
    split_agents_share: f64,
    /// The packets the upload's CAKE had dropped when last read, and what
    /// it and the VPNs riding the link dropped since the controller was
    /// last told, and when that was.
    drops: Option<u64>,
    dropped: u64,
    told_at: Option<Instant>,
    /// Whether a limit holds what the link receives.
    download: Download,
    /// How what the link receives goes, as last moved, and when a move
    /// last failed, so the next waits its turn.
    way: qdisc::Way,
    retry: steer::Retry,
    /// Why agents' cap was last asked off, none while it was asked, so a
    /// reason that changes while the way stays, as the switch file coming
    /// outside a call, is still said (agents' cap round 2's F16).
    uncapped_for: Option<Uncapped>,
    /// Whether its download is held under the line for a call.
    room: room::Room,
    /// The line its download is held under for a call, its own or its
    /// network's, as the last step read it (src/networks.rs).
    line: Option<u64>,
    /// Whether the journal has been told the link's line, and the line it
    /// was told, kept through a step its network isn't known (`line_said`).
    line_told: (bool, Option<u64>),
    /// What the controller held its download to at the last step, apart
    /// from a call's hold, and whether it left the download unlimited:
    /// what a follower takes (`hold_followers`).
    asked_down: Asked,
    /// The bytes the upload's CAKE had sent at its last good read, and at
    /// the last good read before the controller was last told, each with
    /// when it was read: what crossed the line, apart from the home
    /// network's traffic, which the link sends as well.
    sent_read: Option<(u64, Instant)>,
    sent_told: Option<(u64, Instant)>,
    /// What the upload has sent by class at its last good read.
    sent: Option<classes::sent::Sent>,
    /// How the upload is split between its lanes, what was put on its
    /// classes, when it was last split, and what Joel's CAKE's tins sent.
    lanes: lanes::Lanes,
    split: lanes::Split,
    split_at: Option<f64>,
    straight_tins: qdisc::TinRates,
    /// What the model relay sent and was kept at the last split of the
    /// VPN riding the link, for its status; nothing while none rides it.
    relayed: lanes::Relayed,
    /// What the nodes' CAKE carried, for the floor their class is given.
    nodes: lanes::Nodes,
}

impl Shaped {
    /// Splits the upload between its lanes, at `t` seconds, from what
    /// Joel's and agents' straight on the link carried and hold, and what
    /// Joel sent inside the VPN riding it and its agents hold, `inside`,
    /// with the least lane the VPN needs for the model relay and what the
    /// relay sent direct, `relay`, in kbit/s (`lanes::relay_lane`); and
    /// puts the split on the link's classes when one moved. Answers the
    /// VPN's class's rate, in kbit/s.
    fn share_lanes(&mut self, inside: (f64, lanes::Agents), relay: (f64, f64), t: f64) -> f64 {
        let json = kernel::qdiscs(&self.uplink.name).unwrap_or_default();
        let tins = qdisc::tins(&json);
        self.straight_tins
            .take(tins.iter().map(|tin| tin.bytes).collect(), t);
        // The relay's calls sent direct leave by these tins, but they're
        // the VPN's to carry, not Joel's.
        let joel = self.straight_tins.kbit().map_or(0.0, |k| {
            lanes::joel_straight((float(k.best), float(k.video + k.voice)), relay.1)
        });
        let bulk = tins
            .first()
            .map_or_else(lanes::Agents::default, |tin| lanes::Agents {
                backlog: tin.backlog,
                flows: tin.flows,
                dropped: Some(tin.drops + tin.marks),
            });
        let rate = float(self.applied.0);
        let nodes = self
            .nodes
            .floor(qdisc::node_queue(&json), t, self.applied.0);
        let seen = lanes::Seen {
            rate,
            nodes,
            joel_straight: joel,
            joel_vpn: inside.0,
            agents_straight: bulk,
            agents_vpn: inside.1,
            agents_held: lanes::held_to(self.agents_share),
            relay_lane: relay.0,
        };
        let dt = self.split_at.replace(t).map_or(1.0, |at| t - at);
        let split = self.lanes.split(&seen, dt);
        if split.moved_from(&self.split, rate) {
            let took = run_all(lanes::change(&self.uplink.name, self.applied.0, &split));
            self.sent_split(split, took);
        }
        self.split.vpn
    }

    /// Takes `split` as sent to the classes, `took` saying whether every
    /// command did, and the share agents straight were held to in it as
    /// what their class holds: wherever a split is sent, a rate's move
    /// between seconds included, so a trace never names a share the
    /// classes weren't sent (follow-ups round 1's F1 and F24).
    fn sent_split(&mut self, split: lanes::Split, took: bool) {
        self.split = self.split.after(split, took);
        if took {
            self.split_agents_share = self.lanes.held_share();
        }
    }

    /// Lets agents straight borrow the whole rate again once the
    /// controller no longer holds them. Each link's lanes are split once a
    /// second, which reads the share again, but a rate moved in the steps
    /// between splits would put the cap back from the last one.
    fn let_agents_go(&mut self) {
        if self.split.agents_most.is_none() || self.applied.0 == 0 {
            return;
        }
        self.lanes.let_agents_go();
        let split = self.lanes.at(float(self.applied.0));
        let took = run_all(lanes::change(&self.uplink.name, self.applied.0, &split));
        self.sent_split(split, took);
    }

    /// The shares this link's queues are held to now, as a trace says them
    /// (`applied_held`).
    fn held(&self) -> trace::Held {
        applied_held((self.vpn_share, self.split_agents_share), &self.split)
    }

    /// Reads the upload's CAKE: what it has sent, as CAKE counts it, since
    /// the link's own counts take in copies to this network's machines,
    /// which never cross the connection, and the queue it holds and what it
    /// dropped. It is read five times a second, so a moment's burst through
    /// it isn't taken for a queue.
    fn read_upload(&mut self) {
        let Ok(up) = kernel::queues(&self.uplink.name) else {
            return;
        };
        if let Some((now, drops)) = held::counts(&up) {
            let read = (now, Instant::now());
            let (queued, reads) = &mut self.queued_reads;
            *queued += u32::from(held::queued(self.holding.map(|(was, _)| was), now));
            *reads += 1;
            let assured = lanes::agents_assured(&self.split);
            self.ahead_us += ahead_of(self.holding, read, self.applied.0, assured);
            self.holding = Some(read);
            self.dropped += since(self.drops.replace(drops), drops);
        }
        if let Some(sent) = classes::sent::in_queues(&up) {
            self.sent_read = Some((sent.all, Instant::now()));
            self.sent = Some(sent);
        }
    }

    /// Whose the upload's queue has been since last asked: whether CAKE
    /// held one in most reads, how long it kept what it held, whether data
    /// waits to go, and what TCP sent again and our queues dropped, in
    /// kbit/s.
    fn ours(&mut self, waiting: bool, resent: u64, now: Instant) -> Option<oneway::Ours> {
        let link = std::mem::take(&mut self.queued_reads);
        let wait = held::wait_ms(std::mem::take(&mut self.ahead_us), link.1);
        let vpn = std::mem::take(&mut self.vpn_reads);
        let dropped = std::mem::take(&mut self.dropped);
        let seconds = self.told_at.replace(now).map(|at| (now - at).as_secs_f64());
        let dropped = seconds.map_or(0, |s| segments_kbit(dropped, s));
        let then = std::mem::replace(&mut self.sent_told, self.sent_read);
        let sent = sent_kbit(then, self.sent_read);
        let agents_straight = self.lanes.agents_wait_straight();
        oneway::Ours::from_reads(link, vpn, wait, waiting, (resent, dropped)).map(|ours| {
            oneway::Ours {
                agents_straight,
                sent,
                ..ours
            }
        })
    }
}

/// What a read of the upload's queues, `read`, adds to the VPN's wait, in
/// microseconds (`held::ahead_us`), on a link applied at `link` kbit/s
/// whose agents are assured `agents_assured`: agents go at what their lane
/// sent since the read before, `was`, or not at all with none.
fn ahead_of(
    was: Option<(held::Holding, Instant)>,
    read: (held::Holding, Instant),
    link: u64,
    agents_assured: u64,
) -> u64 {
    let sent = |(h, at): (held::Holding, Instant)| (h.agents_sent, at);
    let agents_going = sent_kbit(was.map(sent), Some(sent(read))).unwrap_or(0);
    let rates = held::Rates {
        link,
        agents_assured,
        agents_going,
    };
    held::ahead_us(read.0, rates)
}

/// What the upload's CAKE sent between two good reads, in kbit/s, over
/// the time between them, so one failed read costs nothing while another
/// that second worked. None where it can't be told: no read before, none
/// new since, or counts that went back as CAKE was put in again. The
/// controller then judges by the rate, rather than take a CAKE that sent
/// nothing for one starved.
fn sent_kbit(then: Option<(u64, Instant)>, now: Option<(u64, Instant)>) -> Option<u64> {
    let ((before, read_before), (after, read_after)) = then.zip(now)?;
    (after >= before && read_after > read_before)
        .then(|| bytes_kbit(after - before, (read_after - read_before).as_secs_f64()))
}

/// Record the signal of the first uplink with an IPv4 gateway, and of the
/// next when it changes, until stopped.
fn recording(folder: &Path, file: Option<&Path>) -> Result<(), Failure> {
    let modems = file.map(networks::modems).unwrap_or_default();
    loop {
        let first = uplinks().unwrap_or_default().into_iter().find(|u| {
            u.gateway
                .as_ref()
                .is_some_and(|g| g.parse::<std::net::Ipv4Addr>().is_ok())
        });
        let Some(uplink) = first else {
            thread::sleep(Duration::from_secs(5));
            continue;
        };
        let network = asked_network_of(&uplink);
        let gateway = uplink.gateway.as_ref().and_then(|g| g.parse().ok());
        // The same uplink on the same network: a router that hadn't yet
        // answered names its network once it does, and the pool and the
        // record start over under that name. A router whose entry has gone
        // stale for a moment is still the same router.
        let still = || {
            uplinks().unwrap_or_default().iter().find(|u| {
                u.gateway
                    .as_ref()
                    .is_some_and(|g| g.parse::<std::net::Ipv4Addr>().is_ok())
            }) == Some(&uplink)
                && router_of(&uplink).is_none_or(|router| router == network)
        };
        // The other links to the same router send over the same
        // connection, so what they carry counts with this one's.
        let beside = || {
            uplinks()
                .unwrap_or_default()
                .iter()
                .filter(|u| u.name != uplink.name)
                .filter(|u| router_of(u).is_some_and(|router| router == network))
                .map(|u| u.name.clone())
                .collect()
        };
        // Only a modem written as `http://host` is read, and only on its
        // own network, since its address is anything's on another.
        let modem = modems
            .get(&network)
            .map(String::as_str)
            .and_then(record::modem::address);
        record::record(
            &uplink.name,
            &network,
            gateway,
            modem,
            folder,
            (&still, &beside),
        );
        thread::sleep(Duration::from_secs(2));
    }
}

/// Names the network an uplink is on: its router's hardware address, or
/// the link's own name until the router has answered.
fn network_of(uplink: &links::Uplink) -> String {
    router_of(uplink).unwrap_or_else(|| format!("link {}", uplink.name))
}

/// How many times, and how often, the recorder asks a router that hasn't
/// answered yet: a router answers ARP within a second of being asked.
const ASKS: u32 = 10;
const ASKING: Duration = Duration::from_millis(300);

/// Names the network as `network_of` does, first asking a router that
/// hasn't answered. A link that has just come up sends nothing to its
/// router until something needs it, so the recorder, which starts with
/// the link, named its network by the link and started over under the
/// router's name a moment later (19:18:42 on 9 November).
fn asked_network_of(uplink: &links::Uplink) -> String {
    let gateway = uplink
        .gateway
        .as_ref()
        .and_then(|g| g.parse::<std::net::Ipv4Addr>().ok());
    for _ in 0..ASKS {
        if let Some(router) = router_of(uplink) {
            return router;
        }
        // Any datagram to the router makes the kernel ask its address;
        // the discard port takes it, or the router drops it.
        if let Some(gateway) = gateway
            && let Ok(socket) = std::net::UdpSocket::bind((std::net::Ipv4Addr::UNSPECIFIED, 0))
        {
            let _ = socket.send_to(&[0], (gateway, 9));
        }
        thread::sleep(ASKING);
    }
    network_of(uplink)
}

/// The hardware address of an uplink's router, once it has answered.
fn router_of(uplink: &links::Uplink) -> Option<String> {
    uplink
        .gateway
        .as_ref()
        .and_then(|gw| {
            sh(&words(&format!(
                "ip -j neigh show dev {} {gw}",
                uplink.name
            )))
            .ok()
        })
        .and_then(|json| links::gateway_address(&json))
}

/// The most a link can carry each way, in kbit/s: Ethernet says, Wi-Fi
/// doesn't.
fn ceiling(link: &str) -> links::Ceiling {
    links::ceiling(read_number(
        &Path::new("/sys/class/net").join(link).join("speed"),
    ))
}

/// Starts shaping an uplink: at the upload's rate its network's declared
/// line holds it to, or else at `FIRST`, and at `FIRST`'s download, until
/// the controller says more.
fn start(
    uplink: links::Uplink,
    networks: Option<&Path>,
    hosts: &[String],
    echoes: &std::sync::mpsc::Sender<Echo>,
) -> Option<Shaped> {
    let index = u32::try_from(read_number(
        &Path::new("/sys/class/net")
            .join(&uplink.name)
            .join("ifindex"),
    )?)
    .ok()?;
    let ifb = qdisc::ifb(index);
    let network = network_of(&uplink);
    let mut held = FIRST;
    // A network whose line is declared starts at its hold, as its stay in
    // the one-way controller does (src/oneway.rs), under its ceiling.
    let declared = |path: &Path| {
        networks::hold(
            &networks::anchors(path),
            &networks::ceilings(path),
            &network,
        )
    };
    if let Some(up) = networks.and_then(declared) {
        held.up = up;
    }
    let max = ceiling(&uplink.name);
    let held_up = Direction::new(
        Bounds {
            min: FLOOR.up,
            max: max.up,
        },
        held.up,
    );
    let held_down = Direction::new(
        Bounds {
            min: FLOOR.down,
            max: max.down,
        },
        held.down,
    );
    let (up, down) = (held_up.rate, held_down.rate);
    let mut lanes = lanes::Lanes::default();
    let split = lanes.at(float(up));
    // A read that failed leaves the link as it is, to be taken up once one
    // answers.
    let off = cap_off();
    let (way, retry) = install(&uplink.name, &ifb, (up, &split), down, (false, off))?;
    eprintln!(
        "shaping {} on {network} at {up} kbit/s up, {down} down",
        uplink.name
    );
    let probes = Probes::start(&uplink.name, hosts, echoes);
    let mut shaped = Shaped {
        uplink,
        ifb,
        network,
        up: held_up,
        down: held_down,
        probes,
        trips: trips::Trips::default(),
        applied: (up, down),
        joel_told: None,
        state: State::Resting,
        follows: None,
        told: false,
        ceiling: false,
        under: None,
        real_time: realtime::RealTime::default(),
        holding: None,
        queued_reads: (0, 0),
        ahead_us: 0,
        vpn_reads: (0, 0),
        vpn_share: 1.0,
        vpn_least: 0.0,
        agents_share: 1.0,
        split_agents_share: 1.0,
        drops: None,
        dropped: 0,
        told_at: None,
        download: Download::Turned,
        way,
        retry,
        uncapped_for: off,
        room: room::Room::default(),
        line: None,
        line_told: (false, None),
        asked_down: Asked {
            down,
            unlimited: true,
        },
        sent_read: None,
        sent_told: None,
        sent: None,
        lanes,
        split,
        split_at: None,
        straight_tins: qdisc::TinRates::default(),
        relayed: lanes::Relayed::default(),
        nodes: lanes::Nodes::default(),
    };
    shaped.read_upload();
    Some(shaped)
}

/// Puts a link's queues on, its upload at `up` split as `split`, and what
/// it receives going `straight` or not, with agents' cap unless it's asked
/// off for the reason given. Lanes and an IFB already there, as a
/// restart leaves them, are taken back at these rates, so the link is
/// never unshaped and nothing queued is lost; a turn already there stays,
/// since matchall refuses to replace its one filter. Otherwise what was
/// there goes first, the IFB's root too, since HTB can't change where it
/// sends what nothing claims: a link's own queue from the kernel can't be
/// taken away, and says so, which is nothing to tell. Gives the way it
/// left the download, which is the one asked unless a move failed, with
/// when it failed, so the next try waits its turn and says nothing again,
/// or none where a read failed: that says nothing of what is there, so
/// nothing is changed.
fn install(
    link: &str,
    ifb: &str,
    (up, split): (u64, &lanes::Split),
    down: u64,
    (straight, off): (bool, Option<Uncapped>),
) -> Option<(qdisc::Way, steer::Retry)> {
    let way = qdisc::Way::of(straight, off.is_none());
    let seen = queues_of(link).zip(queues_of(ifb));
    let seen = seen
        .as_ref()
        .map(|(held, back)| (held.as_str(), back.as_str()));
    let (Some(adopt), Some((held, back))) = (adopts(seen), seen) else {
        return None;
    };
    let turned = if adopt {
        eprintln!("taking back the queues {link} kept through a restart");
        // tc complains of a queue with no filters to take off, which is
        // nothing to tell.
        for clear in lanes::unfiltered(link, held)
            .iter()
            .chain(&lanes::unfiltered(ifb, back))
        {
            let _ = sh(clear);
        }
        run_all(lanes::adopt(link, ifb, (up, split), down));
        qdisc::turned(held)
    } else {
        let _ = sh(&words(&format!("tc qdisc del dev {link} root")));
        let _ = sh(&qdisc::unturn(link));
        let _ = sh(&words(&format!("tc qdisc del dev {ifb} root")));
        run_all(qdisc::install(link, ifb, (up, split), down));
        false
    };
    // Taking the IFB back took its filters off with the rest.
    let installed = qdisc::Way::installed(turned);
    let mut retry = steer::Retry::default();
    let (reached, failed) = retry.steer(&mut sh, (link, ifb), (installed, way), Instant::now());
    say_the_cap(link, (installed, way, reached), failed, off);
    if let Some(why) = off {
        eprintln!("{link}: {}", said_of_the_cap(Some(why)));
    }
    Some((reached, retry))
}

/// Where agents' download cap is switched off until it's removed or the
/// machine boots, read each step, so it takes without a switch or a
/// restart: what arrives goes then as it did before the cap
/// (`qdisc::Way`). Agents in wheel can write it, as they can already
/// stop the shaper when a call's bar trips, so keeping it root's alone
/// would hold back no agent; status says when it's there. It stands
/// until someone takes it away rather than lapsing, since a cap put back
/// on its own would slow whatever it was switched off for, mid-download,
/// with nobody told.
const UNCAPPED: &str = "/run/shaper-held/agents-download-uncapped";

/// Why agents' download cap is asked for a call, as the step heard it
/// before its look (`Call::holds_for`): a `HeldFor` as its number, or
/// `NO_CALL`, for `cap_off` and status to read in the places a step's
/// call isn't handed. It starts as calls-heard not answered yet, so the
/// cap holds until the first step has heard; every step hears before it
/// looks, so a start shapes its links, and a look moves each VPN's way,
/// by what this step heard, and a change brings the look forward, so the
/// VPNs take the cap in the step the links do rather than up to a second
/// after, the while status said it had failed (agents' cap round 2's F4
/// and F20).
static CAP_HELD_FOR: AtomicU8 = AtomicU8::new(HeldFor::Unanswered as u8);

/// `CAP_HELD_FOR` while no call may be on.
const NO_CALL: u8 = 0;

/// Why agents' download cap is asked at `now`: as `call` asks it, or for
/// a call on at another machine of the house, `elsewhere`, which shares
/// the line agents' downloads here fill, so it reads as a call, which a
/// call here only maybe on (`HeldFor::Silent`, `HeldFor::Unanswered`)
/// never hides.
fn asked_for(call: &Call, elsewhere: bool, now: Instant) -> Option<HeldFor> {
    if elsewhere {
        Some(HeldFor::Call)
    } else {
        call.holds_for(now)
    }
}

/// Keeps why agents' download cap is asked at `now` (`asked_for`), saying
/// whether that changed since the last step, which brings the look
/// forward.
fn held_anew(call: &Call, elsewhere: bool, now: Instant) -> bool {
    let asked = asked_for(call, elsewhere, now).map_or(NO_CALL, |why| why as u8);
    CAP_HELD_FOR.swap(asked, Ordering::Relaxed) != asked
}

/// Why agents' download cap is asked for a call now, or none.
fn held_for() -> Option<HeldFor> {
    HeldFor::of(CAP_HELD_FOR.load(Ordering::Relaxed))
}

/// Why agents' download cap is asked off, or none while it's asked: off
/// while `UNCAPPED` is there (`switched_off`), and otherwise while no call
/// may be on. Outside a call agents' downloads go unpaced, as the steward
/// ruled on 15 December, when a 6.5 GB fetch an update waited on came
/// down at 0.9 MiB/s held and 15 to 19 MiB/s without. With nothing
/// limiting the download it then passes Joel's CAKE by, as it did before
/// the cap, and is shared flow by flow at the router beside his own
/// traffic, not behind it; only while a limit turns the download through
/// the IFB does its CAKE keep agents' bulk in its lowest tin (agents' cap
/// round 2's F5 and F26). In a call the cap keeps agents' downloads off
/// the line the call shares.
fn cap_off_for(call_may_be_on: bool, switched_off: bool) -> Option<Uncapped> {
    if switched_off {
        Some(Uncapped::SwitchedOff)
    } else if call_may_be_on {
        None
    } else {
        Some(Uncapped::NoCall)
    }
}

/// Why agents' download cap is asked off now (`cap_off_for`), from one
/// look at `UNCAPPED` and the call the last step heard, so the way a move
/// asks and what the journal says of it can't disagree (agents' cap
/// round 2's F13).
fn cap_off() -> Option<Uncapped> {
    cap_off_for(held_for().is_some(), Path::new(UNCAPPED).exists())
}

/// Gives each link the round trips its probes heard since the last step.
fn hear_echoes(echoes: &Receiver<Echo>, shaped: &mut BTreeMap<String, Shaped>) {
    while let Ok(echo) = echoes.try_recv() {
        if let Some(s) = shaped.get_mut(&echo.link) {
            s.trips.heard(&echo.host, echo.rtt_ms);
        }
    }
}

/// The VPN's source-port pin as the shaper keeps it (src/pin.rs): its
/// rounds run on a thread of their own, since one takes seconds, and what
/// each read comes back here, kept for the journal.
struct Pinner {
    pinning: pin::Pinning,
    send: std::sync::mpsc::Sender<(pin::End, BTreeMap<u16, f64>)>,
    read: Receiver<(pin::End, BTreeMap<u16, f64>)>,
    last: BTreeMap<u16, f64>,
    looked: Option<Instant>,
    /// Whether the journal said the count of flows back can't be read,
    /// so it says so once rather than every look.
    unread: bool,
    /// Where the pin is kept across a restart (`pin::Restart`), so a switch
    /// doesn't lose it and a round after leaves out every pair the VPN's
    /// live flows were given; what was last written there; this boot,
    /// which what's kept there has to be from; and when the last round
    /// was asked, as an instant and in seconds since the epoch.
    kept_at: PathBuf,
    written: Option<String>,
    boot: String,
    asked_at: Option<(Instant, u64)>,
    /// Since when the primary uplink's router has named no network, so a
    /// pin that has stood `pin::APART` in that time lets go
    /// (`Pinning::unheard`).
    unnamed_since: Option<Instant>,
}

impl Pinner {
    fn new(state: &Path) -> Pinner {
        let (send, read) = channel();
        let boot = fs::read_to_string("/proc/sys/kernel/random/boot_id").unwrap_or_default();
        let kept_at = state.join("pin");
        let written = fs::read_to_string(&kept_at).ok();
        let mut pinning = pin::Pinning::default();
        let mut asked_at = None;
        if let Some(kept) = written
            .as_deref()
            .and_then(|t| pin::restored(t, boot.trim()))
        {
            if let Some(pin) = kept.pin {
                eprintln!(
                    "the VPN's pin to ports {} and {} is kept through the restart",
                    pin.first,
                    pin.first + 1
                );
            }
            asked_at = kept.asked.and_then(|at| Some((instant_of(at)?, at)));
            pinning.resume(kept, asked_at.map(|(at, _)| at));
        }
        Pinner {
            pinning,
            send,
            read,
            last: BTreeMap::new(),
            looked: None,
            unread: false,
            kept_at,
            written,
            boot: boot.trim().to_owned(),
            asked_at,
            unnamed_since: None,
        }
    }

    /// Takes whether the pin's rule went in: one nftables refused lets go,
    /// so the journal never says the VPN leaves from a pair it doesn't.
    fn went(&mut self, applied: bool) {
        if !applied && let Some(first) = self.pinning.refused() {
            eprintln!("{}", pin::let_go(first, pin::REFUSED));
        }
    }

    /// Keeps what a restart needs of the pin, written whole or not at all,
    /// each time it changes. A write that fails is said once and tried
    /// again only at the next change, so it can't fill the journal.
    fn keep(&mut self) {
        let asked = self.pinning.asked();
        if self.asked_at.map(|(at, _)| at) != asked {
            self.asked_at = asked.and_then(|at| Some((at, epoch_of(at)?)));
        }
        let text = pin::saved(
            &self.pinning.kept(self.asked_at.map(|(_, at)| at)),
            &self.boot,
        );
        if self.written.as_ref() == Some(&text) {
            return;
        }
        let fresh = self.kept_at.with_extension("new");
        let wrote = fs::write(&fresh, &text).and_then(|()| fs::rename(&fresh, &self.kept_at));
        self.written = Some(text);
        // What was kept before is stale now, so it goes rather than come
        // back at a restart as a pin that may have let go.
        if let Err(e) = wrote {
            match fs::remove_file(&self.kept_at) {
                Err(stuck) if stuck.kind() != std::io::ErrorKind::NotFound => eprintln!(
                    "the VPN's pin can't be kept across a restart ({e}), nor what was kept \
                     before taken away ({stuck}), so a restart may take back a stale pin"
                ),
                _ => eprintln!(
                    "the VPN's pin can't be kept across a restart, so a restart forgets it: {e}"
                ),
            }
        }
    }

    /// Takes what a round read, puts its pin in force once the round's
    /// probes have let their ports go and says so when the pin moves, and
    /// every few seconds lets a pin go that the VPN's new flows can't get
    /// through, and looks for a new socket of the VPN's to probe for, out
    /// of the primary uplink, on its network. Gives the pin chain's
    /// transaction.
    fn step(&mut self, primary: Option<&Shaped>, calling: bool, now: Instant) -> String {
        let uplink = primary.map(|s| (s.uplink.name.as_str(), s.network.as_str()));
        if let Some((first, why)) = self.pinning.primary(uplink) {
            eprintln!("{}", pin::let_go(first, why));
        }
        if let Some(link) = self.pinning.voided() {
            eprintln!("{}", pin::voided_on(&link));
        }
        let unnamed = uplink.is_some_and(|(_, network)| pin::unnamed(network));
        self.unnamed_since = unnamed.then(|| self.unnamed_since.unwrap_or(now));
        if let Some(since) = self.unnamed_since
            && let Some(first) = self.pinning.unheard(since, now)
        {
            eprintln!("{}", pin::let_go(first, pin::UNNAMED));
        }
        while let Ok((end, read)) = self.read.try_recv() {
            let timeout = fs::read_to_string("/proc/sys/net/netfilter/nf_conntrack_udp_timeout");
            let from = now + pin::settle(&timeout.unwrap_or_default());
            let let_go = self.pinning.found(end, &read, from);
            let again = self.pinning.again_in(now);
            if read.len() < pin::HEARD {
                eprintln!("{}", pin::too_few(read.len(), again));
            }
            if let Some(first) = let_go {
                eprintln!("{}", pin::let_go(first, pin::UNJUDGED));
            }
            let unchosen = pin::unchosen(&read, again);
            if let Some(line) = unchosen.filter(|_| self.pinning.pinned.is_none()) {
                eprintln!("{line}");
            }
            self.last = read;
        }
        if let Some(moved) = self.pinning.take_hold(now) {
            let first = self.pinning.pinned.map(|p| p.first);
            eprintln!("{}", pin::said(moved.was, first, &self.last));
        }
        if let Some((link, _)) = uplink
            && self.looked.is_none_or(|at| now - at >= pin::LOOK)
        {
            self.looked = Some(now);
            let counted = kernel::counter(TABLE, "pinretried");
            match counted.ok().as_deref().and_then(pin::retried) {
                Some(retried) => {
                    self.unread = false;
                    if let Some((pin::Moved { was: Some(first) }, times)) =
                        self.pinning.heed(retried, now)
                    {
                        eprintln!("{}", pin::dropped(first, times));
                    }
                }
                None if self.pinning.pinned.is_some() && !self.unread => {
                    self.unread = true;
                    eprintln!(
                        "the count of the VPN's flows that came back to its pin can't be read, \
                         so a pin they can't get through isn't let go"
                    );
                }
                None => {}
            }
            // A listing that failed says nothing of the VPN's flows, so the
            // pairs they hold are kept and no round goes until one answers.
            let listed = kernel::flows(TABLE)
                .or_else(|| sh(&words(&format!("nft -j list set inet {TABLE} vpn_ends"))).ok());
            if let Some(ends) = listed.as_deref().and_then(pin::ends) {
                self.pinning.flows(&ends, now);
                if let Some(end) = self.pinning.ask(&ends, calling, now) {
                    eprintln!("{}", pin::asking(end));
                    let (link, held) = (link.to_string(), self.pinning.held());
                    let (send, to) = (self.send.clone(), SocketAddrV4::new(end.to, end.port));
                    thread::spawn(move || send.send((end, hops::round(&link, to, &held))));
                }
            }
        }
        self.keep();
        pin::chain(TABLE, self.pinning.pinned.as_ref())
    }
}

/// The seconds since the epoch at `at`, or nothing where the clock can't
/// say.
fn epoch_of(at: Instant) -> Option<u64> {
    let ago = Instant::now().checked_duration_since(at)?;
    let then = SystemTime::now().checked_sub(ago)?;
    Some(then.duration_since(SystemTime::UNIX_EPOCH).ok()?.as_secs())
}

/// The instant at `at` seconds since the epoch, or nothing where it's to
/// come or before this machine's clock began.
fn instant_of(at: u64) -> Option<Instant> {
    let then = SystemTime::UNIX_EPOCH.checked_add(Duration::from_secs(at))?;
    Instant::now().checked_sub(SystemTime::now().duration_since(then).ok()?)
}

/// Whether `install` takes back the queues it read on a link and its IFB,
/// `seen`: lanes and our IFB there, as a restart leaves them, are taken
/// back; anything else is replaced. A read that failed gives nothing, so
/// nothing is changed.
fn adopts(seen: Option<(&str, &str)>) -> Option<bool> {
    seen.map(|(held, back)| lanes::laned(held) && qdisc::ours(back))
}

/// Whether look puts back a link's queues it read, with its IFB's, as
/// `seen`: once the lanes, our IFB, or the turn a download that isn't
/// `straight` needs, are gone. A read that failed gives false, leaving the
/// queues as they are until one answers, rather than taking them down to
/// put them back.
fn queues_gone(seen: Option<(&str, &str)>, straight: bool) -> bool {
    seen.is_some_and(|(held, back)| {
        !lanes::laned(held) || !(straight || qdisc::turned(held)) || !qdisc::ours(back)
    })
}

/// Whether a VPN counts as taken up, so a restart's sweep may go: one with
/// no link to ride, or its index unread, only once it's gone, since it's
/// let go meanwhile; one that rides once its queues were read, since one
/// whose read failed is left as it was.
fn vpn_taken_up(rides: bool, there: bool, read: bool) -> bool {
    if rides { read } else { !there }
}

/// One rate move changes several classes together. Keep their order,
/// and use separate processes as before for anything tc's batch reader
/// could reinterpret, such as a device name containing a comment sign.
fn rate_batch(commands: &[Vec<String>]) -> Option<String> {
    if commands.len() < 2 {
        return None;
    }
    let mut batch = String::new();
    for command in commands {
        if !command.get(..3).is_some_and(|prefix| {
            prefix == ["tc", "class", "change"] || prefix == ["tc", "qdisc", "change"]
        }) || command.iter().any(|word| {
            word.is_empty()
                || !word
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "._:-".contains(c))
        }) {
            return None;
        }
        batch.push_str(&command[1..].join(" "));
        batch.push('\n');
    }
    Some(batch)
}

/// Runs each command, saying what failed, and gives whether all went.
fn run_all(commands: Vec<Vec<String>>) -> bool {
    if let Some(batch) = rate_batch(&commands) {
        // With -force, tc attempts later changes even after a refusal,
        // but still exits unsuccessfully so the next step retries.
        return script("tc", &["-force", "-batch", "-"], &batch);
    }
    let mut fine = true;
    for command in commands {
        match sh(&command) {
            // The IFB is left from before when the shaper restarts.
            Err(e) if command[..3] == ["ip", "link", "add"] && e.contains("exists") => {}
            Err(e) => {
                eprintln!("{e}");
                fine = false;
            }
            Ok(_) => {}
        }
    }
    fine
}

/// The uplinks the default routes name, or what failed when a read of
/// them did.
fn uplinks() -> Result<Vec<links::Uplink>, String> {
    routes_seen(kernel::defaults(kernel::V4), kernel::defaults(kernel::V6))
}

/// The uplinks two reads of the default routes name, IPv4's and IPv6's. A
/// read that failed says nothing of the links: taken for no routes, it let
/// every link go, and a restart's sweep took their queues.
fn routes_seen(
    v4: Result<String, String>,
    v6: Result<String, String>,
) -> Result<Vec<links::Uplink>, String> {
    Ok(links::uplinks(&v4?, &v6?))
}

/// Whether a restart's sweep of the old shaper's queues may run: once the
/// routes were read, `order`, every VPN there was taken up, `read`, and so
/// was every link the routes name. Anything not taken up yet would go with
/// the rest, as would every link while none is.
fn may_sweep<V>(read: bool, order: Option<&[String]>, shaped: &BTreeMap<String, V>) -> bool {
    read && !shaped.is_empty() && order.is_some_and(|o| o.iter().all(|n| shaped.contains_key(n)))
}

/// The link the VPNs ride after a look that read `order`, the routed links
/// best first, from the links taken up, `shaped`, and the one they rode,
/// `was`. The first routed link once it's taken up; while it isn't yet,
/// the one they rode if it still routes and is shaped, since moving them
/// tears their queues down, and if it doesn't, the first routed link that
/// is shaped, so they never ride a link that's gone while another serves.
/// With none of those, or no routes read, the one they rode.
fn primary_after<V>(
    order: Option<&[String]>,
    shaped: &BTreeMap<String, V>,
    was: Option<String>,
) -> Option<String> {
    let Some(order) = order else {
        return was;
    };
    let taken = |name: &&String| shaped.contains_key(*name);
    if let Some(first) = order.first().filter(taken) {
        return Some(first.clone());
    }
    if was
        .as_ref()
        .is_some_and(|w| order.contains(w) && shaped.contains_key(w))
    {
        return was;
    }
    order.iter().find(taken).cloned().or(was)
}

/// The links the shaper holds and what each reaches without the router.
fn local(shaped: &BTreeMap<String, Shaped>, vpns: &BTreeMap<String, Vpn>) -> classes::Local {
    let mut local = classes::Local::default();
    local.links.extend(vpns.keys().cloned());
    local.vpn_links.extend(vpns.keys().cloned());
    local
        .marks
        .extend(vpns.values().filter_map(|v| v.mark.clone()));
    local.marks.sort();
    local.marks.dedup();
    for name in shaped.keys() {
        local.links.push(name.clone());
        let json = kernel::addresses(name).unwrap_or_default();
        let (v4, v6) = links::local_networks(&json);
        local.v4.extend(v4);
        local.v6.extend(v6);
    }
    local.v4.sort();
    local.v4.dedup();
    local.v6.sort();
    local.v6.dedup();
    local
}

/// How often the shaper reads whether a call is on: each account's
/// calls-heard keeps its answer in a file (modules/calls/src/heard.rs), so
/// a read costs next to nothing, and a call goes as best effort for at
/// most this long after calls-heard writes that it started.
const CALL_EVERY: Duration = Duration::from_secs(2);

/// How old an account's calls-heard file may be and still say what it
/// says: calls-heard writes it every two seconds, so one older than five
/// of those has stopped, and the account can't tell.
const HEARD_STALE: Duration = Duration::from_secs(10);

/// The file calls-heard keeps in each account's runtime folder.
const HEARD: &str = "calls-heard";

/// The first uid NixOS gives a person rather than a service.
const FIRST_PERSON: u32 = 1000;

/// How long calls-heard may go unanswered before no call is taken to be
/// on: a call held through a few missed answers keeps its marks, while one
/// left on for good would put apps' UDP in the video tin and hold the
/// download for a call that ended (download hold round 1's F20). A call
/// so ended may still be on, so the VPN's pin starts no round of probes
/// until calls-heard answers again (download hold round 2's F2 and F20).
const CALL_UNSURE: Duration = Duration::from_secs(60);

/// How long agents' download cap is held past a call said to end: a
/// calls-heard started afresh mid-call, as it is whenever PipeWire goes,
/// says no call is on from its first write after PipeWire's first graph
/// until the call's app has brought its recording back to the new graph
/// and that recording has lasted `calls::STARTS_AFTER`, then one read
/// (`CALL_EVERY`), so a said end shorter than this may be that flap. Ten
/// seconds leave the app about six to come back, which nothing here has
/// measured. Only agents' cap waits, the share of the line a flap gave
/// away most: the call's download room, the pin's rounds, apps' UDP and
/// typed turns go as the answer says, so a flap still lets a download of
/// the person's own and a round of probes in for its seconds (agents'
/// cap round 1's F22 and F29, round 3's F13). The hold lives in this
/// process alone, so a shaper restarted inside a flap lets the cap go at
/// its first `off`.
const CALL_ENDING: Duration = Duration::from_secs(10);

/// Whether a call is on in any account, as calls-heard last said, since
/// when it hasn't answered, when it last said a call ended, whether a call
/// was taken to have ended for its silence, and the reading.
#[derive(Default)]
struct Call {
    on: bool,
    unsure: Option<Instant>,
    ended: Option<Instant>,
    unheard: bool,
    hearing: Hearing,
}

impl Call {
    /// Takes what asking whether a call is on gave this step, `heard`:
    /// none while no answer has come, and otherwise calls-heard's answer,
    /// none within it where it couldn't tell. It says so in the journal
    /// when the answer changes, and gives the `calling` set's members.
    /// When it can't tell, what was last known stands, for under
    /// `CALL_UNSURE`, after which a call is taken to have ended, though
    /// typed turns go as if one may be on until it answers
    /// (`may_be_on_for_typed`).
    fn heed(&mut self, now: Instant, heard: Answer) -> Vec<String> {
        if let Answer::Said(on) = heard
            && let Some(said) = self.answered(on, now)
        {
            eprintln!("{said}");
        }
        classes::calling(self.on)
    }

    /// Takes calls-heard's answer at `now`, none where it couldn't tell,
    /// and gives the journal's line when whether a call is on changes.
    /// What was last known stands through answers missed for under
    /// `CALL_UNSURE`, and a call is taken to have ended after that. The
    /// pin's rounds, held off meanwhile, are said to go again once it
    /// answers that no call is on (download hold round 3's F4). With no
    /// call known, the first answer missed is said, since typed turns then
    /// go as best effort, and so is the answer that ends it.
    fn answered(&mut self, on: Option<bool>, now: Instant) -> Option<&'static str> {
        let Some(on) = on else {
            let first = self.unsure.is_none();
            let since = *self.unsure.get_or_insert(now);
            if !self.on {
                return first.then_some(
                    "calls-heard can't answer, so a call may be on: typed turns go as best \
                     effort, and agents' downloads keep to their cap, until it answers",
                );
            }
            if now.saturating_duration_since(since) < CALL_UNSURE {
                return None;
            }
            self.on = false;
            self.unheard = true;
            return Some(
                "calls-heard hasn't answered for a minute, so no call is taken to be on, \
                 and the VPN's pin starts no round of probes until it answers",
            );
        };
        let was_unsure = self.unsure.take().is_some();
        let was_unheard = std::mem::take(&mut self.unheard);
        if on == self.on {
            // A call taken to have ended for its silence, then said off,
            // is said to end now: a calls-heard back after PipeWire was
            // away says off until it hears the call again.
            if was_unheard {
                self.ended = Some(now);
            }
            return if was_unheard {
                Some("calls-heard answers again with no call on, so the pin's rounds go again")
            } else if was_unsure && !on {
                Some(
                    "calls-heard answers again with no call on, so typed turns go as video \
                     again",
                )
            } else {
                None
            };
        }
        self.on = on;
        self.ended = (!on).then_some(now);
        Some(if on {
            "a call is on, so what apps send by UDP goes as video"
        } else {
            "no call is on, so apps' UDP to 443 goes as a page's again"
        })
    }

    /// Whether a call may be on: one calls-heard said is on, or one taken
    /// to have ended only because it stopped answering.
    fn may_be_on(&self) -> bool {
        self.on || self.unheard
    }

    /// Whether a call may be on, for where a typed turn goes: as
    /// `may_be_on`, and too from the first answer calls-heard misses with
    /// no call known until it answers again. Sent as video meanwhile, a
    /// typed turn would go beside a call nothing sees for as long as
    /// calls-heard stays broken, and as best effort it goes as it did
    /// before typed turns went as video. The VPN's pin keeps to
    /// `may_be_on`, unchanged, holding its rounds off only for a call it
    /// knew of that went silent.
    fn may_be_on_for_typed(&self) -> bool {
        self.may_be_on() || self.unsure.is_some()
    }

    /// Why agents' download cap is asked for the call, or none: a call
    /// heard, one gone silent and calls-heard not answering at all each
    /// hold agents' downloads as before calls were heard, as they hold a
    /// typed turn out of video, and a call said to end under
    /// `CALL_ENDING` before `now` holds them too, where a typed turn goes
    /// as the answer says; each told apart so status can say which
    /// (agents' cap round 2's F25, round 3's F5).
    fn holds_for(&self, now: Instant) -> Option<HeldFor> {
        let ending = self
            .ended
            .is_some_and(|at| now.saturating_duration_since(at) < CALL_ENDING);
        if self.on {
            Some(HeldFor::Call)
        } else if ending {
            Some(HeldFor::Ending)
        } else if self.unheard {
            Some(HeldFor::Silent)
        } else {
            self.unsure.map(|_| HeldFor::Unanswered)
        }
    }
}

/// When each account's calls-heard was last read, and why it last couldn't
/// tell. The shaper asked a-call-is-on as root, which became each account
/// to ask its PipeWire, so it held the capabilities to become anyone, and a
/// PipeWire that hung left a pw-dump it couldn't stop (shaper hears calls
/// async's F1 and F3). Now each account follows its own PipeWire and keeps
/// the answer in a file, and the shaper only reads it.
#[derive(Default)]
struct Hearing {
    read: Option<Instant>,
    why: Option<String>,
}

/// What reading whether a call is on gave at a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Answer {
    /// It isn't due to be read.
    Awaited,
    /// It was read: whether a call is on, or none where it couldn't tell.
    Said(Option<bool>),
}

impl Hearing {
    /// What reading gave at `now`: `read`'s answer once `CALL_EVERY` has
    /// passed since it last read, and otherwise nothing new.
    fn poll(&mut self, now: Instant, read: impl FnOnce() -> Result<bool, String>) -> Answer {
        if self
            .read
            .is_some_and(|at| now.saturating_duration_since(at) < CALL_EVERY)
        {
            return Answer::Awaited;
        }
        self.read = Some(now);
        let (on, why) = match read() {
            Ok(on) => (Some(on), None),
            Err(why) => (None, Some(why)),
        };
        self.say_why(why);
        Answer::Said(on)
    }

    /// Says in the journal why calls-heard couldn't tell, once for each
    /// reason, so the reason it never answered can't hide (shaper hears
    /// calls round 1's F18).
    fn say_why(&mut self, why: Option<String>) {
        if let Some(why) = &why
            && self.why.as_ref() != Some(why)
        {
            eprintln!("calls-heard can't tell: {why}");
        }
        self.why = why;
    }
}

/// What the calls-heard file in an account's runtime folder, `account`,
/// says at `now`: whether a call is on there, or why it can't tell, or
/// nothing where the account has no PipeWire to hear. A file older than
/// `HEARD_STALE`, or dated further ahead than that, or none beside a
/// PipeWire, can't tell.
///
/// The folder is the account's, so it could put a FIFO, a device or a link
/// where the file goes between a look and an open, and a root shaper that
/// opened it by path would block its only loop or read what the account
/// can't (calls heard by account round 1's F1). So the name is opened
/// first, never following a link nor waiting on a FIFO, and what was
/// opened is judged by its own metadata; only its first bytes are read.
fn heard_in(account: &Path, now: SystemTime) -> Option<Result<bool, String>> {
    use std::os::unix::fs::OpenOptionsExt;
    let file = account.join(HEARD);
    let opened = fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_NOCTTY)
        .open(&file);
    let opened = match opened {
        Ok(opened) => opened,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            // Looked at, not followed: the name is the account's too
            // (round 2's F48).
            return fs::symlink_metadata(account.join("pipewire-0"))
                .is_ok()
                .then(|| Err(format!("{} has PipeWire but no {HEARD}", account.display())));
        }
        Err(error) => return Some(Err(format!("{} can't be opened: {error}", file.display()))),
    };
    let Ok(meta) = opened.metadata() else {
        return Some(Err(format!("{} can't be read", file.display())));
    };
    if !meta.is_file() {
        return Some(Err(format!("{} isn't a plain file", file.display())));
    }
    let fresh = meta
        .modified()
        .is_ok_and(|at| match now.duration_since(at) {
            Ok(age) => age <= HEARD_STALE,
            Err(ahead) => ahead.duration() <= HEARD_STALE,
        });
    if !fresh {
        // The reason carries no age, so a file left stale is said once,
        // not again at every read (round 1's F2).
        return Some(Err(format!(
            "{} wasn't written in the last {}s",
            file.display(),
            HEARD_STALE.as_secs()
        )));
    }
    let mut said = String::new();
    if let Err(error) = opened.take(16).read_to_string(&mut said) {
        return Some(Err(format!("{} can't be read: {error}", file.display())));
    }
    Some(match said.trim() {
        "on" => Ok(true),
        "off" => Ok(false),
        _ => Err(format!("{} says neither on nor off", file.display())),
    })
}

/// Whether a call is on in any account whose runtime folder is under
/// `users`, at `now`: on where any says it is, whatever the others can't
/// tell; otherwise why one can't tell; otherwise no call. Only this
/// machine's accounts are read, since the `calling` set holds this
/// machine's own UDP: a call on a laptop beside it would only put this
/// machine's traffic ahead of the laptop's call on the same uplink.
fn hear(users: &Path, now: SystemTime) -> Result<bool, String> {
    let accounts = match fs::read_dir(users) {
        Ok(accounts) => accounts,
        // Nobody has logged in, so nobody is on a call (round 1's F8).
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(format!("{} can't be read: {error}", users.display())),
    };
    let heard: Vec<Result<bool, String>> = accounts
        .flatten()
        // A person's account, not a service's such as the greeter's, which
        // has a PipeWire but no calls-heard and would leave the shaper
        // unsure for good (round 1's F25).
        .filter(|a| {
            a.file_name()
                .to_str()
                .and_then(|n| n.parse::<u32>().ok())
                .is_some_and(|uid| uid >= FIRST_PERSON)
        })
        .filter_map(|a| heard_in(&a.path(), now))
        .collect();
    if heard.iter().any(|h| matches!(h, Ok(true))) {
        return Ok(true);
    }
    heard
        .into_iter()
        .find_map(Result::err)
        .map_or(Ok(false), Err)
}

/// Each set's members at this step: the slices as they stand, the sessions
/// running a turn, whether a call is on and the work put first.
fn sorted(
    options: &Options,
    sessions: &[classes::Session],
    call: &mut Call,
    first: &mut first::Heed,
    now: Instant,
) -> classes::Sets {
    let mut sets = classes::read(&options.cgroups);
    let typed;
    (sets.bulk5, typed) = classes::by_typing(&options.cgroups, sessions);
    let heard = call
        .hearing
        .poll(now, || hear(&options.users, SystemTime::now()));
    place_for_the_call(&mut sets, typed, call, now, heard);
    sets.first = first.heed(&options.cgroups, &options.users);
    sets
}

/// Hears whether a call is on, by what reading gave, `heard`, and puts the
/// units running a typed turn, `typed`, where that says. It hears first, so
/// a call that starts this step takes a typed turn out of the video tin
/// this step too, and it places them by whether a call may be on, so a call
/// calls-heard has gone silent on still keeps them out of it (model calls
/// ahead round 2's F25 and F29), as does calls-heard that can't tell at all.
fn place_for_the_call(
    sets: &mut classes::Sets,
    typed: Vec<String>,
    call: &mut Call,
    now: Instant,
    heard: Answer,
) {
    sets.calling = call.heed(now, heard);
    classes::place_typed(sets, typed, call.may_be_on_for_typed());
}

/// Loads one transaction, saying what nftables refused, and gives
/// whether it went.
fn transact(text: &str) -> bool {
    script("nft", &["-f", "-"], text)
}

fn script(program: &str, args: &[&str], text: &str) -> bool {
    let child = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let Ok(mut child) = child else {
        eprintln!("couldn't run {program}");
        return false;
    };
    let sent = child
        .stdin
        .take()
        .expect("piped")
        .write_all(text.as_bytes());
    if let Err(e) = &sent {
        eprintln!("writing to {program}: {e}");
    }
    match child.wait_with_output() {
        Ok(out) if out.status.success() => sent.is_ok(),
        Ok(out) => {
            eprintln!("{program}: {}", String::from_utf8_lossy(&out.stderr).trim());
            false
        }
        Err(e) => {
            eprintln!("{program}: {e}");
            false
        }
    }
}

/// The one-way controller, guarded by each network's anchor.
fn started_live(options: &Options) -> live::Live {
    let mut live = live::Live::new(&options.record, SystemTime::now());
    live.anchor(
        options
            .networks
            .as_deref()
            .map(networks::anchors)
            .unwrap_or_default(),
    );
    live.ceil(
        options
            .networks
            .as_deref()
            .map(networks::ceilings)
            .unwrap_or_default(),
    );
    live
}

/// The pi sessions as last found. Listing every process costs more than
/// a step can spend, so they are found every few seconds, and whether
/// each runs a typed turn is read at every step.
#[derive(Default)]
struct Found {
    at: Option<Instant>,
    sessions: Vec<classes::Session>,
}

impl Found {
    /// The sessions at `now`, found afresh once five seconds have gone.
    fn now(&mut self, options: &Options, now: Instant) -> &[classes::Session] {
        if self.at.is_none_or(|at| now - at >= Duration::from_secs(5)) {
            self.at = Some(now);
            self.sessions = classes::sessions(&options.cgroups, &options.proc, &options.users);
        }
        &self.sessions
    }
}

/// Makes the state and runtime folders, and takes away what earlier
/// shapers kept there that nothing reads now.
fn start_afresh(options: &Options) {
    let _ = fs::create_dir_all(&options.state);
    let _ = fs::create_dir_all(&options.runtime);
    // Where each network's rates were kept from one stay to the next, by
    // the round trip's controller and then the one-way one, which nothing
    // reads now, with the half-written copy its writer could leave.
    for kept in ["connections.json", "learned.json", "learned.json.new"] {
        let _ = fs::remove_file(options.state.join(kept));
    }
}

fn run(options: &Options) -> Result<(), Failure> {
    start_afresh(options);
    let (send, echoes): (_, Receiver<Echo>) = channel();
    let mut shaped: BTreeMap<String, Shaped> = BTreeMap::new();
    let began = Instant::now();
    let mut last_look: Option<Instant> = None;
    let mut filled = classes::refresh::Loaded::default();
    let mut first = first::Heed::default();
    let mut reach = classes::Local::default();
    let mut vpns = Vpns::default();
    let mut found = Found::default();
    let mut last_resent: Option<(u64, Instant)> = None;
    let mut heard: BTreeMap<String, Heard> = BTreeMap::new();
    let mut up_tins = qdisc::TinRates::default();
    let mut relay = rate::Counted::default();
    let mut direct = rate::Counted::default();
    let mut primary: Option<String> = None;
    let mut seen = classes::agents::Seen::default();
    let mut call = Call::default();
    // Whether the last sets let a typed turn go as video, which tells its
    // video from a call's (src/realtime.rs).
    let mut typed_lifted = false;
    let mut live = started_live(options);
    // Each network's ceiling holds its links whatever the controller asks,
    // or before it asks anything (`led`), and so does its house's.
    let mut most = NetworkCeilings::of(options);
    // What the controller heard and held each second, which the
    // recorder's lines can't say, kept for a replay (src/trace.rs).
    let mut traces = trace::Writer::new(&options.state.join("heard"));
    let mut swept = false;
    let mut pinner = Pinner::new(&options.state);
    heed_stopping();
    loop {
        if STOPPING.load(Ordering::Relaxed) {
            unshape_joel(&shaped);
            return Ok(());
        }
        let now = Instant::now();
        let t = (now - began).as_secs_f64();
        // A slice or unit made a moment ago reaches its set at the next
        // step. A switch can also empty the table without moving a unit,
        // so Loaded checks the kernel's generation even for the same sets.
        let sets = sorted(options, found.now(options, now), &mut call, &mut first, now);
        if held_anew(&call, most.call_elsewhere(now), now) {
            last_look = None;
        }
        if last_look.is_none_or(|at| now - at >= Duration::from_secs(1)) {
            last_look = Some(now);
            let order = look(&mut shaped, options, &send);
            // A read of the routes that failed leaves the links as they
            // are, and the VPNs on the link they rode, as does a first link
            // not taken up yet, since letting them go would tear them down.
            if let Some(order) = &order {
                follow_leaders(&mut shaped, order);
            }
            primary = primary_after(order.as_deref(), &shaped, primary);
            let rides = primary.as_ref().and_then(|p| shaped.get_mut(p));
            let inside = (up_tins.kbit(), (relay.kbit(), direct.kbit()), t);
            let read = follow_vpns(&mut vpns, &options.vpns, rides, inside);
            // A restart left the old shaper's queues; once this one has
            // taken up the links and VPNs it shapes, the rest go.
            if !swept && may_sweep(read, order.as_deref(), &shaped) {
                swept = true;
                sweep(&held(&shaped, &vpns.0));
            }
            unshare_all_but(&mut shaped, primary.as_ref(), t);
            reach = local(&shaped, &vpns.0);
            watch_real_time(&mut shaped, (now - began).as_secs_f64(), typed_lifted);
            live.tune(live::trial(&options.trial));
            tell_live(
                &mut live,
                options,
                &mut shaped,
                &vpns.0,
                (&mut last_resent, now),
            );
        }
        seen.heed(&sets, t, counters);
        typed_lifted = !sets.typed_video5.is_empty();
        let rides = primary.as_ref().and_then(|p| shaped.get_mut(p));
        let relayed = (&mut relay, &mut direct);
        read_vpns(&vpns.0, (&mut heard, &mut up_tins, relayed), rides, t);
        let on_a_call = call.may_be_on();
        let text = [
            classes::transaction(TABLE, &sets, &reach),
            pinner.step(primary.as_ref().and_then(|p| shaped.get(p)), on_a_call, now),
        ];
        let identity = || Some((kernel::generation()?, sets.ids(&options.cgroups)?));
        if let Some(applied) = filled.apply(now, text, identity, transact) {
            pinner.went(applied);
        }
        hear_echoes(&echoes, &mut shaped);
        let (house, steady) = most.house(Instant::now());
        let ceilings = (&most.written, &house, steady);
        step_links(&mut shaped, &mut live, ceilings, (call.on, &most.lines));
        // Until a start has read the recorder's backlog, a follower keeps
        // the hold `start` gave it too: its leader's asked rates are still
        // start's, which would send its download straight in (a start
        // hears its stop round 2's F15).
        if live.caught_up() {
            hold_followers(&mut shaped);
        }
        let heard = live.heard().map(|(link, mut h)| {
            h.up_tins_kbit = up_tins.kbit();
            (link, h)
        });
        let links = (&shaped, (primary.as_deref(), &vpns.0));
        write_status(&options.runtime, links, heard.as_ref(), seen.said());
        if let Some(second) = live.traced() {
            traces.write(&traced(second, &shaped, &house));
        }
        thread::sleep(STEP);
    }
}

/// Gives every link but the primary, which no VPN rides, no lanes to
/// split and no relay to make room for, at `t` seconds.
fn unshare_all_but(shaped: &mut BTreeMap<String, Shaped>, primary: Option<&String>, t: f64) {
    for (name, s) in shaped {
        if primary != Some(name) {
            s.share_lanes((0.0, lanes::Agents::default()), (0.0, 0.0), t);
            s.vpn_least = 0.0;
            s.relayed = lanes::Relayed::default();
        }
    }
}

/// Has each link that reaches the same router as one before it in `order`
/// follow that one's rates, saying so when a link starts or stops.
fn follow_leaders(shaped: &mut BTreeMap<String, Shaped>, order: &[String]) {
    let networks: Vec<(&str, &str)> = order
        .iter()
        .filter_map(|n| shaped.get(n).map(|s| (n.as_str(), s.network.as_str())))
        .collect();
    let follows = links::leaders(&networks);
    for (name, s) in shaped {
        let leader = follows.get(name).cloned();
        if leader != s.follows {
            match &leader {
                Some(l) => eprintln!("{name} reaches the same router as {l}; taking its rate"),
                None if s.follows.is_some() => eprintln!("{name} finds its own rate again"),
                None => {}
            }
            s.follows = leader;
        }
    }
}

/// Tells the one-way controller, each second, whose each upload's queue
/// is, and has it hear a call's round trip through the VPN riding the link:
/// behind a router that queues flow by flow, its probes see neither.
fn tell_live(
    l: &mut live::Live,
    options: &Options,
    shaped: &mut BTreeMap<String, Shaped>,
    vpns: &BTreeMap<String, Vpn>,
    (last_resent, now): (&mut Option<(u64, Instant)>, Instant),
) {
    let waiting = waiting::read(&options.proc);
    let resent = resent_kbit(last_resent, waiting::resent(&options.proc), now);
    let mut seen = BTreeMap::new();
    for (name, s) in shaped.iter_mut() {
        if let Some(ours) = s.ours(waiting, resent, now) {
            seen.insert(name.clone(), ours);
        }
    }
    let follows: BTreeMap<String, String> = shaped
        .iter()
        .filter_map(|(name, s)| s.follows.clone().map(|leader| (name.clone(), leader)))
        .collect();
    crossing(&mut seen, &follows);
    for (name, ours) in seen {
        l.see(&name, ours);
    }
    l.hear_vpn(vpns.keys().next().map(String::as_str));
}

/// Adds what each follower's CAKE sent, dropped and held to its leader's:
/// the two send over one connection, so what crossed it is what both sent,
/// and TCP's resends, the machine's, are of what both dropped. A leader
/// whose follower's count can't be told, or none of whose reads worked
/// that second, can't tell what crossed either, so is judged by its rate,
/// rather than by a sum leaving the follower out.
fn crossing(seen: &mut BTreeMap<String, oneway::Ours>, follows: &BTreeMap<String, String>) {
    for (follower, leader) in follows {
        let theirs = seen.get(follower).copied();
        let Some(ours) = seen.get_mut(leader) else {
            continue;
        };
        let Some(theirs) = theirs else {
            ours.sent = None;
            continue;
        };
        ours.sent = ours.sent.zip(theirs.sent).map(|(own, sent)| own + sent);
        ours.dropped += theirs.dropped;
        // Only a VPN's queue stood on the line while none stood of a link's
        // own, on either.
        if theirs.queued {
            ours.in_vpn = theirs.in_vpn && (ours.in_vpn || !ours.queued);
            ours.queued = true;
        }
        ours.vpn_queued |= theirs.vpn_queued;
        // Agents straight on a follower aren't the leader's to hold: the
        // hold lands on the leader's lanes alone, so only its own agents
        // yield.
    }
}

/// Takes a VPN's queues away, and its IFB, once it's gone or has no link
/// to ride; a device that's gone took its own queues with it.
fn let_vpn_go(applied: &mut BTreeMap<String, Vpn>, name: &str, dir: &Path) {
    if let Some(gone) = applied.remove(name) {
        if dir.exists() {
            let _ = sh(&words(&format!("tc qdisc del dev {name} root")));
            let _ = sh(&words(&format!("tc qdisc del dev {name} ingress")));
        }
        let _ = sh(&words(&format!("ip link del {}", gone.ifb)));
    }
}

/// What the shaper holds a VPN to each way, in kbit/s, the IFB its
/// downloads are turned round through and how they go, and the firewall
/// mark its own packets carry, when it routes by one.
struct Vpn {
    up: u64,
    down: u64,
    ifb: String,
    way: qdisc::Way,
    retry: steer::Retry,
    mark: Option<String>,
}

/// What the shaper has heard of a VPN's CAKE: what it held and dropped
/// when last read.
#[derive(Default)]
struct Heard {
    held: Option<held::Holding>,
    drops: Option<u64>,
}

/// What a count read `now` rose by since it read `before`: nothing at a
/// count's first read, or once it starts over, as a link's queues made
/// again do.
fn since(before: Option<u64>, now: u64) -> u64 {
    before.map_or(0, |b| now.saturating_sub(b))
}

/// Counts each VPN's CAKE at every step, at `t` seconds: whether any held
/// a queue, and what they dropped, are counted to the primary uplink they
/// ride, whose queue it is, and what each of their tins sent to `tins`,
/// with what the model relay sent inside them and outside them to
/// `relay`. The VPN's tins are read rather than the uplink's, where the
/// tunnel's packets all wait in best effort, whatever class they carry.
fn read_vpns(
    vpns: &BTreeMap<String, Vpn>,
    (heard, tins, (relay, direct)): (
        &mut BTreeMap<String, Heard>,
        &mut qdisc::TinRates,
        (&mut rate::Counted, &mut rate::Counted),
    ),
    primary: Option<&mut Shaped>,
    t: f64,
) {
    heard.retain(|name, _| vpns.contains_key(name));
    let mut read = (0, 0);
    let mut dropped = 0;
    let mut sent: Vec<u64> = Vec::new();
    for name in vpns.keys() {
        let queues = kernel::queues(name).unwrap_or_default();
        let these: Vec<u64> = qdisc::tins_in(&queues)
            .iter()
            .map(|tin| tin.bytes)
            .collect();
        if sent.is_empty() {
            sent = these;
        } else if these.len() == sent.len() {
            sent.iter_mut()
                .zip(these)
                .for_each(|(all, one)| *all += one);
        }
        let h = heard.entry(name.clone()).or_default();
        if let Some((now, drops)) = held::counts(&queues) {
            let busy = held::queued(h.held.replace(now), now);
            read = (read.0.max(u32::from(busy)), 1);
            dropped += since(h.drops.replace(drops), drops);
        }
    }
    tins.take(sent, t);
    // Read beside the tins, so the relay's rates span the same seconds.
    // With no VPN all it sends is direct, and none of it is the VPN's to
    // carry, so neither is read.
    let counted = |name: &str| {
        (!vpns.is_empty())
            .then(|| kernel::counter(TABLE, name).ok())
            .flatten()
            .as_deref()
            .and_then(cost::counter_bytes)
    };
    relay.take(counted(lanes::RELAY_COUNTER), t);
    direct.take(counted(lanes::RELAY_DIRECT_COUNTER), t);
    if let Some(s) = primary {
        s.vpn_reads.0 += read.0;
        s.vpn_reads.1 += read.1;
        s.dropped += dropped;
    }
}

/// What every counter in the shaper's table has counted, as nft prints
/// it, read in one call, or none where nft couldn't say.
fn counters() -> Option<String> {
    kernel::counters(TABLE).ok()
}

/// The mark a VPN's own packets carry, read from the routing rules.
fn vpn_mark(name: &str) -> Option<String> {
    let rules = kernel::rules().unwrap_or_default();
    cost::mark_of(&rules, name, |table| {
        kernel::in_table(table).unwrap_or_default()
    })
}

/// Whether a rate moved by more than a hundredth from what was applied.
fn moved(applied: Option<u64>, kbit: u64) -> bool {
    applied.is_none_or(|a| a.abs_diff(kbit) * 100 > a)
}

/// The VPNs the shaper holds, with what their packets cost the uplink past
/// their count.
type Vpns = (BTreeMap<String, Vpn>, cost::Cost, lanes::Relay);

/// What the VPNs' bulk tins hold, summed from each CAKE's `read` JSON. The
/// drops are counted only while every VPN's CAKE was read, so one missed
/// reads as a fresh count rather than a press.
fn bulk_of(read: &[String]) -> lanes::Agents {
    read.iter().map(|json| qdisc::bulk(json)).fold(
        lanes::Agents {
            dropped: Some(0),
            ..lanes::Agents::default()
        },
        |all, tin| match tin {
            Some(tin) => lanes::Agents {
                backlog: all.backlog + tin.backlog,
                flows: all.flows + tin.flows,
                dropped: all.dropped.map(|d| d + tin.drops + tin.marks),
            },
            None => lanes::Agents {
                dropped: None,
                ..all
            },
        },
    )
}

/// Keeps a CAKE on each VPN that's there, each way: up, under the class
/// the primary uplink's lanes give the VPNs riding it, less what their own
/// packets cost the uplink past what their CAKE counts; down, at a share
/// of the uplink's rate. Splits the primary uplink's lanes on the way,
/// from what was sent inside the VPNs ahead of bulk, `inside`, the model
/// relay's part of it and what it sent outside them, `relay`, and what
/// their bulk holds. Lets go of one that's gone or has no uplink to ride.
/// What a VPN receives passes its IFB's CAKE by while the uplink's does,
/// and its agents are held to their cap with the uplink's, through the
/// one policer (`qdisc::AGENTS_DOWN`). Read at `t` seconds. Gives whether
/// every VPN there was taken up: one whose read failed is left as it was,
/// and one with no link to ride is let go.
fn follow_vpns(
    (applied, spent, pressing): &mut Vpns,
    names: &[String],
    primary: Option<&mut Shaped>,
    (inside, (relay, direct), t): (Option<qdisc::Tins>, (Option<u64>, Option<u64>), f64),
) -> bool {
    let mut every_read = true;
    let read: Vec<String> = applied
        .keys()
        .map(|name| kernel::qdiscs(name).unwrap_or_default())
        .collect();
    let counted: Option<u64> = read.iter().map(|json| qdisc::counted_bytes(json)).sum();
    let agents = bulk_of(&read);
    let carried = kernel::counter(TABLE, cost::COUNTER);
    let extra = match (
        carried.ok().as_deref().and_then(cost::counter_bytes),
        counted,
    ) {
        (Some(carried), Some(counted)) => spent.sample(carried, counted, t),
        _ => 0,
    };
    // Joel's and agents' model calls, counted up to the floor's most (F46).
    let ahead = inside.map_or(0.0, |k| float(k.best + k.video + k.voice));
    let relay = relay.map_or(0.0, float);
    let direct = direct.map_or(0.0, float);
    let best = inside.map_or(0.0, |k| float(k.best));
    let relayed = pressing.read(qdisc::best_dropped(&read), relay, best);
    let given = applied.values().map(|v| float(v.up)).reduce(f64::max);
    // The relay's part of the floor this second, as `vpn_given` keeps it
    // below, so the split gives the lane it needs: split without it, a
    // pressed tin raised a floor the lane had already capped.
    let kept = lanes::relay_kept(relayed.0, given, relayed.1);
    let needs = (lanes::relay_lane(kept, float(extra), direct), direct);
    let base = primary.map(|s| {
        let vpn = s.share_lanes((lanes::joel_inside(ahead, relay), agents), needs, t);
        s.relayed = lanes::Relayed {
            kept,
            direct,
            pressed: relayed.1,
        };
        // Held under its tunnel's pace while it waits inside it, so the
        // queue stands in this CAKE; agents' direct lane borrows the rest.
        let (held, least) = lanes::vpn_given(vpn, s.vpn_share, ahead, relayed, given, float(extra));
        s.vpn_least = least;
        (rate::whole(held), s.applied.1, s.download.straight())
    });
    for name in names {
        let dir = Path::new("/sys/class/net").join(name);
        let index = read_number(&dir.join("ifindex")).and_then(|i| u32::try_from(i).ok());
        let (Some((up, down, straight)), Some(index)) = (base, index) else {
            every_read &= vpn_taken_up(false, dir.exists(), false);
            let_vpn_go(applied, name, &dir);
            continue;
        };
        let ifb = qdisc::ifb(index);
        let up = up.max(FLOOR.up);
        let down = qdisc::vpn_rate(down).max(FLOOR.down);
        let was = applied.get(name);
        // A VPN brought back up is a new device, with a new index.
        if let Some(old) = was.filter(|v| v.ifb != ifb) {
            let _ = sh(&words(&format!("ip link del {}", old.ifb)));
        }
        let same_ifb = was.is_some_and(|v| v.ifb == ifb);
        let (was_up, was_down) = (was.map(|v| v.up), was.map(|v| v.down).filter(|_| same_ifb));
        let (Some(json), Some(back)) = (queues_of(name), queues_of(&ifb)) else {
            every_read &= vpn_taken_up(true, true, false);
            continue;
        };
        let kept_way = was.filter(|_| same_ifb).map(|v| v.way);
        let turned = steer::turned_now(qdisc::turned(&json), kept_way);
        let mut kept = Vpn {
            up: was_up.unwrap_or(0),
            down: was_down.unwrap_or(0),
            ifb: ifb.clone(),
            way: was
                .filter(|_| same_ifb)
                .map_or(qdisc::Way::installed(turned), |v| qdisc::Way {
                    turned,
                    ..v.way
                }),
            retry: was
                .filter(|_| same_ifb)
                .map_or_else(steer::Retry::default, |v| v.retry),
            mark: vpn_mark(name),
        };
        if !qdisc::vpn_ours(&json) || moved(was_up, up) {
            match sh(&qdisc::vpn(name, up)) {
                Ok(_) => kept.up = up,
                Err(e) => eprintln!("{e}"),
            }
        }
        let fresh = was.is_none_or(|_| !same_ifb);
        follow_vpn_back(name, (&back, turned, fresh), straight, down, &mut kept);
        if was.is_none() {
            eprintln!("shaping VPN {name} at {up} kbit/s up and {down} down");
        }
        applied.insert(name.clone(), kept);
    }
    every_read
}

/// Keeps what VPN `name` receives on its way, `kept`: its IFB, read as
/// `back` and made again when it's from before agents' class, held at
/// `down` kbit/s, and the link turned to it or let straight in. `turned`
/// is whether the link is turned now, and `fresh` whether this shaper
/// hasn't kept this IFB before, so the filters it holds say nothing.
fn follow_vpn_back(
    name: &str,
    (back, turned, fresh): (&str, bool, bool),
    straight: bool,
    down: u64,
    kept: &mut Vpn,
) {
    let ifb = kept.ifb.clone();
    let off = cap_off();
    let way = qdisc::Way::of(straight, off.is_none());
    let mut built = qdisc::vpn_back_ours(back);
    if !built && way.turned {
        // HTB can't take the place of a root from before agents' class,
        // whose filters go with it.
        let _ = sh(&words(&format!("tc qdisc del dev {ifb} root")));
        kept.way = qdisc::Way::installed(turned);
        built = run_all(qdisc::vpn_ingress(&ifb, down));
        if built {
            kept.down = down;
        }
    } else if built && fresh {
        // A restart says nothing of the filters it left.
        for clear in qdisc::unfiltered(&ifb) {
            let _ = sh(&clear);
        }
        kept.way = qdisc::Way::installed(turned);
    }
    if built
        && moved(Some(kept.down).filter(|k| *k != 0), down)
        && run_all(qdisc::vpn_ingress_change(&ifb, down))
    {
        kept.down = down;
    }
    // An IFB that couldn't be made is no place to turn to.
    if built || !way.turned {
        let (reached, failed) =
            kept.retry
                .steer(&mut sh, (name, &ifb), (kept.way, way), Instant::now());
        say_the_cap(
            &format!("VPN {name}"),
            (kept.way, way, reached),
            failed,
            off,
        );
        kept.way = reached;
    }
}

/// Follows the uplinks: shapes a new one, lets a gone one go, and puts back
/// queues somebody took away or a link that came back without. Returns the
/// uplinks in the routes' order, the first being the one VPNs ride, or
/// nothing when the routes couldn't be read, which leaves every link as it
/// is rather than taking each for gone.
fn look(
    shaped: &mut BTreeMap<String, Shaped>,
    options: &Options,
    send: &std::sync::mpsc::Sender<Echo>,
) -> Option<Vec<String>> {
    let now = match uplinks() {
        Ok(now) => now,
        Err(e) => {
            eprintln!("{e}: the links are left as they are until a read answers");
            return None;
        }
    };
    let order: Vec<String> = now.iter().map(|u| u.name.clone()).collect();
    let gone: Vec<String> = shaped
        .keys()
        .filter(|k| !now.iter().any(|u| &u.name == *k))
        .cloned()
        .collect();
    for name in gone {
        if let Some(s) = shaped.remove(&name) {
            for command in qdisc::remove(&name, &s.ifb) {
                let _ = sh(&command);
            }
            eprintln!("{name} no longer routes; left unshaped");
        }
    }
    for uplink in now {
        match shaped.get_mut(&uplink.name) {
            None => {
                let name = uplink.name.clone();
                if let Some(mut s) =
                    start(uplink, options.networks.as_deref(), &options.hosts, send)
                {
                    if options.turn_download {
                        s.download = Download::Kept;
                    }
                    shaped.insert(name, s);
                }
            }
            Some(s) => {
                let seen = queues_of(&s.uplink.name).zip(queues_of(&s.ifb));
                let seen = seen
                    .as_ref()
                    .map(|(held, back)| (held.as_str(), back.as_str()));
                if queues_gone(seen, !s.way.turned) {
                    eprintln!("{}'s queues were gone; putting them back", s.uplink.name);
                    s.holding = None;
                    s.split = s.lanes.at(float(s.up.rate));
                    let off = cap_off();
                    if let Some((way, retry)) = install(
                        &s.uplink.name,
                        &s.ifb,
                        (s.up.rate, &s.split),
                        s.down.rate,
                        (s.download.straight(), off),
                    ) {
                        s.way = way;
                        s.retry = retry;
                        s.uncapped_for = off;
                        s.applied = (s.up.rate, s.down.rate);
                        s.joel_told = None;
                        s.split_agents_share = s.lanes.held_share();
                    }
                }
                if !s.probes.running() {
                    s.probes = Probes::start(&s.uplink.name, &options.hosts, send);
                }
                // A cable moved to another port can link at another speed
                // without the link going away: a desk's went from 100 Mbit/s
                // to gigabit, and its rates stayed held under the old wire.
                let max = ceiling(&s.uplink.name);
                let up = s.up.bound(max.up);
                if s.down.bound(max.down) || up {
                    eprintln!(
                        "{}: the link's speed changed, so its rates are held under {} up and {} \
                         down",
                        s.uplink.name,
                        mbit(max.up),
                        mbit(max.down)
                    );
                }
                // The router answers ARP a moment after the link comes up,
                // so a link first named by itself learns its network later.
                if s.network.starts_with("link ") || s.uplink.gateway != uplink.gateway {
                    s.uplink.gateway = uplink.gateway;
                    s.network = network_of(&s.uplink);
                }
            }
        }
    }
    Some(order)
}

/// Follows whether real-time traffic crosses each link, from the packets
/// its video tins sent each way, and whether a typed turn's may be all of
/// it, from whether the sets let one go as video, `typed_lifted`, for its
/// status, and tells the journal when that changes.
fn watch_real_time(shaped: &mut BTreeMap<String, Shaped>, t: f64, typed_lifted: bool) {
    for (name, s) in shaped {
        let packets = [&s.uplink.name, &s.ifb]
            .iter()
            .map(|dev| kernel::qdiscs(dev).map_or(0, |json| qdisc::video_packets(&json)))
            .sum();
        let was = s.real_time.flowing();
        let flowing = s.real_time.count(packets, t, typed_lifted);
        if flowing != was {
            if let Some(said) = flowing.said() {
                eprintln!("{name}: {said}");
            } else {
                // Worded apart from the lines it ends, which the VM tests
                // look for.
                eprintln!("{name}: the real-time traffic stopped");
            }
        }
    }
}

/// What a link gives the links following it (`hold_followers`): its
/// upload's rate and the most its CAKE is told, what the controller asked
/// of its download and whether it left it unlimited (`Shaped::asked_down`),
/// and its steady ceiling (a link's own line round 8's F2 and F6).
struct Followed {
    up: u64,
    up_most: u64,
    asked_down: Asked,
    under: Option<u64>,
}

/// What a follower is held to (`taken`): its upload's rate and the most
/// its CAKE is told, its download's rate and whether it goes straight in,
/// and its steady ceiling.
#[derive(Debug, PartialEq, Eq)]
struct Taken {
    up: u64,
    up_most: u64,
    down: (u64, bool),
    under: Option<u64>,
}

/// What a follower takes from the link it `follows`, under its own call's
/// `room` and its own link's `most` each way: the leader's upload rate and
/// steady ceiling, so the two together are held under it exactly, and
/// what the controller asked of the leader's download, held under the
/// follower's room, never the leader's. Its download and the most its
/// upload's CAKE is told are no more than the follower's own link carries
/// (a link's own line round 7's F5 and F12); its upload rate and steady
/// ceiling are the leader's as they stand, which may pass it (ceilings
/// named apart round 2's F12). A leader the controller
/// leaves unlimited is told its own link's most,
/// which says nothing of the follower's, so the follower takes its own
/// most then, under its room: a cable's wire never holds the Wi-Fi
/// following it (a link's own line round 9's F2).
fn taken(follows: &Followed, room: Option<u64>, most: Held) -> Taken {
    let asked = if follows.asked_down.unlimited {
        Asked {
            down: most.down,
            unlimited: true,
        }
    } else {
        follows.asked_down
    };
    let (down, straight) = held_down(asked, room);
    Taken {
        up: follows.up,
        up_most: follows.up_most.min(most.up),
        down: (down.min(most.down), straight),
        under: follows.under,
    }
}

/// Holds each follower to its leader's rates; its own pings still say its
/// round trips. Its download is held as the controller holds its
/// leader's, and under its own call's room, which `step_links` gave it
/// (`room::Room::follow`), never its leader's: a cable following Wi-Fi
/// isn't held at Wi-Fi's line (a link's own line round 1's F1, F6 and
/// F13). Each link's hold is its own, so two downloading at once may
/// together pass the one connection. Whether a limit holds its upload is
/// judged against the lower of its leader's ceiling and its own, so its
/// CAKE is never told a rate its own link can't carry.
fn hold_followers(shaped: &mut BTreeMap<String, Shaped>) {
    let followed: BTreeMap<String, Followed> = shaped
        .iter()
        .map(|(n, s)| {
            let gives = Followed {
                up: s.up.rate,
                up_most: s.up.bounds.max,
                asked_down: s.asked_down,
                under: s.under,
            };
            (n.clone(), gives)
        })
        .collect();
    for s in shaped.values_mut() {
        let Some(follows) = s.follows.as_ref().and_then(|l| followed.get(l)) else {
            continue;
        };
        let most = Held {
            up: s.up.bounds.max,
            down: s.down.bounds.max,
        };
        let held = taken(follows, s.room.held(), most);
        s.up.rate = held.up;
        s.down.rate = held.down.0;
        s.under = held.under;
        apply(s, held.up_most);
        go_straight(s, held.down.1);
    }
}

/// Whether the journal has told the line a link's download is held under
/// for a call, and what it says of it, `now`: at the first step its
/// network is known, when nothing was `told`, and as it changes from what
/// `was`, so a link whose name its network's line doesn't match is seen
/// to take none (a link's own line round 1's F14). A link named by itself
/// waits for its router to answer, so its line isn't said to be none
/// before its network is known (round 3's F2, F12 and F17), and what was
/// told before it lost its router's name is kept, so a move through an
/// unnamed step to a network declaring none is said (round 4's F1, F4,
/// F5, F8 and F10). A link no router ever names says nothing of its line.
fn line_said(
    (name, network): (&str, &str),
    (told, was): (bool, Option<u64>),
    now: Option<u64>,
) -> ((bool, Option<u64>), Option<String>) {
    if pin::unnamed(network) {
        return ((told, was), None);
    }
    let said = (!told || was != now).then(|| match now {
        Some(line) => {
            format!("{name}: the download's line is {line} kbit/s, for a call to hold it under")
        }
        None => format!("{name}: no line is declared for the download, so a call holds none"),
    });
    ((true, now), said)
}

/// What the controller asked of a link's download at a step, apart from
/// a call's hold: the rate it held it to, and whether it left it unlimited
/// (a link's own line round 8's F6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Asked {
    down: u64,
    unlimited: bool,
}

impl Asked {
    /// What the controller's `rates` ask of a download held to `down`: one
    /// it gives no rate goes unlimited.
    fn of(down: u64, rates: replay::Rates) -> Self {
        Self {
            down,
            unlimited: rates.down.is_none(),
        }
    }
}

/// What a link's download is held to, and whether it goes straight in,
/// given what the controller `asked` of it and a call's `room`: under
/// both, never over what the controller asks, and straight in only where
/// neither holds it.
fn held_down(asked: Asked, room: Option<u64>) -> (u64, bool) {
    (
        lower(Some(asked.down), room).unwrap_or(asked.down),
        asked.unlimited && room.is_none(),
    )
}

/// One step of the controller, `live`, over every uplink that leads its
/// router: a follower takes its leader's rates after. Each link takes its
/// own download line from `lines`, or its network's where it has none
/// (`networks::line_of`), and the journal says it as it changes
/// (`line_said`). While a call is on, `calling`, a leader under a line is
/// given the call's room as its download fills it (`room::Room::step`),
/// under whatever the controller asks, and a follower under one is held
/// at its room for the whole call (`room::Room::follow`; a link's own
/// line round 9's F4).
fn step_links(
    shaped: &mut BTreeMap<String, Shaped>,
    live: &mut live::Live,
    (ceilings, house, steady): (&networks::Ceilings, &HouseHolds, networks::Ceilings),
    (calling, lines): (bool, &networks::Lines),
) {
    // Every link's upload CAKE is read, followers' too, for whose queue
    // each is when the controller is next told (`Shaped::ours`).
    for s in shaped.values_mut() {
        s.read_upload();
    }
    // The controller holds its own rate under what the house leaves, as
    // under a trial's ceiling, the highest of the last few seconds' so it
    // holds still; the link is held to each second's below.
    live.house(steady);
    // The one-way controller holds the link the recorder follows; any
    // other goes at its whole rate, its traffic still sorted by CAKE.
    // One moment for all three, after the poll reads what's new, so the
    // rates, the reason and the VPN's share judge the recorder's silence
    // alike.
    let now = SystemTime::now();
    // The VPN's hold judges its wait knowing where its cuts stop lowering
    // the CAKE (src/tunnel.rs).
    live.vpn_floor(shaped.values().map(|s| s.vpn_least).fold(0.0, f64::max));
    let polled = live
        .poll(now)
        .map(|(link, rates)| (Some(link.to_string()), rates));
    // Until a start has read the recorder's backlog, each link keeps the
    // hold `start` gave it, rather than going at its whole rate while no
    // link is named (a start hears its stop round 1's F7). Agents' cap
    // follows the call from the first step all the same, on the links as
    // `held_anew` moves it on the VPNs, so a call begun while a start
    // reads that backlog, about 13 s on a machine kept a while, isn't
    // left uncapped here, status saying the cap failed (the cap's reason
    // round 1's A).
    if !live.caught_up() {
        for s in shaped.values_mut() {
            go_straight(s, s.download.straight());
        }
        return;
    }
    let (link, rates) = polled.unwrap_or((None, replay::Rates::default()));
    let why = live.why(now);
    let controller_ceiling = live.ceiling();
    let share = live.vpn_share(now);
    let agents = live.agents_share(now);
    // What the link the recorder follows carried down its last second,
    // while that second says anything of the line now.
    let carried = live.carried(now).map(|c| Down {
        link: c.link.to_string(),
        network: c.network.to_string(),
        kbit: c.kbit,
        cut: c.cut,
    });
    for (name, s) in shaped.iter_mut() {
        let held = link.as_deref() == Some(name.as_str());
        // The VPN is held only while the upload is: a recorder gone
        // silent lets both go, unless a ceiling holds the upload, when
        // the VPN has its whole share of it. A follower isn't held at
        // all, so a link held when it led is let go once it follows.
        let link_is = (held, rates.up.is_some(), s.follows.is_some());
        (s.vpn_share, s.agents_share) = held_shares(link_is, (share, agents));
        if s.agents_share >= 1.0 {
            s.let_agents_go();
        }
        // The line the link takes: its own, or its network's where it has
        // none (a link's own line round 5's F1).
        let taken_line = networks::line_of(lines, &s.network, name);
        let (told, said) = line_said((name, s.network.as_str()), s.line_told, taken_line);
        if let Some(said) = said {
            eprintln!("{said}");
        }
        (s.line, s.line_told) = (taken_line, told);
        if let Some(leader) = &s.follows {
            // A follower takes its leader's rates, and a call's room of
            // its own line, unmeasured (download hold round 1's F3; a
            // link's own line round 3's F1 and F4).
            if let (_, Some(said)) =
                s.room
                    .follow((name, leader.as_str()), &s.network, calling, taken_line)
            {
                eprintln!("{said}");
            }
            continue;
        }
        let upload = upload_ceilings(
            held,
            ceilings.get(&s.network).copied().map(rate::whole),
            house.get(&s.network),
            controller_ceiling,
        );
        let (room, said) = s.room.step(
            name,
            &s.network,
            calling,
            room_heard(
                carried.as_ref(),
                (name, &s.network),
                held && rates.down.is_some(),
            ),
            s.line,
        );
        if let Some(said) = said {
            eprintln!("{said}");
        }
        let rates = led(rates, held, upload.rate);
        let why = if held { &why } else { &why::Judged::Nothing };
        s.under = upload.queues;
        hold(s, rates, why, room);
    }
}

/// What the recorder's last second said of the download of the link it
/// follows (`live::Carried`), kept apart from the recorder so the links
/// can be stepped.
struct Down {
    link: String,
    network: String,
    kbit: f64,
    cut: bool,
}

/// What a call's download hold on link `name`, on `network`, hears of the
/// download (src/room.rs): what it carried, and whether the controller's
/// hold of it says the line is full, which counts only while the
/// controller `holds` this link's download. Both are heard only where the
/// recorder's last second was read on this link in a stay on this
/// network, so a stay not yet moved with the link says nothing of the
/// network it moved to (follow-ups round 1's F5 and F16).
fn room_heard(
    down: Option<&Down>,
    (name, network): (&str, &str),
    holds: bool,
) -> (Option<f64>, bool) {
    match down.filter(|d| d.link == name && d.network == network) {
        Some(d) => (Some(d.kbit), holds && d.cut),
        None => (None, false),
    }
}

/// The shares of their lanes the VPN and agents straight are held to on a
/// link, `(vpn, agents)` from the controller's holds: those while it holds
/// the link's upload, which takes the link being the one it follows, its
/// upload limited and the link not following another, and whole otherwise.
fn held_shares(
    (followed, limited, follows): (bool, bool, bool),
    (vpn, agents): (f64, f64),
) -> (f64, f64) {
    if followed && limited && !follows {
        (vpn, agents)
    } else {
        (1.0, 1.0)
    }
}

/// What a link's queues are held to, from the shares `held_shares` gave it,
/// `(vpn, agents)`, and the split its classes hold: the VPN's share as
/// given, and agents' only while the split caps their lane, which it does
/// only while they wait straight (src/lanes.rs). A hold climbing back while
/// they don't caps nothing, so a trace saying it would read as a hold that
/// wasn't there. Agents' is the share asked: where their part of the floor
/// is more, the class holds them to the floor, above it.
fn applied_held((vpn, agents): (f64, f64), split: &lanes::Split) -> trace::Held {
    trace::Held {
        vpn,
        agents: if split.agents_most.is_some() {
            agents
        } else {
            1.0
        },
        unsent: split.unsent,
    }
}

/// What each network's house holds its links to this step, by network:
/// what the other machine last said it sent and the most the ceiling
/// leaves this one, in kbit/s.
type HouseHolds = BTreeMap<String, (u64, u64)>;

/// Each network's ceilings: the one it's written with, and its house's,
/// which holds this machine under what another on the line leaves while
/// that one says what it sends (src/house.rs).
struct NetworkCeilings {
    written: networks::Ceilings,
    houses: networks::Houses,
    ear: Option<house::Ear>,
    /// Whether a house held anything at the last step, so the journal
    /// says only when that changes.
    held: bool,
    /// Whether a call was on at a house's other machine at the last step,
    /// so the journal says only when that changes.
    called: bool,
    steady: house::Steady,
    /// Each network's download line, under which a call is given room
    /// (src/room.rs).
    lines: networks::Lines,
}

impl NetworkCeilings {
    fn of(options: &Options) -> Self {
        let file = options.networks.as_deref();
        let houses = file.map(networks::houses).unwrap_or_default();
        let from = || house::Ear::start(house::reporters(&houses));
        Self {
            written: file.map(networks::ceilings).unwrap_or_default(),
            ear: (!houses.is_empty()).then(from),
            houses,
            held: false,
            called: false,
            steady: house::Steady::default(),
            lines: file.map(networks::lines).unwrap_or_default(),
        }
    }

    /// Whether a house's other machine said, fresh at `now`, that a call
    /// is on there, from any address its house names or by its key alone,
    /// said in the journal as that changes.
    fn call_elsewhere(&mut self, now: Instant) -> bool {
        let Some(ear) = &self.ear else {
            return false;
        };
        let on = self.houses.iter().any(|(network, h)| {
            h.from
                .iter()
                .map(|&address| house::Source::from(address))
                .chain([house::Source::House(network.clone())])
                .any(|source| ear.call(source, now))
        });
        if on != self.called {
            self.called = on;
            eprintln!(
                "{}",
                if on {
                    "a call is on at the house's other machine, so agents' downloads keep to \
                     their cap"
                } else {
                    "no call is on at the house's other machine any more"
                }
            );
        }
        on
    }

    /// What each network's house holds its links to at `now`, said in the
    /// journal as it starts or stops holding, and the ceiling it gives
    /// the controller there (`house::Steady`).
    fn house(&mut self, now: Instant) -> (HouseHolds, networks::Ceilings) {
        let house = house_holds(&self.houses, self.ear.as_ref(), now);
        if house.is_empty() == self.held {
            self.held = !self.held;
            eprintln!("{}", house_said(&house));
        }
        let held = house
            .iter()
            .map(|(network, &(_, most))| (network.clone(), most))
            .collect();
        let steady = self
            .steady
            .of(&held, now)
            .into_iter()
            .map(|(network, most)| (network, rate::float(most)));
        (house, steady.collect())
    }
}

/// The traced `second` as its link held it: the shares main put on the
/// link's queues, and what the link's house heard and held.
fn traced(
    second: trace::Line,
    shaped: &BTreeMap<String, Shaped>,
    house: &HouseHolds,
) -> trace::Line {
    let its = shaped.get(&second.link);
    let network = its.map(|s| s.network.clone());
    let mut line = second.held(its.map_or(trace::Held::WHOLE, Shaped::held));
    house_traced(&mut line, network.as_deref(), house);
    line.room = its.and_then(|s| s.room.held());
    line
}

/// Puts in the traced `line` what its link's house heard and held, when
/// one holds it: the house of `network`, the link's. The house held the
/// link to this second's, under the steady ceiling the controller was
/// given, so it is the second's ceiling where lower: the bars and a held
/// replay set a rate held there apart as the ceiling's.
fn house_traced(line: &mut trace::Line, network: Option<&str>, house: &HouseHolds) {
    if let Some(&(sent, most)) = network.and_then(|n| house.get(n)) {
        (line.house_sent, line.house_most) = (Some(sent), Some(most));
        line.ceiling = Some(line.ceiling.map_or(most, |ceiling| ceiling.min(most)));
    }
}

/// What each network's house holds its links to at `now`: none where the
/// other machine hasn't said lately what it sends, or none is heard, and
/// never under the least a trial may set, where a call still fits. Where
/// a house names no key, the address alone says a report is the other
/// machine's, so this bounds what one forged on the line can do to what a
/// trial may.
fn house_holds(houses: &networks::Houses, ear: Option<&house::Ear>, now: Instant) -> HouseHolds {
    let Some(ear) = ear else {
        return HouseHolds::new();
    };
    let least = rate::whole(oneway::MOST_KBIT_LEAST);
    houses
        .iter()
        .filter_map(|(network, h)| {
            // The other machine reports by the interface it sends by, so
            // from one of its addresses. Of those fresh, the one that says
            // the most holds, so a report forged from an address the other
            // machine isn't sending by can only tighten the hold, and a
            // move's old address stands only until its last word is stale.
            // Where the house names no key, one forged from the address it
            // is sending by replaces that address's word, so it can still
            // loosen the hold; under a key, only a signed one is taken. A
            // house naming no address is heard as itself, from wherever
            // its key's reports come.
            let sent = h
                .from
                .iter()
                .map(|&address| ear.sent(address, now))
                .chain([ear.sent(house::Source::House(network.clone()), now)])
                .flatten()
                .filter(|&(_, age)| age <= house::FRESH)
                .max_by(|a, b| a.0.total_cmp(&b.0));
            let most = house::held(h.most, sent, least)?;
            Some((network.clone(), (rate::whole(sent?.0), most)))
        })
        .collect()
}

/// The journal's line as the house's ceiling starts holding, `house`, or
/// stops, with no report fresh.
fn house_said(house: &HouseHolds) -> String {
    if house.is_empty() {
        return "the house's other machine went quiet, so its ceiling holds nothing".to_string();
    }
    house
        .iter()
        .map(|(network, (sent, most))| {
            format!(
                "the house's ceiling holds {network}'s upload under {most} kbit/s, the other \
                 machine sending {sent}"
            )
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// The lower of two ceilings, either of which may be unset.
fn lower(a: Option<u64>, b: Option<u64>) -> Option<u64> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

/// What a link is held to at a step: the controller's `rates` on the
/// link it holds, `held`, and none on another, under the ceiling of the
/// link's network, `most`, in kbit/s, either way. So a network's ceiling
/// holds before the controller has stepped on a second, as when the
/// shaper starts, and on a link the controller doesn't hold.
fn led(rates: replay::Rates, held: bool, most: Option<u64>) -> replay::Rates {
    let rates = if held {
        rates
    } else {
        replay::Rates::default()
    };
    replay::Rates {
        up: rates
            .up
            .map_or(most, |up| Some(most.map_or(up, |most| up.min(most)))),
        ..rates
    }
}

/// Holds a link to the rates the one-way controller answers, at its
/// ceiling where it sets none, and tells the journal when a spell of limits
/// begins, with the controller's reason `why`, and when it ends, rather
/// than of each second's cut. A call's `room` holds the download under
/// that, apart from the spell: room.rs says when it begins and ends, and
/// the link's state and the spell's lines stay the controller's, so
/// neither credits it with a hold it didn't ask (download hold round 1's
/// F12).
fn hold(s: &mut Shaped, rates: replay::Rates, why: &why::Judged, room: Option<u64>) {
    let most = Held {
        up: s.up.bounds.max,
        down: s.down.bounds.max,
    };
    let spell = spell(&s.uplink.name, (s.told, s.ceiling), rates, most, why);
    s.up.rate = spell.held.up;
    s.asked_down = Asked::of(spell.held.down, rates);
    let (down, state, straight) = under_room(rates, spell.held.down, room);
    (s.down.rate, s.state) = (down, state);
    if let Some(line) = &spell.said {
        eprintln!("{line}");
    }
    (s.told, s.ceiling) = spell.state();
    apply(s, s.up.bounds.max);
    go_straight(s, straight);
}

/// The ceilings a link's upload is held under at a step, in kbit/s, each
/// named, so the one meant for the rate can't be taken for the queues'
/// (exact ceiling round 3's F3 and F12).
#[derive(Debug, PartialEq, Eq)]
struct UploadCeilings {
    /// What its rate is held under: the lower of its network's written
    /// one and its house's of this second.
    rate: Option<u64>,
    /// What its queues are put exactly under: its steady one (`under`).
    queues: Option<u64>,
}

/// The ceilings a link's upload is held under at a step, from its
/// network's `written` one, its house's hold of this second, `house`, as
/// `HouseHolds` keeps it, and the controller's `steady` one: the house's
/// reaches the rate and not the queues (exact ceiling round 2's F1 and
/// F4). The house's comes as its own type, so it can't be handed over in
/// the steady one's place (round 3's F6).
fn upload_ceilings(
    held: bool,
    written: Option<u64>,
    house: Option<&(u64, u64)>,
    steady: Option<u64>,
) -> UploadCeilings {
    UploadCeilings {
        rate: lower(written, house.map(|&(_, most)| most)),
        queues: under(held, written, steady),
    }
}

/// The steady ceiling a link's upload is held under, in kbit/s: its
/// network's `written` one, and on the link the controller holds, the
/// lowest of a trial's, the network's and its house's steady one as the
/// controller holds it, `steady`. A house's ceiling of each second, which
/// moves with the other machine's sawtooth, is left out (exact ceiling
/// round 1's F1, F10 and F12). The rate still follows that ceiling, so
/// the queues take it once it moves them by more than a hundredth of what
/// they hold, but not exactly: they may sit over what the house leaves a
/// second by up to that hundredth, a little over 1% of the house's hold
/// (exact ceiling round 2's F3, F5, F7 and F8, round 3's F4 and F11).
fn under(held: bool, written: Option<u64>, steady: Option<u64>) -> Option<u64> {
    if held {
        lower(written, steady)
    } else {
        written
    }
}

/// Whether a link's upload `rate` is put on its queues afresh, against
/// what they hold, `applied`: when it moved by more than 1%, so a rate
/// that wavers doesn't change the queues each second, or when what they
/// hold is over the steady ceiling the upload is held `under` and the rate
/// isn't, so that ceiling holds exactly rather than up to 1% over; a
/// house's hold of each second is kept only to within a hundredth of what
/// the queues hold. On 23 November
/// the call test read 6035 kbit/s held under a trial's 6000: the queues
/// kept a rate 0.58% over it, a move under 1% being left alone.
fn due(rate: u64, applied: u64, under: Option<u64>) -> bool {
    moved(Some(applied), rate) || under.is_some_and(|most| applied > most && rate <= most)
}

/// What a link's download is held to, the link's state, and whether what
/// it receives goes straight in, given the controller's `rates`, the rate
/// its spell holds the download to, `down`, and a call's `room`. The room
/// holds the download under the controller's rate and turns it back
/// through the IFB, but the state stays the controller's: a spell waiting
/// to be told holds the link as one told does, and a call's hold alone
/// leaves it resting.
fn under_room(rates: replay::Rates, down: u64, room: Option<u64>) -> (u64, State, bool) {
    let state = if rates.up.is_some() || rates.down.is_some() {
        State::Holding
    } else {
        State::Resting
    };
    let (held, straight) = held_down(Asked::of(down, rates), room);
    (held, state, straight)
}

/// What a second's rates come to on a link: what each way is held to,
/// whether a spell of limits is told, and whether nothing the controller
/// judged holds it, a ceiling alone, with the journal's line as
/// one begins or ends, or as the controller's judgement stops holding it
/// or holds it again.
#[derive(Debug, PartialEq)]
struct Spell {
    held: Held,
    told: bool,
    ceiling: bool,
    said: Option<String>,
}

impl Spell {
    /// What the next second's spell is handed: whether it's told, and
    /// whether a ceiling alone holds it.
    fn state(&self) -> (bool, bool) {
        (self.told, self.ceiling)
    }
}

/// Holds each way to the rate asked, kept between the floor and `most`, or
/// to `most` where none is asked, and says a spell beginning, with the
/// controller's reason for the rate it held, or ending, a spell `told`
/// already or not, and held then by a ceiling alone, `silent`, or not.
/// `why` says what the controller's judgement holds: where nothing it
/// judged does, a ceiling is credited only with the rate it asked.
fn spell(
    name: &str,
    (told, silent): (bool, bool),
    rates: replay::Rates,
    most: Held,
    why: &why::Judged,
) -> Spell {
    let held =
        |rate: Option<u64>, floor: u64, max: u64| rate.map_or(max, |r| r.max(floor).min(max));
    let held = Held {
        up: held(rates.up, FLOOR.up, most.up),
        down: held(rates.down, FLOOR.down, most.down),
    };
    let limited = rates.up.is_some() || rates.down.is_some();
    if limited && *why == why::Judged::Waiting {
        // The controller's rate from before a silence holds while its
        // reason waits for a second heard since: no ceiling holds it, so
        // the spell stays as told, or waits to be told with the reason.
        return Spell {
            held,
            told,
            ceiling: silent,
            said: None,
        };
    }
    let quiet = why.reason().is_none();
    let said = if limited && (!told || quiet != silent) {
        let up = rates.up.map(|_| held.up);
        let down = rates.down.map(|_| held.down);
        Some(if quiet && rates.up == Some(held.up) && down.is_none() {
            why::ceiling(name, held.up)
        } else {
            why::holding(name, up, down, why.reason())
        })
    } else if !limited && told {
        Some(format!(
            "{name}: neither direction is held now, so the link's whole rate is kept"
        ))
    } else {
        None
    };
    Spell {
        held,
        told: limited,
        ceiling: limited && quiet,
        said,
    }
}

/// Lets what a link receives past its IFB's CAKE while nothing limits it,
/// `straight`, or sends it through once a limit holds, after `apply` gave
/// the IFB's classes their rates; and holds agents' to their cap unless
/// it's asked off (`cap_off`), saying why whenever the reason changes.
/// `qdisc::unturn` says why the CAKE is passed.
fn go_straight(s: &mut Shaped, straight: bool) {
    let straight = straight && s.download != Download::Kept;
    let off = cap_off();
    let way = qdisc::Way::of(straight, off.is_none());
    // A cap going on or off is said with the move below; one staying off
    // for a new reason moves nothing, so it's said here.
    if let (Some(why), Some(was)) = (off, s.uncapped_for)
        && why != was
    {
        eprintln!("{}: {}", s.uplink.name, said_of_the_cap(Some(why)));
    }
    s.uncapped_for = off;
    if straight == s.download.straight() && way == s.way {
        s.retry.clear();
        return;
    }
    let name = s.uplink.name.clone();
    let (reached, failed) = s
        .retry
        .steer(&mut sh, (&name, &s.ifb), (s.way, way), Instant::now());
    say_the_cap(&name, (s.way, way, reached), failed, off);
    s.way = reached;
    // A turn that failed leaves the download as it was, tried again next
    // step.
    if straight != reached.straight() {
        return;
    }
    if straight != s.download.straight() {
        if straight {
            eprintln!("{name}: nothing limits the download, so it passes CAKE by");
        } else {
            eprintln!("{name}: the download is limited, so it queues in CAKE again");
        }
    }
    if s.download != Download::Kept {
        s.download = if straight {
            Download::Straight
        } else {
            Download::Turned
        };
    }
}

/// Tells the journal what a move of `dev`'s download from the way it
/// `was` toward the one asked `now` did to agents' cap, having `reached`
/// another: what tc said as the first of a run of failures, and the cap
/// going on or off, or failing to go on as that run begins, with the
/// reason it was asked off, `off`, none where it was asked.
fn say_the_cap(
    dev: &str,
    ways: (qdisc::Way, qdisc::Way, qdisc::Way),
    failed: Option<String>,
    off: Option<Uncapped>,
) {
    for line in cap_lines(dev, ways, failed, off) {
        eprintln!("{line}");
    }
}

/// The lines `say_the_cap` tells the journal, saying a cap asked off was
/// for the reason `off`, and one asked that didn't go on, failed.
fn cap_lines(
    dev: &str,
    (was, now, reached): (qdisc::Way, qdisc::Way, qdisc::Way),
    failed: Option<String>,
    off: Option<Uncapped>,
) -> Vec<String> {
    let cap_refused = failed.is_some() && now.holds_cap() && !reached.holds_cap();
    let mut lines: Vec<String> = failed.into_iter().collect();
    if reached.holds_cap() != was.holds_cap() || cap_refused {
        let why = (!reached.holds_cap()).then(|| off.unwrap_or(Uncapped::Failed));
        lines.push(format!("{dev}: {}", said_of_the_cap(why)));
    }
    lines
}

/// What the journal says as agents' download cap goes on, or off for the
/// reason `why`.
fn said_of_the_cap(why: Option<Uncapped>) -> String {
    match why {
        None => format!(
            "agents' downloads are held to {} kbit/s together",
            qdisc::AGENTS_DOWN
        ),
        Some(Uncapped::Failed) => "agents' downloads go uncapped: the cap couldn't be put on, \
                                   and is tried again each second"
            .to_owned(),
        Some(Uncapped::SwitchedOff) => {
            format!("agents' downloads go uncapped while {UNCAPPED} is there")
        }
        Some(Uncapped::NoCall) => "agents' downloads go uncapped while no call is on".to_owned(),
    }
}

/// Puts a link's rates on its queues when they moved by more than 1%, or
/// its upload's when its queues hold more than its ceiling (`due`), and
/// tells Joel's CAKE a rate while the upload's is under `most`, the
/// ceiling that holds it: its own, or for a follower the lower of its
/// leader's and its own.
fn apply(s: &mut Shaped, most: u64) {
    let (up, down) = (s.up.rate, s.down.rate);
    if due(up, s.applied.0, s.under) {
        // The lanes move with the rate at once, so the classes never
        // promise more than it.
        let split = s.lanes.at(float(up));
        let took = run_all(lanes::change(&s.uplink.name, up, &split));
        if took {
            s.applied.0 = up;
        }
        s.sent_split(split, took);
    }
    // Apart from the classes, so a CAKE that refuses its rate never makes
    // them read as unmoved, and asked again each step until it takes.
    let joel = lanes::joel_cake(s.up.rate, most, s.applied.0);
    if s.joel_told != Some(joel) {
        match sh(&lanes::joel_rate(&s.uplink.name, joel)) {
            Ok(_) => s.joel_told = Some(joel),
            Err(e) => eprintln!("{e}"),
        }
    }
    // The download keeps the 1% alone: no ceiling holds it, and a call's
    // room sits a tenth under the line, so queues up to 1% over it keep
    // no promise waiting (exact ceiling round 1's F8 and F15).
    if moved(Some(s.applied.1), down) && run_all(qdisc::change_down(&s.ifb, down)) {
        s.applied.1 = down;
    }
}

/// Why agents' downloads go uncapped, so one switched off is told from
/// one that couldn't be put on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Uncapped {
    /// `UNCAPPED` is there.
    SwitchedOff,
    /// No call may be on, so nothing asks for the cap.
    NoCall,
    /// The cap's filter wouldn't go on, and is tried again each second.
    Failed,
}

/// Why agents' downloads are held to their cap, so a cap held only
/// because calls-heard can't answer is told from a call, rather than
/// slowing an agent's download with status saying no more than held.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum HeldFor {
    /// calls-heard says a call is on.
    Call = 1,
    /// A call was on when calls-heard went silent, so one may still be.
    Silent = 2,
    /// calls-heard can't answer, or hasn't yet, so a call may be on.
    Unanswered = 3,
    /// calls-heard said a call ended under `CALL_ENDING` ago, which may
    /// be its own restart mid-call.
    Ending = 4,
}

impl HeldFor {
    /// The reason kept as `number` in `CAP_HELD_FOR`, or none for
    /// `NO_CALL`.
    fn of(number: u8) -> Option<Self> {
        [Self::Call, Self::Silent, Self::Unanswered, Self::Ending]
            .into_iter()
            .find(|why| *why as u8 == number)
    }
}

#[derive(Serialize, Deserialize)]
struct LinkStatus {
    name: String,
    ifb: String,
    network: String,
    up: u64,
    down: u64,
    state: String,
    /// Each distant host's quiet round trip, in ms.
    baselines: Vec<(String, f64)>,
    #[serde(default)]
    follows: Option<String>,
    /// Whether real-time traffic crosses the link now.
    #[serde(default)]
    live: bool,
    /// Whether it was seen only while a typed turn could go as video, so
    /// it may be the turn's alone (src/realtime.rs).
    #[serde(default)]
    live_typed: bool,
    /// Whether what the link receives passes its IFB's CAKE by: straight
    /// in, or beside it while nothing limits it.
    #[serde(default)]
    straight: bool,
    /// Whether agents' downloads are held to their cap, or none from a
    /// shaper before it.
    #[serde(default)]
    capped: Option<bool>,
    /// Why agents' downloads go uncapped, or none while they're held or
    /// from a shaper before the cap; beside `capped`, why a cap that still
    /// stands was asked off.
    #[serde(default, deserialize_with = "known")]
    uncapped: Option<Uncapped>,
    /// Why agents' downloads are held to their cap, or none while they
    /// aren't or from a shaper before it said.
    #[serde(default, deserialize_with = "known")]
    held_for: Option<HeldFor>,
    /// What the one-way controller last heard of the link it holds, and
    /// made of it, so a trace can say why its rate held where it did.
    #[serde(default)]
    heard: Option<live::Heard>,
    /// How the upload is shared between its lanes, and the agents'
    /// flows waiting on each.
    #[serde(default)]
    lanes: Option<lanes::Said>,
    /// The rate a call's room holds the download to, in kbit/s, while it
    /// does, so status can say why a link resting is held (download hold
    /// round 2's F19).
    #[serde(default)]
    room: Option<u64>,
    /// What the mycelium nodes and the rest of agents.slice send, the
    /// machine's and so the same on each link (src/classes/agents.rs).
    #[serde(default)]
    agents: classes::agents::Said,
    /// What the upload has sent across the connection, all told and by
    /// class, in bytes, for a program to read a minute's by difference.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sent: Option<classes::sent::Sent>,
}

/// Reads a reason this shaper doesn't know, as a later one may write it,
/// as none, so status still says the link, rather than failing the whole
/// file and saying no link at all (the cap's reason round 1's D).
fn known<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::de::DeserializeOwned,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).ok())
}

/// The links shaped, and the one VPNs ride, if any, with the VPNs.
type Links<'a> = (
    &'a BTreeMap<String, Shaped>,
    (Option<&'a str>, &'a BTreeMap<String, Vpn>),
);

/// Whether status says agents' downloads on a link are held to their
/// cap, and why not: its `way` must hold the cap, as must the VPNs when
/// it's the link they ride (`ridden`, `vpns_hold`), and a cap that doesn't
/// was asked off for the reason `off`, or failed where none. A cap asked
/// off that still holds keeps its reason, so status says it couldn't be
/// taken off rather than giving a call's reason (the cap's reason round
/// 1's B).
fn cap_of(
    way: qdisc::Way,
    (ridden, vpns_hold): (bool, bool),
    off: Option<Uncapped>,
) -> (bool, Option<Uncapped>) {
    if way.holds_cap() && (vpns_hold || !ridden) {
        (true, off)
    } else {
        (false, Some(off.unwrap_or(Uncapped::Failed)))
    }
}

fn write_status(
    runtime: &Path,
    (shaped, (primary, vpns)): Links,
    heard: Option<&(&str, live::Heard)>,
    agents: &classes::agents::Said,
) {
    let vpns_hold = vpns.values().all(|v| v.way.holds_cap());
    // Each link is judged by the reason its last move took, not a fresh
    // look at the switch, so a switch taken away between the two doesn't
    // read as a cap that failed for that second (the cap's reason round
    // 1's B).
    let all: Vec<LinkStatus> = shaped
        .values()
        .map(|s| {
            let ridden = primary == Some(s.uplink.name.as_str());
            (s, cap_of(s.way, (ridden, vpns_hold), s.uncapped_for))
        })
        .map(|(s, (capped, uncapped))| LinkStatus {
            name: s.uplink.name.clone(),
            ifb: s.ifb.clone(),
            network: s.network.clone(),
            up: s.applied.0,
            down: s.applied.1,
            state: format!("{:?}", s.state).to_lowercase(),
            baselines: s.trips.quiet(),
            follows: s.follows.clone(),
            live: s.real_time.flowing() != realtime::Flowing::Nothing,
            live_typed: s.real_time.flowing() == realtime::Flowing::Typed,
            straight: s.way.straight(),
            capped: Some(capped),
            uncapped,
            held_for: held_for().filter(|_| capped && uncapped.is_none()),
            heard: heard
                .filter(|(link, _)| *link == s.uplink.name)
                .map(|(_, heard)| heard.clone()),
            lanes: s.lanes.said(&s.split).map(|said| s.relayed.onto(said)),
            room: s.room.held(),
            agents: agents.clone(),
            sent: s.sent,
        })
        .collect();
    let path = runtime.join("status.json");
    let fresh = runtime.join("status.json.new");
    let text = serde_json::to_string(&all).expect("status serialises");
    if fs::write(&fresh, text)
        .and_then(|()| fs::rename(&fresh, &path))
        .is_err()
    {
        eprintln!("couldn't write {}", path.display());
    }
}

/// A segment TCP sends again, in bytes: a bulk upload's are full, an
/// Ethernet frame's worth, and Wi-Fi's are the same size.
const SEGMENT_BYTES: u64 = 1_500;

/// What TCP sent again since `last`, in kbit/s, from the kernel's count of
/// segments. The count is the machine's, not a link's: the upload that
/// fills one link is what resends, and the rest is a trickle.
fn resent_kbit(last: &mut Option<(u64, Instant)>, now_count: Option<u64>, now: Instant) -> u64 {
    let Some(count) = now_count else {
        return 0;
    };
    let kbit = last.map_or(0, |(then, at)| {
        segments_kbit(count.saturating_sub(then), (now - at).as_secs_f64())
    });
    *last = Some((count, now));
    kbit
}

/// What `segments` full-sized packets over `seconds` come to, in kbit/s.
fn segments_kbit(segments: u64, seconds: f64) -> u64 {
    bytes_kbit(segments * SEGMENT_BYTES, seconds)
}

/// What `bytes` over `seconds` come to, in kbit/s.
fn bytes_kbit(bytes: u64, seconds: f64) -> u64 {
    let bits = bytes * 8;
    // A few hundred thousand kbit/s at most.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a positive rate far under u64's range"
    )]
    let kbit = (float(bits) / 1_000.0 / seconds.max(0.001)).round() as u64;
    kbit
}

fn mbit(kbit: u64) -> String {
    format!("{:.1} Mb/s", float(kbit) / 1000.0)
}

/// Whether systemd is restarting `unit`. When it can't say, it isn't, so
/// the queues go as on any stop.
fn restarting(unit: &str) -> bool {
    let mut ask = words("systemctl list-jobs --no-legend --plain --full");
    ask.push(unit.to_string());
    match sh(&ask) {
        Ok(jobs) => restart::pending(&jobs, unit),
        Err(why) => {
            eprintln!("systemd couldn't say whether {unit} restarts, so its queues go: {why}");
            false
        }
    }
}

/// Set once systemd asks the running shaper to stop.
static STOPPING: AtomicBool = AtomicBool::new(false);

/// Only marks the stop, since a signal's handler may do little else; the
/// loop sees it within a step.
extern "C" fn stopping(_: libc::c_int) {
    STOPPING.store(true, Ordering::Relaxed);
}

/// Has a SIGTERM end the loop rather than the process, so the shaper can
/// leave its queues as any version of it takes them back.
fn heed_stopping() {
    let handler = stopping as extern "C" fn(libc::c_int);
    // SAFETY: the handler only stores to an atomic, which is safe to do in
    // a signal's handler, and it lives as long as the process.
    unsafe {
        libc::signal(libc::SIGTERM, handler as libc::sighandler_t);
    }
}

/// Tells each link's CAKE in Joel's lane it has no rate, as it is built
/// before this shaper gives it one. A restart keeps the queues for the
/// next shaper to take back, and one that never tells the CAKE a rate, as
/// before this, would keep the last one held for as long as it ran. Every
/// link is told, whatever `joel_told` says, since telling a CAKE with no
/// rate costs nothing, and a rate set by a `tc` whose answer was lost
/// would otherwise stay.
fn unshape_joel(shaped: &BTreeMap<String, Shaped>) {
    for s in shaped.values() {
        if let Err(why) = sh(&lanes::joel_rate(&s.uplink.name, lanes::Cake::Unlimited)) {
            eprintln!(
                "{}: Joel's CAKE kept its rate as the shaper stopped: {why}",
                s.uplink.name
            );
        }
    }
}

/// Takes away, for when the shaper stops, every queue it made, and the
/// VPN's pin, which would
/// otherwise stay in force with nothing to let it go until the table is
/// loaded again.
/// Lets the pin go first, since a stop cut short by its timeout would
/// otherwise leave the VPN pinned with no shaper to let it go, then takes
/// every queue away, and agents' policer last, once nothing is bound to
/// it. The pin kept for a restart stays where it's kept.
fn stop() {
    transact(&pin::chain(TABLE, None));
    sweep(&BTreeSet::new());
    // A filter lets go of the policer after its IFB goes, not with it, so
    // the policer is asked for a few times; a stop before the cap was ever
    // on finds none, and is the half second longer for it, saying so.
    let mut last = Ok(String::new());
    for _ in 0..5 {
        last = sh(&qdisc::unpolice());
        if last.is_ok() {
            return;
        }
        thread::sleep(Duration::from_millis(100));
    }
    if let Err(e) = last {
        eprintln!("{e}: agents' policer is left, or was never made");
    }
}

/// The links, VPNs and IFBs the shaper holds now.
fn held(shaped: &BTreeMap<String, Shaped>, vpns: &BTreeMap<String, Vpn>) -> BTreeSet<String> {
    let links = shaped.iter().map(|(name, s)| (name, &s.ifb));
    let tunnels = vpns.iter().map(|(name, v)| (name, &v.ifb));
    links
        .chain(tunnels)
        .flat_map(|(name, ifb)| [name.clone(), ifb.clone()])
        .collect()
}

/// Whether a device's queues, `json`, are any the shaper made, this
/// version or one before, so a link it no longer holds is swept of them.
fn swept(json: &str) -> bool {
    qdisc::ours(json) || lanes::laned_by_any(json) || qdisc::vpn_ours(json)
}

/// Takes away every queue the shaper made but on the devices `kept`.
fn sweep(kept: &BTreeSet<String>) {
    let Ok(devices) = fs::read_dir("/sys/class/net") else {
        return;
    };
    for device in devices.flatten() {
        let name = device.file_name().to_string_lossy().to_string();
        if kept.contains(&name) {
            continue;
        }
        if name.starts_with("shaper") {
            let _ = sh(&words(&format!("ip link del {name}")));
            continue;
        }
        // A read that failed leaves the device's queues, and says so.
        let Some(json) = queues_of(&name) else {
            continue;
        };
        if swept(&json) {
            let _ = sh(&words(&format!("tc qdisc del dev {name} root")));
            let _ = sh(&words(&format!("tc qdisc del dev {name} ingress")));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rate_move_is_one_batch_in_order_but_never_reinterprets_a_name() {
        let down = qdisc::change_down("shaper4", 50_000);
        let batch = rate_batch(&down).expect("a download move");
        assert_eq!(
            batch
                .lines()
                .map(|line| words(&format!("tc {line}")))
                .collect::<Vec<_>>(),
            down
        );
        assert_eq!(rate_batch(&down[..1]), None, "one command needs no pipe");
        for name in ["one#two", "one\\", "two'parts", "a\nb"] {
            let mut changed = down.clone();
            changed[0][4] = name.into();
            assert_eq!(rate_batch(&changed), None, "literal device {name:?}");
        }
        let mut unrelated = down;
        unrelated.push(words("ip link add shaper4 type ifb"));
        assert_eq!(rate_batch(&unrelated), None, "installation runs separately");
    }

    // A link's line is said once its network is known and again only as
    // it changes, stepped as step_links steps it, so a line said every
    // second, or a link said to take none before its router answered,
    // fails here (a link's own line round 3's F2, F10, F12 and F17).
    #[test]
    fn the_journal_says_the_line_a_link_takes_as_it_changes() {
        let none = "wlan0: no line is declared for the download, so a call holds none";
        let line = "wlan0: the download's line is 20000 kbit/s, for a call to hold it under";
        // A link coming up unnamed says its line once its router answers,
        // a line of none too, and one roaming through an unnamed step
        // says the line it comes to, none too, and only if it changed
        // (a link's own line round 4's F1, F4, F5, F8 and F10).
        let steps = [
            ("link wlan0", None, None),
            ("link wlan0", None, None),
            ("office", None, Some(none)),
            ("home", Some(20_000), Some(line)),
            ("home", Some(20_000), None),
            ("link wlan0", None, None),
            ("home", Some(20_000), None),
            ("link wlan0", None, None),
            ("hotel", None, Some(none)),
            ("hotel", None, None),
        ];
        let mut told = (false, None);
        for (network, now, expected) in steps {
            let (told_now, said) = line_said(("wlan0", network), told, now);
            assert_eq!(said.as_deref(), expected, "on {network}, after {told:?}");
            told = told_now;
        }
        assert_eq!(
            line_said(("wlan0", "home"), (false, None), None)
                .1
                .as_deref(),
            Some(none),
            "a link whose name its network's line doesn't match"
        );
    }

    // On 25 November an unpaced download through a 2.4 GHz access point
    // raised a call's pings from 12.5 to 556 ms at p95, in the access
    // point's queue, while the cable to the same router met its bars that
    // day with no line declared. Both reach one router, so one follows the
    // other, and a follower is held under its own line through a call,
    // never its leader's (a link's own line round 1's F1, F6 and F13,
    // round 2's F1, F4 and F5, round 3's F3 and F7): what each link
    // takes is the controller's ask of its leader beside its own room,
    // never over the ask.
    #[test]
    fn a_follower_takes_its_leader_s_ask_under_its_own_room() {
        let lines = networks::Lines::from([(
            "home".to_string(),
            networks::Line {
                network: Some(90_000),
                links: BTreeMap::from([("wlp0s20f3".to_string(), 20_000)]),
            },
        )]);
        let mut wifi = room::Room::default();
        let wifi_line = networks::line_of(&lines, "home", "wlp0s20f3");
        let (held, _) = wifi.step(
            "wlp0s20f3",
            "home",
            true,
            (Some(19_000.0), false),
            wifi_line,
        );
        let mut cable = room::Room::default();
        let cable_line = networks::line_of(&lines, "home", "enp0s20f0u2u2");
        let (followed, _) = cable.follow(("enp0s20f0u2u2", "wlp0s20f3"), "home", true, cable_line);
        let unlimited = Asked {
            down: 2_000_000,
            unlimited: true,
        };
        assert_eq!(held_down(unlimited, held), (18_000, false), "Wi-Fi leading");
        assert_eq!(
            held_down(unlimited, followed),
            (81_000, false),
            "the cable following it, under the network's line, not Wi-Fi's"
        );
        assert_eq!(
            held_down(
                Asked {
                    down: 10_000,
                    unlimited: false,
                },
                followed
            ),
            (10_000, false),
            "never over what the controller asks of the one connection"
        );
        assert_eq!(held_down(unlimited, None), (2_000_000, true), "no call");
    }

    // What the controller asked is what a follower takes, so a download
    // it gives a rate must read as held, and one it gives none as
    // unlimited, whatever it's held to (a link's own line round 9's F6).
    #[test]
    fn a_download_the_controller_gives_no_rate_is_asked_unlimited() {
        let held = replay::Rates {
            up: None,
            down: Some(50_000),
        };
        assert_eq!(
            Asked::of(50_000, held),
            Asked {
                down: 50_000,
                unlimited: false,
            },
            "a download given a rate is held to it"
        );
        let unheld = replay::Rates {
            up: Some(9_000),
            down: None,
        };
        assert_eq!(
            Asked::of(83_000, unheld),
            Asked {
                down: 83_000,
                unlimited: true,
            },
            "a download given no rate goes unlimited, at its link's most"
        );
    }

    // What a follower takes is worked out apart from its link, so each
    // field can be told from the others: a swap of the upload's rate and
    // most, the leader's room taken for the follower's, or a steady
    // ceiling left behind each fails (a link's own line round 7's F2, F7
    // and F14, round 8's F1 and F3), and an unlimited leader's own most
    // taken for the follower's (round 9's F2).
    #[test]
    fn a_follower_takes_each_of_its_leader_s_rates_under_its_own_link() {
        let follows = Followed {
            up: 9_000,
            up_most: 12_000,
            asked_down: Asked {
                down: 50_000,
                unlimited: false,
            },
            under: Some(10_800),
        };
        let most = Held {
            up: 11_000,
            down: 400_000,
        };
        assert_eq!(
            taken(&follows, Some(18_000), most),
            Taken {
                up: 9_000,
                up_most: 11_000,
                down: (18_000, false),
                under: Some(10_800),
            },
            "held under its own room and the lower of the two links' most"
        );
        assert_eq!(
            taken(&follows, None, most).down,
            (50_000, false),
            "outside a call, what the controller asked of its leader"
        );
        let unlimited = Followed {
            asked_down: Asked {
                down: 2_000_000,
                unlimited: true,
            },
            ..follows
        };
        assert_eq!(
            taken(&unlimited, None, most).down,
            (400_000, true),
            "left unlimited, straight in, and never told more than its own link"
        );
        assert_eq!(
            taken(&unlimited, Some(18_000), most).down,
            (18_000, false),
            "a call's room holds it though its leader goes unlimited"
        );
        let wired = Followed {
            asked_down: Asked {
                down: 83_000,
                unlimited: true,
            },
            ..follows
        };
        assert_eq!(
            taken(&wired, Some(360_000), most).down,
            (360_000, false),
            "an unlimited leader's own most never holds it: its room does"
        );
        assert_eq!(
            taken(&wired, None, most).down,
            (400_000, true),
            "outside a call, its own most"
        );
    }

    #[test]
    fn a_ceiling_is_held_exactly_and_a_wavering_rate_left_alone() {
        assert!(
            due(6_000, 6_035, Some(6_000)),
            "the queues 0.58% over a trial's ceiling are put under it"
        );
        assert!(
            !due(6_000, 6_035, None),
            "a move under 1% with no ceiling leaves the queues alone"
        );
        assert!(
            !due(5_990, 5_995, Some(6_000)),
            "under the ceiling, a move under 1% leaves them alone"
        );
        assert!(
            !due(5_990, 6_000, Some(6_000)),
            "queues at the ceiling aren't over it"
        );
        assert!(
            !due(6_035, 6_035, Some(6_000)),
            "a rate the queues hold already isn't put again each second"
        );
        assert!(
            !due(6_040, 6_035, Some(6_000)),
            "a rate over the ceiling too leaves the queues, so it can't move them each second"
        );
        // The band a house's hold of each second is kept within, a
        // hundredth of what the queues hold (exact ceiling round 3's F2).
        assert!(
            !due(5_940, 6_000, Some(6_000)),
            "a fall of a hundredth of what the queues hold is left"
        );
        assert!(
            due(5_939, 6_000, Some(6_000)),
            "past it the queues take the rate"
        );
        assert!(due(7_000, 6_000, Some(9_000)), "a move past 1%");
        assert!(due(5_000, 6_000, None), "a move past 1% down");
    }

    #[test]
    fn a_link_is_held_under_its_steady_ceilings_alone() {
        assert_eq!(
            under(true, None, Some(6_000)),
            Some(6_000),
            "the held link under a trial's ceiling"
        );
        assert_eq!(
            under(true, Some(9_000), Some(6_000)),
            Some(6_000),
            "a trial lower than its network's"
        );
        assert_eq!(
            under(true, Some(5_000), Some(6_000)),
            Some(5_000),
            "its network's, lower than the controller's"
        );
        assert_eq!(
            under(false, Some(9_000), Some(6_000)),
            Some(9_000),
            "a link the controller doesn't hold takes no trial meant for the one it does"
        );
        assert_eq!(under(false, None, Some(6_000)), None, "nor any ceiling");
    }

    // A house's hold of each second moves with the other machine's
    // sawtooth, so it reaches the rate but not the ceiling the queues are
    // put exactly under, which would rewrite them on most falling seconds
    // (exact ceiling round 1's F1 and F12, round 2's F1 and F4, round 3's
    // F17).
    #[test]
    fn a_house_s_hold_of_each_second_reaches_the_rate_alone() {
        let ceilings = |rate, queues| UploadCeilings { rate, queues };
        let house = |most| (0, most);
        assert_eq!(
            upload_ceilings(true, Some(9_000), Some(&house(5_960)), Some(6_000)),
            ceilings(Some(5_960), Some(6_000)),
            "the rate under this second's, the queues under the steady one"
        );
        assert_eq!(
            upload_ceilings(true, None, Some(&house(5_200)), Some(5_250)),
            ceilings(Some(5_200), Some(5_250)),
            "no ceiling written"
        );
        assert_eq!(
            upload_ceilings(true, Some(5_000), Some(&house(5_960)), Some(6_000)),
            ceilings(Some(5_000), Some(5_000)),
            "a written ceiling under both holds both"
        );
        assert_eq!(
            upload_ceilings(false, Some(9_000), None, Some(6_000)),
            ceilings(Some(9_000), Some(9_000)),
            "a link the controller doesn't hold"
        );
        assert_eq!(
            upload_ceilings(false, Some(9_000), Some(&house(5_960)), Some(6_000)),
            ceilings(Some(5_960), Some(9_000)),
            "a link the controller doesn't hold, on a network a house holds"
        );
    }

    // A call's room lies under whatever the controller asks, never over
    // it, and turns the download through the IFB, while the link's state
    // stays the controller's (download hold round 2's F4 and F14).
    #[test]
    fn a_call_s_room_lies_under_the_controller_s_download_and_leaves_its_state() {
        let none = replay::Rates::default();
        let cut = replay::Rates {
            up: None,
            down: Some(50_000),
        };
        // The upload held alone holds the link, but leaves its download
        // straight unless a call's room holds it (download hold round 3's F8).
        let up = replay::Rates {
            up: Some(5_000),
            down: None,
        };
        let cases = [
            (
                "the upload held, no call",
                up,
                2_000_000,
                None,
                (2_000_000, State::Holding, true),
            ),
            (
                "the upload held, a call on",
                up,
                2_000_000,
                Some(81_000),
                (81_000, State::Holding, false),
            ),
            (
                "no call, no cut",
                none,
                2_000_000,
                None,
                (2_000_000, State::Resting, true),
            ),
            (
                "a call alone",
                none,
                2_000_000,
                Some(81_000),
                (81_000, State::Resting, false),
            ),
            (
                "a cut under the room",
                cut,
                50_000,
                Some(81_000),
                (50_000, State::Holding, false),
            ),
            (
                "a cut over the room",
                cut,
                90_000,
                Some(81_000),
                (81_000, State::Holding, false),
            ),
            (
                "a cut alone",
                cut,
                50_000,
                None,
                (50_000, State::Holding, false),
            ),
        ];
        for (case, rates, down, room, laid) in cases {
            assert_eq!(under_room(rates, down, room), laid, "{case}");
        }
    }

    #[test]
    fn a_call_is_taken_to_end_once_a_call_is_on_stops_answering_for_a_minute() {
        let start = Instant::now();
        let at = |s: u64| start + Duration::from_secs(s);
        let mut call = Call::default();
        assert_eq!(
            call.answered(Some(true), start),
            Some("a call is on, so what apps send by UDP goes as video"),
            "a call starting wasn't said"
        );
        assert_eq!(
            call.answered(None, at(2)),
            None,
            "one missed answer was said"
        );
        assert_eq!(
            call.answered(None, at(61)),
            None,
            "answers missed under a minute were said"
        );
        assert!(call.on, "answers missed under a minute ended the call");
        assert_eq!(
            call.answered(None, at(62)),
            Some(
                "calls-heard hasn't answered for a minute, so no call is taken to be on, \
                 and the VPN's pin starts no round of probes until it answers"
            ),
            "a minute unanswered didn't end the call, or didn't say the pin waits"
        );
        assert!(!call.on, "the call was said ended but kept");
        assert!(
            call.may_be_on(),
            "a call ended unanswered let the pin's rounds start"
        );
        assert_eq!(call.answered(None, at(64)), None, "no call ended twice");
        assert_eq!(
            call.answered(Some(false), at(65)),
            Some("calls-heard answers again with no call on, so the pin's rounds go again"),
            "the pin's rounds went again unsaid"
        );
        assert!(
            !call.may_be_on(),
            "an answer of no call kept the pin's rounds off"
        );
        assert_eq!(
            call.answered(Some(false), at(67)),
            None,
            "no call said twice"
        );

        // An answer starts the count over.
        assert!(
            call.answered(Some(true), at(66)).is_some(),
            "a call again wasn't said"
        );
        assert_eq!(
            call.answered(None, at(68)),
            None,
            "a missed answer was said"
        );
        assert_eq!(
            call.answered(Some(true), at(100)),
            None,
            "the same answer was said"
        );
        assert_eq!(
            call.answered(None, at(130)),
            None,
            "a minute counted across an answer ended the call"
        );
        assert!(call.on, "a call heard 30 s ago was ended");
    }

    const WINDOW: &str = "user.slice/user-1000.slice/user@1000.service/app.slice/pi-window.service";

    /// The step `sorted` takes to place a typed turn, with calls-heard's
    /// answer `heard` at `now`.
    fn placed(call: &mut Call, heard: Option<bool>, now: Instant) -> classes::Sets {
        let mut sets = classes::Sets::default();
        place_for_the_call(
            &mut sets,
            vec![WINDOW.into()],
            call,
            now,
            Answer::Said(heard),
        );
        sets
    }

    /// A folder of runtime folders for `name`'s test, emptied first.
    fn runtimes(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("shaper-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("a folder for the runtime folders");
        dir
    }

    /// An account's runtime folder under `dir`, `uid`, with `said` in its
    /// calls-heard if anything, and a PipeWire socket if `pipewire`.
    fn account(dir: &Path, uid: &str, said: Option<&str>, pipewire: bool) -> PathBuf {
        let account = dir.join(uid);
        fs::create_dir_all(&account).expect("an account's runtime folder");
        if let Some(said) = said {
            fs::write(account.join(HEARD), said).expect("calls-heard written");
        }
        if pipewire {
            fs::write(account.join("pipewire-0"), "").expect("a stand-in socket");
        }
        account
    }

    // Each account says on or off in a file only it writes, and the
    // shaper reads it rather than becoming the account to ask PipeWire
    // (shaper hears calls async's F1 and F3). Any account on means a call
    // is on, whatever another can't tell.
    #[test]
    fn a_call_on_in_any_account_is_heard() {
        let dir = runtimes("any-on");
        let now = SystemTime::now();
        assert_eq!(hear(&dir, now), Ok(false), "no accounts heard a call");
        account(&dir, "1000", Some("off\n"), true);
        assert_eq!(hear(&dir, now), Ok(false), "an account's off wasn't heard");
        account(&dir, "1001", None, false);
        assert_eq!(
            hear(&dir, now),
            Ok(false),
            "an account with no PipeWire was taken as unable to tell"
        );
        account(&dir, "1002", None, true);
        let unsure = hear(&dir, now);
        assert!(
            unsure
                .as_ref()
                .is_err_and(|why| why.contains("has PipeWire but no calls-heard")),
            "a PipeWire with no calls-heard beside it was taken as no call: {unsure:?}"
        );
        account(&dir, "1003", Some("on\n"), true);
        assert_eq!(
            hear(&dir, now),
            Ok(true),
            "a call on in one account wasn't heard past another that can't tell"
        );
        fs::create_dir_all(dir.join("shaper")).expect("a folder no account owns");
        assert_eq!(hear(&dir, now), Ok(true), "a folder no uid names was read");
        let _ = fs::remove_dir_all(&dir);
    }

    // A service's account, such as the greeter's, has a PipeWire but no
    // calls-heard, and nobody logged in means no call: neither leaves the
    // shaper unsure (calls heard by account round 1's F25 and F8).
    #[test]
    fn a_service_or_nobody_says_no_call() {
        let dir = runtimes("services");
        let now = SystemTime::now();
        account(&dir, "132", None, true);
        assert_eq!(
            hear(&dir, now),
            Ok(false),
            "a service's PipeWire left it unsure"
        );
        assert_eq!(
            hear(&dir.join("gone"), now),
            Ok(false),
            "no runtime folders at all was taken as unsure"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    // A follower that stopped leaves its last word behind, so a file older
    // than HEARD_STALE can't tell; nor can one saying anything else, or a
    // link in its place.
    #[test]
    fn a_stale_or_strange_calls_heard_can_t_tell() {
        let dir = runtimes("stale");
        let at = account(&dir, "1000", Some("on\n"), true);
        let now = SystemTime::now();
        assert_eq!(
            heard_in(&at, now),
            Some(Ok(true)),
            "a fresh on wasn't heard"
        );
        let later = now + HEARD_STALE + Duration::from_secs(1);
        let stale = heard_in(&at, later);
        assert!(
            stale
                .as_ref()
                .is_some_and(|h| h.as_ref().is_err_and(|w| w.contains("wasn't written"))),
            "a stale file was taken at its word: {stale:?}"
        );
        let behind = now - HEARD_STALE - Duration::from_secs(10);
        assert!(
            heard_in(&at, behind).is_some_and(|h| h.is_err()),
            "a file dated ahead was taken as fresh"
        );
        assert_eq!(
            stale.and_then(Result::err),
            heard_in(&at, later + Duration::from_secs(5)).and_then(Result::err),
            "a file left stale gave a new reason each read, so it'd be said each time"
        );
        fs::write(at.join(HEARD), "maybe\n").expect("written");
        assert!(
            heard_in(&at, now).is_some_and(|h| h.is_err()),
            "a file saying neither on nor off was taken as an answer"
        );
        fs::remove_file(at.join(HEARD)).expect("removed");
        let elsewhere = dir.join("elsewhere");
        fs::write(&elsewhere, "on\n").expect("a file saying on");
        std::os::unix::fs::symlink(&elsewhere, at.join(HEARD)).expect("a link");
        assert!(
            heard_in(&at, now).is_some_and(|h| h.is_err()),
            "a link in calls-heard's place was followed to a call"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    // The account owns the folder, so it can put a FIFO where the file
    // goes; opened and waited on, it would hold the root shaper's only
    // loop for good (calls heard by account round 1's F1 and F34).
    #[test]
    fn a_fifo_in_calls_heard_s_place_never_waits() {
        let dir = runtimes("fifo");
        let at = account(&dir, "1000", None, true);
        let made = Command::new("mkfifo")
            .arg(at.join(HEARD))
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "the FIFO wasn't made");
        let began = Instant::now();
        let heard = heard_in(&at, SystemTime::now());
        assert!(
            began.elapsed() < Duration::from_secs(1),
            "reading waited {:?} on a FIFO",
            began.elapsed()
        );
        assert!(
            heard
                .as_ref()
                .is_some_and(|h| h.as_ref().is_err_and(|w| w.contains("plain file"))),
            "a FIFO was taken at its word: {heard:?}"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    // It reads once each CALL_EVERY, and says why it can't tell once for
    // each reason, so the reason can't hide (shaper hears calls round 1's
    // F18).
    #[test]
    fn hearing_reads_each_while_and_keeps_why() {
        let start = Instant::now();
        let mut hearing = Hearing::default();
        assert_eq!(hearing.poll(start, || Ok(true)), Answer::Said(Some(true)));
        assert_eq!(
            hearing.poll(start + CALL_EVERY / 2, || unreachable!("read early")),
            Answer::Awaited,
            "calls-heard was read again before CALL_EVERY"
        );
        assert_eq!(
            hearing.poll(start + CALL_EVERY, || Err(
                "1000 wasn't written for 30s".into()
            )),
            Answer::Said(None),
            "a file that can't tell was taken as an answer"
        );
        assert_eq!(hearing.why.as_deref(), Some("1000 wasn't written for 30s"));
        assert_eq!(
            hearing.poll(start + CALL_EVERY * 2, || Ok(false)),
            Answer::Said(Some(false))
        );
        assert_eq!(hearing.why, None, "an answer kept a reason it couldn't");
    }

    // A call heard this step takes a typed turn out of the video tin this
    // step, not the next (model calls ahead round 2's F25).
    #[test]
    fn a_typed_turn_goes_as_best_effort_once_a_call_is_heard() {
        let start = Instant::now();
        let mut call = Call::default();
        let sets = placed(&mut call, Some(false), start);
        assert_eq!(
            sets.typed_video5,
            [WINDOW],
            "with no call on, a typed turn didn't go as video"
        );
        let sets = placed(&mut call, Some(true), start + CALL_EVERY);
        assert_eq!(
            sets.calling,
            classes::calling(true),
            "the call wasn't heard"
        );
        assert!(
            sets.typed_video5.is_empty(),
            "a typed turn went as video in the step a call was heard: {sets:?}"
        );
        assert_eq!(
            sets.typed5,
            [WINDOW],
            "during a call a typed turn left best effort"
        );
    }

    // calls-heard silent for a minute empties the calling set, but the call
    // may go on, so a typed turn stays out of its tin (model calls ahead
    // round 2's F29).
    #[test]
    fn a_call_gone_silent_still_keeps_a_typed_turn_out_of_video() {
        let start = Instant::now();
        let at = |s: u64| start + Duration::from_secs(s);
        let mut call = Call::default();
        placed(&mut call, Some(true), start);
        for s in (2..=60).step_by(2) {
            placed(&mut call, None, at(s));
        }
        let sets = placed(&mut call, None, at(62));
        assert!(
            sets.calling.is_empty(),
            "a minute's silence kept apps' UDP in the video tin"
        );
        assert!(
            sets.typed_video5.is_empty(),
            "a typed turn went as video while a call may be on: {sets:?}"
        );
        assert_eq!(
            sets.typed5,
            [WINDOW],
            "a typed turn left best effort while a call may be on"
        );
        let sets = placed(&mut call, Some(false), at(64));
        assert_eq!(
            sets.typed_video5,
            [WINDOW],
            "an answer of no call kept a typed turn out of video"
        );
    }

    // calls-heard that can't answer, with no call known, hasn't said no
    // call is on, so a typed turn goes as best effort until it answers, and
    // the journal says so once each way. As video meanwhile it would go
    // beside a call nothing sees for as long as calls-heard stays broken.
    // The VPN's pin still waits out a minute's silence of a call it knew.
    #[test]
    fn a_typed_turn_goes_as_best_effort_while_a_call_is_on_can_t_answer() {
        let start = Instant::now();
        let at = |s: u64| start + Duration::from_secs(s);
        let mut call = Call::default();
        let sets = placed(&mut call, None, start);
        assert!(
            sets.typed_video5.is_empty(),
            "a typed turn went as video though calls-heard couldn't answer: {sets:?}"
        );
        assert_eq!(
            sets.typed5,
            [WINDOW],
            "a typed turn left best effort while calls-heard couldn't answer"
        );
        let sets = placed(&mut call, Some(false), at(2));
        assert_eq!(
            sets.typed_video5,
            [WINDOW],
            "an answer of no call kept a typed turn out of video"
        );

        let mut call = Call::default();
        assert_eq!(
            call.answered(None, start),
            Some(
                "calls-heard can't answer, so a call may be on: typed turns go as best \
                 effort, and agents' downloads keep to their cap, until it answers"
            ),
            "calls-heard unanswered wasn't said"
        );
        assert_eq!(call.answered(None, at(2)), None, "no answer was said twice");
        assert_eq!(
            call.answered(None, at(90)),
            None,
            "a minute unanswered with no call known was said again"
        );
        assert!(
            !call.may_be_on(),
            "calls-heard unanswered with no call known held the pin's rounds"
        );
        assert_eq!(
            call.answered(Some(false), at(92)),
            Some("calls-heard answers again with no call on, so typed turns go as video again"),
            "an answer after none wasn't said"
        );
        assert_eq!(
            call.answered(Some(false), at(94)),
            None,
            "no call said twice"
        );
    }

    // The controller's holds land on a link only while it holds the
    // link's upload, each on its own lane.
    #[test]
    fn a_link_s_lanes_are_held_only_while_its_upload_is() {
        let shares = (0.6, 0.4);
        assert_eq!(held_shares((true, true, false), shares), shares);
        for (link_is, what) in [
            ((false, true, false), "a link the controller doesn't follow"),
            ((true, false, false), "an upload with no limit"),
            ((true, true, true), "a follower"),
        ] {
            assert_eq!(held_shares(link_is, shares), (1.0, 1.0), "{what} was held");
        }
    }

    // A trace says the holds the link's queues took, not the controller's
    // shares: agents' climbing back while they don't wait caps nothing.
    #[test]
    fn a_trace_says_agents_hold_only_while_their_lane_is_capped() {
        let split = |agents_most| lanes::Split {
            joel: 3_000.0,
            vpn: 6_000.0,
            agents: 3_000.0,
            agents_most,
            nodes: 0.0,
            unsent: false,
        };
        // Agents' cap is the floor's, not their share of their lane, so
        // the share the trace records can't be taken for the cap.
        assert_eq!(
            applied_held((0.6, 0.4), &split(Some(900.0))),
            trace::Held {
                vpn: 0.6,
                agents: 0.4,
                unsent: false,
            },
            "each share where it's taken, by name, and not the cap"
        );
        assert_eq!(
            applied_held((0.6, 0.4), &split(None)),
            trace::Held {
                vpn: 0.6,
                agents: 1.0,
                unsent: false,
            },
            "agents' share with their lane uncapped held nothing"
        );
        let refused = lanes::Split {
            unsent: true,
            ..split(Some(900.0))
        };
        assert!(
            applied_held((0.6, 0.4), &refused).unsent,
            "shares from a split tc refused weren't said unsent"
        );
        let (vpn, agents) = held_shares((true, false, false), (0.6, 0.4));
        assert_eq!(
            applied_held((vpn, agents), &split(Some(1_200.0))),
            trace::Held::WHOLE,
            "an upload with no limit holds neither"
        );
    }

    #[test]
    fn only_1_turns_every_download() {
        for (value, turns) in [
            (Some("1"), true),
            (Some("0"), false),
            (Some(""), false),
            (Some("true"), false),
            (None, false),
        ] {
            assert_eq!(
                turns_download(value),
                turns,
                "SHAPER_TURN_DOWNLOAD={value:?}"
            );
        }
    }

    // On 18 November the rate test's uploads over a second link to the
    // router crossed the connection without the first link's line hearing
    // of them, so its controller never cut.
    #[test]
    fn a_follower_s_sending_crosses_its_leader_s_line() {
        let sent = |kbit| oneway::Ours {
            sent: Some(kbit),
            ..oneway::Ours::default()
        };
        let mut seen = BTreeMap::from([
            ("eth1".to_owned(), sent(300)),
            ("eth2".to_owned(), sent(7_000)),
            ("wlan0".to_owned(), sent(50)),
        ]);
        let follows = BTreeMap::from([("eth2".to_owned(), "eth1".to_owned())]);
        seen.get_mut("eth2").expect("eth2").dropped = 400;
        crossing(&mut seen, &follows);
        assert_eq!(seen["eth1"].sent, Some(7_300), "{seen:?}");
        // TCP's resends are the machine's, so what the follower's CAKE
        // dropped is no router's either.
        assert_eq!(seen["eth1"].dropped, 400, "{seen:?}");
        assert_eq!(seen["eth2"].sent, Some(7_000), "a follower keeps its own");
        assert_eq!(
            seen["wlan0"].sent,
            Some(50),
            "a link nobody follows keeps its own"
        );
        let mut unread = seen.clone();
        unread.get_mut("eth1").expect("eth1").sent = Some(300);
        unread.get_mut("eth2").expect("eth2").sent = None;
        crossing(&mut unread, &follows);
        assert_eq!(unread["eth1"].sent, None, "a sum left the follower out");
        let mut unseen = seen;
        unseen.get_mut("eth1").expect("eth1").sent = Some(300);
        unseen.remove("eth2");
        crossing(&mut unseen, &follows);
        assert_eq!(unseen["eth1"].sent, None, "a sum left the follower out");
    }

    #[test]
    fn what_cake_sent_is_counted_between_good_reads() {
        let start = Instant::now();
        let read = |bytes, ms| Some((bytes, start + Duration::from_millis(ms)));
        // What was read before and now, and what CAKE sent between them:
        // 125,000 bytes is 1000 kbit over a second.
        let cases = [
            (None, read(125_000, 1_000), None),
            (read(0, 0), None, None),
            (read(0, 0), read(125_000, 1_000), Some(1_000)),
            // The last read of a second failed, so the count runs to the
            // one before it, over the time between them.
            (read(0, 0), read(100_000, 800), Some(1_000)),
            // Every read since failed: nothing new to tell.
            (read(125_000, 1_000), read(125_000, 1_000), None),
            // A read that worked with nothing sent: an idle second.
            (read(125_000, 1_000), read(125_000, 2_000), Some(0)),
            // CAKE was put in again and counts from nothing.
            (read(125_000, 1_000), read(5_000, 2_000), None),
        ];
        for (then, now, sent) in cases {
            assert_eq!(sent_kbit(then, now), sent, "{then:?} to {now:?}");
        }
    }

    #[test]
    fn a_follower_s_queue_is_its_leader_s_and_only_a_vpn_s_stays_the_vpn_s() {
        // Whether a queue stood, whether only a VPN's did and whether a
        // VPN's did beside the link's own: the leader's and the follower's,
        // and the first two as the leader reads them after.
        let cases = [
            ((false, false, false), (false, false, false), (false, false)),
            ((false, false, false), (true, true, true), (true, true)),
            ((false, false, false), (true, false, false), (true, false)),
            ((true, true, true), (false, false, false), (true, true)),
            ((true, true, true), (true, true, true), (true, true)),
            ((true, true, true), (true, false, false), (true, false)),
            ((true, false, false), (true, true, true), (true, false)),
            ((true, false, true), (false, false, false), (true, false)),
            ((true, false, true), (true, true, true), (true, false)),
        ];
        for (leader, follower, after) in cases {
            // Resends are the machine's, said to every link alike, so the
            // follower's never add to the leader's.
            let ours = |(queued, in_vpn, vpn_queued): (bool, bool, bool)| oneway::Ours {
                queued,
                in_vpn,
                vpn_queued,
                resent: 3,
                ..oneway::Ours::default()
            };
            let mut seen = BTreeMap::from([
                ("eth1".to_owned(), ours(leader)),
                ("eth2".to_owned(), ours(follower)),
            ]);
            let follows = BTreeMap::from([("eth2".to_owned(), "eth1".to_owned())]);
            crossing(&mut seen, &follows);
            let read = (seen["eth1"].queued, seen["eth1"].in_vpn);
            assert_eq!(read, after, "leader {leader:?}, follower {follower:?}");
            assert_eq!(
                seen["eth1"].vpn_queued,
                leader.2 || follower.2,
                "a VPN's queue on either: leader {leader:?}, follower {follower:?}"
            );
            assert_eq!(seen["eth1"].resent, 3, "the follower's resends added");
        }
    }

    /// A wired link's most, from its speed: 50 Mb/s up and 2 Gb/s down.
    const MOST: Held = Held {
        up: 50_000,
        down: 2_000_000,
    };

    fn asked(up: Option<u64>, down: Option<u64>) -> replay::Rates {
        replay::Rates { up, down }
    }

    // On 16 November the eero's own shaper, past ours, was home's narrow
    // point. Its ceiling holds the link from the shaper's first step, before
    // the controller has asked anything, and on a link it doesn't hold, as
    // well as over what it asks.
    #[test]
    fn a_network_s_ceiling_holds_whatever_the_controller_asks() {
        let most = Some(9_500);
        let cases = [
            (asked(None, None), true, asked(most, None), "before a step"),
            (
                asked(Some(11_000), Some(50_000)),
                true,
                asked(most, Some(50_000)),
                "over the ceiling",
            ),
            (
                asked(Some(8_000), None),
                true,
                asked(Some(8_000), None),
                "under it",
            ),
            (
                asked(Some(8_000), None),
                false,
                asked(most, None),
                "a link not held",
            ),
        ];
        for (rates, held, wanted, case) in cases {
            assert_eq!(led(rates, held, most), wanted, "{case}");
        }
        assert_eq!(
            led(asked(Some(8_000), None), false, None),
            asked(None, None),
            "nor one with no ceiling"
        );
    }

    fn reason(up: u64) -> why::Reason {
        why::Reason {
            up: Some(up),
            said: "Upload queued 30 ms.".to_owned(),
        }
    }

    /// The controller's judgement holding the upload at `up`.
    fn holds(up: u64) -> why::Judged {
        why::Judged::Holds(reason(up))
    }

    const NOTHING: why::Judged = why::Judged::Nothing;
    const WAITING: why::Judged = why::Judged::Waiting;

    // The controller asked past the shaper's most, which holds the upload
    // instead: the line names the rate held, and not the controller's
    // reason, which speaks of the rate it asked.
    #[test]
    fn a_spell_held_under_what_was_asked_says_the_rate_held_without_its_reason() {
        let spell = spell(
            "eth0",
            (false, false),
            asked(Some(60_000), None),
            MOST,
            &holds(60_000),
        );
        assert_eq!(spell.held, MOST);
        assert_eq!(
            spell.said.as_deref(),
            Some("eth0: held to 50.0 Mb/s up."),
            "{spell:?}"
        );
        assert!(spell.told, "a clamped spell wasn't told");
    }

    #[test]
    fn a_spell_is_said_once_as_it_begins_and_once_as_it_ends() {
        let holding = holds(9_000);
        let limited = asked(Some(9_000), None);
        let begun = spell("eth0", (false, false), limited, MOST, &holding);
        assert_eq!(
            begun.said.as_deref(),
            Some("eth0: held to 9.0 Mb/s up. Upload queued 30 ms."),
            "{begun:?}"
        );
        assert!(begun.told, "a spell said as it began wasn't told");
        let going = spell("eth0", (true, false), limited, MOST, &holding);
        assert_eq!(going.said, None, "a spell under way was said again");
        assert!(going.told, "a spell under way wasn't kept told");
        let none = asked(None, None);
        let ended = spell("eth0", (true, false), none, MOST, &holding);
        assert_eq!(ended.held, MOST, "no limit holds the whole link");
        assert!(!ended.told, "an ended spell was still told");
        assert_eq!(
            ended.said.as_deref(),
            Some("eth0: neither direction is held now, so the link's whole rate is kept")
        );
        let resting = spell("eth0", (false, false), none, MOST, &holding);
        assert_eq!(resting.said, None, "a link at rest was said to end a spell");
    }

    // A spell the controller began, its recorder then silent: a trial's
    // ceiling holds what the controller's reason no longer speaks of, so
    // the journal says so, and says the controller's reason again once the
    // recorder is heard.
    #[test]
    fn a_spell_says_when_a_ceiling_holds_it_alone_and_when_it_no_longer_does() {
        let ceiling = asked(Some(8_500), None);
        let quiet = spell("eth0", (true, false), ceiling, MOST, &NOTHING);
        assert_eq!(quiet.said, Some(why::ceiling("eth0", 8_500)));
        assert!(quiet.told && quiet.ceiling, "{quiet:?}");
        let still = spell("eth0", (true, true), ceiling, MOST, &NOTHING);
        assert_eq!(still.said, None, "a ceiling still holding was said again");
        assert!(still.ceiling, "a ceiling still holding alone was let go");
        let limited = asked(Some(9_000), None);
        let heard = spell("eth0", (true, true), limited, MOST, &holds(9_000));
        assert_eq!(
            heard.said.as_deref(),
            Some("eth0: held to 9.0 Mb/s up. Upload queued 30 ms."),
            "{heard:?}"
        );
        assert!(heard.told && !heard.ceiling, "{heard:?}");
    }

    // The controller's rate from before a silence holds the link while its
    // reason waits for a second heard since: no trial need be on, so no
    // ceiling is blamed, and the spell is told once the reason comes.
    #[test]
    fn a_rate_waiting_for_its_reason_says_nothing_new() {
        let stale = asked(Some(11_500), None);
        for state in [(false, false), (true, false), (true, true)] {
            let waiting = spell("eth0", state, stale, MOST, &WAITING);
            assert_eq!(waiting.said, None, "from {state:?}: {waiting:?}");
            assert_eq!(waiting.state(), state, "from {state:?}: {waiting:?}");
            assert_eq!(waiting.held.up, 11_500, "the rate from before let go");
        }
        let heard = spell("eth0", (false, false), stale, MOST, &holds(11_500));
        assert_eq!(
            heard.said.as_deref(),
            Some("eth0: held to 11.5 Mb/s up. Upload queued 30 ms.")
        );
    }

    #[test]
    fn a_spell_begun_under_a_silent_recorder_says_the_ceiling_holds_it() {
        let quiet = spell(
            "eth0",
            (false, false),
            asked(Some(8_500), None),
            MOST,
            &NOTHING,
        );
        assert_eq!(quiet.said, Some(why::ceiling("eth0", 8_500)));
    }

    // A ceiling past what the link can carry asks for a rate the shaper's
    // own most holds instead, which the ceiling isn't credited with.
    #[test]
    fn a_ceiling_held_under_what_it_asked_isn_t_credited() {
        let quiet = spell(
            "eth0",
            (false, false),
            asked(Some(60_000), None),
            MOST,
            &NOTHING,
        );
        assert_eq!(quiet.said.as_deref(), Some("eth0: held to 50.0 Mb/s up."));
    }

    #[test]
    fn a_spell_ended_from_a_ceiling_alone_says_so() {
        let ended = spell("eth0", (true, true), asked(None, None), MOST, &NOTHING);
        assert_eq!(
            ended.said.as_deref(),
            Some("eth0: neither direction is held now, so the link's whole rate is kept")
        );
        assert_eq!(ended.state(), (false, false), "{ended:?}");
    }

    // The journal's lines over a run of seconds, each second's state
    // carried into the next as `hold` carries it, so a state dropped
    // between seconds says a line each second.
    #[test]
    fn a_spell_s_lines_over_its_seconds_are_said_once_each() {
        let holding = holds(9_000);
        let limited = asked(Some(9_000), None);
        let ceiling = asked(Some(8_500), None);
        let seconds = [
            (limited, &holding),
            (limited, &WAITING),
            (limited, &holding),
            (ceiling, &NOTHING),
            (ceiling, &NOTHING),
            (ceiling, &WAITING),
            (ceiling, &NOTHING),
            (limited, &holding),
            (limited, &holding),
            (asked(None, None), &holding),
            (asked(None, None), &holding),
        ];
        let mut state = (false, false);
        let said: Vec<Option<String>> = seconds
            .iter()
            .map(|&(rates, why)| {
                let spell = spell("eth0", state, rates, MOST, why);
                state = spell.state();
                spell.said
            })
            .collect();
        let held = Some("eth0: held to 9.0 Mb/s up. Upload queued 30 ms.".to_owned());
        let ended = "eth0: neither direction is held now, so the link's whole rate is kept";
        let ended = Some(ended.to_owned());
        assert_eq!(
            said,
            vec![
                held.clone(),
                None,
                None,
                Some(why::ceiling("eth0", 8_500)),
                None,
                None,
                None,
                held,
                None,
                ended,
                None,
            ]
        );
    }

    #[test]
    fn a_rate_asked_under_the_floor_is_held_at_it() {
        let floor = asked(Some(10), Some(10));
        let spell = spell("eth0", (true, false), floor, MOST, &holds(10));
        assert_eq!(spell.held, FLOOR);
    }

    // Only a device that isn't there reads as having no queues; a tc that
    // failed any other way, as one killed partway answers, reads as
    // nothing known, so its queues are left as they are.
    #[test]
    fn only_a_missing_device_reads_as_no_queues() {
        let json = r#"[{"kind":"cake","handle":"2:"}]"#;
        assert_eq!(
            seen_queues(Ok(json.to_string())).as_deref(),
            Some(json),
            "a read that went"
        );
        let missing = r#"tc -j qdisc show dev shaper4: Cannot find device "shaper4""#;
        assert_eq!(
            seen_queues(Err(missing.to_string())).as_deref(),
            Some(""),
            "a device that isn't there"
        );
        assert_eq!(
            seen_queues(Err("tc -j qdisc show dev wg0: ".to_string())),
            None,
            "a tc killed partway"
        );
        assert_eq!(
            seen_queues(Err("tc: Cannot allocate memory (os error 12)".to_string())),
            None,
            "a tc that couldn't start"
        );
    }

    // A read of the routes that failed says nothing of the links, where an
    // empty one says there are none.
    #[test]
    fn a_failed_read_of_the_routes_names_no_links() {
        let killed = || Err::<String, _>("ip -6 -j route show default: ".to_string());
        assert!(
            routes_seen(Ok("[]".into()), killed()).is_err(),
            "IPv6's failed"
        );
        assert!(
            routes_seen(killed(), Ok("[]".into())).is_err(),
            "IPv4's failed"
        );
        assert_eq!(
            routes_seen(Ok("[]".into()), Ok("[]".into())).map(|u| u.len()),
            Ok(0),
            "none routed"
        );
    }

    // The spacing between rounds crosses a restart in seconds since the
    // epoch, so an instant read back from its seconds is the same instant
    // to within the second the seconds drop (pin round 5's F5 and F13).
    #[test]
    fn a_rounds_time_crosses_a_restart_in_the_epochs_seconds() {
        let then = Instant::now()
            .checked_sub(Duration::from_secs(300))
            .expect("the clock began five minutes ago");
        let at = epoch_of(then).expect("an instant past has its seconds");
        let back = instant_of(at).expect("seconds past give an instant");
        let off = back.max(then).duration_since(back.min(then));
        assert!(
            off <= Duration::from_secs(2),
            "the round's time came back {off:?} off"
        );
        let to_come = Instant::now()
            .checked_add(Duration::from_secs(60))
            .expect("a minute on");
        assert_eq!(epoch_of(to_come), None, "a time to come was given seconds");
        // A restart after the clock stepped back reads seconds to come.
        assert_eq!(
            instant_of(at + 600),
            None,
            "seconds to come were given an instant"
        );
    }

    // What a restart needs is kept whole, and a write that fails takes away
    // what was kept before, rather than leave it to come back as a pin that
    // may have let go (pin round 6's F2 and F4).
    #[test]
    fn the_pin_is_kept_whole_and_a_failed_write_takes_the_stale_one_away() {
        let state = std::env::temp_dir().join(format!("shaper-pin-{}", std::process::id()));
        fs::create_dir_all(&state).expect("the stand-in state folder couldn't be made");
        let mut pinner = Pinner::new(&state);
        pinner.pinning.network("eth1", "aa:bb");
        pinner.keep();
        let kept = fs::read_to_string(state.join("pin")).expect("nothing was kept");
        let back = pin::restored(&kept, &pinner.boot).expect("what was kept didn't read back");
        assert_eq!(
            back.on,
            Some(("eth1".to_owned(), "aa:bb".to_owned())),
            "what was kept isn't the network the pin is on"
        );
        // A folder where the new file goes makes the write fail.
        fs::create_dir_all(state.join("pin.new")).expect("the folder in the way couldn't be made");
        pinner.pinning.network("eth1", "cc:dd");
        pinner.keep();
        let left = state.join("pin").exists();
        fs::remove_dir_all(&state).expect("the stand-in state folder couldn't be removed");
        assert!(!left, "a write that failed left what was kept before");
    }

    // A restart's sweep waits for the routes, every VPN there and every
    // link the routes name, since any not taken up yet would go with it.
    #[test]
    fn a_sweep_waits_for_every_link_the_routes_name() {
        let order = ["eth0".to_string(), "wlan0".to_string()];
        let shaped = |names: &[&str]| -> BTreeMap<String, u8> {
            names.iter().map(|n| ((*n).to_string(), 0)).collect()
        };
        let both = shaped(&["eth0", "wlan0"]);
        assert!(
            may_sweep(true, Some(&order[..]), &both),
            "every link taken up"
        );
        assert!(
            !may_sweep(true, Some(&order[..]), &shaped(&["eth0"])),
            "a link whose read failed"
        );
        assert!(
            !may_sweep(false, Some(&order[..]), &both),
            "a VPN not taken up"
        );
        assert!(!may_sweep(true, None, &both), "the routes unread");
        assert!(
            !may_sweep(true, Some(&[][..]), &shaped(&[])),
            "no link taken up"
        );
    }

    // The VPNs move to the first routed link once it's taken up, stay on
    // theirs while it waits or the routes are unread, and leave a link
    // that's gone for another that serves (round 6's F66, F67 and F69).
    #[test]
    fn the_vpns_ride_the_first_link_taken_up_and_never_one_gone() {
        let shaped = |names: &[&str]| -> BTreeMap<String, u8> {
            names.iter().map(|n| ((*n).to_string(), 0)).collect()
        };
        let order =
            |names: &[&str]| -> Vec<String> { names.iter().map(|n| (*n).to_string()).collect() };
        let was = Some("wlan0".to_string());
        let both = shaped(&["eth0", "wlan0"]);
        let cases = [
            (
                Some(order(&["eth0", "wlan0"])),
                both.clone(),
                "eth0",
                "the first taken up",
            ),
            (
                Some(order(&["eth0", "wlan0"])),
                shaped(&["wlan0"]),
                "wlan0",
                "the first waiting, theirs still routed",
            ),
            (None, shaped(&["eth0"]), "wlan0", "the routes unread"),
            (
                Some(order(&["eth0", "usb0"])),
                shaped(&["wlan0", "usb0"]),
                "usb0",
                "theirs gone and the first waiting, another routed and shaped",
            ),
            (
                Some(order(&["eth0"])),
                shaped(&["wlan0"]),
                "wlan0",
                "theirs gone with nothing else shaped",
            ),
        ];
        for (order, shaped, rides, why) in cases {
            assert_eq!(
                primary_after(order.as_deref(), &shaped, was.clone()).as_deref(),
                Some(rides),
                "the VPNs rode the wrong link with {why}"
            );
        }
        assert_eq!(
            primary_after(Some(&order(&[])[..]), &shaped(&[]), None),
            None,
            "the VPNs were given a link with none routed or shaped"
        );
    }

    // A read's wait takes agents' rate from what their lane sent since the
    // read before, so a busy lane holding little still takes its assurance
    // ahead of the VPN (traces round 5's F2 and F3, round 4's F1).
    #[test]
    fn a_reads_wait_takes_agents_going_from_what_their_lane_sent() {
        let start = Instant::now();
        let holding = |agents_sent: u64| held::Holding {
            held: 12_600,
            before_the_vpn: 12_500,
            agents_sent,
            ..held::Holding::default()
        };
        let read =
            |agents_sent: u64, ms: u64| (holding(agents_sent), start + Duration::from_millis(ms));
        assert_eq!(
            ahead_of(None, read(1_000, 0), 10_000, 2_500),
            10_080,
            "with no read before, agents' 100 bytes took more than themselves"
        );
        assert_eq!(
            ahead_of(Some(read(1_000, 0)), read(63_500, 200), 10_000, 2_500),
            13_333,
            "agents sending 2.5 Mbit/s over 200 ms didn't take their assurance ahead of the VPN"
        );
        assert_eq!(
            ahead_of(Some(read(1_000, 0)), read(1_000, 200), 10_000, 2_500),
            10_080,
            "agents that sent nothing since the read before were taken for going"
        );
    }

    // The lanes on a link, turned, and our IFB, as the shaper leaves them.
    const LANED: &str = r#"[{"kind":"htb","handle":"1:","root":true},
        {"kind":"cake","handle":"2:","parent":"1:3"},
        {"kind":"fq_codel","handle":"4:","parent":"1:4"},
        {"kind":"cake","handle":"5:","parent":"1:5"},
        {"kind":"cake","handle":"6:","parent":"1:6"},
        {"kind":"ingress","handle":"ffff:","parent":"ffff:fff1"}]"#;
    const UNTURNED: &str = r#"[{"kind":"htb","handle":"1:","root":true},
        {"kind":"cake","handle":"2:","parent":"1:3"},
        {"kind":"fq_codel","handle":"4:","parent":"1:4"},
        {"kind":"cake","handle":"5:","parent":"1:5"},
        {"kind":"cake","handle":"6:","parent":"1:6"}]"#;
    const OUR_IFB: &str = r#"[{"kind":"htb","handle":"1:","root":true},
        {"kind":"fq_codel","handle":"10:","parent":"1:1"},
        {"kind":"cake","handle":"2:","parent":"1:20"},
        {"kind":"fq_codel","handle":"30:","parent":"1:30"},
        {"kind":"fq_codel","handle":"40:","parent":"1:40"}]"#;
    // An IFB from before agents' class, which holds no cap.
    const IFB_BEFORE_THE_CAP: &str = r#"[{"kind":"htb","handle":"1:","root":true},
        {"kind":"fq_codel","handle":"10:","parent":"1:1"},
        {"kind":"cake","handle":"2:","parent":"1:2"}]"#;
    const THE_KERNELS: &str = r#"[{"kind":"fq_codel","handle":"0:","root":true}]"#;

    #[test]
    fn a_call_s_hold_hears_only_the_download_of_its_own_link_and_stay() {
        let down = Down {
            link: "eth1".into(),
            network: "home".into(),
            kbit: 44_700.0,
            cut: true,
        };
        assert_eq!(
            room_heard(Some(&down), ("eth1", "home"), true),
            (Some(44_700.0), true),
            "its own link's cut download"
        );
        assert_eq!(
            room_heard(Some(&down), ("eth1", "home"), false),
            (Some(44_700.0), false),
            "a cut the controller doesn't apply to this link counted"
        );
        // The controller's own word on its hold, not that one lingers, is
        // what counts (shaper holds round 1's F7).
        let quiet = Down {
            link: "eth1".into(),
            network: "home".into(),
            kbit: 44_700.0,
            cut: false,
        };
        assert_eq!(
            room_heard(Some(&quiet), ("eth1", "home"), true),
            (Some(44_700.0), false),
            "a cut kept over a quiet download counted"
        );
        assert_eq!(
            room_heard(Some(&down), ("wlan0", "home"), true),
            (None, false),
            "another link's download was heard"
        );
        assert_eq!(
            room_heard(Some(&down), ("eth1", "office"), true),
            (None, false),
            "a stay not yet moved with the link spoke for the network it moved to"
        );
        assert_eq!(
            room_heard(None, ("eth1", "home"), true),
            (None, false),
            "nothing"
        );
    }

    // A link left with lanes from before the nodes' class is swept of
    // them, though install never adopts them (#7591 round 1's F7).
    #[test]
    fn the_sweep_takes_lanes_of_any_version() {
        let before_the_nodes = UNTURNED.replace(
            r#",
        {"kind":"cake","handle":"6:","parent":"1:6"}"#,
            "",
        );
        assert_ne!(
            before_the_nodes, UNTURNED,
            "the nodes' CAKE wasn't taken out"
        );
        assert!(swept(&before_the_nodes), "older lanes were left on a link");
        assert!(swept(LANED), "this version's lanes were left on a link");
        assert!(!swept(THE_KERNELS), "the kernel's own queue was swept");
    }

    // A read that failed changes nothing: install leaves the link, look
    // doesn't put its queues back, and its VPN isn't counted taken up
    // (round 5's F58 and F59).
    #[test]
    fn a_read_that_failed_leaves_the_queues_as_they_are() {
        assert_eq!(
            adopts(None),
            None,
            "install changed a link it couldn't read"
        );
        assert!(
            !queues_gone(None, false),
            "look put back queues it couldn't read"
        );
        assert!(
            !queues_gone(None, true),
            "look put back a straight link it couldn't read"
        );
        assert!(
            !vpn_taken_up(true, true, false),
            "a VPN whose queues couldn't be read let the sweep go"
        );
    }

    // A restart's queues are taken back; anything else is replaced.
    #[test]
    fn install_takes_back_only_lanes_beside_our_ifb() {
        let cases = [
            ((LANED, OUR_IFB), Some(true), "a restart's lanes and IFB"),
            (
                (UNTURNED, OUR_IFB),
                Some(true),
                "a restart's lanes unturned",
            ),
            ((THE_KERNELS, OUR_IFB), Some(false), "the kernel's queue"),
            ((LANED, THE_KERNELS), Some(false), "an IFB not ours"),
            (
                (LANED, IFB_BEFORE_THE_CAP),
                Some(false),
                "an IFB from before the cap",
            ),
        ];
        for (seen, adopted, why) in cases {
            assert_eq!(
                adopts(Some(seen)),
                adopted,
                "install chose wrongly for {why}"
            );
        }
    }

    // Look puts queues back once the lanes, the IFB or a needed turn are
    // gone, and leaves them while all are there.
    #[test]
    fn look_puts_back_only_queues_that_are_gone() {
        let cases = [
            ((LANED, OUR_IFB), false, false, "all there"),
            (
                (UNTURNED, OUR_IFB),
                true,
                false,
                "a straight download unturned",
            ),
            ((UNTURNED, OUR_IFB), false, true, "the turn gone"),
            ((THE_KERNELS, OUR_IFB), false, true, "the lanes gone"),
            ((LANED, THE_KERNELS), false, true, "the IFB's queues gone"),
            (
                (LANED, IFB_BEFORE_THE_CAP),
                false,
                true,
                "an IFB from before the cap",
            ),
        ];
        for (seen, straight, gone, why) in cases {
            assert_eq!(
                queues_gone(Some(seen), straight),
                gone,
                "look chose wrongly with {why}"
            );
        }
    }

    // A VPN holds a restart's sweep back while it's there and not taken
    // up, and never once it's gone.
    #[test]
    fn a_vpn_holds_the_sweep_only_while_its_there_and_not_taken_up() {
        assert!(
            vpn_taken_up(true, true, true),
            "a VPN whose queues were read"
        );
        assert!(
            vpn_taken_up(false, false, false),
            "a VPN gone held the sweep"
        );
        assert!(
            !vpn_taken_up(false, true, false),
            "a VPN there with no link to ride let the sweep go"
        );
    }

    // A command that fails is said on one line, its own lines joined, so
    // the journal reads it as one failure (round 6's F68).
    #[test]
    fn a_failed_command_is_said_on_one_line() {
        let script = |text: &str| vec!["sh".to_string(), "-c".to_string(), text.to_string()];
        assert_eq!(
            sh(&script("echo one >&2; echo two >&2; exit 1")),
            Err("sh -c echo one >&2; echo two >&2; exit 1: one two".to_string()),
            "a failed command's lines weren't joined after its words"
        );
        assert_eq!(
            sh(&script("echo fine")),
            Ok("fine\n".to_string()),
            "a command's answer wasn't given as it said it"
        );
    }

    // The house's ceiling and the network's own both hold a link, the
    // lower of the two, and either alone holds it by itself.
    #[test]
    fn the_lower_of_two_ceilings_holds() {
        assert_eq!(lower(Some(9_500), Some(4_500)), Some(4_500));
        assert_eq!(lower(Some(4_000), Some(4_500)), Some(4_000));
        assert_eq!(lower(None, Some(4_500)), Some(4_500), "the house's alone");
        assert_eq!(lower(Some(9_500), None), Some(9_500), "the network's alone");
        assert_eq!(lower(None, None), None);
    }

    // The trace says what the house heard and held only on a link of the
    // network it holds.
    #[test]
    fn a_link_s_trace_says_its_own_network_s_house_alone() {
        let house = HouseHolds::from([("00:00:5e:00:53:01".to_string(), (2_500, 4_500))]);
        let mut line = trace::Line::default();
        house_traced(&mut line, Some("00:00:5e:00:53:01"), &house);
        assert_eq!(
            (line.house_sent, line.house_most, line.ceiling),
            (Some(2_500), Some(4_500), Some(4_500)),
            "its network's house, whose hold is the second's ceiling"
        );
        let mut line = trace::Line {
            ceiling: Some(5_250),
            ..trace::Line::default()
        };
        house_traced(&mut line, Some("00:00:5e:00:53:01"), &house);
        assert_eq!(
            line.ceiling,
            Some(4_500),
            "the second's hold, under the steady ceiling the controller had"
        );
        let mut line = trace::Line {
            ceiling: Some(4_000),
            ..trace::Line::default()
        };
        house_traced(&mut line, Some("00:00:5e:00:53:01"), &house);
        assert_eq!(line.ceiling, Some(4_000), "a trial's lower ceiling kept");
        let mut line = trace::Line::default();
        house_traced(&mut line, Some("00:00:5e:00:53:02"), &house);
        assert_eq!(
            (line.house_sent, line.house_most, line.ceiling),
            (None, None, None),
            "another network's"
        );
        house_traced(&mut line, None, &house);
        assert_eq!(line.house_sent, None, "a link not shaped");
    }

    // A network's house holds its links only while the other machine has
    // said lately what it sends, and only from the address named.
    #[test]
    fn a_house_holds_only_while_its_other_machine_says_what_it_sends() {
        let mac: std::net::IpAddr = "192.0.2.7".parse().expect("an address");
        let houses = networks::Houses::from([(
            "00:00:5e:00:53:01".to_string(),
            networks::House {
                most: 7_000,
                from: vec![mac],
                key: None,
            },
        )]);
        let at = Instant::now();
        assert!(house_holds(&houses, None, at).is_empty(), "none heard");
        let ear = house::Ear::default();
        assert!(
            house_holds(&houses, Some(&ear), at).is_empty(),
            "nothing said"
        );
        ear.hear(mac, house::Report { bytes: 0, ms: 0 }, at);
        assert!(
            house_holds(&houses, Some(&ear), at).is_empty(),
            "one report says no rate"
        );
        ear.hear(
            mac,
            house::Report {
                bytes: 312_500,
                ms: 1_000,
            },
            at,
        );
        let held = house_holds(&houses, Some(&ear), at);
        assert_eq!(
            held.get("00:00:5e:00:53:01"),
            Some(&(2_500, 4_500)),
            "the Mac sending 2.5 Mb/s leaves 4.5 of 7"
        );
        let said = house_said(&held);
        assert!(said.contains("under 4500 kbit/s"), "{said}");
        let other: std::net::IpAddr = "192.0.2.8".parse().expect("an address");
        ear.hear(other, house::Report { bytes: 0, ms: 0 }, at);
        let report = house::Report {
            bytes: 1_000_000,
            ms: 1_000,
        };
        ear.hear(other, report, at);
        assert_eq!(
            house_holds(&houses, Some(&ear), at),
            held,
            "another address heard beside it holds nothing"
        );
        ear.hear(
            mac,
            house::Report {
                bytes: 1_312_500,
                ms: 2_000,
            },
            at,
        );
        assert_eq!(
            house_holds(&houses, Some(&ear), at).get("00:00:5e:00:53:01"),
            Some(&(8_000, 4_000)),
            "the Mac sending past the ceiling holds this one at the least, where a call fits"
        );
        let later = at + house::FRESH + Duration::from_secs(1);
        let quiet = house_holds(&houses, Some(&ear), later);
        assert!(quiet.is_empty(), "a report past its time holds nothing");
        assert!(
            house_said(&quiet).contains("holds nothing"),
            "{}",
            house_said(&quiet)
        );
    }

    // A keyed house naming no address holds by what its key's reports
    // said, from wherever they came, and an address's own word holds it
    // nothing, as no address is its.
    #[test]
    fn a_house_naming_no_address_holds_by_its_own_word() {
        let network = "00:00:5e:00:53:01".to_string();
        let houses = networks::Houses::from([(
            network.clone(),
            networks::House {
                most: 7_000,
                from: Vec::new(),
                key: Some("/etc/house.key".into()),
            },
        )]);
        let ear = house::Ear::default();
        let at = Instant::now();
        let report = |bytes, ms| house::Report { bytes, ms };
        let mac: std::net::IpAddr = "192.0.2.7".parse().expect("an address");
        ear.hear(mac, report(0, 0), at);
        ear.hear(mac, report(312_500, 1_000), at);
        assert!(
            house_holds(&houses, Some(&ear), at).is_empty(),
            "an address's own word held a house naming none"
        );
        let own = || house::Source::House(network.clone());
        ear.hear(own(), report(0, 0), at);
        ear.hear(own(), report(312_500, 1_000), at);
        assert_eq!(
            house_holds(&houses, Some(&ear), at).get(&network),
            Some(&(2_500, 4_500)),
            "the house's own word didn't hold it"
        );
    }

    // A house whose other machine moves to its cable is heard from either
    // address while each is fresh, and the one saying the most holds,
    // wherever it is in the list and however fresh, so a report saying
    // less from the other address never loosens the hold (house round 3).
    // One from the same address replaces what it said, forged or not:
    // unsigned, a report is only as good as the address it comes from
    // (house round 5).
    #[test]
    fn a_house_is_held_by_the_most_any_of_its_fresh_addresses_says() {
        let wifi: std::net::IpAddr = "192.0.2.7".parse().expect("an address");
        let cable: std::net::IpAddr = "192.0.2.8".parse().expect("an address");
        let houses = networks::Houses::from([(
            "00:00:5e:00:53:01".to_string(),
            networks::House {
                most: 7_000,
                from: vec![wifi, cable],
                key: None,
            },
        )]);
        let ear = house::Ear::default();
        let at = Instant::now();
        let report = |bytes, ms| house::Report { bytes, ms };
        ear.hear(wifi, report(0, 0), at);
        ear.hear(wifi, report(312_500, 1_000), at);
        let moved = at + Duration::from_secs(2);
        ear.hear(cable, report(312_500, 2_000), moved);
        assert_eq!(
            house_holds(&houses, Some(&ear), moved).get("00:00:5e:00:53:01"),
            Some(&(2_500, 4_500)),
            "the Wi-Fi's last rate didn't stand while the cable had said none"
        );
        let next = moved + Duration::from_secs(1);
        ear.hear(cable, report(437_500, 3_000), next);
        assert_eq!(
            house_holds(&houses, Some(&ear), next).get("00:00:5e:00:53:01"),
            Some(&(2_500, 4_500)),
            "a fresher address saying less loosened the hold"
        );
        let past = at + house::FRESH + Duration::from_secs(1);
        ear.hear(wifi, report(375_000, 4_000), past);
        assert_eq!(
            house_holds(&houses, Some(&ear), past).get("00:00:5e:00:53:01"),
            Some(&(1_000, 6_000)),
            "the cable, saying more and second in the list, didn't hold"
        );
        let quiet = past + house::FRESH + Duration::from_secs(1);
        assert_eq!(
            house_holds(&houses, Some(&ear), quiet).get("00:00:5e:00:53:01"),
            None,
            "a house held with neither address fresh"
        );
        // The cable's word, saying more, is stale now, so the Wi-Fi's holds.
        let stale = next + house::FRESH + Duration::from_secs(1);
        ear.hear(wifi, report(437_500, 5_000), stale);
        assert_eq!(
            house_holds(&houses, Some(&ear), stale).get("00:00:5e:00:53:01"),
            Some(&(500, 6_500)),
            "a stale address saying more held over a fresh one"
        );
    }

    #[test]
    fn status_says_the_cap_holds_only_once_it_bites() {
        let held = qdisc::Way::of(true, true);
        let unturned = qdisc::Way {
            turned: false,
            ..held
        };
        assert_eq!(
            cap_of(held, (true, true), None),
            (true, None),
            "a cap that holds"
        );
        assert_eq!(
            cap_of(held, (false, false), None),
            (true, None),
            "a cap was taken as failed for VPNs that ride another link"
        );
        assert_eq!(
            cap_of(unturned, (false, true), None),
            (false, Some(Uncapped::Failed)),
            "a cap whose turn failed was said to hold"
        );
        assert_eq!(
            cap_of(held, (true, false), None),
            (false, Some(Uncapped::Failed)),
            "a cap a VPN riding the link lacks was said to hold"
        );
        assert_eq!(
            cap_of(held.uncapped(), (false, true), Some(Uncapped::SwitchedOff)),
            (false, Some(Uncapped::SwitchedOff)),
            "a cap switched off"
        );
        assert_eq!(
            cap_of(held.uncapped(), (false, true), Some(Uncapped::NoCall)),
            (false, Some(Uncapped::NoCall)),
            "a cap off with no call on"
        );
        assert_eq!(
            cap_of(held, (false, true), Some(Uncapped::NoCall)),
            (true, Some(Uncapped::NoCall)),
            "a cap asked off that still holds was said to be off, or held for a call"
        );
    }

    // calls-heard that can't answer leaves the cap on, as before calls were
    // heard, so a call nothing hears still keeps agents' downloads off it:
    // never answering, gone silent, and silent past the minute that ends a
    // call for the pin (agents' cap round 2's F1 and F17), each said as
    // its own reason (F25), and kept as a number that reads back as it.
    #[test]
    fn the_cap_is_asked_while_a_call_may_be_on_and_off_without_one() {
        let start = Instant::now();
        let silent = start + CALL_EVERY * 3;
        let mut call = Call::default();
        for (heard, at, why) in [
            (None, start, Some(HeldFor::Unanswered)),
            (Some(false), start + CALL_EVERY, None),
            (Some(true), start + CALL_EVERY * 2, Some(HeldFor::Call)),
            (None, silent, Some(HeldFor::Call)),
            (None, silent + CALL_UNSURE, Some(HeldFor::Silent)),
            (
                Some(false),
                silent + CALL_UNSURE + CALL_EVERY,
                Some(HeldFor::Ending),
            ),
        ] {
            placed(&mut call, heard, at);
            assert_eq!(
                call.holds_for(at),
                why,
                "calls-heard said {heard:?} {:?} after the first read",
                at - start
            );
            // A said end's while is the one place they part: the cap waits
            // it out, and a typed turn goes as the answer says.
            assert_eq!(
                why.is_some_and(|why| why != HeldFor::Ending),
                call.may_be_on_for_typed(),
                "the cap and a typed turn took {heard:?} apart outside a said end"
            );
            let kept = why.map_or(NO_CALL, |why| why as u8);
            assert_eq!(HeldFor::of(kept), why, "{why:?} didn't read back");
        }
    }

    // A call at another machine of the house holds the cap as one here
    // does, said as a call over a call here that may only be on.
    #[test]
    fn a_call_elsewhere_in_the_house_holds_the_cap_as_a_call() {
        let start = Instant::now();
        let mut call = Call::default();
        placed(&mut call, Some(false), start);
        assert_eq!(
            [false, true].map(|elsewhere| asked_for(&call, elsewhere, start)),
            [None, Some(HeldFor::Call)],
            "a call elsewhere didn't hold the cap, or none held it"
        );
        let quiet = start + CALL_EVERY * 2;
        let silent = quiet + CALL_UNSURE;
        placed(&mut call, Some(true), start + CALL_EVERY);
        placed(&mut call, None, quiet);
        placed(&mut call, None, silent);
        assert_eq!(
            [false, true].map(|elsewhere| asked_for(&call, elsewhere, silent)),
            [Some(HeldFor::Silent), Some(HeldFor::Call)],
            "a call elsewhere was said as one here gone silent"
        );
    }

    // A step that hears the cap's reason change brings the look forward,
    // so the VPNs and the links move in the step the call is heard, and
    // one that hears the same reason leaves it; what the step kept is what
    // status and `cap_off` read (the cap's reason round 1's C). No other
    // test touches `CAP_HELD_FOR`, so the first step seeds it.
    #[test]
    fn a_step_brings_the_look_forward_only_as_the_cap_s_reason_changes() {
        let start = Instant::now();
        let mut call = Call::default();
        placed(&mut call, Some(false), start);
        held_anew(&call, false, start);
        let mut at = start;
        for (heard, elsewhere, anew, why) in [
            (None, false, false, None),
            (None, true, true, Some(HeldFor::Call)),
            (None, true, false, Some(HeldFor::Call)),
            (Some(true), false, false, Some(HeldFor::Call)),
            (Some(false), false, true, Some(HeldFor::Ending)),
        ] {
            at += CALL_EVERY;
            if let Some(on) = heard {
                placed(&mut call, Some(on), at);
            }
            assert_eq!(
                (held_anew(&call, elsewhere, at), held_for()),
                (anew, why),
                "a step hearing {heard:?}, a call elsewhere {elsewhere}"
            );
        }
    }

    // A said end holds the cap `CALL_ENDING` more, as a calls-heard started
    // afresh mid-call says no call until a recording has lasted, though
    // each read after says off again, while a typed turn and apps' marks go
    // as it says at once; a call back within the while keeps the cap with
    // no gap, and its own end holds a while from that end (agents' cap
    // round 1's F22 and F29, round 3's F2, F3 and F10).
    #[test]
    fn a_said_end_holds_the_cap_a_while_and_nothing_else() {
        let start = Instant::now();
        let ended = start + CALL_EVERY;
        let mut call = Call::default();
        placed(&mut call, Some(true), start);
        let sets = placed(&mut call, Some(false), ended);
        placed(&mut call, Some(false), ended + CALL_EVERY);
        let late = ended + CALL_ENDING;
        let before = |at: Instant| {
            at.checked_sub(Duration::from_millis(1))
                .expect("a while past a second")
        };
        let held = [ended + CALL_EVERY, before(late), late].map(|at| call.holds_for(at));
        assert_eq!(
            held,
            [Some(HeldFor::Ending), Some(HeldFor::Ending), None],
            "a said end let the cap go at once, or held it past its while"
        );
        assert!(
            sets.calling.is_empty(),
            "a said end kept a call's marks on apps' UDP"
        );
        assert!(
            !call.may_be_on_for_typed(),
            "a said end held typed turns as for a call"
        );
        assert_eq!(
            sets.typed_video5,
            [WINDOW],
            "a said end held a typed turn out of the video tin"
        );
        let back = ended + CALL_EVERY * 2;
        placed(&mut call, Some(true), back);
        assert_eq!(
            call.holds_for(back),
            Some(HeldFor::Call),
            "a call back within the while lost the cap"
        );
        let again = back + CALL_EVERY;
        placed(&mut call, Some(false), again);
        let after = again + CALL_ENDING;
        assert_eq!(
            [before(after), after].map(|at| call.holds_for(at)),
            [Some(HeldFor::Ending), None],
            "a second said end held from the first, or past its own while"
        );
    }

    // The switch file wins over a call, and no call takes the cap off, so
    // status and the journal give the reason the way was asked for.
    #[test]
    fn the_cap_is_asked_off_for_the_switch_first_and_else_for_no_call() {
        for (call, switched, off) in [
            (true, false, None),
            (true, true, Some(Uncapped::SwitchedOff)),
            (false, false, Some(Uncapped::NoCall)),
            (false, true, Some(Uncapped::SwitchedOff)),
        ] {
            assert_eq!(
                cap_off_for(call, switched),
                off,
                "a call that may be on {call}, the switch file there {switched}"
            );
        }
    }

    #[test]
    fn the_journal_says_a_refused_cap_once_and_each_turn_of_it() {
        let (off, capped) = (qdisc::Way::installed(false), qdisc::Way::of(true, true));
        let fallback = capped.uncapped();
        let refused = cap_lines(
            "eth1",
            (off, capped, fallback),
            Some("tc: no".to_owned()),
            None,
        );
        assert_eq!(refused.len(), 2, "a refused cap said {refused:?}");
        assert_eq!(refused[0], "tc: no", "tc's words weren't said first");
        assert!(
            refused[1].contains("the cap couldn't be put on"),
            "a refused cap said {:?}",
            refused[1]
        );
        let again = cap_lines("eth1", (fallback, capped, fallback), None, None);
        assert!(again.is_empty(), "a refusal in a row said {again:?}");
        let on = cap_lines("eth1", (off, capped, capped), None, None);
        assert!(
            on.len() == 1 && on[0].contains("held to"),
            "a cap put on said {on:?}"
        );
        let switched = qdisc::Way::of(true, false);
        let switched_off = Some(Uncapped::SwitchedOff);
        let lapsed = cap_lines("eth1", (capped, switched, switched), None, switched_off);
        assert!(
            lapsed.len() == 1 && lapsed[0].contains(UNCAPPED),
            "a cap switched off said {lapsed:?}"
        );
        let no_call = Some(Uncapped::NoCall);
        let ended = cap_lines("eth1", (capped, switched, switched), None, no_call);
        assert_eq!(
            ended,
            ["eth1: agents' downloads go uncapped while no call is on"],
            "a call's end said {ended:?}"
        );
    }
}
