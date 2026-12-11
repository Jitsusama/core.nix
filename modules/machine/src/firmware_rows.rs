//! Firmware's rows and headline, ready for the launcher, from the
//! daemon's firmware records, fwupd's own answers (`firmware.rs`): each
//! device fwupd lists, those with an update offered first, then in the
//! order held, each holding its Install and its Version a step in, its
//! drawer saying everything fwupd says of it and of what's offered; then
//! Security, fwupd's rating of the machine's own firmware, each attribute
//! the level is made of a step in, with what fixes it. The headline says
//! "up to date" or how many updates are ready. They take the launcher's
//! `Firmware.qml` and `Firmware.js` across whole (VKCF3Z's rulings,
//! 2026-10-29 to 2026-11-09), and every word is words.json's.
//!
//! An act that can't be taken back (Install, Secure It, Undo It, Reboot
//! Into Firmware Setup) asks once: its row holds one row inside, `sure`,
//! naming what it does, whose Return asks the daemon's act (Y2YBTS,
//! 2026-11-11). While an act goes its row says so and asks nothing, and
//! once it ends it says how until the place is no longer watched
//! ([`Acting`]), as the launcher kept it until it shut.
//!
//! Long because each of Firmware's four kinds of row, its drawers and its
//! acts are one place's, worded from one record, and its cases beside
//! them; split by kind, each would carry the same helpers again.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::rows::{Made, Ready, item};
use crate::words::Words;

/// The place the launcher shows these rows in.
pub const PLACE: &str = "firmware";
/// A device fwupd keeps from people, as it does each region of the BIOS's
/// flash chip and the Secure Boot keys, which it updates only as a whole.
/// It hides one for as long as anything holds its update back too, the
/// charger unplugged or the lid shut, and one whose update is in and
/// waits for the restart, until the restart flashes it: one hidden is
/// listed where something says why, unless what says it is a problem
/// that keeps it from people for good (`shown_though_hidden`).
const HIDDEN: &str = "updatable-hidden";
/// The problems fwupd names of a device for its own update: one staged,
/// and one going in.
const OWN: [&str; 2] = ["update-pending", "update-in-progress"];
/// The problem fwupd names of the lesser of two devices it takes for
/// one, as a device two of its plugins both find is
/// (`fu_engine_ensure_device_problem_priority_full`): the other is the
/// row, so with nothing offered this one is none.
const TWIN: &str = "lower-priority";
/// The problems fwupd names that stand for as long as the device is as
/// it is, where the rest come and go with the charger, the lid or an
/// update. Its plugins give them to a device nobody updates, as a flash
/// region locked against writing, and to an ordinary one alike, as a
/// dock's hub that is locked or a Secure Boot list under an insecure
/// platform key (the callers of `fu_device_add_problem` in fwupd's
/// source, read 2026-12-11), so the name tells the two apart by
/// nothing: a device hidden for one with nothing offered is left out
/// only where fwupd knows no firmware for it either (`KNOWN`).
const STANDING: [&str; 4] = [
    "is-emulated",
    "missing-license",
    "insecure-platform",
    "firmware-locked",
];
/// How the daemon names a problem its table doesn't know, ahead of its
/// bit (`firmware.rs`). With nothing offered one is taken as standing:
/// the three newest the table knows all stand, and taken as passing,
/// the next fwupd names of a flash region made it a row for good with
/// a raw key for why (a council, 2026-12-11).
const NEWER: &str = "problem-";
/// fwupd's flag for a device it knows firmware for, newer or not
/// (`fu_engine_ensure_device_supported`): the laptop's BIOS has it and
/// its flash region, locked, hasn't (a read of it, 2026-12-11).
const KNOWN: &str = "supported";
/// An update that finishes only at a restart, as the BIOS's does.
const AT_RESTART: &str = "needs-reboot";
/// What fwupd names a vendor it doesn't know.
const UNKNOWN: &str = "Unknown";
/// What fwupd's history says of an update that's in but finishes at a
/// restart: pending, as a BIOS's capsule is until the restart flashes it,
/// or needing a reboot.
const AT_THE_RESTART: [&str; 2] = ["pending", "needs-reboot"];
/// What it says of one that didn't go in.
const FAILED: [&str; 2] = ["failed", "failed-transient"];
/// The characters release notes escape, and what each is, the ampersand
/// last so nothing is unescaped twice.
const ESCAPED: [(&str, &str); 7] = [
    ("&lt;", "<"),
    ("&gt;", ">"),
    ("&quot;", "\""),
    ("&#39;", "'"),
    ("&apos;", "'"),
    ("&nbsp;", " "),
    ("&amp;", "&"),
];
/// The tags of release notes that break a line, opening or closing.
const BREAKS: [&str; 5] = ["li", "p", "ul", "ol", "br"];
/// fwupd's highest level, whose protections are each of those levels' and
/// none above.
const TOP_LEVEL: u64 = 5;
/// What fixes a failing attribute, by fwupd's flag for it: a setting in
/// the firmware's setup, one in the system, or an update from its maker.
const FIXES: [(&str, &str); 3] = [
    ("action-config-fw", "setup"),
    ("action-config-os", "system"),
    ("action-contact-oem", "maker"),
];
/// The least an install is waited for, in minutes: long enough for a
/// polkit prompt Joel is answering and an update fwupd says nothing of
/// the length of.
const INSTALL_PATIENCE_MIN: u64 = 30;
/// A security attribute's fix or undo is one call fwupd answers at once
/// (`fu_util_security_fix` in fwupd 2.1.9), so two minutes is a polkit
/// prompt left unanswered, not a change still going in; the restart into
/// setup is waited for as long.
const CHANGE_PATIENCE_MIN: u64 = 2;
/// The units bytes are said in, a thousand apart, as the files and
/// Programs say them (VKCF3Z, 2026-11-07).
const BYTES: [&str; 6] = ["B", "kB", "MB", "GB", "TB", "PB"];
/// Past this a figure rounds to four digits, so it takes the next unit.
const ROUNDS_UP: f64 = 999.5;
/// The parts of a side or note said in one.
const DOT: &str = " \u{b7} ";

/// How Firmware's acts stand, as the daemon runs them: the one going, and
/// how each since the place was watched ended, each by its act and what
/// it acts on, as "install:<device>", "fix:<attribute>",
/// "undo:<attribute>" or "setup"; and the installs stopped waiting for
/// that no answer of fwupd's asked for since has spoken of (`unread`),
/// each by the number of its stop, so an answer asked for before a
/// later stop of the same install is told from one asked for after.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Acting {
    pub going: Option<String>,
    pub ended: BTreeMap<String, Ended>,
    pub unread: BTreeMap<String, u64>,
    /// How many installs the daemon has stopped waiting for.
    stops: u64,
    /// Each device the last answer of fwupd's that listed its devices
    /// named, by its id, and whether it named an update in progress on
    /// it (`read`). An install is judged by this and not by the records
    /// the rows are made of, which an ask fwupd failed to list its
    /// devices for leaves with none: judged by those, one failed ask
    /// read every install stopped waiting for as let go of by fwupd
    /// (a council, 2026-12-11).
    listed: BTreeMap<String, bool>,
}

impl Acting {
    /// Begins the act `key`, unless one goes already: how it ended
    /// before is no longer so.
    pub fn begin(&mut self, key: &str) -> bool {
        if self.going.is_some() {
            return false;
        }
        self.going = Some(key.to_owned());
        self.ended.remove(key);
        self.unread.remove(key);
        true
    }

    /// Ends the act going, keeping how it ended while Firmware's rows
    /// are `watched`: a launcher opened after has nothing to be told of
    /// it. But an install the daemon stopped waiting for is kept
    /// watched or not, where fwupd last listed its device: fwupd may go
    /// on with that, and the launcher opened next is told it is this
    /// daemon's own, where unkept it read as another's. A wait of half
    /// an hour or more most often runs out with the launcher shut (a
    /// council, 2026-12-11).
    ///
    /// Only an install outlasts its watch. A fix, an undo or a setup
    /// the daemon stopped waiting for is a prompt left unanswered,
    /// which fwupd goes on with nothing of: kept unwatched as any
    /// stopped act was, it was said or not by which watch came next,
    /// and a client naming devices fwupd lists none of grew what is
    /// kept with nothing watching (a second council that day).
    pub fn end(&mut self, key: String, how: Ended, watched: bool) {
        self.going = None;
        let outlasts = matches!(how, Ended::Stopped(_))
            && (key.strip_prefix("install:")).is_some_and(|id| self.listed.contains_key(id));
        if outlasts {
            self.stops += 1;
            self.unread.insert(key.clone(), self.stops);
        }
        if watched || outlasts {
            self.ended.insert(key, how);
        }
    }

    /// Takes an answer of fwupd's that listed its devices, as `records`,
    /// to an ask begun with `stopped` unread: it speaks now of each of
    /// those installs whose device it lists. One stopped while the ask
    /// went is left unread, since the answer may be from before it, and
    /// so is one begun and stopped again in that time, whose key the
    /// ask began with: it is told by its stop's number. One whose
    /// device the answer leaves out is left unread too, as a dock
    /// listed anew mid-write is, until an answer lists it: for a
    /// device that never returns that keeps one end, which no row
    /// says.
    pub fn read(&mut self, stopped: &BTreeMap<String, u64>, records: &[Value]) {
        let named = |record: &Value| {
            let going = holds(record, "problems", "update-in-progress");
            Some((record["id"].as_str()?.to_owned(), going))
        };
        self.listed = records.iter().filter_map(named).collect();
        let listed = &self.listed;
        let spoken_of = |key: &str| {
            let device = key.strip_prefix("install:");
            device.is_some_and(|id| listed.contains_key(id))
        };
        self.unread
            .retain(|key, stop| stopped.get(key) != Some(stop) || !spoken_of(key));
    }

    /// Lets go of how each act ended, as Firmware's rows stop being
    /// watched, but an install the daemon stopped waiting for while
    /// fwupd, by the last answer that listed its devices, names an
    /// update in progress on its device still. Let go with the rest,
    /// that install read as another's to the launcher opened next,
    /// which is how a long one is most often met: asked, the launcher
    /// shut, and looked at again later (a council, 2026-12-11). Once
    /// fwupd names none it has nothing left to claim and goes as the
    /// others do.
    ///
    /// One still `unread` is kept whatever that answer said. fwupd is
    /// asked only while Firmware is watched, so with the launcher shut
    /// its answer is what it said before: judged by that, an install
    /// asked and left before fwupd named it was let go at the next
    /// watch of anything, and read as another's after all (a second
    /// council that day). It is judged once an answer asked for since
    /// speaks of it.
    pub fn let_go(&mut self) {
        let (unread, listed) = (&self.unread, &self.listed);
        self.ended.retain(|key, how| {
            matches!(how, Ended::Stopped(_))
                && key
                    .strip_prefix("install:")
                    .is_some_and(|id| unread.contains_key(key) || listed.get(id) == Some(&true))
        });
    }
}

/// How an act ended.
#[derive(Clone, Debug, PartialEq)]
pub enum Ended {
    /// It was done.
    Done,
    /// It didn't go, with what fwupd, fwupdmgr or logind said of why.
    Refused(String),
    /// The daemon stopped waiting for it after so many minutes.
    Stopped(u64),
}

/// Firmware's rows and headline from the daemon's firmware records, as
/// its acts stand. A machine whose fwupd lists no device has no rows, and
/// a headline saying nothing once fwupd has answered, its host held, so
/// the shell tells a Firmware with none from one not yet read, as a
/// place first watched after the daemon starts is answered before fwupd
/// is asked.
pub fn read(records: &[Value], acting: &Acting, words: &Words) -> Ready {
    let say = Say { words, acting };
    let devices = devices_of(records);
    let host = records
        .iter()
        .find(|record| record["key"] == "firmware:host");
    if devices.is_empty() {
        return Ready {
            rows: Vec::new(),
            head: host.map(|_| {
                json!({ "key": format!("head:{PLACE}"), "place": PLACE,
                "said": "" })
            }),
        };
    }
    let mut made: Vec<Made> = devices.iter().map(|device| say.device(device)).collect();
    if let Some(security) = host.and_then(|host| say.security(host)) {
        made.push(security);
    }
    let mut rows = Vec::new();
    crate::rows::placed(PLACE, made, None, 0, &mut rows);
    let offered = devices
        .iter()
        .filter(|device| device.offered.is_some())
        .count();
    let mut head = json!({ "key": format!("head:{PLACE}"), "place": PLACE,
        "said": say.standing(offered) });
    if offered > 0 {
        head["hue"] = json!("warning");
    }
    Ready {
        rows,
        head: Some(head),
    }
}

/// One device as Firmware shows it, from its record.
struct Device<'a> {
    record: &'a Value,
    id: &'a str,
    name: String,
    version: &'a str,
    /// The version offered, or the one installed to finish at the next
    /// restart, which is offered until then.
    offered: Option<&'a str>,
    /// The version an update installed waits for the restart to flash.
    waits: Option<&'a str>,
    restarts: bool,
    /// fwupd's words for why the last install didn't go in.
    failed: Option<&'a str>,
    /// What was said in an answer's place, where the last ask of what
    /// fwupd offers it went unanswered: what its record says is offered
    /// is then an earlier ask's answer, or nothing.
    unanswered: Option<&'a str>,
}

/// A record's text field, or "".
fn text<'a>(record: &'a Value, field: &str) -> &'a str {
    record[field].as_str().unwrap_or("")
}

/// Whether a record's list of names holds one.
fn holds(record: &Value, field: &str, name: &str) -> bool {
    record[field]
        .as_array()
        .is_some_and(|names| names.iter().any(|each| each == name))
}

/// What fwupd names as holding a device back, by its own keys.
fn problems_of(record: &Value) -> impl Iterator<Item = &str> {
    let problems = record["problems"].as_array();
    problems.into_iter().flatten().filter_map(Value::as_str)
}

/// fwupd's own words for why a device won't take an update, as a note
/// says them, or "": all it says of one it hides for a reason it has
/// no key for.
fn unnamed(record: &Value) -> String {
    reason(text(record, "update_error"))
}

/// Whether a device fwupd hides is listed all the same, which it is
/// where something says why it is hidden, but one kept from people for
/// good with nothing offered (`kept_from_people`). fwupd hides a device for
/// anything that holds its update back (`fu_device_ensure_inhibits`),
/// offered one or not, and it marks hidden what its plugins never mean
/// to show too, so the flag alone tells the two apart by nothing:
///
/// - Its update waits for the restart. fwupd turns the BIOS from
///   updatable to hidden the moment its capsule is staged, and left out
///   then, its row went just as the install ended and the headline read
///   "up to date", which read as an update that had failed (Joel,
///   2026-12-10: "a firmware update failed?").
/// - fwupd names a problem. On battery every device that wants the
///   charger is hidden, so one with nothing offered left the list each
///   time the charger came out, and one with an update read as up to
///   date (a council, 2026-12-11). With nothing offered, though, one
///   kept from people for good lists nothing, whatever else is named
///   beside it: the BIOS's flash region, hidden for being locked, was
///   a row of its own beside the BIOS for good (a council and a read
///   of the laptop, 2026-12-11).
/// - It has an update offered and fwupd says in its own words why it
///   won't go in. One offered with no word of why stays out: listed, it
///   read "ready" with an Install that asked, for a device fwupd would
///   refuse (the same council).
///
/// An ask of what's offered that went unanswered is no sign here. The
/// daemon carries the device's last real answer into its record
/// (`firmware::answers::Answers`), so a held update keeps its row through a
/// slow fwupd by being offered still. Read here as a sign of its own,
/// each rule for it made a row come and go with how fwupd fared: the
/// flash region listed whenever its ask failed, then the lesser of two
/// that had words, and a device up to date and held by words alone,
/// each for good under an fwupd that answers every ask with an error
/// (two councils, 2026-12-11).
fn shown_though_hidden(device: &Device) -> bool {
    let record = device.record;
    let offered = device.offered.is_some();
    let named = problems_of(record).next().is_some();
    device.waits.is_some()
        || (named && (offered || !kept_from_people(record)))
        || (offered && !unnamed(record).is_empty())
}

/// Whether a hidden device with nothing offered is one fwupd keeps
/// from people for good, by what it names of it: the lesser of two it
/// takes for one (`TWIN`), or one held by a problem that stands, or by
/// one the daemon's table doesn't know, that fwupd knows no firmware
/// for (`STANDING`, `NEWER`, `KNOWN`). An ordinary device held the same
/// way keeps its row and its version: left out by the problem's name
/// alone, a dock's locked hub or a Secure Boot list under an insecure
/// key left the list for as long as it was up to date (a council,
/// 2026-12-11). One that names its own update staged or going in
/// (`OWN`) is never kept out: where fwupd's history can't be read,
/// that is the last sign an update is in hand.
fn kept_from_people(record: &Value) -> bool {
    let known = holds(record, "flags", KNOWN);
    let stands = |problem: &str| {
        problem == TWIN || (!known && (STANDING.contains(&problem) || problem.starts_with(NEWER)))
    };
    !problems_of(record).any(|problem| OWN.contains(&problem)) && problems_of(record).any(stands)
}

/// Each device worth listing: a named device with a version that fwupd
/// doesn't hide, or hides for a reason it says (`shown_though_hidden`),
/// those with an update first, two of one name numbered, as two USB-C
/// controllers of one dock are, so neither reads as the other.
fn devices_of(records: &[Value]) -> Vec<Device<'_>> {
    let named = records.iter().filter(|record| {
        record["kind"] == "firmware"
            && record["key"] != "firmware:host"
            && !text(record, "name").is_empty()
            && !text(record, "version").is_empty()
    });
    let shown = named
        .map(device_of)
        .filter(|device| !holds(device.record, "flags", HIDDEN) || shown_though_hidden(device));
    let (mut list, rest): (Vec<Device>, Vec<Device>) =
        shown.partition(|device| device.offered.is_some());
    list.extend(rest);
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for device in &list {
        *counts.entry(device.name.clone()).or_default() += 1;
    }
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for device in &mut list {
        if counts[&device.name] > 1 {
            let n = seen.entry(device.name.clone()).or_default();
            *n += 1;
            device.name = format!("{} {n}", device.name);
        }
    }
    list
}

fn device_of(record: &Value) -> Device<'_> {
    let last = &record["last_update"];
    let version = text(record, "version");
    let waited = last["version"].as_str().filter(|waited| !waited.is_empty());
    let waits =
        waited.filter(|waited| AT_THE_RESTART.contains(&text(last, "state")) && *waited != version);
    Device {
        record,
        id: text(record, "id"),
        name: text(record, "name").to_owned(),
        version,
        offered: record["update"]["version"].as_str().or(waits),
        waits,
        restarts: holds(record, "flags", AT_RESTART),
        failed: FAILED
            .contains(&text(last, "state"))
            .then_some(text(last, "error")),
        unanswered: (record["unanswered"] == true).then(|| text(record, "unanswered_why")),
    }
}

/// One attribute of the security level, as fwupd says it.
struct Attribute<'a> {
    said: &'a Value,
    id: &'a str,
    name: &'a str,
    /// None for one about what's running.
    level: Option<u64>,
    passed: bool,
    /// A FIXES name, or "".
    fix: &'static str,
}

impl Attribute<'_> {
    fn flagged(&self, flag: &str) -> bool {
        holds(self.said, "flags", flag)
    }
}

/// Each attribute the level is made of, one another obsoletes left out
/// as fwupd's own count leaves it, named by fwupd's summary.
fn attributes_of(host: &Value) -> Vec<Attribute<'_>> {
    let Some(said) = host["attributes"].as_array() else {
        return vec![];
    };
    said.iter()
        .filter(|one| !holds(one, "flags", "obsoleted"))
        .map(|one| {
            let id = text(one, "id");
            let name = [text(one, "summary"), text(one, "name"), id]
                .into_iter()
                .find(|name| !name.is_empty())
                .unwrap_or_default();
            Attribute {
                said: one,
                id,
                name,
                level: one["level"].as_u64(),
                passed: one["passed"] == true,
                fix: FIXES
                    .iter()
                    .find(|(flag, _)| holds(one, "flags", flag))
                    .map_or("", |(_, fix)| *fix),
            }
        })
        .collect()
}

/// fwupd's rating as it writes it, "HSI:1!", without the version it
/// appends, " (v2.1.9)": its code, its level, and whether something
/// running lowers it, the "!".
fn rating_of(security: &str) -> (String, Option<u64>, bool) {
    let trimmed = security.trim();
    let code = trimmed
        .strip_suffix(')')
        .and_then(|open| open.rfind("(v").map(|at| &open[..at]))
        .map_or(trimmed, str::trim_end);
    let mut rest = code.strip_prefix("HSI:").unwrap_or("").chars();
    let level = rest
        .next()
        .and_then(|digit| digit.to_digit(10))
        .map(u64::from);
    let lowered = level.is_some() && rest.next() == Some('!');
    (code.to_owned(), level, lowered)
}

/// Release notes as words: fwupd gives them as a little HTML, paragraphs
/// and lists, so each becomes a line of its own and nothing else is kept.
fn words_of(html: &str) -> String {
    let mut plain = String::new();
    let mut rest = html;
    while let Some(open) = rest.find('<') {
        plain.push_str(&rest[..open]);
        let Some(close) = rest[open..].find('>') else {
            rest = "";
            break;
        };
        let tag = rest[open + 1..open + close]
            .trim_start_matches(|c: char| c == '/' || c.is_whitespace())
            .split(|c: char| c.is_whitespace() || c == '/')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        if BREAKS.contains(&tag.as_str()) {
            plain.push('\n');
        }
        rest = &rest[open + close + 1..];
    }
    plain.push_str(rest);
    for (escaped, said) in ESCAPED {
        plain = plain.replace(escaped, said);
    }
    plain
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// The last line fwupdmgr, fwupd or logind said of why what it was asked
/// didn't go, as a note says it after a dot: its first letter lowered,
/// unless it opens a word in capitals, and no closing full stop (VKCF3Z,
/// 2026-11-09).
fn reason(said: &str) -> String {
    let Some(last) = said.lines().map(str::trim).rfind(|line| !line.is_empty()) else {
        return String::new();
    };
    let last = last.strip_suffix('.').unwrap_or(last);
    let mut letters = last.chars();
    let capitals = last
        .chars()
        .take(2)
        .filter(char::is_ascii_uppercase)
        .count()
        == 2;
    match letters.next() {
        Some(first) if !capitals => first.to_lowercase().chain(letters).collect(),
        _ => last.to_owned(),
    }
}

/// How many minutes an install of a device's update is waited for: twice
/// what fwupd says it takes, and never under `INSTALL_PATIENCE_MIN`.
fn install_patience(device: &Device) -> u64 {
    let minutes = device.record["update"]["install_minutes"]
        .as_u64()
        .unwrap_or(0);
    INSTALL_PATIENCE_MIN.max(minutes.saturating_mul(2))
}

/// A figure a step in that Return copies.
fn copy(id: String, name: String, said: &str) -> Made {
    Made {
        id,
        kind: "figure",
        name,
        hue: "machine",
        side: vec![item(said)],
        copies: said.to_owned(),
        ..Made::default()
    }
}

/// Firmware's words, and how its acts stand.
struct Say<'a> {
    words: &'a Words,
    acting: &'a Acting,
}

impl Say<'_> {
    fn name(&self, id: &str, fill: &[(&str, &str)]) -> String {
        self.words.name(id, fill)
    }

    fn said(&self, id: &str, phrase: &str, fill: &[(&str, &str)]) -> String {
        self.words.said(id, phrase, fill)
    }

    /// How many updates are offered: "up to date", or "1 update ready".
    fn standing(&self, offered: usize) -> String {
        match offered {
            0 => self.said(PLACE, "current", &[]),
            1 => self.said(PLACE, "one", &[]),
            count => self.said(PLACE, "many", &[("count", &count.to_string())]),
        }
    }

    /// A device's version as its row says it, how it stands first
    /// (VKCF3Z, 2026-11-08): "1.12.0", "1.13.0 ready · from 1.12.0", or
    /// "1.13.0 at the restart · from 1.12.0" once it's installed to
    /// finish there.
    fn version_of(&self, device: &Device) -> String {
        let from = |way: &str, version: &str| {
            self.said(PLACE, way, &[("version", version), ("was", device.version)])
        };
        match (device.waits, device.offered) {
            (Some(waits), _) => from("restart", waits),
            (None, Some(offered)) => from("ready", offered),
            (None, None) => device.version.to_owned(),
        }
    }

    /// Whether a device's own update is in hand as these rows know it:
    /// it waits for the restart, its install is going, it goes on past
    /// the daemon's wait (`goes_on`), or its install ended well and
    /// fwupd's history hasn't said it waits yet.
    fn in_hand(&self, device: &Device) -> bool {
        let key = format!("install:{}", device.id);
        device.waits.is_some()
            || self.acting.going.as_ref() == Some(&key)
            || self.goes_on(device, &key)
            || self.acting.ended.get(&key) == Some(&Ended::Done)
    }

    /// Whether an install the daemon stopped waiting for is going in
    /// still: stopping fwupdmgr stops only the waiting (`acts::install`),
    /// so while fwupd names an update in progress on the device, that is
    /// the one it was asked for, which read as another's (a council,
    /// 2026-12-11). What this changes is the words: with that problem
    /// named the Install asked nothing before either, held by it. The
    /// daemon itself takes a second install once it has stopped waiting,
    /// from anything that asks it one, and fwupd answers that one in its
    /// turn.
    ///
    /// fwupd names the problem from an install's start to its end, and
    /// again for as long as a staged update waits for the restart
    /// (`fu_engine_prepare`, `fu_engine_cleanup` and
    /// `fu_device_set_update_state` in its source), so `install` reads
    /// one that waits first. Where fwupd's history can't be read a
    /// staged one is told from one going in by nothing here, and reads
    /// as going in.
    fn goes_on(&self, device: &Device, key: &str) -> bool {
        matches!(self.acting.ended.get(key), Some(Ended::Stopped(_)))
            && holds(device.record, "problems", "update-in-progress")
    }

    /// Each thing that blocks a device, in fwupd's own words, but its own
    /// update while that is in hand: one pending is that update staged
    /// and one in progress is it going in, which read as another's
    /// holding it back (a council, 2026-12-11). With none in hand that
    /// these rows know, as when fwupd's history couldn't be read, both
    /// are said: they are then the last sign that an update is staged.
    /// Where fwupd hides a device and nothing it names is said in words,
    /// its own words for why stand in (`unnamed`), which only one with
    /// an update offered is listed by: only there, since an older
    /// fwupd's words repeat what it names, its own update too. A problem
    /// the words have none for, as one newer than the daemon's table,
    /// is said last by its key: fwupd's words are of whatever else holds
    /// the device (`fu_device_ensure_inhibits` puts in them only a hold
    /// it has no problem for), and the key said alone dropped them from
    /// the side for a raw `problem-15` (a council, 2026-12-11). The
    /// drawer says each of these and the side the first (`held`).
    fn blocks(&self, device: &Device) -> Vec<String> {
        let in_hand = self.in_hand(device);
        let worded = |problem: &str| self.said("firmware:held", problem, &[]);
        let (keys, named): (Vec<&str>, Vec<&str>) = problems_of(device.record)
            .filter(|problem| !(in_hand && OWN.contains(problem)))
            .partition(|problem| worded(problem).is_empty());
        let mut said: Vec<String> = named.into_iter().map(worded).collect();
        let hidden = holds(device.record, "flags", HIDDEN);
        if said.is_empty() && hidden && !in_hand {
            said.extend(Some(unnamed(device.record)).filter(|why| !why.is_empty()));
        }
        said.extend(keys.into_iter().map(str::to_owned));
        said
    }

    /// What holds an offered update back, or "": the first thing that
    /// blocks it once nothing waits for the restart, since an update
    /// waiting there is held by nothing the side has room for; its
    /// drawer still says what fwupd lists.
    fn held(&self, device: &Device) -> String {
        if device.offered.is_none() || device.waits.is_some() {
            return String::new();
        }
        self.blocks(device).into_iter().next().unwrap_or_default()
    }

    /// A device's row: its version and what holds an update back on the
    /// side, after a dot, the latter going first where the row is too
    /// narrow (VKCF3Z, 2026-11-08), warning while an update is offered.
    fn device(&self, device: &Device) -> Made {
        let version = self.version_of(device);
        let held = self.held(device);
        let side = if held.is_empty() {
            vec![item(&version)]
        } else {
            vec![
                json!({ "said": version, "keep": 2 }),
                json!({ "said": held, "keep": 1 }),
            ]
        };
        let mut inside = Vec::new();
        let key = format!("install:{}", device.id);
        if device.offered.is_some()
            || self.acting.ended.contains_key(&key)
            || self.acting.going.as_ref() == Some(&key)
        {
            inside.push(self.install(device, &key));
        }
        inside.push(copy(
            format!("{}:version", device.id),
            self.name("firmware:version", &[]),
            device.version,
        ));
        Made {
            id: device.id.to_owned(),
            kind: "firmware",
            name: device.name.clone(),
            glyph: self.words.glyph(PLACE),
            hue: if device.offered.is_some() {
                "warning"
            } else {
                ""
            },
            side,
            drawer: Some(self.device_drawer(device, &key)),
            inside,
            ..Made::default()
        }
    }

    /// A drawer's fact, drawn in the Name face where it identifies.
    fn fact(&self, id: &str, said: &str, identifies: bool) -> Value {
        let mut fact = json!({ "name": self.name(id, &[]), "said": said });
        if identifies {
            fact["identifies"] = json!(true);
        }
        fact
    }

    /// An act's row, saying `note`.
    fn act(&self, id: String, verb: &str, name: String, note: String) -> Made {
        Made {
            id,
            kind: "act",
            name,
            glyph: self.words.glyph(verb),
            hue: "action",
            note,
            ..Made::default()
        }
    }

    /// The one row inside an act that can't be taken back, asking Joel to
    /// be sure, its Return asking the daemon's act. One that goes a while,
    /// as an install does, says what the row becomes as it goes, so the
    /// shell draws it at once rather than holding the row as it was until
    /// the act is answered, once it's done (`ReadyRows.asked`).
    fn sure(
        &self,
        id: String,
        verb: &str,
        name: String,
        note: String,
        ask: &Value,
        going: Option<&str>,
    ) -> Made {
        let mut act = json!({ "key": verb, "ask": ask });
        if let Some(phrase) = going {
            let mut becomes = Vec::new();
            let made = self.sure_going(id.clone(), verb, name.clone(), phrase);
            crate::rows::placed(PLACE, vec![made], None, 0, &mut becomes);
            if let Some(becomes) = becomes.into_iter().next() {
                act["becomes"] = becomes;
            }
        }
        Made {
            id,
            kind: "act",
            name,
            glyph: self.words.glyph(verb),
            hue: "alert",
            note,
            acts: vec![act],
            sure: true,
            ..Made::default()
        }
    }

    /// What an act that ended without being done says after its verb's
    /// "didn't", or "" for one that was done or hasn't ended.
    fn failed(&self, verb: &str, ended: Option<&Ended>) -> String {
        let why = match ended {
            Some(Ended::Refused(said)) => reason(said),
            Some(Ended::Stopped(minutes)) => {
                self.said(verb, "stopped", &[("count", &minutes.to_string())])
            }
            Some(Ended::Done) | None => return String::new(),
        };
        [self.said(verb, "failed", &[]), why]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(DOT)
    }

    /// An act going: its row saying so, holding in the asking step's
    /// place the same row, by its key and name, saying so too and asking
    /// nothing, so the step Joel pressed Return in still holds it as it
    /// goes, as the shell's own asking rows did (Firmware.qml's standingOf).
    fn going(&self, id: &str, verb: &str, name: String, asked: String, note: &str) -> Made {
        let mut row = self.act(id.to_owned(), verb, name, self.said(verb, note, &[]));
        row.inside = vec![self.sure_going(format!("{id}:sure"), verb, asked, note)];
        row
    }

    /// The step that asked, as it reads while its act goes: in its place,
    /// saying so, and asking nothing.
    fn sure_going(&self, id: String, verb: &str, asked: String, phrase: &str) -> Made {
        Made {
            hue: "alert",
            ..self.act(id, verb, asked, self.said(verb, phrase, &[]))
        }
    }

    /// Install, as it stands: ready, holding the step that asks once,
    /// saying it can't be undone; installing, asking nothing more, as it
    /// is still where the daemon stopped waiting and fwupd goes on; or
    /// done with, once it waits for the restart or has gone in. One fwupd
    /// won't put in now says why in fwupd's words, and one that didn't
    /// install says so and can be tried again (VKCF3Z, 2026-10-30 and
    /// 2026-11-08).
    ///
    /// One whose last ask of what fwupd offers went unanswered asks
    /// nothing and says fwupd isn't answering: the version it names is
    /// an earlier ask's, of any age, and the act puts in whatever fwupd
    /// offers when it runs, so the step asked his yes to a version
    /// fwupd was never held to (two councils, 2026-12-11). It asks
    /// again once fwupd answers, a round later.
    fn install(&self, device: &Device, key: &str) -> Made {
        const VERB: &str = "verb:firmware:install";
        let version = device.offered.unwrap_or(device.version);
        let ended = self.acting.ended.get(key);
        let said = |phrase: &str| self.said(VERB, phrase, &[]);
        let id = format!("{}:install", device.id);
        let name = self.name(VERB, &[("version", version)]);
        let held = self.held(device);
        let fill = [("version", version), ("device", device.name.as_str())];
        let done = |note: String| Made {
            gone: true,
            ..self.act(id.clone(), VERB, name.clone(), note)
        };
        let going = self.acting.going.as_deref() == Some(key);
        // One that waits is read before one that goes on: a stopped
        // install fwupd then staged names an update in progress too, and
        // read the other way round said "installing" beside "at the
        // restart" until the launcher shut (a council, 2026-12-11).
        let note = if going || (device.waits.is_none() && self.goes_on(device, key)) {
            let asked = self.words.sure(VERB, &fill);
            return self.going(&id, VERB, name, asked, "installing");
        } else if device.waits.is_some() {
            return done(said("waits"));
        } else if device.offered.is_none() || ended == Some(&Ended::Done) {
            return done(said("installed"));
        } else if !held.is_empty() {
            held
        } else if device.unanswered.is_some() {
            said("unanswered")
        } else {
            let mut row = self.act(id.clone(), VERB, name, self.failed(VERB, ended));
            let last = if device.restarts {
                "final-at-restart"
            } else {
                "final"
            };
            let ask = json!({ "ask": "act", "act": "firmware-install", "device": device.id,
                "patience_s": install_patience(device) * 60 });
            row.inside = vec![self.sure(
                format!("{id}:sure"),
                VERB,
                self.words.sure(VERB, &fill),
                said(last),
                &ask,
                Some("installing"),
            )];
            return row;
        };
        self.act(id, VERB, name, note)
    }

    /// A device's drawer: who made it in its eyebrow, "from Dell ·
    /// firmware"; what it is and where it stands, what's offered and what
    /// holds it back, leaving the versions to the row's side (VKCF3Z,
    /// 2026-11-08); its identifiers; then why the last install didn't go,
    /// and the notes of what's offered. A fact fwupd doesn't know is left
    /// out.
    fn device_drawer(&self, device: &Device, key: &str) -> Value {
        let record = device.record;
        let update = &record["update"];
        let owned = |field: &Value| field.as_str().unwrap_or("").to_owned();
        let vendor = text(record, "vendor");
        let eyebrow = if vendor.is_empty() || vendor == UNKNOWN {
            self.said("firmware:vendor", "alone", &[])
        } else {
            self.said("firmware:vendor", "from", &[("vendor", vendor)])
        };
        let failed = match self.acting.ended.get(key) {
            ended @ Some(Ended::Refused(said)) if !reason(said).is_empty() => {
                self.failed("verb:firmware:install", ended)
            }
            _ => String::new(),
        };
        let notes = words_of(text(update, "description"));
        let body: Vec<String> = [failed, owned(&update["summary"]), notes]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect();
        json!({ "eyebrow": eyebrow, "title": device.name,
            "facts": self.device_facts(device), "body": body.join("\n\n") })
    }

    /// What a device's drawer says of it, in order, each fwupd doesn't
    /// know left out.
    fn device_facts(&self, device: &Device) -> Vec<Value> {
        let record = device.record;
        let update = &record["update"];
        let said = |id: &str, said: &str| (!said.is_empty()).then(|| self.fact(id, said, false));
        let names = |id: &str| {
            (!text(record, id).is_empty())
                .then(|| self.fact(&format!("firmware:{id}"), text(record, id), true))
        };
        let listed = |field: &str| {
            let names = record[field].as_array().into_iter().flatten();
            names.filter_map(Value::as_str).collect::<Vec<_>>()
        };
        // A time reads the clock, so it travels as one the shell words
        // in the form named (ready-rows.md's Times).
        let time = |id: &str, at: &Value, form: &str| {
            let at = at.as_u64()?;
            Some(json!({ "name": self.name(id, &[]), "at": at * 1000, "as": form }))
        };
        let day = |id: &str, at: &Value| time(id, at, "day");
        let count = |field: &Value| field.as_u64().map_or_else(String::new, |n| n.to_string());
        let urgency = text(update, "urgency");
        let size = update["size_b"].as_u64().filter(|b| *b > 0);
        let takes = update["install_minutes"].as_u64().filter(|m| *m > 0);
        let takes = takes.map_or_else(String::new, |m| {
            self.said("firmware:takes", "minutes", &[("count", &m.to_string())])
        });
        let held = self.blocks(device);
        let none = if device.offered.is_none() {
            text(record, "no_update")
        } else {
            ""
        };
        let battery = record["battery_pct"].as_u64();
        [
            said("firmware:lowest", text(record, "version_lowest")),
            said("firmware:bootloader", text(record, "version_bootloader")),
            said("firmware:branch", text(record, "branch")),
            day(
                "firmware:last-updated",
                &record["last_update"]["updated_at_s"],
            ),
            said(
                "firmware:urgency",
                if urgency == "unknown" { "" } else { urgency },
            ),
            said(
                "firmware:size",
                &size.map_or_else(String::new, |b| self.bytes(b)),
            ),
            day("firmware:released", &update["released_at_s"]),
            said("firmware:takes", &takes),
            said("firmware:held", &held.join(DOT)),
            said("firmware:none", none),
            // An ask that went unanswered, in its own words, under when
            // the answer the record carries in its place was given: a
            // carried answer read as one just given, and the failure's
            // words stood under Nothing Offered as if fwupd's own (two
            // councils, 2026-12-11).
            time("firmware:answered", &record["answered_at_s"], "moment"),
            said("firmware:unanswered", device.unanswered.unwrap_or("")),
            said("firmware:failed", device.failed.unwrap_or("")),
            said("firmware:flashes", &count(&record["flashes_left"])),
            said(
                "firmware:battery",
                &battery.map_or_else(String::new, |pct| format!("{pct}%")),
            ),
            said("firmware:protocols", &listed("protocols").join(DOT)),
            names("plugin"),
            names("serial"),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    /// A count of bytes in the unit it reads best in, a thousand apart:
    /// "915 B", "1.52 MB".
    fn bytes(&self, count: u64) -> String {
        #[expect(
            clippy::cast_precision_loss,
            reason = "a release's size is said to three digits"
        )]
        let mut scaled = count as f64;
        let mut at = 0;
        while scaled.abs() >= ROUNDS_UP && at < BYTES.len() - 1 {
            scaled /= 1000.0;
            at += 1;
        }
        let said = if at == 0 {
            self.words.number(scaled, 0)
        } else {
            self.words.significant(scaled)
        };
        format!("{said} {}", BYTES[at])
    }

    /// What fwupd found of an attribute in our words, "not enabled", and
    /// that it couldn't read what it needed where it says so.
    fn result_of(&self, attribute: &Attribute) -> String {
        let result = attribute.said["result"].as_str().unwrap_or("unknown");
        let found = self.found(result);
        if attribute.flagged("missing-data") {
            format!(
                "{found}{DOT}{}",
                self.said("firmware:result", "missing", &[])
            )
        } else {
            found
        }
    }

    fn found(&self, result: &str) -> String {
        let said = self.said("firmware:result", result, &[]);
        if said.is_empty() {
            result.to_owned()
        } else {
            said
        }
    }

    /// fwupd's rating of the machine's own firmware, "HSI:1!", without
    /// the version it appends; its note says the level in words, and that
    /// what's running lowers it where there's a "!" (VKCF3Z, 2026-11-09).
    /// The drawer says what the next level needs and what's running that
    /// lowers it, then what it rated and which fwupd, its body the level
    /// once as a sentence. A step in lists every attribute, each failing
    /// one first, then the rating, which Return copies, wearing Security
    /// Level's mark so it doesn't read as a heading.
    fn security(&self, host: &Value) -> Option<Made> {
        const ID: &str = "firmware:security";
        let (code, level, lowered) = rating_of(host["security"].as_str()?);
        let attributes = attributes_of(host);
        let meaning =
            level.map_or_else(String::new, |level| self.said(ID, &level.to_string(), &[]));
        let failing = |list: Vec<&Attribute>| {
            list.iter()
                .map(|one| format!("{} {}", one.name, self.result_of(one)))
                .collect::<Vec<_>>()
                .join(DOT)
        };
        let mut facts = Vec::new();
        if let Some(level) = level.filter(|level| *level < TOP_LEVEL) {
            let needed: Vec<&Attribute> = attributes
                .iter()
                .filter(|one| one.level == Some(level + 1) && !one.passed)
                .collect();
            if !needed.is_empty() {
                let next = (level + 1).to_string();
                facts.push(
                    json!({ "name": self.name("firmware:needed", &[("level", &next)]),
                    "said": failing(needed) }),
                );
            }
        }
        let lowering: Vec<&Attribute> = attributes
            .iter()
            .filter(|one| lowered && one.flagged("runtime-issue") && !one.passed)
            .collect();
        if !lowering.is_empty() {
            facts.push(json!({ "name": self.name("firmware:lowered", &[]),
                "said": failing(lowering) }));
        }
        if let Some(product) = host["product"].as_str().filter(|said| !said.is_empty()) {
            facts.push(json!({ "name": self.name("firmware:product", &[]), "said": product }));
        }
        if let Some(fwupd) = host["fwupd"].as_str().filter(|said| !said.is_empty()) {
            facts.push(json!({ "name": self.name("firmware:rated", &[]),
                "said": format!("fwupd {fwupd}") }));
        }
        let form = if lowered {
            "sentence-lowered"
        } else {
            "sentence"
        };
        let sentence = match level {
            Some(level) if !meaning.is_empty() => self.said(
                ID,
                form,
                &[("level", &level.to_string()), ("meaning", &meaning)],
            ),
            _ => String::new(),
        };
        let note = [
            meaning,
            if lowered {
                self.said(ID, "lowered", &[])
            } else {
                String::new()
            },
        ]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(DOT);
        let mut listed: Vec<&Attribute> = attributes.iter().collect();
        listed.sort_by_key(|one| (one.passed, one.level.unwrap_or(TOP_LEVEL + 1)));
        let mut inside: Vec<Made> = listed.into_iter().map(|one| self.attribute(one)).collect();
        let mut rating = copy("security:level".to_owned(), self.name(ID, &[]), &code);
        rating.glyph = self.words.glyph(PLACE);
        inside.push(rating);
        Some(Made {
            id: "security".to_owned(),
            kind: "rating",
            name: self.name(ID, &[]),
            glyph: self.words.glyph(PLACE),
            side: vec![item(&code)],
            note,
            drawer: Some(json!({ "eyebrow": self.said(ID, "eyebrow", &[]),
                "title": self.name(ID, &[]), "facts": facts, "body": sentence })),
            inside,
            ..Made::default()
        })
    }

    /// One attribute of the security level: its side its group, the
    /// level it counts at or what's running, muted, then what was found;
    /// the theme's mark for a pass, or its warning mark in warning ink for
    /// a shortfall (VKCF3Z, 2026-11-09). Its drawer says what passing
    /// would find, what fixes it, the setting it reads, what that's set to
    /// and what passing needs, and fwupd's description. A step in holds
    /// what takes Joel to its fix, then fwupd's id for it, which Return
    /// copies.
    fn attribute(&self, attribute: &Attribute) -> Made {
        let said = attribute.said;
        let group = attribute.level.map_or_else(
            || self.said("firmware:group", "running", &[]),
            |level| self.said("firmware:group", "level", &[("level", &level.to_string())]),
        );
        let result = self.result_of(attribute);
        let mut facts = Vec::new();
        let mut fact = |id: &str, value: &str, identifies: bool| {
            if !value.is_empty() {
                facts.push(self.fact(id, value, identifies));
            }
        };
        let failing = !attribute.passed;
        let setting = &said["bios_setting"];
        let kernel = &said["kernel"];
        if failing {
            let passes = said["passes_as"].as_str().map(|result| self.found(result));
            fact("firmware:passes-as", passes.as_deref().unwrap_or(""), false);
            fact(
                "firmware:fixed-in",
                &self.said("firmware:fixed-in", attribute.fix, &[]),
                false,
            );
        }
        fact("firmware:setting", text(setting, "id"), true);
        fact("firmware:set-to", text(setting, "current"), false);
        if failing {
            fact("firmware:should-be", text(setting, "target"), false);
        }
        fact("firmware:kernel-set-to", text(kernel, "current"), false);
        if failing {
            fact("firmware:kernel-should-be", text(kernel, "target"), false);
        }
        fact("firmware:plugin", text(said, "plugin"), true);
        fact("firmware:attribute", attribute.id, true);
        let kind = self.said("firmware:group", "kind", &[]);
        let eyebrow = [group.clone(), kind]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(DOT);
        let mut inside = Vec::new();
        if failing && attribute.flagged("can-fix") {
            inside.push(self.change(attribute, "fix"));
        }
        if attribute.passed && attribute.flagged("can-undo") {
            inside.push(self.change(attribute, "undo"));
        }
        if failing && attribute.fix == "setup" {
            inside.push(self.setup(attribute));
        }
        inside.push(copy(
            format!("security:{}:id", attribute.id),
            self.name("firmware:attribute", &[]),
            attribute.id,
        ));
        Made {
            id: format!("security:{}", attribute.id),
            kind: "attribute",
            name: attribute.name.to_owned(),
            glyph: if failing { "caution" } else { "complete" }.to_owned(),
            hue: if failing { "warning" } else { "machine" },
            side: vec![
                json!({ "said": group, "keep": 1, "hue": "muted" }),
                json!({ "said": result, "keep": 2 }),
            ],
            drawer: Some(
                json!({ "eyebrow": eyebrow, "title": attribute.name, "facts": facts,
                "body": text(said, "description") }),
            ),
            inside,
            ..Made::default()
        }
    }

    /// fwupd fixing an attribute itself, or putting a fix back, as
    /// fwupdmgr's security-fix and security-undo do: asked once, saying
    /// what it changes; saying so while it goes, and how it ended.
    fn change(&self, attribute: &Attribute, how: &str) -> Made {
        let verb = format!("verb:firmware:{how}");
        let key = format!("{how}:{}", attribute.id);
        let id = format!("security:{}:{how}", attribute.id);
        let name = self.name(&verb, &[]);
        let ended = self.acting.ended.get(&key);
        if self.acting.going.as_ref() == Some(&key) {
            let asked = self.words.sure(&verb, &[("attribute", attribute.name)]);
            return self.going(&id, &verb, name, asked, "changing");
        }
        if ended == Some(&Ended::Done) {
            return Made {
                gone: true,
                ..self.act(id, &verb, name, self.said(&verb, "changed", &[]))
            };
        }
        let failed = self.failed(&verb, ended);
        let note = if failed.is_empty() {
            self.said(&verb, "what", &[])
        } else {
            failed
        };
        let mut row = self.act(id.clone(), &verb, name, note);
        let ask = json!({ "ask": "act", "act": format!("firmware-{how}"),
            "attribute": attribute.id, "patience_s": CHANGE_PATIENCE_MIN * 60 });
        row.inside = vec![self.sure(
            format!("{id}:sure"),
            &verb,
            self.words.sure(&verb, &[("attribute", attribute.name)]),
            self.said(&verb, "final", &[]),
            &ask,
            Some("changing"),
        )];
        row
    }

    /// Rebooting into the firmware's own setup, where the setting that
    /// fixes an attribute is changed, saying which and to what where
    /// fwupd says: asked once, since it closes every window. logind
    /// refuses it where the firmware can't be asked to open its setup, and
    /// the row then says logind's words for why.
    fn setup(&self, attribute: &Attribute) -> Made {
        const VERB: &str = "verb:firmware:setup";
        let setting = &attribute.said["bios_setting"];
        let target = text(setting, "target");
        let asked = if target.is_empty() {
            self.said(VERB, "find", &[])
        } else {
            self.said(
                VERB,
                "set",
                &[("setting", text(setting, "id")), ("target", target)],
            )
        };
        let failed = self.failed(VERB, self.acting.ended.get("setup"));
        let id = format!("security:{}:setup", attribute.id);
        let note = if failed.is_empty() { asked } else { failed };
        let mut row = self.act(id.clone(), VERB, self.name(VERB, &[]), note);
        let ask = json!({ "ask": "act", "act": "firmware-setup",
            "patience_s": CHANGE_PATIENCE_MIN * 60 });
        row.inside = vec![self.sure(
            format!("{id}:sure"),
            VERB,
            self.words.sure(VERB, &[]),
            self.said(VERB, "final", &[]),
            &ask,
            None,
        )];
        row
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The words these cases say: the launcher's own (`Words::launchers`).
    fn words() -> Words {
        Words::launchers("", "")
    }

    fn bios() -> Value {
        json!({ "key": "firmware:b10", "kind": "firmware", "id": "b10",
            "name": "System Firmware", "vendor": "Dell", "version": "1.12.0",
            "flags": ["internal", "updatable", "needs-reboot"], "problems": [],
            "serial": "ABC123",
            "update": { "version": "1.13.0", "summary": "A fix.",
                "description": "<p>Fixes &amp; more:</p><ul><li>one</li><li>two</li></ul>",
                "urgency": "unknown", "size_b": 1_520_000, "released_at_s": 1_761_000_000,
                "install_minutes": 20 },
            "last_update": { "state": "success", "updated_at_s": 1_750_000_000 } })
    }

    fn dock(n: u32) -> Value {
        json!({ "key": format!("firmware:d{n}"), "kind": "firmware", "id": format!("d{n}"),
            "name": "USB-C Controller", "vendor": "Unknown", "version": "2.0",
            "flags": ["updatable"], "problems": [] })
    }

    fn host() -> Value {
        json!({ "key": "firmware:host", "kind": "firmware", "security": "HSI:1! (v2.1.9)",
            "product": "XPS", "fwupd": "2.1.9", "attributes": [
                { "id": "org.fwupd.hsi.Tpm", "summary": "TPM v2.0", "level": 1,
                    "result": "enabled", "passed": true, "flags": ["success"] },
                { "id": "org.fwupd.hsi.Iommu", "summary": "IOMMU", "level": 2,
                    "result": "not-enabled", "passes_as": "enabled", "passed": false,
                    "flags": ["action-config-fw", "can-fix"],
                    "bios_setting": { "id": "iommu", "current": "Off", "target": "On" } },
                { "id": "org.fwupd.hsi.Lockdown", "summary": "Lockdown", "result": "not-enabled",
                    "passed": false, "flags": ["runtime-issue"] },
                { "id": "org.fwupd.hsi.Old", "summary": "Old", "level": 1, "passed": false,
                    "flags": ["obsoleted"] }] })
    }

    fn row<'a>(ready: &'a Ready, key: &str) -> &'a Value {
        ready
            .rows
            .iter()
            .find(|row| row["key"] == key)
            .unwrap_or_else(|| panic!("no {key} among {:?}", ready.rows))
    }

    fn read_of(records: &[Value]) -> Ready {
        read(records, &Acting::default(), &words())
    }

    /// What a row's drawer says blocks it, or nothing.
    fn blocked(ready: &Ready, key: &str) -> Option<Value> {
        let facts = row(ready, key)["drawer"]["facts"].clone();
        let facts = facts.as_array().into_iter().flatten();
        let mut blocks = facts.filter(|fact| fact["name"] == "Blocked By");
        blocks.next().map(|fact| fact["said"].clone())
    }

    /// What fwupd names as holding a device back, as a record lists it:
    /// in the order of fwupd's bits, which is the only order the daemon
    /// says them in. One written out of it is refused here, where a
    /// comment asking for the order let fixtures assert a drawer and a
    /// side the daemon can't say (a council, 2026-12-11). So is a name
    /// the daemon doesn't say, or one said twice: with every name the
    /// table lacks taken as the last bit, a known name misspelt in last
    /// place passed, as did two unknown ones in either order (a second
    /// council that day). A bit by its number is taken only as the
    /// daemon writes one, a bit of fwupd's mask in plain digits: read
    /// back as any number, one padded, signed or past the mask passed
    /// (a third).
    fn problems(names: &[&str]) -> Value {
        let table = crate::firmware::PROBLEMS;
        let bit = |name: &&str| {
            let known = table.iter().find(|(_, known)| known == name);
            let unknown = || {
                let bit = name.strip_prefix("problem-")?.parse::<u32>().ok()?;
                let written = bit < u64::BITS && format!("problem-{bit}") == **name;
                (written && table.iter().all(|(known, _)| *known != bit)).then_some(bit)
            };
            known.map(|(bit, _)| *bit).or_else(unknown)
        };
        let bits: Vec<Option<u32>> = names.iter().map(bit).collect();
        assert!(
            bits.iter().all(Option::is_some) && bits.is_sorted_by(|one, next| one < next),
            "{names:?} isn't what the daemon names, each once in the order of fwupd's bits, \
             so no record lists it so"
        );
        json!(names)
    }

    #[test]
    fn a_fixture_naming_what_the_daemon_cant_say_is_refused() {
        let refused = |names: &[&str]| std::panic::catch_unwind(|| problems(names)).is_err();
        assert_eq!(
            [
                refused(&["require-ac-power", "update-in-progres"]),
                refused(&["problem-20", "problem-15"]),
                refused(&["require-ac-power", "require-ac-power"]),
                refused(&["problem-3"]),
                refused(&["update-in-progress", "update-pending"]),
                refused(&["problem-015"]),
                refused(&["problem-+15"]),
                refused(&["problem-64"]),
                refused(&["update-in-progress", "problem-15", "problem-63"]),
            ],
            [true, true, true, true, true, true, true, true, false],
            "whether a list is refused: a name misspelt, two unknown out of order, one \
             twice, a known bit by its number, two known out of order, an unknown bit \
             padded, signed and past the mask, and one in order"
        );
    }

    /// The BIOS as fwupd says one it hides: no longer updatable, with
    /// what it names as holding it back and its own words for why.
    fn hidden(named: &[&str], error: &str) -> Value {
        let mut record = bios();
        record["flags"] = json!(["internal", "needs-reboot", "updatable-hidden"]);
        record["problems"] = problems(named);
        record["update_error"] = json!(error);
        record
    }

    #[test]
    fn each_device_is_listed_with_an_update_first_and_two_of_a_name_numbered() {
        let hidden = json!({ "key": "firmware:h", "kind": "firmware", "id": "h",
            "name": "Flash Region", "version": "1", "flags": ["updatable-hidden"] });
        let ready = read_of(&[dock(1), hidden, bios(), dock(2)]);
        let names: Vec<&Value> = ready
            .rows
            .iter()
            .filter(|row| row["depth"] == 0)
            .map(|row| &row["name"])
            .collect();
        assert_eq!(
            names,
            [
                "System Firmware",
                "USB-C Controller 1",
                "USB-C Controller 2"
            ]
        );
        let head = ready.head.as_ref().unwrap();
        assert_eq!(
            (head["said"].clone(), head["hue"].clone()),
            (json!("1 update ready"), json!("warning"))
        );
        let system = row(&ready, "row:firmware:b10");
        assert_eq!(
            system["side"],
            json!([{ "said": "1.13.0 ready \u{b7} from 1.12.0" }])
        );
        assert_eq!(system["hue"], "warning");
        let none = read_of(&[host()]);
        assert_eq!(
            (none.rows.len(), none.head.map(|head| head["said"].clone())),
            (0, Some(json!(""))),
            "no device lists no Firmware, its headline saying fwupd answered"
        );
        assert!(
            read_of(&[]).head.is_none(),
            "nothing read is no headline, so the shell waits for fwupd"
        );
    }

    #[test]
    fn install_asks_once_and_says_how_it_stands() {
        let ready = read_of(&[bios()]);
        let install = row(&ready, "row:firmware:b10:install");
        assert_eq!(install["name"], "Install 1.13.0");
        assert_eq!(
            install["acts"],
            json!([{ "key": "verb:more", "step": "rows" }])
        );
        let sure = row(&ready, "row:firmware:b10:install:sure");
        assert_eq!(sure["sure"], true);
        assert_eq!(sure["name"], "Install 1.13.0 on System Firmware Now");
        assert_eq!(
            sure["note"],
            "it can't be undone, and finishes at a restart"
        );
        assert_eq!(
            sure["acts"][0]["ask"],
            json!({ "ask": "act", "act": "firmware-install",
            "device": "b10", "patience_s": 2400 }),
            "twice its 20 min, past 30"
        );
        let mut acting = Acting {
            going: Some("install:b10".to_owned()),
            ..Acting::default()
        };
        let going = read(&[bios()], &acting, &words());
        assert_eq!(
            row(&going, "row:firmware:b10:install")["note"],
            "installing"
        );
        assert!(
            going.rows.iter().all(|row| row["sure"] != true),
            "nothing more is asked"
        );
        let asking = row(&going, "row:firmware:b10:install:sure");
        assert_eq!(
            (
                asking["name"].clone(),
                asking["note"].clone(),
                asking["acts"].clone()
            ),
            (
                json!("Install 1.13.0 on System Firmware Now"),
                json!("installing"),
                json!([])
            ),
            "the asking step's row says it goes, in its place, and asks nothing"
        );
        let becomes = &sure["acts"][0]["becomes"];
        let fields = |row: &Value| ["key", "name", "note", "hue"].map(|field| row[field].clone());
        assert_eq!(
            fields(becomes),
            fields(asking),
            "the ask says it becomes the row served as it goes, so that's drawn at once"
        );
        acting.going = None;
        acting.ended.insert(
            "install:b10".to_owned(),
            Ended::Refused("\nNo AC power.\n".into()),
        );
        let refused = read(&[bios()], &acting, &words());
        assert_eq!(
            row(&refused, "row:firmware:b10:install")["note"],
            "didn't install \u{b7} no AC power"
        );
        let mut waiting = bios();
        waiting["last_update"] = json!({ "state": "needs-reboot", "version": "1.13.0" });
        waiting["update"] = Value::Null;
        let waits = read_of(&[waiting]);
        assert_eq!(
            row(&waits, "row:firmware:b10")["side"][0]["said"],
            "1.13.0 at the restart \u{b7} from 1.12.0"
        );
        assert_eq!(
            row(&waits, "row:firmware:b10:install")["note"],
            "restart to finish"
        );
    }

    #[test]
    fn an_update_held_back_says_why_beside_its_version() {
        let mut held = bios();
        held["problems"] = problems(&["require-ac-power"]);
        let ready = read_of(&[held]);
        let beside = json!([
            { "said": "1.13.0 ready \u{b7} from 1.12.0", "keep": 2 },
            { "said": "no charger", "keep": 1 }]);
        assert_eq!(row(&ready, "row:firmware:b10")["side"], beside);
        let install = row(&ready, "row:firmware:b10:install");
        assert_eq!(
            (install["note"].clone(), install["acts"].clone()),
            (json!("no charger"), json!([]))
        );
        let facts = row(&ready, "row:firmware:b10")["drawer"]["facts"].clone();
        assert!(
            facts.as_array().is_some_and(
                |facts| facts.contains(&json!({ "name": "Blocked By", "said": "no charger" }))
            ),
            "its drawer says what holds it back, as its side does: {facts}"
        );
        // As fwupd says a BIOS with an update offered once the charger
        // is out: hidden, no longer updatable, and why.
        let mut unplugged = bios();
        unplugged["flags"] = json!(["internal", "needs-reboot", "updatable-hidden"]);
        unplugged["problems"] = problems(&["require-ac-power"]);
        let hidden = read_of(&[unplugged, dock(1)]);
        let headline = hidden.head.as_ref().map(|said| said["said"].clone());
        assert_eq!(
            (row(&hidden, "row:firmware:b10")["side"].clone(), headline),
            (beside, Some(json!("1 update ready"))),
            "a device fwupd hides while its offered update is held back stays listed"
        );
    }

    #[test]
    fn an_update_carried_past_an_unanswered_ask_says_so_and_install_asks_nothing() {
        let mut carried = bios();
        carried["unanswered"] = json!(true);
        carried["unanswered_why"] = json!("no reply in time");
        carried["answered_at_s"] = json!(1_765_000_000_u64);
        // Install's name, note and acts, whether the step that asks is
        // there, and what the drawer says of the ask.
        let stands = |record: Value, acting: &Acting| {
            let ready = read(&[record], acting, &words());
            let install = (ready.rows.iter()).find(|row| row["key"] == "row:firmware:b10:install");
            let said = |field: &str| install.map(|install| install[field].clone());
            let asks = (ready.rows.iter()).any(|row| row["sure"] == true);
            let facts = row(&ready, "row:firmware:b10")["drawer"]["facts"].clone();
            let told = ["Last Answered", "Ask Failed", "Nothing Offered"];
            let facts: Vec<Value> = (facts.as_array().into_iter().flatten())
                .filter(|fact| told.iter().any(|name| fact["name"] == *name))
                .cloned()
                .collect();
            (said("note"), said("acts"), asks, facts)
        };
        let resting = Acting::default();
        let when = json!({ "name": "Last Answered", "at": 1_765_000_000_000_u64, "as": "moment" });
        let why = json!({ "name": "Ask Failed", "said": "no reply in time" });
        let ready = read_of(&[carried.clone()]);
        assert_eq!(
            (
                row(&ready, "row:firmware:b10")["side"].clone(),
                row(&ready, "row:firmware:b10:install")["name"].clone(),
                stands(carried.clone(), &resting)
            ),
            (
                json!([{ "said": "1.13.0 ready \u{b7} from 1.12.0" }]),
                json!("Install 1.13.0"),
                (
                    Some(json!("fwupd isn't answering")),
                    Some(json!([])),
                    false,
                    vec![when.clone(), why.clone()]
                )
            ),
            "an update carried from an earlier ask stays listed as offered, its Install \
             saying fwupd isn't answering and asking nothing, its drawer when fwupd last \
             answered and the failed ask's own words"
        );
        let answered = stands(bios(), &resting);
        assert_eq!(
            (answered.0, answered.2, answered.3),
            (Some(Value::Null), true, Vec::new()),
            "the same update answered asks, and its drawer says nothing of an ask"
        );
        let mut held = carried.clone();
        held["problems"] = problems(&["require-ac-power"]);
        let going = Acting {
            going: Some("install:b10".to_owned()),
            ..Acting::default()
        };
        assert_eq!(
            [stands(held, &resting).0, stands(carried.clone(), &going).0],
            [Some(json!("no charger")), Some(json!("installing"))],
            "what holds a carried update back is said first, and an install going on \
             one says it goes"
        );
        let mut bare = nothing_offered(carried);
        bare["answered_at_s"] = Value::Null;
        assert_eq!(
            stands(bare, &resting),
            (None, None, false, vec![why]),
            "an unanswered ask with no answer to carry offers nothing to install, and its \
             drawer says the failure's words as an ask that failed, not as fwupd offering none"
        );
    }

    #[test]
    fn a_devices_drawer_says_what_fwupd_does() {
        let ready = read_of(&[bios()]);
        let drawer = &row(&ready, "row:firmware:b10")["drawer"];
        assert_eq!(drawer["eyebrow"], "from Dell \u{b7} firmware");
        assert_eq!(
            drawer["facts"],
            json!([
            { "name": "Last Updated", "at": 1_750_000_000_000_u64, "as": "day" },
            { "name": "Size", "said": "1.52 MB" },
            { "name": "Released", "at": 1_761_000_000_000_u64, "as": "day" },
            { "name": "Takes", "said": "20 min" },
            { "name": "Serial", "said": "ABC123", "identifies": true }])
        );
        assert_eq!(drawer["body"], "A fix.\n\nFixes & more:\none\ntwo");
        let unknown = read_of(&[dock(1)]);
        assert_eq!(
            row(&unknown, "row:firmware:d1")["drawer"]["eyebrow"],
            "firmware"
        );
    }

    #[test]
    fn security_says_its_rating_and_lists_each_failing_attribute_first() {
        let ready = read_of(&[bios(), host()]);
        let security = row(&ready, "row:firmware:security");
        assert_eq!(security["side"], json!([{ "said": "HSI:1!" }]));
        assert_eq!(
            security["note"],
            "only the most basic protections \u{b7} lowered by what's running"
        );
        assert_eq!(
            security["drawer"]["facts"][0],
            json!({ "name": "Needed for Level 2", "said": "IOMMU not enabled" })
        );
        assert_eq!(
            security["drawer"]["facts"][1],
            json!({ "name": "Lowered By", "said": "Lockdown not enabled" })
        );
        let inside: Vec<&Value> = ready
            .rows
            .iter()
            .filter(|row| row["parent"] == "row:firmware:security")
            .map(|row| &row["name"])
            .collect();
        assert_eq!(
            inside,
            ["IOMMU", "Lockdown", "TPM v2.0", "Security Level"],
            "failing first, by level, what's running last, the obsoleted left out"
        );
        let iommu = row(&ready, "row:firmware:security:org.fwupd.hsi.Iommu");
        assert_eq!(
            iommu["side"],
            json!([{ "said": "level 2", "keep": 1, "hue": "muted" },
            { "said": "not enabled", "keep": 2 }])
        );
        assert_eq!(
            (iommu["glyph"].clone(), iommu["hue"].clone()),
            (json!("caution"), json!("warning"))
        );
        let fix = row(&ready, "row:firmware:security:org.fwupd.hsi.Iommu:fix:sure");
        assert_eq!(fix["name"], "Secure IOMMU Now");
        assert_eq!(
            fix["acts"][0]["ask"],
            json!({ "ask": "act", "act": "firmware-fix",
            "attribute": "org.fwupd.hsi.Iommu", "patience_s": 120 })
        );
        let setup = row(&ready, "row:firmware:security:org.fwupd.hsi.Iommu:setup");
        assert_eq!(setup["note"], "set iommu to On there");
        let level = row(&ready, "row:firmware:security:level");
        assert_eq!(
            level["acts"][0],
            json!({ "key": "verb:copy", "copy": "HSI:1!" })
        );
    }

    #[test]
    fn a_reason_and_a_rating_read_as_fwupd_wrote_them() {
        assert_eq!(
            reason("Failed\nUEFI capsule refused."),
            "UEFI capsule refused"
        );
        assert_eq!(reason("  \n"), "");
        assert_eq!(
            rating_of("HSI:3 (v2.1.9)"),
            ("HSI:3".to_owned(), Some(3), false)
        );
        assert_eq!(
            rating_of("HSI:INVALID"),
            ("HSI:INVALID".to_owned(), None, false)
        );
        assert_eq!(words_of("a<br/>b &lt;c&gt;"), "a\nb <c>");
        assert_eq!(
            reason("Decompressing\u{2026}\nSystem Firmware cannot be updated: on battery\n\n"),
            "system Firmware cannot be updated: on battery",
            "the last line, its first letter lowered"
        );
        let setup = "Cannot indicate to EFI to boot into setup mode: \
            Firmware does not support it.\n";
        assert_eq!(
            reason(setup),
            "cannot indicate to EFI to boot into setup mode: Firmware does not support it",
            "without its full stop"
        );
        assert_eq!(
            reason("UEFI capsule updates not available"),
            "UEFI capsule updates not available",
            "a word in capitals kept"
        );
        assert_eq!(reason(""), "");
        assert_eq!(rating_of("HSI:4"), ("HSI:4".to_owned(), Some(4), false));
        assert_eq!(
            rating_of("HSI:INVALID:missing-data"),
            ("HSI:INVALID:missing-data".to_owned(), None, false)
        );
    }

    /// The machine's SSD, whose last install failed and which fwupd
    /// offers nothing, saying why.
    fn ssd() -> Value {
        json!({ "key": "firmware:ssd", "kind": "firmware", "id": "ssd",
            "name": "PVC10 SK hynix 1024GB", "vendor": "SK hynix", "version": "61001171",
            "flags": ["internal", "updatable", "needs-reboot"],
            "no_update": "current version is 61001171: 61001171=same",
            "last_update": { "state": "failed", "version": "61001172",
                "error": "device was not in supported mode", "updated_at_s": null } })
    }

    #[test]
    fn a_device_without_a_name_or_a_version_is_left_out_and_its_history_says_why() {
        let spi = json!({ "key": "firmware:spi", "kind": "firmware", "id": "spi",
            "name": "Internal SPI Controller", "version": null });
        let nameless = json!({ "key": "firmware:n", "kind": "firmware", "id": "n",
            "name": null, "version": "1" });
        let pk = json!({ "key": "firmware:pk", "kind": "firmware", "id": "pk",
            "name": "Platform Key", "vendor": "Unknown", "version": "2026" });
        let ready = read_of(&[ssd(), spi, bios(), nameless, pk.clone()]);
        let names: Vec<&Value> = ready
            .rows
            .iter()
            .filter(|row| row["depth"] == 0)
            .map(|row| &row["name"])
            .collect();
        assert_eq!(
            names,
            ["System Firmware", "PVC10 SK hynix 1024GB", "Platform Key"],
            "the one offered first, then as fwupd lists them"
        );
        let drive = row(&ready, "row:firmware:ssd");
        assert_eq!(
            drive["side"],
            json!([{ "said": "61001171" }]),
            "its version alone"
        );
        assert_eq!(
            drive["drawer"]["facts"],
            json!([
                { "name": "Nothing Offered", "said": "current version is 61001171: 61001171=same" },
                { "name": "firmware:failed", "said": "device was not in supported mode" }]),
            "why nothing's offered and why its last install failed, and no day it never had"
        );
        assert_eq!(
            row(&ready, "row:firmware:pk")["drawer"]["eyebrow"],
            "firmware",
            "a vendor fwupd doesn't know is none"
        );
        let head = |records: &[Value]| read_of(records).head.unwrap();
        let current = head(&[ssd(), pk]);
        assert_eq!(
            (current["said"].clone(), current.get("hue").cloned()),
            (json!("up to date"), None)
        );
        let mut other = bios();
        other["id"] = json!("b11");
        other["key"] = json!("firmware:b11");
        assert_eq!(head(&[bios(), other])["said"], "2 updates ready");
        assert!(
            ready
                .rows
                .iter()
                .all(|row| row["key"] != "row:firmware:security"),
            "no rating before fwupd gives one"
        );
    }

    #[test]
    fn a_devices_drawer_says_how_it_is_flashed_and_how_urgent_its_update_is() {
        let facts = |record: Value| {
            row(&read_of(&[record]), "row:firmware:b10")["drawer"]["facts"]
                .as_array()
                .unwrap()
                .clone()
        };
        let mut flashed = bios();
        flashed["version_lowest"] = json!("1.2.0");
        flashed["plugin"] = json!("uefi_capsule");
        flashed["protocols"] = json!(["org.uefi.capsule", "com.dell.dock"]);
        flashed["update"]["urgency"] = json!("high");
        let said = facts(flashed);
        let fact = |name: &str, said: &str| json!({ "name": name, "said": said });
        assert_eq!(
            said[0],
            fact("firmware:lowest", "1.2.0"),
            "the lowest it takes first"
        );
        assert!(
            said.contains(&fact("firmware:urgency", "high")),
            "how urgent fwupd says it is"
        );
        assert!(
            said.contains(&fact(
                "firmware:protocols",
                "org.uefi.capsule \u{b7} com.dell.dock"
            )),
            "each way it's flashed"
        );
        assert!(
            said.contains(&json!({ "name": "firmware:plugin", "said": "uefi_capsule",
                "identifies": true })),
            "the plugin, as a name"
        );
        assert!(
            facts(bios())
                .iter()
                .all(|fact| fact["name"] != "firmware:urgency"),
            "an urgency fwupd doesn't know is none"
        );
    }

    #[test]
    fn an_update_waits_for_the_restart_until_it_is_flashed() {
        let waiting = |state: &str, version: &str| {
            let mut record = bios();
            record["version"] = json!(version);
            record["update"] = Value::Null;
            record["problems"] = problems(&["update-pending"]);
            record["last_update"] = json!({ "state": state, "version": "1.13.0" });
            read_of(&[record])
        };
        let side = |ready: &Ready| row(ready, "row:firmware:b10")["side"].clone();
        assert_eq!(
            side(&waiting("pending", "1.12.0")),
            json!([{ "said": "1.13.0 at the restart \u{b7} from 1.12.0" }]),
            "pending, and held back by nothing"
        );
        let pending = waiting("pending", "1.12.0");
        let install = row(&pending, "row:firmware:b10:install");
        assert_eq!(
            (install["gone"].clone(), install["acts"].clone()),
            (json!(true), json!([])),
            "an install waiting for the restart is done with, asking nothing"
        );
        assert_eq!(
            side(&waiting("failed", "1.12.0")),
            json!([{ "said": "1.12.0" }]),
            "one that failed doesn't wait"
        );
        assert_eq!(
            side(&waiting("pending", "1.13.0")),
            json!([{ "said": "1.13.0" }]),
            "flashed at the restart, it waits no more"
        );
        // As fwupd says a BIOS whose capsule is staged: hidden, no longer
        // updatable, an update in progress, the new version only in its
        // history's release.
        let staged = |state: &str| {
            let mut record = bios();
            record["update"] = Value::Null;
            record["flags"] = json!(["internal", "needs-reboot", "updatable-hidden"]);
            record["problems"] = problems(&["require-ac-power", "update-in-progress"]);
            record["last_update"] = json!({ "state": state, "version": "1.13.0" });
            read_of(&[record, dock(1)])
        };
        let waits = staged("needs-reboot");
        let head = waits
            .head
            .as_ref()
            .expect("a headline with a device listed");
        assert_eq!(
            (side(&waits), head["said"].clone(), head["hue"].clone()),
            (
                json!([{ "said": "1.13.0 at the restart \u{b7} from 1.12.0" }]),
                json!("1 update ready"),
                json!("warning")
            ),
            "a device fwupd hides while its update waits for the restart stays listed"
        );
        assert_eq!(
            row(&waits, "row:firmware:b10:install")["note"],
            "restart to finish",
            "what its install says while it waits"
        );
        // Its own update, pending or in progress, blocks nothing while it
        // waits; anything else fwupd lists of it is still said, as is one
        // pending that fwupd names with none waiting, should it name one
        // of an update that failed or was flashed.
        let named = Some(json!("an update waiting to go in"));
        for (ready, how, by) in [
            (&waits, "staged, waiting", Some(json!("no charger"))),
            (&pending, "pending, waiting", None),
            (&waiting("failed", "1.12.0"), "that failed", named.clone()),
            (&waiting("pending", "1.13.0"), "flashed", named),
        ] {
            let said = blocked(ready, "row:firmware:b10");
            assert_eq!(said, by, "what blocks one {how}");
        }
        let failed = staged("failed");
        assert_eq!(
            (side(&failed), blocked(&failed, "row:firmware:b10")),
            (
                json!([{ "said": "1.12.0" }]),
                Some(json!("no charger \u{b7} another update going"))
            ),
            "one hidden with nothing waiting is listed by what fwupd names, each of them said"
        );
        let locked = json!({ "key": "firmware:pk", "kind": "firmware", "id": "pk",
            "name": "Platform Key", "version": "1", "problems": ["firmware-locked"] });
        let locked = read_of(&[locked]);
        assert_eq!(
            (
                row(&locked, "row:firmware:pk")["side"].clone(),
                blocked(&locked, "row:firmware:pk")
            ),
            (json!([{ "said": "1" }]), Some(json!("firmware locked"))),
            "nothing held back on the side with nothing offered, and what blocks it in its drawer"
        );
    }

    /// What a listed BIOS says: its side, its drawer's Blocked By, and
    /// its Install's note and acts where it has one.
    type Listed = (Value, Option<Value>, Option<(Value, Value)>);

    /// What the list says of a BIOS read beside a dock: its row where
    /// it is listed, and the headline.
    fn bios_said(record: Value) -> (Option<Listed>, Option<Value>) {
        let ready = read_of(&[record, dock(1)]);
        let listed = ready
            .rows
            .iter()
            .any(|row| row["key"] == "row:firmware:b10");
        let head = ready.head.as_ref().map(|head| head["said"].clone());
        let one = listed.then(|| {
            let install = ready
                .rows
                .iter()
                .find(|row| row["key"] == "row:firmware:b10:install");
            (
                row(&ready, "row:firmware:b10")["side"].clone(),
                blocked(&ready, "row:firmware:b10"),
                install.map(|install| (install["note"].clone(), install["acts"].clone())),
            )
        });
        (one, head)
    }

    /// A record with no update offered.
    fn nothing_offered(mut record: Value) -> Value {
        record["update"] = Value::Null;
        record
    }

    /// A record of a device fwupd knows firmware for.
    fn known(mut record: Value) -> Value {
        let flags = record["flags"].as_array_mut().expect("a record's flags");
        flags.push(json!(KNOWN));
        record
    }

    #[test]
    fn every_problem_the_rows_name_is_the_daemons_by_fwupds_own_bit() {
        let table = crate::firmware::PROBLEMS;
        for problem in STANDING.into_iter().chain(OWN).chain([TWIN]) {
            assert!(
                table.iter().any(|(_, name)| *name == problem),
                "{problem} is no name the daemon gives a problem, so no record holds it"
            );
        }
        // From fwupd's own answer through the daemon's record to the
        // list: a flash region hidden for each problem, and for one
        // past the table, fwupd knowing no firmware for it, then one
        // it does know firmware for, by its own bit for that.
        let listed = |bit: u32, knows: u64| {
            let region = json!({ "DeviceId": "spi", "Name": "Flash Region", "Version": "1.12.0",
                "Flags": 1u64 | knows | 1 << 37, "Problems": 1u64 << bit });
            let mut records =
                crate::firmware::records(&[region], &BTreeMap::new(), &BTreeMap::new());
            records.push(dock(1));
            let ready = read_of(&records);
            ready
                .rows
                .iter()
                .any(|row| row["key"] == "row:firmware:spi")
        };
        // Named here and not read from the lists under test, which a
        // name taken out of would follow.
        let out = [
            "is-emulated",
            "missing-license",
            "lower-priority",
            "insecure-platform",
            "firmware-locked",
        ];
        let kept_out: Vec<&str> = table
            .iter()
            .filter(|(bit, _)| !listed(*bit, 0))
            .map(|(_, name)| *name)
            .collect();
        assert_eq!(
            kept_out, out,
            "the problems a region fwupd knows no firmware for is no row under"
        );
        assert!(
            !listed(15, 0),
            "one hidden for a bit past the table is no row"
        );
        let supported = 1 << 5;
        assert_eq!(
            [
                listed(14, supported),
                listed(15, supported),
                listed(12, supported)
            ],
            [true, true, false],
            "whether one fwupd says it knows firmware for is a row: locked, then held by a \
             bit past the table, then the lesser of two"
        );
    }

    #[test]
    fn a_problem_that_stands_lists_no_hidden_device_fwupd_knows_no_firmware_for() {
        let out = (None, Some(json!("up to date")));
        let side = |record: Value| bios_said(record).0.map(|(side, blocks, _)| (side, blocks));
        // As fwupd says the BIOS's flash region, which it hides for good
        // and knows no firmware for; each named here, not read from the
        // list under test.
        for problem in [
            "is-emulated",
            "missing-license",
            "insecure-platform",
            "firmware-locked",
            "lower-priority",
            "problem-15",
        ] {
            for problems in [&[problem][..], &["system-power-too-low", problem]] {
                assert_eq!(
                    bios_said(nothing_offered(hidden(problems, ""))),
                    out,
                    "one with nothing offered that fwupd hides for a problem that stands \
                     stays out, as {problems:?} names one"
                );
            }
        }
        // As it says a dock's locked hub, which it has firmware for.
        for (problem, why) in [
            ("firmware-locked", "firmware locked"),
            ("insecure-platform", "an insecure signing key"),
            ("missing-license", "no licence"),
            ("is-emulated", "emulated"),
            ("problem-15", "problem-15"),
        ] {
            assert_eq!(
                side(known(nothing_offered(hidden(&[problem], "")))),
                Some((json!([{ "said": "1.12.0" }]), Some(json!(why)))),
                "one fwupd knows firmware for keeps its row while {problem} holds it"
            );
        }
        assert_eq!(
            bios_said(known(nothing_offered(hidden(&[TWIN], "")))),
            out,
            "the lesser of two fwupd takes for one stays out, known firmware or not"
        );
        // An ask that went unanswered, with no answer of before to
        // carry, moves none of them: each is a row or not as it is
        // answered with nothing offered. The mark is written as the
        // daemon's record writes it, not read from a name kept here.
        let is_row = |record: Value| bios_said(record).0.is_some();
        let unanswered = |record: Value| {
            let mut record = nothing_offered(record);
            record["unanswered_why"] = json!("no reply in time");
            record["unanswered"] = json!(true);
            record
        };
        let each = [
            hidden(&["firmware-locked"], ""),
            hidden(&["lower-priority"], ""),
            known(hidden(&["lower-priority"], "")),
            known(hidden(&["lower-priority"], "Device is busy.")),
            known(hidden(&["firmware-locked"], "")),
            hidden(&["require-ac-power"], ""),
            known(hidden(&[], "Device is busy.")),
            hidden(&[], "Device is busy."),
            known(hidden(&[], "")),
        ];
        let answered = each.clone().map(|record| is_row(nothing_offered(record)));
        assert_eq!(
            (answered, each.map(|record| is_row(unanswered(record)))),
            (
                [false, false, false, false, true, true, false, false, false],
                answered
            ),
            "whether one with nothing offered is a row, answered and then unanswered: a \
             locked region fwupd knows no firmware for, the lesser of two, the same known, \
             the same with words, a locked one known, one held for the charger, then \
             three held by words alone: known, not known, and known with no word of why"
        );
        // The lesser of two is a row where fwupd offers it an update,
        // as any device named a problem with one offered is.
        assert!(
            is_row(known(hidden(&["lower-priority"], ""))),
            "the lesser of two with an update offered is a row"
        );
        // Its own update in hand outranks what stands.
        let mut staged = nothing_offered(hidden(&["firmware-locked"], ""));
        staged["last_update"] = json!({ "state": "needs-reboot", "version": "1.13.0" });
        assert_eq!(
            side(staged).map(|(side, _)| side),
            Some(json!([{ "said": "1.13.0 at the restart \u{b7} from 1.12.0" }])),
            "one whose update waits for the restart stays listed beside a problem that stands"
        );
        let mut unread = nothing_offered(hidden(&["update-pending", "firmware-locked"], ""));
        unread["last_update"] = Value::Null;
        assert_eq!(
            side(unread).map(|(_, blocks)| blocks),
            Some(Some(json!(
                "an update waiting to go in \u{b7} firmware locked"
            ))),
            "one that names its own update staged, its history unread, stays listed"
        );
    }

    #[test]
    fn a_held_update_keeps_its_row_through_an_ask_that_went_unanswered() {
        use crate::firmware::answers::standing_in::Fwupd;
        use crate::firmware::answers::{Answers, Heard};
        // A hidden BIOS fwupd holds by its words alone, as it lists
        // one, at a version; asked by a round as the daemon asks, so
        // what is carried is what the daemon carries.
        let at = |answers: &mut Answers, version: &str, heard: Heard| {
            let device = json!({ "DeviceId": "b10", "Name": "System Firmware",
                "Version": version, "Flags": 1u64 | 1 << 37,
                "UpdateError": "Device is busy." });
            let (mut said, _) = answers.round(&Fwupd::listing(&[device]).offering("b10", heard), 0);
            bios_said(said.records.remove(1))
        };
        let asked = |answers: &mut Answers, heard: Heard| at(answers, "1.12.0", heard);
        let slow = || Err((None, "no reply in time".to_owned()));
        let held = || Ok(Some(json!({ "Version": "1.13.0" })));
        let mut answers = Answers::default();
        let listed = asked(&mut answers, held());
        assert_eq!(
            listed,
            (
                Some((
                    json!([{ "keep": 2, "said": "1.13.0 ready \u{b7} from 1.12.0" },
                        { "keep": 1, "said": "device is busy" }]),
                    Some(json!("device is busy")),
                    Some((json!("device is busy"), json!([])))
                )),
                Some(json!("1 update ready"))
            ),
            "a held update answered: its side, what blocks it, an Install that says why \
             and does nothing, and the headline"
        );
        assert_eq!(
            [asked(&mut answers, slow()), asked(&mut answers, slow())],
            [listed.clone(), listed.clone()],
            "the same through two asks that went unanswered in a row"
        );
        assert_eq!(
            asked(&mut answers, Ok(None)).0,
            None,
            "and gone once fwupd answers that it offers none"
        );
        assert_eq!(
            asked(&mut answers, slow()).0,
            None,
            "an ask unanswered after that carries the none, and no update from before it"
        );
        let mut moved = Answers::default();
        asked(&mut moved, held());
        assert_eq!(
            at(&mut moved, "1.13.0", slow()).0,
            None,
            "an update held isn't carried to the device once its version moved"
        );
        assert_eq!(
            asked(&mut Answers::default(), slow()).0,
            None,
            "one never answered has nothing carried, so no row"
        );
    }

    #[test]
    fn a_problem_that_stands_still_says_why_an_offered_update_wont_go_in() {
        // A problem that stands still says why an update won't go in, as
        // one newer than the daemon's table does by its bit.
        for (problem, why) in [
            ("firmware-locked", "firmware locked"),
            ("problem-15", "problem-15"),
        ] {
            let why = json!(why);
            assert_eq!(
                bios_said(hidden(&[problem], "")),
                (
                    Some((
                        json!([{ "said": "1.13.0 ready \u{b7} from 1.12.0", "keep": 2 },
                            { "said": why.clone(), "keep": 1 }]),
                        Some(why.clone()),
                        Some((why, json!([])))
                    )),
                    Some(json!("1 update ready"))
                ),
                "one offered an update and hidden for {problem} is listed and says so, \
                 its Install asking nothing"
            );
        }
        // As fwupd says one it holds for a problem past the daemon's
        // table and for something it has only words for.
        let why = json!("device is busy");
        assert_eq!(
            bios_said(hidden(&["problem-15"], "Device is busy.")),
            (
                Some((
                    json!([{ "said": "1.13.0 ready \u{b7} from 1.12.0", "keep": 2 },
                        { "said": why.clone(), "keep": 1 }]),
                    Some(json!("device is busy \u{b7} problem-15")),
                    Some((why, json!([])))
                )),
                Some(json!("1 update ready"))
            ),
            "fwupd's own words lead a problem that has none, which the drawer says after"
        );
        assert_eq!(
            bios_said(hidden(
                &["require-ac-power", "problem-15"],
                "Device is busy."
            ))
            .0
            .map(|(_, blocks, _)| blocks),
            Some(Some(json!("no charger \u{b7} problem-15"))),
            "a problem the words name stands in for fwupd's words, the key still last"
        );
    }

    #[test]
    fn a_device_fwupd_hides_is_listed_where_something_says_why() {
        let said = bios_said;
        // As fwupd says a BIOS that is up to date once the charger is out.
        assert_eq!(
            said(nothing_offered(hidden(&["require-ac-power"], ""))),
            (
                Some((
                    json!([{ "said": "1.12.0" }]),
                    Some(json!("no charger")),
                    None
                )),
                Some(json!("up to date"))
            ),
            "one with nothing offered stays listed while fwupd names what hides it"
        );
        // As an fwupd that names no problem says a BIOS whose capsule is
        // staged: its history alone says why it is hidden.
        let mut staged = nothing_offered(hidden(&[], ""));
        staged["last_update"] = json!({ "state": "needs-reboot", "version": "1.13.0" });
        assert_eq!(
            said(staged).0.map(|(side, blocks, _)| (side, blocks)),
            Some((
                json!([{ "said": "1.13.0 at the restart \u{b7} from 1.12.0" }]),
                None
            )),
            "one whose update waits for the restart stays listed with nothing named"
        );
        // As fwupd says that BIOS where its history can't be read: nothing
        // offered and nothing known to wait, so its drawer alone says it.
        let mut unread = nothing_offered(hidden(&["require-ac-power", "update-in-progress"], ""));
        unread["last_update"] = Value::Null;
        assert_eq!(
            said(unread),
            (
                Some((
                    json!([{ "said": "1.12.0" }]),
                    Some(json!("no charger \u{b7} another update going")),
                    None
                )),
                Some(json!("up to date"))
            ),
            "one staged with its history unread says so in its drawer alone"
        );
        let why = json!("device is busy");
        assert_eq!(
            said(hidden(&[], "Device is busy.\n")),
            (
                Some((
                    json!([{ "said": "1.13.0 ready \u{b7} from 1.12.0", "keep": 2 },
                        { "said": why.clone(), "keep": 1 }]),
                    Some(why.clone()),
                    Some((why, json!([])))
                )),
                Some(json!("1 update ready"))
            ),
            "one offered an update and hidden for no problem fwupd names says fwupd's own \
             words for why, on its side, in its drawer and on an Install that asks nothing"
        );
        assert_eq!(
            said(hidden(&[], "")),
            (None, Some(json!("up to date"))),
            "one offered an update and hidden with no word of why stays out, uncounted"
        );
        assert_eq!(
            said(nothing_offered(hidden(&[], "Device is busy."))),
            (None, Some(json!("up to date"))),
            "fwupd's words alone list no device that has nothing offered"
        );
        // fwupd keeps the same words for why a last update failed, on a
        // device it doesn't hide.
        let mut seen = bios();
        seen["update_error"] = json!("Device is busy.");
        let seen = read_of(&[seen]);
        assert_eq!(
            (
                blocked(&seen, "row:firmware:b10"),
                row(&seen, "row:firmware:b10:install")["acts"].clone()
            ),
            (None, json!([{ "key": "verb:more", "step": "rows" }])),
            "its words block nothing of one fwupd doesn't hide, whose Install asks"
        );
    }

    #[test]
    fn a_devices_own_update_in_hand_asks_nothing() {
        // Only its own update named, so nothing else holds the Install.
        let own = hidden(&["update-pending", "update-in-progress"], "");
        // One going in alone, as fwupd names an install from its start,
        // and one pending alone, which names nothing going in.
        let writing = hidden(&["update-in-progress"], "");
        let pended = hidden(&["update-pending"], "");
        let held = "an update waiting to go in";
        let rest = "restart to finish";
        let mut waits = nothing_offered(own.clone());
        waits["last_update"] = json!({ "state": "needs-reboot", "version": "1.13.0" });
        let acting = |going: Option<&str>, ended: Option<Ended>| Acting {
            going: going.map(str::to_owned),
            ended: ended
                .into_iter()
                .map(|how| ("install:b10".to_owned(), how))
                .collect(),
            ..Acting::default()
        };
        let going = acting(Some("install:b10"), None);
        let done = acting(None, Some(Ended::Done));
        let stopped = || acting(None, Some(Ended::Stopped(50)));
        // The last is a stopped install fwupd then staged: it names an
        // update in progress still, and waits.
        for (record, acting, note, how) in [
            (&own, going, "installing", "going"),
            (&own, done, "installed", "ended well"),
            (&own, stopped(), "installing", "going on"),
            (&writing, stopped(), "installing", "going on, named alone"),
            (&pended, stopped(), held, "pending alone, stopped for"),
            (&waits, Acting::default(), rest, "waiting"),
            (&waits, stopped(), rest, "waiting, stopped for"),
        ] {
            let ready = read(std::slice::from_ref(record), &acting, &words());
            // Its Install and the step inside it, where it holds one.
            let asks: Vec<&Value> = ready
                .rows
                .iter()
                .filter(|row| {
                    let key = row["key"].as_str().unwrap_or("");
                    key.starts_with("row:firmware:b10:install")
                })
                .flat_map(|row| row["acts"].as_array().into_iter().flatten())
                .filter(|act| !act["ask"].is_null())
                .collect();
            let said = row(&ready, "row:firmware:b10:install")["note"].clone();
            assert_eq!(
                (said, asks),
                (json!(note), Vec::new()),
                "the Install of one whose own update is {how} says so and asks nothing"
            );
        }
    }

    #[test]
    fn a_stopped_install_outlasts_its_watch_while_fwupd_names_it_going() {
        let writing = hidden(&["update-in-progress"], "");
        let pended = hidden(&["update-pending"], "");
        let mut another = writing.clone();
        another["id"] = json!("d1");
        // A record with no id that names an update going in, which no
        // device's is, as the host's has none: it lists no device, so
        // an install asked with no device named, whose key ends at
        // the colon, isn't kept by it.
        let mut nameless = writing.clone();
        nameless["id"] = Value::Null;
        let refused = Ended::Refused("no".to_owned());
        let stop = Ended::Stopped(50);
        let install = "install:b10";
        for (key, how, record, kept, wrong) in [
            (install, stop.clone(), &writing, true, "one going in went"),
            (install, stop.clone(), &pended, false, "one idle stayed"),
            (install, stop.clone(), &another, false, "another's kept it"),
            (install, Ended::Done, &writing, false, "one done stayed"),
            (install, refused, &writing, false, "one refused stayed"),
            ("fix:b10", stop.clone(), &writing, false, "a fix stayed"),
            ("setup", stop.clone(), &writing, false, "a setup stayed"),
            ("install:", stop, &nameless, false, "a nameless one kept it"),
        ] {
            let mut acting = Acting {
                going: Some("fix:boot-order".to_owned()),
                ended: BTreeMap::from([(key.to_owned(), how)]),
                ..Acting::default()
            };
            acting.read(&BTreeMap::new(), std::slice::from_ref(record));
            acting.let_go();
            assert_eq!(
                (acting.ended.contains_key(key), acting.going.is_some()),
                (kept, true),
                "as Firmware's watch ended, {wrong}, or the act going was let go"
            );
        }
    }

    /// How each act's end is kept as it ends, by its key, whether
    /// Firmware is watched, and whether fwupd's last answer listed b10.
    #[test]
    fn only_a_stopped_install_of_a_listed_device_is_kept_unwatched() {
        let listed = [nothing_offered(bios())];
        let stop = Ended::Stopped(30);
        let no = Ended::Refused("no".to_owned());
        let kept = |key: &str, how: &Ended, watched: bool, records: &[Value]| {
            let mut acting = Acting::default();
            acting.read(&BTreeMap::new(), records);
            assert!(acting.begin(key), "an act begins where none goes");
            acting.end(key.to_owned(), how.clone(), watched);
            assert_eq!(acting.going, None, "an act ended is going still");
            (
                acting.ended.contains_key(key),
                acting.unread.contains_key(key),
            )
        };
        assert_eq!(
            [
                kept("install:b10", &stop, true, &listed),
                kept("install:b10", &stop, false, &listed),
                kept("install:b10", &stop, true, &[]),
                kept("install:b10", &stop, false, &[]),
                kept("install:b10", &Ended::Done, true, &listed),
                kept("install:b10", &Ended::Done, false, &listed),
                kept("install:b10", &no, true, &listed),
                kept("install:b10", &no, false, &listed),
                kept("fix:b10", &stop, true, &listed),
                kept("fix:b10", &stop, false, &listed),
                kept("setup", &stop, false, &listed),
            ],
            [
                (true, true),
                (true, true),
                (true, false),
                (false, false),
                (true, false),
                (false, false),
                (true, false),
                (false, false),
                (true, false),
                (false, false),
                (false, false),
            ],
            "whether an act's end is kept, and kept unread: an install stopped, watched \
             and not, listed and not; one done; one refused; a fix stopped; a setup stopped"
        );
    }

    /// An install stopped with the launcher shut is judged by what
    /// fwupd says after, never by what it said before: its records
    /// are as old as Firmware's last watch.
    #[test]
    fn a_stopped_install_is_kept_until_fwupd_is_asked_of_it_again() {
        let before = [nothing_offered(bios())];
        let key = "install:b10";
        let none = BTreeMap::new();
        let mut acting = Acting::default();
        acting.read(&none, &before);
        acting.begin(key);
        acting.end(key.to_owned(), Ended::Stopped(30), false);
        acting.let_go();
        let unread = acting.ended.contains_key(key);
        // An ask that began before it stopped speaks of none of it,
        // and nor does an answer that leaves its device out.
        acting.read(&none, &before);
        acting.let_go();
        let early = acting.ended.contains_key(key);
        let stopped = acting.unread.clone();
        acting.read(&stopped, &[dock(1)]);
        acting.let_go();
        let left_out = acting.ended.contains_key(key);
        acting.read(&stopped, &[hidden(&["update-in-progress"], "")]);
        acting.let_go();
        let going = acting.ended.contains_key(key);
        acting.read(&none, &before);
        acting.let_go();
        let idle = acting.ended.contains_key(key);
        assert_eq!(
            [unread, early, left_out, going, idle],
            [true, true, true, true, false],
            "whether it is kept: by an answer from before it, after an ask begun before \
             it stopped, by an answer that leaves its device out, by one naming it \
             going, and by one naming none"
        );
        // Kept so, an install asked again while another act goes is
        // refused, and loses nothing by it.
        acting.end(key.to_owned(), Ended::Stopped(30), false);
        let busy = [acting.begin("fix:a"), acting.begin(key)];
        acting.end("fix:a".to_owned(), Ended::Done, false);
        assert_eq!(
            (busy, acting.ended.len(), acting.unread.len()),
            ([true, false], 1, 1),
            "whether a fix begins and the kept install beside it, and how many ends are \
             kept and unread after"
        );
        // Begun and stopped again while one ask goes, it is unread
        // still: that answer is from before its second stop, though
        // the ask began with its key unread.
        let first = acting.unread.clone();
        let again = acting.begin(key);
        let cleared = (acting.ended.len(), acting.unread.len());
        acting.end(key.to_owned(), Ended::Stopped(30), false);
        acting.read(&first, &before);
        let second = acting.unread.clone();
        acting.read(&second, &before);
        assert_eq!(
            (again, cleared, second.len(), acting.unread.len()),
            (true, (0, 0), 1, 0),
            "whether it begins again, how many ends are kept and unread once it has, and \
             how many are unread after an answer to an ask begun before its second stop \
             and after one to an ask begun since"
        );
    }

    #[test]
    fn its_own_update_blocks_a_device_until_that_is_in_hand() {
        let staged = hidden(
            &["update-pending", "require-ac-power", "update-in-progress"],
            "",
        );
        let said = |going: Option<&str>, ended: Option<(&str, Ended)>| {
            let acting = Acting {
                going: going.map(str::to_owned),
                ended: ended
                    .into_iter()
                    .map(|(key, how)| (key.to_owned(), how))
                    .collect(),
                ..Acting::default()
            };
            let ready = read(std::slice::from_ref(&staged), &acting, &words());
            (
                row(&ready, "row:firmware:b10")["side"][1]["said"].clone(),
                blocked(&ready, "row:firmware:b10"),
            )
        };
        let each = (
            json!("an update waiting to go in"),
            Some(json!(
                "an update waiting to go in \u{b7} no charger \u{b7} another update going"
            )),
        );
        let others = (json!("no charger"), Some(json!("no charger")));
        assert_eq!(
            said(None, None),
            each,
            "with nothing known to wait and an update still offered, a staged update is \
             still said: the first on the side, each in the drawer"
        );
        assert_eq!(
            said(Some("install:b10"), None),
            others,
            "while its own install goes, that is no other's update holding it"
        );
        assert_eq!(
            said(None, Some(("install:b10", Ended::Done))),
            others,
            "nor once its install ended well, before fwupd's history says it waits"
        );
        assert_eq!(
            said(None, Some(("install:b10", Ended::Stopped(50)))),
            others,
            "nor where the daemon stopped waiting for it and fwupd goes on with it"
        );
        assert_eq!(
            said(Some("install:d1"), None),
            each,
            "another device's install going is another's"
        );
        assert_eq!(
            said(None, Some(("install:b10", Ended::Refused("No.".into())))),
            each,
            "an install of its own that didn't go leaves what fwupd names said"
        );
        let read_unread = read_of(std::slice::from_ref(&staged));
        let install = row(&read_unread, "row:firmware:b10:install");
        assert_eq!(
            (install["note"].clone(), install["acts"].clone()),
            (json!("an update waiting to go in"), json!([])),
            "its Install says the same and asks nothing"
        );
        // fwupd 2.0.0 joins every reason it hides a device for into its
        // words, a named one's too, where its main of 2026-12-11 keeps
        // only those it has no key for (`fu_device_ensure_inhibits`), so
        // the words may say its own update, which no key tells apart.
        let worded = hidden(&["update-in-progress"], "An update is in progress.");
        let going = Acting {
            going: Some("install:b10".to_owned()),
            ..Acting::default()
        };
        let by = |acting: &Acting| {
            let ready = read(std::slice::from_ref(&worded), acting, &words());
            blocked(&ready, "row:firmware:b10")
        };
        assert_eq!(
            (by(&going), by(&Acting::default())),
            (None, Some(json!("another update going"))),
            "fwupd's words stand in for nothing while its own update is in hand, nor \
             beside a problem it names"
        );
    }

    /// An attribute named for its id, passing or not, with `fields` over
    /// what fwupd says of one.
    fn attribute(id: &str, level: Option<u64>, passed: bool, fields: Value) -> Value {
        let mut one = json!({ "id": id, "summary": format!("{id} summary"), "level": level,
            "result": if passed { "enabled" } else { "not-enabled" },
            "passes_as": "enabled", "passed": passed,
            "flags": if passed { json!(["success"]) } else { json!([]) } });
        if let Value::Object(fields) = fields {
            for (field, value) in fields {
                one[field] = value;
            }
        }
        one
    }

    fn rated(security: &str, attributes: Vec<Value>) -> Value {
        json!({ "key": "firmware:host", "kind": "firmware", "security": security,
            "attributes": Value::Array(attributes) })
    }

    /// A machine at level 1, lowered, with an attribute of each kind.
    fn counted() -> Value {
        rated(
            "HSI:1! (v2.1.9)",
            vec![
                attribute("tpm", Some(1), true, json!({})),
                attribute(
                    "lockdown",
                    None,
                    false,
                    json!({ "flags": ["runtime-issue", "action-config-os"] }),
                ),
                attribute(
                    "rollback",
                    Some(2),
                    false,
                    json!({ "flags": ["action-config-fw"],
                "bios_setting": { "id": "AllowBiosDowngrade", "current": "Enabled" } }),
                ),
                attribute(
                    "mtd",
                    Some(2),
                    false,
                    json!({ "result": "not-supported", "flags": ["missing-data"] }),
                ),
                attribute("iommu", Some(2), true, json!({})),
                attribute(
                    "cet",
                    None,
                    true,
                    json!({ "flags": ["success", "runtime-issue"] }),
                ),
                attribute("smap", Some(4), false, json!({ "summary": "" })),
                attribute(
                    "swap",
                    None,
                    false,
                    json!({
                "flags": ["runtime-issue", "can-fix", "can-undo"],
                "kernel": { "current": "none", "target": "integrity" } }),
                ),
                attribute(
                    "hidden",
                    Some(1),
                    true,
                    json!({ "flags": ["success", "can-undo"] }),
                ),
            ],
        )
    }

    #[test]
    fn security_lists_each_failing_attribute_first_and_what_lowers_it() {
        let ready = read_of(&[bios(), counted()]);
        let inside: Vec<&Value> = ready
            .rows
            .iter()
            .filter(|row| row["parent"] == "row:firmware:security")
            .map(|row| &row["name"])
            .collect();
        assert_eq!(
            inside,
            [
                "rollback summary",
                "mtd summary",
                "smap",
                "lockdown summary",
                "swap summary",
                "tpm summary",
                "hidden summary",
                "iommu summary",
                "cet summary",
                "Security Level"
            ],
            "failing first, each part by level, what's running last, a name without a summary"
        );
        let facts = &row(&ready, "row:firmware:security")["drawer"]["facts"];
        let needed = "rollback summary not enabled \u{b7} mtd summary not supported \u{b7} unread";
        assert_eq!(
            facts[0],
            json!({ "name": "Needed for Level 2", "said": needed }),
            "the next level's failing attributes, one fwupd couldn't read included"
        );
        assert_eq!(
            facts[1],
            json!({ "name": "Lowered By",
                "said": "lockdown summary not enabled \u{b7} swap summary not enabled" }),
            "what's running that fails, and not what passes"
        );
    }

    #[test]
    fn an_attributes_drawer_and_steps_say_what_changes_it() {
        let ready = read_of(&[bios(), counted()]);
        let drawer = |id: &str| {
            row(&ready, &format!("row:firmware:security:{id}"))["drawer"]["facts"].clone()
        };
        assert_eq!(
            drawer("rollback")[2],
            json!({ "name": "Firmware Setting", "said": "AllowBiosDowngrade", "identifies": true }),
            "its firmware setting, after what passing finds and where it's fixed"
        );
        let kernel = json!({ "name": "firmware:kernel-should-be", "said": "integrity" });
        assert!(
            drawer("swap").as_array().unwrap().contains(&kernel),
            "the kernel's setting to pass"
        );
        let keys: Vec<&str> = ready
            .rows
            .iter()
            .filter_map(|row| row["key"].as_str())
            .collect();
        assert!(
            keys.contains(&"row:firmware:security:swap:fix")
                && !keys.contains(&"row:firmware:security:swap:undo"),
            "a failing attribute fwupd can change is secured, not undone"
        );
        assert!(
            keys.contains(&"row:firmware:security:hidden:undo"),
            "a passing one fwupd can put back is undone"
        );
    }

    #[test]
    fn only_a_runtime_issue_lowers_and_nothing_is_needed_past_the_top() {
        let quiet = read_of(&[
            bios(),
            rated(
                "HSI:2! (v2.1.9)",
                vec![
                    attribute(
                        "updates",
                        None,
                        false,
                        json!({ "flags": ["runtime-updates"] }),
                    ),
                    attribute(
                        "attestation",
                        None,
                        false,
                        json!({ "flags": ["runtime-attestation"] }),
                    ),
                ],
            ),
        ]);
        assert_eq!(
            row(&quiet, "row:firmware:security")["drawer"]["facts"],
            json!([]),
            "only a runtime issue lowers the level"
        );
        let top = read_of(&[
            bios(),
            rated("HSI:5", vec![attribute("later", Some(6), false, json!({}))]),
        ]);
        assert_eq!(
            row(&top, "row:firmware:security")["drawer"]["facts"],
            json!([]),
            "nothing is needed past the top level"
        );
    }

    #[test]
    fn an_act_waited_for_too_long_says_how_long() {
        let device = |minutes: Value| {
            let mut record = bios();
            record["update"]["install_minutes"] = minutes;
            install_patience(&device_of(&record))
        };
        assert_eq!(device(json!(25)), 50, "twice what fwupd says it takes");
        assert_eq!(device(json!(3)), 30, "never under the least");
        assert_eq!(
            device(Value::Null),
            30,
            "the least, where fwupd gives no length"
        );
        let mut acting = Acting::default();
        acting
            .ended
            .insert("install:b10".to_owned(), Ended::Stopped(50));
        let stopped = read(&[bios()], &acting, &words());
        assert_eq!(
            row(&stopped, "row:firmware:b10:install")["note"],
            "didn't install \u{b7} stopped waiting after 50 min",
            "how long it was waited for, not fwupdmgr's words"
        );
        let failing = json!({ "key": "firmware:host", "kind": "firmware",
            "security": "HSI:1", "attributes": [{ "id": "a", "summary": "A", "level": 2,
                "result": "not-enabled", "passed": false, "flags": ["can-fix"] }] });
        acting.ended.clear();
        acting.ended.insert("fix:a".to_owned(), Ended::Stopped(2));
        let fix = read(&[bios(), failing.clone()], &acting, &words());
        assert_eq!(
            row(&fix, "row:firmware:security:a:fix")["note"],
            "didn't secure \u{b7} stopped waiting after 2 min"
        );
        acting.ended.insert("fix:a".to_owned(), Ended::Done);
        let done = read(&[bios(), failing], &acting, &words());
        let secured = row(&done, "row:firmware:security:a:fix");
        assert_eq!(
            (
                secured["note"].clone(),
                secured["gone"].clone(),
                secured["acts"].clone()
            ),
            (json!("secured"), json!(true), json!([])),
            "a change that's done is done with, asking nothing"
        );
        assert_eq!(
            row(&fix, "row:firmware:security:a:fix").get("gone"),
            None,
            "one that stopped may be tried again"
        );
    }
}
