//! The stand-in cells: each a session's presence as a harness writes
//! one, sized as live ones are, owned by this process so the node reads
//! it as living, with the quest it works on and the groups it hears.
//!
//! One process holds them all. A node judges a session of its machine
//! by the process its presence names, so thousands of presences naming
//! this one are thousands of living sessions to it; each says it is
//! hosted, as the conversations of one pi host do. On a worker each
//! is a connection this process holds on the worker's socket, which
//! its node judges living for as long as it is open.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Instant;

use serde_json::{Value, json};

use crate::bounds::Measure;
use crate::day::{Day, Random};
use crate::home::{Home, REALM};
use crate::workers::{Hold, Said};

/// Cells to a repository, though a few hold far more.
const CELLS_A_REPOSITORY: usize = 30;

/// Cells to a named group a cell joined.
const CELLS_A_GROUP: usize = 50;

/// Cells to a quest that several share; half the cells share one.
const CELLS_A_QUEST: usize = 5;

/// How many subjects there are to be for, drawn so a few are common
/// and most are rare.
const SUBJECTS: usize = 2000;

/// The most messages a node holds in memory, so the most worth laying
/// for it to read as it starts (`src/state.rs`).
const MESSAGES_HELD: usize = 50_000;

/// How long a message stays at the top of the mesh's folder, in
/// milliseconds: how far back the messages laid there are stamped.
const AT_THE_TOP: usize = 6 * 60 * 60 * 1000;

/// One stand-in cell.
pub struct Cell {
    /// Its session's id, which its presence file is named for.
    pub session: String,
    /// The address it answers to.
    pub address: String,
    /// The groups it hears, as the node names them, its own address's
    /// first.
    pub groups: Vec<String>,
    /// Its presence, as last written.
    presence: Value,
}

/// A realm of stand-in cells, laid in a home or held on workers.
pub struct Realm {
    cells: Vec<Cell>,
    members: HashMap<String, u32>,
    ways: Ways,
    /// Whether a cell on a person's machine asks its watch for
    /// messages alone.
    alone: bool,
}

/// How a realm's cells are real to their node.
enum Ways {
    /// As a harness's on a person's machine: each a presence file in
    /// the mesh's folders at `mesh`, hearing by the node's socket at
    /// `socket`, and writing each message as a file.
    Files { mesh: PathBuf, socket: PathBuf },
    /// As a worker machine's: each a connection on its worker's
    /// socket, one of `sockets`, by which it says its presence and
    /// sends what it says. A cell whose worker runs on another part's
    /// machine has no socket here and no hold: that part holds it.
    Sockets {
        holds: Vec<Option<Hold>>,
        sockets: Vec<Option<PathBuf>>,
        said: Said,
    },
}

impl Realm {
    /// Lays `count` cells in `home`: each one's presence and quest, and
    /// the messages a node of this size would hold as it starts.
    pub fn laid(home: &Home, count: usize, day: &Day) -> io::Result<Self> {
        let mut random =
            Random::seeded(0x9e37_79b9_7f4a_7c15 ^ u64::try_from(count).unwrap_or(u64::MAX));
        let mesh = home.mesh();
        for folder in ["presence/.writing", "messages/.writing", "leases"] {
            fs::create_dir_all(mesh.join(folder))?;
        }
        fs::create_dir_all(home.scratch())?;
        let (cells, members) = cells(count, &mut random)?;
        for cell in &cells {
            put(&mesh.join("presence"), &cell.session, &cell.presence)?;
        }
        let realm = Self {
            cells,
            members,
            ways: Ways::Files {
                mesh: mesh.clone(),
                socket: home.socket(),
            },
            alone: false,
        };
        realm.quests_laid(&home.quests(), &mut random)?;
        realm.messages_laid(&mesh, day, &mut random)?;
        Ok(realm)
    }

    /// Holds `count` cells on the workers whose sockets are `sockets`,
    /// each machine as many as the next: every cell's connection
    /// opened and its presence said. No quest is laid and no message
    /// lies in a store. Where a machine has no socket here, as one of
    /// another part's has none, its cells are made and not held, and
    /// only the cells held here count as hearing a group.
    pub fn spread(sockets: Vec<Option<PathBuf>>, count: usize) -> io::Result<(Self, Measure)> {
        let mut random =
            Random::seeded(0x9e37_79b9_7f4a_7c15 ^ u64::try_from(count).unwrap_or(u64::MAX));
        let (cells, _) = cells(count, &mut random)?;
        let begun = Instant::now();
        let mut said = Said::default();
        let mut holds = Vec::with_capacity(count);
        let mut members: HashMap<String, u32> = HashMap::new();
        for (n, cell) in cells.iter().enumerate() {
            let Some(socket) = &sockets[n % sockets.len()] else {
                holds.push(None);
                continue;
            };
            let mut hold = Hold::opened(socket)?;
            said.presence(&mut hold, &cell.presence)?;
            holds.push(Some(hold));
            for group in &cell.groups {
                *members.entry(group.clone()).or_default() += 1;
            }
        }
        let took = Measure::said(
            "workers",
            "every cell's presence said and answered",
            begun.elapsed().as_secs_f64(),
            "s",
        );
        let realm = Self {
            cells,
            members,
            ways: Ways::Sockets {
                holds,
                sockets,
                said,
            },
            alone: false,
        };
        Ok((realm, took))
    }

    /// How many cells there are.
    pub fn len(&self) -> usize {
        self.cells.len()
    }

    /// Whether cell `n` is held here: every one is, but those of a
    /// realm run as parts whose worker is on another part's machine.
    pub fn here(&self, n: usize) -> bool {
        match &self.ways {
            Ways::Files { .. } => true,
            Ways::Sockets { holds, .. } => holds[n].is_some(),
        }
    }

    /// How many cells are held here.
    pub fn held_here(&self) -> usize {
        (0..self.len()).filter(|&n| self.here(n)).count()
    }

    /// Cell `n`.
    pub fn cell(&self, n: usize) -> &Cell {
        &self.cells[n]
    }

    /// Cell `n`'s address.
    pub fn address(&self, n: usize) -> String {
        self.cells[n].address.clone()
    }

    /// The network with the most cells: the repository most share.
    pub fn busiest() -> String {
        "repo.repository-0000".to_owned()
    }

    /// How many cells hear `group`, as the node names it.
    pub fn hearing(&self, group: &str) -> u32 {
        self.members.get(group).copied().unwrap_or(0)
    }

    /// Has each cell on a person's machine ask its watch for messages
    /// alone, as a session by itself does once its harness says the
    /// word, or for every session too, as each did before it.
    pub fn asks_alone(&mut self, alone: bool) {
        self.alone = alone;
    }

    /// Where cell `n`'s watch is asked, and the line that asks it: of
    /// every group on a person's machine, as a session there keeps,
    /// and of its own session's on a worker.
    pub fn watch(&self, n: usize, recent: usize) -> (PathBuf, String) {
        match &self.ways {
            Ways::Files { socket, .. } if self.alone => (
                socket.clone(),
                json!({"Watch": {"groups": ">", "recent": recent, "messages_only": true}})
                    .to_string(),
            ),
            Ways::Files { socket, .. } => (
                socket.clone(),
                json!({"Watch": {"groups": ">", "recent": recent}}).to_string(),
            ),
            // A cell not held here has no watch to ask, and no path.
            Ways::Sockets { sockets, .. } => (
                sockets[n % sockets.len()].clone().unwrap_or_default(),
                json!({"Watch": {
                    "session": self.cells[n].session, "groups": null, "recent": recent,
                }})
                .to_string(),
            ),
        }
    }

    /// Where a cell's feed of sessions is asked, and the line that
    /// asks it: a conversation a host holds on a person's machine
    /// keeps one beside its watch, and a worker's session has none.
    pub fn feed(&self) -> Option<(PathBuf, String)> {
        match &self.ways {
            Ways::Files { socket, .. } => {
                Some((socket.clone(), json!({"Watch": {"recent": 0}}).to_string()))
            }
            Ways::Sockets { .. } => None,
        }
    }

    /// Whether every cell's watch is sent every message, as on a
    /// person's machine, or only what is for its cell, as on a worker.
    pub fn hears_all(&self) -> bool {
        matches!(self.ways, Ways::Files { .. })
    }

    /// Whether cell `n` last said it was in a turn.
    pub fn busy(&self, n: usize) -> bool {
        self.cells[n].presence["busy"].as_bool().unwrap_or(false)
    }

    /// Writes cell `n`'s presence anew, as a session does when it
    /// starts or ends a turn. Of a cell held on another part's
    /// machine it only keeps what that part writes.
    pub fn changed(&mut self, n: usize, busy: bool) -> io::Result<()> {
        let now = format!("{:.3}", jiff::Timestamp::now());
        let cell = &mut self.cells[n];
        cell.presence["busy"] = json!(busy);
        cell.presence["state"] = json!(if busy { "busy" } else { "listening" });
        cell.presence["changed"] = json!(now);
        cell.presence["at"] = json!(now);
        match &mut self.ways {
            Ways::Files { mesh, .. } => put(&mesh.join("presence"), &cell.session, &cell.presence),
            Ways::Sockets { holds, said, .. } => match &mut holds[n] {
                Some(hold) => said.presence(hold, &cell.presence),
                None => Ok(()),
            },
        }
    }

    /// Sends the message `id`, whose file holds `body`, as cell `from`
    /// does: written into the mesh's folders on a person's machine,
    /// said to its node on a worker. A cell held on another part's
    /// machine sends nothing here.
    pub fn post(&mut self, from: usize, id: &str, body: &Value) -> io::Result<()> {
        match &mut self.ways {
            Ways::Files { mesh, .. } => put(&mesh.join("messages"), id, body),
            Ways::Sockets { holds, said, .. } => match &mut holds[from] {
                Some(hold) => said.send(hold, body),
                None => Ok(()),
            },
        }
    }

    /// What the workers' nodes answered these cells' words with, where
    /// they are on workers.
    pub fn measures(&mut self) -> Vec<Measure> {
        match &mut self.ways {
            Ways::Files { .. } => Vec::new(),
            Ways::Sockets { said, .. } => said.measures(),
        }
    }

    /// Lays each quest a cell works on: its record, as the quest
    /// workflow writes one.
    fn quests_laid(&self, quests: &Path, random: &mut Random) -> io::Result<()> {
        for cell in &self.cells {
            let Some(id) = cell.presence["quest"].as_str() else {
                continue;
            };
            let folder = quests.join(id);
            if folder.exists() {
                continue;
            }
            fs::create_dir_all(&folder)?;
            let record = format!(
                "---\nid: {id}\nrealm: {REALM}\nkind: quest\nparent: null\nstatus: active\n\
                 priority: active\nrank: 50\nstarted: 2026-11-14\nupdated: 2026-11-14\n\
                 aliases: []\nsessions: []\npurpose: {}\ndone-when: {}\nmission-by: cell\n\
                 mission-at: 2026-11-14T00:00:00.000Z\nmission-changes: 0\n---\n# {}\n\n\
                 ## Summary\n\n{}\n",
                words(random, 120),
                words(random, 90),
                words(random, 50),
                words(random, 1500),
            );
            fs::write(folder.join("README.md"), record)?;
        }
        Ok(())
    }

    /// Lays the messages a node of this size would find at the top of
    /// the mesh's folder as it starts, the day's rate over six hours,
    /// up to the most a node holds.
    fn messages_laid(&self, mesh: &Path, day: &Day, random: &mut Random) -> io::Result<()> {
        let count = day.at_the_top(self.len()).min(MESSAGES_HELD);
        let top = mesh.join("messages");
        let (now, pid) = (jiff::Timestamp::now(), std::process::id());
        for _ in 0..count {
            let from = random.below(self.len());
            let to = (from + 1 + random.below(self.len().max(2) - 1)) % self.len();
            let ago = i64::try_from(random.below(AT_THE_TOP)).unwrap_or(0);
            let at = now.as_millisecond() - ago;
            let stamp = jiff::Timestamp::from_millisecond(at).unwrap_or(now);
            let id = format!(
                "{at}-{}-{}-{:08x}",
                self.cells[from].address,
                pid,
                random.next() & 0xffff_ffff
            );
            let chars = day.text_chars(random);
            let body = json!({
                "v": 1,
                "id": id,
                "at": format!("{stamp:.3}"),
                "from": self.cells[from].address,
                "to": [format!("@{}", self.cells[to].address)],
                "intent": "fyi",
                "text": words(random, chars),
                "pid": pid,
                "hosted": true,
            });
            fs::write(top.join(format!("{id}.json")), body.to_string())?;
        }
        Ok(())
    }
}

/// `count` cells as they stand now, and how many of them hear each
/// group.
fn cells(count: usize, random: &mut Random) -> io::Result<(Vec<Cell>, HashMap<String, u32>)> {
    let owner = owner()?;
    let now = jiff::Timestamp::now();
    let mut members: HashMap<String, u32> = HashMap::new();
    let mut cells = Vec::with_capacity(count);
    for n in 0..count {
        let cell = cell(n, count, &owner, now, random);
        for group in &cell.groups {
            *members.entry(group.clone()).or_default() += 1;
        }
        cells.push(cell);
    }
    Ok((cells, members))
}

/// Writes `body` whole as `folder/name.json`: staged beside it and
/// renamed into place, as a harness writes every file of the mesh's.
fn put(folder: &Path, name: &str, body: &Value) -> io::Result<()> {
    let staged = folder
        .join(".writing")
        .join(format!("{name}.json.{}", std::process::id()));
    fs::write(&staged, body.to_string())?;
    fs::rename(staged, folder.join(format!("{name}.json")))
}

/// This process as a presence names its owner: what a node judges a
/// session of its machine living by.
fn owner() -> io::Result<Value> {
    let stat = fs::read_to_string("/proc/self/stat")?;
    let ticks: u64 = stat
        .rsplit_once(')')
        .and_then(|(_, after)| after.split_whitespace().nth(19))
        .and_then(|ticks| ticks.parse().ok())
        .ok_or_else(|| io::Error::other("this process's start can't be read from /proc"))?;
    let boot = fs::read_to_string("/proc/sys/kernel/random/boot_id")?;
    Ok(json!({
        "pid": std::process::id(),
        "startedAt": jiff::Timestamp::now().as_millisecond(),
        "bootId": boot.trim(),
        "startTicks": ticks,
    }))
}

/// The presence of cell `n`, one past a realm of `count` that comes
/// beside its cells: made as theirs are, in their quests and
/// repositories, with a session and an address of its own.
pub fn passing(n: usize, count: usize) -> io::Result<Value> {
    let mut random = Random::seeded(0x6a09_e667_f3bc_c908 ^ u64::try_from(n).unwrap_or(u64::MAX));
    let now = jiff::Timestamp::now();
    Ok(cell(n, count, &owner()?, now, &mut random).presence)
}

/// Cell `n` of `count`, as it stands at `now`.
fn cell(n: usize, count: usize, owner: &Value, now: jiff::Timestamp, random: &mut Random) -> Cell {
    // Each cell's low bits are its own, so each address is.
    let low = u32::try_from(n)
        .unwrap_or(u32::MAX)
        .wrapping_mul(0x9e37_79b1);
    let session = format!(
        "01a27d2c-e505-7{:03x}-8{:03x}-0000{low:08x}",
        (n >> 12) & 0xfff,
        n & 0xfff
    );
    let address = format!("{low:08X}");
    let quests = (count / 2 / CELLS_A_QUEST).max(1);
    let quest = if n.is_multiple_of(2) {
        short(n / 2 % quests, 'P')
    } else {
        short(n, 'Q')
    };
    let repositories = count.div_ceil(CELLS_A_REPOSITORY);
    let repository = if random.below(4) == 0 {
        random.below(repositories) % 3
    } else {
        random.below(repositories)
    };
    let mut groups = vec![
        format!("peer.{}", address.to_lowercase()),
        format!("quest.{}", quest.to_lowercase()),
        format!("repo.repository-{repository:04}"),
    ];
    let mut joined = Vec::new();
    if random.below(10) == 0 {
        let group = format!(
            "group-{:03}",
            random.below(count.div_ceil(CELLS_A_GROUP * 10))
        );
        joined.push(format!("#{group}"));
        groups.push(group);
    }
    let at = format!("{now:.3}");
    let quest_id = format!("QEST-20261114-{quest}");
    let mut holder = owner.clone();
    holder["session"] = json!(session);
    holder["host"] = json!("grown");
    let presence = json!({
        "session": session,
        "addresses": [address],
        "groups": [
            format!("#quest/{}", quest.to_lowercase()),
            format!("#repo/repository-{repository:04}"),
        ],
        "joined": joined,
        "worksOn": words(random, 280),
        "owns": [quest_id],
        "busy": false,
        "state": "listening",
        "changed": at,
        "cwd": format!("/home/kestrel/src/repository-{repository:04}"),
        "at": at,
        "quest": quest_id,
        "questInfo": {
            "id": quest_id, "short": quest, "status": "active", "title": words(random, 47),
        },
        "title": words(random, 54),
        "driven": false,
        "signsSince": at,
        "code": {"loaded": at, "runs": words(random, 66), "since": at},
        "usage": {"turns": {"last": {"at": at}}},
        "subjects": subjects(random),
        "mission": {
            "purpose": words(random, 195),
            "end": {"when": words(random, 129)},
            "by": "cell",
            "at": at,
            "changes": 0,
        },
        "strip": {
            "landed": {"at": at, "text": words(random, 86)},
            "now": {"at": at, "text": words(random, 83)},
            "waitingOn": {"at": at, "text": words(random, 45)},
        },
        "events": (0..5).map(|_| json!({
            "at": at, "kind": "pr", "title": words(random, 42), "where": words(random, 25),
        })).collect::<Vec<_>>(),
        "stepDetail": {"detail": words(random, 80), "kind": "tool", "name": "bash", "since": at},
        "trees": [{"branch": words(random, 39), "key": "one", "repo": words(random, 27)}],
        "owner": holder,
        "hosted": {"host": "grown", "conversation": session},
    });
    Cell {
        session,
        address,
        groups,
        presence,
    }
}

/// Six letters a quest is known by, the first `kind`.
fn short(n: usize, kind: char) -> String {
    const LETTERS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    let mut left = n;
    let mut short = String::from(kind);
    for _ in 0..5 {
        short.push(char::from(LETTERS[left % LETTERS.len()]));
        left /= LETTERS.len();
    }
    short
}

/// Three to eight subjects a cell is for, a few common and most rare,
/// as cells say them.
fn subjects(random: &mut Random) -> Vec<String> {
    let count = 3 + random.below(6);
    (0..count)
        .map(|_| {
            // Three draws multiplied fall mostly low, so low subjects
            // are held by many cells and high ones by few.
            let subject = random.below(SUBJECTS) * random.below(SUBJECTS) / SUBJECTS
                * random.below(SUBJECTS)
                / SUBJECTS;
            format!("subject{subject:04} of repository work")
        })
        .collect()
}

/// About `chars` characters of made-up words, as prose is long.
pub fn words(random: &mut Random, chars: usize) -> String {
    const SYLLABLES: [&str; 16] = [
        "ka", "to", "mi", "ren", "sol", "va", "ne", "dur", "pa", "li", "os", "tem", "ga", "ru",
        "fin", "ela",
    ];
    let mut text = String::with_capacity(chars + 8);
    while text.len() < chars {
        for _ in 0..=random.below(3) {
            text.push_str(SYLLABLES[random.below(SYLLABLES.len())]);
        }
        text.push(' ');
    }
    text.truncate(chars);
    text
}
