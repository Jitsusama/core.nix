//! The person's stop of agents' starts, said where they work,
//! reaching the machines that machine's links reach.
//!
//! The person stops agents starting sessions by one word at the node
//! of the machine they work at ([`Shared::starts_asked`]). A worker
//! machine's node takes that word only from the machine that made it
//! ([`super::starts_of`]), so until 10 December 2026 whatever stopped
//! every machine had to ask each by name, and again each time one
//! linked, and nothing kept which machines the person had stopped by
//! name before, so a resume of them all lifted those too.
//!
//! So the node that takes the person's stop asks each machine a link
//! here reaches to stop with it, and each that links while the stop
//! stands as it links ([`crate::link::starts::Asks::taken_moved`]); it keeps
//! which it stopped, beside the stop's own mark, and at the person's
//! resume asks those and no other to start again, one out of reach
//! then as it links again. A machine found stopped already, and one the
//! person says a word of by name while the stop stands, is left as
//! it is by both. The person's answer waits on no machine, though the
//! asks are begun before it goes: a machine unreached, or kept for
//! later, never turns their answer into a failure. Nothing is asked
//! by time: a machine is asked as the person says their word and as a
//! link takes its asks, and never else.
//!
//! The person's answer names each machine the stop has to do with
//! and how it stands there ([`Machines::listed`]), so a machine the stop
//! hasn't reached is named to them and not to the log alone: the
//! stop's own answer says each is asked, and their list says how
//! each ask ended. A machine made here that no link reaches is
//! asked nothing, and is named too, from the book of its makes, as
//! not known stopped ([`super::machines_made`]). One that book holds
//! gone for good, that no link reaches, is named no more and kept
//! no more ([`Machines::forget`]): a machine released links no more,
//! so nothing could ask it to stop or to start again.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use super::Shared;
use super::unfenced_asking::Asks;
use crate::starts_of::{Ended, Reached, Short, Stands};
use crate::store::Store;
use crate::take::told;
use crate::wire::StartsAct;

// Beside this file and not below it: a folder named for this file
// would give the new one a path that holds a word the crate is
// leaving.
#[path = "stop_record.rs"]
mod stop_record;
use stop_record::Unkept;
#[path = "stopped_said_by.rs"]
pub(super) mod said_by;

/// How a write of the record ended: whole, or short ([`Unkept`]).
type Written = Result<(), Unkept>;

/// Whose word a machine's starts stand by, as this node keeps it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Whose {
    /// This node stopped them with the person's stop said here, so
    /// the resume said here lets them go.
    Ours,
    /// The person said a word of them by name while the stop said
    /// here stood, so neither that stop nor its resume asks the machine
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

/// What a machine is owed now, by what is kept of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Owed {
    /// Its starts stopped with this machine's; `ours` where this
    /// node asked that of it before, so starts found stopped there
    /// are its own stop's.
    Stop { ours: bool },
    /// Its starts let go, which this node stopped.
    Resume,
}

/// What a word the person said of a machine by name changed in the
/// record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ByName {
    /// The machine is the person's by name from here on.
    Theirs,
    /// The machine is owed no resume any more.
    Unowed,
}

/// How the ask last put to a machine fared, which the person's list
/// names ([`Machines::listed`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fared {
    /// Put to the machine's link, and not ended.
    Asking,
    /// The machine said its starts are stopped, at this node's word
    /// now or before.
    Ours,
    /// The machine said its starts stood stopped, by another word.
    Left,
    /// The machine said its starts are let go.
    LetGo,
    /// The ask ended without the machine's saying so, in `word`
    /// ([`Ended::word`]); `again` where that says nothing of the
    /// machine, as an ask unanswered or put to no link, so the
    /// person's next word here has it asked once more.
    Untold { word: &'static str, again: bool },
}

impl Fared {
    /// An ask that `ended` without the machine's saying what was hoped
    /// of it.
    const fn untold(ended: &Ended) -> Self {
        let again = matches!(ended, Ended::Unknown { .. } | Ended::Unreached { .. });
        let word = ended.word();
        Self::Untold { word, again }
    }

    /// Whether the ask's ending said how the machine stands, or that
    /// it takes none from here.
    const fn known(self) -> bool {
        !matches!(self, Self::Asking | Self::Untold { again: true, .. })
    }

    /// The word the ask ended in, where the machine didn't say what
    /// was hoped of it.
    fn word(self) -> Option<String> {
        match self {
            Self::Untold { word, .. } => Some(word.to_owned()),
            _ => None,
        }
    }
}

/// What is kept, under one lock.
#[derive(Debug, Default)]
struct Kept {
    /// Whether the person's stop, said at this node, stands: a stop
    /// a made machine's node took from its maker reaches no machine
    /// past it, since that maker asks each itself.
    reaching: bool,
    /// Each machine a word is kept of.
    machines: BTreeMap<String, Whose>,
    /// How many times the person's word here changed whether the
    /// stop stands, since this node started: what a machine was asked
    /// under one is asked again under the next.
    said: u64,
    /// What each machine was last put ([`Put`]): that link is put
    /// nothing more under that word, however the ask ended. Never
    /// written down: after a restart each machine is asked once more
    /// as it links, and answers as it stands.
    asked: HashMap<String, Put>,
    /// Why the record couldn't be read as this node started, until
    /// it is said.
    unread: Option<String>,
}

/// The link a machine was last put what it is owed through, and the
/// word it was put under. It is kept before the machine is asked, so
/// where other links take their machines' asks while a machine answers
/// nothing, the asks those takings begin find it put already and
/// put it nothing more: a silent machine is asked once a link, not
/// once for each link any machine takes.
#[derive(Debug, Clone, Copy)]
struct Put {
    link: u64,
    said: u64,
    /// How the ask fared. Where its ending didn't say how the machine
    /// stands, or that it takes none from here ([`Fared::known`]),
    /// the person's next word here has the machine asked once more,
    /// changed or not.
    fared: Fared,
}

/// The machines the person's stop here reaches, kept beside the stop's
/// own mark.
#[derive(Debug)]
pub(super) struct Machines {
    /// `starts.stopped.rooms` in the node's state folder: `stop`
    /// where the person's stop said here stands, then a line for
    /// each machine, `ours MACHINE` or `theirs MACHINE`. A program able
    /// to write there could have a resume pass a machine over or lift
    /// one, as it could lift the stop itself. The record is read
    /// from the name a later build keeps it under where that stands
    /// ([`stop_record::read`]), and written under this one alone.
    file: PathBuf,
    kept: Mutex<Kept>,
    /// One turn a machine, so a machine is asked what it is owed, and a
    /// word the person says of it by name, one after another.
    turns: Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>,
    /// What asks each machine as it links, once it is begun.
    watching: OnceLock<tokio::task::AbortHandle>,
    /// What is kept of the reads of the book of the machines made
    /// here, begun for the person's answer
    /// ([`Shared::made_standing`]).
    pub(super) reads: super::machines_made::Reads,
}

/// Whether `machine` can be a line's last word: no machine is named
/// with a space or a line's end, and such a name is kept by nothing
/// here, so it can write no line of another's.
fn named_plainly(machine: &str) -> bool {
    !machine.is_empty()
        && !machine
            .chars()
            .any(|one| one.is_whitespace() || one.is_control())
}

impl Machines {
    /// The record kept in `file`, read back, or the one kept under
    /// its later name where that stands ([`stop_record::read`]): a
    /// line it can't read is passed over alone, and a file it can't
    /// read at all leaves it empty, saying which and why once
    /// ([`Self::unread`]).
    pub(super) fn at(file: PathBuf) -> Self {
        let mut kept = Kept::default();
        match stop_record::read(&file) {
            Ok(Some(lines)) => {
                for line in lines.lines() {
                    match line.split_once(' ') {
                        None if line == "stop" => kept.reaching = true,
                        Some(("ours", machine)) if named_plainly(machine) => {
                            kept.machines.insert(machine.to_owned(), Whose::Ours);
                        }
                        Some(("theirs", machine)) if named_plainly(machine) => {
                            kept.machines.insert(machine.to_owned(), Whose::Theirs);
                        }
                        _ => {}
                    }
                }
            }
            Ok(None) => {}
            Err(why) => kept.unread = Some(why),
        }
        if !kept.reaching {
            // A machine is the person's by name only while the stop said
            // here stands ([`Self::reach`]), so a line that says so
            // with no stop standing says nothing.
            kept.machines.retain(|_, whose| *whose == Whose::Ours);
        }
        Self {
            file,
            kept: Mutex::new(kept),
            turns: Mutex::default(),
            watching: OnceLock::new(),
            reads: super::machines_made::Reads::default(),
        }
    }

    /// Whether the person's stop said here stands as one that
    /// reaches the machines.
    fn reaching(&self) -> bool {
        self.lock().reaching
    }

    fn lock(&self) -> MutexGuard<'_, Kept> {
        // A panic while holding the lock leaves the record as it was
        // before it, so carrying on with it is sound.
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Writes the record whole, beside its file and then over it, or
    /// takes the file away where nothing is left to keep. Either
    /// way the one under the later name is taken away after
    /// ([`stop_record::later_gone`]), so what is read back is never
    /// older than this, but by a node stopped between the two.
    fn write(&self, kept: &Kept) -> Written {
        if !kept.reaching && kept.machines.is_empty() {
            stop_record::gone(&self.file)?;
            return stop_record::later_gone(&self.file);
        }
        let mut lines = String::new();
        if kept.reaching {
            lines.push_str("stop\n");
        }
        for (machine, whose) in &kept.machines {
            let _ = writeln!(lines, "{} {machine}", whose.word());
        }
        let beside = self.file.with_extension("rooms.new");
        std::fs::write(&beside, lines)?;
        std::fs::rename(&beside, &self.file)?;
        stop_record::later_gone(&self.file)
    }

    /// Which file of the record couldn't be read as this node
    /// started, and why, said once.
    fn unread(&self) -> Option<String> {
        self.lock().unread.take()
    }

    /// Keeps that the person's stop said here `stands` now. Their
    /// resume lets go every machine that was theirs by name: that held
    /// only while the stop stood. A word that changes nothing, as a
    /// stop said twice, changes nothing here but this: a machine whose
    /// last ask ended unknown is asked once more for it, and no
    /// other machine is.
    fn reach(&self, stands: bool) -> Written {
        let mut kept = self.lock();
        if kept.reaching == stands {
            kept.asked.retain(|_, put| put.fared.known());
            return Ok(());
        }
        kept.reaching = stands;
        kept.said += 1;
        if !stands {
            kept.machines.retain(|_, whose| *whose == Whose::Ours);
        }
        self.write(&kept)
    }

    /// What `machine`, reached by the link numbered `link`, is owed
    /// now, and the word it is owed under, kept from here as put to
    /// that link under that word: nothing where it was put so
    /// already, or the machine is the person's by name, or nothing is
    /// kept of it and no stop stands. Asked under the machine's turn,
    /// by the one that then asks it.
    fn owed(&self, machine: &str, link: u64) -> Option<(Owed, u64)> {
        let mut kept = self.lock();
        let said = kept.said;
        let put = |put: &Put| (put.link, put.said) == (link, said);
        if !named_plainly(machine) || kept.asked.get(machine).is_some_and(put) {
            return None;
        }
        let owed = match (kept.reaching, kept.machines.get(machine)) {
            (_, Some(Whose::Theirs)) | (false, None) => return None,
            (true, whose) => Owed::Stop {
                ours: whose.is_some(),
            },
            (false, Some(Whose::Ours)) => Owed::Resume,
        };
        let fared = Fared::Asking;
        (kept.asked).insert(machine.to_owned(), Put { link, said, fared });
        Some((owed, said))
    }

    /// Keeps how the ask put to `link` of `machine` under the word
    /// `said` `fared`. One whose ending is known is kept whatever
    /// stands, so the person's next word here asks the machine nothing
    /// more; one whose ending isn't is kept only where the machine
    /// still stands as put so, since the person's word said again
    /// meanwhile has it asked once more.
    fn fared(&self, machine: &str, link: u64, said: u64, fared: Fared) {
        let mut kept = self.lock();
        let put = Put { link, said, fared };
        if fared.known() {
            kept.asked.insert(machine.to_owned(), put);
        } else if let Some(stands) = (kept.asked.get_mut(machine))
            .filter(|stands| (stands.link, stands.said) == (link, said))
        {
            *stands = put;
        }
    }

    /// How the person's stop said here, or its resume, stands with
    /// each machine it has to do with, in the order of their names:
    /// while the stop stands, each machine `reached` now, by the
    /// link numbered so, each put an ask under that stop, in reach
    /// still or not, each this machine `made` that its book holds
    /// standing, linked yet or not, and each machine a word is kept
    /// of; once it is resumed, each machine still owed that resume;
    /// and so none where no stop was said and nothing is kept.
    ///
    /// A machine reads by how the ask last put to it under the word
    /// that stands fared, which is kept in memory alone. So a
    /// machine reached by another link than it was put through, or
    /// put nothing yet, reads as asked, which it is about to be;
    /// and a machine kept by a node before this one, or made here and
    /// not linked since the stop, with no link to ask it through,
    /// reads as not known stopped. One gone out of reach since it
    /// answered reads by that answer still, however old.
    fn listed(&self, reached: &[(String, u64)], made: &[String]) -> Vec<Reached> {
        let kept = self.lock();
        let links: HashMap<&str, u64> = (reached.iter())
            .map(|(machine, link)| (machine.as_str(), *link))
            .collect();
        let mut machines: BTreeSet<&str> = kept.machines.keys().map(String::as_str).collect();
        if kept.reaching {
            let put = (kept.asked.iter()).filter(|(_, put)| put.said == kept.said);
            machines.extend(put.map(|(machine, _)| machine.as_str()));
            machines.extend(links.keys());
            machines.extend(made.iter().map(String::as_str));
        }
        let stands = |machine: &str| {
            let fared = (kept.asked.get(machine))
                .filter(|put| put.said == kept.said)
                .filter(|put| links.get(machine).is_none_or(|link| *link == put.link))
                .map(|put| put.fared);
            let untold = |word: &str| (Stands::Untold, Some(word.to_owned()));
            let (stands, ended) = match (kept.reaching, kept.machines.get(machine)) {
                (_, Some(Whose::Theirs)) => (Stands::ByName, None),
                (false, None) => return None,
                (false, Some(Whose::Ours)) => (Stands::StoppedStill, fared.and_then(Fared::word)),
                (true, _) => match fared {
                    Some(Fared::Ours) => (Stands::Stopped, None),
                    Some(Fared::Left) => (Stands::Left, None),
                    Some(told @ Fared::Untold { .. }) => (Stands::Untold, told.word()),
                    // No ask of this node's is put a machine named
                    // so ([`Self::owed`]).
                    _ if !named_plainly(machine) => untold("unasked"),
                    // None is let go under a stop that stands: that
                    // ending is a resume's, put under another word.
                    Some(Fared::Asking | Fared::LetGo) => (Stands::Asking, None),
                    None if links.contains_key(machine) => (Stands::Asking, None),
                    None => untold("unreached"),
                },
            };
            let machine = machine.to_owned();
            Some(Reached {
                machine,
                stands,
                ended,
            })
        };
        machines.into_iter().filter_map(stands).collect()
    }

    /// Keeps `machine` as stopped by this node's word.
    fn ours(&self, machine: &str) -> Written {
        let mut kept = self.lock();
        if kept.machines.insert(machine.to_owned(), Whose::Ours) == Some(Whose::Ours) {
            return Ok(());
        }
        self.write(&kept)
    }

    /// Keeps nothing of `machine` any more, where it was this node's.
    fn let_go(&self, machine: &str) -> Written {
        let mut kept = self.lock();
        if kept.machines.get(machine) != Some(&Whose::Ours) {
            return Ok(());
        }
        kept.machines.remove(machine);
        self.write(&kept)
    }

    /// Whether a word is kept of any machine: with no stop standing,
    /// of one owed its resume.
    fn keeps(&self) -> bool {
        !self.lock().machines.is_empty()
    }

    /// Keeps nothing more of each machine in `gone`, which the book
    /// holds gone for good, that no link in `reached` reaches now:
    /// neither a word of it nor what it was last put. Which those
    /// are, in the order of their names, and whether the record,
    /// where it changed, was written down. One a link reaches
    /// still, as where its release failed, answers for itself and
    /// stays.
    ///
    /// Taken under no machine's turn, since the person's answer waits
    /// on none: an ask of such a machine out as this runs may keep it
    /// again where the machine answered before its link went, and the
    /// next answer lets that go.
    fn forget(&self, gone: &BTreeSet<String>, reached: &[(String, u64)]) -> (Vec<String>, Written) {
        let mut kept = self.lock();
        let linked = |machine: &str| reached.iter().any(|(one, _)| one == machine);
        let forgotten: BTreeSet<String> = (kept.machines.keys())
            .chain(kept.asked.keys())
            .filter(|machine| gone.contains(*machine) && !linked(machine))
            .cloned()
            .collect();
        let before = kept.machines.len();
        for machine in &forgotten {
            kept.machines.remove(machine);
            kept.asked.remove(machine);
        }
        let written = if kept.machines.len() == before {
            Ok(())
        } else {
            self.write(&kept)
        };
        (forgotten.into_iter().collect(), written)
    }

    /// Keeps that the person said a word of `machine`'s starts by
    /// name: theirs while the stop said here stands, and otherwise
    /// owed no resume of it any more. What that changed, and whether
    /// it was written down.
    fn by_name(&self, machine: &str) -> (Option<ByName>, Written) {
        let mut kept = self.lock();
        if !named_plainly(machine) {
            return (None, Ok(()));
        }
        let changed = if kept.reaching {
            (kept.machines.insert(machine.to_owned(), Whose::Theirs) != Some(Whose::Theirs))
                .then_some(ByName::Theirs)
        } else {
            kept.machines.remove(machine).map(|_| ByName::Unowed)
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

    /// Ends the asking of each machine as it links, with the node.
    pub(super) fn unwatched(&self) {
        if let Some(watching) = self.watching.get() {
            watching.abort();
        }
    }
}

impl<S: Store> Shared<S> {
    /// Takes the person's word, said at this node and done here
    /// already, that agents' starts are stopped (`stands`) or let
    /// go, to each machine a link here reaches, and from now to each as
    /// it links. It waits for none of them.
    pub(super) fn machines_reached(&self, stands: bool) {
        self.machines_kept(self.machines_stopped.reach(stands));
        self.machines_watched();
        self.machines_each_asked();
    }

    /// Begins, once, the asking of each machine as a link takes its
    /// asks ([`crate::link::starts::Asks::taken_moved`]), and asks those
    /// reached as it begins: a node that starts with the stop
    /// standing asks each machine as it links then too.
    pub(super) fn machines_watched(&self) {
        self.machines_stopped.watching.get_or_init(|| {
            let (watcher, mut moved) = (self.clone(), self.asks.taken_moved());
            let watching = tokio::spawn(async move {
                loop {
                    watcher.machines_each_asked();
                    if moved.changed().await.is_err() {
                        break;
                    }
                }
            });
            watching.abort_handle()
        });
    }

    /// How the person's stop said here, or its resume, stands with
    /// each machine it has to do with ([`Machines::listed`]), as their
    /// answer names them: while the stop stands, the machines this
    /// node made among them, as its book holds them standing, since
    /// one no link has reached is asked nothing and known nowhere
    /// else. Where the book can't be read, or not in the time the
    /// answer is held for it, or not whole, the answer names the
    /// rest, with what the last read that read the book named, and
    /// says in one word that they may be fewer than the machines
    /// made ([`Shared::made_standing`]): the person's word is done
    /// and answered whatever the book is. No stop standing, no such
    /// word is said, and the book is read only while a machine is owed
    /// a resume, for the machines gone for good alone
    /// ([`Shared::made_gone`]).
    ///
    /// What is kept of a machine the book holds gone for good, that
    /// no link reaches, is let go before the answer is made
    /// ([`Machines::forget`]), and the log says so once of each: the
    /// answer names it no more, under the stop or after the resume.
    pub(super) async fn machines_listed(&self) -> (Vec<Reached>, Option<Short>) {
        let (made, short, gone) = if self.machines_stopped.reaching() {
            self.made_standing().await
        } else if self.machines_stopped.keeps() {
            (Vec::new(), None, self.made_gone().await)
        } else {
            (Vec::new(), None, BTreeSet::new())
        };
        let reached = self.asks.reached_by();
        let (forgotten, written) = self.machines_stopped.forget(&gone, &reached);
        let here = &self.machine;
        for machine in forgotten {
            let named = told::plain(&machine);
            said!(
                "starts of {named} are kept no more as stopped with {here}'s or owed its \
                 resume: {here}'s book holds {named} released, none made under its name \
                 since, and no link reaches it"
            );
        }
        self.machines_kept(written);
        (self.machines_stopped.listed(&reached, &made), short)
    }

    /// Asks each machine a link here reaches now what it is owed,
    /// each on a task of its own, so one that answers late holds
    /// back no other.
    fn machines_each_asked(&self) {
        if let Some(why) = self.machines_stopped.unread() {
            said!(
                "the rooms {}'s stop of agents' starts reached couldn't be read, so its \
                 resume lets none of them go, and each is asked as one never reached: {why}",
                self.machine
            );
        }
        for (machine, link) in self.asks.reached_by() {
            tokio::spawn(self.clone().machine_asked(machine, link));
        }
    }

    /// Asks `machine`, reached by the link numbered `link`, what it
    /// is owed now ([`Machines::owed`]), on its turn, and says in the
    /// log how that ended.
    ///
    /// While the person's stop said here stands, a machine nothing is
    /// kept of is asked how its starts stand first. One that says
    /// they are stopped was stopped by another word, the person's by
    /// name before this stop, and is left to that word: the resume
    /// said here is not its resume. One that says they are allowed
    /// is kept as this node's and then asked to stop, kept first so
    /// a node that ends between the two still lets it go; it stays
    /// kept unless the machine says it stopped nothing. Once no stop
    /// stands, each machine kept as this node's is asked to start
    /// again and let go where it says it does.
    ///
    /// A link is put what its machine is owed once under one word,
    /// however that ended. A machine whose ask went unanswered or
    /// found no link is asked again as it next links itself, or at
    /// the person's next word here: by nothing else, not by
    /// another machine's linking, and never by time.
    async fn machine_asked(self, machine: String, link: u64) {
        let turn = self.machines_stopped.turn(&machine);
        let _turn = turn.lock().await;
        let Some((owed, said)) = self.machines_stopped.owed(&machine, link) else {
            return;
        };
        let (here, named) = (&self.machine, told::plain(&machine));
        let fared = match owed {
            Owed::Stop { ours } => match self.asked_of(&machine, StartsAct::List).await {
                Ended::Stopped { .. } if ours => Fared::Ours,
                Ended::Stopped { .. } => {
                    said!(
                        "starts of {named} stood stopped as {here}'s stop reached it, so \
                         they are left to the word that stopped them, and {here}'s \
                         resume leaves them stopped"
                    );
                    Fared::Left
                }
                Ended::Allowed { .. } => {
                    self.machines_kept(self.machines_stopped.ours(&machine));
                    match self.asked_of(&machine, StartsAct::Stop).await {
                        Ended::Stopped { .. } => {
                            said!(
                                "starts of {named} stopped with {here}'s, which the person \
                                 stopped"
                            );
                            Fared::Ours
                        }
                        unknown @ Ended::Unknown { .. } => {
                            self.machine_unstopped(&named, &unknown);
                            Fared::untold(&unknown)
                        }
                        refused => {
                            self.machines_kept(self.machines_stopped.let_go(&machine));
                            self.machine_unstopped(&named, &refused);
                            Fared::untold(&refused)
                        }
                    }
                }
                unlisted => {
                    self.machine_unstopped(&named, &unlisted);
                    Fared::untold(&unlisted)
                }
            },
            Owed::Resume => match self.asked_of(&machine, StartsAct::Resume).await {
                Ended::Allowed { .. } => {
                    self.machines_kept(self.machines_stopped.let_go(&machine));
                    said!("starts of {named} resumed with {here}'s, which stopped them");
                    Fared::LetGo
                }
                kept => {
                    said!(
                        "starts of {named} couldn't be resumed with {here}'s, which stopped \
                         them, so they stay stopped there until it next links or the person \
                         resumes them by name: {}{}",
                        kept.word(),
                        how(&kept)
                    );
                    Fared::untold(&kept)
                }
            },
        };
        self.machines_stopped.fared(&machine, link, said, fared);
    }

    /// Says that the worker machine said as `named` isn't known
    /// stopped with this machine's starts, and how its ask `ended`.
    fn machine_unstopped(&self, named: &str, ended: &Ended) {
        said!(
            "starts of {named} aren't known stopped with {}'s, which the person stopped, so \
             agents there may start sessions still; it is asked again as it next links: {}{}",
            self.machine,
            ended.word(),
            how(ended)
        );
    }

    /// Takes to the record that `by` asked `act` of `machine`'s
    /// starts by name and the machine was asked it, however
    /// that `ended` past its being put to the link: from then the
    /// machine is theirs by name while the stop said here stands, and
    /// otherwise owed no resume of it. A list changes nothing.
    pub(super) fn machine_said_by_name(
        &self,
        machine: &str,
        (act, by): (StartsAct, Asks),
        ended: &Ended,
    ) {
        let put = matches!(
            ended,
            Ended::Stopped { .. } | Ended::Allowed { .. } | Ended::Unknown { .. }
        );
        if matches!(act, StartsAct::List) || !put {
            return;
        }
        let (changed, written) = self.machines_stopped.by_name(machine);
        let (here, named) = (&self.machine, told::plain(machine));
        match changed {
            Some(ByName::Theirs) => said!(
                "starts of {named} are {} by name while {here}'s stop stands: \
                 neither it nor its resume asks {named} anything more",
                by.whose()
            ),
            Some(ByName::Unowed) => said!(
                "starts of {named} are owed no resume of {here}'s any more: {} said \
                 a word of them by name",
                by.who()
            ),
            None => {}
        }
        self.machines_kept(written);
    }

    /// Says where the record of the machines reached couldn't be
    /// written down, or was and the file under its later name
    /// couldn't be taken away after. What this node does goes on
    /// from what it holds, so only a restart reads the older record.
    fn machines_kept(&self, written: Written) {
        match written {
            Ok(()) => {}
            Err(Unkept::Unwritten(error)) => said!(
                "the rooms {}'s stop of agents' starts reached couldn't be written down, so \
                 a node started again here reads them as they were written last: {error}",
                self.machine
            ),
            Err(Unkept::Stands(later, error)) => said!(
                "the machines {}'s stop of agents' starts reached were written down, but {} \
                 beside them couldn't be taken away, so a node started again here reads that \
                 in their place: {error}",
                self.machine,
                later.display()
            ),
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
