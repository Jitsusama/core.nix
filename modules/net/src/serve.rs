//! The home network's record as the daemon serves it on its socket, in the
//! shell's daemon interface (docs/daemons.md): split by kind, a record a
//! device, a link, a source and a concern, and the internet's one, so a
//! watch is told only what moved rather than the whole network each minute.
//!
//! Each record is the model's own fields with its key and kind, the facts
//! network.json holds, never words of the page's or the launcher's. Two
//! things change shape on the way:
//!
//! - A link carries `crossings`, how many devices' routes to the internet
//!   cross it, worked out here from their paths, so a page draws a link
//!   everything hangs on apart from one a single device uses without
//!   counting routes itself. It counts routes, not traffic.
//! - A concern's own kind, busy or weak, is `concern`, since `kind` is the
//!   record's, and its `rank` is its place in net's order, worst first
//!   from 0, since a watch is told records by key.
//!
//! A game console off the network is an `away` record, keyed by its id as
//! its device's is, so a watch sees a console put away leave as a device
//! and come back as away, with when it was last on.
//!
//! A door lock is a `lock` record, keyed by its id, as the record keeps
//! it beside the devices rather than among them, since Bluetooth reaches
//! it and the network doesn't.
//!
//! The record's `collected_at` isn't served: each record carries its own
//! time where it has one, a device's and a source's `read_at` and the
//! internet's `measured_at`.
//!
//! The uplink, who fills this machine's own upload (src/uplink), is one
//! record more, read every few seconds and only while it's watched, since
//! reading every socket's owner costs more than a page nobody looks at is
//! worth. `Served` holds the network's records and the uplink's together,
//! since daemon-serve is handed every record at once and drops any left
//! out.
//!
//! Home's rows, the house in the launcher's ready-row form
//! (src/home/rows.rs), are records of the kind `row` beside them, made
//! each round where the daemon was handed the launcher's words, and kept
//! so each row keeps its order. A watch names the row kind to hear them,
//! so the network page's watches aren't woken by them. Home's asks are
//! taken only beside them (src/home/act.rs), and what a done act changed
//! is served at once, over a round's reading taken before it: a
//! thermostat's by when the round read it, a TV's by when it asked its
//! TVs. A lock's is its reading as the act left it, the one a round
//! reads next, so it needs no holding over one.
//!
//! Long because the tests of how each record is told sit at its foot,
//! past the serving itself, which runs under five hundred lines.

use std::collections::BTreeMap;
use std::mem;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use daemon_serve::asks::Domain;
use daemon_serve::serve::Shared;
use ready_rows::kept::Kept;
use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::home::act::{self, ASK};
use crate::home::rows::rows;
use crate::home::words::Words;
use crate::homekit::heard::Reading;
use crate::model::{Lock, Network, SourceState, Television};
use crate::sources::homekit::figures;

/// The daemon as its clients know it.
pub const DOMAIN: Domain = Domain {
    name: "net",
    kinds: &[
        "device", "link", "source", "internet", "concern", "away", "lock", "uplink", "row",
    ],
    sole: &["internet", "uplink"],
    named_only: &["row"],
};

/// What the daemon serves, held whole: the network's records from each
/// minute's round, and the uplink's from its own loop while it's watched.
pub struct Served {
    shared: Arc<Shared>,
    /// The launcher's words, without which Home's rows aren't made.
    words: Option<Words>,
    held: Mutex<Held>,
}

#[derive(Default)]
struct Held {
    network: Vec<Value>,
    home: Kept,
    sources: Value,
    uplink: Option<Value>,
    /// The house as served now, which Home's acts find each device in.
    house: Option<Network>,
    /// Each thermostat as an act left it, by its device's id, served over
    /// a round's reading taken before or in the act's second, if any.
    set: BTreeMap<String, Reading>,
    /// Each TV as an act changed it, by its device's id, served over the
    /// next round where it asked its TVs before the act ended, and given
    /// up once that round is served.
    told: BTreeMap<String, Told>,
}

/// What acts left of a TV that a round may not have heard yet: the TV as
/// served after the last of them, and when an act last vouched for each
/// figure, on a clock no change of the wall clock moves, so a clock set
/// back can't hold an act over rounds for as long as it was set back.
/// Each figure keeps its own time, so a later act that says nothing of
/// one doesn't carry an earlier act's word on it over a round that heard
/// the TV between the two.
struct Told {
    after: Television,
    at: Stamps,
}

/// When an act last vouched for each of a TV's figures, where one did.
#[derive(Clone, Copy, Default)]
struct Stamps {
    power: Option<Instant>,
    answering: Option<Instant>,
    app: Option<Instant>,
    apps: Option<Instant>,
}

impl Stamps {
    /// These, with each figure `vouched` for stamped `at`.
    fn and(self, vouched: Vouched, at: Instant) -> Self {
        let stamp = |said: bool, before: Option<Instant>| if said { Some(at) } else { before };
        Self {
            power: stamp(vouched.power, self.power),
            answering: stamp(vouched.answering, self.answering),
            app: stamp(vouched.app, self.app),
            apps: stamp(vouched.apps, self.apps),
        }
    }
}

/// Which of a TV's power, answering, app on screen and apps it owns to an
/// act vouches for, having just heard it from the TV or set it there. Each
/// is held whether or not the act changed it, so an act that finds the TV
/// as a stale house already said, as a wake of a TV served on though it
/// went to standby, still holds it over a round that heard the TV before
/// the act.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one flag to each figure a TV act can vouch for, each read by its name"
)]
pub struct Vouched {
    pub power: bool,
    pub answering: bool,
    pub app: bool,
    pub apps: bool,
}

impl Told {
    /// `said`, as a round that asked its TVs at `asked` heard it, with each
    /// figure an act vouched for at or after then as the acts left it. A
    /// figure none vouched for since stays as the round heard it, which is
    /// newer than the house the acts were made on: a wake keeps the app a
    /// round heard since. A round's TVs are asked as it begins and an
    /// act's end stamped after its last word with the TV, so a tie asked
    /// before.
    fn onto(&self, said: &mut Television, asked: Instant) {
        let (at, after) = (self.at, &self.after);
        let since = |stamp: Option<Instant>| stamp.is_some_and(|at| at >= asked);
        if since(at.power) {
            said.power.clone_from(&after.power);
        }
        if since(at.answering) {
            said.answering = after.answering;
        }
        if since(at.app) {
            said.app.clone_from(&after.app);
        }
        if since(at.apps) {
            said.apps.clone_from(&after.apps);
        }
    }
}

/// What a done act changed, served before the next round reads it.
pub enum Mend<'a> {
    /// A thermostat as it read just after the write, boxed for its size.
    Thermostat(Box<Reading>),
    /// What an act changed of a TV, its power set or an app opened or
    /// closed, made to the TV as served when the act ends, so whatever a
    /// round served while the act ran stands beside it, giving what the
    /// act vouches for. A change is served whatever it vouches for, and
    /// only what it vouches for is held over a round. It's made under
    /// the served house's lock, so it must not reach back into `Served`,
    /// which would wait on that lock for good.
    Television(Box<dyn FnOnce(&mut Television) -> Vouched + 'a>),
    /// A lock as it read once its bolt was thrown or drawn, boxed for its
    /// size: the reading kept in its file, which the next round reads
    /// too, so it's served and held over nothing.
    Lock(Box<Lock>),
}

impl Held {
    /// Every record there is now: the network's, Home's rows, then the
    /// uplink's.
    fn whole(&self) -> Vec<Value> {
        self.network
            .iter()
            .chain(self.home.all())
            .chain(&self.uplink)
            .cloned()
            .collect()
    }
}

impl Served {
    /// Serves through `shared`, making Home's rows in `words` where it's
    /// handed them, and taking Home's asks only then, since without its
    /// rows nothing offers them. Each, a write to a device that may wait
    /// seconds, is answered on a thread of its own.
    pub fn new(shared: Arc<Shared>, words: Option<Words>) -> Arc<Self> {
        let held = Held {
            sources: json!({}),
            ..Held::default()
        };
        let served = Arc::new(Self {
            shared,
            words,
            held: Mutex::new(held),
        });
        if served.words.is_some() {
            served.shared.slow(&[ASK]);
            served
                .shared
                .peered(&[ASK], act::peered(Arc::downgrade(&served)));
        }
        served
    }

    /// Serves `network` as a round that asked its TVs after every act so
    /// far, as `round` does: the tests' round, since the daemon's says
    /// when it asked.
    #[cfg(test)]
    pub fn network(&self, network: &Network) {
        self.round(network, Instant::now());
    }

    /// Serves this round's network and Home's rows of it, keeping the uplink.
    /// A thermostat an act set since the round read it is served as the act
    /// left it, answering as the round found, until a round reads it after.
    /// It's kept through a round that lists no such device, as one that
    /// couldn't read eero's record lists none and one where eero lists the
    /// thermostat off the network, and given up on a round that lists the
    /// device with no thermostat, as after a forget. A TV
    /// acts ended on after the round `asked` its TVs is served with the
    /// power, answering and app they vouched for as they left them, over that
    /// round alone, since the next asks after every act so far; a round
    /// that lists no such TV puts none back. Either is laid over what's
    /// served only: the record's file keeps what the round read.
    pub fn round(&self, network: &Network, asked: Instant) {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        let mut network = network.clone();
        held.set.retain(|id, reading| {
            let Some(device) = network.devices.iter_mut().find(|device| &device.id == id) else {
                return true;
            };
            let Some(said) = device.thermostat.as_mut() else {
                return false;
            };
            // A round's thermostat read is stamped as it begins and an act's after its
            // read-back, so a tie is before.
            let kept = said.read_at.is_none_or(|then| then <= reading.read_at);
            if kept {
                *said = figures(reading, said.answering);
            }
            kept
        });
        for (id, told) in mem::take(&mut held.told) {
            let mut devices = network.devices.iter_mut();
            let found = devices.find(|device| device.id == id);
            if let Some(said) = found.and_then(|device| device.television.as_mut()) {
                told.onto(said, asked);
            }
        }
        self.serve(&mut held, network);
    }

    /// The house as served now, or none before the first round.
    pub fn house(&self) -> Option<Network> {
        let held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        held.house.clone()
    }

    /// Serves what a done act changed of the device `id`, and Home's rows
    /// with it, before the act is answered. A thermostat is said answering,
    /// since it just answered the act. A TV the act vouched for is kept as
    /// it left it, each figure it vouched for stamped with when it ended,
    /// beside what earlier acts still kept; one it vouched nothing of is
    /// served as changed and keeps nothing new. Where the
    /// house served now holds no such device, as after a round that
    /// couldn't read eero's record, nothing is served,
    /// but a thermostat's reading is kept for the next round that lists it
    /// to judge, as one kept before; a TV's keeps nothing. Where it holds
    /// the device with none of the act's kind on it, nothing is served or
    /// kept. Either way the act is still answered done, since its write
    /// landed. `id` must be one the act found with its kind on it when it
    /// began, as Home's acts find each device: a thermostat's reading is
    /// kept on its word alone, and only a round listing the id gives it up.
    /// A lock is served as it read once the act ended where the house
    /// serves it, and nothing is kept, since the next round reads that
    /// same reading.
    pub fn mended(&self, id: &str, mend: Mend<'_>) {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        let mut network = held.house.clone();
        if let Mend::Lock(lock) = mend {
            // A lock the round since no longer holds isn't put back.
            let mut locks = network.iter_mut().flat_map(|house| &mut house.locks);
            if let Some(said) = locks.find(|listed| listed.id == id) {
                // Served by the id the house knows it by, whatever its file says.
                *said = Lock {
                    id: mem::take(&mut said.id),
                    ..*lock
                };
                if let Some(house) = network {
                    self.serve(&mut held, house);
                }
            }
            return;
        }
        let mut devices = network.iter_mut().flat_map(|house| &mut house.devices);
        let Some(device) = devices.find(|device| device.id == id) else {
            if let Mend::Thermostat(reading) = mend {
                held.set.insert(id.to_owned(), *reading);
            }
            return;
        };
        match mend {
            // A pairing forgotten since the act found it isn't put back.
            Mend::Thermostat(reading) if device.thermostat.is_some() => {
                device.thermostat = Some(figures(&reading, true));
                held.set.insert(id.to_owned(), *reading);
            }
            Mend::Thermostat(_) | Mend::Lock(_) => return,
            Mend::Television(change) => {
                // Nor is a TV the round since no longer reads.
                let Some(said) = device.television.as_mut() else {
                    return;
                };
                let vouched = change(said);
                // An act after one still kept keeps what that one vouched
                // for, at that one's time: a round asked before the first
                // would put it back.
                if vouched != Vouched::default() {
                    let (after, at) = (said.clone(), Instant::now());
                    held.told
                        .entry(id.to_owned())
                        .and_modify(|told| {
                            told.after.clone_from(&after);
                            told.at = told.at.and(vouched, at);
                        })
                        .or_insert(Told {
                            after,
                            at: Stamps::default().and(vouched, at),
                        });
                }
            }
        }
        if let Some(house) = network {
            self.serve(&mut held, house);
        }
    }

    /// Serves `network` whole, and Home's rows of it.
    fn serve(&self, held: &mut Held, network: Network) {
        held.network = records(&network);
        if let Some(words) = &self.words {
            held.home.take(rows(&network, words), Vec::new());
        }
        held.sources = sources(&network);
        held.house = Some(network);
        self.shared.change(held.whole(), held.sources.clone());
    }

    /// Serves the uplink's newest record, or none once nothing watches it,
    /// keeping the network as it stands. Only Linux reads the uplink.
    #[cfg(target_os = "linux")]
    pub fn uplink(&self, record: Option<Value>) {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        held.uplink = record;
        self.shared.change(held.whole(), held.sources.clone());
    }

    /// Whether a watch asks for the uplink, by its kind or its key.
    #[cfg(target_os = "linux")]
    pub fn uplink_watched(&self) -> bool {
        self.shared.watches("uplink", "") || self.shared.keys_watched().contains("uplink")
    }
}

/// Every record the network holds, by kind.
pub fn records(network: &Network) -> Vec<Value> {
    let mut records = Vec::new();
    for device in &network.devices {
        records.push(record("device", &format!("device:{}", device.id), device));
    }
    let crossed = crossings(network);
    let mut linked = BTreeMap::new();
    for link in &network.links {
        let ends = sorted(&link.a.device, &link.b.device);
        // Two links between the same two devices, as a second cable
        // would be, are told apart by how many came before.
        let seen: &mut u32 = linked.entry(ends.clone()).or_default();
        *seen += 1;
        let key = match *seen {
            1 => format!("link:{}|{}", ends.0, ends.1),
            nth => format!("link:{}|{}#{nth}", ends.0, ends.1),
        };
        let mut said = record("link", &key, link);
        said["crossings"] = json!(crossed.get(&ends).copied().unwrap_or(0));
        records.push(said);
    }
    for source in &network.sources {
        records.push(record("source", &format!("source:{}", source.name), source));
    }
    if let Some(internet) = &network.internet {
        records.push(record("internet", "internet", internet));
    }
    for (rank, concern) in network.concerns.iter().enumerate() {
        let mut fields = serde_json::to_value(concern).unwrap_or_else(|_| json!({}));
        let own = fields["kind"].take();
        let mut key = format!("concern:{}:{}", own.as_str().unwrap_or(""), concern.device);
        for part in [&concern.on, &concern.other].into_iter().flatten() {
            key.push(':');
            key.push_str(part);
        }
        fields["concern"] = own;
        fields["rank"] = json!(rank);
        records.push(record("concern", &key, &fields));
    }
    for off in &network.offline {
        records.push(record("away", &format!("away:{}", off.id), off));
    }
    for lock in &network.locks {
        records.push(record("lock", &format!("lock:{}", lock.id), lock));
    }
    records
}

/// How each source stands, by its name: answering, or its state with why,
/// and whether what it carries goes on regardless.
pub fn sources(network: &Network) -> Value {
    let sources: Map<String, Value> = network
        .sources
        .iter()
        .map(|source| {
            let state = json!(source.state);
            let said = if source.state == SourceState::Answering {
                state
            } else {
                let mut said = json!({"state": state});
                if let Some(reason) = &source.reason {
                    said["reason"] = json!(reason);
                }
                if source.carrying {
                    said["carrying"] = json!(true);
                }
                said
            };
            (source.name.clone(), said)
        })
        .collect();
    Value::Object(sources)
}

/// A model's value as a record: its fields, with its key and kind.
fn record(kind: &str, key: &str, value: &impl Serialize) -> Value {
    let mut said = serde_json::to_value(value).unwrap_or_else(|_| json!({}));
    if let Value::Object(fields) = &mut said {
        fields.insert("key".to_owned(), json!(key));
        fields.insert("kind".to_owned(), json!(kind));
    }
    said
}

/// How many devices' routes to the internet cross each pair of devices,
/// the pair sorted, from each device's path: the device, then each hop it
/// goes through.
fn crossings(network: &Network) -> BTreeMap<(String, String), u32> {
    let mut crossed = BTreeMap::new();
    for device in &network.devices {
        let Some(path) = &device.path else { continue };
        let hops: Vec<&String> = std::iter::once(&device.id).chain(&path.through).collect();
        for pair in hops.windows(2) {
            *crossed.entry(sorted(pair[0], pair[1])).or_default() += 1;
        }
    }
    crossed
}

/// The uplink's report as its one record.
#[cfg(target_os = "linux")]
pub fn uplink_record(report: &crate::uplink::Report) -> Value {
    record("uplink", "uplink", report)
}

/// How often the uplink is read while it's watched: `net uplink`'s own
/// window, long enough for a model request or two to land in it.
#[cfg(target_os = "linux")]
const UPLINK_EVERY: std::time::Duration = std::time::Duration::from_secs(5);

/// Reads the uplink every `UPLINK_EVERY` while a watch asks for it,
/// reporting each sample against the one before, and sleeps until a watch
/// begins or ends otherwise, letting the record go, so a later watch
/// never hears an old one. `woken` hears each watch begin or end, and the
/// loop ends with it. One `Owners` is kept throughout, so a socket's
/// owner is looked for once.
#[cfg(target_os = "linux")]
pub fn watch_uplink(served: &Served, woken: &std::sync::mpsc::Receiver<()>) {
    use std::sync::mpsc::RecvTimeoutError;

    use crate::uplink::{self, Owners, Sample};

    let mut owners = Owners::default();
    let mut earlier: Option<Sample> = None;
    loop {
        if !served.uplink_watched() {
            if earlier.take().is_some() {
                served.uplink(None);
            }
            if woken.recv().is_err() {
                return;
            }
            continue;
        }
        match uplink::sample() {
            Ok(later) => {
                if let Some(earlier) = &earlier {
                    let report = uplink::report(earlier, &later, &mut owners);
                    served.uplink(Some(uplink_record(&report)));
                }
                earlier = Some(later);
            }
            Err(error) => {
                eprintln!("net: the kernel's socket list can't be read: {error}");
                earlier = None;
                served.uplink(None);
            }
        }
        if let Err(RecvTimeoutError::Disconnected) = woken.recv_timeout(UPLINK_EVERY) {
            return;
        }
    }
}

fn sorted(a: &str, b: &str) -> (String, String) {
    if a <= b {
        (a.to_owned(), b.to_owned())
    } else {
        (b.to_owned(), a.to_owned())
    }
}

#[cfg(test)]
#[path = "serve_home_tests.rs"]
mod home_tests;

#[cfg(test)]
mod tests {
    use super::*;

    use crate::model::{Device, Role};
    use crate::sources::{eero, switch};

    fn network() -> Network {
        let text = include_str!("../tests/network.json");
        serde_json::from_str(text).expect("tests/network.json reads as a network")
    }

    fn keyed<'a>(records: &'a [Value], key: &str) -> &'a Value {
        records
            .iter()
            .find(|record| record["key"] == key)
            .unwrap_or_else(|| panic!("no record is keyed {key}"))
    }

    /// What writes the page's house anew once a change to it is meant. The
    /// test that holds it is left unrun without `--include-ignored`, so
    /// `NET_BLESS=1 cargo test` alone runs none of it and writes nothing.
    const BLESS: &str = "NET_BLESS=1 cargo test -- --include-ignored";

    /// Both ways net says a switch its reader says silent, as records of
    /// the house's minute alone: five days and eight hours on, mended at its
    /// plug, and two hours on with eero listing the house's own switch at
    /// another address than its reader's. No round of the house says either,
    /// since only collecting a reader's report does, so the page reads its
    /// words from here rather than a copy of its own.
    fn said_silent(network: &Network) -> Value {
        let now = network.collected_at;
        let report = |since: u64, hardware: Option<&str>| switch::Report {
            schema: switch::SCHEMA.into(),
            read_at: now,
            state: SourceState::Unreachable,
            reason: Some(format!(
                "its System Info page {}: it timed out",
                switch::NO_ANSWER
            )),
            status: None,
            answered_at: None,
            since: Some(since),
            silent_for: Some(now - since),
            hardware: hardware.map(str::to_owned),
            address: Some("192.168.4.2".into()),
        };
        let forms = [
            report(now - 460_800, None),
            report(now - 7_200, Some("00:00:5e:00:53:40")),
        ];
        let said = forms.iter().flat_map(|form| {
            let concerns = switch::unanswered(Some(form), true, &network.devices, now);
            let alone = Network {
                concerns: concerns.into_iter().collect(),
                ..network.clone()
            };
            let told = records(&alone).into_iter();
            told.filter(|record| record["kind"] == "concern")
        });
        json!(said.collect::<Vec<_>>())
    }

    /// Each record of `kind` the page's made-up house holds, read back as
    /// the model's own.
    fn read_back<T: serde::de::DeserializeOwned>(house: &Value, kind: &str) -> Vec<T> {
        house["kinds"][kind]
            .as_array()
            .unwrap_or_else(|| panic!("the house tells no {kind}"))
            .iter()
            .map(|record| {
                serde_json::from_value(record.clone()).unwrap_or_else(|why| {
                    panic!("the house's {} isn't one net tells: {why}", record["key"])
                })
            })
            .collect()
    }

    /// The round net tells before eero's daemon has written its record, as
    /// the first after a login can be, of the network `house` is: what
    /// eero told gone, its devices, every link and the internet, its
    /// source saying why in the daemon's own words, and each way out and
    /// concern worked out anew (collect.rs holds a round to that).
    fn before_eero(house: &Network) -> Network {
        let why = crate::daemon::read_eero(std::path::Path::new("no/such/record"))
            .expect_err("no record is there to read");
        let unread = eero::read(Err(why), house.collected_at, None);
        let mut before = house.clone();
        before.devices.retain(|device| device.source != eero::NAME);
        before.links = unread.links;
        before.internet = unread.internet;
        before.offline = unread.offline;
        for source in &mut before.sources {
            if source.name == eero::NAME {
                *source = unread.source.clone();
            }
        }
        crate::room::work_out(&mut before);
        before
    }

    /// What the round before eero has written tells otherwise than the
    /// house does: the keys of the records gone, and each record told
    /// that the house doesn't tell so.
    fn told_otherwise(house: &[Value], before: &[Value]) -> Value {
        let gone: Vec<&Value> = house
            .iter()
            .map(|record| &record["key"])
            .filter(|key| before.iter().all(|record| &record["key"] != *key))
            .collect();
        let told: Vec<&Value> = before
            .iter()
            .filter(|record| !house.contains(record))
            .collect();
        json!({ "gone": gone, "told": told })
    }

    /// What each source always tells of a device, which reading the house
    /// back as the model's own can't see, since the model lets each be
    /// left out: a role's own block with the role and never without it
    /// (collect.rs, modem.rs), and eero as the maker of each Wi-Fi point
    /// (eero.rs). What a source keeps whole under `detail` isn't held.
    fn told_as_its_source_would(device: &Device) {
        let id = &device.id;
        for (role, block, what) in [
            (Role::Modem, device.modem.is_some(), "a modem's line"),
            (Role::Receiver, device.receiver.is_some(), "a receiver's"),
            (Role::Printer, device.printer.is_some(), "a printer's ink"),
            (Role::Television, device.television.is_some(), "a TV's"),
            (
                Role::Thermostat,
                device.thermostat.is_some(),
                "a thermostat's",
            ),
        ] {
            assert_eq!(
                device.roles.contains(&role),
                block,
                "the house's {id} isn't one a source tells: {what} figures come with the role"
            );
        }
        if device.roles.contains(&Role::AccessPoint) {
            assert_eq!(
                device.vendor.as_deref(),
                Some("eero"),
                "the house's {id} isn't one eero tells: each Wi-Fi point's maker is eero"
            );
        }
    }

    /// The made-up house the network page's tests read
    /// (site/tests/net.json) is one net would serve, record for record: its
    /// devices, links, sources and internet read back as the model's own,
    /// each device's way out and the concerns worked out from them as a
    /// round works them out (src/room.rs), then split by kind as a round's
    /// are. So the page is never tried on a record net couldn't tell: a
    /// field it doesn't have, one left out that it always says, a way out
    /// its links don't give, or a sentence it doesn't write. Beside them,
    /// under `before_eero`, is what the round before eero's daemon has
    /// written its record tells otherwise, so the page is tried on that
    /// minute's house as net serves it too, and under `silent` both ways
    /// net says a silent switch (`said_silent`). After a change
    /// to the house's devices, links, sources or internet, or to what net
    /// tells, `NET_BLESS=1 cargo test -- --include-ignored` writes the rest
    /// of the house anew; read the diff before committing it. They're
    /// compared as values, since the repository's formatter lays the file
    /// out its own way.
    #[test]
    #[ignore = "run beside the page's house by the-network-pages-house-is-one-net-serves \
                (checks.nix), since the daemon is built without it"]
    fn the_pages_made_up_house_is_one_net_would_serve() {
        let file = format!("{}/site/tests/net.json", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(&file).expect("the page's house is there");
        let mut house: Value = serde_json::from_str(&text).expect("the page's house is JSON");
        let mut network = Network {
            schema: crate::model::SCHEMA.into(),
            collected_at: house["now"].as_u64().expect("the house says its now"),
            sources: read_back(&house, "source"),
            devices: read_back(&house, "device"),
            links: read_back(&house, "link"),
            internet: read_back(&house, "internet").into_iter().next(),
            offline: read_back(&house, "away"),
            ..Network::default()
        };
        crate::room::work_out(&mut network);
        for device in &network.devices {
            told_as_its_source_would(device);
        }
        let whole = records(&network);
        let otherwise = told_otherwise(&whole, &records(&before_eero(&network)));
        let silent = said_silent(&network);
        let mut served: BTreeMap<String, Vec<Value>> = BTreeMap::new();
        for record in whole {
            let kind = record["kind"].as_str().expect("a record says its kind");
            served.entry(kind.to_owned()).or_default().push(record);
        }
        if std::env::var_os("NET_BLESS").is_some() {
            house["kinds"] = json!(served);
            house["before_eero"] = otherwise.clone();
            house["silent"] = silent.clone();
            let text = serde_json::to_string_pretty(&house).expect("it writes") + "\n";
            std::fs::write(&file, text).expect("the page's house is written");
        }
        for (kind, told) in &served {
            let kept = house["kinds"][kind].as_array().cloned().unwrap_or_default();
            for (record, kept) in told.iter().zip(&kept) {
                assert_eq!(
                    record, kept,
                    "the house's {} isn't as net would tell it; {BLESS} if that's meant",
                    record["key"]
                );
            }
            assert_eq!(
                told.len(),
                kept.len(),
                "the house tells another count of {kind} than net would; {BLESS} if that's meant"
            );
        }
        assert_eq!(
            served.len(),
            house["kinds"].as_object().map_or(0, Map::len),
            "the house tells a kind net doesn't"
        );
        assert_eq!(
            house["before_eero"], otherwise,
            "the house's round before eero has written isn't as net would tell it; \
             {BLESS} if that's meant"
        );
        assert_eq!(
            house["silent"], silent,
            "the house's silent switch isn't as net would say it; {BLESS} if that's meant"
        );
    }

    #[test]
    fn a_console_off_the_network_is_an_away_record_keyed_by_its_id() {
        let network = network();
        let records = records(&network);
        let away: Vec<&Value> = records.iter().filter(|r| r["kind"] == "away").collect();
        assert_eq!(
            away.len(),
            network.offline.len(),
            "a record for each console off"
        );
        let console = keyed(&records, "away:mac:02:00:00:00:00:18");
        assert_eq!(
            (&console["name"], &console["since"], &console["roles"]),
            (
                &json!("game console 2"),
                &json!(1_794_087_507),
                &json!(["game-console"])
            ),
            "the console off isn't told as net keeps it: {console}"
        );
    }

    #[test]
    fn a_lock_is_a_lock_record_keyed_by_its_id() {
        let lock = crate::model::Lock {
            id: "mac:02:00:00:00:00:0a".to_owned(),
            name: "Front Door".to_owned(),
            answering: true,
            read_at: Some(1_794_702_000),
            bolt: Some("locked".to_owned()),
            battery: Some("high".to_owned()),
            mode: Some("normal".to_owned()),
            muted: Some(true),
            auto_lock_s: Some(30),
            reason: None,
        };
        let network = Network {
            locks: vec![lock.clone()],
            ..network()
        };
        let records = records(&network);
        let locks: Vec<&Value> = records.iter().filter(|r| r["kind"] == "lock").collect();
        assert_eq!(locks.len(), 1, "a record for the one lock");
        let mut told = json!(lock);
        told["key"] = json!("lock:mac:02:00:00:00:00:0a");
        told["kind"] = json!("lock");
        assert_eq!(
            keyed(&records, "lock:mac:02:00:00:00:00:0a"),
            &told,
            "the lock isn't told whole as the record keeps it"
        );
        assert_eq!(
            DOMAIN.kind_of("lock:mac:02:00:00:00:00:0a"),
            Some("lock"),
            "the domain doesn't know a lock's key"
        );
    }

    #[test]
    fn every_device_is_a_record_keyed_by_its_id() {
        let network = network();
        let records = records(&network);
        let devices: Vec<&Value> = records.iter().filter(|r| r["kind"] == "device").collect();
        assert_eq!(
            devices.len(),
            network.devices.len(),
            "a record for each device"
        );
        let modem = keyed(&records, "device:modem");
        assert_eq!(
            modem["id"], "modem",
            "the device's own fields stay: {modem}"
        );
        assert!(
            modem["roles"].is_array(),
            "a device keeps its roles: {modem}"
        );
    }

    #[test]
    fn a_link_is_keyed_by_its_ends_sorted_and_counts_the_routes_crossing_it() {
        let records = records(&network());
        // Every device's route to the internet leaves by the gateway's
        // link to the modem, so it's crossed by all the routed devices.
        let line = keyed(&records, "link:eero:2003|modem");
        assert_eq!(line["kind"], "link", "{line}");
        let routed = network()
            .devices
            .iter()
            .filter(|d| d.path.is_some())
            .count();
        assert_eq!(
            line["crossings"], routed,
            "every route crosses the gateway's link"
        );
        let one = keyed(&records, "link:eero:2001|mac:02:00:00:00:00:0a");
        assert_eq!(
            one["crossings"], 1,
            "a device's own link carries its route alone"
        );
    }

    #[test]
    fn a_concern_says_its_own_kind_as_concern() {
        let records = records(&network());
        let lost = keyed(&records, "concern:lost:modem:downstream channel 16");
        assert_eq!(lost["kind"], "concern", "{lost}");
        assert_eq!(lost["concern"], "lost", "{lost}");
        assert!(lost["says"].is_string(), "{lost}");
    }

    #[test]
    fn each_concern_says_its_place_worst_first() {
        let network = network();
        let records = records(&network);
        let places: Vec<(&Value, &Value)> = records
            .iter()
            .filter(|record| record["kind"] == "concern")
            .map(|record| (&record["says"], &record["rank"]))
            .collect();
        let worst_first: Vec<(&str, usize)> = network
            .concerns
            .iter()
            .enumerate()
            .map(|(place, concern)| (concern.says.as_str(), place))
            .collect();
        for (says, place) in worst_first {
            assert!(
                places.iter().any(|(s, r)| *s == says && *r == place),
                "{says} is told at place {place}, as net orders them: {places:?}"
            );
        }
    }

    #[test]
    fn the_internet_is_one_record_and_each_source_another() {
        let network = network();
        let records = records(&network);
        let internet = keyed(&records, "internet");
        assert_eq!(internet["kind"], "internet", "{internet}");
        assert!(internet["up_mbps"].is_number(), "{internet}");
        let eero = keyed(&records, "source:eero");
        assert_eq!(eero["state"], "answering", "{eero}");
        assert!(
            records
                .iter()
                .all(|record| record.get("collected_at").is_none()),
            "no record carries the whole's time"
        );
    }

    #[test]
    fn every_key_is_one_the_domain_knows() {
        for record in records(&network()) {
            let key = record["key"].as_str().expect("a key is a string");
            assert_eq!(
                DOMAIN.kind_of(key),
                record["kind"].as_str(),
                "{key} names its kind"
            );
        }
    }

    #[test]
    fn the_uplink_is_served_beside_the_network_and_leaves_alone() {
        let mut held = Held {
            network: records(&network()),
            ..Held::default()
        };
        let alone = held.whole().len();
        assert_eq!(
            alone,
            held.network.len(),
            "the network's records, with no uplink"
        );
        held.uplink = Some(json!({"key": "uplink", "kind": "uplink"}));
        let whole = held.whole();
        assert_eq!(
            whole.len(),
            alone + 1,
            "the uplink joins the network's records"
        );
        assert_eq!(whole[alone]["key"], "uplink", "the uplink's comes last");
        held.uplink = None;
        assert_eq!(
            held.whole().len(),
            alone,
            "unwatched, the uplink leaves alone"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_uplink_is_one_record_holding_its_report() {
        use crate::uplink::{self, Owners, Sample};
        let at = |at| Sample {
            at,
            sockets: Vec::new(),
            sent: BTreeMap::new(),
            uplink: Some("wlan0".to_owned()),
        };
        let report = uplink::report(&at(0.0), &at(5.0), &mut Owners::default());
        let said = uplink_record(&report);
        assert_eq!(said["key"], "uplink", "{said}");
        assert_eq!(DOMAIN.kind_of("uplink"), Some("uplink"), "a sole kind");
        assert_eq!(said["kind"], "uplink", "{said}");
        assert_eq!(
            said["uplink"], "wlan0",
            "the report's own fields stay: {said}"
        );
        assert!(said["joel_pct"].is_number(), "{said}");
    }

    #[test]
    fn a_source_not_answering_says_its_state_and_why() {
        let mut network = network();
        network.sources[1].state = SourceState::Unreachable;
        network.sources[1].reason = Some("it didn't answer".to_owned());
        let said = sources(&network);
        assert_eq!(said["eero"], "answering", "{said}");
        assert_eq!(
            said["modem"],
            json!({"state": "unreachable", "reason": "it didn't answer"}),
            "{said}"
        );
    }
}
