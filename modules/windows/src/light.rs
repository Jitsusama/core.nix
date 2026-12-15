//! The light a screen's drawer says, from what the machine daemon serves
//! of it (modules/machine's light.rs and steered.rs): the backlight's
//! steps, the room's sensor, the level the backlight program settled and
//! its curve, and the warmth. Displays.qml said these from the same
//! records (Backlight.js, Warmth.js); they're said here now, so the shell
//! only draws them.
//!
//! The machine daemon reads the light once a second while it's watched,
//! so it's watched only while a screen's row is looked ahead at, as the
//! shell does once a screen is selected or stepped into (main.rs's
//! `follow_light`); the drawer says it only then.

use std::collections::{BTreeMap, BTreeSet};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::time::Duration;

use ready_rows::numbers::Numbers;
use serde_json::{Value, json};

/// The machine daemon's kinds a screen's light is said from.
pub const KINDS: [&str; 4] = ["backlight", "light", "brightness", "warmth"];

/// How long the light may go unread before the drawer says so.
pub const WAITED: Duration = Duration::from_secs(1);

/// What a row says of a value still on its way, in a look's first
/// second: the launcher takes a row saying it as one still being read,
/// which Return does nothing on yet (launcher/Catalogue.js's acts).
pub const UNSAID: &str = "\u{2026}";

/// The id the light is watched by on the machine daemon's socket.
const WATCH: &str = "light";

const PERCENT: f64 = 100.0;

/// The backlight program moves the level only for a gap this wide or
/// wider (its steer.rs's SLIGHT), so a narrower one is where it rests.
const SLIGHT: f64 = 0.03;

/// Lux are said in lux, and from a thousand in klx; a reading whose three
/// digits round to a thousand reads "1.00 klx" rather than "1,000 lx".
const KILO: f64 = 1000.0;
const ROUNDS_TO_KILO: f64 = 999.5;

/// Places enough for any count a sensor or backlight says, trailing
/// zeros dropped, as Numbers.js's format took by default.
const EVERY_PLACE: usize = 10;

/// Two items of one value, as a figure's runs are set apart.
const APART: &str = " \u{b7} ";

/// Whether what's held of the light was read for this look: `Read`;
/// `Waiting`, its first second, said as nothing, since the machine
/// daemon's answer nearly always beats it and no word flashes past; or
/// `Unread`, after that, said as not read yet (VKCF3Z, 2026-11-10).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reading {
    Read,
    Waiting,
    Unread,
}

/// One look at a screen, by how many had begun as it stood: what a
/// connection to the machine daemon is made for, so that its end and
/// its first second are said of that look and no other. Only the
/// light's own record makes one, as the wait for a look ends or a
/// connection is attached, so the thread hands back no number it read
/// at some other moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look(u64);

/// The machine daemon's records of the screen's light, by key, kept
/// between looks so a drawer keeps its place while the next is read.
#[derive(Debug)]
pub struct Held {
    records: BTreeMap<String, Value>,
    /// Whether a watch's keys name a screen's row, so the light is
    /// watched and said.
    pub looking: bool,
    /// How many looks have begun, so the thread hearing the machine
    /// daemon for one tells its own connection's end from the next
    /// look's.
    looks: u64,
    pub reading: Reading,
    /// Whether the look that stands is in its first second, or the
    /// first of a connection made again inside it, where what the
    /// machine daemon leaves unsaid may still be on its way: a watch's
    /// first answer says no lux (its main.rs's unheard), which follows
    /// in a change. Past it, what is unsaid is said as it is.
    pub early: bool,
    /// The sensors held that the last whole answer didn't name, by key,
    /// kept until a change names one or the first second ends
    /// ([`Held::answered`]).
    unnamed: BTreeSet<String>,
    /// The connection to the machine daemon while it's watched, hung up
    /// on once nothing looks.
    pub stream: Option<UnixStream>,
}

impl Default for Held {
    fn default() -> Held {
        Held {
            records: BTreeMap::new(),
            looking: false,
            looks: 0,
            reading: Reading::Waiting,
            early: false,
            unnamed: BTreeSet::new(),
            stream: None,
        }
    }
}

impl Held {
    /// The watch the machine daemon is asked, as a line.
    #[must_use]
    pub fn watch() -> String {
        json!({"id": WATCH, "ask": "watch", "kind": KINDS}).to_string()
    }

    /// The light as what's held says it.
    #[must_use]
    pub fn light(&self) -> Light {
        Light::of(self.records.values())
    }

    /// A screen came to be looked at, or none is any more: the light is
    /// said not yet read as a look begins, and the machine daemon hung up
    /// on as the last ends. With nothing looking, what's held is served
    /// as read again, as it is before the first look: a look ended
    /// before its light was read left the Room Light saying so, with no
    /// act, to whatever read the rows without looking, the launcher's
    /// walk of every row among them (goes-places, 2026-12-14). That is
    /// so whatever ended the look, the machine daemon hanging up among
    /// them: nothing is heard with nothing looking, so what's held is
    /// as it was last heard either way. Whether that changed anything.
    pub fn look(&mut self, looking: bool) -> bool {
        if self.looking == looking {
            return false;
        }
        self.looking = looking;
        self.early = looking;
        if looking {
            self.looks += 1;
            self.reading = Reading::Waiting;
        } else {
            if let Some(stream) = self.stream.take() {
                let _ = stream.shutdown(Shutdown::Both);
            }
            self.reading = Reading::Read;
        }
        true
    }

    /// The look that stands as the thread's wait for one ends: what a
    /// connection refused is said of, there being none to attach.
    #[must_use]
    pub fn awaited(&self) -> Look {
        Look(self.looks)
    }

    /// A connection to the machine daemon is attached to the look that
    /// stands, to be hung up on as that look ends, and the look is
    /// answered; with nothing looking any more it is let go and none is.
    /// Numbered here, as it is attached: read ahead of the connection,
    /// the number was the look before's where one had turned over while
    /// the thread connected (a review, 2026-12-14). Its first second
    /// begins here, so one made again after the machine daemon hung up
    /// has its own.
    pub fn attached(&mut self, stream: UnixStream) -> Option<Look> {
        if !self.looking {
            return None;
        }
        self.early = true;
        self.stream = Some(stream);
        Some(Look(self.looks))
    }

    /// The first second of the connection made for `look` passed: while
    /// that look still stands, a light nothing was heard of is said not
    /// read yet, what an answer left unsaid is said as it is from here,
    /// and a sensor no answer or change named in it is gone. Nothing is
    /// said of a newer look, whose own first second has only begun.
    pub fn late(&mut self, look: Look) {
        if self.looking && self.looks == look.0 {
            self.early = false;
            for key in std::mem::take(&mut self.unnamed) {
                self.records.remove(&key);
            }
            self.lapsed(false);
        }
    }

    /// Whether the thread, resting after the connection made for `look`
    /// ended, rests on: until a newer look begins, which is asked about
    /// at once where the thread once slept through its beginning.
    #[must_use]
    pub fn rests(&self, look: Look) -> bool {
        self.looks == look.0
    }

    /// A wait lapsed, or the connection `ended` while a screen is looked
    /// at: the light still unread is said as not read yet, and all of it
    /// once the machine daemon stops answering, since what's held is old.
    fn lapsed(&mut self, ended: bool) {
        if ended || self.reading == Reading::Waiting {
            self.reading = Reading::Unread;
        }
    }

    /// The connection made for the look numbered `look` ended, the
    /// machine daemon not answering or hanging up: the light is said not
    /// read while that look still stands. Whether it was. A look ending
    /// hangs up itself, and the thread hearing it comes back after the
    /// next has begun: that end says nothing of the look that stands,
    /// which until 2026-12-14 was said unread at once by it and then
    /// left unasked for a moment.
    pub fn ended(&mut self, look: Look) -> bool {
        self.stream = None;
        let stands = self.looking && self.looks == look.0;
        if stands {
            self.early = false;
            self.lapsed(true);
        }
        stands
    }

    /// How long a connection may hear nothing before the drawer is said
    /// again: the rest of its first second, read or not, since what is
    /// still unsaid as that ends is said then, or until the night
    /// light's next turn; none where nothing waits. `heard` is how long
    /// the connection has been heard, `now` the time.
    #[must_use]
    pub fn wait(&self, heard: Duration, now: u64) -> Option<Duration> {
        let waited = self.early.then(|| WAITED.saturating_sub(heard));
        let turned = self
            .light()
            .next_turn(now)
            .map(|at| Duration::from_millis(at.saturating_sub(now)));
        // A socket refuses a wait of none, so the least is a millisecond.
        waited
            .into_iter()
            .chain(turned)
            .min()
            .map(|wait| wait.max(Duration::from_millis(1)))
    }

    /// A whole answer's records replace what's held, but for a sensor
    /// held that it doesn't name, which is kept with what it heard let
    /// go. The machine daemon begins with no sensor listed and reads
    /// them only once a watch is held (its main.rs's `light_loop`), so its
    /// first answer after it starts names none and the sensor follows
    /// in a change: replaced outright, the Room Light left its screen
    /// then and came back last in it. One still unnamed as the first
    /// second ends is gone ([`Held::late`]).
    fn answered(&mut self, named: BTreeMap<String, Value>) {
        let held = std::mem::replace(&mut self.records, named);
        self.unnamed.clear();
        for (key, mut record) in held {
            if record["kind"] == "light" && !self.records.contains_key(&key) {
                record["lux"] = Value::Null;
                record["raw"] = Value::Null;
                self.unnamed.insert(key.clone());
                self.records.insert(key, record);
            }
        }
    }

    /// One line of the machine daemon's: a whole answer replaces what's
    /// held, a sensor it doesn't name apart ([`Held::answered`]), and a
    /// change replaces its records and takes out those gone; either way
    /// the light is read now. Whether it was the light's.
    pub fn heard(&mut self, line: &str) -> bool {
        let Ok(said) = serde_json::from_str::<Value>(line) else {
            eprintln!("<4>the machine daemon said what isn't JSON: {line}");
            return false;
        };
        if said["id"] != WATCH {
            return false;
        }
        if let Some(why) = said.get("error") {
            eprintln!("<4>the machine daemon refused to say the light: {why}");
            return false;
        }
        let keyed = |record: &Value| record["key"].as_str().map(str::to_owned);
        if let Some(records) = said["records"].as_array() {
            let named = records
                .iter()
                .filter_map(|record| Some((keyed(record)?, record.clone())))
                .collect();
            self.answered(named);
        }
        for record in said["changed"].as_array().into_iter().flatten() {
            let Some(key) = keyed(record) else { continue };
            self.unnamed.remove(&key);
            if record["gone"] == true {
                self.records.remove(&key);
            } else {
                self.records.insert(key, record.clone());
            }
        }
        for key in said["gone"].as_array().into_iter().flatten() {
            if let Some(key) = key.as_str() {
                self.unnamed.remove(key);
                self.records.remove(key);
            }
        }
        self.reading = Reading::Read;
        true
    }
}

/// The words the light is said in, from the launcher's vocabulary.
#[derive(Clone, Debug, PartialEq)]
pub struct Words {
    /// Screens' own words (`displays`'s said), by key.
    said: BTreeMap<String, String>,
    /// Warmth's (`displays:warmth`'s said), by key.
    warmth: BTreeMap<String, String>,
    /// The mark of each of Warmth's switches, by its id after `displays:`.
    glyphs: BTreeMap<&'static str, String>,
    /// What the Room Light's bar runs between (`displays:room`'s said).
    room: String,
    /// What sets the Brightness (`displays:brightness`'s said), by key.
    brightness: BTreeMap<String, String>,
    /// A level's name, its share filled in for `{n}`.
    level: String,
    /// What the level the screen is at says beside it.
    chosen: String,
    /// How a switch stands, as Variable Refresh's says it.
    on: String,
    off: String,
}

/// The words of Screens' the light says, each said as its key where the
/// vocabulary lacks it.
const SAID: [&str; 7] = [
    "steps",
    "unread",
    "the-room",
    "on-its-way",
    "no-light",
    "at",
    "perCount",
];

/// The words of Warmth's the light says.
const WARMTH: [&str; 7] = [
    "until",
    "from",
    "waits",
    "following",
    "own",
    "via",
    "screen",
];

/// Warmth's switches, by their id after `displays:`.
const SWITCHES: [&str; 2] = ["night-light", "follow-room"];

/// The words of Brightness's that say what sets it.
const BRIGHTNESS: [&str; 3] = ["followsRoom", "followsRoomUnread", "everyFollows"];

impl Words {
    /// The light's words, `word` looking one up by its thing's id and
    /// path, as screens.rs's Words does, and `screens` Screens' own said,
    /// which also holds how each backlight is stepped and driven.
    #[must_use]
    pub fn read(word: &dyn Fn(&str, &[&str], &str) -> String, screens: &Value) -> Words {
        let mut said: BTreeMap<String, String> = screens
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(key, _)| key.starts_with("stepping-") || key.starts_with("driven-"))
            .filter_map(|(key, value)| Some((key.clone(), value.as_str()?.to_owned())))
            .collect();
        for key in SAID {
            said.insert(key.to_owned(), word("displays", &["said", key], key));
        }
        let warmth = WARMTH
            .iter()
            .map(|key| {
                let said = word("displays:warmth", &["said", key], key);
                ((*key).to_owned(), said)
            })
            .collect();
        let glyphs = SWITCHES
            .iter()
            .map(|id| (*id, word(&format!("displays:{id}"), &["glyph"], "")))
            .collect();
        let brightness = BRIGHTNESS
            .iter()
            .map(|key| {
                let said = word("displays:brightness", &["said", key], key);
                ((*key).to_owned(), said)
            })
            .collect();
        Words {
            said,
            warmth,
            glyphs,
            room: word("displays:room", &["said", "hears"], "hears"),
            brightness,
            level: word(brightness::LEVEL, &["name"], "{n}%"),
            chosen: word("displays", &["said", "chosen"], "chosen"),
            on: word("displays:variable", &["said", "on"], "on"),
            off: word("displays:variable", &["said", "off"], "off"),
        }
    }

    fn said(&self, key: &str) -> &str {
        self.said.get(key).map_or("", String::as_str)
    }
}

/// The screen's backlight: its steps now and most, the steps the hardware
/// reads back where they differ, how its steps map to light, what drives
/// it, its device and the screen it lights.
#[derive(Clone, Debug, PartialEq)]
struct Lit {
    now: f64,
    most: f64,
    reads: Option<f64>,
    stepping: Option<String>,
    driven: Option<String>,
    device: String,
    connector: Option<String>,
}

/// The room's light sensor: the lux it hears, its raw count, the lux a
/// count is, its offset and its device.
#[derive(Clone, Debug, PartialEq)]
struct Sensor {
    lux: Option<f64>,
    raw: Option<f64>,
    per_count: f64,
    offset: f64,
    device: String,
}

/// The level the backlight program last settled, the lux it heard and
/// what its curve asks for them, and whether the curve sets the level.
#[derive(Clone, Debug, PartialEq)]
struct Settled {
    level: f64,
    lux: Option<f64>,
    asks: Option<f64>,
    following: bool,
}

/// What holds the warmth: the kelvin now, whether it follows the room and
/// a sensor sees colour, the room's white, and the night light with its
/// white and the night's sunset and sunrise in milliseconds since the
/// epoch.
#[derive(Clone, Debug, PartialEq)]
struct Warmth {
    kelvin: f64,
    follows_the_room: bool,
    sees_colour: bool,
    room_white: Option<f64>,
    night_light: bool,
    night_white: Option<f64>,
    sunset: Option<u64>,
    sunrise: Option<u64>,
}

/// The light as the machine daemon's records say it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Light {
    lit: Option<Lit>,
    sensor: Option<Sensor>,
    settled: Option<Settled>,
    /// The curve's points, dimmest first: its lux and level.
    curve: Vec<(f64, f64)>,
    warmth: Option<Warmth>,
}

fn finite(value: &Value) -> Option<f64> {
    value.as_f64().filter(|value| value.is_finite())
}

fn text(value: &Value) -> Option<String> {
    value.as_str().map(str::to_owned)
}

/// The first of a kind's records that holds, by its device's name.
fn first<'a>(
    records: &[&'a Value],
    kind: &str,
    holds: impl Fn(&Value) -> bool,
) -> Option<&'a Value> {
    let mut found: Vec<&Value> = records
        .iter()
        .copied()
        .filter(|record| record["kind"] == kind && holds(record))
        .collect();
    found.sort_by_key(|record| record["device"].as_str().unwrap_or("").to_lowercase());
    found.first().copied()
}

impl Light {
    /// The light the machine daemon's records say: the first backlight
    /// that says the most it can be and the first sensor, by device name,
    /// the built-in screen's settled level and curve, and its warmth.
    #[must_use]
    pub fn of<'a>(records: impl IntoIterator<Item = &'a Value>) -> Light {
        let records: Vec<&Value> = records.into_iter().collect();
        let lit = first(&records, "backlight", |record| {
            finite(&record["max_brightness"]).is_some_and(|most| most > 0.0)
                && finite(&record["brightness"]).is_some()
        })
        .map(|found| {
            let now = finite(&found["brightness"]).unwrap_or(0.0);
            Lit {
                now,
                most: finite(&found["max_brightness"]).unwrap_or(1.0),
                reads: finite(&found["actual_brightness"])
                    .filter(|reads| (reads - now).abs() > f64::EPSILON),
                stepping: text(&found["scale"]),
                driven: text(&found["type"]),
                device: text(&found["device"]).unwrap_or_default(),
                connector: text(&found["connector"]),
            }
        });
        let sensor = first(&records, "light", |_| true).map(|found| Sensor {
            lux: finite(&found["lux"]),
            raw: finite(&found["raw"]),
            per_count: finite(&found["scale"]).unwrap_or(0.0),
            offset: finite(&found["offset"]).unwrap_or(0.0),
            device: text(&found["device"]).unwrap_or_default(),
        });
        let brightness = records.iter().find(|record| record["kind"] == "brightness");
        let settled = brightness.and_then(|found| {
            Some(Settled {
                level: finite(&found["level_ratio"])?,
                lux: finite(&found["lux"]),
                asks: finite(&found["asks_ratio"]),
                following: found["following"].as_bool()?,
            })
        });
        let curve = brightness
            .and_then(|found| found["curve"].as_array())
            .into_iter()
            .flatten()
            .filter_map(|point| Some((finite(&point["lux"])?, finite(&point["level_ratio"])?)))
            .collect();
        let warmth = records
            .iter()
            .find(|record| record["kind"] == "warmth")
            .and_then(|found| {
                Some(Warmth {
                    kelvin: finite(&found["kelvin"])?,
                    follows_the_room: found["follows_the_room"].as_bool()?,
                    sees_colour: found["sees_colour"] == true,
                    room_white: finite(&found["room_white_kelvin"]),
                    night_light: found["night_light"] == true,
                    night_white: finite(&found["night_white_kelvin"]),
                    sunset: found["sunset_ms"].as_u64(),
                    sunrise: found["sunrise_ms"].as_u64(),
                })
            });
        Light {
            lit,
            sensor,
            settled,
            curve,
            warmth,
        }
    }

    /// The screen the backlight lights, by connector, where it says one.
    #[must_use]
    pub fn connector(&self) -> Option<&str> {
        self.lit.as_ref()?.connector.as_deref()
    }

    /// When what holds the warmth next changes by the clock alone, the
    /// night light's sunset or sunrise after `now`, so the drawer is said
    /// again then; none where the night light is off.
    #[must_use]
    pub fn next_turn(&self, now: u64) -> Option<u64> {
        let warmth = self.warmth.as_ref().filter(|warmth| warmth.night_light)?;
        [warmth.sunset, warmth.sunrise]
            .into_iter()
            .flatten()
            .filter(|at| *at > now)
            .min()
    }
}

/// Each value said, a run apart, the empty ones left out.
fn runs(values: &[&str]) -> String {
    values
        .iter()
        .filter(|value| !value.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(APART)
}

/// A level as a share of the whole, rounded as Brightness says it.
fn share(level: f64) -> String {
    format!("{}%", (level * PERCENT).round())
}

/// The room's light as it's measured, to three significant digits with
/// its zeros kept: "28.5 lx", "5.20 lx", "1.24 klx" (VKCF3Z, 2026-11-08).
fn reading(lux: f64, numbers: &Numbers) -> String {
    if lux >= ROUNDS_TO_KILO {
        format!("{} klx", numbers.significant(lux / KILO))
    } else {
        format!("{} lx", numbers.significant(lux))
    }
}

/// A curve's lux, a point the program chose rather than one it measured,
/// so a name: every digit and none added, in a reading's units so the two
/// compare: "50 lx", "1.5 klx" (VKCF3Z, 2026-11-08).
fn chosen(lux: f64, numbers: &Numbers) -> String {
    if lux >= KILO {
        format!("{} klx", numbers.number(lux / KILO, EVERY_PLACE))
    } else {
        format!("{} lx", numbers.number(lux, EVERY_PLACE))
    }
}

/// What the Room Light says: the room as the sensor hears it now, or as
/// the program last heard it; or, where it heard no light, that none is,
/// so the drawer says why Follows is gone (VKCF3Z, 2026-11-08). "" where
/// nothing says anything.
fn room(settled: Option<&Settled>, heard: Option<f64>, words: &Words, numbers: &Numbers) -> String {
    if let Some(heard) = heard {
        return reading(heard, numbers);
    }
    match settled {
        None => String::new(),
        Some(settled) => settled.lux.map_or_else(
            || words.said("no-light").to_owned(),
            |lux| reading(lux, numbers),
        ),
    }
}

/// What sets the level: the room while the curve follows it, and what it
/// asks while the level is still stepping there; "" while no light is
/// heard or the lid is shut, where nothing does.
fn follows(settled: Option<&Settled>, words: &Words) -> String {
    let Some(settled) = settled.filter(|settled| settled.following) else {
        return String::new();
    };
    let stepping = settled
        .asks
        .filter(|asks| (asks - settled.level).abs() >= SLIGHT)
        .map_or_else(String::new, |asks| {
            words.said("on-its-way").replace("{share}", &share(asks))
        });
    runs(&[words.said("the-room"), &stepping])
}

/// The Warmth: its kelvin, then what holds it, as its row's note says it:
/// the night light until sunrise or from sunset, said by the shell's clock
/// as a time, or waiting for where Joel is; else the room, or the
/// screen's own white.
fn warmth(warmth: &Warmth, name: &str, now: u64, words: &Words, numbers: &Numbers) -> Value {
    let kelvin = warmth::kelvin(warmth.kelvin, numbers);
    let said = |key: &str| words.warmth.get(key).map_or("", String::as_str);
    let timed = |key: &str, at: u64| {
        json!({"name": name, "part": "warmth", "at": at, "as": "moment",
            "said": runs(&[&kelvin, said(key)])})
    };
    match (warmth.night_light, warmth.sunset, warmth.sunrise) {
        (true, None, _) => json!({"name": name, "part": "warmth",
            "said": runs(&[&kelvin, said("waits")])}),
        (true, _, Some(sunrise)) if warmth.dark(now) => timed("until", sunrise),
        (true, Some(sunset), _) => timed("from", sunset),
        (false, _, _) => {
            let holds = if warmth.follows_the_room && warmth.sees_colour {
                "following"
            } else {
                "own"
            };
            json!({"name": name, "part": "warmth", "said": runs(&[&kelvin, said(holds)])})
        }
    }
}

/// The light as it's said: what's held of it, whether that was read for
/// this look, the time now, in milliseconds since the epoch, which the
/// warmth's night light is said by, and whether a screen is looked at,
/// which its drawer says the light only while it is. The Warmth's rows
/// are served from what's held whether or not one is, so they keep their
/// place as screens are selected. `early` is the look's first second
/// ([`Held::early`]).
pub struct Seen<'a> {
    pub light: &'a Light,
    pub reading: Reading,
    pub early: bool,
    pub now: u64,
    pub looked: bool,
}

/// A screen the light is said in: whether it holds the room's sensor, as
/// the built-in screen's lid does and the only screen there is, so says
/// its steps and the room's light too.
pub struct Screen<'a> {
    pub in_the_room: bool,
    /// A fact's name, as the vocabulary names the part (`displays:<id>`).
    pub named: &'a dyn Fn(&str) -> String,
    pub numbers: &'a Numbers,
}

/// The light's facts in the drawer of the screen whose place holds the
/// Brightness, in the order Displays.qml laid them: Brightness with its
/// steps, what the kernel says of them, the Room light and what the
/// sensor counts, Follows, Warmth, the curve, then the backlight's and
/// the sensor's devices, which identify them. Each says its part by id
/// beside its worded name, so the shell finds one whatever the words
/// call it. A monitor following the panel says only the Brightness.
/// None without a backlight.
#[must_use]
pub fn facts(seen: &Seen, screen: &Screen, words: &Words) -> Vec<Value> {
    let (light, reading) = (seen.light, seen.reading);
    let Some(lit) = &light.lit else {
        return Vec::new();
    };
    let named = screen.named;
    let numbers = screen.numbers;
    let count = |value: f64| numbers.number(value, EVERY_PLACE);
    let read = reading == Reading::Read;
    let brightness = match reading {
        Reading::Waiting => String::new(),
        Reading::Unread => words.said("unread").to_owned(),
        // A hundred steps are its share again.
        Reading::Read if screen.in_the_room && (lit.most - PERCENT).abs() > f64::EPSILON => {
            let steps = words
                .said("steps")
                .replace("{now}", &count(lit.now))
                .replace("{most}", &count(lit.most));
            runs(&[&share(lit.now / lit.most), &steps])
        }
        Reading::Read => share(lit.now / lit.most),
    };
    let mut facts = vec![json!({
        "name": named("brightness"),
        "part": "brightness",
        "said": brightness,
        "figure": {"shape": "stroke", "values": [if read { lit.now / lit.most } else { 0.0 }],
            "warn": false},
    })];
    if !screen.in_the_room {
        return facts;
    }
    let mut add = |id: &str, said: String| {
        if !said.is_empty() {
            facts.push(json!({"name": named(id), "part": id, "said": said}));
        }
    };
    let word = |kind: &str, key: &Option<String>| {
        key.as_ref()
            .map_or("", |key| words.said(&format!("{kind}-{key}")))
            .to_owned()
    };
    add("reads", lit.reads.map_or_else(String::new, count));
    add("stepping", word("stepping", &lit.stepping));
    add("driven-by", word("driven", &lit.driven));
    let heard = light
        .sensor
        .as_ref()
        .filter(|_| read)
        .and_then(|sensor| sensor.lux);
    add("room", room(light.settled.as_ref(), heard, words, numbers));
    if let Some(sensor) = &light.sensor {
        add(
            "raw",
            sensor.raw.filter(|_| read).map_or_else(String::new, count),
        );
        add(
            "per-count",
            words
                .said("perCount")
                .replace("{n}", &count(sensor.per_count)),
        );
        add(
            "offset",
            if sensor.offset.abs() > 0.0 {
                count(sensor.offset)
            } else {
                String::new()
            },
        );
    }
    add("follows", follows(light.settled.as_ref(), words));
    if let Some(warmed) = &light.warmth {
        facts.push(warmth(warmed, &named("warmth"), seen.now, words, numbers));
    }
    let curve: Vec<String> = light
        .curve
        .iter()
        .map(|(lux, level)| {
            words
                .said("at")
                .replace("{share}", &share(*level))
                .replace("{lux}", &chosen(*lux, numbers))
        })
        .collect();
    if !curve.is_empty() {
        facts.push(json!({"name": named("curve"), "part": "curve", "said": curve.join(APART)}));
    }
    facts.push(
        json!({"name": named("device"), "part": "device", "said": lit.device,
        "identifies": true}),
    );
    if let Some(sensor) = &light.sensor {
        facts.push(
            json!({"name": named("sensor"), "part": "sensor", "said": sensor.device,
            "identifies": true}),
        );
    }
    facts
}

/// The screen a row of the light is served inside: its connector's name,
/// its row's key, a part's name as the vocabulary names it
/// (`displays:<id>`), the numbers' grouping, and the time now, in
/// milliseconds since the epoch, which says whether the night is under
/// way.
pub struct Inside<'a> {
    pub name: &'a str,
    pub screen: &'a str,
    pub named: &'a dyn Fn(&str) -> String,
    pub numbers: &'a Numbers,
    pub now: u64,
}

pub mod brightness;
pub mod room;
pub mod warmth;

// Its warmth record is the screens' cases' too.
#[cfg(test)]
pub(crate) mod tests;
