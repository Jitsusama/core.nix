//! A realm spread over many machines, as thousands of cells would be:
//! the person's own node, with no cell beside it, and a worker's node
//! for each machine of cells, each a process of its own over a home of
//! its own, linked to the person's by a way as a cloud machine is.
//!
//! Every node runs on the one machine the bench does, so a link here
//! is a pipe between two processes and no network is in any figure.
//! What it does hold to is the shape: a worker's sessions speak to its
//! node on its worker socket, every word between two workers crosses
//! the person's node, and that node holds every session of the realm.
//!
//! Asked for workers linked beside each other too, each worker's node
//! dials the workers named next after it, as machines made beside
//! each other do, and what two so linked say to each other no longer
//! has to cross the person's node. They dial as a fleet's workers do
//! ([`By::Lines`]): each by the lines of a file of SSH links, with a
//! stand-in for `ssh` that runs the far worker's end, so neither holds
//! the other as a worker of its own and the later-named of a pair
//! rests on the other's dial. Given each other as a maker is given
//! its workers ([`By::Program`]), which no machine of a fleet is,
//! each holds the other as its own and the pair never rests.
//!
//! Run as one part of several ([`Parts`]), only the workers of this
//! part's machine have a node here, a way to any other dials the
//! machine it runs on, and the person's node runs on the first part
//! alone: the links between parts then cross a real network.

use std::cmp::Reverse;
use std::fs;
use std::io::{self, Read, Seek, SeekFrom};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::json;

use crate::bounds::Measure;
use crate::crossed::{self, Crossed, link_gone};
use crate::home::{self, Home, MACHINE, NOT_INHERITED, Node, SAMPLED_EVERY, TICKS_A_SECOND, mb};
use crate::parts::{self, Parts};

/// How long the person's node is waited on to hold every cell of the
/// realm, each told to it over its worker's link.
const HELD_WITHIN: Duration = Duration::from_secs(1800);

/// How much of a node's log is kept, from its end, where what went
/// last is said.
const LOG_KEPT: u64 = 4 * 1024 * 1024;

/// How many workers' logs are kept beside the person's: those whose
/// links went first.
const WORKERS_KEPT: usize = 3;

/// How a worker's node is given the workers it dials beside it.
#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum By {
    /// As lines of a file of SSH links (`--ssh-file`), which is how
    /// machines made beside each other are given one another.
    Lines,
    /// As a provider's program (`--via`), which is how a maker is
    /// given the machines it made, and no worker another.
    Program,
}

/// The person's node, and a worker's node for each machine of cells:
/// of a realm run as parts, those of this part.
pub struct Spread {
    home: Home,
    /// None on a part that is not the first.
    person: Option<Node>,
    workers: Vec<(Home, Node)>,
    /// Each machine's socket for its sessions, none where its
    /// worker's node runs on another part's machine.
    sockets: Vec<Option<PathBuf>>,
    begun: Instant,
}

/// The words that give the node of worker `machine`, whose home is
/// `far`, the `beside` workers named next after it, the last going
/// round to the first: `by` a program, each one's way of `vias`; by
/// lines, a file of their `names`, reached through `ways`.
fn given_beside(
    (far, machine): (&Home, usize),
    ways: &Path,
    (beside, by): (usize, By),
    (vias, names): (&[String], &[String]),
) -> io::Result<Vec<String>> {
    let machines = names.len();
    let next = (1..=beside.min(machines.saturating_sub(1))).map(|step| (machine + step) % machines);
    Ok(match by {
        By::Program => next
            .filter_map(|at| vias.get(at))
            .flat_map(|via| ["--via".to_owned(), via.clone()])
            .collect(),
        By::Lines if beside == 0 => Vec::new(),
        By::Lines => {
            let lines = lined(far, ways, next.filter_map(|at| names.get(at)))?;
            vec!["--ssh-file".to_owned(), lines.display().to_string()]
        }
    })
}

/// Waits until the node of each of `workers` has a link standing
/// with every other worker it dials or is dialled by, of `machines`
/// each given the `beside` named next, and says how long that took:
/// a part's first dial of another part's machine finds no command
/// laid there yet, and is dialled again a while later. None where
/// no worker is here or none is given another.
fn linked(
    workers: &[(Home, Node)],
    mycelium: &Path,
    (machines, beside): (usize, usize),
) -> io::Result<Option<Measure>> {
    let others = machines.saturating_sub(1);
    let want = (beside.min(others) * 2).min(others);
    if workers.is_empty() || want == 0 {
        return Ok(None);
    }
    let homes: Vec<&Home> = workers.iter().map(|(home, _)| home).collect();
    let begun = Instant::now();
    loop {
        let fewest = crossed::read(None, &homes, mycelium).fewest_beside();
        if fewest.is_some_and(|fewest| fewest >= want) {
            break;
        }
        if begun.elapsed() > parts::READY_WITHIN {
            return Err(io::Error::other(format!(
                "a worker's node here had a link standing with {fewest:?} of {want} other \
                 workers after {} s",
                parts::READY_WITHIN.as_secs()
            )));
        }
        thread::sleep(Duration::from_secs(1));
    }
    Ok(Some(
        Measure::said(
            "rig",
            "every worker's node here linked with each beside it",
            begun.elapsed().as_secs_f64(),
            "s",
        )
        .noted(format!("{want} other workers each")),
    ))
}

impl Spread {
    /// Starts `machines` workers' nodes, each in a home of its own
    /// beneath `within`, then the person's node with a way to each.
    /// Each worker's node is given, `by` lines or a program, the
    /// `beside` workers named next after it, the last going round to
    /// the first, so with one fewer than there are machines every
    /// worker links every other. As one of `parts`, it starts the
    /// nodes of this part's workers alone, and the person's node only
    /// as the first part, once every part's workers' nodes are linked.
    pub fn started(
        within: Option<&Path>,
        mycelium: &Path,
        machines: usize,
        (beside, by): (usize, By),
        parts: Option<&Parts>,
    ) -> io::Result<(Self, Vec<Measure>)> {
        let begun = Instant::now();
        let home = Home::laid(within)?;
        let ways = home.root().join("ways");
        // The ways of the workers here, which alone a dial from
        // another part's machine may run.
        let here = ways.join("here");
        fs::create_dir_all(&here)?;
        let installed = installed_as(&ways, mycelium)?;
        let account = rustix::process::geteuid().as_raw().to_string();
        let mut homes = Vec::with_capacity(machines);
        let mut vias = Vec::with_capacity(machines);
        for machine in 0..machines {
            let name = format!("tern-{machine:04}");
            let way = ways.join(&name);
            let far = if let Some(parts) = parts.filter(|parts| !parts.here(machine)) {
                fs::write(&way, parts.way_to(machine, &name))?;
                None
            } else {
                let far = Home::laid(within)?;
                declared_a_worker(&far)?;
                fs::write(&way, way_to(&far, mycelium, &installed, &name))?;
                std::os::unix::fs::symlink(&way, here.join(&name))?;
                Some(far)
            };
            fs::set_permissions(&way, fs::Permissions::from_mode(0o700))?;
            vias.push(format!("{}:{name}", way.display()));
            homes.push((far, name));
        }
        let names: Vec<String> = homes.iter().map(|(_, name)| name.clone()).collect();
        let mut workers = Vec::with_capacity(machines);
        let mut sockets = Vec::with_capacity(machines);
        for (machine, (far, name)) in homes.into_iter().enumerate() {
            let Some(far) = far else {
                sockets.push(None);
                continue;
            };
            sockets.push(Some(far.worker_socket()));
            let mut words = vec![
                "--unattended".to_owned(),
                "--worker-socket".to_owned(),
                far.worker_socket().display().to_string(),
                "--worker-uid".to_owned(),
                account.clone(),
            ];
            words.extend(given_beside(
                (&far, machine),
                &ways,
                (beside, by),
                (&vias, &names),
            )?);
            let node = Node::started(&far, mycelium, &name, &words, 0)?;
            workers.push((far, node));
        }
        let started = begun.elapsed();
        let mut measures = vec![
            Measure::said("rig", "workers' nodes started", started.as_secs_f64(), "s").noted(
                format!(
                    "{} of {machines} machines here, each given the {beside} named next {}",
                    workers.len(),
                    match by {
                        By::Lines => "as lines of a file of SSH links",
                        By::Program => "as a provider's program, each so a worker of its own",
                    }
                ),
            ),
        ];
        let person = match parts {
            Some(parts) => {
                parts.far_link_laid(&here)?;
                measures.extend(linked(&workers, mycelium, (machines, beside))?);
                parts.ready()?;
                parts.first()
            }
            None => true,
        };
        let person = if person {
            let vias: Vec<String> = (vias.into_iter())
                .flat_map(|via| ["--via".to_owned(), via])
                .chain(home.serves()?)
                .collect();
            let person = Node::started(&home, mycelium, MACHINE, &vias, 0)?;
            measures.push(person.took_to_answer());
            Some(person)
        } else {
            None
        };
        Ok((
            Self {
                home,
                person,
                workers,
                sockets,
                begun: Instant::now(),
            },
            measures,
        ))
    }

    /// The person's home, which the views are asked in.
    pub fn home(&self) -> &Home {
        &self.home
    }

    /// The person's node's process, where it runs here.
    pub fn person(&self) -> Option<u32> {
        self.person.as_ref().map(Node::pid)
    }

    /// How many workers the realm is spread over, here or on another
    /// part's machine.
    pub fn machines(&self) -> usize {
        self.sockets.len()
    }

    /// What every node here says it has sent over its links, read now.
    pub fn crossed(&self, mycelium: &Path) -> Crossed {
        let workers: Vec<&Home> = self.workers.iter().map(|(home, _)| home).collect();
        let person = self.person.as_ref().map(|_| &self.home);
        crossed::read(person, &workers, mycelium)
    }

    /// Each machine's socket for its sessions, none where its
    /// worker's node runs on another part's machine.
    pub fn sockets(&self) -> Vec<Option<PathBuf>> {
        self.sockets.clone()
    }

    /// Waits for the person's node to hold each of `cells` cells as
    /// living, every one told to it over a link, and says how long
    /// that took from when the nodes had started. It has no bound: a
    /// node starts its dials half a second apart (the link's
    /// `STARTS_APART`), so it grows by that for each machine. None
    /// where the person's node runs on another part's machine.
    pub fn held(&self, cells: usize) -> io::Result<Option<Measure>> {
        if self.person.is_none() {
            return Ok(None);
        }
        let socket = self.home.socket();
        loop {
            let living = home::living(&socket);
            if living.is_some_and(|living| living >= cells) {
                break;
            }
            if self.begun.elapsed() > HELD_WITHIN {
                let (ended, why) = self.links_ended();
                return Err(io::Error::other(format!(
                    "the person's node held {living:?} of {cells} cells as living after {} s; \
                     {ended} links had ended{why}",
                    HELD_WITHIN.as_secs()
                )));
            }
            thread::sleep(Duration::from_millis(100));
        }
        let held = Measure::said(
            "links",
            "every cell held by the person's node",
            self.begun.elapsed().as_secs_f64(),
            "s",
        )
        .noted(format!(
            "{} ways, each dialled half a second after the last",
            self.sockets.len()
        ));
        Ok(Some(held))
    }

    /// How many of the realm's `cells` a worker's machine holds a
    /// presence of, its own sessions' and those its link told it of
    /// other machines', the fewest of the first [`WORKERS_KEPT`]
    /// workers read. A link tells a worker no more than
    /// `stubs::MOST_FROM` of one machine's sessions and
    /// `stubs::TOLD_MOST` in all, and a session a machine holds
    /// nothing of is one its harness refuses to write to
    /// (`src/link/stubs.rs`), so past those a cell reaches only part
    /// of the realm. It has no bound: the code names none.
    pub fn told(&self, cells: usize) -> Measure {
        let read: Vec<usize> = (self.workers.iter().take(WORKERS_KEPT))
            .filter_map(|(home, _)| {
                // A worker whose folder can't be listed is left out
                // of the fewest, and the note says how many were read.
                let presences = fs::read_dir(home.mesh().join("presence")).ok()?;
                Some(presences.filter_map(Result::ok).count())
            })
            .collect();
        let fewest = read.iter().min().copied().unwrap_or(0);
        Measure::said(
            "workers",
            "cells of the realm a worker holds a presence of, fewest read",
            home::to_f64(fewest),
            "",
        )
        .noted(format!(
            "of {cells}; {} workers read: a link tells a worker 64 of one machine's \
             sessions and 4096 in all, and a harness writes to none it holds nothing of",
            read.len()
        ))
    }

    /// How many times the workers' nodes say a newer link with a
    /// machine took over the link they held with it, all summed. Two
    /// workers that dial each other each arrive at the other as a
    /// newer link, so each takes the other's over
    /// (`src/link/takeover.rs`): given each other as lines, the
    /// later-named then rests on the other's dial and the pair
    /// settles; given each other as a program, neither rests and
    /// they go on. It has no bound: the code names none.
    pub fn took_over(&self) -> Measure {
        let taken: usize = (self.workers.iter())
            .map(|(home, _)| {
                // A worker's node that wrote no log said none taken.
                let log = fs::read_to_string(home.log()).unwrap_or_default();
                log.lines().filter(|line| taken_over(line)).count()
            })
            .sum();
        Measure::said(
            "workers",
            "links a newer link with the same machine took over, all summed",
            home::to_f64(taken),
            "",
        )
        .noted(format!(
            "in {:.0} s since the nodes started, by {} workers' logs",
            self.begun.elapsed().as_secs_f64(),
            self.workers.len()
        ))
    }

    /// How many links the person's node says ended, and what its log
    /// said just before the first: a link that ends takes its
    /// machine's cells out of reach until another is dialled. None
    /// where the person's node runs on another part's machine, whose
    /// table says it.
    pub fn ended(&self) -> Option<Measure> {
        self.person.as_ref()?;
        let (ended, why) = self.links_ended();
        let count = u32::try_from(ended).unwrap_or(u32::MAX);
        Some(
            Measure::said("links", "links that ended", f64::from(count), "")
                .within(
                    0.0,
                    "a link that ends takes its machine's cells out of reach until another \
                     is dialled in its place",
                )
                .noted(why.trim_start_matches(", ").to_owned()),
        )
    }

    /// Each worker whose node runs here, by its number, and its home.
    fn numbered(&self) -> impl Iterator<Item = (usize, &Home)> {
        let here = self.sockets.iter().enumerate();
        let here = here.filter_map(|(machine, socket)| socket.as_ref().map(|_| machine));
        here.zip(self.workers.iter().map(|(home, _)| home))
    }

    /// The home of worker `machine`'s node, where it runs here.
    fn worker(&self, machine: usize) -> Option<&Home> {
        let mut numbered = self.numbered();
        numbered.find_map(|(worker, home)| (worker == machine).then_some(home))
    }

    /// The count of links the person's node's log says ended or
    /// failed, and what it says of the first, as a note: a link that
    /// failed says why itself, and one that ended is said why, where
    /// it is at all, on the line before.
    fn links_ended(&self) -> (usize, String) {
        // A node that wrote no log said no link ended.
        let log = fs::read_to_string(self.home.log()).unwrap_or_default();
        let lines: Vec<&str> = log.lines().collect();
        let count = lines.iter().filter(|line| link_gone(line)).count();
        let said = lines
            .iter()
            .position(|line| link_gone(line))
            .and_then(|first| {
                let line = lines.get(first)?;
                if line.contains(" failed: ") {
                    return Some(*line);
                }
                lines.get(first.checked_sub(1)?).copied()
            });
        let why = said.map_or_else(String::new, |line| {
            let said: String = line.chars().take(240).collect();
            format!(", of the first its log said: {said}")
        });
        (count, why)
    }

    /// Whether the person's node's log says any link ended or failed,
    /// or it runs on another part's machine, where the workers' logs
    /// alone say what a link between two machines did.
    pub fn any_ended(&self) -> bool {
        self.person.is_none() || self.links_ended().0 > 0
    }

    /// Keeps in `folder` the end of the person's node's log, and of
    /// the log of each of the first few workers whose links it says
    /// ended or failed: a run on a machine nobody reads afterwards
    /// has its homes gone with it, and its table says only the one
    /// line before the first link went. Where the person's node runs
    /// on another part's machine, the few workers' here whose logs
    /// say the most links ended or failed.
    pub fn logs_kept(&self, folder: &Path) -> io::Result<()> {
        fs::create_dir_all(folder)?;
        if self.person.is_none() {
            let mut most: Vec<(Reverse<usize>, usize, &Home)> = (self.numbered())
                .map(|(worker, home)| (Reverse(crossed::gone_in(&home.log())), worker, home))
                .collect();
            most.sort_by_key(|&(gone, worker, _)| (gone, worker));
            for (_, worker, home) in most.into_iter().take(WORKERS_KEPT) {
                end_copied(&home.log(), &folder.join(format!("tern-{worker:04}.log")))?;
            }
            return Ok(());
        }
        end_copied(&self.home.log(), &folder.join("person.log"))?;
        // A node that wrote no log named no worker whose link went.
        let log = fs::read_to_string(self.home.log()).unwrap_or_default();
        let mut went: Vec<usize> = Vec::new();
        for worker in log
            .lines()
            .filter(|line| link_gone(line))
            .filter_map(worker_in)
        {
            if !went.contains(&worker) {
                went.push(worker);
            }
        }
        for worker in went.into_iter().take(WORKERS_KEPT) {
            if let Some(home) = self.worker(worker) {
                end_copied(&home.log(), &folder.join(format!("tern-{worker:04}.log")))?;
            }
        }
        Ok(())
    }

    /// Reads every worker's node, and every link's process beside the
    /// person's node, every few seconds until `done`, on a thread of
    /// its own, and says what they took between them.
    pub fn sampled_until(&self, done: Arc<AtomicBool>) -> thread::JoinHandle<Vec<Measure>> {
        let nodes: Vec<u32> = self.workers.iter().map(|(_, node)| node.pid()).collect();
        let person = self.person();
        thread::spawn(move || {
            let mut measures = many_until("workers", "a worker's node", &nodes, &done);
            // A way is ended by its age and another dialled in its
            // place, so the links are those that stand at the end.
            if let Some(person) = person {
                measures.extend(read_once("links", "a link's process", &children(&[person])));
            }
            // What the workers dial each other by is no node's own
            // time, and with every pair linked it is most of the links.
            measures.extend(read_once(
                "links",
                "a worker's own link's process",
                &children(&nodes),
            ));
            measures
        })
    }

    /// Stops every node here, the person's first, and says how long
    /// that one took.
    pub fn stopped(self) -> io::Result<Option<Measure>> {
        let stopped = self.person.map(Node::stopped).transpose()?;
        for (_, node) in self.workers {
            node.stopped()?;
        }
        Ok(stopped)
    }
}

/// Whether `line` of a node's log says a newer link with a machine
/// took over the one it held with it.
fn taken_over(line: &str) -> bool {
    line.contains(" failed: a newer link with ") && line.ends_with(" took over")
}

/// Which worker `line` names, by the number its machine is named
/// with ([`Spread::started`]).
fn worker_in(line: &str) -> Option<usize> {
    let at = line.find("tern-")? + "tern-".len();
    line.get(at..at + 4)?.parse().ok()
}

/// Writes to `to` the end of the log `from`, no more than
/// [`LOG_KEPT`] of it.
fn end_copied(from: &Path, to: &Path) -> io::Result<()> {
    let mut log = fs::File::open(from)?;
    let length = log.metadata()?.len();
    log.seek(SeekFrom::Start(length.saturating_sub(LOG_KEPT)))?;
    let mut end = Vec::new();
    log.read_to_end(&mut end)?;
    fs::write(to, end)
}

/// Declares the machine of the node in `home` a worker: one paid for,
/// that reaches no network and outlives nothing, as a cloud machine
/// lent for cells declares itself.
fn declared_a_worker(home: &Home) -> io::Result<()> {
    let config = home.root().join("c/mycelium");
    fs::create_dir_all(&config)?;
    let fence = json!({"builders": [], "forges": [], "secrets": []});
    let declared = json!({
        "reach": [], "outlives": [], "costs_money": true, "taints": [],
        "fence": {"none": fence, "fence": fence, "strict": fence},
    });
    fs::write(config.join("declared.json"), declared.to_string())
}

/// A folder beneath `ways` whose `mycelium` is the one under test, to
/// go first on a far end's search path. A far end ends its link once
/// its search path names another build than the one it runs, for the
/// installed one to be started; on a machine with a mycelium of its
/// own installed, every link of a run would end a minute in.
fn installed_as(ways: &Path, mycelium: &Path) -> io::Result<PathBuf> {
    let folder = ways.join("installed");
    fs::create_dir(&folder)?;
    std::os::unix::fs::symlink(fs::canonicalize(mycelium)?, folder.join("mycelium"))?;
    Ok(folder)
}

/// A way to the worker `name` whose node runs in `far`: a program the
/// person's node runs for its link, which runs the worker's own
/// `mycelium link` in the worker's folders, as a login there would,
/// with the build under test the one `installed` there.
fn way_to(far: &Home, mycelium: &Path, installed: &Path, name: &str) -> String {
    let folders: Vec<String> = far
        .variables()
        .iter()
        .map(|(variable, folder)| format!("{variable}='{}'", folder.display()))
        .collect();
    format!(
        "#!/bin/sh\n[ \"$1\" = link ] || exit 0\nunset {}\nexport {}\n\
         PATH='{}':\"$PATH\"\nexport PATH\n\
         exec '{}' --realm \"$3\" link --machine {name}\n",
        NOT_INHERITED.join(" "),
        folders.join(" "),
        installed.display(),
        mycelium.display(),
    )
}

/// Gives the node in `far` the workers `next` to dial as a fleet's
/// worker is given the machines beside it: a file of SSH links, a
/// line each with the name its writer gives the machine it reaches,
/// and a stand-in for `ssh` first on the node's search path, which
/// runs the way to the machine a dial names as a login there would
/// run its `mycelium link`. Says where the file is.
fn lined<'a>(
    far: &Home,
    ways: &Path,
    next: impl Iterator<Item = &'a String>,
) -> io::Result<PathBuf> {
    let lines: Vec<String> = next
        .map(|name| format!("{name}\n# {name} is named {name}\n"))
        .collect();
    let lines = lines.concat();
    let file = far.root().join("beside");
    fs::write(&file, lines)?;
    // A node takes no file of links another account may write.
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600))?;
    let searched = far.searched_first();
    fs::create_dir_all(&searched)?;
    let ssh = searched.join("ssh");
    // A dial says its options, `--`, the destination, the command,
    // `link`, `--realm` and the realm (`src/link/dial.rs`); a way is
    // asked `link`, the place and the realm.
    let stands_in = format!(
        "#!/bin/sh\nwhile [ \"$#\" -gt 0 ] && [ \"$1\" != -- ]; do shift; done\n\
         [ \"$#\" -ge 6 ] || exit 64\nexec '{}'/\"$2\" link \"$2\" \"$6\"\n",
        ways.display()
    );
    fs::write(&ssh, stands_in)?;
    fs::set_permissions(&ssh, fs::Permissions::from_mode(0o700))?;
    Ok(file)
}

/// The processes any of `parents` started that still run.
fn children(parents: &[u32]) -> Vec<u32> {
    let Ok(processes) = fs::read_dir("/proc") else {
        return Vec::new();
    };
    processes
        .filter_map(|entry| entry.ok()?.file_name().to_str()?.parse::<u32>().ok())
        .filter(|pid| {
            // A process that went between the listing and this read
            // is none of the parent's any more.
            fs::read_to_string(format!("/proc/{pid}/stat"))
                .ok()
                .and_then(|stat| {
                    let after = stat.rsplit_once(')')?.1.to_owned();
                    after.split_whitespace().nth(1)?.parse::<u32>().ok()
                })
                .is_some_and(|parent| parents.contains(&parent))
        })
        .collect()
}

/// Reads each of `pids` every few seconds until `done`, and says, of
/// `what` in `part`, the busiest any one of them was, what they took
/// between them and what they held.
fn many_until(part: &'static str, what: &str, pids: &[u32], done: &AtomicBool) -> Vec<Measure> {
    let mut last: Vec<Option<f64>> = pids.iter().map(|&pid| home::ticks(pid)).collect();
    let first: f64 = last.iter().flatten().sum();
    let begun = Instant::now();
    let mut then = begun;
    let mut busiest = 0.0_f64;
    let mut held = 0_u64;
    let mut due = begun + SAMPLED_EVERY;
    while !done.load(Ordering::Relaxed) {
        if Instant::now() < due {
            thread::sleep(Duration::from_millis(100));
            continue;
        }
        due += SAMPLED_EVERY;
        let now = Instant::now();
        let seconds = now.duration_since(then).as_secs_f64();
        then = now;
        let mut holding = 0;
        for (&pid, before) in pids.iter().zip(&mut last) {
            let ticks = home::ticks(pid);
            if let (Some(ticks), Some(before)) = (ticks, *before)
                && seconds > 0.0
            {
                busiest = busiest.max((ticks - before) / TICKS_A_SECOND / seconds);
            }
            *before = ticks;
            holding += home::status(pid, "VmRSS:").unwrap_or(0);
        }
        held = held.max(holding);
    }
    let took: f64 = last.iter().flatten().sum::<f64>() - first;
    let seconds = begun.elapsed().as_secs_f64().max(1.0);
    vec![
        Measure::said(
            part,
            format!("{what}, processor, busiest 5 s of any"),
            busiest * 100.0,
            "% of one",
        )
        .within(
            90.0,
            "a node answers its asks on one thread, so near a whole processor every answer \
             waits",
        ),
        Measure::said(
            part,
            format!("{what}, processor, mean of all summed"),
            took / TICKS_A_SECOND / seconds * 100.0,
            "% of one",
        )
        .noted(format!("{} of them", pids.len())),
        Measure::said(
            part,
            format!("{what}, memory held, most of all summed"),
            mb(held),
            "MB",
        ),
    ]
}

/// What each of `pids` took since it started and holds now, read
/// once: of `what` in `part`, summed.
fn read_once(part: &'static str, what: &str, pids: &[u32]) -> Vec<Measure> {
    let took: f64 = pids.iter().filter_map(|&pid| home::ticks(pid)).sum();
    let held: u64 = pids
        .iter()
        .filter_map(|&pid| home::status(pid, "VmRSS:"))
        .sum();
    vec![
        Measure::said(
            part,
            format!("{what}, processor since it started, all summed"),
            took / TICKS_A_SECOND,
            "s",
        )
        .noted(format!("{} of them", pids.len())),
        Measure::said(
            part,
            format!("{what}, memory held, all summed"),
            mb(held),
            "MB",
        ),
    ]
}
