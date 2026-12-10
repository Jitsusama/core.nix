//! The person's stop of agents' starts, said where they work,
//! reaching the rooms that machine's links reach.
//!
//! The person stops agents starting sessions by one word at the node
//! of the machine they work at ([`Shared::starts_asked`]). A room's
//! node takes that word only from the machine that made it
//! ([`super::starts_of`]), so until 10 December 2026 whatever stopped
//! every room had to ask each by name, and again each time one
//! linked, and nothing kept which rooms the person had stopped by
//! name before, so a resume of them all lifted those too.
//!
//! So the node that takes the person's stop asks each machine a link
//! here reaches to stop with it, and each that links while the stop
//! stands as it links ([`crate::link::starts::Asks::taken_moved`]); it keeps
//! which it stopped, beside the stop's own mark, and at the person's
//! resume asks those and no other to start again, one out of reach
//! then as it links again. A room found stopped already, and one the
//! person says a word of by name while the stop stands, is left as
//! it is by both. The person's answer waits on no room, though the
//! asks are begun before it goes: a room unreached, or kept for
//! later, never turns their answer into a failure. Nothing is asked
//! by time: a room is asked as the person says their word and as a
//! link takes its asks, and never else.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use super::Shared;
use crate::starts_of::Ended;
use crate::store::Store;
use crate::take::told;
use crate::wire::StartsAct;

/// Whose word a room's starts stand by, as this node keeps it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Whose {
    /// This node stopped them with the person's stop said here, so
    /// the resume said here lets them go.
    Ours,
    /// The person said a word of them by name while the stop said
    /// here stood, so neither that stop nor its resume asks the room
    /// anything more.
    Theirs,
}

impl Whose {
    /// The word a line of the record begins with.
    const fn word(self) -> &'static str {
        match self {
            Self::Ours => "ours",
            Self::Theirs => "theirs",
        }
    }
}

/// What a room is owed now, by what is kept of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Owed {
    /// Its starts stopped with this machine's; `ours` where this
    /// node asked that of it before, so starts found stopped there
    /// are its own stop's.
    Stop { ours: bool },
    /// Its starts let go, which this node stopped.
    Resume,
}

/// What a word the person said of a room by name changed in the
/// record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ByName {
    /// The room is the person's by name from here on.
    Theirs,
    /// The room is owed no resume any more.
    Unowed,
}

/// What is kept, under one lock.
#[derive(Debug, Default)]
struct Kept {
    /// Whether the person's stop, said at this node, stands: a stop
    /// a room's node took from the machine that made it reaches no
    /// machine past it, since that machine asks each itself.
    reaching: bool,
    /// Each room a word is kept of.
    rooms: BTreeMap<String, Whose>,
    /// How many times the person's word here changed whether the
    /// stop stands, since this node started: what a room was asked
    /// under one is asked again under the next.
    said: u64,
    /// What each room was last put ([`Put`]): that link is put
    /// nothing more under that word, however the ask ended. Never
    /// written down: after a restart each room is asked once more
    /// as it links, and answers as it stands.
    asked: HashMap<String, Put>,
    /// Why the record couldn't be read as this node started, until
    /// it is said.
    unread: Option<String>,
}

/// The link a room was last put what it is owed through, and the
/// word it was put under. It is kept before the room is asked, so
/// where other links take their machines' asks while a room answers
/// nothing, the asks those takings begin find it put already and
/// put it nothing more: a silent room is asked once a link, not
/// once for each link any machine takes.
#[derive(Debug, Clone, Copy)]
struct Put {
    link: u64,
    said: u64,
    /// Whether the ask's ending said how the room stands, or that
    /// it takes none from here. Where it didn't, the person's next
    /// word here has the room asked once more, changed or not.
    known: bool,
}

/// The rooms the person's stop here reaches, kept beside the stop's
/// own mark.
#[derive(Debug)]
pub(super) struct Rooms {
    /// `starts.stopped.rooms` in the node's state folder: `stop`
    /// where the person's stop said here stands, then a line for
    /// each room, `ours MACHINE` or `theirs MACHINE`. A program able
    /// to write there could have a resume pass a room over or lift
    /// one, as it could lift the stop itself.
    file: PathBuf,
    kept: Mutex<Kept>,
    /// One turn a room, so a room is asked what it is owed, and a
    /// word the person says of it by name, one after another.
    turns: Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>,
    /// What asks each room as it links, once it is begun.
    watching: OnceLock<tokio::task::AbortHandle>,
}

/// Whether `machine` can be a line's last word: no room is named
/// with a space or a line's end, and such a name is kept by nothing
/// here, so it can write no line of another's.
fn named_plainly(machine: &str) -> bool {
    !machine.is_empty()
        && !machine
            .chars()
            .any(|one| one.is_whitespace() || one.is_control())
}

impl Rooms {
    /// The record kept in `file`, read back: a line it can't read
    /// is passed over alone, and a file it can't read at all leaves
    /// it empty, saying why once ([`Self::unread`]).
    pub(super) fn at(file: PathBuf) -> Self {
        let mut kept = Kept::default();
        match std::fs::read_to_string(&file) {
            Ok(lines) => {
                for line in lines.lines() {
                    match line.split_once(' ') {
                        None if line == "stop" => kept.reaching = true,
                        Some(("ours", machine)) if named_plainly(machine) => {
                            kept.rooms.insert(machine.to_owned(), Whose::Ours);
                        }
                        Some(("theirs", machine)) if named_plainly(machine) => {
                            kept.rooms.insert(machine.to_owned(), Whose::Theirs);
                        }
                        _ => {}
                    }
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => kept.unread = Some(error.to_string()),
        }
        if !kept.reaching {
            // A room is the person's by name only while the stop said
            // here stands ([`Self::reach`]), so a line that says so
            // with no stop standing says nothing.
            kept.rooms.retain(|_, whose| *whose == Whose::Ours);
        }
        Self {
            file,
            kept: Mutex::new(kept),
            turns: Mutex::default(),
            watching: OnceLock::new(),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Kept> {
        // A panic while holding the lock leaves the record as it was
        // before it, so carrying on with it is sound.
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Writes the record whole, beside its file and then over it, or
    /// takes the file away where nothing is left to keep.
    fn write(&self, kept: &Kept) -> io::Result<()> {
        if !kept.reaching && kept.rooms.is_empty() {
            return match std::fs::remove_file(&self.file) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
                _ => Ok(()),
            };
        }
        let mut lines = String::new();
        if kept.reaching {
            lines.push_str("stop\n");
        }
        for (machine, whose) in &kept.rooms {
            let _ = writeln!(lines, "{} {machine}", whose.word());
        }
        let beside = self.file.with_extension("rooms.new");
        std::fs::write(&beside, lines)?;
        std::fs::rename(&beside, &self.file)
    }

    /// Why the record couldn't be read as this node started, said
    /// once.
    fn unread(&self) -> Option<String> {
        self.lock().unread.take()
    }

    /// Keeps that the person's stop said here `stands` now. Their
    /// resume lets go every room that was theirs by name: that held
    /// only while the stop stood. A word that changes nothing, as a
    /// stop said twice, changes nothing here but this: a room whose
    /// last ask ended unknown is asked once more for it, and no
    /// other room is.
    fn reach(&self, stands: bool) -> io::Result<()> {
        let mut kept = self.lock();
        if kept.reaching == stands {
            kept.asked.retain(|_, put| put.known);
            return Ok(());
        }
        kept.reaching = stands;
        kept.said += 1;
        if !stands {
            kept.rooms.retain(|_, whose| *whose == Whose::Ours);
        }
        self.write(&kept)
    }

    /// What `machine`, reached by the link numbered `link`, is owed
    /// now, and the word it is owed under, kept from here as put to
    /// that link under that word: nothing where it was put so
    /// already, or the room is the person's by name, or nothing is
    /// kept of it and no stop stands. Asked under the room's turn,
    /// by the one that then asks it.
    fn owed(&self, machine: &str, link: u64) -> Option<(Owed, u64)> {
        let mut kept = self.lock();
        let said = kept.said;
        let put = |put: &Put| (put.link, put.said) == (link, said);
        if !named_plainly(machine) || kept.asked.get(machine).is_some_and(put) {
            return None;
        }
        let owed = match (kept.reaching, kept.rooms.get(machine)) {
            (_, Some(Whose::Theirs)) | (false, None) => return None,
            (true, whose) => Owed::Stop {
                ours: whose.is_some(),
            },
            (false, Some(Whose::Ours)) => Owed::Resume,
        };
        let known = false;
        (kept.asked).insert(machine.to_owned(), Put { link, said, known });
        Some((owed, said))
    }

    /// Keeps that how the ask put to `link` of `machine` under the
    /// word `said` ended is known, so the person's next word here
    /// asks it nothing more.
    fn known(&self, machine: &str, link: u64, said: u64) {
        let known = true;
        (self.lock().asked).insert(machine.to_owned(), Put { link, said, known });
    }

    /// Keeps `machine` as stopped by this node's word.
    fn ours(&self, machine: &str) -> io::Result<()> {
        let mut kept = self.lock();
        if kept.rooms.insert(machine.to_owned(), Whose::Ours) == Some(Whose::Ours) {
            return Ok(());
        }
        self.write(&kept)
    }

    /// Keeps nothing of `machine` any more, where it was this node's.
    fn let_go(&self, machine: &str) -> io::Result<()> {
        let mut kept = self.lock();
        if kept.rooms.get(machine) != Some(&Whose::Ours) {
            return Ok(());
        }
        kept.rooms.remove(machine);
        self.write(&kept)
    }

    /// Keeps that the person said a word of `machine`'s starts by
    /// name: theirs while the stop said here stands, and otherwise
    /// owed no resume of it any more. What that changed, and whether
    /// it was written down.
    fn by_name(&self, machine: &str) -> (Option<ByName>, io::Result<()>) {
        let mut kept = self.lock();
        if !named_plainly(machine) {
            return (None, Ok(()));
        }
        let changed = if kept.reaching {
            (kept.rooms.insert(machine.to_owned(), Whose::Theirs) != Some(Whose::Theirs))
                .then_some(ByName::Theirs)
        } else {
            kept.rooms.remove(machine).map(|_| ByName::Unowed)
        };
        let written = match changed {
            Some(_) => self.write(&kept),
            None => Ok(()),
        };
        (changed, written)
    }

    /// `machine`'s turn, held while it is asked anything of its
    /// starts from here.
    pub(super) fn turn(&self, machine: &str) -> Arc<tokio::sync::Mutex<()>> {
        let mut turns = self.turns.lock().unwrap_or_else(PoisonError::into_inner);
        Arc::clone(turns.entry(machine.to_owned()).or_default())
    }

    /// Ends the asking of each room as it links, with the node.
    pub(super) fn unwatched(&self) {
        if let Some(watching) = self.watching.get() {
            watching.abort();
        }
    }
}

impl<S: Store> Shared<S> {
    /// Takes the person's word, said at this node and done here
    /// already, that agents' starts are stopped (`stands`) or let
    /// go, to each room a link here reaches, and from now to each as
    /// it links. It waits for none of them.
    pub(super) fn rooms_reached(&self, stands: bool) {
        self.rooms_kept(self.rooms.reach(stands));
        self.rooms_watched();
        self.rooms_each_asked();
    }

    /// Begins, once, the asking of each room as a link takes its
    /// asks ([`crate::link::starts::Asks::taken_moved`]), and asks those
    /// reached as it begins: a node that starts with the stop
    /// standing asks each room as it links then too.
    pub(super) fn rooms_watched(&self) {
        self.rooms.watching.get_or_init(|| {
            let (watcher, mut moved) = (self.clone(), self.asks.taken_moved());
            let watching = tokio::spawn(async move {
                loop {
                    watcher.rooms_each_asked();
                    if moved.changed().await.is_err() {
                        break;
                    }
                }
            });
            watching.abort_handle()
        });
    }

    /// Asks each machine a link here reaches now what it is owed,
    /// each on a task of its own, so one that answers late holds
    /// back no other.
    fn rooms_each_asked(&self) {
        if let Some(why) = self.rooms.unread() {
            said!(
                "the rooms {}'s stop of agents' starts reached couldn't be read, so its \
                 resume lets none of them go, and each is asked as one never reached: {why}",
                self.machine
            );
        }
        for (machine, link) in self.asks.reached_by() {
            tokio::spawn(self.clone().room_asked(machine, link));
        }
    }

    /// Asks `machine`, reached by the link numbered `link`, what it
    /// is owed now ([`Rooms::owed`]), on its turn, and says in the
    /// log how that ended.
    ///
    /// While the person's stop said here stands, a room nothing is
    /// kept of is asked how its starts stand first. One that says
    /// they are stopped was stopped by another word, the person's by
    /// name before this stop, and is left to that word: the resume
    /// said here is not its resume. One that says they are allowed
    /// is kept as this node's and then asked to stop, kept first so
    /// a node that ends between the two still lets it go; it stays
    /// kept unless the room says it stopped nothing. Once no stop
    /// stands, each room kept as this node's is asked to start
    /// again and let go where it says it does.
    ///
    /// A link is put what its room is owed once under one word,
    /// however that ended. A room whose ask went unanswered or
    /// found no link is asked again as it next links itself, or at
    /// the person's next word here: by nothing else, not by
    /// another machine's linking, and never by time.
    async fn room_asked(self, machine: String, link: u64) {
        let turn = self.rooms.turn(&machine);
        let _turn = turn.lock().await;
        let Some((owed, said)) = self.rooms.owed(&machine, link) else {
            return;
        };
        let (here, named) = (&self.machine, told::plain(&machine));
        let known = match owed {
            Owed::Stop { ours } => match self.asked_of(&machine, StartsAct::List).await {
                Ended::Stopped { .. } => {
                    if !ours {
                        said!(
                            "starts of {named} stood stopped as {here}'s stop reached it, so \
                             they are left to the word that stopped them, and {here}'s \
                             resume leaves them stopped"
                        );
                    }
                    true
                }
                Ended::Allowed { .. } => {
                    self.rooms_kept(self.rooms.ours(&machine));
                    match self.asked_of(&machine, StartsAct::Stop).await {
                        Ended::Stopped { .. } => {
                            said!(
                                "starts of {named} stopped with {here}'s, which the person \
                                 stopped"
                            );
                            true
                        }
                        unknown @ Ended::Unknown { .. } => {
                            self.room_unstopped(&named, &unknown);
                            false
                        }
                        refused => {
                            self.rooms_kept(self.rooms.let_go(&machine));
                            self.room_unstopped(&named, &refused);
                            !matches!(refused, Ended::Unreached { .. })
                        }
                    }
                }
                unlisted => {
                    self.room_unstopped(&named, &unlisted);
                    !matches!(unlisted, Ended::Unknown { .. } | Ended::Unreached { .. })
                }
            },
            Owed::Resume => match self.asked_of(&machine, StartsAct::Resume).await {
                Ended::Allowed { .. } => {
                    self.rooms_kept(self.rooms.let_go(&machine));
                    said!("starts of {named} resumed with {here}'s, which stopped them");
                    true
                }
                kept => {
                    said!(
                        "starts of {named} couldn't be resumed with {here}'s, which stopped \
                         them, so they stay stopped there until it next links or the person \
                         resumes them by name: {}{}",
                        kept.word(),
                        how(&kept)
                    );
                    !matches!(kept, Ended::Unknown { .. } | Ended::Unreached { .. })
                }
            },
        };
        if known {
            self.rooms.known(&machine, link, said);
        }
    }

    /// Says that the room said as `named` isn't known stopped with
    /// this machine's starts, and how its ask `ended`.
    fn room_unstopped(&self, named: &str, ended: &Ended) {
        said!(
            "starts of {named} aren't known stopped with {}'s, which the person stopped, so \
             agents there may start sessions still; it is asked again as it next links: {}{}",
            self.machine,
            ended.word(),
            how(ended)
        );
    }

    /// Takes to the record that the person asked `act` of
    /// `machine`'s starts by name and the room was asked it, however
    /// that `ended` past its being put to the link: from then the
    /// room is theirs by name while the stop said here stands, and
    /// otherwise owed no resume of it. A list changes nothing.
    pub(super) fn room_said_by_name(&self, machine: &str, act: StartsAct, ended: &Ended) {
        let put = matches!(
            ended,
            Ended::Stopped { .. } | Ended::Allowed { .. } | Ended::Unknown { .. }
        );
        if matches!(act, StartsAct::List) || !put {
            return;
        }
        let (changed, written) = self.rooms.by_name(machine);
        let (here, named) = (&self.machine, told::plain(machine));
        match changed {
            Some(ByName::Theirs) => said!(
                "starts of {named} are the person's by name while {here}'s stop stands: \
                 neither it nor its resume asks {named} anything more"
            ),
            Some(ByName::Unowed) => said!(
                "starts of {named} are owed no resume of {here}'s any more: the person said \
                 a word of them by name"
            ),
            None => {}
        }
        self.rooms_kept(written);
    }

    /// Says where the record of the rooms reached couldn't be
    /// written down. What this node does goes on from what it holds,
    /// so only a restart reads the older record.
    fn rooms_kept(&self, written: io::Result<()>) {
        if let Err(error) = written {
            said!(
                "the rooms {}'s stop of agents' starts reached couldn't be written down, so \
                 a node started again here reads them as they were written last: {error}",
                self.machine
            );
        }
    }
}

/// Why an ask ended as it did, as a log line says it after the
/// ending's word: nothing where it says none.
fn how(ended: &Ended) -> String {
    ended
        .why()
        .map_or_else(String::new, |why| format!(": {}", told::plain(why)))
}
