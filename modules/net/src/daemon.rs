//! The collector: every minute it reads eero's record from the eero
//! daemon's file, the modem's status pages and what each receiver and
//! printer eero lists says, and writes the home network's record whole to
//! `$XDG_RUNTIME_DIR/net/network.json`, so a view never reads half of one.
//! It listens only on its own socket and, but for Home's acts, sends only reads, each
//! given two seconds and each source's in turn: the modem's pages, a
//! receiver's description and the SOAP actions that only ask
//! (src/sources/sony.rs), each only at the receiver's own address and
//! never following a redirect, a printer's four status pages
//! (src/sources/hp.rs), an Apple TV's and a TV's own page, the app on a
//! TV's screen, asked four at a time, a second each and none started past
//! five seconds (src/television/apps.rs), and each `HomeKit` accessory paired
//! with this machine, over the session its pairing verifies
//! (src/homekit/heard.rs). The switch
//! it reads from its reader's report, never from the switch itself, since
//! signing in to the switch takes a password this account never holds.
//! Each minute's swinging figures are kept for a day in
//! `$XDG_STATE_HOME/net/day.jsonl` (src/history.rs), so the record can say
//! what a modem channel lost lately and when each radio was busiest.
//!
//! It serves the record, split by kind, less what the file alone keeps (src/serve.rs), on the
//! socket systemd holds for it at `$XDG_RUNTIME_DIR/daemons/net.sock`, through daemon-serve, so
//! a page or the launcher watches what moves rather than reading the file each minute.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use daemon_serve::serve::{self, Shared};
use serde_json::Value;
use ureq::Agent;

use crate::awake;
use crate::collect::{self, Said};
use crate::history::{self, Moment};
use crate::homekit::heard;
use crate::model::{self, Kept, Source, SourceState};
use crate::record::{self, Record};
use crate::room;
use crate::serve as served;
use crate::sources::{airplay, eero, hp, modem, samsung, sony, switch};
use crate::television::{self, apps};
use crate::time;

/// How often the sources are read: the eero daemon's own pace, so each
/// round sees its latest.
const EVERY: Duration = Duration::from_secs(60);

/// How long one modem page may take; a modem that answers at all answers
/// in a fraction of this.
const PAGE: Duration = Duration::from_secs(2);

/// How many rounds running may hear neither the modem nor the switch and
/// still be met at home: one round's missed read is a hiccup, as
/// `television::off_home` takes it, two in a row the home network gone.
/// Counted in rounds, within `HEARD_FOR` of the last that heard, so a
/// round's own reads move nothing up to two minutes of them.
const MISSES: u32 = 1;

/// How long, in seconds by the wall clock, the last round that heard the
/// modem or the switch holds the rounds after it at home at all, since a
/// suspend is how a laptop most often leaves and counts no round. Three
/// minutes holds a missed round after one that heard, a minute apart plus
/// each round's reads, with a minute to spare, and so a restart after a
/// failed round, which systemd starts a minute on (home.nix), still finds
/// the record's hearing. A round's reads past two minutes, some sixty
/// timeouts, meet a missed read after one heard as away too. A clock
/// stepped past it between two rounds meets the next missed read as away,
/// until a round hears: nothing short of a clock that counts a suspend
/// tells the two apart. One stepped back to within it of a hearing before
/// a suspend meets a round as home, which only whoever sets the clock
/// could time, and who could answer at the modem's address as well.
const HEARD_FOR: u64 = 3 * 60;

/// How old, in seconds by the wall clock, a switch report may be and still
/// say the switch answers: its reader stamps a report when its round
/// begins (awake.rs), a round takes up to two minutes when every page is
/// tried again, and the next is written a minute and a round later, so a
/// live switch's report can stand five minutes old by its stamp. One left
/// in /run from a lid closed at home is older when it opens elsewhere, but
/// one shut for less, or a move, is home for two rounds at most while one
/// daemon runs, a report heard only where its stamp moved (`Home::round`).
const REPORTED: u64 = 5 * 60;

/// The agent for the modem, and the one for the house's devices, which
/// follows no redirect.
fn agents() -> (Agent, Agent) {
    let agent: Agent = crate::sources::unproxied()
        .timeout_global(Some(PAGE))
        .build()
        .into();
    // A receiver's answers name where it's asked next; sony.rs keeps only
    // those on the receiver itself, and this agent never follows a
    // redirect, so no answer can send a request elsewhere. A printer's
    // pages and an Apple TV's and a TV's answers are asked with it too, so
    // a redirect can't lead one away.
    let at_home: Agent = crate::sources::unproxied()
        .timeout_global(Some(PAGE))
        .max_redirects(0)
        .build()
        .into();
    (agent, at_home)
}

/// net's state folder, made if it isn't there yet.
fn state_folder() -> Result<PathBuf, String> {
    let state = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state")))
        .ok_or("neither XDG_STATE_HOME nor HOME is set")?
        .join("net");
    fs::create_dir_all(&state)
        .map_err(|error| format!("can't make net's state folder: {error}"))?;
    Ok(state)
}

/// How long `read` has stood, counted while the machine was awake.
fn aged(stamp: &mut awake::Stamp, read: Option<u64>, now: u64) -> Option<u64> {
    stamp.age(read, now, Instant::now())
}

pub fn run(words: Option<crate::home::words::Words>) -> Result<(), String> {
    let started = Instant::now();
    let runtime = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .ok_or("XDG_RUNTIME_DIR isn't set")?;
    let record = runtime.join("net/network.json");
    let eero = runtime.join("eero/home-network.json");
    fs::create_dir_all(runtime.join("net"))
        .map_err(|error| format!("can't make net's folder: {error}"))?;
    let state = state_folder()?;
    let day = state.join("day.jsonl");
    let socket = runtime.join("daemons/net.sock");
    let shared = Shared::new(served::DOMAIN, Box::new(|_| None));
    let held = served::Served::new(Arc::clone(&shared), words);
    // The uplink is read on a thread of its own, only while it's watched,
    // and only on Linux, whose sock_diag says who owns each socket.
    #[cfg(target_os = "linux")]
    {
        let (heard, woken) = std::sync::mpsc::channel();
        shared.on_watches(Box::new(move || {
            let _ = heard.send(());
        }));
        let held = Arc::clone(&held);
        thread::spawn(move || served::watch_uplink(&held, &woken));
    }
    let listener = serve::listen(&socket)
        .map_err(|error| format!("can't listen on {}: {error}", socket.display()))?;
    serve::accept(Arc::clone(&shared), listener);
    // Said once its socket is served, so health times each restart by it.
    eprintln!("net: ready in {} ms", started.elapsed().as_millis());
    let (agent, at_home) = agents();
    let mut tvs = Televisions::recalled(&state);
    // Each source as the last minute that named it said it.
    let mut kept = last_sources(&record);
    // Whether the last record took this machine as away, when whatever
    // answers at a TV's address is a stranger's: at the start, the one a
    // daemon before this one wrote, as far as its sources carry.
    let mut away = away_at_start(&kept, time::now());
    // What the rounds have heard of home: at the start, the record's.
    let mut home = Home::started(&kept);
    // Each paired accessory's pairing and last reading, so a minute it's
    // silent keeps what it said.
    let mut accessories = heard::Heard::default();
    let mut record = Record::at(record);
    let mut figures = Record::named(
        day,
        "the minute's figures",
        "the record goes on without them",
    );
    // How long eero's read and the switch's report have each stood, so a
    // suspend never makes either look stopped.
    let mut eero_stamp = awake::Stamp::default();
    let mut switch_stamp = awake::Stamp::default();
    loop {
        let heard = read_eero(&eero);
        let receivers = each(&heard, sony::listed, |at| read_receiver(&at_home, at));
        let printers = each(&heard, hp::listed, |at| read_printer(&at_home, at));
        let apple_tvs = each(&heard, airplay::listed, |at| read_apple_tv(&at_home, at));
        let modem = read_modem(&agent);
        let switch = read_switch(Path::new(switch::REPORT));
        let met = home.round(modem.is_ok(), &switch, away, time::now());
        if let Some(said) = &met.said {
            eprintln!("{said}");
        }
        // Stamped before the TVs are asked, so an act ending while they are outlasts this round.
        let tvs_asked = Instant::now();
        let televisions = tvs.ask(&heard, &at_home, met.away);
        let thermostats = heard::ask(
            &mut accessories,
            heard.as_ref().ok(),
            heard::paired,
            |kept, mac, at| heard::read_now(kept, mac, at, time::now()),
        );
        // Taken once every read is in, so the round's time and the ages it
        // judges never lead what they stamp, however long a read waited.
        let now = time::now();
        let eero_age = aged(
            &mut eero_stamp,
            heard.as_ref().ok().and_then(eero::stamp),
            now,
        );
        let switch_at = switch.as_ref().ok().map(|report| report.read_at);
        let switch_age = aged(&mut switch_stamp, switch_at, now);
        let said = Said {
            eero: heard,
            eero_age,
            modem,
            switch,
            switch_age,
            receivers,
            printers,
            apple_tvs,
            televisions,
            thermostats,
        };
        let mut network = collect::carried(said, now, &mut kept);
        let earlier = history::read(figures.file(), network.collected_at);
        history::recall(&mut network, &earlier);
        room::work_out(&mut network);
        away = television::off_home(&network, network.collected_at);
        // A day that can't be kept costs what net says of the day, never
        // the record itself.
        let kept = history::keep(figures.file(), &Moment::of(&network));
        if let Some(said) = figures.heard(&kept) {
            eprintln!("{said}");
        }
        let written = serde_json::to_string_pretty(&network).map_err(|error| error.to_string())?;
        if let Some(said) = record.keep(&(written + "\n")) {
            eprintln!("{said}");
        }
        held.round(&network, tvs_asked);
        thread::sleep(EVERY);
    }
}

/// What each device of a maker's eero lists answered, through `read`,
/// which asks the one at an address, by its hardware address; none in a
/// minute eero's record couldn't be read.
fn each<T>(
    heard: &Result<Value, String>,
    listed: fn(&Value) -> Vec<(String, String)>,
    read: impl Fn(&str) -> T,
) -> Vec<(String, T)> {
    heard
        .as_ref()
        .map(listed)
        .unwrap_or_default()
        .into_iter()
        .map(|(mac, address)| {
            let answer = read(&address);
            (mac, answer)
        })
        .collect()
}

/// Whether the record a daemon before this one left took this machine
/// as away, at `now`, from the sources `kept` from it: as far as they
/// carry an outage (`model::LATELY`), which reaches past a restart after
/// a failed round and the minute systemd waits, with neither the modem
/// nor the switch heard. No record, one of another schema, one older,
/// or one dated ahead of the clock, which `carry_over` drops too, says
/// nothing; so a record this net reads the sources of says the same to
/// the start as to the carried outages, whatever its devices are.
fn away_at_start(kept: &[Kept], now: u64) -> bool {
    let Some(&(at, _)) = kept.first() else {
        return false;
    };
    let sources: Vec<Source> = kept.iter().map(|(_, source)| source.clone()).collect();
    at <= now && now - at <= model::LATELY && television::unheard(&sources, at)
}

/// When the record a daemon before this one left heard the modem or the
/// switch answering, from the sources `kept` from it: none where it heard
/// neither, or there's none. A switch is heard only where its report was
/// fresh at the record's minute by the wall clock, as `switch_heard` holds
/// a round to, since `switch::read` ages a report while awake, so a record
/// written just after a wake can say answering of one left from before it.
fn heard_at_start(kept: &[Kept]) -> Option<u64> {
    let fresh = |at: u64, source: &Source| {
        source.name == modem::ID
            || source
                .read_at
                .is_some_and(|read| read <= at && at - read <= REPORTED)
    };
    kept.iter()
        .filter(|(_, source)| source.name == modem::ID || source.name == switch::NAME)
        .filter(|(_, source)| source.state == SourceState::Answering)
        .filter(|(at, source)| fresh(*at, source))
        .map(|(at, _)| *at)
        .max()
}

/// Whether the switch's reader says this round, at `now` by the wall
/// clock, that the switch answers: a report of this net's schema, saying
/// it answers, stamped within `REPORTED` and never ahead of the clock. A
/// report left in /run from a lid closed at home is old by the wall clock
/// once the lid opens, wherever it opens, so it can't make a round away
/// read as home; `switch::read` ages it while awake, for the record.
fn switch_heard(switch: &Result<switch::Report, String>, now: u64) -> bool {
    switch.as_ref().is_ok_and(|report| {
        report.schema == switch::SCHEMA
            && report.state == SourceState::Answering
            && report.read_at <= now
            && now - report.read_at <= REPORTED
    })
}

/// What the rounds have heard of home: when one last heard the modem or
/// the switch, by the wall clock; the switch report's stamp last taken;
/// how many running since heard neither; and how the last met its TVs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Home {
    at: Option<u64>,
    reported: Option<u64>,
    missed: u32,
    met: Option<bool>,
}

/// How a round meets its TVs, and the journal's line where that turns.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Met {
    away: bool,
    said: Option<String>,
}

/// Why a round meets its TVs as away's, as `Away::plainly` says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Away {
    Record,
    Missed(u32),
    Unheard,
    Long,
}

impl Away {
    /// Why, in the journal's words.
    fn plainly(self) -> String {
        match self {
            Away::Record => "the last record was away".to_owned(),
            Away::Missed(rounds) => format!(
                "{rounds} rounds running heard neither the modem nor a new report from the switch"
            ),
            Away::Unheard => {
                "no round since net started has heard the modem or a new switch report".to_owned()
            }
            Away::Long => format!(
                "no round has heard the modem or a new switch report in the last {} min by the \
                 clock",
                HEARD_FOR / 60
            ),
        }
    }
}

impl Home {
    /// The hearing a start begins from: the record's before it, from the
    /// sources `kept` from it, with no round missed yet, and the switch's
    /// report it carried, so a report this daemon's first round finds
    /// unchanged isn't heard anew.
    fn started(kept: &[Kept]) -> Home {
        let reported = kept
            .iter()
            .find(|(_, source)| source.name == switch::NAME)
            .and_then(|(_, source)| source.read_at);
        Home {
            at: heard_at_start(kept),
            reported,
            missed: 0,
            met: None,
        }
    }

    /// Takes this round's reads at `now` by the wall clock, whether the modem
    /// answered and the switch's report, and says whether the round's TVs are
    /// met as away's are, with `away` what the last record said: also where
    /// more than `MISSES` rounds running heard neither, or the last that
    /// heard either is more than `HEARD_FOR` old or ahead of the clock. A
    /// switch report is heard only where `switch_heard` says so and its stamp
    /// has moved since the last taken, so a move or a lid shut under
    /// `REPORTED` is home two rounds at most while one daemon runs (one more
    /// a restart, within `REPORTED` of the stamp): a report written after the last
    /// round at home is heard once, the next a hiccup. A reader slower than
    /// two rounds through a modem outage costs a round away. So a first round
    /// after a boot away, or a wake elsewhere from a lid shut past `REPORTED`,
    /// or past `HEARD_FOR` on a report taken, takes no stranger's page and keeps
    /// nothing it hears. A round meeting TVs as away says no app on any screen and
    /// forgets each screen, so its next look sweeps afresh, and a cabled TV,
    /// never heard as itself, is left out for the round; at home that costs
    /// only two rounds running that hear neither, or a first round after a
    /// wake, or a start with no fresh record, that misses the modem where the
    /// switch doesn't answer, never one missed read after one heard.
    fn round(
        &mut self,
        modem: bool,
        switch: &Result<switch::Report, String>,
        away: bool,
        now: u64,
    ) -> Met {
        let reported = switch.as_ref().ok().map(|report| report.read_at);
        let switch = switch_heard(switch, now) && reported != self.reported;
        if switch {
            self.reported = reported;
        }
        if modem || switch {
            self.at = Some(now);
            self.missed = 0;
        } else {
            self.missed = self.missed.saturating_add(1);
        }
        let why = self.away(away, now);
        let said = match (self.met, why) {
            (Some(false) | None, Some(why)) => {
                Some(format!("net: TVs are met as away, as {}", why.plainly()))
            }
            (Some(true), None) => Some("net: TVs are met at home again".to_owned()),
            _ => None,
        };
        self.met = Some(why.is_some());
        Met {
            away: why.is_some(),
            said,
        }
    }

    /// Why a round at `now` meets its TVs as away's, `away` what the last
    /// record said: the first reason that holds, for the journal, since
    /// the record holds the hearing nowhere.
    fn away(&self, away: bool, now: u64) -> Option<Away> {
        let lately = self.at.is_some_and(|at| at <= now && now - at <= HEARD_FOR);
        if away {
            Some(Away::Record)
        } else if self.missed > MISSES {
            Some(Away::Missed(self.missed))
        } else if self.at.is_none() {
            Some(Away::Unheard)
        } else if lately {
            None
        } else {
            Some(Away::Long)
        }
    }
}

/// Each source as the record a daemon before this one wrote said it, so a
/// restart doesn't make an outage begin again; `model::kept_from` says
/// which records count.
fn last_sources(record: &Path) -> Vec<Kept> {
    // No record, or one that won't read, is a first start: every outage
    // then begins at the first round, which is all it costs.
    fs::read_to_string(record)
        .map(|text| model::kept_from(&text))
        .unwrap_or_default()
}

/// What eero's daemon wrote at `file`, or why it can't be read, in the
/// words its source then says; one not there yet is the first round's
/// after a login, which the page's made-up house is held to (serve.rs).
pub(crate) fn read_eero(file: &Path) -> Result<Value, String> {
    let text = fs::read_to_string(file).map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => {
            "eero hasn't written what it read; see systemctl --user status eero-daemon".to_owned()
        }
        _ => format!("what eero read can't be opened: {error}"),
    })?;
    serde_json::from_str(&text).map_err(|error| format!("what eero read doesn't parse: {error}"))
}

fn read_switch(file: &Path) -> Result<switch::Report, String> {
    let text = fs::read_to_string(file).map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => "its reader's report isn't there".to_owned(),
        _ => format!("can't read its reader's report: {error}"),
    })?;
    serde_json::from_str(&text)
        .map_err(|error| format!("its reader's report doesn't read: {error}"))
}

/// Each page, as far as the modem answers: a page that doesn't is left
/// out, and the system page's absence says the modem isn't answering.
fn read_modem(agent: &Agent) -> Result<modem::Pages, String> {
    let mut pages = modem::Pages::new();
    let mut failed = None;
    for page in modem::PAGES {
        let url = format!("http://{}/data/{page}.asp", modem::ADDRESS);
        match agent
            .get(&url)
            .call()
            .and_then(|mut answer| answer.body_mut().read_to_string())
        {
            Ok(text) => match serde_json::from_str(&text) {
                Ok(answer) => {
                    pages.insert(page.to_owned(), answer);
                }
                Err(error) => {
                    failed = failed.or(Some(format!("its {page} page isn't JSON: {error}")));
                }
            },
            Err(error) => {
                failed = failed.or(Some(format!("its {page} page didn't answer: {error}")));
            }
        }
        if page == "getSysInfo" && !pages.contains_key(page) {
            break;
        }
    }
    if pages.is_empty() {
        return Err(failed.unwrap_or_else(|| "it didn't answer".into()));
    }
    Ok(pages)
}

/// What a printer answers: each page as far as it does, a page that
/// doesn't left out, and the printer unreachable when none answers.
fn read_printer(agent: &Agent, address: &str) -> Result<hp::Answers, String> {
    let mut answers = hp::Answers::new();
    let mut failed = None;
    for page in hp::PAGES {
        match agent
            .get(&hp::url(address, page))
            .call()
            .and_then(|mut answer| answer.body_mut().read_to_string())
        {
            Ok(text) => {
                answers.insert(page.to_owned(), text);
            }
            Err(error) => {
                failed = failed.or(Some(format!("its {page} page didn't answer: {error}")));
            }
        }
    }
    if answers.is_empty() {
        return Err(failed.unwrap_or_else(|| "it didn't answer".into()));
    }
    Ok(answers)
}

/// The TVs: each one's last answer, so a minute it's silent keeps its
/// name, kept between runs so a TV asleep through an update keeps it
/// too, and what each screen showed at its last look, with the agent its
/// apps are asked through.
struct Televisions {
    kept: KeptTvs,
    heard: samsung::Heard,
    screens: apps::Screens,
    agent: Agent,
}

impl Televisions {
    /// The TVs a daemon before this one kept in `state`.
    fn recalled(state: &Path) -> Televisions {
        let (kept, heard) = KeptTvs::recalled(state);
        Televisions {
            kept,
            heard,
            screens: apps::Screens::default(),
            agent: apps::agent(),
        }
    }

    /// This minute's ask of each Samsung TV eero's record `eero` lists,
    /// through `at_home`, and of the screen of each that answers on,
    /// keeping what's heard; while the round is met as `away`
    /// (`Home::round`), nothing is kept, and a page not giving eero's
    /// hardware address for its box is a stranger's.
    fn ask(
        &mut self,
        eero: &Result<Value, String>,
        at_home: &Agent,
        away: bool,
    ) -> Vec<samsung::Asked> {
        let mut asked = samsung::ask(&mut self.heard, eero, away, |address| {
            read_television(at_home, address)
        });
        self.kept.keep(&self.heard);
        let agent = &self.agent;
        let looks = self.screens.look(&mut asked, away, |address, last| {
            apps::look(agent, address, last)
        });
        for said in looks {
            eprintln!("{said}");
        }
        asked
    }
}

/// The TVs heard, kept in the state folder between runs, and what was
/// last written there.
struct KeptTvs {
    file: Record,
    kept: String,
}

impl KeptTvs {
    /// The file in `state`, and the TVs a daemon before this one kept.
    fn recalled(state: &Path) -> (KeptTvs, samsung::Heard) {
        let file = Record::named(
            state.join("televisions.json"),
            "the TVs heard",
            "a TV asleep at the next start waits to wake for its name",
        );
        // No file holds no TV: none heard yet. One that can't be read
        // costs only the names of TVs asleep at this start, is said, and
        // is written anew, or said as failing, at the next TV heard.
        let text = match fs::read_to_string(file.file()) {
            Ok(text) => Some(text),
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => {
                eprintln!(
                    "net: {} can't be read, so no TV is recalled from it, and it's written \
                     over once a TV is heard: {error}",
                    file.file().display()
                );
                None
            }
        };
        let tvs = samsung::recalled(text.as_deref().unwrap_or_default());
        let entries = text
            .as_deref()
            .and_then(|text| serde_json::from_str::<BTreeMap<String, String>>(text).ok());
        // Said by the addresses dropped, since the first keep rewrites
        // the file and the journal is then all that names them.
        let dropped: Vec<&str> = entries
            .iter()
            .flat_map(BTreeMap::keys)
            .filter(|mac| !tvs.contains_key(*mac))
            .map(String::as_str)
            .collect();
        if !dropped.is_empty() {
            eprintln!(
                "net: the TVs kept in {} as {} aren't a TV's answer giving the address \
                 they're kept by, so they're dropped, each to be kept again once it \
                 answers so",
                file.file().display(),
                listed_short(&dropped)
            );
        }
        if text.is_some() && entries.is_none() {
            eprintln!(
                "net: {} isn't net's map of TVs, so no TV is recalled from it; it's \
                 written over once a TV is heard",
                file.file().display()
            );
        }
        // Where the file is net's map of TVs, it stands as it is, so one
        // holding what recalled refused is written anew at the first keep
        // rather than kept as it was. Otherwise, as where there's none or
        // one a later net kept in another shape, the TVs as they'd be
        // written, so nothing is written until a TV says something. So a
        // step back to this net spares a later one's file only until a
        // TV is heard, and one still a map of strings not even that: it
        // is taken for this net's, and what this net refuses in it goes.
        let kept = match (text, entries) {
            (Some(text), Some(_)) => text,
            _ => serde_json::to_string(&tvs).unwrap_or_default(),
        };
        (KeptTvs { file, kept }, tvs)
    }

    /// Keeps `tvs` where they differ from the file, so it's written when
    /// a TV says something new or the file held what wasn't a TV's
    /// answer, and again each minute while a write fails.
    fn keep(&mut self, tvs: &samsung::Heard) {
        let Ok(text) = serde_json::to_string(tvs) else {
            return;
        };
        if text == self.kept {
            return;
        }
        let written = record::write(self.file.file(), &text);
        if written.is_ok() {
            self.kept = text;
        }
        if let Some(said) = self.file.heard(&written) {
            eprintln!("{said}");
        }
    }
}

/// The most hardware addresses a line names, so a file of strangers'
/// entries can't fill the journal.
const NAMED: usize = 8;

/// `macs` joined, at most `NAMED` of them and only those shaped as a
/// hardware address, with how many more there are, so a key of any
/// length or with a line break in it never reaches the journal.
fn listed_short(macs: &[&str]) -> String {
    let shaped: Vec<&str> = macs
        .iter()
        .copied()
        .filter(|mac| an_address(mac))
        .take(NAMED)
        .collect();
    let named = shaped.join(", ");
    match macs.len() - shaped.len() {
        0 => named,
        more if shaped.is_empty() => format!("{more} entries"),
        more => format!("{named} and {more} more"),
    }
}

/// Whether `key` is written as a hardware address is: six pairs of hex
/// digits between colons.
fn an_address(key: &str) -> bool {
    key.len() == 17
        && key.bytes().enumerate().all(|(at, byte)| {
            if at % 3 == 2 {
                byte == b':'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
}

/// What an Apple TV says of itself, as its bytes: a property list, which
/// airplay.rs reads.
fn read_apple_tv(agent: &Agent, address: &str) -> Result<airplay::Answer, String> {
    agent
        .get(&airplay::url(address))
        .call()
        .and_then(|mut answer| answer.body_mut().read_to_vec())
        .map_err(|error| format!("it didn't answer: {error}"))
}

/// What a Samsung TV says of itself, as its text, which samsung.rs reads,
/// no longer than a TV's answer could be. An error status, a redirect or
/// a page past that is the box answering with something else, so a TV
/// that starts refusing isn't taken for one asleep.
fn read_television(agent: &Agent, address: &str) -> samsung::Reply {
    let read = agent
        .get(&samsung::url(address))
        .call()
        .and_then(|mut answer| {
            answer
                .body_mut()
                .with_config()
                .limit(samsung::LONGEST)
                .read_to_string()
        });
    match read {
        Ok(page) => samsung::Reply::Page(page),
        Err(ureq::Error::StatusCode(status)) => {
            samsung::Reply::Refused(format!("it says {status}"))
        }
        Err(ureq::Error::TooManyRedirects) => {
            samsung::Reply::Refused("it sends it elsewhere".into())
        }
        Err(ureq::Error::BodyExceedsLimit(_)) => {
            samsung::Reply::Refused("it says more than a TV does".into())
        }
        Err(error) => samsung::Reply::Silent(format!("it didn't answer: {error}")),
    }
}

/// What a receiver answers: its description first, since it names where
/// each service is asked, then each read, then Sony's system information
/// from where its action list says. A read that fails after the
/// description is left out, since the rest still say something.
fn read_receiver(agent: &Agent, address: &str) -> Result<sony::Answers, String> {
    let get = |url: &str| {
        agent
            .get(url)
            .call()
            .and_then(|mut answer| answer.body_mut().read_to_string())
    };
    let url = format!("http://{address}:{}/description.xml", sony::PORT);
    let description =
        get(&url).map_err(|error| format!("its description didn't answer: {error}"))?;
    let mut answers = sony::Answers::new();
    for ask in sony::asks(&description, address) {
        let answer = match &ask.soap {
            Some(soap) => agent
                .post(&ask.url)
                .header("Content-Type", "text/xml; charset=\"utf-8\"")
                .header("SOAPACTION", &soap.action)
                .send(&soap.body)
                .and_then(|mut answer| answer.body_mut().read_to_string()),
            None => get(&ask.url),
        };
        if let Ok(answer) = answer {
            answers.insert(ask.name, answer);
        }
    }
    if let Some(url) = answers
        .get("ActionList")
        .and_then(|list| sony::system(list, address))
        && let Ok(answer) = get(&url)
    {
        answers.insert("getSystemInformation".into(), answer);
    }
    answers.insert("description".into(), description);
    Ok(answers)
}

#[cfg(test)]
#[path = "daemon_tests.rs"]
mod tests;
