//! The stand-in cells: each a session's presence as a harness writes
//! one, sized as live ones are, owned by this process so the node reads
//! it as living, with the quest it works on and the groups it hears.
//!
//! One process holds them all. A node judges a session of its machine
//! by the process its presence names, so thousands of presences naming
//! this one are thousands of living sessions to it; each says it is
//! hosted, as the conversations of one pi host do.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::day::{Day, Random};
use crate::home::{Home, REALM};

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

/// A realm of stand-in cells, laid in a home.
pub struct Realm {
    cells: Vec<Cell>,
    members: HashMap<String, u32>,
    mesh: PathBuf,
    pid: u32,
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
        let owner = owner()?;
        let pid = std::process::id();
        let now = jiff::Timestamp::now();
        let mut members: HashMap<String, u32> = HashMap::new();
        let mut cells = Vec::with_capacity(count);
        for n in 0..count {
            let cell = cell(n, count, &owner, now, &mut random);
            for group in &cell.groups {
                *members.entry(group.clone()).or_default() += 1;
            }
            put(&mesh.join("presence"), &cell.session, &cell.presence)?;
            cells.push(cell);
        }
        let realm = Self {
            cells,
            members,
            mesh,
            pid,
        };
        realm.quests_laid(&home.quests(), &mut random)?;
        realm.messages_laid(day, now, &mut random)?;
        Ok(realm)
    }

    /// How many cells there are.
    pub fn len(&self) -> usize {
        self.cells.len()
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

    /// The mesh's folders these cells are laid in.
    pub fn mesh(&self) -> &Path {
        &self.mesh
    }

    /// The process that holds every cell.
    pub fn pid(&self) -> u32 {
        self.pid
    }

    /// Writes cell `n`'s presence anew, as a session does when it
    /// starts or ends a turn.
    pub fn changed(&mut self, n: usize, busy: bool) -> io::Result<()> {
        let now = format!("{:.3}", jiff::Timestamp::now());
        let cell = &mut self.cells[n];
        cell.presence["busy"] = json!(busy);
        cell.presence["state"] = json!(if busy { "busy" } else { "listening" });
        cell.presence["changed"] = json!(now);
        cell.presence["at"] = json!(now);
        put(&self.mesh.join("presence"), &cell.session, &cell.presence)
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
    fn messages_laid(
        &self,
        day: &Day,
        now: jiff::Timestamp,
        random: &mut Random,
    ) -> io::Result<()> {
        let count = day.at_the_top(self.len()).min(MESSAGES_HELD);
        let top = self.mesh.join("messages");
        for _ in 0..count {
            let from = random.below(self.len());
            let to = (from + 1 + random.below(self.len().max(2) - 1)) % self.len();
            let ago = i64::try_from(random.below(AT_THE_TOP)).unwrap_or(0);
            let at = now.as_millisecond() - ago;
            let stamp = jiff::Timestamp::from_millisecond(at).unwrap_or(now);
            let id = format!(
                "{at}-{}-{}-{:08x}",
                self.cells[from].address,
                self.pid,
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
                "pid": self.pid,
                "hosted": true,
            });
            fs::write(top.join(format!("{id}.json")), body.to_string())?;
        }
        Ok(())
    }
}

/// Writes `body` whole as `folder/name.json`: staged beside it and
/// renamed into place, as a harness writes every file of the mesh's.
pub fn put(folder: &Path, name: &str, body: &Value) -> io::Result<()> {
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
