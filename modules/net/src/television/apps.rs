//! A TV's apps: which of the apps in `apps.txt` it has installed, which
//! of them are running and which is on screen. Samsung's TVs since 2022
//! don't list their apps, but each answers
//! `:8001/api/v2/applications/<id>` to anyone on the home network, with
//! `{"id", "name", "running", "visible", "version"}` for an app it has and
//! a 404 for one it hasn't, so net asks after each app it knows. The
//! command lists them all; the daemon looks each minute for the one on
//! screen (`Screens`), asking first after those it saw last, then only
//! those the TV said it has.
//!
//! Long because the asks, what each answer says, the minute's looks and
//! the command's list all read the same per-app page, and kept apart they
//! would each need the page's rules said again.

use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv4Addr};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;
use terminal_kit::{Context, Failure};

use super::{allowed_before, away, off_home_now, reached, said, television, unanswered};
use crate::model::{Device, Network, ScreenApp};
use crate::sources::samsung;

/// The apps net asks after, one Samsung app id a line (apps.txt).
const KNOWN: &str = include_str!("apps.txt");

/// How long one app's answer may take: the TV is on the home network and
/// answers each in tens of milliseconds while it's on.
const ASKED: Duration = Duration::from_secs(1);

/// How many asks are out at once: enough that the list takes about a
/// second, few enough that the TV hardly notices.
const AT_ONCE: usize = 4;

/// How long the command's list may take in all: a TV that's on says every
/// app net knows in about a second.
const LISTED: Duration = Duration::from_secs(10);

/// How long the command asks again a TV that says nothing of any app
/// while its page says it's on: one just woken said nothing of its apps
/// for ten to forty seconds after its page said it was on, then answered
/// each in under a second.
const WARMS: Duration = Duration::from_secs(45);

/// How long the command waits between lists of a TV saying nothing yet.
const RELISTED: Duration = Duration::from_millis(500);

/// How long a minute's look may take in all, so whatever answers slowly
/// at a TV's address holds the daemon's minute no longer than a source's
/// read does. No ask starts past it, so a look ends within this and one
/// ask's `ASKED`.
const LOOKED: Duration = Duration::from_secs(5);

/// How many looks the apps a TV said it has are trusted for before every
/// app net knows is asked after again: about an hour, so an app the TV
/// didn't own to just after it woke is found within one.
const RESWEEP: u32 = 60;

/// The longest an app's answer is read to: it's five short fields.
const LONGEST: u64 = 4 * 1024;

/// The longest name an app is said with: a TV's are a few words.
const LONGEST_NAME: usize = 100;

/// Why an id is unsaid where the TV refused to say of it, before its status.
const REFUSED: &str = "it refused to say";
/// Why an id is unsaid where the TV's page about it is no whole app's.
const OTHERWISE: &str = "it answered otherwise than a TV does";

/// An app the TV has installed, and how it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct App {
    pub id: String,
    pub name: String,
    /// Whether it's running, on screen or behind.
    pub running: bool,
    /// Whether it's the one on screen.
    pub on_screen: bool,
}

/// What a TV's screen showed at a look: the app on it, the ids of the
/// apps running, which are the likeliest to come to it next, and the ids
/// of the apps it has.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Screen {
    pub showing: Option<App>,
    pub running: Vec<String>,
    /// The ids the TV may have: those it said it has at the look that asked
    /// after every app net knows, and the asks held to make again, those
    /// net didn't learn either way of, which each look after asks in their
    /// place; none until that look. `has` is those it answered as apps. A TV that sleeps
    /// is looked at afresh once it wakes, and every `RESWEEP` looks while
    /// it stays on, so an app installed since is found then.
    pub installed: Option<Vec<String>>,
    /// The ids of `installed` the TV answered as an app, at this look or
    /// one before, as `answered` keeps them: the apps it says it has, not
    /// the asks a slow TV left to make again.
    pub has: Vec<String>,
    /// How many looks since every app net knows was asked after, or since
    /// the TV first said it has none: failed ones too, but those at a
    /// doubling sweep of a TV owning to none (`Screen::doubling`), or at
    /// one owning to none and holding nothing, whose failed look is made
    /// again the next minute rather than spending its sweep.
    pub since_swept: u32,
    /// Whether `installed` holds an app the TV owned to, not only asks
    /// to make again, so its list coming back empty is the TV's apps
    /// going, which starts the doubling over, and not a sweep's dropped
    /// asks being answered.
    pub owned: bool,
}

impl Screen {
    /// Whether the next look at a TV owning to no app, holding only a
    /// cut-short sweep's asks, is a whole sweep at a doubling gap: the one
    /// test `looked_by` sweeps by and `Screens::look` leaves a failed
    /// look uncounted by, so the two can't drift apart.
    fn doubling(&self) -> bool {
        let next = self.since_swept.saturating_add(1);
        !self.owned && next < RESWEEP && next.is_power_of_two()
    }
}

/// What one round of asks heard: the apps the TV has, how many it said it
/// hasn't, and the ids it refused, answered otherwise or left unanswered,
/// with why, and those left unasked. Only a 404, or a whole app's page naming another or
/// a name net won't say, says it hasn't one, so an id unsaid is asked
/// again rather than taken for an app it hasn't.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Sweep {
    pub apps: Vec<App>,
    pub missing: usize,
    pub unsure: Vec<(String, String)>,
    pub unasked: Vec<String>,
}

impl Sweep {
    /// The ids net didn't learn either way of: those unsure, then those
    /// left unasked.
    pub fn unsaid(&self) -> impl Iterator<Item = &str> {
        self.unsure
            .iter()
            .map(|(id, _)| id.as_str())
            .chain(self.unasked.iter().map(String::as_str))
    }

    /// Why the TV said nothing at all of the apps asked after within
    /// `bound`, the whole time a look or a list may take, where it said
    /// nothing; one answer of any app's is the TV answering, and the rest
    /// are asked again.
    pub fn silence(&self, bound: Duration) -> Option<String> {
        if !self.apps.is_empty() || self.missing > 0 {
            return None;
        }
        match (self.unsure.first(), self.unasked.is_empty()) {
            (Some((_, why)), _) => Some(why.clone()),
            (None, false) => Some(format!(
                "it didn't say its apps within {} seconds",
                bound.as_secs()
            )),
            (None, true) => None,
        }
    }

    /// This, but what net didn't learn of `ids`, which a later round asks
    /// again, so the later round's answer is the one each is said by.
    fn but(mut self, ids: &[&str]) -> Sweep {
        self.unsure.retain(|(id, _)| !ids.contains(&id.as_str()));
        self.unasked.retain(|id| !ids.contains(&id.as_str()));
        self
    }

    /// This and `other`'s, in that order.
    fn and(mut self, other: Sweep) -> Sweep {
        self.apps.extend(other.apps);
        self.missing += other.missing;
        self.unsure.extend(other.unsure);
        self.unasked.extend(other.unasked);
        self
    }
}

/// The ids in `apps.txt`, in its order: each line's first word, past the
/// comments and blank lines.
pub fn known() -> impl Iterator<Item = &'static str> {
    KNOWN
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_whitespace().next())
}

/// The apps of `ids` that `apps.txt` names, each with its name, in the
/// order given; an id it doesn't name is left out, as nothing could be
/// said of it but digits.
pub fn named(ids: &[String]) -> Vec<ScreenApp> {
    let names: BTreeMap<&str, &str> = KNOWN
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.trim().split_once(char::is_whitespace))
        .map(|(id, name)| (id, name.trim()))
        .filter(|(_, name)| !name.is_empty())
        .collect();
    ids.iter()
        .filter_map(|id| {
            let name = names.get(id.as_str())?;
            Some(ScreenApp {
                id: id.clone(),
                name: (*name).to_owned(),
            })
        })
        .collect()
}

/// Whether a URL's path carries an app's id as an app, not a step (`..`):
/// ASCII letters, digits, dots and underscores, opening with a letter or a
/// digit, as Samsung's are (digits, or letters and dots).
pub fn plain_id(id: &str) -> bool {
    id.bytes().next().is_some_and(|b| b.is_ascii_alphanumeric())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'_')
}

/// Whether `c` is drawn as nothing, or turns or hides the text around it:
/// a control, or one of the characters Unicode marks `Default_Ignorable`
/// outside the variation selectors, as the terminal kit's `unseen` lists
/// them and more: the marks that reverse a line's direction, the spaces
/// of no width, the combining grapheme joiner, Khmer's unwritten vowels,
/// the shorthand and music format controls and the tags; or a letter
/// drawn blank, as the Hangul fillers and the blank braille pattern are.
/// The variation selectors, which only choose how the letter before
/// them is drawn, are left to a name that has a letter (`bare`). The
/// line and paragraph separators aren't here: a name's white space is
/// one space before this is asked.
fn hidden(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{00AD}'
                | '\u{034F}'
                | '\u{061C}'
                | '\u{115F}'..='\u{1160}'
                | '\u{17B4}'..='\u{17B5}'
                | '\u{180E}'
                | '\u{200B}'..='\u{200F}'
                | '\u{202A}'..='\u{202E}'
                | '\u{2060}'..='\u{206F}'
                | '\u{2800}'
                | '\u{3164}'
                | '\u{FEFF}'
                | '\u{FFA0}'
                | '\u{FFF0}'..='\u{FFFB}'
                | '\u{1BCA0}'..='\u{1BCA3}'
                | '\u{1D173}'..='\u{1D17A}'
                | '\u{E0000}'..='\u{E00FF}'
                | '\u{E01F0}'..='\u{E0FFF}'
        )
}

/// Whether `c` is only drawn onto the letter before it: a variation
/// selector, Mongolian's free ones too, or a combining mark of the blocks
/// that hold them, so a name made of nothing else is drawn blank.
fn bare(c: char) -> bool {
    matches!(
        c,
        '\u{0300}'..='\u{036F}'
            | '\u{180B}'..='\u{180D}'
            | '\u{180F}'
            | '\u{1AB0}'..='\u{1AFF}'
            | '\u{1DC0}'..='\u{1DFF}'
            | '\u{20D0}'..='\u{20FF}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{FE20}'..='\u{FE2F}'
            | '\u{E0100}'..='\u{E01EF}'
    )
}

/// What a TV's page about an app says of the one asked after.
#[derive(Debug, PartialEq, Eq)]
enum Page {
    /// It's the app asked after, said as net says it.
    App(App),
    /// A whole app's page, but another app's, or with a name net won't
    /// say, which the TV gives again at every ask.
    NotIt,
    /// No whole app's page: not its id, name and how it stands.
    Otherwise,
}

/// What the page `said` says of the app `id`: the app, with its name's
/// spaces collapsed, where it's a whole app's page of it. A name with a
/// control in it could steer the terminal it's said in, one with a format
/// character could turn or hide the words beside it in a row, the drawer
/// or the page, one of only marks is drawn blank, and one past
/// `LONGEST_NAME` is no app's, so each is another app's.
fn page(id: &str, said: &Value) -> Page {
    let (Some(its_id), Some(name), Some(running), Some(on_screen)) = (
        said["id"].as_str(),
        said["name"].as_str(),
        said["running"].as_bool(),
        said["visible"].as_bool(),
    ) else {
        return Page::Otherwise;
    };
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let unsayable = name.chars().all(|c| c == ' ' || bare(c))
        || name.chars().count() > LONGEST_NAME
        || name.chars().any(hidden);
    if its_id != id || unsayable {
        return Page::NotIt;
    }
    Page::App(App {
        id: id.to_owned(),
        name,
        running,
        on_screen,
    })
}

/// Where the TV at `address` answers about the app `id`.
pub fn url(address: IpAddr, id: &str) -> String {
    format!(
        "http://{address}:{}/api/v2/applications/{id}",
        samsung::PORT
    )
}

/// What the TV at `address` says of the app `id`: the app, or none where
/// it says it hasn't it (404) or answers with a page `page` won't say;
/// why, where it didn't answer, refused to say, or answered with what
/// isn't a TV's page about an app, so a TV that won't say its apps isn't
/// taken for one showing an input.
fn asked(agent: &ureq::Agent, address: IpAddr, id: &str) -> Result<Option<App>, String> {
    let answer = agent.get(&url(address, id)).call().and_then(|mut answer| {
        answer
            .body_mut()
            .with_config()
            .limit(LONGEST)
            .read_to_string()
    });
    app_answered(id, answer)
}

/// What `answer`, the TV's page about the app `id` or why it gave none,
/// says of it, as `asked` says. A page cut short, past `LONGEST`, or no
/// whole app's (a redirect's, the TV's own description, or an app's
/// lacking how it stands) is the TV not saying, not saying it hasn't the
/// app, so it's asked again. A whole app's page that is another app's,
/// or with a name net won't say, says no app of the id asked: the TV
/// gives the same page at each ask, so asking again would never say more.
fn app_answered(id: &str, answer: Result<String, ureq::Error>) -> Result<Option<App>, String> {
    match answer {
        Ok(text) => match serde_json::from_str::<Value>(&text).map(|said| page(id, &said)) {
            Ok(Page::App(app)) => Ok(Some(app)),
            Ok(Page::NotIt) => Ok(None),
            Ok(Page::Otherwise) | Err(_) => Err(OTHERWISE.to_owned()),
        },
        Err(ureq::Error::StatusCode(404)) => Ok(None),
        Err(ureq::Error::StatusCode(status)) => Err(format!("{REFUSED}: {status}")),
        Err(error) => Err(error.to_string()),
    }
}

/// How a sweep's asks stand between its shares: whether the TV has
/// answered any, how many shares' asks failed before it did, and how
/// many shares there are.
struct Hearing {
    answered: AtomicBool,
    failed: AtomicUsize,
    shares: usize,
}

impl Hearing {
    /// Whether to ask no more: every share's ask has failed and the TV
    /// has answered none, as a TV in standby answers nothing, so the rest
    /// would each wait out their `ASKED` too. One ask failing among
    /// answers is the TV missing one, and the rest are asked.
    fn silent(&self) -> bool {
        !self.answered.load(Ordering::Relaxed) && self.failed.load(Ordering::Relaxed) >= self.shares
    }
}

/// Asks `ask` after each of `ids`, `AT_ONCE` at a time in `ids`' own order,
/// each share taking every `AT_ONCE`th from its own first, so the first ids
/// are asked first whatever a slow TV leaves unasked; answers what it heard,
/// the apps in `ids`' order. No ask starts once `by` has passed,
/// or once each share's first ask failed with nothing answered, so the
/// ids it would have asked are left unasked: a TV that answers nothing
/// costs this round one ask's `ASKED`, or two where shares failing
/// together each start one more, not the whole bound.
pub fn found<'a>(
    ids: &[&'a str],
    by: Instant,
    ask: impl Fn(&'a str) -> Result<Option<App>, String> + Sync,
) -> Sweep {
    let count = ids.len().clamp(1, AT_ONCE);
    let dealt: Vec<Vec<&'a str>> = (0..count)
        .map(|first| ids.iter().skip(first).step_by(count).copied().collect())
        .collect();
    let hearing = Hearing {
        answered: AtomicBool::new(false),
        failed: AtomicUsize::new(0),
        shares: dealt.iter().filter(|some| !some.is_empty()).count(),
    };
    let shares: Vec<Sweep> = thread::scope(|scope| {
        let asking: Vec<_> = dealt
            .iter()
            .filter(|some| !some.is_empty())
            .map(|some| {
                let (ask, hearing) = (&ask, &hearing);
                (
                    some,
                    scope.spawn(move || asked_in_turn(some, by, hearing, ask)),
                )
            })
            .collect();
        asking
            .into_iter()
            .map(|(some, one)| {
                one.join().unwrap_or_else(|_| Sweep {
                    unsure: some
                        .iter()
                        .map(|id| ((*id).to_owned(), "an ask broke off".to_owned()))
                        .collect(),
                    ..Sweep::default()
                })
            })
            .collect()
    });
    let mut sweep = shares.into_iter().fold(Sweep::default(), Sweep::and);
    let place = |id: &str| ids.iter().position(|one| *one == id);
    sweep.apps.sort_by_key(|app| place(app.id.as_str()));
    sweep
}

/// `found`'s asks after `some`, one after another until `by`, or until
/// `hearing` says the TV is silent.
fn asked_in_turn<'a>(
    some: &[&'a str],
    by: Instant,
    hearing: &Hearing,
    ask: &impl Fn(&'a str) -> Result<Option<App>, String>,
) -> Sweep {
    let mut sweep = Sweep::default();
    let mut failed = false;
    for id in some {
        if Instant::now() >= by || hearing.silent() {
            sweep.unasked.push((*id).to_owned());
            continue;
        }
        let answer = ask(id);
        if answer.is_ok() {
            hearing.answered.store(true, Ordering::Relaxed);
        }
        match answer {
            Ok(Some(app)) => sweep.apps.push(app),
            Ok(None) => sweep.missing += 1,
            Err(why) => {
                // Counted once a share, so the whole sweep stops only
                // where every share found the TV silent.
                if !failed {
                    failed = true;
                    hearing.failed.fetch_add(1, Ordering::Relaxed);
                }
                sweep.unsure.push(((*id).to_owned(), why));
            }
        }
    }
    sweep
}

/// The screen now, asked through `ask` after `ids`, all within `within`.
/// The apps on screen or running at the `last` look are asked first, and
/// while one of them is still on screen nothing more is but the asks a
/// sweep left to make again, so most minutes' looks are a few asks and a
/// TV woken straight into an app still learns the apps it has.
/// Otherwise the apps the TV said it has are asked, but those the first
/// round heard of; or, at the first look and the
/// `RESWEEP`th since, every one net knows, which says which it has, as
/// at each look a power of two since the TV first said it has none, or
/// while it owns to none and holds only a cut-short sweep's asks.
/// So a TV showing an input asks after its own apps each minute, not
/// after every app net knows. An app net didn't learn either way of, in
/// time or at all, is kept among its own and asked again, in the second
/// round and at the next look, so a sweep cut short carries on. The look
/// fails only where the TV said nothing of any app asked after in either
/// round, each round of a silent TV costing its own `ASKED`.
pub fn looked<'a>(
    ids: &[&'a str],
    last: &Screen,
    within: Duration,
    ask: impl Fn(&'a str) -> Result<Option<App>, String> + Sync,
) -> Result<Screen, String> {
    looked_by(ids, last, Instant::now() + within, within, ask)
}

/// `looked`, its rounds of asks all starting before `by`, and a TV that
/// says nothing said not to within `within`, the whole look's bound.
fn looked_by<'a>(
    ids: &[&'a str],
    last: &Screen,
    by: Instant,
    within: Duration,
    ask: impl Fn(&'a str) -> Result<Option<App>, String> + Sync,
) -> Result<Screen, String> {
    let seen = |id: &&str| {
        last.showing.as_ref().is_some_and(|app| app.id == *id)
            || last.running.iter().any(|running| running == id)
    };
    let likeliest: Vec<&'a str> = ids.iter().copied().filter(seen).collect();
    let first = found(&likeliest, by, &ask);
    if first.apps.iter().any(|app| app.on_screen) {
        return Ok(watched(ids, last, first, &likeliest, by, &ask));
    }
    let next = last.since_swept + 1;
    let (asking, since_swept) = match &last.installed {
        // A TV that said it has none may have said so just after it
        // woke, so it's asked again at gaps that double from when it
        // first said so, which finds its apps within minutes and costs
        // one that has none of net's seven sweeps an hour, the hourly
        // one among them, not one a minute.
        Some(installed) if installed.is_empty() && next < RESWEEP => {
            let again = if next.is_power_of_two() {
                ids.to_vec()
            } else {
                Vec::new()
            };
            (again, next)
        }
        // One owning to no app, holding only a cut-short sweep's asks, is
        // swept whole at the same doubling gaps, so a TV that timed out on
        // one just after it woke is found within minutes, not the hour.
        // Its held asks go first, so a TV still slow carries the cut-short
        // sweep on rather than asking its head again.
        Some(held) if last.doubling() => {
            let is_held = |id: &&str| held.iter().any(|one| one == id);
            let (first, then): (Vec<&str>, Vec<&str>) = ids.iter().copied().partition(is_held);
            ([first, then].concat(), next)
        }
        Some(installed) if next < RESWEEP => {
            let listed = |id: &&str| installed.iter().any(|one| one == id);
            (ids.iter().copied().filter(listed).collect::<Vec<_>>(), next)
        }
        _ => (ids.to_vec(), 0),
    };
    // What the first round didn't hear of, a failed ask's or one it left
    // unasked, is asked again: a dropped ask for the app on screen would
    // otherwise read as an input for the minute.
    let heard_of = |id: &&str| likeliest.contains(id) && !first.unsaid().any(|one| one == *id);
    let rest: Vec<&'a str> = asking.iter().copied().filter(|id| !heard_of(id)).collect();
    let sweep = first.but(&rest).and(found(&rest, by, &ask));
    if let Some(why) = sweep.silence(within) {
        return Err(why);
    }
    // At a doubling, the TV said it hasn't each app not held since the sweep began, so one
    // left unasked isn't held again; but one is where the look finds an app, since a TV
    // awake now may have said it just as it woke, and an ask failed now always is.
    let said = |id: &&str| match &last.installed {
        Some(held) if last.doubling() && !held.is_empty() => !held.iter().any(|one| one == id),
        _ => false,
    };
    let kept = |id: &&str| {
        let unsure = sweep.unsure.iter().any(|(one, _)| one == id);
        let unasked = sweep.unasked.iter().any(|one| one == id);
        let dropped = said(id) && sweep.apps.is_empty();
        sweep.apps.iter().any(|app| app.id == *id) || unsure || (unasked && !dropped)
    };
    // In the TV's own order, whatever order they were asked in.
    let installed: Vec<String> = ids
        .iter()
        .copied()
        .filter(|id| asking.contains(id))
        .filter(kept)
        .map(str::to_owned)
        .collect();
    // A doubling sweep that finds apps and hears of each was as whole as the hourly one, and
    // a list of apps the TV owned to coming back empty starts the doubling over; one that
    // heard of none, or left asks to make again, or those asks answered later, start none.
    let heard = sweep.unsaid().next().is_none();
    let swept = asking.len() == ids.len() && !sweep.apps.is_empty() && heard;
    let emptied = installed.is_empty()
        && last.owned
        && last.installed.as_ref().is_some_and(|had| !had.is_empty());
    let owned = !sweep.apps.is_empty() || (last.owned && !installed.is_empty());
    let has = answered(&installed, &sweep, last, since_swept == 0);
    let mut screen = screen_of(&sweep.apps, Some(installed));
    screen.has = has;
    screen.since_swept = if swept || emptied { 0 } else { since_swept };
    screen.owned = owned;
    Ok(screen)
}

/// The screen while an app the `last` look saw is still on it, as the
/// `first` round of asks after `likeliest` found: the asks a sweep left to
/// make again, the ids of the TV's own it never answered as an app, are
/// made in what's left of the look until `by`. Without them a TV woken
/// into an app, whose first sweep was cut short, would list only the few
/// that answered in time for as long as that app held its screen. An id
/// asked now that the TV says it hasn't leaves its own, and with them
/// what it answered as an app. Every `RESWEEP` looks those it answered
/// are asked too, so one it then fails to answer as an app leaves its
/// list, as at the hourly look an app on no screen gets.
fn watched<'a>(
    ids: &[&'a str],
    last: &Screen,
    first: Sweep,
    likeliest: &[&'a str],
    by: Instant,
    ask: &(impl Fn(&'a str) -> Result<Option<App>, String> + Sync),
) -> Screen {
    let own = last.installed.as_deref().unwrap_or_default();
    let next = last.since_swept + 1;
    let whole = next.is_multiple_of(RESWEEP);
    let answered_before = |id: &&str| last.has.iter().any(|one| one == id);
    let held: Vec<&'a str> = ids
        .iter()
        .copied()
        .filter(|id| own.iter().any(|one| one == id) && (whole || !answered_before(id)))
        .filter(|id| !likeliest.contains(id))
        .collect();
    let sweep = first.and(found(&held, by, ask));
    let asked = |id: &str| likeliest.iter().chain(&held).any(|one| *one == id);
    let gone = |id: &String| {
        asked(id)
            && !sweep.apps.iter().any(|app| app.id == *id)
            && !sweep.unsaid().any(|one| one == id.as_str())
    };
    let kept = |own: &Vec<String>| own.iter().filter(|id| !gone(id)).cloned().collect();
    let installed = last.installed.as_ref().map(kept);
    let mut screen = screen_of(&sweep.apps, installed);
    screen.has = answered(
        screen.installed.as_deref().unwrap_or_default(),
        &sweep,
        last,
        whole,
    );
    screen.since_swept = next;
    screen.owned = true;
    screen
}

/// The ids of `installed` the TV answered as an app, among `sweep`'s apps
/// now or at a look before, as `last` holds them. One answered before
/// leaves once an ask of it now is refused for good, as a TV that no
/// longer has an app may refuse it at each ask; and, at a `whole` look,
/// one of each `RESWEEP` that asks all it answered, once it fails at all,
/// so an app the TV keeps failing on is listed an hour at most. It stays among those the TV may
/// have, so it's asked again and comes back the look it answers.
fn answered(installed: &[String], sweep: &Sweep, last: &Screen, whole: bool) -> Vec<String> {
    let still = |id: &String| {
        let failed = sweep.unsure.iter().find(|(one, _)| one == id);
        last.has.contains(id) && failed.is_none_or(|(_, why)| !whole && !open::said_for_good(why))
    };
    let heard = |id: &&String| sweep.apps.iter().any(|app| app.id == **id) || still(id);
    installed.iter().filter(heard).cloned().collect()
}

/// The screen `apps` say: the one on it, and those running, beside the
/// apps the TV is known to have.
fn screen_of(apps: &[App], installed: Option<Vec<String>>) -> Screen {
    Screen {
        showing: apps.iter().find(|app| app.on_screen).cloned(),
        running: apps
            .iter()
            .filter(|app| app.running)
            .map(|app| app.id.clone())
            .collect(),
        installed,
        has: Vec::new(),
        since_swept: 0,
        owned: false,
    }
}

/// The screen of the TV at `address` now, asked through `agent` after
/// `last`: about a second at its first look, an ask or two while it shows
/// the same app, and one for each app it has while it shows another.
pub fn look(agent: &ureq::Agent, address: IpAddr, last: &Screen) -> Result<Screen, String> {
    let ids: Vec<&str> = known().filter(|id| plain_id(id)).collect();
    looked(&ids, last, LOOKED, |id| asked(agent, address, id))
}

/// How many failed looks in a row a TV keeps its last look's apps through:
/// a busy few minutes, not however long its looks fail, after which its
/// Apps row says again they're not known.
const KEPT_THROUGH: u32 = 5;

/// What each TV's screen showed at its last look, and why each whose last
/// look failed failed and how many looks in a row, so a failing look is
/// said once, again when its reason changes, and again once it's looked
/// at, not each minute.
#[derive(Debug, Default)]
pub struct Screens {
    shown: BTreeMap<String, Screen>,
    failing: BTreeMap<String, (String, u32)>,
}

impl Screens {
    /// Asks each TV in `televisions` that answered this minute as itself,
    /// saying it's on, which app is on its screen, through `look`, and
    /// sets it as the TV's app; answers the lines to say of it. While the
    /// round is met as `away` (the daemon's `Home::round`), whatever
    /// answers at a TV's address is a stranger's, so none is asked and every screen is
    /// forgotten. A TV in standby, silent, gone, or answering with
    /// another's hardware address is asked nothing and forgotten, so the
    /// look once it's back starts afresh. One whose look fails says no app
    /// on its screen this minute, since the look didn't find one, and keeps
    /// that look, so the next asks after the same apps first. It still has
    /// the apps its last look answered as apps through `KEPT_THROUGH`
    /// failed looks in a row, which a busy few minutes don't take from it,
    /// and none after, so a look that never comes back can't keep them.
    /// Where it keeps apps as its own, the look counts toward the hourly
    /// sweep, so a TV that says nothing of those few is asked after every
    /// one within the hour, as does one holding a cut-short sweep's asks
    /// between doublings; at a doubling sweep of one owning to none
    /// (`Screen::doubling`), or where it owns to none and holds none, a
    /// failed look isn't counted, since that count is when it's next swept,
    /// and a look failing at a doubling would spend the sweep until the next.
    pub fn look(
        &mut self,
        televisions: &mut [samsung::Asked],
        away: bool,
        look: impl Fn(IpAddr, &Screen) -> Result<Screen, String>,
    ) -> Vec<String> {
        let mut said = Vec::new();
        if away {
            self.shown.clear();
            self.failing.clear();
            return said;
        }
        let listed = |mac: &String| televisions.iter().any(|tv| &tv.mac == mac);
        self.shown.retain(|mac, _| listed(mac));
        self.failing.retain(|mac, _| listed(mac));
        for tv in televisions {
            let Some(address) = lookable(tv) else {
                self.shown.remove(&tv.mac);
                self.failing.remove(&tv.mac);
                continue;
            };
            let last = self.shown.get(&tv.mac).cloned().unwrap_or_default();
            match look(address, &last) {
                Ok(screen) => {
                    tv.app = screen.showing.as_ref().map(|app| ScreenApp {
                        id: app.id.clone(),
                        name: app.name.clone(),
                    });
                    // Only those it answered as apps, not asks held to make again.
                    tv.apps = named(&screen.has);
                    self.shown.insert(tv.mac.clone(), screen);
                    if self.failing.remove(&tv.mac).is_some() {
                        said.push(format!(
                            "net: the TV {}'s screen is looked at again",
                            tv.mac
                        ));
                    }
                }
                Err(why) => {
                    let (said_why, before) = self.failing.remove(&tv.mac).unzip();
                    let failed = before.unwrap_or_default().saturating_add(1);
                    if failed <= KEPT_THROUGH {
                        tv.apps = named(&last.has);
                    }
                    // Counted where the doc says, so asks that keep failing
                    // still reach the hour's sweep; one at a doubling isn't,
                    // so it's swept again the next minute.
                    let counting = |last: &&mut Screen| {
                        let holds = last.installed.as_ref().is_some_and(|had| !had.is_empty());
                        !last.doubling() && (last.owned || holds)
                    };
                    if let Some(last) = self.shown.get_mut(&tv.mac).filter(counting) {
                        last.since_swept = last.since_swept.saturating_add(1);
                    }
                    if said_why.as_ref() != Some(&why) {
                        said.push(format!(
                            "net: the TV {}'s screen couldn't be looked at: {why}",
                            tv.mac
                        ));
                    }
                    self.failing.insert(tv.mac.clone(), (why, failed));
                }
            }
        }
        said
    }
}

/// Where `tv` is looked at: the IPv4 address it was asked at, as the
/// command reaches a TV, where it answered this minute as the TV eero
/// lists by its hardware address, saying it's on; none otherwise.
fn lookable(tv: &samsung::Asked) -> Option<IpAddr> {
    let samsung::Reply::Page(page) = &tv.reply else {
        return None;
    };
    if !samsung::on_now(page) || !samsung::answered_by(page, &tv.mac) {
        return None;
    }
    let address = tv.address.as_deref()?.parse::<Ipv4Addr>().ok()?;
    Some(IpAddr::V4(address))
}

/// The agent a TV's apps are asked through. The TV closes a connection
/// once it has answered on it, so one kept for the next ask would be found
/// closed: each ask opens its own.
pub fn agent() -> ureq::Agent {
    crate::sources::unproxied()
        .timeout_global(Some(ASKED))
        .max_redirects(0)
        .max_idle_connections(0)
        .max_idle_connections_per_host(0)
        .build()
        .into()
}

/// `apps` in the order Joel looks for them: the one on screen, then the
/// others running, then the rest, each part by name in any case.
pub fn order(apps: &mut [App]) {
    apps.sort_by_cached_key(|app| (!app.on_screen, !app.running, app.name.to_lowercase()));
}

/// `home devices <name> apps`: the apps the TV has installed, which is on
/// screen and which are running. `network` is the record the TV was
/// found in, which says whether this machine is home: away, whatever
/// answers at the TV's address is a stranger's, so nothing is asked. A
/// TV silent of its apps is listed again only while its own page says
/// it's on, as one just woken does; one in standby, off or not the TV is
/// listed once, so its failure comes in seconds.
pub fn apps(context: &Context, network: &Network, device: &Device) -> Result<(), Failure> {
    let mac = television(device, allowed_before)?;
    let address = reached(device)?;
    if off_home_now(network) {
        return Err(away(format!("{} can't be asked", device.name)));
    }
    let warms = if open::says_on(mac, address) {
        WARMS
    } else {
        Duration::ZERO
    };
    let sweep = listed(context, device, &agent(), address, warms);
    if let Some(why) = sweep.silence(LISTED) {
        return Err(unanswered(device, &why));
    }
    let unsaid = sweep.unsaid().count();
    let mut apps = sweep.apps;
    order(&mut apps);
    said(
        context,
        &answer(device, &apps, unsaid),
        &view(device, &apps, unsaid, &context.out, context.room),
    )
}

/// The apps of the TV at `address` as `found` hears them, the command's
/// way: listed again for `warms` while it says nothing of any and may
/// yet, a wait shown from the second list on, since the first takes about
/// a second and a TV just woken says its apps only some seconds later.
/// No list runs past `warms` or the first list's `LISTED`, whichever is
/// later, so that is the longest it takes.
pub fn listed(
    context: &Context,
    device: &Device,
    agent: &ureq::Agent,
    address: IpAddr,
    warms: Duration,
) -> Sweep {
    let ids: Vec<&str> = known().filter(|id| plain_id(id)).collect();
    let (by, first) = (Instant::now() + warms, Instant::now() + LISTED);
    let mut waiting = None;
    let sweep = heard_by(
        by,
        || {
            let bound = (Instant::now() + LISTED).min(by.max(first));
            found(&ids, bound, |id| asked(agent, address, id))
        },
        || {
            if waiting.is_none() {
                let words = format!(
                    "asking {} for its apps, for up to {} seconds",
                    device.name,
                    warms.as_secs()
                );
                waiting = context.wait(&words).ok();
            }
            thread::sleep(RELISTED);
        },
    );
    // The wait is shown only where the TV was listed again, which only a
    // TV whose page said it's on is, so its failure says so.
    if let Some(waiting) = waiting {
        let _ = match sweep.silence(LISTED) {
            None => waiting.done(&format!("{} said its apps", device.name)),
            Some(_) => waiting.failed(&format!(
                "{} said it's on but said none of its apps in {} seconds",
                device.name,
                warms.as_secs()
            )),
        };
    }
    sweep
}

/// `sweep`'s list, listed again while it may yet say an app, until `by`,
/// `again` called before each list again.
fn heard_by(by: Instant, mut sweep: impl FnMut() -> Sweep, mut again: impl FnMut()) -> Sweep {
    loop {
        let heard = sweep();
        if !may_pass(&heard) || Instant::now() >= by {
            return heard;
        }
        again();
    }
}

/// Whether a list in which the TV said nothing of any app may say one if
/// asked again: an id went unasked, or failed for a reason the TV doesn't
/// give at each ask, as a timeout, a connection not made, a 5xx, a 408, a
/// 425 or a 429, which a TV just woken may give while it's busy
/// (`open::said_for_good`). Every id's reason counts, not the first's
/// alone. A list that heard an app, or that the TV hasn't one, is its
/// answer, as is one refused or answered otherwise at every id.
fn may_pass(sweep: &Sweep) -> bool {
    sweep.silence(LISTED).is_some()
        && (!sweep.unasked.is_empty()
            || sweep
                .unsure
                .iter()
                .any(|(_, why)| !open::said_for_good(why)))
}

#[path = "apps_said.rs"]
mod apps_said;
#[path = "open.rs"]
pub mod open;

pub use apps_said::{answer, view};

#[cfg(test)]
#[path = "apps_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "screen_tests.rs"]
mod screen_tests;

#[cfg(test)]
#[path = "names_tests.rs"]
mod names_tests;

#[cfg(test)]
#[path = "listed_tests.rs"]
mod listed_tests;
