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
use crate::net::heard::{Flip, NOTHING_HEARD, Net, Read, Standing, flip, heard, stood};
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
/// machine sleeps; how it stood when heard, and why it couldn't be read
/// if it couldn't. None written while there's no record.
struct Heard {
    written: Option<SystemTime>,
    aged: u64,
    seen: Instant,
    standing: Standing,
    unread: Option<String>,
    net: Net,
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
        self.look();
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
        self.look();
        // Heard once for every vocabulary, so each says the same.
        let net = net_of(self.heard.as_ref());
        let map = map_of(self.map.as_ref(), net);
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
        self.look();
        let now = self.net();
        self.held
            .values()
            .any(|vocabulary| &vocabulary.made_with != now)
    }

    /// What net was last heard to say, or nothing.
    fn net(&self) -> &Net {
        net_of(self.heard.as_ref())
    }

    /// Hears net's record now, saying in the journal how it came to stand
    /// otherwise.
    fn look(&mut self) {
        for said in self.hear(SystemTime::now(), Instant::now()) {
            eprintln!("{said}");
        }
    }

    /// Hears net's record again at `now`, with `awake` this moment on the
    /// clock that stops in a suspend, if it's been written since it was
    /// last heard, or has stood unwritten past `net::STALE_AFTER` since,
    /// so a record net stopped writing stops saying its devices answer.
    /// Its time is taken before it's read, so a write between the two is
    /// heard on the next look rather than missed. Answers with what the
    /// journal says of it: once each way it comes to stand otherwise, so a
    /// net that stopped is found there beside the time its rows went
    /// quiet, and why it can't be read once while that kind of reason
    /// holds (`net::heard::standing`), so a later net writing each minute
    /// says it once, not each write.
    fn hear(&mut self, now: SystemTime, awake: Instant) -> Vec<String> {
        let Some(map) = &self.map else {
            return Vec::new();
        };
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
        let was = self.heard.as_ref().map(|before| before.standing);
        let old = written.is_some() && unwritten > net::STALE_AFTER;
        let lost = written.is_none()
            && self
                .heard
                .as_ref()
                .is_some_and(|before| before.written.is_some() || before.standing.lost);
        // The same write standing as it did is heard as it was.
        let same = self
            .heard
            .as_ref()
            .filter(|before| before.written == written);
        if same.is_some_and(|before| before.standing.old == old && before.standing.lost == lost) {
            return Vec::new();
        }
        let (net, read) = heard(&map.record, old || lost, written.is_some());
        let before = self
            .heard
            .as_ref()
            .map(|before| (before.standing, before.unread.as_deref()));
        let (standing, why) = net::heard::standing(before, old, lost, written.is_some(), &read);
        let unread = match read {
            Read::Unread(why) => Some(why),
            Read::Whole | Read::Absent => None,
        };
        let record = map.record.display();
        let mut said: Vec<String> = flip(was.unwrap_or_default(), standing)
            .map(|flip| match flip {
                // The first look's age is by the wall clock, so it's said
                // as found, not as how long net has been stopped.
                Flip::Old if was.is_none() => format!(
                    "eero: net's record at {record} was {unwritten} s old by the wall clock \
                     at the start, so it's quiet until net writes it"
                ),
                Flip::Old => format!(
                    "eero: net's record at {record} stood unwritten {unwritten} s, so it's \
                     quiet; net may have stopped or can't write it, which its journal says"
                ),
                Flip::Gone => format!(
                    "eero: net's record at {record} is gone, so it's quiet until net writes it"
                ),
                Flip::Back => format!("eero: net's record at {record} is written again"),
            })
            .into_iter()
            .collect();
        said.extend(why.map(|why| {
            format!("eero: net's record at {record} can't be read, so it's quiet: {why}")
        }));
        self.heard = Some(Heard {
            written,
            aged,
            seen,
            standing,
            unread,
            net,
        });
        said
    }

    /// The map's page, with the worst net was last heard to find.
    fn map_now(&self) -> Option<rows::Map<'_>> {
        map_of(self.map.as_ref(), self.net())
    }
}

/// What `heard` says of net, or nothing while it's not been heard.
fn net_of(heard: Option<&Heard>) -> &Net {
    heard.map_or(&NOTHING_HEARD, |heard| &heard.net)
}

/// The map's page, if there's one, with the worst `net` finds and whether
/// it's quiet, the one way every row of the map is drawn.
fn map_of<'a>(map: Option<&'a Mapped>, net: &'a Net) -> Option<rows::Map<'a>> {
    map.map(|map| rows::Map {
        page: &map.page,
        worst: net.worst.as_deref(),
        quiet: net.quiet,
    })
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
        let whole = json!({"schema": "net.network/1", "concerns": concerns});
        std::fs::write(&path, whole.to_string()).expect("the record is written");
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
            heard(&path, false, true).0.worst.as_deref(),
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
            heard(&path, false, true).0.worst,
            None,
            "the line's speed alone is nothing to look at"
        );
        assert_eq!(
            heard(Path::new("/nonexistent/net/network.json"), false, false),
            (Net::default(), Read::Absent),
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
        // Looked at again, past the bound, a record never there is no net
        // still, not a net gone quiet.
        let again = vocabularies.hear(wall(8 * 3600), started + Duration::from_secs(400));
        assert!(
            again.is_empty() && vocabularies.map_now().is_some_and(|map| !map.quiet),
            "a machine where net never wrote went quiet at a later look: {again:?}"
        );
        // Written since the daemon looked, whatever its time says.
        written("late", 0);
        vocabularies.hear(wall(8 * 3600), started + Duration::from_secs(405));
        assert_eq!(
            drawn(&vocabularies),
            fresh(),
            "a record that appeared since the first look was aged by the wall clock"
        );
    }

    #[test]
    fn a_record_already_old_when_first_seen_says_nothing_answering() {
        let mut vocabularies = hearing(written("old", 0));
        let said = vocabularies.hear(wall(net::STALE_AFTER + 1), Instant::now());
        assert!(
            said.iter()
                .any(|line| line.contains("181 s old by the wall clock at the start")),
            "a record found old at the start was said as how long net stopped: {said:?}"
        );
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

    /// The first two words after the record's path of each line a look
    /// `awake` seconds on tells the journal, with why where a line says
    /// it, the lines joined by "; "; and whether the map is then quiet.
    fn told(vocabularies: &mut Vocabularies, started: Instant, awake: u64) -> (String, bool) {
        let said = vocabularies.hear(wall(0), started + Duration::from_secs(awake));
        let lines: Vec<String> = said
            .iter()
            .map(|line| {
                let after = line.split(".json ").nth(1).unwrap_or(line);
                let words: Vec<&str> = after.split([' ', ',']).take(2).collect();
                let why = after
                    .split("quiet: ")
                    .nth(1)
                    .and_then(|why| why.split(':').next());
                words.into_iter().chain(why).collect::<Vec<_>>().join(" ")
            })
            .collect();
        let quiet = vocabularies.map_now().is_some_and(|map| map.quiet);
        (lines.join("; "), quiet)
    }

    #[test]
    fn the_journal_is_told_once_each_way_net_comes_to_stand() {
        const LATER: &str = "it names its schema \"net.network/2\", where this eero reads \
                             net.network/1; restart eero if net was updated";
        let path = written("journal", 0);
        let mut ears = hearing(path.clone());
        let started = Instant::now();
        let mut look = |awake| told(&mut ears, started, awake);
        // Fresh at the first look, then old, and old still a look on.
        let mut looks = vec![look(0), look(181), look(200)];
        written("journal", 10);
        looks.extend([look(205), look(386)]);
        std::fs::remove_file(&path).expect("the record goes");
        looks.extend([look(390), look(400)]);
        written("journal", 20);
        looks.push(look(401));
        // An ordinary write says nothing; one torn says why, and a good
        // one before it goes old is heard again.
        written("journal", 30);
        looks.push(look(402));
        std::fs::write(&path, "{").expect("a torn record is written");
        looks.push(look(403));
        written("journal", 35);
        looks.push(look(404));
        // Torn again, it says why again; torn at its next write at
        // another column, it says nothing more. A later net's record is a
        // reason of another kind, said once while it holds; as it goes
        // old only that is said, and its next write says why afresh.
        let stamped = |text: &str, seconds| {
            std::fs::write(&path, text).expect("the record is written");
            let file = std::fs::File::options().write(true).open(&path);
            file.and_then(|file| file.set_modified(wall(seconds)))
                .expect("the record's time is set");
        };
        std::fs::write(&path, "{").expect("a torn record is written");
        looks.push(look(405));
        stamped("{\"a", 36);
        looks.push(look(406));
        let later = r#"{"schema": "net.network/2", "concerns": []}"#;
        stamped(later, 37);
        looks.push(look(407));
        stamped(later, 38);
        looks.extend([look(408), look(589)]);
        stamped(later, 39);
        looks.push(look(590));
        written("journal", 40);
        looks.push(look(591));
        let quiet = |says: &str| (says.to_owned(), true);
        let clear = |says: &str| (says.to_owned(), false);
        assert_eq!(
            looks,
            [
                clear(""),
                quiet("stood unwritten"),
                quiet(""),
                clear("is written"),
                quiet("stood unwritten"),
                quiet("is gone"),
                quiet(""),
                clear("is written"),
                clear(""),
                quiet("can't be it isn't JSON"),
                clear("is written"),
                quiet("can't be it isn't JSON"),
                quiet(""),
                quiet(&format!("can't be {LATER}")),
                quiet(""),
                quiet("stood unwritten"),
                quiet(&format!("can't be {LATER}")),
                clear("is written"),
            ],
            "each way net came to stand wasn't said once, or the map didn't follow"
        );
    }
}
