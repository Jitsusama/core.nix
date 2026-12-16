//! Where each pain goes, and what it says there. A pain goes to the cell
//! of the session he said it in, which was working on what hurt, as the
//! mycelium's sessions name it. One said to the void, in a session that
//! has ended, or in a window he opened himself, where a question would
//! start a turn at his prompt, goes to a holder of its subject through that subject's
//! hub, as the node names hubs: its session's purpose where it had one,
//! else his words. Only where no hub takes it does it go to the fallback
//! the routes file names, which once took every such pain and so was
//! their funnel; with none named it waits, counted open, as one said in a
//! session the mycelium doesn't know waits. The void is never sent
//! anything, nor is any cell the routes file says never to send to.
//!
//! What a finding says stays short and carries links rather than
//! context: the cell and the log entry it was heard at, so whoever reads
//! it opens the rest.

use crate::hear::heard::Heard;
use crate::hear::troubles::CELLLESS_AT_MOST_MS;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// How many pains one finding names; the rest wait for the next run.
pub const NAMED_AT_MOST: usize = 5;

/// How many pains the ledgers' keeper's note names; it says how many more
/// wait for a note of their own.
pub const NOTED_AT_MOST: usize = 15;

/// His words are cut to this many characters in a finding.
const WORDS_AT_MOST: usize = 280;

/// A session's cell, as the mycelium knows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    pub address: String,
    pub live: bool,
    /// What its session works on, as its forage names it, where it says.
    pub purpose: Option<String>,
    /// The addresses it went by before, as its presence lists them after
    /// the one it has now.
    pub before: Vec<String>,
    /// The machine it runs on, where it is a pi of its own, in no pi
    /// host, that no orchestrator leads and no other cell sprouted or
    /// started: a window nobody but the person opened.
    pub opened_on: Option<String>,
    /// Whether it is the person's own window on the machine the listener
    /// runs on, as `spare` marks it: no pain is sent back into one.
    pub his_own: bool,
}

/// Marks each cell that is the person's own window on `here`, the machine
/// the listener runs on, so a pain he typed there goes to a holder of its
/// subject, else the fallback, and the window is told nothing. A question
/// starts a turn where it lands: at 19:00 UTC on 9 December one sent back
/// into a window he had opened five minutes before started a turn at his
/// prompt and drew an error at him. A window an agent started for him,
/// which an orchestrator leads or a cell sprouted or started, a
/// conversation in a pi host and a seat on a room keep their own, where a
/// turn costs him nothing. One naming no machine is left as it was, and
/// with `here` unread none is marked, since nothing then says the window
/// is here.
pub fn spare(cells: &mut BTreeMap<String, Cell>, here: &str) {
    for cell in cells.values_mut() {
        cell.his_own = !here.is_empty() && cell.opened_on.as_deref() == Some(here);
    }
}

/// The hubs as the node names them, each without the holders that are
/// the person's own windows, live now, which are sent no pain: an ended
/// session he once opened at an address spares no live one there, as
/// several sessions share an address (#9267's round, F12). A hub is asked
/// nothing itself, so one that is his own window still takes its
/// subject for the holders left: an orchestrator he starts by hand is
/// such a hub, and passing it over sent its subjects' pains to the
/// fallback (#9260's round, F3).
#[must_use]
pub fn sparing(
    hubs: &[subject_hubs::Hub],
    cells: &BTreeMap<String, Cell>,
) -> Vec<subject_hubs::Hub> {
    let spared: BTreeSet<&str> = cells
        .values()
        .filter(|cell| cell.live && cell.his_own)
        .map(|cell| cell.address.as_str())
        .collect();
    hubs.iter()
        .map(|hub| subject_hubs::Hub {
            fits: hub
                .fits
                .iter()
                .filter(|fit| !spared.contains(fit.as_str()))
                .cloned()
                .collect(),
            ..hub.clone()
        })
        .collect()
}

/// The machine a session runs on, where its row shows a pi of its own
/// that nothing but a person at that machine started: in no pi host, led
/// by no orchestrator, sprouted by no cell and started by no other. One
/// naming itself as what started it is one he began, as the node wrote a
/// session's own address there on 9 December: by the address it has now
/// or one it went by before. One naming nothing there names no starter.
fn opened_on(one: &serde_json::Value) -> Option<String> {
    let named = |at: &str| one.pointer(at).is_some_and(|said| !said.is_null());
    let started = [
        "/host",
        "/presence/hosted",
        "/orchestrated_by",
        "/presence/orchestratedBy",
        "/presence/lineage/split_from",
    ];
    if started.iter().any(|at| named(at)) {
        return None;
    }
    let own = text(one, "address").unwrap_or_default();
    let itself = |by: &str| {
        by.eq_ignore_ascii_case(&own) || went_by(one).any(|was| by.eq_ignore_ascii_case(was))
    };
    let by_another = ["/started_by", "/presence/lineage/started_by"]
        .iter()
        .filter_map(|at| one.pointer(at).and_then(serde_json::Value::as_str))
        .any(|by| !by.trim().is_empty() && !itself(by));
    if by_another {
        return None;
    }
    text(one, "machine").filter(|machine| !machine.trim().is_empty())
}

/// The address each live cell went by before, read whatever its case, to
/// the one it has now: none another cell has now, ended or not, since its
/// misses are that cell's, nor one of the sessions `unnamed` holds, nor
/// one two cells went by, an ended one among them, since a quest's short
/// taken up again names a new cell, nor to one the `routes` say never to
/// send to, as no pain goes there.
#[must_use]
pub fn renamed(
    cells: &BTreeMap<String, Cell>,
    unnamed: &BTreeSet<String>,
    routes: &Routes,
) -> BTreeMap<String, String> {
    let now: BTreeSet<String> = cells
        .values()
        .map(|cell| cell.address.to_uppercase())
        .chain(unnamed.iter().map(|address| address.to_uppercase()))
        .collect();
    // Each address a cell has now, and whether any session at it is live,
    // so sessions at one address are one cell, ended or not.
    let mut live_at: BTreeMap<&str, bool> = BTreeMap::new();
    for cell in cells.values() {
        *live_at.entry(cell.address.as_str()).or_default() |= cell.live;
    }
    // Each address gone by, to the one cell that went by it, or none for
    // two.
    let mut to: BTreeMap<String, Option<&str>> = BTreeMap::new();
    for cell in cells.values() {
        for was in cell.before.iter().map(|was| was.to_uppercase()) {
            if now.contains(&was) {
                continue;
            }
            to.entry(was)
                .and_modify(|at| {
                    if *at != Some(cell.address.as_str()) {
                        *at = None;
                    }
                })
                .or_insert(Some(cell.address.as_str()));
        }
    }
    to.into_iter()
        .filter_map(|(was, at)| at.filter(|at| live_at[at]).map(|at| (was, at.to_owned())))
        .filter(|(_, at)| !routes.refuses(at))
        .collect()
}

/// What the routes file, beside the listener's state, says: who findings
/// are from, where those no live cell takes go, and who keeps the misses
/// ledger.
///
/// A key it doesn't know is refused rather than skipped, so "nevr" can't
/// leave the void unguarded.
#[derive(Debug, Default, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Routes {
    #[serde(default)]
    pub from: Option<String>,
    #[serde(default)]
    pub fallback: Option<String>,
    #[serde(default)]
    pub ledgers: Option<String>,
    /// Cells nothing is ever sent to, the void's among them, so a void
    /// begun somewhere its folder doesn't say is still never written to.
    #[serde(default)]
    pub never: Vec<String>,
    /// Read for nothing now. It named the cells the keeper was only told
    /// of a pain sent to; the keeper hears of no pain an owner was sent,
    /// so every cell is as one named here was. The key is still taken, as
    /// a routes.json naming it would else be refused whole and send
    /// nothing.
    #[serde(default, rename = "told")]
    pub(super) _told: Vec<String>,
    /// Cells whose work lies outside the ledgers, as his own errands do:
    /// a pain said in one goes to that cell alone, never the fallback
    /// nor the keeper, and isn't written into the misses ledger, since
    /// its owner carries it and the misses ledger doesn't hold that
    /// work. A build from before this key refuses the file whole,
    /// so take `apart` out of routes.json before rolling back past it.
    #[serde(default)]
    pub apart: Vec<String>,
}

impl Routes {
    /// Whether `address` is one nothing is ever sent to, in any case.
    pub fn refuses(&self, address: &str) -> bool {
        self.never.iter().any(|n| n.eq_ignore_ascii_case(address))
    }

    /// Whether the keeper hears nothing of a pain sent to `address`, in
    /// any case: never the fallback's, which went to no owner of its own,
    /// nor the ledgers' keeper's, which each late pain goes to for the
    /// misses ledger (#6842's round, F170).
    pub fn keeps_apart(&self, address: &str) -> bool {
        let named = |n: &Option<String>| {
            n.as_deref()
                .is_some_and(|n| n.eq_ignore_ascii_case(address))
        };
        !named(&self.fallback)
            && !named(&self.ledgers)
            && self.apart.iter().any(|n| n.eq_ignore_ascii_case(address))
    }

    /// Why routes.json can't be used, when it's there but can't be read.
    pub fn trouble(state: &Path) -> Option<String> {
        // Only a routes file that isn't there is a listener nobody set up;
        // one there but unreadable, or naming no one to send as, is a
        // listener set up wrong, which must not read as a quiet hour.
        let text = match fs::read(state.join("routes.json")) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
            Err(e) => {
                return Some(format!(
                    "routes.json can't be read ({e}), so nothing was sent"
                ));
            }
        };
        match serde_json::from_slice::<Self>(&text) {
            Err(e) => Some(format!(
                "routes.json can't be read ({e}), so nothing was sent"
            )),
            Ok(routes) if routes.from.is_none() => {
                Some("routes.json names no one to send as, so nothing was sent".into())
            }
            Ok(_) => None,
        }
    }

    /// Whether anything may be sent: only with someone to send as, and
    /// cells named never to send to, as a routes file that names none
    /// most likely lost the void's line rather than meant it.
    pub fn sends(&self) -> bool {
        self.from.is_some() && !self.never.is_empty()
    }

    /// Whether routes.json is there and yet nothing may be sent: such
    /// routes may have lost the cells they keep apart, so a run under
    /// them can't say which pains the keeper may hear.
    pub fn mute(&self, state: &Path) -> bool {
        let gone = fs::metadata(state.join("routes.json"))
            .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound);
        !self.sends() && !gone
    }

    /// The routes file in the listener's state, or none named.
    pub fn read(state: &Path) -> Self {
        fs::read(state.join("routes.json"))
            .ok()
            .and_then(|text| serde_json::from_slice(&text).ok())
            .unwrap_or_default()
    }
}

/// Each session `mycelium sessions` prints, read on its own, so one in a
/// shape this doesn't know leaves the others known.
fn sessions(printed: &str) -> Vec<serde_json::Value> {
    #[derive(Deserialize)]
    struct Printed {
        #[serde(rename = "Ok")]
        ok: Known,
    }
    #[derive(Deserialize)]
    struct Known {
        #[serde(rename = "Sessions")]
        sessions: Vec<serde_json::Value>,
    }
    serde_json::from_str::<Printed>(printed)
        .map(|p| p.ok.sessions)
        .unwrap_or_default()
}

/// What a session's `key` says, where it is words.
fn text(one: &serde_json::Value, key: &str) -> Option<String> {
    one.get(key)
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned)
}

/// Each address a session's presence says it went by, read as they come,
/// any not words left out.
fn went_by(one: &serde_json::Value) -> impl Iterator<Item = &str> {
    one.pointer("/presence/addresses")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(serde_json::Value::as_str)
}

/// Each address a session `printed` with no id or address to read has, or
/// went by: no cell, as no pain's session can be found by it, but one a
/// cell has now, or a second that went by it, so `renamed` gives it to no
/// other.
pub fn unnamed(printed: &str) -> BTreeSet<String> {
    sessions(printed)
        .iter()
        .filter(|one| text(one, "id").is_none() || text(one, "address").is_none())
        .flat_map(|one| {
            let had = went_by(one).map(str::to_owned);
            text(one, "address").into_iter().chain(had)
        })
        .collect()
}

/// Each session the mycelium knows, by its id, from what
/// `mycelium sessions` prints.
pub fn cells(printed: &str) -> BTreeMap<String, Cell> {
    // Its id and address alone are read whole; the rest as they come, so
    // an odd state or purpose leaves its cell, and its address, known.
    sessions(printed)
        .into_iter()
        .filter_map(|one| Some((text(&one, "id")?, text(&one, "address")?, one)))
        .map(|(id, address, one)| {
            let live = text(&one, "state").as_deref() != Some("ended");
            let before = went_by(&one)
                .filter(|was| !was.eq_ignore_ascii_case(&address))
                .map(str::to_owned)
                .collect();
            (
                id,
                Cell {
                    address,
                    live,
                    purpose: text(&one, "working_on").filter(|p| !p.trim().is_empty()),
                    before,
                    opened_on: opened_on(&one),
                    his_own: false,
                },
            )
        })
        .collect()
}

/// The address a pain said in `session` goes to, or none for now: its own
/// live cell, else the fallback when the session ended, is the void or is
/// the person's own window.
/// A pain said in a cell kept apart goes to that cell alone, so once its
/// session has ended it goes to no one. Nor does one typed in his own
/// window that the routes keep apart go to anyone: the window is told
/// nothing, having his words already, and what is kept apart leaves its
/// cell for no one.
pub fn owner(
    session: &str,
    void: bool,
    cells: &BTreeMap<String, Cell>,
    routes: &Routes,
) -> Option<String> {
    // A session this realm's mycelium doesn't know may be another realm's,
    // whose words don't cross into this one, so it waits, counted open.
    cells.get(session)?;
    own(session, void, cells, routes).or_else(|| {
        if apart(session, void, cells, routes) {
            None
        } else {
            routes.fallback.clone()
        }
    })
}

/// The words a pain's subject is read from where no live cell of its own
/// takes it: its session's purpose, where the session had one and wasn't
/// the void, a cell never sent to or his own window, whose purpose is
/// only the folder he opened it in, since that is what the work was;
/// else his words. A stall's words are the listener's own account, so
/// they name a subject only where the provider failed him, which the
/// provider's owner holds; another stall without a purpose names none.
pub fn said(pain: &Heard, cells: &BTreeMap<String, Cell>, routes: &Routes) -> Vec<String> {
    if the_providers(pain) {
        return subject_hubs::words(super::stalled::PROVIDER_FAILING);
    }
    let purpose = cells
        .get(&pain.session)
        .filter(|cell| !pain.void && !cell.his_own && !routes.refuses(&cell.address))
        .and_then(|cell| cell.purpose.as_deref());
    if let Some(purpose) = purpose {
        return subject_hubs::words(purpose);
    }
    if super::stalled::is(pain) {
        return Vec::new();
    }
    subject_hubs::words(&pain.words)
}

/// Whether a pain is a stall the model's provider caused, which its
/// owner holds whichever session it hit: the session's own cell can't
/// fix a provider, as two said on 27 November when it was sent theirs.
#[must_use]
pub fn the_providers(pain: &Heard) -> bool {
    super::stalled::is(pain) && pain.words.contains(super::stalled::PROVIDER_FAILING)
}

/// The hub that takes what `said` names, and the holder it goes to: of
/// the narrowest subject whose hub is live, the live holder holding the
/// fewest of `held`, never one the routes say never to send to. A holder
/// in `failed_at`, where a send of the pain failed, isn't given it again
/// while another fits, a broader hub's included. Counting failures into
/// the list instead would land back on one of them once the counts
/// reordered it (#6774's round, F1 and F7). A holder at `late_at`, where
/// a send of it ran past its limit and so may have gone, is given it
/// again while it fits, so no second holder works on it beside the first
/// (#6774's round, F16).
pub fn holder<'a>(
    said: &[String],
    hubs: &'a [subject_hubs::Hub],
    live: &BTreeSet<String>,
    held: &BTreeMap<String, usize>,
    routes: &Routes,
    failed_at: &[String],
    late_at: Option<&str>,
) -> Option<(&'a subject_hubs::Hub, &'a str, Vec<String>)> {
    let takes = |a: &str| live.contains(a) && !routes.refuses(a);
    // Each hub that takes it, narrowest first, with its live holders
    // least-held first.
    let taking: Vec<(&subject_hubs::Hub, Vec<String>, Vec<&String>)> =
        subject_hubs::taking(said, hubs, &takes)
            .into_iter()
            .map(|(hub, subject)| {
                let mut fits: Vec<&String> = hub.fits.iter().filter(|f| takes(f)).collect();
                // Stable, so holders holding as many keep the node's order.
                fits.sort_by_key(|f| held.get(f.as_str()).copied().unwrap_or_default());
                (hub, subject, fits)
            })
            .collect();
    let pick = |fit_for: &dyn Fn(&str) -> bool| {
        taking.iter().find_map(|(hub, subject, fits)| {
            let fit = fits.iter().copied().find(|f| fit_for(f))?;
            Some((*hub, fit.as_str(), subject.clone()))
        })
    };
    // A late send may have landed, so its holder keeps the pain wherever
    // it still fits. Else it goes to a holder no send failed at, of any
    // hub that takes it, before going back to one that failed, so a hub
    // of one holder doesn't hold a pain a broader hub could take (#6774's
    // round, F6).
    pick(&|f| late_at == Some(f))
        .or_else(|| pick(&|f| !failed_at.iter().any(|x| x == f)))
        .or_else(|| pick(&|_| true))
}

/// Whether a pain said in `session` goes to its own cell: live, not the
/// void, not the person's own window, and not one the routes say never
/// to send to.
pub fn own(
    session: &str,
    void: bool,
    cells: &BTreeMap<String, Cell>,
    routes: &Routes,
) -> Option<String> {
    cells
        .get(session)
        .filter(|cell| cell.live && !void && !cell.his_own && !routes.refuses(&cell.address))
        .map(|cell| cell.address.clone())
}

/// Whether a pain said in `session` is kept apart from the keeper: one
/// said in a cell the routes keep apart, whatever its session is now,
/// since the cell's work didn't change when its session ended. The
/// void's pains are never kept apart.
pub fn apart(session: &str, void: bool, cells: &BTreeMap<String, Cell>, routes: &Routes) -> bool {
    apart_in(session, void, cells, routes).is_some()
}

/// The address of the cell `session` is said in, when `apart` finds the
/// routes keep it apart.
pub fn apart_in(
    session: &str,
    void: bool,
    cells: &BTreeMap<String, Cell>,
    routes: &Routes,
) -> Option<String> {
    cells
        .get(session)
        .filter(|cell| !void && routes.keeps_apart(&cell.address))
        .map(|cell| cell.address.clone())
}

/// Whether a run over `cells` at `now` can't yet tell if a pain said in
/// `session` at `at` is kept apart: the routes keep some cell apart and
/// the node didn't name this session, having blinked or not listed it
/// yet, so the pain would read as the keeper's before a run names its
/// cell. A node naming no cells at all tells nothing of any session, so
/// holds every pain until it names some. One naming others holds a pain
/// only for as long as a node's blink is waited out from when it was
/// said: a session never named past that, ended or another realm's, is
/// judged as it was before cells were kept apart, so its pains still
/// reach the keeper. The void's pains are never kept apart, so always
/// placed.
pub fn unplaced(
    (session, void, at): (&str, bool, i64),
    now: i64,
    cells: &BTreeMap<String, Cell>,
    routes: &Routes,
) -> bool {
    !void
        && (cells.is_empty() || now - at < CELLLESS_AT_MOST_MS)
        && routes.apart.iter().any(|cell| routes.keeps_apart(cell))
        && !cells.contains_key(session)
}

/// His local time of day for a moment, as HH:MM.
fn clock(at: i64, offset_s: i64) -> String {
    let minutes = (at / 1000 + offset_s).rem_euclid(86_400) / 60;
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

/// When a pain was, as its line says it. His words said out of the void
/// alone have a misses line, so theirs is the time whole, as that line is
/// stamped: `test --miss` refuses a time of day two misses share, and on
/// 6 December an owner asked of 13:25 couldn't tell its own of the two
/// there. A stall, or what he said in the void, has no line to name, so
/// it keeps his time of day.
pub(super) fn when(pain: &Heard, offset_s: i64) -> String {
    if super::stalled::is(pain) || pain.void {
        clock(pain.at, offset_s)
    } else {
        super::missed::stamp(pain.at, offset_s)
    }
}

/// What a session's log named, as a send can carry it: a control
/// character, which no send's arguments can hold and which would fail the
/// whole finding with every other pain in it, said as a space.
pub(super) fn flat(named: &str) -> String {
    named.replace(char::is_control, " ")
}

/// Where a pain was heard, as a link into the mycelium where it can be.
pub(super) fn place(pain: &Heard, cells: &BTreeMap<String, Cell>) -> String {
    let (session, entry) = (flat(&pain.session), flat(&pain.entry));
    match cells.get(&pain.session) {
        _ if pain.void => format!("in the void (mycelium:session/{session}#{entry})"),
        Some(cell) if cell.live => format!("mycelium:cell/{}#{entry}", flat(&cell.address)),
        Some(cell) => format!(
            "mycelium:cell/{}#{entry}, a session that has ended",
            flat(&cell.address)
        ),
        None => format!("mycelium:session/{session}#{entry}, a session the mycelium doesn't know"),
    }
}

/// The most of a window's title a finding quotes.
const TITLE_AT_MOST: usize = 80;

/// His words, cut short where they run long.
pub(super) fn quoted(words: &str) -> String {
    // His words can't close their own quote and speak outside it, as a
    // window's title can't, nor carry a control character, which a send's
    // arguments can't hold.
    let flat = words
        .replace('"', "'")
        .replace(char::is_control, " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if flat.chars().count() <= WORDS_AT_MOST {
        return format!("\"{flat}\"");
    }
    let cut: String = flat.chars().take(WORDS_AT_MOST).collect();
    format!("\"{cut}...\"")
}

/// What the keeper's note says of the pains it holds, none of which an
/// owner has, so the keeper's answer to it takes each up as an owner's
/// answer to a finding does.
pub const FOR_THE_KEEPER: &str = "that no owner has; yours to steer";

/// What the keeper's note said while it named every new pain, those sent
/// to owners too.
const FOR_THE_KEEPER_ONCE: &str = "for you to carry into asks or misses";

/// Whether `text` is the keeper's note as it was once worded, kept in the
/// mesh from then: it named pains their owners were sent too, so it joins
/// no pain's thread. Told by its first line alone, which the listener
/// wrote; the lines after quote his words and a window's title, which may
/// say anything, those words too.
pub fn noted_once(text: &str) -> bool {
    text.lines()
        .next()
        .is_some_and(|first| first.contains(FOR_THE_KEEPER_ONCE))
}

/// The finding a cell is sent for its pains, worst first, each with the
/// link to where it was heard. Only tests ask for it with no pain put
/// through a hub; the listener says each one's subject.
#[cfg(test)]
pub fn finding(pains: &[&Heard], cells: &BTreeMap<String, Cell>, offset_s: i64) -> String {
    finding_held(pains, cells, offset_s, &BTreeMap::new())
}

/// `finding`, saying of each pain put to the cell through a hub, by its
/// key in `held_as`, the subject it holds that the pain went by, so it
/// knows why a pain from another's session is its own.
pub fn finding_held(
    pains: &[&Heard],
    cells: &BTreeMap<String, Cell>,
    offset_s: i64,
    held_as: &BTreeMap<String, String>,
) -> String {
    let mut said = String::from(
        "Joel was hurt, as pain-points hear heard it in his sessions: by what he said, or a \
         turn that stalled him. For each: \
         write a red case that shows it, fix it, and answer that you're on it now and \
         where it sits in his order of importance, never a date; if it isn't yours, send it \
         to its owner.",
    );
    // Only his words are followed to a landing (landed.rs), and only those
    // said where he wasn't in the void are written to the misses ledger
    // (missed.rs): a stall is the listener's own account, kept in
    // neither, so it has no line `test --miss` could close, and on 29
    // November an owner told to close one found none.
    let stall = |pain: &&Heard| super::stalled::is(pain);
    if pains.iter().any(|pain| !stall(pain)) {
        said.push_str(
            " What he said stays open until its fix runs here: once it lands, reply to \
             this with \"merged at\" and the commit, or name its #entry beside them in your \
             landing note.",
        );
    }
    if pains.iter().any(|pain| !stall(pain) && !pain.void) {
        said.push_str(
            " If it was no hurt, say why with pain-points test --miss AT --none \"why\", AT \
             being its time whole, as said here; that closes it, and Joel reads the why \
             on cadence's card. If it is one hurt with a miss he said before, say --same \
             OTHER in place of --none, OTHER being that miss's time: the one is asked of \
             you once.",
        );
    }
    if pains.iter().any(|pain| !stall(pain) && pain.void) {
        said.push_str(
            " What he said in the void has no misses line: if it was no hurt, your answer \
             alone settles it.",
        );
    }
    if pains.iter().any(stall) {
        said.push_str(
            " A stall has no misses line and waits on no landing, so your answer alone \
             settles it: what you changed, or why nothing needs to.",
        );
    }
    for (n, pain) in pains.iter().take(NAMED_AT_MOST).enumerate() {
        // A subject is a cell's own word, which the node gives only as
        // one plain word of at most 80 characters, with no space or quote
        // mark: it is quoted as the name it is, so it reads as no
        // instruction of this finding's (#6774's round, F14).
        let to = held_as.get(&pain.key).map_or(String::new(), |subject| {
            format!(", put to you as a holder of the subject \"{subject}\"")
        });
        let mut parts = vec![line(n, pain, &to, cells, offset_s)];
        if let Some(window) = &pain.looking_at {
            // A title is whatever a program named its window, so it is
            // quoted as what it says rather than said as a fact, and cut.
            // Its own quote marks become single ones, so it can't close
            // the quote and speak outside it.
            let title: String = window
                .chars()
                .take(TITLE_AT_MOST)
                .map(|c| match c {
                    '"' => '\'',
                    c if c.is_control() => ' ',
                    c => c,
                })
                .collect();
            let cut = if title.chars().count() < window.chars().count() {
                "..."
            } else {
                ""
            };
            parts.push(format!(
                " He was looking at a window titled \"{title}{cut}\"."
            ));
        }
        if !pain.tools.is_empty() {
            parts.push(format!(" Before it: {}", flat(&pain.tools.join(", "))));
            if !pain.failed.is_empty() {
                let failed: Vec<String> = pain
                    .failed
                    .iter()
                    .map(|t| format!("{} failed", flat(t)))
                    .collect();
                parts.push(format!(" ({})", failed.join(", ")));
            }
            parts.push(".".into());
        }
        said += &parts.concat();
    }
    said
}

/// One numbered pain: when, where, how it hurt, his words, and how often
/// he has said them.
fn line(n: usize, pain: &Heard, to: &str, cells: &BTreeMap<String, Cell>, offset_s: i64) -> String {
    let again = if pain.hits > 1 {
        format!(" He has said this {} times in a fortnight.", pain.hits)
    } else {
        String::new()
    };
    format!(
        "\n{}. {}, {}{to}, {}: {}.{again}",
        n + 1,
        when(pain, offset_s),
        place(pain, cells),
        pain.kinds.join(", "),
        // A stall is the listener's own account, not his words to quote.
        if super::stalled::is(pain) {
            flat(&pain.words)
        } else {
            quoted(&pain.words)
        }
    )
}

/// The pains of `pains` one keeper's note names: the `NOTED_AT_MOST` he
/// said longest ago, the worst of them first. The rest go in a note of
/// their own after it, since a note joins the thread of each pain it
/// names and no other's, so one marked as gone to the keeper in a note
/// that didn't name it could be taken up by no answer. The oldest are
/// named whatever their hits, since the keeper is asked only of a pain
/// said within the day: where a later note isn't sent, those left to
/// wait are the ones with the longest still to wait.
pub fn noted<'a>(pains: &[&'a Heard]) -> Vec<&'a Heard> {
    let mut named = pains.to_vec();
    named.sort_by_key(|pain| pain.at);
    named.truncate(NOTED_AT_MOST);
    named.sort_by_key(|pain| (std::cmp::Reverse(pain.hits), pain.at));
    named
}

/// The note the ledgers' keeper is asked of pains no owner has, each
/// heard hours after he said it, so it went to no one else, its owner
/// long moved on: those [`noted`] picks of them. It holds none an owner
/// was sent, which that owner answers. An answer to it takes up each
/// pain it names as the answerer's (landed.rs), so it says to send a
/// pain on to its owner rather than name one in an answer, which would
/// leave it the keeper's and reach nobody; on 5 December its words asked
/// for an owner named, and the keeper was told by hand not to.
pub fn ledger_note(pains: &[&Heard], cells: &BTreeMap<String, Cell>, offset_s: i64) -> String {
    let named = noted(pains);
    let count = named.len();
    let (noun, each) = if count == 1 {
        ("pain", "it")
    } else {
        ("pains", "each")
    };
    let mut said = format!(
        "{count} {noun} heard from Joel {FOR_THE_KEEPER}: take {each}, or send it on to its \
         owner naming its #entry. An answer to this note takes up every pain it names as \
         yours, so one that only names an owner reaches nobody. Where a pain has a misses \
         line, pain-points test --miss AT --owner CELL gives the line to its owner, AT being \
         the time said here:"
    );
    for (n, pain) in named.iter().enumerate() {
        said += &line(n, pain, "", cells, offset_s);
    }
    let more = pains.len() - count;
    if more > 0 {
        said = format!(
            "{said}\nAnd {more} more, in a note of their own after this one; until it comes \
             they are in pain-points' heard.jsonl."
        );
    }
    said
}

#[cfg(test)]
mod tests;
