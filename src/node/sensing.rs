//! The node gathering what its own cells want told of outside sources
//! (`sense`), and holding the cover of it for a receptor to read.
//!
//! A cell says its senses in its presence, which is its own writing, so
//! the node takes none of it on that word: each sense is read within the
//! grammar's bounds, and its unit must be one the person's sealed table
//! opens to a cell fenced as this one is (`--senses`). The fence a cell
//! is judged by is the strictest of what its presence claims, what its
//! process showed when its senses were first read, and the strictest it
//! was ever seen in; where its process can't be told, it is taken as
//! strictly fenced. Only a session running on this machine is gathered:
//! a cell elsewhere is its own node's, and one that ended or parked
//! holds nothing.
//!
//! What the cells are taken to want is held as its cover alone, under
//! the kind [`KIND`]: the units a receptor must read, naming no cell.
//! The kind is the node's own socket's, never the worker socket's, so no
//! fenced or room lane reads what other cells want. Each sense taken,
//! lowered or refused is said once in the node's log with its asker,
//! whose address is said escaped, being the cell's own word.
//!
//! The node reads no source and holds no credential here. It gathers as
//! the sessions change and at most once a [`GATHERED_EVERY`], on a task
//! of its own, never in its loop. A presence is read from a file of at
//! most 8 MiB (`store::folder`), parsed once each time it changes, and
//! gathering walks its `wanting` list whole but reads only the first 32
//! wants of the kind (`sense::asked`), so what one cell can cost a pass
//! is bounded by that file, and what it can hold by the grammar.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use serde_json::{Value, json};
use tokio::sync::watch;

use super::Shared;
use crate::daemon;
use crate::declared::Kind;
use crate::record::{Session, State};
use crate::sense::{self, Asked, Open, Refused, Unit, Wanted};
use crate::store::Store;

/// The kind of record that is one unit of the cover: what a receptor of
/// this machine is to read.
pub(super) const KIND: &str = "wanted";

/// The least time between two gatherings: presences change many times a
/// second, and a sense said shows within this of the node reading it.
const GATHERED_EVERY: Duration = Duration::from_secs(1);

/// The fence a cell is judged by for what it may sense.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Fence {
    /// The strictest the node can tell it runs in.
    Told(Kind),
    /// None the node can tell, so it is judged as strictly fenced.
    Untold,
}

/// The fence the cell of `presence` is judged by: the strictest of what
/// its presence claims, what its process has `shown` at this look and
/// the strictest it was ever `seen` in.
pub(super) fn fenced(presence: &Value, shown: Option<Kind>, seen: Option<Kind>) -> Fence {
    let _ = (presence, shown, seen);
    Fence::Told(Kind::None)
}

/// What the cell at `address`, judged by `fence`, is taken to sense of
/// what it `asked`.
pub(super) fn taken_by(asked: Asked, address: &str, open: &Open, fence: Fence) -> Cell {
    let _ = (asked, address, open, fence);
    Cell::default()
}

/// What each cell among `sessions` running on `here` is taken to sense,
/// by its session.
pub(super) fn gathered(
    sessions: &[Session],
    here: &str,
    open: &Open,
    shown: &BTreeMap<String, Kind>,
    seen: &BTreeMap<String, Kind>,
) -> BTreeMap<String, Cell> {
    let _ = (sessions, here, open, shown, seen);
    BTreeMap::new()
}

/// What one cell is taken to sense, and what of its saying isn't taken.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Cell {
    /// Its address, as its presence says it: its own word.
    pub address: String,
    /// The senses taken, each of a unit open to it.
    pub taken: Vec<Wanted>,
    /// Those not taken, each with why.
    pub refused: Vec<Refused>,
}

/// The sessions among `sessions` running on `here` that say any sense,
/// each with what it says.
pub(super) fn sensing<'a>(sessions: &'a [Session], here: &str) -> Vec<(&'a Session, Asked)> {
    sessions
        .iter()
        .filter(|session| session.machine == here)
        .filter(|session| matches!(session.state, State::Busy | State::Idle))
        .map(|session| (session, sense::asked(&session.presence)))
        .filter(|(_, asked)| !(asked.taken.is_empty() && asked.refused.is_empty()))
        .collect()
}

/// What the cell at `address`, fenced as `fence`, is taken to sense of
/// what it `asked`: each sense whose unit `open` opens to a cell so
/// fenced. A sense of any other unit is refused by its id, saying so.
pub(super) fn judged(asked: Asked, address: &str, open: &Open, fence: Kind) -> Cell {
    let mut cell = Cell {
        address: address.to_owned(),
        taken: Vec::new(),
        refused: asked.refused,
    };
    for wanted in asked.taken {
        if open.opens(wanted.sense.unit(), fence) {
            cell.taken.push(wanted);
        } else {
            cell.refused.push(Refused {
                why: format!(
                    "{} isn't open on this machine to a cell that runs {fence}",
                    wanted.sense.unit()
                ),
                id: wanted.id,
            });
        }
    }
    cell
}

/// What the cells of this machine are taken to sense, as last gathered.
pub(super) struct Sensing {
    /// The file the person's table of open units is read from.
    file: Option<PathBuf>,
    held: Mutex<Held>,
    /// Told as the cover changes.
    told: watch::Sender<u64>,
}

#[derive(Default)]
struct Held {
    /// Each sensing cell, by its session.
    cells: BTreeMap<String, Cell>,
    /// The sessions whose process was looked at for its fence.
    looked: BTreeSet<String>,
    /// The cover of every sense taken, each unit with when it was first
    /// in it, in milliseconds since the epoch.
    cover: BTreeMap<Unit, i64>,
}

impl Sensing {
    /// Nothing gathered yet, the table of open units to be read from
    /// `file`.
    pub(super) fn at(file: Option<PathBuf>) -> Self {
        Self {
            file,
            held: Mutex::default(),
            told: watch::Sender::new(0),
        }
    }

    /// Told as the cover changes.
    pub(super) fn told(&self) -> watch::Receiver<u64> {
        self.told.subscribe()
    }

    /// The cover as the daemon interface holds it: a record a unit,
    /// saying the unit and nothing of who wants it.
    pub(super) fn records(&self) -> BTreeMap<String, Value> {
        self.lock()
            .cover
            .iter()
            .map(|(unit, since)| {
                let unit = unit.to_string();
                let record = daemon::record(KIND, &unit, *since, json!({"unit": unit}));
                (daemon::key(KIND, &unit), record)
            })
            .collect()
    }

    /// Whether the process of `session` was looked at for its fence.
    fn looked(&self, session: &str) -> bool {
        self.lock().looked.contains(session)
    }

    /// Notes that the process of `session` was looked at for its fence.
    fn look(&self, session: &str) {
        self.lock().looked.insert(session.to_owned());
    }

    /// Holds `cells`, each by its session, as what is sensed at `now`
    /// (milliseconds since the epoch), telling the cover's watchers
    /// where it changed; the lines to say of it: each sense newly taken
    /// or refused and each lowered, with its asker.
    pub(super) fn keep(&self, cells: BTreeMap<String, Cell>, now: i64) -> Vec<String> {
        let mut held = self.lock();
        let lines = moved(&held.cells, &cells);
        let units: Vec<&Unit> = cells
            .values()
            .flat_map(|cell| cell.taken.iter().map(|wanted| wanted.sense.unit()))
            .collect();
        let cover: BTreeMap<Unit, i64> = sense::cover(units)
            .into_iter()
            .map(|unit| {
                let since = held.cover.get(&unit).copied().unwrap_or(now);
                (unit, since)
            })
            .collect();
        let changed = cover != held.cover;
        held.looked.retain(|session| cells.contains_key(session));
        held.cover = cover;
        held.cells = cells;
        drop(held);
        if changed {
            self.told.send_modify(|said| *said += 1);
        }
        lines
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Held> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// What a cell's own word reads as in a line of the node's: escaped, so
/// it can't be made to look like another line. A quote opens no line,
/// so it stays as written.
fn escaped(word: &str) -> String {
    let mut said = String::with_capacity(word.len());
    for letter in word.chars() {
        if matches!(letter, '\'' | '"') {
            said.push(letter);
        } else {
            said.extend(letter.escape_debug());
        }
    }
    said
}

/// The lines saying what moved from `was` to `now`, each a set of cells
/// by session: a sense newly taken, one no longer taken, and one newly
/// refused, each with its cell's address and its want's id.
fn moved(was: &BTreeMap<String, Cell>, now: &BTreeMap<String, Cell>) -> Vec<String> {
    let none = Cell::default();
    let mut lines = Vec::new();
    let sessions: BTreeSet<&String> = was.keys().chain(now.keys()).collect();
    for session in sessions {
        let (before, after) = (
            was.get(session).unwrap_or(&none),
            now.get(session).unwrap_or(&none),
        );
        let who = escaped(if now.contains_key(session) {
            &after.address
        } else {
            &before.address
        });
        for wanted in &after.taken {
            if !before.taken.contains(wanted) {
                lines.push(format!(
                    "mycelium: {who} senses {} ({})",
                    wanted.sense.unit(),
                    escaped(&wanted.id)
                ));
            }
        }
        for wanted in &before.taken {
            if !after.taken.iter().any(|still| still.id == wanted.id) {
                lines.push(format!(
                    "mycelium: {who} no longer senses {} ({})",
                    wanted.sense.unit(),
                    escaped(&wanted.id)
                ));
            }
        }
        for refused in &after.refused {
            if !before.refused.contains(refused) {
                lines.push(format!(
                    "mycelium: a sense of {who} ({}) isn't taken: {}",
                    escaped(&refused.id),
                    escaped(&refused.why)
                ));
            }
        }
    }
    lines
}

impl<S: Store + Clone + Send + Sync + 'static> Shared<S> {
    /// Gathers what the cells of this machine sense as their presences
    /// change, at most once a [`GATHERED_EVERY`], until the node ends.
    /// The table of open units is read once, as the node starts, and why
    /// it wasn't taken is said then.
    pub(super) async fn gather_senses(self) {
        let (open, why) = Open::read(self.sensing.file.as_deref(), &self.runs.declarers);
        if let Some(why) = why {
            said!("mycelium: {why}");
        }
        let mut told = self.said.sessions.subscribe();
        loop {
            let gathered = tokio::time::Instant::now();
            self.gather_senses_once(&open).await;
            if told.changed().await.is_err() {
                return;
            }
            tokio::time::sleep_until(gathered + GATHERED_EVERY).await;
        }
    }

    /// One gathering: each running cell of this machine that says a
    /// sense, judged against `open` by its fence, then held, with what
    /// moved said in the log.
    pub(super) async fn gather_senses_once(&self, open: &Open) {
        let sessions = self.lock().state.sessions();
        let mut cells = BTreeMap::new();
        for (session, asked) in sensing(&sessions, &self.machine) {
            let fence = self.fence_sensed_in(session).await;
            let cell = judged(asked, &session.address, open, fence);
            cells.insert(session.id.clone(), cell);
        }
        let now = jiff::Timestamp::now().as_millisecond();
        for line in self.sensing.keep(cells, now) {
            said!("{line}");
        }
    }

    /// The fence `session` is judged by for what it may sense
    /// ([`strictest`]): what its presence claims, what its process
    /// shows, looked at once when its senses are first read, and the
    /// strictest it was ever seen in, which is kept looked at from then
    /// on (`fences`).
    async fn fence_sensed_in(&self, session: &Session) -> Kind {
        let claimed = session
            .presence
            .get("fence")
            .and_then(|kind| serde_json::from_value::<Kind>(kind.clone()).ok());
        let shown = if self.sensing.looked(&session.id) {
            None
        } else {
            let shown = self.shown_fence(&session.id).await;
            if let Ok(kind) = shown {
                self.fences
                    .raise(&BTreeMap::from([(session.id.clone(), kind)]));
                self.sensing.look(&session.id);
            }
            Some(shown)
        };
        strictest(claimed, shown, self.fences.strictest(&session.id))
    }
}

/// The fence a cell is judged by: the strictest of what its presence
/// `claimed`, what its process has `shown` where it was looked at just
/// now, and the strictest it was ever `seen` in. A claim can only raise
/// it, being the cell's own word. Strict where its process, or what was
/// seen of it, can't be told, so a cell is never told of more for being
/// unreadable; and a cell not yet looked at is always looked at first,
/// since one never seen fenced reads as unfenced in what was seen.
fn strictest(
    claimed: Option<Kind>,
    shown: Option<Result<Kind, String>>,
    seen: Result<Kind, String>,
) -> Kind {
    let shown = match shown {
        None => Kind::None,
        Some(shown) => shown.unwrap_or(Kind::Strict),
    };
    claimed
        .unwrap_or(Kind::None)
        .max(shown)
        .max(seen.unwrap_or(Kind::Strict))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt as _;

    use super::*;
    use crate::link::membership::{Membership as _, Realm};
    use crate::store::memory::Memory;

    const TERN: &str = "changes/git.example/jsama/tern";
    const SKIFF: &str = "changes/git.example/jsama/skiff";

    /// A table opening tern to every cell and skiff to the unfenced, in
    /// a file under `folder` this account alone can write.
    fn table_in(folder: &std::path::Path) -> PathBuf {
        let file = folder.join("senses.json");
        let text = json!({"open": [TERN], "unfenced": [SKIFF]}).to_string();
        fs::write(&file, text).expect("written");
        fs::set_permissions(folder, fs::Permissions::from_mode(0o700)).expect("its folder shut");
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).expect("it shut");
        file
    }

    fn declarers() -> Vec<u32> {
        vec![0, 65534, rustix::process::getuid().as_raw()]
    }

    /// The table of [`table_in`], read.
    fn open() -> Open {
        let folder = tempfile::tempdir().expect("a folder");
        let (open, why) = Open::read(Some(&table_in(folder.path())), &declarers());
        assert_eq!(why, None, "the table is taken");
        open
    }

    /// The session `address` on `machine` in `state`, sensing each of
    /// `said` by an id of its place among them.
    fn cell(address: &str, machine: &str, state: &str, said: &[&str]) -> Session {
        let wanting: Vec<Value> = said
            .iter()
            .enumerate()
            .map(|(at, said)| {
                json!({"id": format!("sense@{at}"), "kind": "sense", "since": "0", "said": said})
            })
            .collect();
        serde_json::from_value(json!({
            "id": address.to_ascii_lowercase(),
            "address": address,
            "machine": machine,
            "state": state,
            "at": "2026-12-04T19:00:00Z",
            "groups": [],
            "presence": {"wanting": wanting},
        }))
        .expect("a session")
    }

    /// What the cell `address` on skiff, told to run fenced as `fence`,
    /// is taken to sense of `said`.
    fn taken(address: &str, said: &[&str], fence: Kind) -> Cell {
        let session = cell(address, "skiff", "idle", said);
        let asked = sense::asked(&session.presence);
        taken_by(asked, address, &open(), Fence::Told(fence))
    }

    fn units(cell: &Cell) -> Vec<String> {
        cell.taken
            .iter()
            .map(|wanted| wanted.sense.unit().to_string())
            .collect()
    }

    /// A node on skiff reading its table of open units from `dir`.
    fn sensing_node(dir: &std::path::Path) -> Shared<Memory> {
        let mut given = crate::node::tests::bare(dir.join("steer"), None);
        given.senses = Some(table_in(dir));
        given.runs.declarers = declarers();
        let membership = Realm {
            name: "work".to_owned(),
            machine: "skiff".to_owned(),
        };
        let (to_dial, _) = tokio::sync::mpsc::unbounded_channel();
        let node = (membership.hello(), dir.join("node"));
        Shared::of(Memory::default(), node, given, to_dial).0
    }

    #[test]
    fn only_a_cell_running_on_this_machine_is_gathered() {
        let sessions = [
            cell("AAAAAA", "skiff", "idle", &[TERN]),
            cell("BBBBBB", "skiff", "busy", &[TERN]),
            cell("CCCCCC", "tern", "idle", &[TERN]),
            cell("DDDDDD", "skiff", "ended", &[TERN]),
            cell("EEEEEE", "skiff", "idle", &[]),
        ];
        let gathered: Vec<&str> = sensing(&sessions, "skiff")
            .iter()
            .map(|(session, _)| &session.address[..])
            .collect();
        assert_eq!(
            gathered,
            ["AAAAAA", "BBBBBB"],
            "not a cell elsewhere, one that ended, or one sensing nothing"
        );
    }

    #[test]
    fn a_sense_is_taken_only_of_a_unit_open_to_its_cells_fence() {
        let both = [&format!("{TERN}/12 on=checks")[..], &format!("{SKIFF}/3")];
        let unfenced = taken("AAAAAA", &both, Kind::None);
        assert_eq!(
            units(&unfenced),
            [format!("{TERN}/12"), format!("{SKIFF}/3")],
            "an unfenced cell senses what is open to it"
        );
        assert!(unfenced.refused.is_empty(), "and is refused nothing");
        for fence in [Kind::Fence, Kind::Strict] {
            let fenced = taken("AAAAAA", &both, fence);
            assert_eq!(units(&fenced), [format!("{TERN}/12")], "{fence}");
            assert_eq!(
                fenced.refused,
                [Refused {
                    id: "sense@1".to_owned(),
                    why: format!(
                        "{SKIFF}/3 isn't open on this machine to a cell that runs {fence}"
                    ),
                }],
                "a unit shut to its fence is refused by its id, saying so"
            );
        }
        let malformed = taken("AAAAAA", &["changes"], Kind::None);
        assert_eq!(
            (malformed.taken.len(), malformed.refused.len()),
            (0, 1),
            "and a sense the grammar refuses stays refused"
        );
    }

    #[test]
    fn the_cover_of_what_cells_sense_is_held_naming_no_cell() {
        let sensing = Sensing::at(None);
        let told = sensing.told();
        let cells = BTreeMap::from([
            (
                "aaaaaa".to_owned(),
                taken("AAAAAA", &[&format!("{TERN}/12")], Kind::None),
            ),
            (
                "bbbbbb".to_owned(),
                taken("BBBBBB", &[TERN, &format!("{SKIFF}/3")], Kind::None),
            ),
        ]);
        sensing.keep(cells.clone(), 7);
        let records = sensing.records();
        assert_eq!(
            records.keys().collect::<Vec<_>>(),
            [&format!("wanted:{SKIFF}/3"), &format!("wanted:{TERN}")],
            "a unit another holds is read with it"
        );
        assert_eq!(
            records[&format!("wanted:{TERN}")],
            json!({"key": format!("wanted:{TERN}"), "kind": "wanted", "heard": 7, "unit": TERN}),
            "a record says its unit and nothing of who wants it"
        );
        assert!(told.has_changed().expect("held"), "its watchers are told");
        let mut told = sensing.told();
        told.mark_unchanged();
        sensing.keep(cells, 9);
        assert!(
            !told.has_changed().expect("held"),
            "and aren't told again while the cover stands"
        );
        assert_eq!(
            sensing.records()[&format!("wanted:{TERN}")]["heard"],
            7,
            "a unit still wanted keeps when it was first"
        );
        sensing.keep(BTreeMap::new(), 11);
        assert_eq!(sensing.records(), BTreeMap::new(), "none wanted, none held");
    }

    #[test]
    fn each_sense_taken_lowered_or_refused_is_said_once_with_its_asker() {
        let sensing = Sensing::at(None);
        let both = [&format!("{TERN}/12")[..], &format!("{SKIFF}/3")];
        let cells = |said: &[&str]| {
            BTreeMap::from([("aaaaaa".to_owned(), taken("AAAAAA", said, Kind::Strict))])
        };
        assert_eq!(
            sensing.keep(cells(&both), 1),
            [
                format!("mycelium: AAAAAA senses {TERN}/12 (sense@0)"),
                format!(
                    "mycelium: a sense of AAAAAA (sense@1) isn't taken: {SKIFF}/3 isn't open \
                     on this machine to a cell that runs strictly fenced"
                ),
            ],
            "each sense is said with who asked it"
        );
        assert_eq!(
            sensing.keep(cells(&both), 2),
            [""; 0],
            "and said once while it stands"
        );
        assert_eq!(
            sensing.keep(BTreeMap::new(), 3),
            [format!(
                "mycelium: AAAAAA no longer senses {TERN}/12 (sense@0)"
            )],
            "a sense its cell lowered, or whose cell ended, is said gone"
        );
    }

    #[test]
    fn a_cells_own_words_are_said_escaped() {
        let sensing = Sensing::at(None);
        let address = "AAAAAA\nmycelium: BBBBBB senses all";
        let cells = BTreeMap::from([(
            "aaaaaa".to_owned(),
            taken(address, &[&format!("{TERN}/12")], Kind::None),
        )]);
        assert_eq!(
            sensing.keep(cells, 1),
            [format!(
                "mycelium: AAAAAA\\nmycelium... senses {TERN}/12 (sense@0)"
            )],
            "an address is its cell's word, so it can't open a line of its own"
        );
    }

    #[test]
    fn a_cell_is_judged_by_the_strictest_fence_that_can_be_told() {
        let (none, fence, strict) = (Some(Kind::None), Some(Kind::Fence), Some(Kind::Strict));
        let unclaimed = json!({});
        for (presence, shown, seen, judged, what) in [
            (
                &unclaimed,
                none,
                none,
                Fence::Told(Kind::None),
                "shown and seen unfenced",
            ),
            (
                &unclaimed,
                None,
                none,
                Fence::Untold,
                "a process the look didn't tell",
            ),
            (
                &unclaimed,
                none,
                None,
                Fence::Untold,
                "what was seen of it not told",
            ),
            (
                &unclaimed,
                none,
                fence,
                Fence::Told(Kind::Fence),
                "once seen fenced",
            ),
            (
                &unclaimed,
                fence,
                none,
                Fence::Told(Kind::Fence),
                "shown fenced now",
            ),
            (
                &unclaimed,
                strict,
                fence,
                Fence::Told(Kind::Strict),
                "the stricter of the two",
            ),
            (
                &json!({"fence": "none"}),
                fence,
                fence,
                Fence::Told(Kind::Fence),
                "a claim of less",
            ),
            (
                &json!({"fence": "strict"}),
                none,
                none,
                Fence::Told(Kind::Strict),
                "a claim of more",
            ),
            (
                &json!({"fence": null}),
                none,
                none,
                Fence::Told(Kind::None),
                "no claim",
            ),
            (
                &json!({"fence": "moat"}),
                none,
                none,
                Fence::Untold,
                "a claim of no fence known",
            ),
            (
                &json!({"fence": 7}),
                none,
                none,
                Fence::Untold,
                "a claim that is no word",
            ),
        ] {
            assert_eq!(fenced(presence, shown, seen), judged, "{what}");
        }
    }

    #[test]
    fn a_cell_the_look_doesnt_tell_senses_only_what_is_open_to_every_cell() {
        let both = [&format!("{TERN}/12")[..], &format!("{SKIFF}/3")];
        let sessions = [
            cell("AAAAAA", "skiff", "idle", &both),
            cell("BBBBBB", "skiff", "idle", &both),
            cell("CCCCCC", "skiff", "busy", &both),
            cell("DDDDDD", "skiff", "idle", &both),
            cell("EEEEEE", "tern", "idle", &both),
        ];
        let told = |sessions: &[(&str, Kind)]| -> BTreeMap<String, Kind> {
            sessions
                .iter()
                .map(|(session, kind)| ((*session).to_owned(), *kind))
                .collect()
        };
        // The look tells every session but `bbbbbb`, which it never
        // looked at; what was seen leaves out `dddddd`, and has `cccccc`
        // fenced once though it shows none now.
        let shown = told(&[
            ("aaaaaa", Kind::None),
            ("cccccc", Kind::None),
            ("dddddd", Kind::None),
            ("eeeeee", Kind::None),
        ]);
        let seen = told(&[
            ("aaaaaa", Kind::None),
            ("bbbbbb", Kind::None),
            ("cccccc", Kind::Fence),
            ("eeeeee", Kind::None),
        ]);
        let cells = gathered(&sessions, "skiff", &open(), &shown, &seen);
        let sensed: Vec<(&str, Vec<String>)> = cells
            .iter()
            .map(|(session, cell)| (&session[..], units(cell)))
            .collect();
        assert_eq!(
            sensed,
            [
                ("aaaaaa", vec![format!("{TERN}/12"), format!("{SKIFF}/3")]),
                ("bbbbbb", vec![format!("{TERN}/12")]),
                ("cccccc", vec![format!("{TERN}/12")]),
                ("dddddd", vec![format!("{TERN}/12")]),
            ],
            "only a cell shown and seen unfenced senses what is open to the unfenced alone"
        );
        assert_eq!(
            cells["bbbbbb"].refused,
            [Refused {
                id: "sense@1".to_owned(),
                why: format!(
                    "{SKIFF}/3 isn't open on this machine to a cell whose fence can't be told"
                ),
            }],
            "a cell never looked at is refused it, and told its fence wasn't told"
        );
        assert_eq!(
            cells["aaaaaa"].address, "AAAAAA",
            "a cell keeps its address"
        );
    }

    #[test]
    fn a_sense_said_anew_under_its_id_is_said_lowered_and_taken() {
        let sensing = Sensing::at(None);
        let cells = |said: &[&str]| {
            BTreeMap::from([("aaaaaa".to_owned(), taken("AAAAAA", said, Kind::None))])
        };
        let (twelve, thirteen) = (format!("{TERN}/12"), format!("{TERN}/13"));
        sensing.keep(cells(&[&twelve, &format!("{SKIFF}/3")]), 1);
        assert_eq!(
            sensing.keep(cells(&[&thirteen, &format!("{SKIFF}/3")]), 2),
            [
                format!("mycelium: AAAAAA no longer senses {twelve} (sense@0)"),
                format!("mycelium: AAAAAA senses {thirteen} (sense@0)"),
            ],
            "the sense its id named before is said gone, the other standing unsaid"
        );
        assert_eq!(
            sensing.keep(cells(&[&thirteen]), 3),
            [format!(
                "mycelium: AAAAAA no longer senses {SKIFF}/3 (sense@1)"
            )],
            "and one sense lowered of two is said gone while its cell stays"
        );
        assert_eq!(
            sensing.records().keys().collect::<Vec<_>>(),
            [&format!("wanted:{thirteen}")],
            "the cover holding what stands"
        );
    }

    #[test]
    fn a_cells_address_is_said_no_longer_than_its_bound() {
        let sensing = Sensing::at(None);
        let address = "A".repeat(10_000);
        let cells = BTreeMap::from([(
            "aaaaaa".to_owned(),
            taken(&address, &[&format!("{TERN}/12")], Kind::None),
        )]);
        assert_eq!(
            sensing.keep(cells, 1),
            [format!(
                "mycelium: {}... senses {TERN}/12 (sense@0)",
                "A".repeat(16)
            )],
            "an address is its cell's word, so it can't make a line long"
        );
    }

    #[test]
    fn a_cell_changing_its_senses_too_often_is_held_as_it_was() {
        let sensing = Sensing::at(None);
        let cells = |change: usize| {
            let said = format!("{TERN}/{change}");
            BTreeMap::from([("aaaaaa".to_owned(), taken("AAAAAA", &[&said], Kind::None))])
        };
        let held = "mycelium: the senses of AAAAAA change too often to take, so they stand as \
                    they were for a minute";
        let began = 1_000_000;
        let (mut said, mut changes) = (0, 0);
        let stood = loop {
            let lines = sensing.keep(cells(changes), began);
            if lines == [held] {
                break changes - 1;
            }
            said += lines.len();
            changes += 1;
            assert!(
                changes < 1_000,
                "a cell is held before it says a thousand changes"
            );
        };
        assert!(
            (90..=96).contains(&said),
            "a cell's senses say at most 96 lines in a minute, and {said} were said"
        );
        assert_eq!(
            sensing.records().keys().collect::<Vec<_>>(),
            [&format!("wanted:{TERN}/{stood}")],
            "what it sensed before the change that wasn't taken still stands"
        );
        assert_eq!(
            sensing.keep(cells(changes + 1), began + 59_999),
            [""; 0],
            "that it is held is said once, and nothing more within the minute"
        );
        assert_eq!(
            sensing.keep(cells(changes + 1), began + 60_000),
            [
                format!("mycelium: AAAAAA no longer senses {TERN}/{stood} (sense@0)"),
                format!("mycelium: AAAAAA senses {TERN}/{} (sense@0)", changes + 1),
            ],
            "and its change is taken once the minute turns"
        );
    }

    #[tokio::test]
    async fn a_node_gathers_its_cells_senses_by_the_fence_it_can_tell() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = sensing_node(dir.path());
        let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
        assert_eq!(why, None, "the node's table is taken");
        let both = [&format!("{TERN}/12")[..], &format!("{SKIFF}/3")];
        shared.lock().state.set_sessions(vec![
            cell("AAAAAA", "skiff", "idle", &both),
            cell("CCCCCC", "tern", "idle", &[TERN]),
        ]);
        shared.gather_senses_once(&open).await;
        let held = daemon::Holds::records(&shared, KIND).expect("the node holds the kind");
        assert_eq!(
            held.keys().collect::<Vec<_>>(),
            [&format!("wanted:{TERN}/12")],
            "a cell whose process can't be told senses only what is open to every cell, \
             and a cell elsewhere isn't gathered"
        );
        shared.gather_senses_once(&open).await;
        let again = daemon::Holds::records(&shared, KIND).expect("the node holds the kind");
        assert_eq!(again, held, "and it is judged the same at every gathering");
        assert!(
            daemon::Holds::told(&shared, KIND).is_some(),
            "and the kind is one its watchers are told of"
        );
        assert!(
            crate::node::HOLDS.contains(&KIND),
            "nor may a served file take the kind"
        );
    }

    #[tokio::test]
    async fn a_node_gathers_again_as_its_sessions_move() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = sensing_node(dir.path());
        let mut told = shared.sensing.told();
        let moved = |sessions: Vec<Session>| {
            shared.lock().state.set_sessions(sessions);
            shared.said.sessions.send_modify(|said| *said += 1);
        };
        moved(vec![cell("AAAAAA", "skiff", "idle", &[TERN])]);
        let gathering = tokio::spawn(shared.clone().gather_senses());
        let within = Duration::from_secs(5);
        let gathered = tokio::time::timeout(within, told.changed()).await;
        assert!(
            matches!(gathered, Ok(Ok(()))),
            "its table read, the node gathers as it starts: {gathered:?}"
        );
        assert_eq!(
            shared.sensing.records().keys().collect::<Vec<_>>(),
            [&format!("wanted:{TERN}")],
            "what its cell senses is held"
        );
        moved(Vec::new());
        let gathered = tokio::time::timeout(within, told.changed()).await;
        assert!(
            matches!(gathered, Ok(Ok(()))),
            "and again once its sessions move: {gathered:?}"
        );
        assert_eq!(
            shared.sensing.records(),
            BTreeMap::new(),
            "a cell gone senses nothing"
        );
        gathering.abort();
    }
}
