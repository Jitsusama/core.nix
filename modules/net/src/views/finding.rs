//! The device a word names, for `net devices NAME` and each command that
//! acts on one: by id, address or name, telling apart devices that share
//! a name, and refusing one off the network as off.

use terminal_kit::layout::ITEMS;
use terminal_kit::{Exit, Failure, flags};

use super::{count, offline, touching};
use crate::model::{Device, Network, Offline};

/// One of several devices sharing a name, told apart as a person would:
/// its first address and what it reaches the network through, where the
/// record says them, then its id, so the try line under them, which
/// names the first by its id, reads against the listing, and the others
/// have a word no lease moves too. One of several bearing an id is said
/// by its name and address instead, the two that differ: the id is the
/// word refused, and a link names its ends by id, so it can't be told
/// from its namesake's.
fn told_apart(network: &Network, device: &Device) -> String {
    if !alone(network, device) {
        let name = terminal_kit::layout::spaced(&device.name);
        return match device.addresses.first() {
            Some(address) => format!("{name} at {address}"),
            None => name,
        };
    }
    let mut links = touching(network, device);
    let through = links.find_map(|link| {
        let other = if link.a.device == device.id {
            &link.b
        } else {
            &link.a
        };
        network.devices.iter().find(|each| each.id == other.device)
    });
    let place: Vec<String> = device
        .addresses
        .first()
        .cloned()
        .into_iter()
        .chain(through.map(|through| format!("on {}", through.name)))
        .collect();
    let id = format!("id {}", device.id);
    if place.is_empty() {
        id
    } else {
        format!("{}, {id}", place.join(" "))
    }
}

/// The refusal of a word several devices answer to, saying where each
/// one is.
fn several(network: &Network, many: &[&Device], said: String) -> Failure {
    let each: Vec<String> = many
        .iter()
        .map(|device| told_apart(network, device))
        .collect();
    Failure::new(Exit::Usage, said).because(each.join(ITEMS))
}

/// The word that picks out one device of several: its first address, as
/// a person reads and types it, unless another device answers there too,
/// and then its id.
fn picking(network: &Network, device: &Device) -> String {
    device
        .addresses
        .first()
        .filter(|address| {
            network
                .devices
                .iter()
                .filter(|each| each.addresses.contains(address))
                .count()
                == 1
        })
        .unwrap_or(&device.id)
        .clone()
}

/// The widest name a line to type names a device by, in cells, quoted.
/// The longest line a device's page draws with it, `home devices WORD
/// apps`, is 18 cells besides the word, beside an 11-cell label column
/// (`its place`, `its entry`), so at 32 it stays on one row of a page 61
/// cells wide or wider; past that the page breaks it across rows or
/// shortens it, and neither finds the device again.
const NAMED_UP_TO: usize = 32;

/// The word a line to type names `device` by, so the line finds it again:
/// its name, where `find_at` takes that name back to this very device
/// (itself, not one bearing its id), it reads as no handle, every
/// character of it draws as itself, it's short enough to sit on one row,
/// and it isn't read as an option; otherwise its id. A name two devices
/// share in any case, one spelling an id or address in any case, one
/// opening with a hyphen or with a space at an end, or one holding a
/// character `drawn` doesn't take, each falls back, so a line handed on
/// reaches this device and no other. The id rather than an address,
/// since `find_at` takes an id first and an id never moves, where a
/// leased address can be another device's by the time a kept line runs;
/// an address only where the id is another device's too, as two eero
/// nodes eero gave no id share one.
#[must_use]
pub fn naming(network: &Network, device: &Device) -> String {
    let name = device.name.as_str();
    let finds = find(network, name).is_ok_and(|found| std::ptr::eq(found, device));
    if finds && !handle(name) && !spells_one(network, name) && typable(name) {
        name.to_owned()
    } else {
        identifying(network, device)
    }
}

/// The word that names `device` whatever it's called: its id, or where
/// another device bears that id too, the word that picks it out of them.
/// Apart from `naming`, since the refusal of a shared name names the
/// first one by it, and `naming` reaches that refusal through `find`.
fn identifying(network: &Network, device: &Device) -> String {
    if alone(network, device) {
        device.id.clone()
    } else {
        picking(network, device)
    }
}

/// Whether `word` reads as a handle rather than a name: an IP address, a
/// hardware address bare, or an id net gives by one (`mac:`, `eero:`),
/// in any case. `find_at` takes no device by such a name, so one that
/// calls itself an absent device's handle isn't reached by the line the
/// absent device's page handed on.
fn handle(word: &str) -> bool {
    let opens = |start: &str| {
        word.get(..start.len())
            .is_some_and(|said| said.eq_ignore_ascii_case(start))
    };
    let pairs: Vec<&str> = word.split(':').collect();
    word.parse::<std::net::IpAddr>().is_ok()
        || opens("mac:")
        || opens("eero:")
        || (pairs.len() == 6
            && pairs
                .iter()
                .all(|pair| pair.len() == 2 && pair.chars().all(|c| c.is_ascii_hexdigit())))
}

/// Whether `name` spells, in any case, a device's id or address or an
/// off device's id, which `find_at` matches as written: typed again in
/// the other case it would reach that one.
fn spells_one(network: &Network, name: &str) -> bool {
    let spells = |word: &String| word.eq_ignore_ascii_case(name);
    network
        .devices
        .iter()
        .any(|device| spells(&device.id) || device.addresses.iter().any(spells))
        || network.offline.iter().any(|off| spells(&off.id))
}

/// Whether no other device bears `device`'s id.
fn alone(network: &Network, device: &Device) -> bool {
    network
        .devices
        .iter()
        .filter(|each| each.id == device.id)
        .count()
        == 1
}

/// Whether a name can stand in a line to type as itself: every character
/// of it draws as itself, it's short enough to sit on one row, it isn't
/// read as an option, and no space at an end makes it a twin of the name
/// without, which nothing on a page tells apart.
fn typable(name: &str) -> bool {
    let quoted = terminal_kit::failure::shell_word(name);
    terminal_kit::layout::typed(&quoted).is_some()
        && name.chars().all(drawn)
        && terminal_kit::layout::width(&quoted) <= NAMED_UP_TO
        && !name.starts_with(['-', ' '])
        && !name.ends_with(' ')
}

/// Whether a character of a name draws as itself: a printable ASCII
/// one, a Latin letter with its accent drawn on it (the Latin-1 and
/// Extended-A letters but those that pass for others: the dotless i,
/// the IJ and OE ligatures, kra, 'n and long s, for i, ij, oe, k, 'n and
/// f; the capital D with stroke, for the eth; and d, L, l and t with a
/// caron drawn as an apostrophe), or a CJK ideograph, kana or Hangul
/// syllable. Anything else names the device by its id: a control, a
/// mark, joiner or blank of no width, a private or unassigned character,
/// a blank letter that draws as a space (braille's empty pattern, the
/// Hangul fillers), and a letter or sign that draws as a Latin one
/// (Cyrillic and Greek o, the Kelvin sign, a right quote for an
/// apostrophe, a fullwidth form), so a word typed again off the page
/// finds the device it was read beside. A list of what is taken rather
/// than of what is refused, since no table of look-alikes ends; it
/// narrows them rather than ending them, as a few kana and ideographs
/// pass for each other (カ and 力), and a font may draw I as l.
fn drawn(c: char) -> bool {
    matches!(
        c,
        ' '..='~'
            | '\u{c0}'..='\u{d6}'
            | '\u{d8}'..='\u{f6}'
            | '\u{f8}'..='\u{10e}'
            | '\u{111}'..='\u{130}'
            | '\u{134}'..='\u{137}'
            | '\u{139}'..='\u{13c}'
            | '\u{13f}'..='\u{148}'
            | '\u{14a}'..='\u{151}'
            | '\u{154}'..='\u{164}'
            | '\u{166}'..='\u{17e}'
            | '\u{3041}'..='\u{3096}'
            | '\u{30a1}'..='\u{30fa}'
            | '\u{30fc}'
            | '\u{3400}'..='\u{4dbf}'
            | '\u{4e00}'..='\u{9fff}'
            | '\u{ac00}'..='\u{d7a3}'
    )
}

/// The refusal of a `word` no device answered to, among `on` of them.
fn missed(on: usize, word: &str) -> Failure {
    Failure::new(Exit::NotFound, format!("no device is called {word}"))
        .because(looked_among(on, word))
}

/// Why no device answered to `word`: how many were looked among, so a
/// miss says what there is between what was asked and what to try
/// (docs/commands.md, Errors). One device has only its name to miss by,
/// and none on now is said as that.
fn looked_among(on: usize, word: &str) -> String {
    match on {
        0 => "no device is on now".to_owned(),
        1 => format!("1 device is on now, and it isn't called {word}"),
        many => format!(
            "{} devices are on now, and none is called {word} or has that address",
            count(many as u64)
        ),
    }
}

/// `find_at` as of the record's own read: a line's word as a reader
/// would run it now, and the tests'.
pub fn find<'a>(network: &'a Network, word: &str) -> Result<&'a Device, Failure> {
    find_at(network, word, network.collected_at)
}

/// The device a word names: its id first, so a try line naming a device
/// by its id reaches it, then any of its addresses or a hardware one in
/// any case, then its name in any case. Two devices can share a name, as
/// eero gives two phones the same one, and then the word is refused with
/// where each one is and its id, offering the first one's id to choose
/// by, as `naming` names a device whose name another shares. An id two
/// bear, as eero nodes eero gave none share one, or an IP address two
/// hold, is refused the same way rather than taken to the first of them;
/// a word that reads as a handle is never taken as a name. One off
/// the network is refused as off, since when as of `now`: by its id or
/// a hardware address before any name of a device on, as eero's finder
/// does, so a device on whose name spells an off one's address isn't
/// taken for it, and by its own name only after.
pub fn find_at<'a>(network: &'a Network, word: &str, now: u64) -> Result<&'a Device, Failure> {
    /// The start of the id net gives a device by its hardware address.
    const MAC: &str = "mac:";
    let devices = &network.devices;
    // A hardware address is found bare or as the id net gave it, so an
    // id said while a console was off still finds it once its address
    // is another's too, docked; `mac:` in any case, as the address is.
    let hardware = word
        .get(..MAC.len())
        .filter(|start| start.eq_ignore_ascii_case(MAC))
        .and_then(|_| word.get(MAC.len()..))
        .unwrap_or(word);
    let at = |device: &&Device| {
        device.addresses.iter().any(|address| address == word)
            || device
                .macs
                .iter()
                .any(|mac| mac.eq_ignore_ascii_case(hardware))
    };
    let bearing: Vec<&Device> = devices.iter().filter(|device| device.id == word).collect();
    match bearing.as_slice() {
        [device] => return Ok(device),
        [_, ..] => {
            let said = format!("{} devices have the id {word}", count(bearing.len() as u64));
            return Err(several(network, &bearing, said).try_this("net devices"));
        }
        [] => {}
    }
    let holding: Vec<&Device> = devices
        .iter()
        .filter(|device| device.addresses.iter().any(|address| address == word))
        .collect();
    if holding.len() > 1 {
        let said = format!(
            "{} devices have the address {word}",
            count(holding.len() as u64)
        );
        return Err(several(network, &holding, said).try_this("net devices"));
    }
    if let Some(device) = devices.iter().find(at) {
        return Ok(device);
    }
    let addressed = |off: &Offline| {
        off.id == word
            || off
                .macs
                .iter()
                .any(|mac| mac.eq_ignore_ascii_case(hardware))
    };
    if let Some(off) = offline::refusal(network, now, addressed) {
        return Err(off);
    }
    // A handle no device holds now is no name, so a device calling itself
    // an absent one's isn't reached by the line kept for that one.
    let sharing: Vec<&Device> = devices
        .iter()
        .filter(|device| !handle(word) && device.name.eq_ignore_ascii_case(word))
        .collect();
    match sharing.as_slice() {
        [device] => return Ok(device),
        [first, ..] => {
            let said = format!("{} devices are called {word}", count(sharing.len() as u64));
            return Err(several(network, &sharing, said).try_this(format!(
                "net devices {}",
                terminal_kit::failure::shell_word(&identifying(network, first))
            )));
        }
        [] => {}
    }
    if let Some(off) = offline::refusal(network, now, |off| off.name.eq_ignore_ascii_case(word)) {
        return Err(off);
    }
    // Each name once, so a name several share is still offered for a
    // word it starts with, as `nearest` offers a start held by one alone.
    // A handle-shaped name is no name, and offering it would name its
    // device by asking this again.
    let mut names: Vec<String> = Vec::new();
    let unhandled = devices.iter().filter(|device| !handle(&device.name));
    for name in unhandled.map(|device| device.name.to_lowercase()) {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let failure = missed(devices.len(), word);
    let near = flags::nearest(&word.to_lowercase(), &names).and_then(|near| {
        devices
            .iter()
            .find(|device| device.name.to_lowercase() == near)
    });
    // The nearest is named as every line names a device, so a name that
    // spells another device's address or draws otherwise isn't offered;
    // but a name several share, where it draws as itself and reaches the
    // refusal that tells them apart, is offered as itself, rather than
    // the first one's id choosing for the reader, and else none is.
    let shared = |device: &Device| {
        devices
            .iter()
            .filter(|each| each.name.eq_ignore_ascii_case(&device.name))
            .count()
            > 1
    };
    let refused =
        |device: &Device| typable(&device.name) && find_at(network, &device.name, now).is_err();
    Err(match near {
        Some(device) if shared(device) && !refused(device) => failure.try_this("net devices"),
        Some(device) if shared(device) => failure.try_this(format!(
            "net devices {}",
            terminal_kit::failure::shell_word(&device.name)
        )),
        Some(device) => failure.try_this(format!(
            "net devices {}",
            terminal_kit::failure::shell_word(&naming(network, device))
        )),
        None => failure.try_this("net devices"),
    })
}
