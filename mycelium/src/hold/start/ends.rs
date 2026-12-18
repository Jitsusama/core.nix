//! A hold started under an id its caller made, the wait on its
//! holder for as long as it holds, and who is told as it ends.

use std::io::{self, BufRead};
use std::path::{Path, PathBuf};
use std::process::{Child, ExitStatus, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use super::{HOLDS_WITHIN, How, Scope, Starter, says_early, says_on_its_log};
use crate::hold::hands;
use crate::hold::launcher::Launched;

/// Who a start has told of its hold's end: called once, off the
/// start's path, as soon as the holder it began has ended, with the
/// hold's id, how its holder ended, or nothing where the wait on it
/// failed, and how long after the holder said it held. The process
/// that starts a holder is its parent, the one process handed how it
/// ended, so this is told an end that left no file of the hold to
/// read, as one the machine ended for want of memory. It is told of
/// no holder that never held, and a hold outlives the process that
/// started it, whose end is then handed to nobody.
pub type Ends = Box<dyn FnOnce(&str, Option<ExitStatus>, Duration) + Send>;

impl Starter {
    /// Starts a hold as [`Self::start_telling`] does, under `id`,
    /// which its caller made ([`crate::hold::new_id`]) so that it could
    /// say something of the hold before its holder starts, as a node
    /// says the tree a hold's runs are cut ([`crate::hold::tree`]).
    ///
    /// # Errors
    ///
    /// As [`Self::start`].
    pub fn start_named<Read>(
        &self,
        id: String,
        realm: &str,
        folder: &Path,
        told: (&[String], &[String]),
        mode: (bool, How),
        reads: impl FnOnce(u32) -> Read,
    ) -> io::Result<(String, Option<Read>)> {
        self.start_ending(id, realm, folder, told, mode, (reads, None))
    }

    /// Starts a hold as [`Self::start_named`] does, and tells `ends`
    /// of its end where one is given and its holder held ([`Ends`]).
    ///
    /// # Errors
    ///
    /// As [`Self::start`].
    pub fn start_ending<Read>(
        &self,
        id: String,
        realm: &str,
        folder: &Path,
        (within, command): (&[String], &[String]),
        mode: (bool, How),
        ends: (impl FnOnce(u32) -> Read, Option<Ends>),
    ) -> io::Result<(String, Option<Read>)> {
        let within = Launched {
            within: within.to_vec(),
            follows: None,
        };
        self.start_within(id, realm, folder, (&within, command), mode, ends)
    }

    /// Starts a hold as [`Self::start_ending`] does, within `within`,
    /// telling its holder where the launcher those words open with is
    /// declared, where they say it, so each start of its program runs
    /// within the launcher declared by then
    /// ([`crate::hold::launcher`]). What `command` hands its session
    /// is named in no argument of the holder, which is handed the
    /// command whole on its standard input ([`hands`]).
    ///
    /// # Errors
    ///
    /// As [`Self::start`].
    pub fn start_within<Read>(
        &self,
        id: String,
        realm: &str,
        folder: &Path,
        (within, command): (&Launched, &[String]),
        (login, how): (bool, How),
        (reads, ends): (impl FnOnce(u32) -> Read, Option<Ends>),
    ) -> io::Result<(String, Option<Read>)> {
        let Launched { within, follows } = within;
        let hands = hands::apart(command);
        let mut holder = self.scope.command(&self.program, &id);
        // A session and its tools are given the limit on open files the
        // node was started with, not the node's own.
        crate::open_files::as_started(&mut holder);
        self.tell_worker_socket(&mut holder);
        self.name(&mut holder, realm, &id, folder, login);
        if how.exactly {
            holder.arg("--exactly");
        }
        if how.never_joined {
            holder.arg("--never-joined");
        }
        if how.no_echo {
            holder.arg("--no-echo");
        }
        if !within.is_empty() {
            // One word, so none of the launcher's is read as the holder's.
            let words = serde_json::to_string(within).map_err(io::Error::other)?;
            holder.arg("--within").arg(words);
            if let Some(follows) = follows {
                let follows = serde_json::to_string(follows).map_err(io::Error::other)?;
                holder.arg("--within-follows").arg(follows);
            }
        }
        // Only a node's start runs through the login shell, so `login`
        // says who started it.
        let on_its_log = says_on_its_log(self.scope, login);
        let mut holder = holder
            .args(hands.any().then_some(hands::HANDED))
            .arg("--")
            .args(&hands.shown)
            .stdin(hands.input())
            .stdout(Stdio::piped())
            .stderr(if on_its_log {
                Stdio::inherit()
            } else {
                Stdio::null()
            })
            .spawn()?;
        hands::hand(holder.stdin.take(), command);
        let out = holder.stdout.take();
        let (told, said) = mpsc::channel();
        std::thread::spawn(move || {
            let mut said = String::new();
            if let Some(out) = out {
                // A holder whose pipe fails says nothing, as one that ends.
                let _ = io::BufReader::new(out).read_line(&mut said);
            }
            // Nobody hears it once the start has given up.
            let _ = told.send(said);
        });
        let said = said.recv_timeout(HOLDS_WITHIN);
        if said.is_err() {
            // It is given up on either way; one already gone can't be killed.
            let _ = holder.kill();
        }
        // Read before the wait below is started, so the id is still
        // this holder's own.
        let holds = said.as_deref().map(str::trim) == Ok("held");
        // Taken before the read, so an early end is told by when the
        // holder held and not by how long the read took.
        let since = Instant::now();
        let own = (holds && matches!(self.scope, Scope::None)).then(|| reads(holder.id()));
        // One a node holds is watched for an early end, off the
        // answer's path, where any that held has its end told.
        let held = holds.then(|| Held {
            id: id.clone(),
            since,
            watched: login.then(|| crate::place::held(realm)),
            ends,
        });
        waited(holder, held);
        match said.as_deref().map(str::trim) {
            Ok("held") => Ok((id, own)),
            Ok("") => Err(io::Error::other("its holder ended without holding it")),
            Ok(why) => Err(io::Error::other(format!(
                "couldn't hold {}: {why}",
                command.join(" ")
            ))),
            Err(_) => Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!("its holder said nothing within {HOLDS_WITHIN:?}"),
            )),
        }
    }
}

/// A hold whose holder said it held, as the wait on that holder
/// knows it.
struct Held {
    /// The hold's id.
    id: String,
    /// When its holder said it held.
    since: Instant,
    /// Its realm's folder of held sessions, where a node holds it.
    watched: Option<PathBuf>,
    /// Who its start has told of its end.
    ends: Option<Ends>,
}

/// Waits on `holder` off its start's path, for as long as it holds:
/// it stays this process's child until it ends, so it is waited on,
/// or every session ended would leave a zombie. Of one that `held`,
/// its end is then told and said ([`ended`]).
fn waited(mut holder: Child, held: Option<Held>) {
    std::thread::spawn(move || {
        let status = holder.wait().ok();
        if let Some(held) = held {
            let after = held.since.elapsed();
            ended(
                &held.id,
                (status, after),
                held.watched.as_deref(),
                held.ends,
            );
        }
    });
}

/// Does what the end of hold `id` asks for, its holder ended with
/// `status` `after` it said it held: tells `ends`, where its start
/// named one, and where a node holds it, `watched` by its realm's
/// folder of held sessions, has the node's log say an end that
/// failed early ([`says_early`]).
pub(in crate::hold) fn ended(
    id: &str,
    (status, after): (Option<ExitStatus>, Duration),
    watched: Option<&Path>,
    ends: Option<Ends>,
) {
    if let Some(ends) = ends {
        ends(id, status, after);
    }
    if let Some(line) = watched.and_then(|held| says_early(held, id, status, after)) {
        said!("{line}");
    }
}
