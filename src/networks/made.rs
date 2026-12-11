//! How the mycelium is made from the node's records: each session's cell
//! as it is read, the networks its cells join, titled and nested as the
//! swarm's teams, quests and repositories say, the machines' own, and an
//! outside network for each source the receptors sense.

use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use serde::Deserialize as _;

use super::woven::{self, Woven};
use super::{
    ASKED_MOST, Builds, Cell, EventLine, Is, MACHINES, Mycelium, Network, Places, Shape, Share,
    Subjects, Tree, Usage, kept,
};
use crate::receptor::{self, Counts, Source};
use crate::swarm::{self, Standing};
use crate::wire::Maker;

impl Mycelium {
    /// The mycelium of `realm` that the node's `teams`, `sessions` and
    /// `machines` records make.
    #[must_use]
    pub fn of(realm: &str, teams: &[Value], sessions: &[Value], machines: &[Value]) -> Self {
        let mut read = Sessions::room_for(sessions.len() + machines.len());
        for session in sessions {
            read.add(session);
        }
        Self::made(realm, teams, read, machines)
    }

    /// The whole mycelium of `realm` that the node's `teams`, `sessions`,
    /// `machines`, `receptors` and `builders` records make, each session's
    /// made its cell as it comes and let go, so thousands are never all
    /// held at once. This is how `mycelium networks` makes what it draws
    /// and how the node makes its `network` and `cell` records, so the two
    /// never differ. A tree or files network named in `formed`, the
    /// node's `formed` records, stays while one cell holds its tree or
    /// shares its folder.
    #[must_use]
    pub fn of_records(
        realm: &str,
        teams: &[Value],
        sessions: impl IntoIterator<Item = Value>,
        machines: &[Value],
        receptors: &[Value],
        builders: &[Value],
        formed: &BTreeSet<String>,
    ) -> Self {
        let sessions = sessions.into_iter();
        // Room for every cell the records make, receptors' and builders'
        // too, since adding one to a full list copies all of it.
        let room = sessions.size_hint().0 + machines.len() + receptors.len() + builders.len();
        let mut read = Sessions::room_for(room);
        read.formed.clone_from(formed);
        for session in sessions {
            read.add(&session);
        }
        Self::whole(realm, teams, read, machines, receptors, builders)
    }

    /// The whole mycelium of `realm` that the node's records make, with
    /// what its sessions' records made as each was read: its sessions'
    /// and machines' cells, its receptors' and its builders'.
    fn whole(
        realm: &str,
        teams: &[Value],
        sessions: Sessions,
        machines: &[Value],
        receptors: &[Value],
        builders: &[Value],
    ) -> Self {
        Self::made(realm, teams, sessions, machines)
            .sensing(receptors)
            .with_builders(builders)
    }

    /// The same mycelium with the builders the node's `builders` records
    /// name beside its machines: cells of their own after the machines',
    /// and named in the machines' network as builders, never as its cells,
    /// since no session runs on one and no work is placed there.
    #[must_use]
    pub fn with_builders(mut self, builders: &[Value]) -> Self {
        let cells: Vec<Cell> = builders.iter().filter_map(builder_cell).collect();
        if cells.is_empty() {
            return self;
        }
        self.cells.reserve_exact(cells.len());
        if let Some(machines) = self
            .networks
            .iter_mut()
            .find(|each| each.shape == Shape::Machines)
        {
            machines.builders = cells.iter().map(|cell| cell.name.clone()).collect();
        }
        self.cells.extend(cells);
        self.places = Places::of(&self.networks, &self.cells);
        self
    }

    /// The same mycelium with a network of ties for each of `woven` that
    /// two of its cells are in, each named `ties.<name>` and titled by the
    /// project, else the repository, holding most of its cells, and its
    /// cells told they are in it. Each session `woven` names says that
    /// network's name as its `woven`, whether or not a network formed of
    /// it here: one whose other cells this mycelium holds none of is
    /// still woven there, as the node's `woven` record says. A session
    /// two of `woven` name, as two names that read alike in upper case
    /// may, is in the first to name it alone, so its `woven` and its
    /// networks never say two. A network of ties is who works with whom
    /// now, so it holds sessions only, each once, and its cells stay in
    /// the order the weaving put them, the most strongly tied first; its
    /// bridges are those among them. One whose name another network
    /// already has is left out, so a name always says one network.
    #[must_use]
    pub fn with_ties(mut self, woven: &[Woven]) -> Self {
        // What is held only while the ties are read goes before the
        // networks are put in order, so a realm of thousands holds no
        // more at once than its networks and cells.
        let Tied {
            formed,
            networks: mut tied,
            woven_of,
        } = self.tied(woven);
        for (cell, at) in self.cells.iter_mut().zip(woven_of) {
            let Some(at) = at else {
                cell.woven = None;
                continue;
            };
            cell.woven = Some(woven[at].name.as_str().into());
            if let Some(name) = &formed[at] {
                cell.networks.push(name.clone());
            }
        }
        if tied.is_empty() {
            return self;
        }
        tied.append(&mut self.networks);
        self.networks = ordered(tied);
        // The places from before go first, so two of them are never
        // held at once.
        self.places = Places::default();
        self.places = Places::of(&self.networks, &self.cells);
        self
    }

    /// What `woven` ties of this mycelium: the network each formed
    /// here, and where in `woven` each cell is named.
    fn tied(&self, woven: &[Woven]) -> Tied {
        // By name in upper case, as ties name their cells.
        let sessions: HashMap<String, &Cell> = self
            .cells
            .iter()
            .filter(|cell| cell.is == Is::Session)
            .map(|cell| (cell.name.to_ascii_uppercase(), cell))
            .collect();
        // Which of `woven` each session is in, by its name, and each of
        // `woven`'s sessions in the weaving's order.
        let mut woven_in: HashMap<&str, usize> = HashMap::new();
        let members: Vec<Vec<&Cell>> = woven
            .iter()
            .enumerate()
            .map(|(at, network)| {
                network
                    .cells
                    .iter()
                    .filter_map(|name| sessions.get(&name.to_ascii_uppercase()).copied())
                    .filter(|cell| match woven_in.entry(cell.name.as_str()) {
                        Entry::Vacant(free) => {
                            free.insert(at);
                            true
                        }
                        Entry::Occupied(_) => false,
                    })
                    .collect()
            })
            .collect();
        // Where each network held already is, by its name, the first of
        // a name where two share one.
        let mut placed: HashMap<&str, usize> = HashMap::new();
        for (place, network) in self.networks.iter().enumerate() {
            placed.entry(network.name.as_str()).or_insert(place);
        }
        let mut named: BTreeSet<String> = BTreeSet::new();
        // The name of the network each of `woven` formed here, by its
        // place in `woven`: none where fewer than two of its cells are
        // held or its name was taken.
        let formed: Vec<Option<String>> = woven
            .iter()
            .zip(&members)
            .map(|(network, cells)| {
                let name = format!("ties.{}", network.name);
                let free = !placed.contains_key(name.as_str()) && named.insert(name.clone());
                (cells.len() >= 2 && free).then_some(name)
            })
            .collect();
        let tied: Vec<Network> = woven
            .iter()
            .zip(&members)
            .zip(&formed)
            .filter_map(|((network, cells), name)| {
                let name = name.as_deref()?;
                let bridging: BTreeSet<&str> = network
                    .bridges
                    .iter()
                    .filter_map(|name| sessions.get(&name.to_ascii_uppercase()))
                    .map(|cell| cell.name.as_str())
                    .collect();
                Some(Network {
                    title: shared_title(&self.networks, &placed, cells),
                    bridges: cells
                        .iter()
                        .filter(|cell| bridging.contains(cell.name.as_str()))
                        .map(|cell| cell.name.clone())
                        .collect(),
                    ..network_of(name, Shape::Ties, cells)
                })
            })
            .collect();
        // Where in `woven` each cell is named, by its place among the
        // cells, so none is looked up by name twice. A machine or a
        // receptor is in none, though it be named as a session is.
        let woven_of: Vec<Option<usize>> = self
            .cells
            .iter()
            .map(|cell| {
                let named = woven_in.get(cell.name.as_str()).copied();
                named.filter(|_| cell.is == Is::Session)
            })
            .collect();
        Tied {
            formed,
            networks: tied,
            woven_of,
        }
    }

    /// The mycelium of `realm` that the node's `teams` and `machines`
    /// records make, with what its sessions' records made as each was read.
    fn made(realm: &str, teams: &[Value], sessions: Sessions, machines: &[Value]) -> Self {
        let Sessions {
            cells: mut sessions,
            quests,
            renamed,
            mut events,
            formed,
        } = sessions;
        events.sort_by(|one, other| other.at.cmp(&one.at).then(one.cell.cmp(&other.cell)));
        // A team under an address its orchestrator was renamed from is one
        // a node too old to fold them still says; its sessions are drawn in
        // the orchestrator's own.
        let teams: Vec<Value> = teams
            .iter()
            .filter(|team| !renamed.contains_key(&swarm::address(team).to_lowercase()))
            .cloned()
            .collect();
        let teams = teams.as_slice();
        // Renamed in place, and the few a cell joins kept once each, as
        // copying every name of thousands of cells took a good part of the
        // build.
        for cell in &mut sessions {
            if !renamed.is_empty() {
                for name in &mut cell.networks {
                    if let Some(own) = owned_network(name, &renamed) {
                        *name = own;
                    }
                }
            }
            let mut kept = 0;
            for at in 0..cell.networks.len() {
                if !cell.networks[..kept].contains(&cell.networks[at]) {
                    cell.networks.swap(kept, at);
                    kept += 1;
                }
            }
            cell.networks.truncate(kept);
        }
        sessions.sort_by(|one, other| one.since.cmp(&other.since).then(one.name.cmp(&other.name)));
        super::doubled::flag(&mut sessions);
        let mut networks = joined(teams, &sessions, &quests, &formed);
        networks.push(machines_network(machines, &sessions));
        let names: BTreeSet<&str> = networks.iter().map(|each| each.name.as_str()).collect();
        let leads = led(teams);
        for cell in &mut sessions {
            cell.networks.retain(|name| names.contains(name.as_str()));
            let formed = cell
                .trees
                .iter()
                .filter_map(Tree::network)
                .chain(cell.shares.iter().map(Share::network));
            for name in formed {
                if names.contains(name.as_str()) && !cell.networks.contains(&name) {
                    cell.networks.push(name);
                }
            }
            if let Some(led) = cell.id.as_deref().and_then(|id| leads.get(id)) {
                cell.leads.clone_from(led);
            }
        }
        let mut runs: HashMap<&str, usize> = HashMap::new();
        for machine in sessions.iter().filter_map(|cell| cell.machine.as_deref()) {
            *runs.entry(machine).or_default() += 1;
        }
        let machines: Vec<Cell> = machines
            .iter()
            .map(|one| machine_cell(one, &runs))
            .collect();
        // Extended in place, since collecting a chain would hold a second
        // copy of every cell while it is made, and in the room kept for
        // the machines while the sessions were read where it was.
        let mut cells = sessions;
        cells.reserve_exact(machines.len());
        cells.extend(machines);
        let networks = ordered(networks);
        Self {
            realm: realm.to_owned(),
            places: Places::of(&networks, &cells),
            networks,
            cells,
            events,
        }
    }

    /// This mycelium with the cells the node's `receptors` records make,
    /// each on the outside network of the source it senses. A record that
    /// names no source a receptor senses, or no machine, makes nothing.
    #[must_use]
    pub fn sensing(mut self, receptors: &[Value]) -> Self {
        let cells: Vec<Cell> = receptors.iter().filter_map(receptor_cell).collect();
        if cells.is_empty() {
            return self;
        }
        self.cells.reserve_exact(cells.len());
        let mut sensing: BTreeMap<&str, Vec<&Cell>> = BTreeMap::new();
        for cell in &cells {
            for name in &cell.networks {
                sensing.entry(name).or_default().push(cell);
            }
        }
        let outside = sensing.into_iter().map(|(name, cells)| {
            let mut network = network_of(name, Shape::Outside, &cells);
            network.title = cells.first().and_then(|cell| cell.title.clone());
            network
        });
        let mut networks = std::mem::take(&mut self.networks);
        networks.extend(outside);
        self.networks = ordered(networks);
        self.cells.extend(cells);
        self.places = Places::of(&self.networks, &self.cells);
        self
    }
}

/// A cell called `name` that is `is`, saying nothing more: what a
/// machine, a receptor or a builder fills in of its own.
fn bare(name: String, is: Is) -> Cell {
    Cell {
        kind: "cell",
        name,
        is,
        title: None,
        id: None,
        window: None,
        standing: None,
        doing: None,
        asks: None,
        asked: None,
        repo: None,
        subjects: Subjects::default(),
        usage: Usage::default(),
        leads: Vec::new(),
        machine: None,
        since: None,
        quest: None,
        doubles: None,
        started_by: None,
        started_by_from: None,
        made_by: None,
        asked_by: None,
        joined: None,
        unjoined_since: None,
        plan: None,
        cwd: None,
        state: None,
        busy: None,
        runs: None,
        counts: None,
        wanted: None,
        builds: None,
        trees: Vec::new(),
        shares: Vec::new(),
        networks: Vec::new(),
        woven: None,
        also: Box::default(),
    }
}

/// A receptor's record as a cell, named for its source and its machine,
/// or none for one naming no source a receptor senses, or no machine.
fn receptor_cell(record: &Value) -> Option<Cell> {
    let source = Source::of(record["source"].as_str()?)?;
    let machine = record["machine"].as_str()?.to_owned();
    // A record is what its receptor wrote, which nothing vouches for, so
    // only a time is drawn as its since and only a state's word as its
    // state: nothing else a field holds reaches the map. Its machine is
    // the node's own word, put there as the node serves it.
    let since = record["since"]
        .as_str()
        .and_then(|said| said.parse::<jiff::Timestamp>().ok())
        .map(|at| at.to_string());
    let state = serde_json::from_value::<receptor::State>(record["state"].clone())
        .ok()
        .and_then(|state| serde_json::to_value(state).ok())
        .and_then(|word| word.as_str().map(str::to_owned));
    let name = format!("{}@{machine}", source.name());
    Some(Cell {
        title: Some(source.title().to_owned()),
        machine: Some(machine),
        since,
        state,
        counts: serde_json::from_value::<Counts>(record["counts"].clone()).ok(),
        wanted: record["wanted"].as_u64(),
        networks: vec![source.network()],
        ..bare(name, Is::Receptor)
    })
}

/// Reads the mycelium from the node at `socket` in the daemon interface,
/// giving up on any read or write taking longer than `within`. A worker
/// socket speaks it for these kinds to a room's session its node lets
/// read the realm, and hangs up on one it doesn't.
///
/// # Errors
///
/// When no node answers, or it answers in a way it shouldn't, or holds no
/// teams, as a node too old for them doesn't.
pub fn read(socket: &Path, realm: &str, within: Duration) -> io::Result<Mycelium> {
    let asked = asks();
    let reading = swarm::asking(socket, within, &asked)?;
    // Teams, machines and receptors are few, but sessions are thousands,
    // so each is made its cell as it is read rather than all held first.
    let (mut teams, mut sessions, mut machines) = (Vec::new(), Sessions::default(), Vec::new());
    let (mut receptors, mut builders, mut tied) = (Vec::new(), Vec::new(), Vec::new());
    let answers = kept::answered(reading, WOVEN_ASKED, KEEPING, |id, record| match id {
        1 => teams.push(record),
        2 => sessions.add(&record),
        3 => machines.push(record),
        RECEPTORS_ASKED => receptors.push(record),
        BUILDERS_ASKED => builders.push(record),
        WOVEN_ASKED => tied.extend(woven::read(&record)),
        _ => {
            if let Some(name) = record["name"].as_str() {
                sessions.formed.insert(name.to_owned());
            }
        }
    })?;
    // A node too old to hold receptors, know builders, keep the networks
    // formed or weave its ties refuses their asks, and is read for the
    // rest; its mycelium senses nothing outside, is drawn without
    // builders, shows a tree only while two cells hold it, and holds no
    // network of ties.
    let optional = [RECEPTORS_ASKED, BUILDERS_ASKED, FORMED_ASKED, WOVEN_ASKED];
    if let Some(why) = answers
        .iter()
        .filter(|(id, _)| !optional.contains(*id))
        .find_map(|(_, answer)| answer["error"]["message"].as_str())
    {
        return Err(io::Error::other(format!(
            "the node can't say its networks ({why}); it may need updating"
        )));
    }
    Ok(Mycelium::whole(realm, &teams, sessions, &machines, &receptors, &builders).with_ties(&tied))
}

/// Reads the mycelium of this machine alone through the worker socket
/// at `socket`, as every session the node holds on a room may, one it
/// refuses the realm included, which can't open the node's own socket: the node's sessions on this machine and
/// the machine itself, with no teams, receptors, builders or ties.
///
/// # Errors
///
/// When no node answers there, or it refuses, as it does a process it
/// holds in no hold.
pub fn read_here(socket: &Path, realm: &str, within: Duration) -> io::Result<Mycelium> {
    read_roomed(socket, realm, within).map(|(here, _)| here)
}

/// How far the node lets a hold read through its worker socket.
#[derive(Debug, PartialEq, Eq)]
pub enum Reach {
    /// The realm whole, as [`read`] reads it there.
    Realm,
    /// This machine alone, and why, in the node's words; a node from
    /// before it said says nothing.
    Here(Option<String>),
}

/// The most bytes of a worker socket's answer to a read of its cells
/// that are read. It is this reader's bound alone: the node holds what
/// it answers to none, and a machine's cells come to far less.
const CELLS_AT_MOST: u64 = 16 << 20;

/// Why the worker socket at `socket` gave no line to read `within`
/// the time it had, from the `error` its read or its ask ended in,
/// which names neither the node nor the wait.
fn unanswered(socket: &Path, within: Duration, error: &io::Error) -> io::Error {
    let node = socket.display();
    match error.kind() {
        io::ErrorKind::InvalidData => io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "the node at {node} said more than {CELLS_AT_MOST} bytes in one line, so it \
                 was read no further"
            ),
        ),
        kind @ (io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => io::Error::new(
            kind,
            format!("the node at {node} didn't answer within {within:?}"),
        ),
        // The node's socket failing is never this command's output
        // failing, so it keeps no kind that reads as that.
        _ => io::Error::other(format!(
            "the node at {node} wasn't asked or didn't answer: {error}"
        )),
    }
}

/// Reads the mycelium of this machine alone through the worker socket
/// at `socket`, as [`read_here`] does, and how far the node says the
/// hold that asks reads: so one refused the realm is told from one whose
/// read of it failed. The ask is written whole within `within` and the
/// answer read whole within it, however often a little more comes,
/// and one of more than [`CELLS_AT_MOST`] bytes is refused. Reaching
/// the socket is held to no time.
///
/// # Errors
///
/// As [`read_here`], and when the node doesn't answer in time, says
/// too much or hangs up before its answer ends, each told as that.
pub fn read_roomed(socket: &Path, realm: &str, within: Duration) -> io::Result<(Mycelium, Reach)> {
    use crate::client::{line_within, written_within};
    let stream = std::os::unix::net::UnixStream::connect(socket).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("no node answers at {}: {error}", socket.display()),
        )
    })?;
    let mut reading = io::BufReader::new(&stream);
    let line = written_within(&stream, b"{\"Cells\":{}}\n", within)
        .and_then(|()| line_within(&stream, &mut reading, CELLS_AT_MOST, within))
        .map_err(|error| unanswered(socket, within, &error))?;
    // A node that went before its answer ended said nothing whole,
    // which is told apart from one that answered what can't be read.
    if !line.ends_with(b"\n") {
        let how = if line.is_empty() {
            "before it answered"
        } else {
            "part way through its answer"
        };
        let left = format!("the node at {} hung up {how}", socket.display());
        return Err(io::Error::new(io::ErrorKind::UnexpectedEof, left));
    }
    let answer: Value = serde_json::from_slice(&line).map_err(io::Error::other)?;
    if let Some(why) = answer["Err"].as_str() {
        return Err(io::Error::other(format!(
            "the node won't say this machine's cells: {why}"
        )));
    }
    let cells = &answer["Ok"]["Cells"];
    // The socket is told by whichever node started this process, so a
    // read asked of another realm would draw that node's cells under a
    // name they aren't of.
    let its = cells["realm"].as_str().unwrap_or("none it names");
    if its != realm {
        return Err(io::Error::other(format!(
            "the worker socket here is of the realm {its}, not {realm}"
        )));
    }
    let mut sessions = Sessions::default();
    for session in cells["sessions"].as_array().into_iter().flatten() {
        sessions.add(session);
    }
    let machines = cells["machines"].as_array().cloned().unwrap_or_default();
    let reach = if cells["whole"] == true {
        Reach::Realm
    } else {
        Reach::Here(cells["alone"].as_str().map(str::to_owned))
    };
    Ok((
        Mycelium::whole(realm, &[], sessions, &machines, &[], &[]),
        reach,
    ))
}

/// The most subjects a cell is held to declare, as the harness reads
/// them. Twelve cut off the areas a cell's merges led behind its title's
/// words. In a replay of 450 of the mesh's needs, 80 of them labelled
/// with the cell that owned them, the harness as it was found the owner
/// for 51. With 24 and the harness reading lib/core's areas three
/// folders deep, it found 62, and needs about the review tools went from
/// 16 of 32 to 26. The cap alone found 52. Depth alone was scored only
/// at four folders deep, which with 24 also finds 62, and held to 12 it
/// found 51.
pub const MOST_SUBJECTS: usize = 24;

/// The most characters one subject holds.
pub const SUBJECT_MOST: usize = 120;

/// What a cut [`asked_whole`] makes ends in, so it reads as cut.
const ASKED_CUT: &str = " [...]";

/// A want's whole question as a cell carries it: its lines and
/// paragraphs kept, each line or paragraph separator a line's end, a
/// carriage return gone, every other control character a space and each
/// mark turning text's direction gone, so it draws as lines of its own
/// and steers no terminal. Past [`ASKED_MOST`] characters it is cut,
/// ending in [`ASKED_CUT`]. None where nothing is left to read.
fn asked_whole(asked: &str) -> Option<String> {
    let kept: String = asked
        .chars()
        .filter(|each| *each != '\r' && !crate::forage::turns_direction(*each))
        .map(|each| match each {
            '\n' | '\u{2028}' | '\u{2029}' => '\n',
            each if each.is_control() => ' ',
            each => each,
        })
        .collect();
    let kept = kept.trim();
    if kept.is_empty() {
        return None;
    }
    if kept.chars().count() <= ASKED_MOST {
        return Some(kept.to_owned());
    }
    let room = ASKED_MOST - ASKED_CUT.chars().count();
    let cut: String = kept.chars().take(room).collect();
    Some(format!("{}{ASKED_CUT}", cut.trim_end()))
}

/// The first [`MOST_SUBJECTS`] subjects a presence declares, each a
/// string of at most [`SUBJECT_MOST`] characters with nothing a terminal
/// acts on and nothing that draws as nothing; any other entry is passed
/// over alone, so a cell's subjects never draw as more than plain words,
/// nor hide a character that would hub them apart. A repeat, one whose
/// [`subject_key`] matches an earlier one's, is passed over too, since
/// its hub is the first's: the cap counts the subjects a cell holds, not
/// the times it says them. Nothing composes a subject's characters
/// first, so an accent written as its own mark is a subject apart from
/// the same letter written whole, though both draw alike.
#[must_use]
pub fn subjects(declared: &Value) -> Vec<String> {
    declared
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::trim)
        .filter(|subject| {
            !subject.is_empty()
                && subject.chars().count() <= SUBJECT_MOST
                && !subject.chars().any(|each| {
                    each.is_control()
                        || crate::forage::turns_direction(each)
                        || crate::forage::unseen(each)
                        || matches!(each, '\u{2028}' | '\u{2029}')
                })
        })
        .filter({
            let mut said = std::collections::HashSet::new();
            move |subject| said.insert(subject_key(subject))
        })
        .take(MOST_SUBJECTS)
        .map(str::to_owned)
        .collect()
}

/// The key a subject is held by: its full lower case, so two cells saying
/// it in different cases hold one subject. The cap passes over a repeat
/// by it and the hubs key a subject by it, so the two can't fold apart.
#[must_use]
pub fn subject_key(subject: &str) -> String {
    subject.to_lowercase()
}

/// Which of the networks' asks is for the node's receptors.
const RECEPTORS_ASKED: u64 = 4;

/// Which of the networks' asks is for the node's builders.
const BUILDERS_ASKED: u64 = 5;

/// Which of the networks' asks is for the networks the node keeps
/// formed.
const FORMED_ASKED: u64 = 6;

/// Which of the networks' asks is for the networks the node's ties
/// weave: the last, so also how many there are.
const WOVEN_ASKED: u64 = 7;

/// The kind of the records of the networks a node keeps formed.
pub const FORMED: &str = "formed";

/// What the networks ask a node: its teams, sessions, machines,
/// receptors, builders, the networks it keeps formed and those its ties
/// weave, of only the fields read. A node sends only those, and an older
/// one, which sends every field whatever is asked, is read for only those
/// as it streams.
pub(super) fn asks() -> [Value; 7] {
    let fields = kept::paths(&kept::RECORD);
    let [teams, sessions, machines, receptors] = ["team", "session", "machine", receptor::KIND]
        .map(|kind| json!({"ask": "list", "kind": kind, "fields": fields}));
    let builders = json!({"ask": "list", "kind": "builder", "fields": BUILDER_FIELDS});
    let formed = json!({"ask": "list", "kind": FORMED, "fields": ["name"]});
    let woven = json!({"ask": "list", "kind": woven::KIND, "fields": kept::paths(&kept::WOVEN)});
    [
        teams, sessions, machines, receptors, builders, formed, woven,
    ]
}

/// What the networks keep of each record answering ask `id`.
pub(super) const KEEPING: kept::Keeping = kept::Keeping {
    by_ask: kept_for,
    early: &kept::EARLY,
};

/// What the ask numbered `id` keeps of each record it lists.
fn kept_for(id: u64) -> &'static kept::Kept {
    match id {
        WOVEN_ASKED => &kept::WOVEN,
        _ => &kept::RECORD,
    }
}

/// What the networks read of a builder's record.
const BUILDER_FIELDS: [&str; 7] = ["name", "state", "systems", "jobs", "lines", "lent", "said"];

/// A builder record as a cell, or none for one without a name.
fn builder_cell(builder: &Value) -> Option<Cell> {
    let name = builder["name"].as_str().filter(|name| !name.is_empty())?;
    let words = |field: &str| -> Vec<String> {
        builder[field]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect()
    };
    Some(Cell {
        title: Some("builder".to_owned()),
        state: builder["state"].as_str().map(str::to_owned),
        builds: Some(Box::new(Builds {
            systems: words("systems"),
            jobs: builder["jobs"].as_u64().unwrap_or_default(),
            lines: words("lines"),
            lent: builder["lent"].as_bool().unwrap_or_default(),
            said: builder["said"].as_str().map(str::to_owned),
        })),
        networks: vec![MACHINES.to_owned()],
        ..bare(name.to_owned(), Is::Builder)
    })
}

/// What a node's sessions make, read one by one: their cells, the titles
/// of the quests they work on, the addresses orchestrators were renamed
/// from, and what the cells drawn say they did.
#[derive(Default)]
struct Sessions {
    cells: Vec<Cell>,
    quests: BTreeMap<String, String>,
    renamed: BTreeMap<String, String>,
    events: Vec<EventLine>,
    /// The tree and files networks two cells formed, which one keeps.
    formed: BTreeSet<String>,
}

impl Sessions {
    /// None read yet, with room for `cells` cells. A cell is several
    /// hundred bytes, so ten thousand grown by doubling kept thousands
    /// of rooms spare, and held the list twice as each doubling copied it.
    fn room_for(cells: usize) -> Self {
        Self {
            cells: Vec::with_capacity(cells),
            ..Self::default()
        }
    }

    /// What `session` makes, added to what the sessions before it made.
    fn add(&mut self, session: &Value) {
        // Each quest's title by its short id in lower case, as the last
        // session working on it says.
        let quest = &session["presence"]["questInfo"];
        if let (Some(short), Some(title)) = (quest["short"].as_str(), quest["title"].as_str()) {
            self.quests.insert(short.to_lowercase(), title.to_owned());
        }
        renamed_by(session, &mut self.renamed);
        let Some(cell) = session_cell(session) else {
            return;
        };
        self.events.extend(events_of(session, &cell));
        self.cells.push(cell);
    }
}

/// The events a session record says, each a line of `cell`'s.
fn events_of<'a>(session: &'a Value, cell: &'a Cell) -> impl Iterator<Item = EventLine> + 'a {
    session["events"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(move |event| {
            let text = |field: &str| event[field].as_str().map(str::to_owned);
            Some(EventLine {
                kind: "event",
                cell: cell.name.clone(),
                session: cell.id.clone()?,
                at: text("at")?,
                what: text("kind")?,
                place: text("where")?,
                title: text("title")?,
            })
        })
}

/// The cell that started `session`, by its address, and where that was
/// read: the book of its machine's node, as its record says, else the
/// orchestrator its record names, each only where it is an address and
/// none the session goes by, in any case, as no cell starts itself. Only the book's is
/// a node's word; the orchestrator is the session's own. A starter is
/// said by the address it was named by, not followed through what it is
/// called since.
fn started_by(session: &Value) -> Option<(String, &'static str)> {
    let address = |field: &str| {
        session[field]
            .as_str()
            .filter(|said| crate::forage::is_address(said) && !goes_by(session, said))
            .map(str::to_owned)
    };
    address("started_by")
        .map(|by| (by, "book"))
        .or_else(|| address("orchestrated_by").map(|by| (by, "presence")))
}

/// Whether `session` goes by `said`, in any case: its address, or one
/// more its presence names.
fn goes_by(session: &Value, said: &str) -> bool {
    let own = session["address"].as_str();
    let also = session["presence"]["addresses"].as_array();
    own.is_some_and(|own| own.eq_ignore_ascii_case(said))
        || also.is_some_and(|all| {
            all.iter()
                .filter_map(Value::as_str)
                .any(|one| one.eq_ignore_ascii_case(said))
        })
}

/// Who asked for `session`'s cell, as its record names them: a cell by
/// an address none the session goes by, as no cell asks for itself, or
/// the person. A cell's address is said upper-cased, as a tie says
/// one and as every harness writes one; a cell's own name and its
/// `started_by` are said as written, so a reader compares the three
/// without regard to case. It is not followed through what else that
/// cell is called, which only that cell's session says. What the
/// record says that reads as no maker is none, so a later build's
/// shape costs the cell this word alone. It is read
/// out of a value already made, which keeps the last of a key said
/// twice: the record is a node's own writing, from a session it read
/// key by key, and a node writes no key twice.
fn made_by(session: &Value) -> Option<Box<Maker>> {
    said_as_a_maker(session, "made_by")
}

/// Who the node that counted `session`'s start found asking it, as
/// its record names them, read and said as [`made_by`] is: a cell by
/// an address none the session goes by, upper-cased, or the person.
/// It is that node's reading, where a maker is the asker's own word,
/// so a cell says it beside its maker and never in its place.
fn asked_by(session: &Value) -> Option<Box<Maker>> {
    said_as_a_maker(session, "asked_by")
}

/// What `session`'s record says under `word` in a maker's shape, as
/// [`made_by`] tells.
fn said_as_a_maker(session: &Value, word: &str) -> Option<Box<Maker>> {
    let maker = Maker::or_none(&session[word]).ok().flatten()?;
    match maker {
        Maker::Cell(address) if goes_by(session, &address) => None,
        Maker::Cell(address) => Some(Box::new(Maker::Cell(address.to_ascii_uppercase()))),
        Maker::Person => Some(Box::new(Maker::Person)),
    }
}

/// A session record as a cell, or none for one that has ended.
fn session_cell(session: &Value) -> Option<Cell> {
    let standing = Standing::of_cell(session)?;
    let text = |field: &str| session[field].as_str().map(str::to_owned);
    // A tree saying no repository, or neither branch nor commit, is passed
    // over, as nothing could name the network it shares.
    let mut trees: Vec<Tree> = session["presence"]["trees"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|tree| Tree::deserialize(tree).ok())
        .filter(|tree| tree.network().is_some())
        .collect();
    // Held for each of ten thousand cells, so no room is kept spare.
    trees.shrink_to_fit();
    // The networks of the trees it shares are added once they are known,
    // since most trees are one cell's own and naming each costs room.
    let networks = session["groups"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        // A tree's network is made only of the trees its cells hold, and a
        // folder's of the folders they share, so a group named as either
        // is passed over: a tree's by its shape, and a folder's as one
        // holding a colon, which a folder's key does and no mesh group
        // can (`group::check`).
        .filter(|group| {
            !group.contains(':')
                && Shape::of_group(group).is_some_and(|shape| !matches!(shape, Shape::Tree))
        })
        .map(str::to_owned)
        .collect();
    let title = swarm::title(session).to_owned();
    let started_by = started_by(session);
    // What its record says its holder counts, where that is a number a
    // holder could count: anything else is not known.
    let joined = (session["joined"].as_u64()).and_then(|joined| u32::try_from(joined).ok());
    Some(Cell {
        kind: "cell",
        name: text("address")?,
        is: Is::Session,
        id: text("id"),
        also: also(session),
        window: text("title").filter(|window| *window != title),
        title: Some(title),
        standing: Some(standing.counted()),
        doing: standing.doing(session).map(Box::from),
        asks: session["wants"]["said"].as_str().map(str::to_owned),
        asked: session["wants"]["asked"].as_str().and_then(asked_whole),
        repo: session["presence"]["repo"].as_str().map(Box::from),
        subjects: Subjects::kept(subjects(&session["presence"]["subjects"])),
        usage: Usage::of(session),
        leads: Vec::new(),
        machine: text("machine"),
        // A record cut for a lane reading another's says when it began
        // in place of its id (`node::worker::cells`); a record with an
        // id says its start by it alone, as `since` on a whole record
        // moves with every change of state.
        since: match session["id"].as_str() {
            Some(id) => begun(id),
            None => text("since"),
        },
        quest: text("quest"),
        doubles: None,
        started_by_from: started_by.as_ref().map(|(_, from)| *from),
        started_by: started_by.map(|(by, _)| by),
        made_by: made_by(session),
        asked_by: asked_by(session),
        joined,
        unjoined_since: (session["unjoined_since"].as_str())
            .filter(|_| joined == Some(0))
            .map(Box::from),
        plan: session
            .get("doing")
            .filter(|doing| doing.is_object())
            .cloned(),
        cwd: session["presence"]["cwd"].as_str().map(Box::from),
        state: None,
        busy: None,
        runs: None,
        counts: None,
        wanted: None,
        builds: None,
        trees,
        shares: super::shares_of(&session["presence"]),
        networks,
        woven: None,
    })
}

/// The most addresses a cell keeps of those its session says beside
/// its own, so a presence can't make its cell weigh on its reader:
/// the last said, since a session says its older addresses first. In
/// the owner's realm on 11 December 2026 one session of 129 said
/// more, 106.
const ALSO_MOST: usize = 64;

/// Each address `session`'s presence says it goes by beside its own
/// and the end of its id, which a cell is found by without them:
/// each that could be an address ([`crate::forage::is_address`]), a
/// presence being its session's own text, and at most [`ALSO_MOST`].
fn also(session: &Value) -> Box<[Box<str>]> {
    let own = session["address"].as_str();
    let ends = session["id"].as_str().map(crate::record::own_address);
    let ends = ends.as_deref();
    let said: Vec<&str> = (session["presence"]["addresses"].as_array())
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|other| crate::forage::is_address(other) && Some(*other) != own)
        .filter(|other| !ends.is_some_and(|ends| ends.eq_ignore_ascii_case(other)))
        .collect();
    let older = said.len().saturating_sub(ALSO_MOST);
    said.iter().skip(older).map(|one| Box::from(*one)).collect()
}

/// The networks each session leads, by its id, as each team names its
/// lead.
fn led(teams: &[Value]) -> BTreeMap<String, Vec<String>> {
    let mut leads: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for team in teams {
        if let Some(lead) = team["lead"].as_str() {
            let network = format!("orchestration.{}", swarm::address(team).to_lowercase());
            leads.entry(lead.to_owned()).or_default().push(network);
        }
    }
    leads
}

/// When the session of `id`, a UUID version 7, began: the milliseconds
/// since the epoch its first 48 bits hold.
pub(crate) fn begun(id: &str) -> Option<String> {
    let hex: String = id.chars().filter(|c| *c != '-').take(12).collect();
    let millis = i64::from_str_radix(&hex, 16).ok()?;
    let at = jiff::Timestamp::from_millisecond(millis).ok()?;
    Some(at.to_string())
}

/// A machine record as a cell, with how many sessions it `runs` by name.
fn machine_cell(machine: &Value, runs: &HashMap<&str, usize>) -> Cell {
    let name = machine["name"].as_str().unwrap_or_default().to_owned();
    let runs = runs.get(name.as_str()).copied().unwrap_or_default();
    Cell {
        title: machine["model_name"].as_str().map(str::to_owned),
        state: machine["state"].as_str().map(str::to_owned),
        busy: machine["room"]["pressure"]["cpu"].as_f64(),
        runs: Some(runs),
        networks: vec![MACHINES.to_owned()],
        ..bare(name, Is::Machine)
    }
}

/// How many of `cells` stand as each, by the word each is counted by.
fn counted<'a>(cells: impl Iterator<Item = &'a Cell>) -> BTreeMap<&'static str, u64> {
    let mut counts: BTreeMap<&'static str, u64> = Standing::CELLS
        .into_iter()
        .map(|each| (each.counted(), 0))
        .collect();
    for standing in cells.filter_map(|cell| cell.standing) {
        *counts.entry(standing).or_default() += 1;
    }
    counts
}

/// A network named `name`, of `shape`, holding `cells`.
fn network_of(name: &str, shape: Shape, cells: &[&Cell]) -> Network {
    let machines: BTreeSet<&str> = cells
        .iter()
        .filter_map(|cell| cell.machine.as_deref())
        .collect();
    let short = match shape {
        Shape::Group => name.replace('.', "/"),
        // A network of ties is found by its name alone, so that is what
        // every place it is drawn gives to find it by.
        Shape::Ties => name.to_owned(),
        _ => name.rsplit('.').next().unwrap_or(name).to_owned(),
    };
    Network {
        kind: "network",
        name: name.to_owned(),
        shape,
        short,
        title: None,
        glyph: None,
        within: None,
        cells: cells.iter().map(|cell| cell.name.clone()).collect(),
        machines: machines.into_iter().map(str::to_owned).collect(),
        builders: Vec::new(),
        bridges: Vec::new(),
        counts: counted(cells.iter().copied()),
    }
}

/// What a weaving's networks tie of a mycelium.
struct Tied {
    /// The name of the network each of the woven formed, by its place
    /// among them: none where fewer than two of its cells are held or
    /// its name was taken.
    formed: Vec<Option<String>>,
    /// The networks formed, in the weaving's order.
    networks: Vec<Network>,
    /// Where among the woven each session is named, by its place among
    /// the cells: none for a cell that is no session.
    woven_of: Vec<Option<usize>>,
}

/// What most of `cells` share, as the title, else the short name, of the
/// project among `networks` holding most of them, or where none holds
/// half, the repository holding most; or where neither does, the project
/// holding most of them while it holds two. None where nothing is shared.
/// `placed` says where each of `networks` is by its name, so only the
/// networks these cells name are counted, however many there are.
fn shared_title(
    networks: &[Network],
    placed: &HashMap<&str, usize>,
    cells: &[&Cell],
) -> Option<String> {
    // How many of `cells` each network holds, by its place, in the order
    // networks are made in.
    let mut held: BTreeMap<usize, usize> = BTreeMap::new();
    for cell in cells {
        // A cell names each of its networks once, as they were made.
        for name in &cell.networks {
            if let Some(place) = placed.get(name.as_str()) {
                *held.entry(*place).or_default() += 1;
            }
        }
    }
    let holding = |shape: Shape| {
        held.iter()
            .map(|(place, held)| (*held, &networks[*place]))
            .filter(|(_, network)| network.shape == shape)
            // The first of those holding as many, so the order networks
            // are made in decides, never the order of a map.
            .fold(None, |most: Option<(usize, &Network)>, each| match most {
                Some(most) if most.0 >= each.0 => Some(most),
                _ => Some(each),
            })
    };
    let said = |network: &Network| {
        network
            .title
            .clone()
            .unwrap_or_else(|| network.short.clone())
    };
    let project = holding(Shape::Project);
    let half = |held: usize| held * 2 >= cells.len();
    if let Some((_, network)) = project.filter(|(held, _)| half(*held)) {
        return Some(said(network));
    }
    if let Some((_, network)) = holding(Shape::Repository).filter(|(held, _)| half(*held)) {
        return Some(said(network));
    }
    project
        .filter(|(held, _)| *held >= 2)
        .map(|(_, network)| said(network))
}

/// The networks `sessions` joined, each team of the swarm's one among
/// them, with or without a cell, and a project's, a repository's or a
/// tree's only where two cells share it: one cell's own is no network,
/// but for a tree's in `formed`, which two cells shared before.
fn joined(
    teams: &[Value],
    sessions: &[Cell],
    quests: &BTreeMap<String, String>,
    formed: &BTreeSet<String>,
) -> Vec<Network> {
    let mut holding: BTreeMap<&str, Vec<&Cell>> = BTreeMap::new();
    for cell in sessions {
        for name in &cell.networks {
            holding.entry(name).or_default().push(cell);
        }
    }
    let orchestrated =
        |team: &Value| format!("orchestration.{}", swarm::address(team).to_lowercase());
    let team_names: Vec<String> = teams.iter().map(orchestrated).collect();
    for name in &team_names {
        holding.entry(name).or_default();
    }
    let mut networks: Vec<Network> = holding
        .iter()
        .filter_map(|(name, cells)| {
            let shape = Shape::of_group(name)?;
            let shared = !matches!(shape, Shape::Project | Shape::Repository | Shape::Tree)
                || cells.len() > 1;
            shared.then(|| network_of(name, shape, cells))
        })
        .collect();
    titled_by_teams(&mut networks, teams, sessions, quests);
    titled_by_quests(&mut networks, quests);
    titled_by_repos(&mut networks, sessions);
    networks.extend(shared_trees(sessions, formed));
    networks.extend(shared_files(sessions, formed));
    networks
}

/// The networks of the folders two cells or more of `sessions` share,
/// each known by its key, as each machine keeps its own copy, and titled
/// by what most of its cells say it is for, or untitled where no one
/// thing is said most, so no one cell names a folder the rest call
/// otherwise, by its order or anything else it says. One of
/// `formed`, which two cells shared before, stays a network while one
/// cell shares it.
fn shared_files(sessions: &[Cell], formed: &BTreeSet<String>) -> Vec<Network> {
    let mut sharing: BTreeMap<&str, Vec<(&Cell, &Share)>> = BTreeMap::new();
    for cell in sessions {
        for share in &cell.shares {
            sharing.entry(&share.key).or_default().push((cell, share));
        }
    }
    sharing
        .into_values()
        .filter_map(|shared| {
            let (_, first) = shared.first()?;
            let name = first.network();
            let cells: Vec<&Cell> = shared.iter().map(|(cell, _)| *cell).collect();
            (cells.len() > 1 || formed.contains(&name)).then(|| Network {
                // A cell saying nothing it is for has no say in its title.
                title: most_said(
                    shared
                        .iter()
                        .map(|(_, share)| share.about.as_str())
                        .filter(|about| !about.is_empty()),
                ),
                ..network_of(&name, Shape::Files, &cells)
            })
        })
        .collect()
}

/// What more of `said` says than says anything else, or none where two
/// things are said as often.
fn most_said<'a>(said: impl Iterator<Item = &'a str>) -> Option<String> {
    let mut counted: BTreeMap<&str, usize> = BTreeMap::new();
    for each in said {
        *counted.entry(each).or_default() += 1;
    }
    let mut most: Vec<(&str, usize)> = counted.into_iter().collect();
    most.sort_unstable_by_key(|(_, times)| std::cmp::Reverse(*times));
    match most.as_slice() {
        [(each, _)] => Some((*each).to_owned()),
        [(each, times), (_, next), ..] if times > next => Some((*each).to_owned()),
        _ => None,
    }
}

/// The networks of the trees two cells or more of `sessions` hold, each
/// short named as its tree says, such as `oars@jsama/tides`, since a
/// repository's key holds a colon and a slash and its branch a slash, so
/// the network's name can't be cut into them. Where two trees' would be
/// one, each says more of its repository until none is another's, such
/// as `harbour/oars@jsama/tides`. Most trees are one cell's own, and ten
/// thousand cells hold tens of thousands, so only a shared tree is named:
/// the trees are found alike by sorting them where they are held, in the
/// order their sessions are. One of `formed`, which two cells shared
/// before, stays a network while one cell holds it.
fn shared_trees(sessions: &[Cell], formed: &BTreeSet<String>) -> Vec<Network> {
    let mut held: Vec<(&Tree, &Cell)> = sessions
        .iter()
        .flat_map(|cell| cell.trees.iter().map(move |tree| (tree, cell)))
        .collect();
    held.sort_by(|(one, _), (other, _)| one.place().cmp(&other.place()));
    let mut trees: Vec<(Network, [String; 3], usize)> = Vec::new();
    for alike in held.chunk_by(|(one, _), (other, _)| one.place() == other.place()) {
        let mut cells: Vec<&Cell> = alike.iter().map(|(_, cell)| *cell).collect();
        cells.dedup_by(|one, other| std::ptr::eq(*one, *other));
        let tree = alike[0].0;
        let (Some(name), Some(said)) = (tree.network(), tree.shorts()) else {
            continue;
        };
        if cells.len() > 1 || formed.contains(&name) {
            trees.push((network_of(&name, Shape::Tree, &cells), said, 0));
        }
    }
    loop {
        let mut taken: HashMap<&str, usize> = HashMap::new();
        for (_, said, depth) in &trees {
            *taken.entry(said[*depth].as_str()).or_default() += 1;
        }
        let clashing: Vec<usize> = (0..trees.len())
            .filter(|n| {
                let (_, said, depth) = &trees[*n];
                *depth + 1 < said.len() && taken[said[*depth].as_str()] > 1
            })
            .collect();
        if clashing.is_empty() {
            break;
        }
        for n in clashing {
            trees[n].2 += 1;
        }
    }
    trees
        .into_iter()
        .map(|(mut each, said, depth)| {
            each.short.clone_from(&said[depth]);
            each
        })
        .collect()
}

/// Each address `session`, if living, goes by beside its own, to its own,
/// both in lower case, added to `renamed` where an earlier session didn't
/// claim it, as the node's teams fold them (`node::team`): an orchestrator
/// renamed keeps its old address, and the sessions it spawned before still
/// hear the old one's group.
fn renamed_by(session: &Value, renamed: &mut BTreeMap<String, String>) {
    if !matches!(session["state"].as_str(), Some("busy" | "idle")) {
        return;
    }
    let Some(own) = session["address"].as_str() else {
        return;
    };
    let others = session["presence"]["addresses"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|other| *other != own);
    for other in others {
        renamed
            .entry(other.to_lowercase())
            .or_insert_with(|| own.to_lowercase());
    }
}

/// The network `name` under its orchestrator's own address, where it
/// names one the orchestrator was renamed from.
fn owned_network(name: &str, renamed: &BTreeMap<String, String>) -> Option<String> {
    name.strip_prefix("orchestration.")
        .and_then(|old| renamed.get(old))
        .map(|own| format!("orchestration.{own}"))
}

/// Each orchestration's network titled, short-named and nested as the
/// swarm's team of its address is. One no team leads, as when its cells
/// hear its group while none answers to it, is still a network: titled
/// as its quest is among `quests`, and short-named as a team of that
/// title would be where that takes no real team's short name. A team's
/// own short name is the swarm's, kept beside the living `sessions` as
/// its pages keep it, which a network with no leader never changes, so
/// the name typed to steer it is the one shown and reaches it.
fn titled_by_teams(
    networks: &mut [Network],
    teams: &[Value],
    sessions: &[Cell],
    quests: &BTreeMap<String, String>,
) {
    let living = || {
        sessions
            .iter()
            .filter(|cell| matches!(cell.is, Is::Session))
            .map(|cell| (cell.name.as_str(), cell.id.as_deref()))
    };
    let leaderless: Vec<Value> = networks
        .iter()
        .filter(|each| each.shape == Shape::Orchestration)
        .filter(|each| {
            !teams
                .iter()
                .any(|team| swarm::address(team).eq_ignore_ascii_case(&each.short))
        })
        .filter_map(|each| {
            let title = quests.get(&each.short)?;
            Some(json!({
                "key": format!("team:{}", each.short.to_ascii_uppercase()),
                "title": title,
            }))
        })
        .collect();
    let mut shorts = swarm::shorts_beside(teams, living());
    let taken: BTreeSet<String> = shorts.values().cloned().collect();
    let all: Vec<Value> = teams.iter().chain(&leaderless).cloned().collect();
    let mut beside = swarm::shorts_beside(&all, living());
    for stand_in in &leaderless {
        let address = swarm::address(stand_in);
        if let Some(short) = beside
            .remove(address)
            .filter(|short| !taken.contains(short))
        {
            shorts.insert(address.to_owned(), short);
        }
    }
    let by_name: BTreeMap<String, &Value> = all
        .iter()
        .map(|team| (swarm::address(team).to_ascii_lowercase(), team))
        .collect();
    for each in networks
        .iter_mut()
        .filter(|each| each.shape == Shape::Orchestration)
    {
        let Some(team) = by_name.get(&each.short.to_ascii_lowercase()) else {
            continue;
        };
        each.title = Some(swarm::title(team).to_owned());
        each.glyph = team["glyph"].as_str().map(str::to_owned);
        if let Some(short) = shorts.get(swarm::address(team)) {
            each.short.clone_from(short);
        }
        each.within = team["within"]
            .as_str()
            .map(str::to_ascii_lowercase)
            .filter(|above| by_name.contains_key(above))
            .map(|above| format!("orchestration.{above}"));
    }
}

/// Each project's network titled as its quest is, among `quests`, and
/// nested in the nearest network of a quest it is within.
fn titled_by_quests(networks: &mut [Network], quests: &BTreeMap<String, String>) {
    let projects: BTreeSet<String> = networks
        .iter()
        .filter(|each| each.shape == Shape::Project)
        .map(|each| each.name.clone())
        .collect();
    for each in networks
        .iter_mut()
        .filter(|each| each.shape == Shape::Project)
    {
        each.title = quests.get(&each.short).cloned();
        let mut above = each.name.as_str();
        each.within = loop {
            match above.rsplit_once('.') {
                Some((up, _)) if projects.contains(up) => break Some(up.to_owned()),
                Some((up, _)) => above = up,
                None => break None,
            }
        };
    }
}

/// Each repository's network titled by the repository's own name, as its
/// cells say it, where that name is the one its group was made from:
/// `core.nix` for `repo.core-nix`. A name that reads as its short one
/// does, `skiff` for `repo.skiff`, would only say it twice, so titles
/// nothing.
///
/// A network's cells are in the order of `sessions`, so the first of them
/// naming it is the first session that does; each is looked up by name
/// rather than every session searched for each network, which at
/// thousands of cells took most of a second.
fn titled_by_repos(networks: &mut [Network], sessions: &[Cell]) {
    let mut repos: HashMap<&str, &str> = HashMap::new();
    for cell in sessions {
        if let Some(repo) = cell.repo.as_deref() {
            repos.entry(cell.name.as_str()).or_insert(repo);
        }
    }
    for each in networks
        .iter_mut()
        .filter(|each| each.shape == Shape::Repository)
    {
        each.title = each
            .cells
            .iter()
            .filter_map(|name| repos.get(name.as_str()).copied())
            .find(|repo| *repo != each.short && slug(repo) == each.short)
            .map(str::to_owned);
    }
}

/// The name a group gives `text`, as the mesh makes a repository's: in
/// lower case, each run of what isn't a letter or a digit one hyphen.
pub(crate) fn slug(text: &str) -> String {
    let mut slug = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_alphanumeric() {
            slug.extend(c.to_lowercase());
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    slug.trim_end_matches('-').to_owned()
}

/// The machines' own network, counting the sessions each runs.
fn machines_network(machines: &[Value], sessions: &[Cell]) -> Network {
    let names: Vec<String> = machines
        .iter()
        .filter_map(|machine| machine["name"].as_str().map(str::to_owned))
        .collect();
    Network {
        kind: "network",
        name: MACHINES.to_owned(),
        shape: Shape::Machines,
        short: MACHINES.to_owned(),
        title: Some("the realm's machines".to_owned()),
        glyph: None,
        within: None,
        cells: names.clone(),
        machines: names,
        builders: Vec::new(),
        bridges: Vec::new(),
        counts: counted(sessions.iter()),
    }
}

/// `networks` in the order the tree draws them: by shape, then those
/// needing their person first, then the largest, then by name.
fn ordered(mut networks: Vec<Network>) -> Vec<Network> {
    networks.sort_by(|one, other| {
        one.shape
            .cmp(&other.shape)
            .then_with(|| rank(one).cmp(&rank(other)))
            .then_with(|| other.size().cmp(&one.size()))
            .then_with(|| one.name.cmp(&other.name))
    });
    networks
}

/// Where a network's worst session puts it, one with none last.
fn rank(network: &Network) -> usize {
    network
        .worst()
        .and_then(|worst| Standing::CELLS.iter().position(|each| *each == worst))
        .unwrap_or(Standing::CELLS.len())
}
