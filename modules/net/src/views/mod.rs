//! What net shows a person, and what it answers a machine, drawn from the
//! record alone (model.rs). Each view is a function of the record, the
//! time now, a pen and the room, so its tests set every width without a
//! terminal. A page shows each fact once, in layers: what every device can
//! say, then its role's own figures, then what each source says that
//! neither held, in the source's words (docs/glossary.md's Network words).
//! One device's page is device.rs, its sources' own words said.rs, what
//! the line carried carried.rs, the game consoles off it offline.rs, the
//! device a word names finding.rs; the rest, and the answers, are here.
//! Long because its tests sit beside the answers they hold, and finding's
//! cases need the whole record those tests already build.

mod carried;
mod device;
mod finding;
mod offline;
mod said;
mod thermostat;
// The uplink is read only on Linux (../uplink).
#[cfg(target_os = "linux")]
mod uplink;

use carried::carried;
pub use device::device;
#[cfg(test)]
pub use finding::find;
pub use finding::{find_at, naming};
#[cfg(target_os = "linux")]
pub use uplink::uplink;

use serde_json::{Map, Value, json};
use terminal_kit::layout::{self, Align, ITEMS, Room};
use terminal_kit::{Pen, flags, time};

use crate::model::{ConcernKind, Device, Link, Network, Role, Source, SourceState};

/// How long ago `then` was, for a person: `4 s ago`.
fn ago(now: u64, then: u64) -> String {
    format!("{} ago", time::span(now.saturating_sub(then)))
}

/// A role as a person says it.
fn role_words(role: Role) -> &'static str {
    match role {
        Role::Modem => "modem",
        Role::Router => "router",
        Role::AccessPoint => "access point",
        Role::Switch => "switch",
        Role::Receiver => "receiver",
        Role::Printer => "printer",
        Role::Television => "television",
        Role::Thermostat => "thermostat",
        Role::GameConsole => "game console",
        Role::Client => "client",
    }
}

/// A count as net says one, its thousands set apart by commas so 1,900
/// pages don't read as a year; `--json` keeps the bare figure.
fn count(value: u64) -> String {
    let digits = value.to_string();
    let mut said = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            said.push(',');
        }
        said.push(digit);
    }
    said
}

/// A count of a role as a person says it: `a modem`, `2 access points`.
fn counted_role(role: Role, many: usize) -> String {
    let word = role_words(role);
    match many {
        1 if word.starts_with(['a', 'e', 'i', 'o', 'u']) => format!("an {word}"),
        1 => format!("a {word}"),
        _ if word.ends_with("ch") => format!("{} {word}es", count(many as u64)),
        _ => format!("{} {word}s", count(many as u64)),
    }
}

fn roles_of(device: &Device) -> String {
    device
        .roles
        .iter()
        .map(|role| role_words(*role))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The links a device is on, at either end.
fn touching<'a>(network: &'a Network, device: &'a Device) -> impl Iterator<Item = &'a Link> {
    network
        .links
        .iter()
        .filter(move |link| link.a.device == device.id || link.b.device == device.id)
}

/// The record's head: whose it is and how old.
fn head(network: &Network, now: u64, pen: &Pen) -> Vec<String> {
    vec![format!(
        "{}{}",
        pen.title("home network"),
        pen.role(
            "muted",
            &format!("{ITEMS}read {}", ago(now, network.collected_at))
        )
    )]
}

/// The sources' columns: each one's state, how old that news is (its
/// last reading where it answers, how long it hasn't where it doesn't),
/// and a note, what it reads or why it isn't answering, cut last.
const SOURCES: [(&str, Align); 4] = [
    ("source", Align::Left),
    ("state", Align::Left),
    ("age", Align::Right),
    ("note", Align::Left),
];

/// One source as a line of its table.
fn source_row(source: &Source, now: u64) -> Vec<String> {
    let age = |then: Option<u64>| {
        then.map(|then| time::span(now.saturating_sub(then)))
            .unwrap_or_default()
    };
    // A silent source whose cables hold says so after why it's silent,
    // so the note reads as a quiet aside rather than an outage.
    let reason = || {
        let why = source.reason.clone().unwrap_or_default();
        match (source.carrying, why.is_empty()) {
            (false, _) => why,
            (true, true) => "its cables hold at full speed".to_owned(),
            (true, false) => format!("{why}; its cables hold at full speed"),
        }
    };
    let (state, age, note) = match source.state {
        SourceState::Answering => ("answering", age(source.read_at), source.what.clone()),
        SourceState::Unreachable => ("unreachable", age(source.since), reason()),
        SourceState::SignedOut => ("signed out", age(source.since), reason()),
    };
    vec![source.name.clone(), state.to_owned(), age, note]
}

/// How many devices there are, and what they do.
fn census(devices: &[Device]) -> String {
    let mut roles: Vec<Role> = devices
        .iter()
        .flat_map(|device| device.roles.clone())
        .collect();
    roles.sort_unstable();
    let mut counts: Vec<(Role, usize)> = Vec::new();
    for role in roles {
        match counts.last_mut() {
            Some((last, count)) if *last == role => *count += 1,
            _ => counts.push((role, 1)),
        }
    }
    let said: Vec<String> = counts
        .into_iter()
        .map(|(role, count)| counted_role(role, count))
        .collect();
    let said: Vec<&str> = said.iter().map(String::as_str).collect();
    let devices = match devices.len() {
        1 => "1 device".to_owned(),
        many => format!("{} devices", count(many as u64)),
    };
    if said.is_empty() {
        devices
    } else {
        format!("{devices}: {}", flags::and(&said))
    }
}

/// A concern's kind as its label says it.
fn kind_words(kind: ConcernKind) -> &'static str {
    match kind {
        ConcernKind::Busy => "busy",
        ConcernKind::Weak => "weak",
        ConcernKind::Slow => "slow",
        ConcernKind::Ceiling => "ceiling",
        // An adjective, as the others are, for a device filling the line.
        ConcernKind::Fills => "heavy",
        ConcernKind::Lost => "lost",
        ConcernKind::Unanswered => "silent",
    }
}

/// What's worth a look, each concern in net's own words beside its kind,
/// then the internet as the narrowest point under a label of its own,
/// since that's the line's speed rather than a fault, a blank line between
/// its two ways so they don't run together in a narrow terminal. Neither
/// shows when there's nothing to say.
fn worth_a_look(network: &Network, pen: &Pen, room: Room) -> Vec<Vec<String>> {
    let (ceilings, faults): (Vec<_>, Vec<_>) = network
        .concerns
        .iter()
        .partition(|concern| concern.kind == ConcernKind::Ceiling);
    let mut blocks = Vec::new();
    if !faults.is_empty() {
        let facts: Vec<(&str, Option<&str>)> = faults
            .iter()
            .map(|concern| (kind_words(concern.kind), Some(concern.says.as_str())))
            .collect();
        let mut block = vec![pen.label("worth a look")];
        block.extend(layout::facts(&facts, "", pen, room));
        blocks.push(block);
    }
    let day = carried(network, pen, room);
    if !ceilings.is_empty() || !day.is_empty() {
        let mut block = vec![pen.label("the internet")];
        for (at, concern) in ceilings.into_iter().enumerate() {
            if at > 0 {
                block.push(String::new());
            }
            block.extend(
                layout::paragraph(&concern.says, 0, room)
                    .into_iter()
                    .map(|line| pen.role("text", &line)),
            );
        }
        if !day.is_empty() && block.len() > 1 {
            block.push(String::new());
        }
        block.extend(day);
        blocks.push(block);
    }
    blocks
}

/// `net status`: whether each source answers, what the devices do and
/// what's worth a look. It ends there: where to look next is help's to
/// say (docs/commands.md, Every Line Is an Answer).
pub fn home(network: &Network, now: u64, pen: &Pen, room: Room) -> String {
    let sources: Vec<Vec<String>> = network
        .sources
        .iter()
        .map(|source| source_row(source, now))
        .collect();
    let mut blocks = vec![
        head(network, now, pen),
        layout::table_in(&SOURCES, &sources, pen, room, &[2]),
        vec![pen.role("text", &layout::hung(&census(&network.devices), 0, room))],
    ];
    blocks.extend(offline::line(network, now, pen, room));
    blocks.extend(worth_a_look(network, pen, room));
    layout::joined(blocks)
}

/// The devices' columns, and the order they give way in, by place: the
/// model first, then how long each has been up, then its address. Its
/// name and roles always stay.
const DEVICES: [(&str, Align); 5] = [
    ("device", Align::Left),
    ("roles", Align::Left),
    ("address", Align::Left),
    ("up", Align::Right),
    ("model", Align::Left),
];
const DEVICES_GIVE_WAY: [usize; 3] = [4, 3, 2];

/// `net devices`: every device as one line of a table.
pub fn devices(network: &Network, now: u64, pen: &Pen, room: Room) -> String {
    let rows: Vec<Vec<String>> = network
        .devices
        .iter()
        .map(|device| {
            vec![
                device.name.clone(),
                roles_of(device),
                device.addresses.first().cloned().unwrap_or_default(),
                device.up_s.map(time::span).unwrap_or_default(),
                device.model.clone().unwrap_or_default(),
            ]
        })
        .collect();
    let mut blocks = vec![
        head(network, now, pen),
        layout::table_in(&DEVICES, &rows, pen, room, &DEVICES_GIVE_WAY),
    ];
    blocks.extend(offline::table(network, now, pen, room));
    layout::joined(blocks)
}

/// The names of net's own times, which an answer says in RFC 3339
/// (docs/commands.md, The Answer), where the record keeps seconds.
const TIMES: [&str; 5] = ["collected_at", "read_at", "since", "at", "last_on"];

/// A value as an answer says it: each of net's times in RFC 3339. What a
/// source said, under `detail`, stays in its own words.
pub fn answered(value: Value) -> Value {
    match value {
        Value::Object(fields) => Value::Object(
            fields
                .into_iter()
                .map(|(key, value)| {
                    let value = match (&value, key.as_str()) {
                        (_, "detail") => value,
                        (Value::Number(seconds), key) if TIMES.contains(&key) => seconds
                            .as_i64()
                            .map_or(value.clone(), |seconds| json!(time::rfc3339(seconds))),
                        _ => answered(value),
                    };
                    (key, value)
                })
                .collect::<Map<_, _>>(),
        ),
        Value::Array(items) => Value::Array(items.into_iter().map(answered).collect()),
        other => other,
    }
}

/// `net status --json`: the whole record, as `net.network/1`.
pub fn home_json(network: &Network) -> Value {
    answered(json!(network))
}

/// `net devices --json`, as `net.devices/1`.
pub fn devices_json(network: &Network) -> Value {
    answered(json!({
        "schema": "net.devices/1",
        "collected_at": network.collected_at,
        "devices": network.devices,
        "offline": network.offline,
    }))
}

/// `net devices NAME --json`, as `net.device/1`: the device whole, each
/// source's detail kept as it said it, the links it's on, and the line to
/// its place in the house, null for a device only on the network.
pub fn device_json(network: &Network, device: &Device) -> Value {
    let links: Vec<&Link> = touching(network, device).collect();
    answered(json!({
        "schema": "net.device/1",
        "collected_at": network.collected_at,
        "device": device,
        "links": links,
        "home": crate::home::line(network, device),
    }))
}

/// The record every view's tests read, and the widths they set; the
/// device page's tests read them too.
#[cfg(test)]
mod tests {
    use super::*;
    use terminal_kit::Exit;

    const RECORD: &str = include_str!("../../tests/network.json");

    pub(crate) fn network() -> Network {
        serde_json::from_str(RECORD).expect("the record reads")
    }

    /// Four seconds after the record was put together.
    pub(crate) fn now() -> u64 {
        network().collected_at + 4
    }

    pub(crate) const ROOMS: [Room; 4] = [
        Room::Cells(80),
        Room::Cells(100),
        Room::Cells(200),
        Room::Unbounded,
    ];

    #[test]
    fn home_says_how_each_source_answers_and_what_the_devices_do() {
        let network = network();
        for room in ROOMS {
            let text = home(&network, now(), &Pen::plain(), room);
            assert_eq!(layout::overrun(&text, room), None);
            assert!(text.starts_with("home network · read 4 s ago"), "{text}");
            // Read as words, since a narrow room wraps the line and the
            // longest source's name sets the column.
            let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(words.contains("modem answering"), "{text}");
            assert!(
                words.contains(
                    "24 devices: a modem, a router, 3 access points, a switch, a receiver, a \
                     printer, a television, a thermostat, a game console and 14 clients"
                ),
                "{text}"
            );
            assert!(
                !text.contains("net devices"),
                "the page ends on other places to look, which are help's to say: {text}"
            );
        }
    }

    #[test]
    fn home_says_whats_worth_a_look_in_nets_words_and_the_internet_apart() {
        let network = network();
        for room in [Room::Cells(60), Room::Cells(100), Room::Unbounded] {
            let text = home(&network, now(), &Pen::plain(), room);
            assert_eq!(layout::overrun(&text, room), None);
            let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
            let worth = words
                .find("WORTH A LOOK")
                .expect("the view says what's worth a look");
            let internet = words.find("THE INTERNET").expect("and the internet apart");
            assert!(worth < internet, "the faults come first: {text}");
            let mut last = worth;
            for said in [
                "lost The modem's downstream channel 16 has lost 878",
                "heavy unknown computer 1 is using 83% of the internet's speed up",
                "weak laptop computer 1 has a weak signal to Study",
            ] {
                let at = words
                    .find(said)
                    .unwrap_or_else(|| panic!("{said:?}: {text}"));
                assert!(
                    last < at && at < internet,
                    "{said:?} is a fault, worst first: {text}"
                );
                last = at;
            }
            assert!(
                text.contains("\n\nThe internet is the narrowest point up"),
                "each way's ceiling stands apart: {text}"
            );
            let up = words
                .find("The internet is the narrowest point up for every device")
                .expect("the line's ceiling is said");
            assert!(internet < up, "the ceiling is the internet's: {text}");
            let mut last = up;
            for said in [
                "What the line carried over the last day:",
                "down 167 GB, averaging 14.9 Mb/s, 4% of its speed; 28.1 Mb/s in its busiest \
                 hour",
                "up 72.7 GB, averaging 6.46 Mb/s, 54% of its speed; 10.8 Mb/s in its busiest \
                 hour",
            ] {
                let at = words
                    .find(said)
                    .unwrap_or_else(|| panic!("{said:?}: {text}"));
                assert!(last < at, "{said:?} follows the ceilings: {text}");
                last = at;
            }
        }
    }

    #[test]
    fn a_network_with_nothing_worth_a_look_says_nothing_of_it() {
        let mut network = network();
        network.concerns.clear();
        let text = home(&network, now(), &Pen::plain(), Room::Unbounded);
        assert!(!text.contains("WORTH A LOOK"), "{text}");
        assert!(
            text.contains("THE INTERNET\nWhat the line carried"),
            "the internet says only its day: {text}"
        );
        if let Some(internet) = network.internet.as_mut() {
            internet.carried = None;
        }
        let text = home(&network, now(), &Pen::plain(), Room::Unbounded);
        assert!(!text.contains("THE INTERNET"), "{text}");
    }

    #[test]
    fn a_source_not_answering_says_for_how_long() {
        let mut network = network();
        let modem = &mut network.sources[1];
        assert_eq!(modem.name, "modem", "the record's second source moved");
        modem.state = SourceState::SignedOut;
        modem.since = Some(network.collected_at - 125);
        modem.reason = Some("no password released for it yet".to_owned());
        let text = home(&network, now(), &Pen::plain(), Room::Unbounded);
        let line = text
            .lines()
            .find(|line| line.starts_with("modem"))
            .expect("the modem's source has a line");
        assert!(line.contains("signed out"), "{line:?}");
        assert!(line.contains("no password released"), "{line:?}");
        assert!(line.contains("2 m 9 s"), "{line:?}");
    }

    #[test]
    fn every_device_is_a_line_of_its_table_under_its_labels() {
        let network = network();
        for room in ROOMS {
            let text = devices(&network, now(), &Pen::plain(), room);
            assert_eq!(layout::overrun(&text, room), None);
            let lines: Vec<&str> = text.lines().collect();
            let head = lines
                .iter()
                .position(|line| line.starts_with("DEVICE"))
                .expect("the table has its labels");
            let roles = lines[head].find("ROLES").expect("roles has a label");
            for (line, device) in lines[head + 1..].iter().zip(&network.devices) {
                assert!(line.starts_with(&device.name), "{line:?}");
                assert_eq!(
                    // Past the name, which may hold a role's word, as a
                    // device named for its role does.
                    line[device.name.len()..]
                        .find(&roles_of(device))
                        .map(|at| at + device.name.len()),
                    Some(roles),
                    "{device:?}'s roles aren't under their label: {line:?}"
                );
            }
        }
    }

    #[test]
    fn a_narrow_terminal_drops_the_model_before_the_address() {
        let text = devices(&network(), now(), &Pen::plain(), Room::Cells(50));
        assert_eq!(layout::overrun(&text, Room::Cells(50)), None);
        assert!(!text.contains("MODEL"), "{text}");
        assert!(text.contains("ROLES"), "{text}");
    }

    #[test]
    fn a_device_is_found_by_its_name_in_any_case_or_its_id() {
        let network = network();
        assert_eq!(
            find(&network, "study").map(|d| &d.id),
            Ok(&"eero:2002".to_owned())
        );
        assert_eq!(
            find(&network, "modem").map(|d| &d.id),
            Ok(&"modem".to_owned())
        );
        assert_eq!(
            find(&network, "eero:2003").map(|d| &d.name),
            Ok(&"Hall".to_owned())
        );
    }

    #[test]
    fn a_device_is_found_by_any_of_its_addresses() {
        let network = network();
        assert_eq!(
            find(&network, "10.0.0.88").map(|d| &d.name),
            Ok(&"Study".to_owned())
        );
        assert_eq!(
            find(&network, "fe80::3").map(|d| &d.id),
            Ok(&"mac:02:00:00:00:00:05".to_owned()),
            "a second address doesn't find its device"
        );
    }

    #[test]
    fn a_name_two_devices_share_is_refused_with_where_each_is() {
        let network = network();
        let failure = find(&network, "phone 1").expect_err("two phones are called phone 1");
        assert_eq!(failure.exit, Exit::Usage, "{failure:?}");
        assert_eq!(
            failure.why.as_deref(),
            Some(&*format!(
                "10.0.0.40 on Study, id mac:02:00:00:00:00:03{ITEMS}\
                 10.0.0.23 on Hall, id mac:02:00:00:00:00:05"
            )),
            "each isn't told by where it is and the id a try line reads: {failure:?}"
        );
        assert_eq!(
            failure.then.as_deref(),
            Some("net devices mac:02:00:00:00:00:03"),
            "the try-line isn't the first one's id, which a lease can't move: {failure:?}"
        );
        assert_eq!(
            find(&network, "mac:02:00:00:00:00:05").map(|d| &d.name),
            Ok(&"phone 1".to_owned())
        );
    }

    #[test]
    fn an_id_two_devices_bear_is_refused_and_each_named_by_what_picks_it_out() {
        let mut network = network();
        let at = |network: &Network, id: &str| {
            let found = network.devices.iter().position(|device| device.id == id);
            found.expect("a phone")
        };
        let (first, second) = (
            at(&network, "mac:02:00:00:00:00:03"),
            at(&network, "mac:02:00:00:00:00:05"),
        );
        let id = "mac:02:00:00:00:00:03";
        network.devices[second].id = id.to_owned();
        network.devices[second].name = "Hall phone".to_owned();
        let failure = find(&network, id).expect_err("two phones bear the id");
        assert_eq!(
            (
                failure.exit,
                failure.why.as_deref(),
                failure.then.as_deref()
            ),
            (
                Exit::Usage,
                Some(&*format!(
                    "phone 1 at 10.0.0.40{ITEMS}Hall phone at 10.0.0.23"
                )),
                Some("net devices")
            ),
            "a shared id reached one of its bearers, or said them by it: {failure:?}"
        );
        // Each word `naming` gives is taken back to that very phone.
        let reaches = |network: &Network, index: usize, word: &str| {
            let device = &network.devices[index];
            assert_eq!(
                naming(network, device),
                word,
                "{} is named otherwise",
                device.name
            );
            let found = find(network, word).expect("its word finds a device");
            assert!(
                std::ptr::eq(found, device),
                "{word} reached the other phone"
            );
        };
        reaches(&network, second, "Hall phone");
        reaches(&network, first, "phone 1");
        network.devices[second].name = "phone 1".to_owned();
        reaches(&network, second, "10.0.0.23");
        network.devices[second].addresses = network.devices[first].addresses.clone();
        let failure = find(&network, "10.0.0.40").expect_err("two phones hold the address");
        assert_eq!(failure.exit, Exit::Usage, "{failure:?}");
        assert_eq!(
            naming(&network, &network.devices[second]),
            id,
            "an address another holds too picks nothing out"
        );
        network.devices[second].addresses.clear();
        assert_eq!(
            naming(&network, &network.devices[second]),
            id,
            "with no address of its own, its word isn't the id find refuses"
        );
    }

    #[test]
    fn a_device_calling_itself_an_absent_ones_handle_isnt_reached_by_it() {
        let mut network = network();
        for (index, handle) in ["mac:02:00:00:00:00:ee", "02:00:00:00:00:ee", "10.0.0.250"]
            .into_iter()
            .enumerate()
        {
            network.devices[index].name = handle.to_owned();
            let failure = find(&network, handle).expect_err("no device holds it");
            assert_eq!(failure.exit, Exit::NotFound, "{handle} was taken as a name");
        }
    }

    #[test]
    fn an_unknown_device_is_refused_with_the_nearest_name() {
        let network = network();
        let failure = find(&network, "Stdy").expect_err("Stdy isn't a device");
        assert_eq!(failure.exit, Exit::NotFound, "{failure:?}");
        assert_eq!(
            failure.then.as_deref(),
            Some("net devices Study"),
            "{failure:?}"
        );
        let failure = find(&network, "printr 1").expect_err("printr 1 isn't a device");
        assert_eq!(
            failure.then.as_deref(),
            Some("net devices 'printer 1'"),
            "{failure:?}"
        );
        let failure = find(&network, "garage").expect_err("garage isn't a device");
        assert_eq!(failure.then.as_deref(), Some("net devices"), "{failure:?}");
    }

    #[test]
    fn an_unknown_device_says_how_many_were_looked_among() {
        // A failure is read in three parts (docs/commands.md, Errors), and
        // until 18 December 2026 this one had no middle: what there is.
        let mut network = network();
        let on = network.devices.len();
        let failure = find(&network, "garage").expect_err("garage isn't a device");
        assert_eq!(failure.what, "no device is called garage", "{failure:?}");
        assert_eq!(
            failure.why.as_deref(),
            Some(
                format!("{on} devices are on now, and none is called garage or has that address")
                    .as_str()
            ),
            "{failure:?}"
        );
        network.devices.truncate(1);
        let failure = find(&network, "garage").expect_err("garage isn't a device");
        assert_eq!(
            failure.why.as_deref(),
            Some("1 device is on now, and it isn't called garage"),
            "{failure:?}"
        );
        network.devices.clear();
        let failure = find(&network, "garage").expect_err("garage isn't a device");
        assert_eq!(
            failure.why.as_deref(),
            Some("no device is on now"),
            "{failure:?}"
        );
    }

    #[test]
    fn a_nearest_name_two_devices_share_leads_to_the_refusal_telling_them_apart() {
        let network = network();
        let failure = find(&network, "phon 1").expect_err("phon 1 isn't a device");
        assert_eq!(
            failure.then.as_deref(),
            Some("net devices 'phone 1'"),
            "the first phone's id chose for the reader: {failure:?}"
        );
        let failure = find(&network, "pho").expect_err("pho isn't a device");
        assert_eq!(
            failure.then.as_deref(),
            Some("net devices 'phone 1'"),
            "a shared name isn't offered for a word it starts with: {failure:?}"
        );
        let mut network = network;
        for device in &mut network.devices {
            if device.name == "phone 1" {
                device.name = "phone\u{2800}1".to_owned();
            }
        }
        let failure = find(&network, "phone\u{2800}11").expect_err("it isn't a device");
        assert_eq!(
            failure.then.as_deref(),
            Some("net devices"),
            "a shared name drawn as another, or the first one's id, was offered: {failure:?}"
        );
    }

    #[test]
    fn a_nearest_name_that_draws_otherwise_is_offered_as_its_id() {
        let mut network = network();
        let study = network
            .devices
            .iter()
            .position(|device| device.name == "Study")
            .expect("the study's eero");
        // Its y is Cyrillic, which draws as the Latin one.
        network.devices[study].name = "Stud\u{443}".to_owned();
        let id = network.devices[study].id.clone();
        let failure = find(&network, "Stud\u{443}y").expect_err("it isn't a device");
        assert_eq!(
            failure.then,
            Some(format!("net devices {id}")),
            "a name that may draw as another device's was offered: {failure:?}"
        );
    }

    #[test]
    fn a_shared_name_is_told_apart_so_pasting_it_runs_nothing_else() {
        let mut network = network();
        network.devices[0].addresses.clear();
        network.devices[0].id = "dev;reboot".to_owned();
        let name = network.devices[0].name.clone();
        network.devices[1].name.clone_from(&name);
        let failure = find(&network, &name).expect_err("two share the name");
        assert_eq!(
            failure.then.as_deref(),
            Some("net devices 'dev;reboot'"),
            "{failure:?}"
        );
    }

    #[test]
    fn a_nearest_name_is_suggested_so_pasting_it_runs_nothing_else() {
        let mut network = network();
        network.devices[0].name = "Study;reboot".to_owned();
        let failure = find(&network, "Study;rebot").expect_err("it isn't a device");
        assert_eq!(
            failure.then.as_deref(),
            Some("net devices 'Study;reboot'"),
            "{failure:?}"
        );
    }

    #[test]
    fn a_device_answers_whole_with_its_source_detail_as_said() {
        let network = network();
        let study = find(&network, "Study").expect("the study's eero");
        let answer = device_json(&network, study);
        assert_eq!(answer["schema"], "net.device/1", "{answer}");
        assert_eq!(
            answer["device"]["detail"]["eero"], study.detail["eero"],
            "the eero's detail wasn't kept whole"
        );
        assert_eq!(
            answer["collected_at"],
            time::rfc3339(1_794_702_033),
            "{answer}"
        );
        assert_eq!(
            answer["links"].as_array().map(Vec::len),
            Some(10),
            "{answer}"
        );
        // Present and null, not left out, so a reader tells a device
        // only on the network from an answer of a net without the field.
        assert_eq!(
            answer.get("home"),
            Some(&Value::Null),
            "an eero, only on the network, named a place in the house"
        );
        let thermostat = find(&network, "thermostat 1").expect("the thermostat");
        assert_eq!(
            device_json(&network, thermostat)["home"],
            "home devices 'thermostat 1'",
            "the thermostat's answer didn't name the line to its place in the house"
        );
    }

    #[test]
    fn every_time_an_answer_gives_is_rfc_3339() {
        let answer = home_json(&network());
        assert_eq!(answer["schema"], crate::model::SCHEMA, "{answer}");
        assert!(answer["sources"][0]["read_at"].is_string(), "{answer}");
        let modem = &answer["devices"][0]["modem"]["log"][0];
        assert!(
            modem["at"].as_str().is_some_and(|at| at.ends_with('Z')),
            "{modem}"
        );
        let devices = devices_json(&network());
        assert!(devices["collected_at"].is_string(), "{devices}");
    }
}
