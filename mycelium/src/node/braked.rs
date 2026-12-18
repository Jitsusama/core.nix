//! An agents' machine's brake, laid and lifted at the word of the machine
//! that made it: the mark beside its link that has it take no build a
//! machine beside it passes on ([`crate::take::passed::STAYS`]).
//!
//! The mark was the machine's own account's to lay, by hand. A session on
//! the machine runs as another account and can't write there, which is as
//! it should be: it has no say in what its machine runs. But the machine
//! that made it had no say short of a login either, and a build passed on
//! reaches an agents' machine in minutes. So the node lays and lifts the
//! mark itself, for one asker alone: the end of its link with the machine
//! that made it, which the link's key proved and this node believes as it
//! believes a start or a run said to be its maker's
//! ([`Shared::is_its_makers`]).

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
            let (realm, name) = (&self.realm, typed(here));
            let what = ItsMakers {
                does: "lays and lifts its mark",
                asked_there: format!("mycelium --realm {realm} stays {name}{lifting}"),
                logged: "stay",
            };
            match self.makers_word(from.as_deref(), &what).await {
                Ok(maker) => {
                    let word = Word {
                        maker: maker.to_owned(),
                        realm: realm.clone(),
                        name: name.to_owned(),
                        here: here.clone(),
                    };
                    acted(self.builds.links.clone(), lift, word).await
                }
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

/// What an agents' machine does only at the word of the machine that made
/// it, as its refusal of any other asker says it ([`Shared::makers_word`]).
pub(super) struct ItsMakers<'a> {
    /// What it does so, as the words after its name: `lays and lifts
    /// its mark`.
    pub does: &'a str,
    /// What whoever asks at the machine itself is told to run at the
    /// machine that made it.
    pub asked_there: String,
    /// What its log calls the ask: `stay`.
    pub logged: &'a str,
}

/// The machine `name` as a command typed at the machine that made it names
/// it: itself where it is one plain word
/// ([`crate::ssh::shaped_as_a_machine`]), and `MACHINE` where it
/// isn't, since a command could read such a name as an option.
fn typed(name: &str) -> &str {
    if crate::ssh::shaped_as_a_machine(name) {
        name
    } else {
        "MACHINE"
    }
}

/// At whose word a mark is laid, and how that word is typed.
struct Word {
    /// The machine that asked, which made it.
    maker: String,
    /// The realm of the machine's node, which the command names.
    realm: String,
    /// The machine, as the command names it ([`typed`]).
    name: String,
    /// The name the machine's node goes by, which what stands names it
    /// by. It is kept beside the name as the command names it, which
    /// is `MACHINE` wherever a command can't type the name as it is.
    here: String,
}

/// Lays or lifts the mark as [`act`] does, away from the node's one
/// thread: it syncs a file or its folder, which a busy disk holds
/// for seconds, and every other ask of this node would wait on it.
///
/// # Errors
///
/// As [`act`] fails, or that its work stopped, with nothing known of
/// the mark.
async fn acted(links: PathBuf, lift: bool, word: Word) -> Result<Option<String>, String> {
    tokio::task::spawn_blocking(move || act(&links, lift, &word))
        .await
        .unwrap_or_else(|error| {
            Err(format!(
                "the laying or lifting of its mark stopped, so it may be laid or lifted \
                 or as it was: {error}"
            ))
        })
}

/// Lays the mark in `links` at the word `word` says, or lifts it
/// where `lift` says so, and reads it back: what stands after, as a
/// build passed on is refused by it ([`passed::stays`]).
///
/// # Errors
///
/// When the mark doesn't stand after it was laid, or stands after it
/// was lifted, with why and what stands.
fn act(links: &Path, lift: bool, word: &Word) -> Result<Option<String>, String> {
    let done = if lift {
        lifted(links)
    } else {
        laid(links, word)
    };
    let stands = passed::stays(links, &word.here);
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

/// Lays the mark in `links`, saying in it the machine that asked,
/// the command that asks it laid and the one that lifts it, each as
/// that machine types it ([`Word`]). One that stands already is
/// left as it is, whoever laid it: it holds as this would. The file
/// is synced, so a mark laid here stands after a power cut. One
/// that stood already is synced too, and is answered as standing
/// where that sync fails: whether it stands after a power cut is
/// as whoever laid it left it. Its folder
/// is not: a file's own sync keeps the name it was made under, and
/// a folder's would empty each file another writer renamed into it
/// unsynced ([`crate::lasting`]).
fn laid(links: &Path, word: &Word) -> io::Result<()> {
    let Word {
        maker, realm, name, ..
    } = word;
    std::fs::create_dir_all(links)?;
    let mark = links.join(passed::STAYS);
    let made = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&mark);
    let mut file = match made {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            // Whoever laid it may not have synced it. One that
            // can't be synced holds as it is, and is said so.
            let _ = crate::lasting::named(&mark);
            return Ok(());
        }
        Err(error) => return Err(error),
    };
    writeln!(
        file,
        "laid by this machine's node at the word of {maker}, which made it, as `mycelium \
         --realm {realm} stays {name}` asks there; `mycelium --realm {realm} stays {name} \
         --lift` from there, or removing this file, lifts it"
    )?;
    file.sync_all()
}

/// Lifts the mark in `links`, which may not stand, and syncs the
/// folder: a name taken out leaves no file to sync, and nothing but
/// its folder's sync or the file system's next commit keeps it out
/// after a power cut. That sync brings back empty a file renamed
/// into the folder unsynced, and none is: a take syncs each file
/// before it renames it here, and a link it renames here is kept
/// whole by the folder's sync.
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
