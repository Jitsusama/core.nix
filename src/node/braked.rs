//! A room's brake, laid and lifted at the word of the machine that
//! made it: the mark beside its link that has it take no build a room
//! beside it passes on ([`crate::take::passed::STAYS`]).
//!
//! The mark was the room's own account's to lay, by hand. A session
//! in the room runs as another account and can't write there, which
//! is as it should be: it has no say in what its room runs. But the
//! machine that made the room had no say short of a login either, and
//! a build passed on reaches a room in minutes. So the node lays and
//! lifts the mark itself, for one asker alone: the end of its link
//! with the machine that made it, which the link's key proved and
//! this node believes as it believes a start or a run said to be its
//! maker's ([`Shared::is_its_makers`]).

use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use super::Shared;
use super::asker::Processes;
use crate::store::Store;
use crate::take::{passed, told};
use crate::wire::{Reply, Response, Stay};

impl<S: Store> Shared<S> {
    /// Lays the mark that keeps `stay`'s machine on the build it
    /// runs, or lifts it where its `lift` says so, and answers what
    /// stands there after; its `from` is the machine a link's end
    /// says asked.
    ///
    /// Another machine is asked through the link reaching it, and
    /// judges the word itself: it hears this machine only where this
    /// one made it. This one acts only where the asker
    /// hands on the word of the machine that made it: a client that
    /// says no `from` is told to ask at that machine, and one that
    /// says a `from` is believed only as a maker's start is, so a
    /// session here, whose process the kernel marks, can't say it.
    /// Each ask is logged with who asked, as the kernel says, and how
    /// it ended.
    pub(super) async fn stays(&self, stay: Stay) -> Reply {
        let Stay {
            machine,
            lift,
            from,
        } = stay;
        let machine = machine.as_str();
        let here = &self.machine;
        let word = if lift { "lift" } else { "lay" };
        let procs = match self.processes.kernel() {
            Processes::Folder(procs) => Some(procs.as_path()),
            _ => None,
        };
        let asker = told::Asker::of((self.client, self.client_user), procs, from.clone());
        let named = told::plain(machine);
        said!("stay asked of {named}: to {word} its mark, by {asker}");
        let done = if machine == here {
            let lifting = if lift { " --lift" } else { "" };
            let what = ItsMakers {
                does: "lays and lifts its mark",
                asked_there: format!("mycelium stays {here}{lifting}"),
                logged: "stay",
            };
            match self.makers_word(from.as_deref(), &what).await {
                Ok(maker) => acted(self.builds.links.clone(), lift, maker.to_owned()).await,
                Err(why) => Err(why),
            }
        } else if from.is_some() {
            Err(format!(
                "a link's end asks a mark laid or lifted of its own machine alone, and this \
                 names another than {here}"
            ))
        } else {
            match self.asks.stays(machine, lift).await {
                Ok(Response::Stays { stands, .. }) => Ok(stands),
                Ok(other) => Err(format!(
                    "its machine answered {other:?}, not what stands as its mark"
                )),
                Err(why) => Err(why),
            }
        };
        match &done {
            Ok(stands) => {
                let stands = stands.as_deref().unwrap_or("no mark stands");
                said!("stay of {named} ended: {stands}, asked by {asker}");
            }
            // Not said as refused: an ask that crossed and went
            // unanswered may have laid or lifted the mark there.
            Err(why) => {
                said!("stay of {named} ended with no mark read back: {why}, asked by {asker}");
            }
        }
        done.map(|stands| Response::Stays {
            machine: machine.to_owned(),
            stands,
        })
    }

    /// The machine that made this one, where the asker hands on its
    /// word that this machine do `what` it does at that word alone: it
    /// says `from`, and is believed as an asker that says a start is
    /// its maker's is ([`Self::is_its_makers`]).
    ///
    /// # Errors
    ///
    /// Why the word isn't that machine's, in words that name nothing
    /// the asker chose.
    pub(super) async fn makers_word<'a>(
        &self,
        from: Option<&'a str>,
        what: &ItsMakers<'_>,
    ) -> Result<&'a str, String> {
        let here = &self.machine;
        let ItsMakers {
            does,
            asked_there,
            logged,
        } = what;
        let Some(from) = from else {
            return Err(format!(
                "{here} {does} only at the word of the machine that made \
                 it, which the end of its link with that machine hands on: ask at that \
                 machine, `{asked_there}`"
            ));
        };
        let (by, claims) = self.judged().await.map_err(|why| {
            format!("who asks couldn't be judged, so its word is no machine's: {why}")
        })?;
        if self.is_its_makers((true, from), by, &claims) {
            // Where a person works that asker is believed whichever
            // machine it names, so the node reads for itself that the
            // one named made this one, as it does where none works.
            let Some(why) = self.unread_as_its_maker(from) else {
                return Ok(from);
            };
            // Quoted, since its asker names it.
            said!("{logged} of {here}: {from:?} isn't read as the machine that made it: {why}");
        }
        Err(format!(
            "{here} {does} only at the word of the machine that made it, \
             handed on by the end of its link with that machine, and this asker isn't \
             believed to hand on that machine's word"
        ))
    }
}

/// What a room does only at the word of the machine that made it, as
/// its refusal of any other asker says it ([`Shared::makers_word`]).
pub(super) struct ItsMakers<'a> {
    /// What it does so, as the words after its name: `lays and lifts
    /// its mark`.
    pub does: &'a str,
    /// What whoever asks at the room itself is told to run at the
    /// machine that made it.
    pub asked_there: String,
    /// What its log calls the ask: `stay`.
    pub logged: &'a str,
}

/// Lays or lifts the mark as [`act`] does, away from the node's one
/// thread: it syncs a file and its folder, which a busy disk holds
/// for seconds, and every other ask of this node would wait on it.
///
/// # Errors
///
/// As [`act`] fails, or that its work stopped, with nothing known of
/// the mark.
async fn acted(links: PathBuf, lift: bool, maker: String) -> Result<Option<String>, String> {
    tokio::task::spawn_blocking(move || act(&links, lift, &maker))
        .await
        .unwrap_or_else(|error| {
            Err(format!(
                "the laying or lifting of its mark stopped, so it may be laid or lifted \
                 or as it was: {error}"
            ))
        })
}

/// Lays the mark in `links` at `maker`'s word, or lifts it where
/// `lift` says so, and reads it back: what stands after, as a build
/// passed on is refused by it ([`passed::stays`]).
///
/// # Errors
///
/// When the mark doesn't stand after it was laid, or stands after it
/// was lifted, with why and what stands.
fn act(links: &Path, lift: bool, maker: &str) -> Result<Option<String>, String> {
    let done = if lift {
        lifted(links)
    } else {
        laid(links, maker)
    };
    let stands = passed::stays(links);
    match (done, lift, stands) {
        (Ok(()), false, Some(stands)) => Ok(Some(stands)),
        (Ok(()), true, None) => Ok(None),
        (Ok(()), false, None) => Err("its mark was laid and doesn't stand".to_owned()),
        (Ok(()), true, Some(stands)) => Err(format!("its mark isn't lifted: {stands}")),
        (Err(error), false, stands) => Err(format!(
            "its mark couldn't be laid: {error}; {}",
            stands.as_deref().unwrap_or("no mark stands")
        )),
        (Err(error), true, stands) => Err(format!(
            "its mark couldn't be lifted: {error}; {}",
            stands.as_deref().unwrap_or("no mark stands")
        )),
    }
}

/// Lays the mark in `links`, saying in it that `maker` asked. One
/// that stands already is left as it is, whoever laid it: it holds
/// as this would. The file and its folder are synced, one that stood
/// already too where it is a file, so a mark answered as standing
/// stands after a power cut.
fn laid(links: &Path, maker: &str) -> io::Result<()> {
    std::fs::create_dir_all(links)?;
    let mark = links.join(passed::STAYS);
    let made = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&mark);
    let mut file = match made {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            // Whoever laid it may not have synced it. What stands
            // there as no file holds as it is, and is said so.
            if let Ok(stood) = std::fs::File::open(&mark) {
                let _ = stood.sync_all();
            }
            return std::fs::File::open(links)?.sync_all();
        }
        Err(error) => return Err(error),
    };
    writeln!(
        file,
        "laid by this machine's node at the word of {maker}, which made it, as `mycelium \
         stays` asks; `mycelium stays --lift` from there, or removing this file, lifts it"
    )?;
    file.sync_all()?;
    std::fs::File::open(links)?.sync_all()
}

/// Lifts the mark in `links`, which may not stand.
fn lifted(links: &Path) -> io::Result<()> {
    match std::fs::remove_file(links.join(passed::STAYS)) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => std::fs::File::open(links)
            .and_then(|folder| folder.sync_all())
            .or_else(|error| match error.kind() {
                io::ErrorKind::NotFound => Ok(()),
                _ => Err(error),
            }),
    }
}
