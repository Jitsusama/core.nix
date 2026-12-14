//! The Home Network's rows as the socket serves them, ready to draw
//! (ready-rows' wire): made once in each vocabulary a listener asks for,
//! the launcher's words.json and its number settings, both read only from
//! the Nix store, and made again with each read of the network, and when
//! net's record says a different worst or tells of its devices anew, so a
//! watch is told only the rows that changed.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

use ready_rows::kept::Kept;
use ready_rows::numbers::Numbers;
use serde_json::{Value, json};

use crate::drawers;
use crate::model::HomeNetwork;
use crate::net;
use crate::place;
use crate::rows::{self, Words};

/// The kind every row's record is.
pub const ROW: &str = "row";

/// Where the vocabularies read live.
const STORE: &str = "/nix/store/";

/// A vocabulary's rows' records, by key, each `{ key, kind: "row", row }`.
pub type Made = BTreeMap<String, Value>;

/// Where a vocabulary's words and number settings are read from.
pub type Said = (PathBuf, Option<PathBuf>);

/// The rows made in one vocabulary, and what of net's they were made
/// with, so each is known to be behind net on its own.
struct Vocabulary {
    words: Words,
    numbers: Numbers,
    kept: Kept,
    made: Made,
    made_with: Net,
}

impl Vocabulary {
    /// Makes its rows again from the network, each keeping its spaced
    /// order where it can, and the place's own drawer beside them; none
    /// while there's no network yet. The map is offered where there's a
    /// `map` page to open.
    fn make(&mut self, network: Option<&HomeNetwork>, map: Option<&rows::Map>, net: &Net) {
        let (rows, beside) = network.map_or_else(Default::default, |network| {
            (
                rows::rows(network, &self.words, &self.numbers, map, &net.devices),
                std::iter::once(place::record(network, &self.words, &self.numbers))
                    .chain(drawers::records(
                        network,
                        &net.devices,
                        &self.words,
                        &self.numbers,
                    ))
                    .collect(),
            )
        });
        self.kept.take(rows, beside);
        self.made = self
            .kept
            .all()
            .filter_map(|record| Some((record["key"].as_str()?.to_owned(), record.clone())))
            .collect();
        self.made_with = net.clone();
    }
}

/// The map of the network the rows offer: its page, and net's record it's
/// drawn from (modules/net), read for what's worth a look whenever net
/// has written it anew.
pub struct Mapped {
    pub page: String,
    pub record: PathBuf,
}

/// What net's record said, as of when it was written; how old it was
/// when first seen, and when that was on the clock that stops while the
/// machine sleeps; and whether it had stood past `net::STALE_AFTER` when
/// heard. None written while there's no record.
struct Heard {
    written: Option<SystemTime>,
    aged: u64,
    seen: Instant,
    old: bool,
    net: Net,
}

/// How long a record has stood unwritten at `awake`, in seconds: `aged`
/// as it was when `seen`, and older by the time the machine has been
/// awake since. net asks nothing while the machine sleeps, nor stamps a
/// record, so after a night's suspend its record is hours old by the
/// wall clock yet written again within the minute; aged awake, a live
/// net never reads as stopped.
fn stood(aged: u64, seen: Instant, awake: Instant) -> u64 {
    aged + awake.saturating_duration_since(seen).as_secs()
}

/// What the rows draw of net's record: the worst it finds, which the map
/// says, and what it tells of the devices it reads over their own
/// interfaces, and whether it has gone quiet, its record unwritten too
/// long to trust. Nothing while net doesn't run or there's no map.
#[derive(Debug, Clone, Default, PartialEq)]
struct Net {
    worst: Option<String>,
    devices: net::Said,
    quiet: bool,
}

/// Every vocabulary asked for, where they may be read from, the map of
/// the network if there's one to open, and what net last said of it.
pub struct Vocabularies {
    store: PathBuf,
    map: Option<Mapped>,
    heard: Option<Heard>,
    held: HashMap<Said, Vocabulary>,
}

impl Default for Vocabularies {
    fn default() -> Self {
        Vocabularies::within(PathBuf::from(STORE))
    }
}

impl Vocabularies {
    /// Vocabularies read only from under `store`, the Nix store but in
    /// tests.
    pub fn within(store: PathBuf) -> Vocabularies {
        Vocabularies {
            store,
            map: None,
            heard: None,
            held: HashMap::new(),
        }
    }

    /// The same, its rows offering the map of the network at `map`.
    pub fn mapped(self, map: Option<Mapped>) -> Vocabularies {
        Vocabularies { map, ..self }
    }

    /// The vocabulary at `words`, said in the number settings at
    /// `numbers` if any, read the first time it's asked for and its rows
    /// made from `network`; or why it can't be read.
    pub fn rows_in(
        &mut self,
        words: &str,
        numbers: Option<&str>,
        network: Option<&HomeNetwork>,
    ) -> Result<Said, String> {
        let said = (
            self.in_store(words)?,
            numbers.map(|numbers| self.in_store(numbers)).transpose()?,
        );
        if self.held.contains_key(&said) {
            return Ok(said);
        }
        let numbers = match &said.1 {
            Some(path) => Numbers::read(&read(path)?),
            None => Numbers::default(),
        };
        let mut vocabulary = Vocabulary {
            words: Words::read(&read(&said.0)?)?,
            numbers,
            kept: Kept::default(),
            made: Made::new(),
            made_with: Net::default(),
        };
        self.hear(SystemTime::now(), Instant::now());
        vocabulary.make(network, self.map_now().as_ref(), self.net());
        self.held.insert(said.clone(), vocabulary);
        Ok(said)
    }

    /// The rows made in a vocabulary read before.
    pub fn made(&self, said: &Said) -> Option<&Made> {
        self.held.get(said).map(|vocabulary| &vocabulary.made)
    }

    /// Makes every vocabulary's rows again from the network, answering
    /// with what each held before.
    pub fn make(&mut self, network: &HomeNetwork) -> HashMap<Said, Made> {
        self.hear(SystemTime::now(), Instant::now());
        // Heard once for every vocabulary, so each says the same.
        let map = self.map.as_ref().map(|map| rows::Map {
            page: &map.page,
            worst: self
                .heard
                .as_ref()
                .and_then(|heard| heard.net.worst.as_deref()),
            quiet: self.heard.as_ref().is_some_and(|heard| heard.net.quiet),
        });
        let net = self
            .heard
            .as_ref()
            .map_or(&NOTHING_HEARD, |heard| &heard.net);
        self.held
            .iter_mut()
            .map(|(said, vocabulary)| {
                let before = std::mem::take(&mut vocabulary.made);
                vocabulary.make(Some(network), map.as_ref(), net);
                (said.clone(), before)
            })
            .collect()
    }

    /// Lets go of every vocabulary nobody watches, so a shell's words
    /// from before a switch aren't made again for nobody.
    pub fn keep(&mut self, watched: impl Fn(&Said) -> bool) {
        self.held.retain(|said, _| watched(said));
    }

    /// A file's path, once it's found to be in the store.
    fn in_store(&self, path: &str) -> Result<PathBuf, String> {
        let found = Path::new(path)
            .canonicalize()
            .map_err(|error| format!("{path} can't be found: {error}"))?;
        if !found.starts_with(&self.store) || !found.is_file() {
            return Err(format!("{path} isn't a file in {}", self.store.display()));
        }
        Ok(found)
    }
}

impl Vocabularies {
    /// Whether net's record says a different worst, or tells of its
    /// devices otherwise, than any vocabulary's rows were last made with,
    /// as `make` would read it now. net writes
    /// its record each minute, and it's read again only once it's written
    /// anew, a look at its time costing far less than reading it whole.
    /// It's held against what each vocabulary was made with rather than
    /// what was last heard, since a vocabulary asked for between looks
    /// hears too, and may hear a worst net has since dropped. With no map
    /// nothing is heard and every vocabulary was made with nothing.
    pub fn net_moved(&mut self) -> bool {
        self.hear(SystemTime::now(), Instant::now());
        let now = self.net();
        self.held
            .values()
            .any(|vocabulary| &vocabulary.made_with != now)
    }

    /// What net was last heard to say, or nothing.
    fn net(&self) -> &Net {
        self.heard
            .as_ref()
            .map_or(&NOTHING_HEARD, |heard| &heard.net)
    }

    /// Hears net's record again at `now`, with `awake` this moment on the
    /// clock that stops in a suspend, if it's been written since it was
    /// last heard, or has stood unwritten past `net::STALE_AFTER` since,
    /// so a record net stopped writing stops saying its devices answer.
    /// Its time is taken before it's read, so a write between the two is
    /// heard on the next look rather than missed.
    fn hear(&mut self, now: SystemTime, awake: Instant) {
        let Some(map) = &self.map else { return };
        let written = std::fs::metadata(&map.record)
            .and_then(|record| record.modified())
            .ok();
        let (aged, seen) = match &self.heard {
            Some(heard) if heard.written == written => (heard.aged, heard.seen),
            // A record seen to change was written since the last look.
            Some(_) => (0, awake),
            // One found at the daemon's start is aged by the wall clock,
            // which counts any suspend since it was written: a runtime
            // folder outlives one, so this may call a live net's record
            // old until its next write, within the minute.
            None => (
                written
                    .and_then(|at| now.duration_since(at).ok())
                    .map_or(0, |age| age.as_secs()),
                awake,
            ),
        };
        let unwritten = stood(aged, seen, awake);
        let old = written.is_some() && unwritten > net::STALE_AFTER;
        let was_old = self.heard.as_ref().is_some_and(|before| before.old);
        if self
            .heard
            .as_ref()
            .is_some_and(|before| before.written == written && before.old == old)
        {
            return;
        }
        // Said once each way, so a net that stopped is found in the
        // journal beside the time its rows went quiet.
        if old != was_old {
            let record = map.record.display();
            if old {
                eprintln!(
                    "eero: net's record at {record} stood unwritten {unwritten} s, so it's quiet"
                );
            } else if written.is_some() {
                eprintln!("eero: net's record at {record} is written again");
            } else {
                eprintln!("eero: net's record at {record} is gone");
            }
        }
        self.heard = Some(Heard {
            written,
            aged,
            seen,
            old,
            net: heard(&map.record, old),
        });
    }

    /// The map's page, with the worst net was last heard to find.
    fn map_now(&self) -> Option<rows::Map<'_>> {
        self.map.as_ref().map(|map| rows::Map {
            page: &map.page,
            worst: self.net().worst.as_deref(),
            quiet: self.net().quiet,
        })
    }
}

/// What's drawn while net is heard saying nothing.
static NOTHING_HEARD: Net = Net {
    worst: None,
    devices: net::Said::NOTHING,
    quiet: false,
};

/// What net's record at `record` says, read once for both the worst and
/// the devices; nothing while there's no record to read, since net may
/// not run here. A record that's `old` says its devices as not answering
/// and no worst, since what net found worst before it stopped isn't
/// what's worst now, and says net quiet, so the map doesn't read as
/// all clear.
fn heard(record: &Path, old: bool) -> Net {
    // A record that can't be read or parsed says nothing, as none does;
    // net writes it whole, so this is a net mid-write or not net's.
    let Some(record) = std::fs::read_to_string(record)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
    else {
        return Net {
            quiet: old,
            ..Net::default()
        };
    };
    let devices = net::Said::read(&record);
    if old {
        return Net {
            worst: None,
            devices: devices.unanswering(),
            quiet: true,
        };
    }
    Net {
        worst: worst(&record),
        devices,
        quiet: false,
    }
}

/// The worst of what net finds worth a look in its record, in net's
/// words: the first of its concerns, which net lists worst first, but
/// the internet's ceilings, which are the line's speed rather than a
/// fault (net's own view says them apart). None while there's none.
fn worst(record: &Value) -> Option<String> {
    record["concerns"]
        .as_array()?
        .iter()
        .find(|concern| concern["kind"] != "ceiling")?["says"]
        .as_str()
        .map(str::to_owned)
}

/// A file in the store, read whole as JSON.
fn read(path: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|error| format!("{} can't be read: {error}", path.display()))?;
    serde_json::from_str(&text).map_err(|error| format!("{} isn't JSON: {error}", path.display()))
}

/// The kinds of record served beside each other: the rows, and the
/// place's drawer.
const KINDS: [&str; 2] = [ROW, place::KIND];

/// Whether an ask is for rows: one naming the row kind or a place.
pub fn asks_rows(asked: &Value) -> bool {
    let kind = &asked["kind"];
    kind == ROW
        || kind
            .as_array()
            .is_some_and(|kinds| kinds.iter().any(|kind| kind == ROW))
        || asked.get("place").is_some()
}

/// Why an ask for rows names a kind or place this socket doesn't keep,
/// if it does.
pub fn unkept(asked: &Value) -> Option<String> {
    let kinds: Vec<&Value> = match &asked["kind"] {
        Value::Null => vec![],
        Value::Array(kinds) => kinds.iter().collect(),
        kind => vec![kind],
    };
    if let Some(kind) = kinds
        .iter()
        .find(|kind| !KINDS.iter().any(|kept| *kind == kept))
    {
        return Some(format!("no kind {kind} here"));
    }
    match asked.get("place").and_then(Value::as_str) {
        Some(place) if place != rows::PLACE => Some(format!("no place {place} here")),
        _ => None,
    }
}

/// The records a watch is told between two makings: those that read
/// differently, and the keys gone, among the keys it wants.
pub fn between(
    before: &Made,
    now: &Made,
    wanted: impl Fn(&str) -> bool,
) -> (Vec<Value>, Vec<String>) {
    let changed = now
        .iter()
        .filter(|(key, row)| wanted(key) && before.get(*key) != Some(*row))
        .map(|(_, row)| row.clone())
        .collect();
    let gone = before
        .keys()
        .filter(|key| wanted(key) && !now.contains_key(*key))
        .cloned()
        .collect();
    (changed, gone)
}

/// An error answer, by the interface's codes.
pub fn error(id: &Value, code: &str, message: &str) -> Value {
    json!({"id": id, "error": {"code": code, "message": message}})
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    /// net's record as it would be written, at a path of the test's own.
    fn record(name: &str, concerns: &Value) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("eero-served-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("the test's folder is made");
        let path = folder.join(format!("{name}.json"));
        std::fs::write(&path, json!({"concerns": concerns}).to_string())
            .expect("the record is written");
        path
    }

    #[test]
    fn the_worst_is_the_first_net_finds_but_the_internets_ceilings() {
        let path = record(
            "worst",
            &json!([
                {"kind": "ceiling", "says": "The internet is the narrowest point up"},
                {"kind": "lost", "says": "The modem's downstream channel 16 has lost 878"},
                {"kind": "weak", "says": "laptop computer 1 has a weak signal"},
            ]),
        );
        assert_eq!(
            heard(&path, false).worst.as_deref(),
            Some("The modem's downstream channel 16 has lost 878"),
            "a ceiling is the line's speed, not a fault, as net's own view says it apart"
        );
    }

    #[test]
    fn nothing_is_worst_with_only_ceilings_or_no_record() {
        let path = record(
            "ceilings",
            &json!([{"kind": "ceiling", "says": "The internet is the narrowest point up"}]),
        );
        assert_eq!(
            heard(&path, false).worst,
            None,
            "the line's speed alone is nothing to look at"
        );
        assert_eq!(
            heard(Path::new("/nonexistent/net/network.json"), false),
            Net::default(),
            "with net not running, the map says what it is"
        );
    }

    /// When the stale records below were written by the wall clock.
    const WRITTEN: u64 = 1_800_000_000;

    /// `seconds` past `WRITTEN` by the wall clock.
    fn wall(seconds: u64) -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(WRITTEN + seconds)
    }

    /// net's record of a TV showing Netflix and a worst concern, at a path
    /// of the test's own, its time `seconds` past `WRITTEN`.
    fn written(name: &str, seconds: u64) -> PathBuf {
        let path = record(
            name,
            &json!([{"kind": "lost", "says": "The modem has lost 878"}]),
        );
        let text = std::fs::read_to_string(&path).expect("the record reads");
        let mut whole: Value = serde_json::from_str(&text).expect("the record is JSON");
        whole["devices"] = json!([
            {"name": "Den TV", "macs": ["02:00:00:00:a0:02"], "television": {
                "power": "on", "answering": true,
                "app": {"id": "3201907018807", "name": "Netflix"},
            }},
        ]);
        std::fs::write(&path, whole.to_string()).expect("the record is written");
        std::fs::File::options()
            .write(true)
            .open(&path)
            .and_then(|file| file.set_modified(wall(seconds)))
            .expect("the record's time is set");
        path
    }

    /// Vocabularies hearing net's record at `record`.
    fn hearing(record: PathBuf) -> Vocabularies {
        Vocabularies::within(PathBuf::from(STORE)).mapped(Some(Mapped {
            page: "http://map.home.arpa/".to_owned(),
            record,
        }))
    }

    /// What the TV is heard showing, and the worst heard, as the rows
    /// would draw them now.
    fn drawn(vocabularies: &Vocabularies) -> (Option<String>, Option<String>) {
        let net = vocabularies.net();
        (
            net.devices
                .of("02:00:00:00:a0:02")
                .and_then(|device| device.television.as_ref())
                .and_then(net::Television::showing)
                .map(str::to_owned),
            net.worst.clone(),
        )
    }

    fn fresh() -> (Option<String>, Option<String>) {
        (
            Some("Netflix".to_owned()),
            Some("The modem has lost 878".to_owned()),
        )
    }

    #[test]
    fn a_record_ages_by_the_wall_clock_when_first_seen_then_only_while_awake() {
        let mut vocabularies = hearing(written("aged", 0));
        let started = Instant::now();
        vocabularies.hear(wall(170), started);
        assert_eq!(
            drawn(&vocabularies),
            fresh(),
            "a record 170 s old was stale"
        );
        // A night asleep moves the wall clock eight hours and the awake
        // one ten seconds, which leaves it at the bound, not past it.
        vocabularies.hear(wall(8 * 3600), started + Duration::from_secs(10));
        assert_eq!(
            drawn(&vocabularies),
            fresh(),
            "a night's sleep aged a record net hadn't yet had the time to renew"
        );
        vocabularies.hear(wall(8 * 3600), started + Duration::from_secs(11));
        assert_eq!(
            drawn(&vocabularies),
            (None, None),
            "a record net stopped writing still says its TV and its worst"
        );
        assert!(
            vocabularies.map_now().is_some_and(|map| map.quiet),
            "a net that stopped reads on the map as one finding nothing wrong"
        );
    }

    #[test]
    fn a_record_dated_ahead_of_the_wall_clock_ages_from_its_first_look() {
        let mut vocabularies = hearing(written("ahead", 500));
        let started = Instant::now();
        vocabularies.hear(wall(0), started);
        assert_eq!(
            drawn(&vocabularies),
            fresh(),
            "a record from ahead was stale"
        );
        vocabularies.hear(wall(0), started + Duration::from_secs(net::STALE_AFTER + 1));
        assert_eq!(
            drawn(&vocabularies),
            (None, None),
            "a record from ahead never aged"
        );
    }

    #[test]
    fn a_wall_clock_stepped_back_leaves_a_record_aging_while_awake() {
        let mut vocabularies = hearing(written("stepped", 0));
        let started = Instant::now();
        vocabularies.hear(wall(100), started);
        assert_eq!(
            drawn(&vocabularies),
            fresh(),
            "a record 100 s old was stale"
        );
        // The wall clock stepped back to the record's own time; 81 s awake
        // still takes it past the bound from the 100 it was first seen at.
        vocabularies.hear(wall(0), started + Duration::from_secs(81));
        assert_eq!(
            drawn(&vocabularies),
            (None, None),
            "a step back in the wall clock made an old record young"
        );
    }

    #[test]
    fn a_record_that_appears_after_the_first_look_is_heard_fresh() {
        let path = std::env::temp_dir()
            .join(format!("eero-served-{}", std::process::id()))
            .join("late.json");
        // Gone already is as wanted: the first look must find none.
        let _ = std::fs::remove_file(&path);
        let mut vocabularies = hearing(path);
        let started = Instant::now();
        vocabularies.hear(wall(0), started);
        assert_eq!(
            drawn(&vocabularies),
            (None, None),
            "no record said something"
        );
        assert!(
            vocabularies.map_now().is_some_and(|map| !map.quiet),
            "a net with no record yet was said quiet"
        );
        // Written since the daemon looked, whatever its time says.
        written("late", 0);
        vocabularies.hear(wall(8 * 3600), started + Duration::from_secs(5));
        assert_eq!(
            drawn(&vocabularies),
            fresh(),
            "a record that appeared since the first look was aged by the wall clock"
        );
    }

    #[test]
    fn a_record_already_old_when_first_seen_says_nothing_answering() {
        let mut vocabularies = hearing(written("old", 0));
        vocabularies.hear(wall(net::STALE_AFTER + 1), Instant::now());
        assert_eq!(
            drawn(&vocabularies),
            (None, None),
            "a record found past the bound at the start was taken as now"
        );
    }

    #[test]
    fn a_record_written_anew_is_heard_fresh_whatever_its_time_says() {
        let path = written("anew", 0);
        let mut vocabularies = hearing(path.clone());
        let started = Instant::now();
        vocabularies.hear(wall(400), started);
        assert_eq!(
            drawn(&vocabularies),
            (None, None),
            "a stale record was fresh"
        );
        // Written since the last look, by a clock that says otherwise.
        written("anew", 10);
        let rewritten = started + Duration::from_secs(5);
        vocabularies.hear(wall(400), rewritten);
        assert_eq!(
            drawn(&vocabularies),
            fresh(),
            "a record net wrote since the last look was taken as stale"
        );
        assert!(
            vocabularies.map_now().is_some_and(|map| !map.quiet),
            "a net written again still reads as quiet"
        );
        // Its age starts again at the write, not at the first look: the
        // bound is reached 180 s after the write, and passed a second on.
        let bound = Duration::from_secs(net::STALE_AFTER);
        vocabularies.hear(wall(400), rewritten + bound);
        assert_eq!(
            drawn(&vocabularies),
            fresh(),
            "a rewritten record aged from the first look rather than its write"
        );
        vocabularies.hear(wall(400), rewritten + bound + Duration::from_secs(1));
        assert_eq!(
            drawn(&vocabularies),
            (None, None),
            "a record rewritten once, then left, never went stale"
        );
    }
}
