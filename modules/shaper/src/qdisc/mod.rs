//! The queues the shaper puts on an uplink, as tc and ip commands.
//!
//! Each uplink's root is an HTB with two classes that never limit each
//! other: 1:1 for what the link reaches without the router, under
//! `fq_codel` at a rate no link reaches, and 1:2 for everything else, at
//! the rate the controller finds, with the lanes beneath it (lanes.rs).
//! HTB puts a packet whose priority names one of its classes there, so
//! nftables sends local traffic to 1:1 by priority, and leaves every other
//! packet's priority naming CAKE's handle and a tin, which HTB doesn't know
//! and passes to its filters, then to its default, Joel's lane.
//!
//! What arrives is turned round through an IFB, a device of the shaper's
//! own, so a second HTB and CAKE can queue it as if it were leaving. Before
//! it goes, ctinfo copies the connection's class from its conntrack mark to
//! the packet's mark, where the IFB's CAKE reads the tin and its filters
//! find local traffic and agents'. A packet's own mark is set only on the
//! way in, where nothing has marked it: on the way out, WARP and Tailscale
//! route by theirs.
//!
//! On the IFB, under the line's class, 1:2, Joel's class (`JOEL_DOWN`)
//! holds the CAKE, and agents' (`AGENTS_DOWN_CLASS`) is held to
//! `AGENTS_DOWN`, lent only what his leaves. While nothing limits the
//! download, what isn't agents' passes the CAKE by (`PASSING`), as `unturn`
//! says why. With the cap off, as it is while no call may be on or while
//! its switch is there (main.rs's `capped`), what arrives goes straight in
//! instead while nothing limits it, as it did before the cap (`Way`).

use serde_json::Value;

use crate::rate::{float, whole};

/// The conntrack mark's bits the shaper owns: the class, 1 to 4 in CAKE's
/// tin order (bulk, best effort, video, voice), and a bit for local
/// traffic. They sit clear of WARP's 0x100cf and Tailscale's 0xff0000.
pub const CLASS_MASK: u32 = 0x0700_0000;
pub const LOCAL_BIT: u32 = 0x0800_0000;
pub const OWN_MASK: u32 = CLASS_MASK | LOCAL_BIT;

/// The bit shaper.nft sets beside bulk on a node's tunnel. The upload's
/// own rule sends it to the nodes' class; on the download it keeps a
/// node's tunnel out of agents' class, so it's copied with the rest.
pub const NODE_BIT: u32 = 0x1000_0000;

/// What a turn copies from a connection's mark to each packet's.
const TURNED_MASK: u32 = OWN_MASK | NODE_BIT;

/// A rate no link reaches, so HTB never holds either class back.
const UNLIMITED: &str = "100gbit";

/// What agents may bring in while a call may be on, in kbit/s, together on
/// every connection and inside every VPN: 100 MB a minute. Outside a call
/// it holds nothing, by the steward's ruling of 15 December (main.rs's
/// `capped`). Joel's own words are "we need to
/// protect my home uplink" (20:47 EST, 2 December 2026). The figure is the
/// bar his steward set from them, and holding it on what agents receive,
/// not only on what they send, is the steward's ruling. Agents' is what
/// the shaper sends as bulk (shaper.nft): jobs, background work, Nix's
/// builds and downloads, sessions' turns nobody typed, and machines. A
/// node's tunnel keeps its own class, since held low on 29 November it
/// timed out every cloud run, and nothing of Joel's is held by it.
pub const AGENTS_DOWN: u64 = 13_333;

/// The policer every IFB's agents' class shares, by its index, so what
/// agents bring in on every link and inside every VPN is held to
/// `AGENTS_DOWN` together; each class's own ceiling queues it smoothly
/// when only one is busy, and the policer drops what two busy at once
/// bring in past it. Its burst is a third of a second at the cap, and a
/// packet merged by GRO, up to 256 KB, still fits.
const AGENTS_POLICER: u32 = 1300;
const AGENTS_BURST: &str = "512k";
const AGENTS_MTU: &str = "256k";

/// The IFB's classes under its root: the line, Joel's beneath it with the
/// CAKE, agents' beside his, and the class what nothing limits passes
/// through, beside the line, so the line's rate never holds it.
const LINE: &str = "1:2";
const JOEL_DOWN: &str = "1:20";
pub const AGENTS_DOWN_CLASS: &str = "1:30";
const PASSING: &str = "1:40";

/// The IFB's filters, in the order they're asked: local traffic, then
/// agents', then what passes, so neither of the first two passes.
const CAP_PRIO: u32 = 2;
const PASS_PRIO: u32 = 3;

/// What agents' class is assured under a limit, as a share of the line: a
/// sixteenth, what CAKE's bulk tin kept of a limited download before the
/// cap, so a limit holds agents no lower than it did, short of the cap.
const AGENTS_ASSURED_SHARE: u64 = 16;

/// The least any download class is given, in kbit/s, so HTB never holds
/// one at nothing.
const LEAST_DOWN: u64 = 64;

/// The IFB that queues what one uplink receives, named by the uplink's
/// index in hex, since a name is at most 15 bytes and a link's can be
/// longer: "shaper" and eight hex digits fit any index.
pub fn ifb(index: u32) -> String {
    format!("shaper{index:x}")
}

fn cmd(words: &str) -> Vec<String> {
    words.split_whitespace().map(str::to_string).collect()
}

/// The root HTB, sending what nothing else claims to `default`, and its
/// class for local traffic.
fn htb(dev: &str, default: u32) -> Vec<Vec<String>> {
    vec![
        cmd(&format!(
            "tc qdisc replace dev {dev} root handle 1: htb default {default}"
        )),
        cmd(&format!(
            "tc class replace dev {dev} parent 1: classid 1:1 htb rate {UNLIMITED} quantum 60000"
        )),
        cmd(&format!(
            "tc qdisc replace dev {dev} parent 1:1 handle 10: fq_codel"
        )),
    ]
}

fn ingress_cake(kbit: u64) -> String {
    format!("cake bandwidth {kbit}kbit diffserv4 nat ingress fwmark {CLASS_MASK:#x}")
}

/// Everything an uplink needs, from nothing or from a half-made set, but
/// the turn of what arrives to the IFB, which `turn` adds: every command
/// replaces rather than adds, so it can be run again. The upload's rate is
/// `up`, split between its lanes as `lanes` says. HTB can't change the
/// class it sends what nothing claims to, so a root HTB from before the
/// lanes is taken away first, by whoever calls this.
pub fn install(
    link: &str,
    ifb: &str,
    (up, lanes): (u64, &crate::lanes::Split),
    down: u64,
) -> Vec<Vec<String>> {
    let mut all = htb(link, 3);
    all.extend(crate::lanes::tree(link, up, lanes));
    all.push(cmd(&format!("ip link add {ifb} type ifb")));
    all.push(cmd(&format!("ip link set {ifb} up")));
    // HTB reads its default in hex, as it does every class's minor.
    all.extend(htb(ifb, 20));
    all.push(cmd(&format!(
        "tc filter replace dev {ifb} parent 1: protocol all prio 1 \
         handle {LOCAL_BIT:#x}/{LOCAL_BIT:#x} fw classid 1:1"
    )));
    all.extend(down_tree(ifb, &ingress_cake(down), down));
    all
}

/// The line's class on an IFB at `kbit`, and Joel's and agents' under it,
/// as tc commands that `verb` each: replace or change. Joel's comes first
/// in borrowing and is assured all but agents' part, a sixteenth of what
/// they may take, which is `AGENTS_DOWN` or the line, whichever is less.
fn down_classes(verb: &str, ifb: &str, kbit: u64) -> Vec<Vec<String>> {
    let line = kbit.max(LEAST_DOWN);
    let most = AGENTS_DOWN.min(line);
    let assured = (line / AGENTS_ASSURED_SHARE).clamp(LEAST_DOWN, most);
    let joel = line.saturating_sub(assured).max(LEAST_DOWN);
    let class = |parent: &str, id: &str, (rate, ceil): (u64, u64), prio: u8| {
        cmd(&format!(
            "tc class {verb} dev {ifb} parent {parent} classid {id} htb \
             rate {rate}kbit ceil {ceil}kbit prio {prio} quantum 60000"
        ))
    };
    vec![
        class("1:", LINE, (line, line), 0),
        class(LINE, JOEL_DOWN, (joel, line), 0),
        class(LINE, AGENTS_DOWN_CLASS, (assured, most), 1),
    ]
}

/// An IFB's classes and queues under its root HTB, at `kbit`, with `cake`
/// in Joel's class, but none of its filters.
fn down_tree(ifb: &str, cake: &str, kbit: u64) -> Vec<Vec<String>> {
    let mut all = down_classes("replace", ifb, kbit);
    all.push(cmd(&format!(
        "tc qdisc replace dev {ifb} parent {JOEL_DOWN} handle 2: {cake}"
    )));
    all.push(cmd(&format!(
        "tc qdisc replace dev {ifb} parent {AGENTS_DOWN_CLASS} handle 30: fq_codel"
    )));
    all.push(cmd(&format!(
        "tc class replace dev {ifb} parent 1: classid {PASSING} htb rate {UNLIMITED} \
         quantum 60000"
    )));
    all.push(cmd(&format!(
        "tc qdisc replace dev {ifb} parent {PASSING} handle 40: fq_codel"
    )));
    all
}

/// Turns what a link or a VPN receives round through its IFB, the class
/// copied from the connection to the packet on the way.
pub fn turn(dev: &str, ifb: &str) -> Vec<Vec<String>> {
    vec![
        cmd(&format!("tc qdisc replace dev {dev} handle ffff: ingress")),
        cmd(&format!(
            "tc filter replace dev {dev} parent ffff: protocol all prio 1 matchall \
             action ctinfo cpmark {TURNED_MASK:#x} pipe action mirred egress redirect dev {ifb}"
        )),
    ]
}

/// How what a link or a VPN receives goes: through its IFB or straight in,
/// and on the IFB whether what isn't agents' passes the CAKE by and
/// whether agents' are held to `AGENTS_DOWN`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Way {
    pub turned: bool,
    pub passing: bool,
    pub capped: bool,
}

impl Way {
    /// The way of a download that goes `straight` while nothing limits it,
    /// with agents' cap holding unless switched off, `capped`. While it
    /// holds, what arrives is always turned, since agents' can only be held
    /// on the IFB, and what isn't agents' passes the CAKE by while nothing
    /// limits it. Switched off, it goes as it did before the cap: straight
    /// in while nothing limits it.
    pub fn of(straight: bool, capped: bool) -> Self {
        Self {
            turned: capped || !straight,
            passing: capped && straight,
            capped,
        }
    }

    /// As `install` or `vpn_ingress` leave it, turned or not, with neither
    /// filter.
    pub fn installed(turned: bool) -> Self {
        Self {
            turned,
            passing: false,
            capped: false,
        }
    }

    /// Whether agents' cap holds what arrives: its filter stands on an IFB
    /// what arrives is turned to, since on one it isn't turned to the
    /// filter stops nothing.
    pub fn holds_cap(self) -> bool {
        self.capped && self.turned
    }

    /// This way with agents' cap off: what goes straight in while nothing
    /// limits it does again, and the rest goes through the CAKE alone.
    pub fn uncapped(self) -> Self {
        Self::of(self.straight(), false)
    }

    /// Whether what arrives goes as it does while nothing limits it:
    /// straight in, or past the CAKE on the IFB.
    pub fn straight(self) -> bool {
        self.passing || !self.turned
    }
}

/// What takes what `dev` receives through `ifb` from the way it `was` to
/// the way it goes `now`, as tc commands, in an order that never sends
/// what nothing limits through the CAKE: what passes is let pass before
/// the turn, and stops passing only once the turn has gone. Each filter
/// replaces, so one that took before a later move failed takes again;
/// the passing one is `basic` rather than matchall, which refuses to
/// replace its one filter. The turn comes last of all that's put on.
/// The commands come a step at a time, each with the way it leaves once
/// all of its commands took, so a move that fails part way is known to
/// have left what arrives where the last whole step put it.
pub fn steps(dev: &str, ifb: &str, was: Way, now: Way) -> Vec<(Way, Vec<Vec<String>>)> {
    let mut all: Vec<(Way, Vec<Vec<String>>)> = Vec::new();
    let mut at = was;
    if now.passing && !was.passing {
        at.passing = true;
        let pass = cmd(&format!(
            "tc filter replace dev {ifb} parent 1: protocol all prio {PASS_PRIO} handle 1 \
             basic classid {PASSING}"
        ));
        all.push((at, vec![pass]));
    }
    if now.capped && !was.capped {
        at.capped = true;
        all.push((at, cap(ifb)));
    }
    if now.turned && !was.turned {
        at.turned = true;
        all.push((at, turn(dev, ifb)));
    }
    if !now.turned && was.turned {
        at.turned = false;
        all.push((at, vec![unturn(dev)]));
    }
    if !now.capped && was.capped {
        at.capped = false;
        all.push((at, vec![unfilter(ifb, CAP_PRIO)]));
    }
    if !now.passing && was.passing {
        at.passing = false;
        all.push((at, vec![unfilter(ifb, PASS_PRIO)]));
    }
    all
}

/// Sends agents' traffic on `ifb`, bulk but not a node's tunnel nor local,
/// to their class, through the policer every IFB's agents share.
fn cap(ifb: &str) -> Vec<Vec<String>> {
    let bulk = 0x0100_0000_u32;
    let mask = TURNED_MASK;
    vec![
        cmd(&format!(
            "tc actions replace action police rate {AGENTS_DOWN}kbit burst {AGENTS_BURST} \
             mtu {AGENTS_MTU} conform-exceed drop/ok index {AGENTS_POLICER}"
        )),
        cmd(&format!(
            "tc filter replace dev {ifb} parent 1: protocol all prio {CAP_PRIO} \
             handle {bulk:#x}/{mask:#x} fw classid {AGENTS_DOWN_CLASS} \
             action police index {AGENTS_POLICER}"
        )),
    ]
}

/// Takes the filters of one priority off an IFB's root.
fn unfilter(ifb: &str, prio: u32) -> Vec<String> {
    cmd(&format!("tc filter del dev {ifb} parent 1: prio {prio}"))
}

/// Takes agents' and the passing filters off an IFB whose way isn't
/// known, as a restart leaves one: either may be there or not.
pub fn unfiltered(ifb: &str) -> Vec<Vec<String>> {
    vec![unfilter(ifb, CAP_PRIO), unfilter(ifb, PASS_PRIO)]
}

/// Lets what a link or a VPN receives go straight in, past its IFB, while
/// nothing limits the download. CAKE there shapes nothing at a rate the
/// connection never reaches, yet it drops: under a full connection, a call
/// sorted best effort lost 4,213 of its 5,200 packets coming down through
/// a CAKE at 2 Gbit/s, on a connection carrying 90 Mbit/s, and none with
/// the shaper stopped. So while agents' cap holds, what isn't agents'
/// passes that CAKE by instead (`PASSING`), and with it switched off, what
/// arrives goes straight in. The IFB stays, so a limit puts the turn back
/// alone.
pub fn unturn(dev: &str) -> Vec<String> {
    cmd(&format!("tc qdisc del dev {dev} ingress"))
}

/// The most a VPN adds to each packet it carries: an outer IPv6 and UDP
/// header with MASQUE's framing and tag, or `WireGuard`'s, about 80 bytes.
/// CAKE on a VPN counts it, so the VPN is held to what its packets cost
/// the connection, however small they are. Counted as a share of the rate
/// instead, small packets, where it's most, would overrun the connection,
/// and the queue would form again in its CAKE, where the VPN is one flow.
const VPN_OVERHEAD: u32 = 80;

/// What a VPN may send and bring in, as a share of the connection it
/// rides. On the connection a VPN is one flow, in one tin, so its queue
/// has to form inside it, where its packets can still be told apart. CAKE's
/// diffserv4 keeps bulk at least a sixteenth of the connection, so with
/// bulk outside the VPN, as a build's upload to a builder is, a VPN held
/// any closer than that fills the connection's queue too, and every flow
/// inside it loses packets alike: Joel's upload got a thirty-third of the
/// line beside 32 jobs uploads that way. Under it, by a twentieth for what
/// goes round the VPN.
pub const VPN_SHARE: f64 = 0.95 * 15.0 / 16.0;

/// A VPN's rate, in kbit/s, against the connection's.
pub fn vpn_rate(link_kbit: u64) -> u64 {
    whole(float(link_kbit) * VPN_SHARE)
}

/// A VPN's queue: CAKE alone at its root, under the same handle as a
/// connection's, so the priority nftables gives a packet names its tin there
/// too. A VPN reaches nothing local, so it needs no HTB.
pub fn vpn(dev: &str, kbit: u64) -> Vec<String> {
    cmd(&format!(
        "tc qdisc replace dev {dev} root handle 2: \
         cake bandwidth {kbit}kbit diffserv4 ack-filter overhead {VPN_OVERHEAD}"
    ))
}

fn vpn_ingress_cake(kbit: u64) -> String {
    format!("{} overhead {VPN_OVERHEAD}", ingress_cake(kbit))
}

/// What a VPN brings in, turned round through an IFB of its own to a CAKE
/// sorted by the same classes, beside agents' class, as a connection's
/// is. The connection's IFB sees a VPN as one flow of the VPN's daemon, so
/// there a model's reply inside it waits behind a git fetch inside it;
/// held a little under the connection's rate here, the VPN's queue forms
/// where its connections can be told apart. A VPN reaches nothing local,
/// so it needs no local class. Every command replaces rather than adds,
/// but for the IFB's, which says it exists when run again; a root from
/// before this layout is taken away first, by whoever calls this. The
/// turn to it is the way's (`steps`).
pub fn vpn_ingress(ifb: &str, kbit: u64) -> Vec<Vec<String>> {
    let mut all = vec![
        cmd(&format!("ip link add {ifb} type ifb")),
        cmd(&format!("ip link set {ifb} up")),
        cmd(&format!(
            "tc qdisc replace dev {ifb} root handle 1: htb default 20"
        )),
    ];
    all.extend(down_tree(ifb, &vpn_ingress_cake(kbit), kbit));
    all
}

/// A new rate for what a VPN brings in.
pub fn vpn_ingress_change(ifb: &str, kbit: u64) -> Vec<Vec<String>> {
    let mut all = down_classes("change", ifb, kbit);
    all.push(cmd(&format!(
        "tc qdisc change dev {ifb} parent {JOEL_DOWN} handle 2: {}",
        vpn_ingress_cake(kbit)
    )));
    all
}

/// Whether a VPN's root is the shaper's CAKE.
pub fn vpn_ours(json: &str) -> bool {
    let Ok(Value::Array(all)) = serde_json::from_str::<Value>(json) else {
        return false;
    };
    all.iter()
        .any(|q| q["kind"] == "cake" && q["root"] == true && q["handle"] == "2:")
}

/// A new rate for the download's classes and its CAKE, on the IFB;
/// lanes.rs changes the upload's.
pub fn change_down(ifb: &str, kbit: u64) -> Vec<Vec<String>> {
    let mut all = down_classes("change", ifb, kbit);
    all.push(cmd(&format!(
        "tc qdisc change dev {ifb} parent {JOEL_DOWN} handle 2: {}",
        ingress_cake(kbit)
    )));
    all
}

/// Takes an uplink's queues away, leaving the kernel's default.
pub fn remove(link: &str, ifb: &str) -> Vec<Vec<String>> {
    vec![
        cmd(&format!("tc qdisc del dev {link} root")),
        cmd(&format!("tc qdisc del dev {link} ingress")),
        cmd(&format!("ip link del {ifb}")),
    ]
}

/// Takes away the policer every IFB's agents' class shares (`cap`), for
/// when the shaper stops: a tc action outlives the filters bound to it, so
/// with every IFB gone it would stay, holding nothing, until the machine
/// boots.
pub fn unpolice() -> Vec<String> {
    cmd(&format!(
        "tc actions delete action police index {AGENTS_POLICER}"
    ))
}

/// Whether a link's IFB's queues, from `tc -j qdisc show dev`, are this
/// version's: its HTB at the root with the local class, and the download's
/// classes' queues (`down_tree`). An IFB from before agents' class, its
/// CAKE under 1:2, is made afresh. A link's are its lanes
/// (`lanes::laned`).
pub fn ours(json: &str) -> bool {
    down_tree_in(json, true)
}

/// Whether a VPN's IFB's queues are this version's, as `ours`, but for
/// the local class, which a VPN's hasn't.
pub fn vpn_back_ours(json: &str) -> bool {
    down_tree_in(json, false)
}

fn down_tree_in(json: &str, local: bool) -> bool {
    let Ok(Value::Array(all)) = serde_json::from_str::<Value>(json) else {
        return false;
    };
    let has = |kind: &str, parent: &str| {
        all.iter()
            .any(|q| q["kind"] == kind && q["parent"] == parent)
    };
    all.iter()
        .any(|q| q["kind"] == "htb" && q["root"] == true && q["handle"] == "1:")
        && has("cake", JOEL_DOWN)
        && has("fq_codel", AGENTS_DOWN_CLASS)
        && has("fq_codel", PASSING)
        && (!local || has("fq_codel", "1:1"))
}

/// Whether a link's ingress turns its traffic to the IFB.
pub fn turned(json: &str) -> bool {
    let Ok(Value::Array(all)) = serde_json::from_str::<Value>(json) else {
        return false;
    };
    all.iter().any(|q| q["kind"] == "ingress")
}

/// One tin's counts, from CAKE's statistics.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tin {
    pub packets: u64,
    pub bytes: u64,
    pub backlog: u64,
    pub drops: u64,
    pub marks: u64,
    pub average_us: u64,
    pub peak_us: u64,
    /// Flows with something held.
    pub flows: u32,
}

impl Tin {
    /// Takes another CAKE's tin in: agents' bulk, beside Joel's.
    fn add(&mut self, other: &Self) {
        self.packets += other.packets;
        self.bytes += other.bytes;
        self.backlog += other.backlog;
        self.drops += other.drops;
        self.marks += other.marks;
        self.average_us = self.average_us.max(other.average_us);
        self.peak_us = self.peak_us.max(other.peak_us);
        self.flows += other.flows;
    }
}

fn tins_of(cake: &Value) -> Vec<Tin> {
    let n = |t: &Value, key: &str| t[key].as_u64().unwrap_or(0);
    cake["tins"]
        .as_array()
        .map(|tins| {
            tins.iter()
                .map(|t| Tin {
                    packets: n(t, "sent_packets"),
                    bytes: n(t, "sent_bytes"),
                    backlog: n(t, "backlog_bytes"),
                    drops: n(t, "drops"),
                    marks: n(t, "ecn_mark"),
                    average_us: n(t, "avg_delay_us"),
                    peak_us: n(t, "peak_delay_us"),
                    flows: u32::try_from(n(t, "sparse_flows") + n(t, "bulk_flows"))
                        .unwrap_or(u32::MAX),
                })
                .collect()
        })
        .unwrap_or_default()
}

/// What an `fq_codel` has counted, as one tin: it times nothing it holds.
fn tin_of_fq_codel(queue: &Value) -> Tin {
    let n = |key: &str| queue[key].as_u64().unwrap_or(0);
    Tin {
        packets: n("packets"),
        bytes: n("bytes"),
        backlog: n("backlog"),
        drops: n("drops"),
        marks: n("ecn_mark"),
        average_us: 0,
        peak_us: 0,
        flows: u32::try_from(n("new_flows_len") + n("old_flows_len")).unwrap_or(u32::MAX),
    }
}

/// The tins of the CAKE in `tc -s -j qdisc show dev`, in its order: on a
/// link, Joel's, handle 2:, with agents' one tin taken into its bulk, and
/// on an IFB, agents' class's `fq_codel` taken in too. The nodes' CAKE is
/// left out: what their tunnels hold is no wait of agents', whose share
/// the split sizes from that bulk, since the nodes have a floor of their
/// own (`node_queue`).
pub fn tins(json: &str) -> Vec<Tin> {
    let Ok(Value::Array(all)) = serde_json::from_str::<Value>(json) else {
        return Vec::new();
    };
    tins_in(&all)
}

pub fn tins_in(all: &[Value]) -> Vec<Tin> {
    let cakes: Vec<&Value> = all.iter().filter(|q| q["kind"] == "cake").collect();
    let Some(main) = cakes
        .iter()
        .position(|q| q["handle"] == "2:")
        .or((!cakes.is_empty()).then_some(0))
    else {
        return Vec::new();
    };
    let mut tins = tins_of(cakes[main]);
    let others = cakes
        .iter()
        .enumerate()
        .filter(|(i, q)| *i != main && q["parent"] != crate::lanes::NODE_CLASS);
    for (_, other) in others {
        if let (Some(bulk), Some(theirs)) = (tins.first_mut(), tins_of(other).first()) {
            bulk.add(theirs);
        }
    }
    let agents = all
        .iter()
        .filter(|q| q["kind"] == "fq_codel" && q["parent"] == AGENTS_DOWN_CLASS);
    for queue in agents {
        if let Some(bulk) = tins.first_mut() {
            bulk.add(&tin_of_fq_codel(queue));
        }
    }
    tins
}

/// Where real-time traffic goes: an app's calls, everything Tuple's daemon
/// sends and, while no call may be on, a typed turn's model calls, in
/// CAKE's tin order (bulk, best effort, video, voice).
const VIDEO: usize = 2;

/// What each of CAKE's four tins sent a second, in kbit/s, in diffserv4's
/// order: each class's share of what a device sends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Tins {
    pub bulk: u64,
    pub best: u64,
    pub video: u64,
    pub voice: u64,
}

/// Follows what CAKE's tins have sent, for each tin's rate over the last
/// second or more: a step comes every 200 ms, too short to read a rate by.
#[derive(Debug, Default)]
pub struct TinRates {
    then: Option<(Vec<u64>, f64)>,
    kbit: Option<Tins>,
}

impl TinRates {
    /// Takes the bytes each tin has sent, `sent`, at `at` seconds.
    pub fn take(&mut self, sent: Vec<u64>, at: f64) {
        if sent.len() != 4 {
            *self = Self::default();
            return;
        }
        let Some((was, then)) = &self.then else {
            self.then = Some((sent, at));
            return;
        };
        let seconds = at - then;
        if seconds < 1.0 {
            return;
        }
        // A CAKE made again counts from nothing, so what it sent since
        // reads as nothing for that second rather than a rate past u64.
        let kbit = |tin: usize| {
            let bits = float(sent[tin].saturating_sub(was[tin]) * 8);
            whole(bits / 1_000.0 / seconds)
        };
        self.kbit = Some(Tins {
            bulk: kbit(0),
            best: kbit(1),
            video: kbit(2),
            voice: kbit(3),
        });
        self.then = Some((sent, at));
    }

    /// Each tin's rate over the last second read, once there is one.
    pub fn kbit(&self) -> Option<Tins> {
        self.kbit
    }
}

/// The bulk tin of the CAKE in `tc -s -j qdisc show dev`, the first in
/// its order.
pub fn bulk(json: &str) -> Option<Tin> {
    tins(json).into_iter().next()
}

/// What the Best Effort tins of the CAKEs in `read`, each from `tc -s -j
/// qdisc show dev`, have dropped or marked since each was made: the second
/// tin of a diffserv4 CAKE, where the model relay's calls go. None where
/// one couldn't be read.
pub fn best_dropped(read: &[String]) -> Option<u64> {
    read.iter()
        .map(|json| tins(json).get(1).map(|tin| tin.drops + tin.marks))
        .sum()
}

/// The queues in `tc -s -j qdisc show dev` that hold what's shaped: each
/// CAKE, and the VPN's lane's `fq_codel`, but not the local class's, or
/// none without a CAKE. What they hold is src/held.rs's to read.
pub fn shaping(all: &[Value]) -> Option<impl Iterator<Item = &Value>> {
    all.iter().any(|q| q["kind"] == "cake").then(|| {
        all.iter()
            .filter(|q| q["kind"] == "cake" || (q["kind"] == "fq_codel" && q["parent"] != "1:1"))
    })
}

/// The bytes the shaped queues in `tc -s -j qdisc show dev` have sent,
/// which is what the connection carried: traffic to this network's own
/// machines goes to a class of its own and never reaches them.
#[cfg(test)]
pub fn shaped_bytes(json: &str) -> Option<u64> {
    let queues = serde_json::from_str::<Vec<Value>>(json).ok()?;
    crate::classes::sent::in_queues(&queues).map(|sent| sent.all)
}

/// What the nodes' CAKE, under their class in `tc -s -j qdisc show dev`,
/// has counted: nothing when the link has none, or a read failed.
pub fn node_queue(json: &str) -> Option<crate::lanes::NodeQueue> {
    let Ok(Value::Array(all)) = serde_json::from_str::<Value>(json) else {
        return None;
    };
    let cake = all
        .iter()
        .find(|q| q["kind"] == "cake" && q["parent"] == crate::lanes::NODE_CLASS)?;
    Some(crate::lanes::NodeQueue {
        bytes: cake["bytes"].as_u64()?,
        dropped: tins_of(cake).iter().map(|t| t.drops + t.marks).sum(),
    })
}

/// What a VPN's CAKE, in `tc -s -j qdisc show dev`, has counted sending:
/// its bytes, and the header it counts each packet with.
pub fn counted_bytes(json: &str) -> Option<u64> {
    let Ok(Value::Array(all)) = serde_json::from_str::<Value>(json) else {
        return None;
    };
    let cake = all.iter().find(|q| q["kind"] == "cake")?;
    Some(cake["bytes"].as_u64()? + u64::from(VPN_OVERHEAD) * cake["packets"].as_u64()?)
}

/// The packets the video tin of the CAKE in `tc -s -j qdisc show dev` has
/// sent.
pub fn video_packets(json: &str) -> u64 {
    tins(json).get(VIDEO).map_or(0, |tin| tin.packets)
}

pub mod steer;

#[cfg(test)]
mod tests;
