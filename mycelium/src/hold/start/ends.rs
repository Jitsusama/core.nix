//! A hold started under an id its caller made, and the wait on its
//! holder for as long as it holds.

use std::io::{self, BufRead};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::mpsc;
use std::time::Instant;

use super::{HOLDS_WITHIN, How, Scope, Starter, says_early, says_on_its_log};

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
        (within, command): (&[String], &[String]),
        (login, how): (bool, How),
        reads: impl FnOnce(u32) -> Read,
    ) -> io::Result<(String, Option<Read>)> {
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
        }
        // Only a node's start runs through the login shell, so `login`
        // says who started it.
        let on_its_log = says_on_its_log(self.scope, login);
        let mut holder = holder
            .arg("--")
            .args(command)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(if on_its_log {
                Stdio::inherit()
            } else {
                Stdio::null()
            })
            .spawn()?;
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
        // One a node holds is watched for an end as it starts, off the
        // answer's path.
        let watched = (login && holds).then(|| (crate::place::held(realm), id.clone(), since));
        waited(holder, watched);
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

/// Waits on `holder` off its start's path, for as long as it holds:
/// it stays this process's child until it ends, so it is waited on,
/// or every session ended would leave a zombie. One a node holds is
/// `watched`, by the realm's folder of held sessions, its id and
/// when it held, and where it failed early the node's log says so
/// ([`says_early`]).
pub(super) fn waited(mut holder: Child, watched: Option<(PathBuf, String, Instant)>) {
    std::thread::spawn(move || {
        let ended = holder.wait();
        let Some((held, id, since)) = watched else {
            return;
        };
        if let Some(line) = says_early(&held, &id, ended.ok(), since.elapsed()) {
            said!("{line}");
        }
    });
}
