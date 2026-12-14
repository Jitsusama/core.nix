//! The collector: every minute it reads eero's record from the eero
//! daemon's file, the modem's status pages and what each receiver and
//! printer eero lists says, and writes the home network's record whole to
//! `$XDG_RUNTIME_DIR/net/network.json`, so a view never reads half of one.
//! It listens only on its own socket and sends nothing but reads, one at a time and
//! each given two seconds: the modem's pages, and a receiver's description
//! and the SOAP actions that only ask (src/sources/sony.rs), each only at
//! the receiver's own address and never following a redirect, and a
//! printer's four status pages (src/sources/hp.rs), and each `HomeKit`
//! accessory paired with this machine, over the session its pairing
//! verifies (src/homekit/heard.rs). The switch
//! it reads from its reader's report, never from the switch itself, since
//! signing in to the switch takes a password this account never holds.
//! Each minute's swinging figures are kept for a day in
//! `$XDG_STATE_HOME/net/day.jsonl` (src/history.rs), so the record can say
//! what a modem channel lost lately and when each radio was busiest.
//!
//! It serves the same record, split by kind (src/serve.rs), on the socket
//! systemd holds for it at `$XDG_RUNTIME_DIR/daemons/net.sock`, through
//! daemon-serve, so a page or the launcher watches what moves rather
//! than reading the file each minute.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::net::IpAddr;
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
use crate::model::{self, Kept, ScreenApp};
use crate::record::Record;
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

/// The agent for the modem, and the one for the house's devices, which
/// follows no redirect.
fn agents() -> (Agent, Agent) {
    let agent: Agent = Agent::config_builder()
        .timeout_global(Some(PAGE))
        .build()
        .into();
    // A receiver's answers name where it's asked next; sony.rs keeps only
    // those on the receiver itself, and this agent never follows a
    // redirect, so no answer can send a request elsewhere. A printer's
    // pages and an Apple TV's and a TV's answers are asked with it too, so
    // a redirect can't lead one away.
    let at_home: Agent = Agent::config_builder()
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

pub fn run() -> Result<(), String> {
    let started = Instant::now();
    let runtime = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .ok_or("XDG_RUNTIME_DIR isn't set")?;
    let record = runtime.join("net/network.json");
    let eero = runtime.join("eero/home-network.json");
    fs::create_dir_all(runtime.join("net"))
        .map_err(|error| format!("can't make net's folder: {error}"))?;
    let day = state_folder()?.join("day.jsonl");
    let socket = runtime.join("daemons/net.sock");
    let shared = Shared::new(served::DOMAIN, Box::new(|_| None));
    let held = served::Served::new(Arc::clone(&shared));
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
    // Each TV's last answer, so a minute it's silent keeps its name.
    let mut tvs = samsung::Heard::new();
    // What each TV's screen showed at the last look, and the agent its
    // apps are asked through.
    let mut screens = BTreeMap::new();
    let screen_agent = apps::agent();
    // Whether the last minute's record took this machine as away, when
    // whatever answers at a TV's address is a stranger's.
    let mut away = false;
    // Each paired accessory's pairing and last reading, so a minute it's
    // silent keeps what it said.
    let mut accessories = heard::Heard::default();
    // Each source as the last minute that named it said it.
    let mut kept = last_sources(&record);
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
        let mut televisions = samsung::ask(&mut tvs, &heard, |address| {
            read_television(&at_home, address)
        });
        if away {
            screens.clear();
        } else {
            look_at_screens(&screen_agent, &mut screens, &mut televisions);
        }
        let thermostats = heard::ask(
            &mut accessories,
            heard.as_ref().ok(),
            heard::paired,
            |kept, mac, at| heard::read_now(kept, mac, at, time::now()),
        );
        let modem = read_modem(&agent);
        let switch = read_switch(Path::new(switch::REPORT));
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
        held.network(&network);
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

/// Each source as the record a daemon before this one wrote said it, so a
/// restart doesn't make an outage begin again; `model::kept_from` says
/// which records count.
fn last_sources(record: &Path) -> Vec<Kept> {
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

/// Asks each TV that answered on this minute which app is on its screen,
/// keeping what each showed in `screens` so the next look asks after those
/// first. A TV in standby, silent or gone is asked nothing and forgotten,
/// so the look once it wakes starts afresh; one that broke off through a
/// look says no app this minute.
fn look_at_screens(
    agent: &Agent,
    screens: &mut BTreeMap<String, apps::Screen>,
    televisions: &mut [samsung::Asked],
) {
    screens.retain(|mac, _| televisions.iter().any(|tv| &tv.mac == mac));
    for tv in televisions {
        let on = matches!(&tv.reply, samsung::Reply::Page(page) if samsung::on_now(page));
        let address = tv
            .address
            .as_deref()
            .and_then(|at| at.parse::<IpAddr>().ok());
        let last = screens.remove(&tv.mac).unwrap_or_default();
        let (true, Some(address)) = (on, address) else {
            continue;
        };
        if let Ok(screen) = apps::look(agent, address, &last) {
            tv.app = screen.on_screen.as_ref().map(|app| ScreenApp {
                id: app.id.clone(),
                name: app.name.clone(),
            });
            screens.insert(tv.mac.clone(), screen);
        }
    }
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
