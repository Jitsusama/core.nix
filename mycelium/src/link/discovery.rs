//! Discovery: which machines a node should link with, as they are found.
//! Today that is a list given to the node ([`Listed`]), and a file of
//! more read again as it runs ([`Filed`]); machines found on the network,
//! or made by a provider, plug in behind the same trait.
//!
//! Long because its tests, nearly half of it, stand in for each way a links
//! file is written, rewritten and refused while the node reads it.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{mpsc, watch};

use self::lines::Lines;
use self::woken::Woken;
use super::dial::{Dial, Lined, Program, Ssh, Way, runs::Dialled};
use super::reached::unborne;
use super::ways::{self, Heard, Unkept};
use crate::share::exchange::Places;

#[cfg(test)]
mod as_changed;
mod lines;
mod woken;

/// Tells a node of each machine to link with.
pub trait Discovery: Send + 'static {
    /// How each found machine is dialled.
    type Dial: Dial;

    /// Each machine as it is found; a machine found again is a new dial.
    fn found(self) -> mpsc::UnboundedReceiver<Found<Self::Dial>>;

    /// The files it reads machines from again and again, where it reads
    /// any: one that can't be read names none, which is not its lines
    /// taken out.
    fn files(&self) -> Vec<PathBuf> {
        Vec::new()
    }
}

/// A machine to link with, as it was found, and how what found it still
/// names it.
#[derive(Debug)]
pub struct Found<D> {
    /// How it is dialled.
    pub dial: D,
    /// Whether what found it names it still, and since which write.
    pub named: Named,
}

/// How a found machine is named still: for good, as one named up front
/// is, or by a file, which may take it out, ending its link, or change
/// its text, which names again a machine its provider said is stopped.
#[derive(Debug, Clone)]
pub struct Named(Option<watch::Receiver<Option<u64>>>);

impl Named {
    /// A machine named for as long as the node runs.
    #[must_use]
    pub fn for_good() -> Self {
        Self(None)
    }

    /// Whether a file names the machine, which may take it out again;
    /// not so for one named for good.
    #[must_use]
    pub fn by_a_file(&self) -> bool {
        self.0.is_some()
    }

    /// The write of what names it that names it now, which only grows;
    /// none for one named for good, or no longer named.
    #[must_use]
    pub fn write(&self) -> u64 {
        self.0
            .as_ref()
            .and_then(|named| *named.borrow())
            .unwrap_or_default()
    }

    /// Waits until what named the machine no longer does, which for one
    /// named for good, or by a file the node no longer reads, is never.
    pub async fn unnamed(&self) {
        let Some(named) = &self.0 else {
            return std::future::pending().await;
        };
        if named.clone().wait_for(Option::is_none).await.is_err() {
            std::future::pending::<()>().await;
        }
    }

    /// Waits until the machine is named by a write later than `after`,
    /// which for one named for good is never, nor for one no longer
    /// named, whose link ends instead.
    pub async fn afresh(&self, after: u64) {
        let Some(named) = &self.0 else {
            return std::future::pending().await;
        };
        let later = |write: &Option<u64>| write.is_some_and(|write| write > after);
        if named.clone().wait_for(later).await.is_err() {
            std::future::pending::<()>().await;
        }
    }

    /// This, the note under its line saying its machine is stopped
    /// as the write that names it now named it.
    #[must_use]
    pub fn said_stopped(self) -> Self {
        todo!()
    }

    /// Whether the note under the machine's line says it is stopped:
    /// it said so as the line was named ([`Self::said_stopped`]), and
    /// nothing has named the line afresh since, which that note
    /// changing does. So a way noted stopped is dialled by whatever
    /// names it afresh, and is noted so no longer.
    #[must_use]
    pub fn noted_stopped(&self) -> bool {
        todo!()
    }

    /// What names the machine afresh, as a log says it.
    #[must_use]
    pub fn afresh_by(&self) -> &'static str {
        if self.0.is_some() {
            "the text of the file that names it changes"
        } else {
            "the node starts again"
        }
    }
}

/// What names a found machine, to say it is named afresh or no longer.
#[derive(Debug)]
pub struct Naming(watch::Sender<Option<u64>>);

impl Naming {
    /// Says the machine is named by `write`.
    pub fn afresh(&self, write: u64) {
        self.0.send_replace(Some(write));
    }

    /// Says the machine is no longer named, so its link ends.
    pub fn unname(&self) {
        self.0.send_replace(None);
    }

    /// The write that names the machine now, none once it is unnamed.
    fn write(&self) -> u64 {
        self.0.borrow().unwrap_or_default()
    }
}

/// A machine named by `write`, and what names it.
#[must_use]
pub fn naming(write: u64) -> (Naming, Named) {
    let (naming, named) = watch::channel(Some(write));
    (Naming(naming), Named(Some(named)))
}

/// Machines named up front.
#[derive(Debug, Clone)]
pub struct Listed<D>(pub Vec<D>);

impl<D: Dial> Discovery for Listed<D> {
    type Dial = D;

    fn found(self) -> mpsc::UnboundedReceiver<Found<D>> {
        let (sender, found) = mpsc::unbounded_channel();
        for dial in self.0 {
            let named = Named::for_good();
            // The receiver is held right here, so the send can't fail.
            let _ = sender.send(Found { dial, named });
        }
        found
    }
}

/// How often a file of links is read again.
pub const READ_EVERY: Duration = Duration::from_secs(30);

/// Machines named up front, and more named in a file of `PROGRAM:PLACE`
/// lines, as `--via` takes each, read again every [`READ_EVERY`] while
/// the node runs and a moment after each change to it ([`Woken`]), so
/// a machine added to it is dialled without the node starting again
/// or the clock coming round. A line already dialled, by up front or by an earlier
/// read, is dialled no second time, nor one that only moves the path to
/// a program the file had dialled ([`Dialled`]); one taken out of the
/// file is no longer named, so its link ends, and is dialled afresh if
/// put back. A line is taken out only once two reads by the clock
/// running don't name it, whatever else changed, since a file written
/// in place may be read half written, as two reads a change wakes may
/// both find it. A read that finds the file's text changed names each of
/// its lines afresh, so one whose provider said its machine is stopped is
/// dialled again. A file that can't be read takes nothing out. Blank lines and lines
/// starting with `#` are passed over, a last line with no newline is
/// taken only once a second read by the clock finds it unchanged, since
/// it may be a write still under way, though one already dialled stays named
/// meanwhile, and a line that isn't `PROGRAM:PLACE` is said on the log
/// once. Since each line names a program the node runs, a file owned by
/// any user but the node's own or root, or that its group or anyone may
/// write, is refused, saying so on the log, as SSH refuses a key file
/// others may write. Root may own it, as a file a Nix build put in the
/// store, linked from where the node reads it, is owned.
#[derive(Debug, Clone)]
pub struct Filed {
    /// The machines named up front.
    pub listed: Vec<Way>,
    /// The files of more, read in the order given ([`follow`]).
    pub file: Vec<PathBuf>,
    /// The files of more reached over SSH, where any are given.
    pub ssh_file: Option<SshFile>,
    /// How often the files are read again: [`READ_EVERY`], but where a
    /// test says.
    pub every: Duration,
}

/// Files of machines to keep linked with over SSH, a destination a line
/// as `--ssh` takes each, each read again as [`Filed`]'s file of
/// programs is and held to the same, each dialled with the same options
/// and command. So machines beside each other link to each other, rather
/// than each only to the machine that made them, without the node
/// starting again. A line SSH could read as a flag of its own, or
/// holding a space, is said on the log once and never dialled. Each
/// may have a writer of its own. They are read in the order given, so
/// a destination two of them name is dialled once, for the one given
/// first: taken out of the file that dialled it, it is the first
/// other's that names it at that read, its link going on, and where
/// none does its link ends. One that isn't there, or can't be read, is
/// passed over until it can, holds up no other and takes no line.
#[derive(Debug, Clone)]
pub struct SshFile {
    /// The files.
    pub files: Vec<PathBuf>,
    /// SSH options for every link it names, each as `-o` takes it.
    pub options: Vec<String>,
    /// The `mycelium` command on the machines it names.
    pub command: String,
}

/// What tells the file of SSH links written from the ways a node
/// holds from its others, and what the names that file gives are
/// weighed by. A room's node is given two such files: one written
/// from its maker's list, each line of it the maker's word, and one
/// written from the ways the node holds, among them ways a room
/// beside it passed on. The second lies in the folder of the file
/// the node writes those ways to, and is told apart by that alone.
/// A name it gives a line holds that line's far end only once a
/// way is kept under the name as heard from the machine that made
/// this one, by a record laid as this machine was made, or from
/// the named machine itself, weighed as the line is first dialled
/// and by each link over it as it opens, whether or not one bore
/// it out by then, and so too where the line passed to this file
/// from another: a name
/// written beneath a way a sibling passed on is that sibling's
/// word, and would have the far end taken as the machine named on
/// it (the owner's bar on images whose script names a sibling's
/// way, 10 December 2026). A file that lies elsewhere names as its
/// writer says.
#[derive(Debug, Clone)]
pub struct FromWays {
    /// The file the node writes the ways it holds to.
    pub written: PathBuf,
    /// Where this machine keeps the record of which machine made it.
    pub places: Places,
}

/// [`Filed`], with the names its file of SSH links written from the
/// ways the node holds gives weighed by those ways ([`FromWays`]),
/// where the node writes them anywhere.
#[derive(Debug, Clone)]
pub struct Weighed {
    /// The machines to keep linked with.
    pub filed: Filed,
    /// What its names are weighed by, where the node writes its ways.
    pub from_ways: Option<FromWays>,
}

impl Filed {
    /// These, weighed: a file of SSH links in the folder of
    /// `written`, the file the node writes the ways it holds to, has
    /// each name it gives held to the ways kept, by the record
    /// `places` keeps of which machine made this one. A node that
    /// writes its ways nowhere has no such file.
    #[must_use]
    pub fn weighed_by(self, written: Option<&Path>, places: &Places) -> Weighed {
        let from_ways = written.map(|written| FromWays {
            written: written.to_owned(),
            places: places.clone(),
        });
        Weighed {
            filed: self,
            from_ways,
        }
    }

    /// Each machine as it is found, a name the file written from
    /// the ways gives weighed by `from_ways` where there is one.
    fn found_weighed(self, from_ways: Option<FromWays>) -> mpsc::UnboundedReceiver<Found<Way>> {
        let (sender, found) = mpsc::unbounded_channel();
        let mut dialled = Dialled::default();
        for dial in self.listed {
            dialled.lists(&dial);
            let named = Named::for_good();
            // The receiver is held right here, so the send can't fail.
            let _ = sender.send(Found { dial, named });
        }
        if !self.file.is_empty() {
            let sender = sender.clone();
            let dialled = dialled.clone();
            follow(self.file, Reading::Programs, self.every, dialled, sender);
        }
        if let Some(ssh) = self.ssh_file {
            let reading = Reading::Ssh {
                options: ssh.options,
                command: ssh.command,
                from_ways,
            };
            follow(ssh.files, reading, self.every, dialled, sender);
        }
        found
    }
}

impl Discovery for Weighed {
    type Dial = Way;

    fn found(self) -> mpsc::UnboundedReceiver<Found<Way>> {
        self.filed.found_weighed(self.from_ways)
    }

    fn files(&self) -> Vec<PathBuf> {
        self.filed.files()
    }
}

impl Discovery for Filed {
    type Dial = Way;

    fn found(self) -> mpsc::UnboundedReceiver<Found<Way>> {
        self.found_weighed(None)
    }

    fn files(&self) -> Vec<PathBuf> {
        let ssh = self.ssh_file.iter().flat_map(|ssh| ssh.files.iter());
        self.file.iter().chain(ssh).cloned().collect()
    }
}

/// How a links file's lines are read: as a provider's program and the
/// place it reaches, or as a machine reached over SSH.
#[derive(Debug, Clone)]
enum Reading {
    /// `PROGRAM:PLACE`, as `--via` takes it.
    Programs,
    /// A destination, as `--ssh` takes it, dialled with these.
    Ssh {
        /// SSH options, each as `-o` takes it.
        options: Vec<String>,
        /// The `mycelium` command there.
        command: String,
        /// What tells the file written from the ways the node
        /// holds, and what its names are weighed by.
        from_ways: Option<FromWays>,
    },
}

impl Reading {
    /// How `line` is dialled, or why it can't be.
    fn dial(&self, line: &str) -> Result<Way, String> {
        match self {
            Self::Programs => Program::parse(line).map(Way::Program),
            // The node's own `--ssh` comes from its configuration, but a
            // file's line could be read by SSH as a flag, such as one
            // naming a command to run in place of the link.
            Self::Ssh { .. } if line.starts_with('-') || line.contains(char::is_whitespace) => Err(
                format!("{line} isn't a destination SSH takes, written such as mycelium@192.0.2.5"),
            ),
            // Pinned to the name its link first says, so that when its
            // line is taken out, its machine leaves the realm as a vias
            // line's does, rather than reading ready with nothing linked.
            Self::Ssh {
                options, command, ..
            } => Ok(Way::Ssh(Ssh {
                destination: line.to_owned(),
                options: options.clone(),
                command: command.clone(),
                named: Some(Arc::default()),
                held: None,
                lined: None,
            })),
        }
    }

    /// The record of which machine made this one that the names
    /// `file` gives are weighed by, where `file` is the one written
    /// from the ways the node holds: a file of SSH links in the
    /// folder of the file it writes them to ([`FromWays`]).
    fn weighs(&self, file: &Path) -> Option<Places> {
        let Self::Ssh {
            from_ways: Some(from),
            ..
        } = self
        else {
            return None;
        };
        (file.parent() == from.written.parent()).then(|| from.places.clone())
    }

    /// Says on the log, the once, as `files` are first followed,
    /// which of them is taken as written from the ways the node
    /// holds, or that none is, where the node writes its ways
    /// anywhere: which one is told by where it lies, as the two
    /// folders are written, so a unit that spells them apart has
    /// every name that file gives unweighed, and one that lays
    /// another file beside the ways has its names weighed, and
    /// neither showed until a line was held to no name, or wasn't.
    fn says_what_it_weighs(&self, files: &[Followed]) {
        let Self::Ssh {
            from_ways: Some(from),
            ..
        } = self
        else {
            return;
        };
        let written = from.written.display();
        let mut weighed = false;
        for file in files.iter().filter(|file| file.from_ways.is_some()) {
            weighed = true;
            said!(
                "the links file {} lies in the folder of {written}, the file this node writes \
                 the ways it holds to, so it is taken as written from the ways this node \
                 holds: a name it gives a line holds only once a way kept bears it out",
                file.file.display()
            );
        }
        if !weighed {
            said!(
                "no links file lies in the folder of {written}, the file this node writes the \
                 ways it holds to, so none is taken as written from the ways this node holds: \
                 each names its lines as its writer says"
            );
        }
    }

    /// How `line` is known ([`Way::known`]), where it is a way to dial.
    fn described(&self, line: &str) -> Option<String> {
        self.dial(line).ok().map(|dial| dial.known())
    }
}

/// Reads each of the links `files` every `every`, and a moment after
/// a change to one ([`Woken`]), in the order given,
/// as `reading` takes its lines, dialling each line not `dialled` yet
/// and ending the link of each line its file no longer names, until the
/// node stops. A line two files name is dialled for the first of them
/// to be read naming it, so at one read for the one given first. Once
/// that file names it no longer, the line is the first other file's
/// that names it at that read, its link going on, held from its next
/// link as that file names the machine it reaches
/// ([`Followed::takes`]); where none does, or
/// the one that did can't be read, its link ends, and should a file
/// come to name it, the next read dials it afresh, never the same
/// read, so the link that ends is over before its machine is dialled
/// again.
fn follow(
    files: Vec<PathBuf>,
    reading: Reading,
    every: Duration,
    mut dialled: Dialled,
    sender: mpsc::UnboundedSender<Found<Way>>,
) {
    tokio::spawn(async move {
        let mut files: Vec<Followed> = files.into_iter().map(Followed::new).collect();
        for file in &mut files {
            file.from_ways = reading.weighs(&file.file);
        }
        reading.says_what_it_weighs(&files);
        let mut each = tokio::time::interval(every);
        let mut woken = Woken::of(files.iter().map(|file| file.file.as_path()));
        loop {
            let early = tokio::select! {
                _ = each.tick() => false,
                () = woken.heard() => true,
                () = sender.closed() => return,
            };
            let mut ended: HashSet<String> = HashSet::new();
            // Each is read before a line changes hands, so what a
            // file names, and whether it can be read, is this read's.
            let mut read = Vec::with_capacity(files.len());
            for file in &mut files {
                let taken = file.read(early).await;
                if let Some(taken) = &taken {
                    file.names(taken, &reading);
                }
                read.push(taken);
            }
            for (at, taken) in read.into_iter().enumerate() {
                // One that can't be read holds up none after it.
                let Some(taken) = taken else {
                    continue;
                };
                // Moved ahead of a line named afresh, which may dial it.
                let dials = files[at].dials(&taken.lines, &reading);
                dialled.moves(&dials, taken.unended.as_deref(), &files[at].file);
                for (gone, naming) in files[at].gone(&taken, early) {
                    if let Some(ends) = passed_on(&mut files, at, gone, naming) {
                        dialled.forgets(&ends);
                        ended.insert(ends);
                    }
                }
                let (file, text) = (&mut files[at], taken.said);
                for dial in dials {
                    let (described, known) = (dial.describe(), dial.known());
                    if ended.contains(&known) || !dialled.takes(&dial, &file.file) {
                        continue;
                    }
                    // Named here, and after only as its line passes
                    // to another file: a name is read as a file takes
                    // its line, so nothing is said of one dialled
                    // already.
                    let dial = match dial {
                        Way::Ssh(ssh) => {
                            let ssh = file.lined(ssh, &text);
                            let ssh = file.weighed(ssh).await;
                            file.keeps(&known, &ssh);
                            Way::Ssh(ssh)
                        }
                        dial @ Way::Program(_) => dial,
                    };
                    let from = file.file.display();
                    said!("the links file {from} names {described}, dialled now");
                    let named = file.filed.names(known);
                    if sender.send(Found { dial, named }).is_err() {
                        // The node has stopped.
                        return;
                    }
                }
            }
        }
    });
}

/// Passes the line `gone`, which the file at `from` of `files` names
/// no longer, to the first other of them that was read this time and
/// names it, with what names its machine, `naming`, so its link goes
/// on as that file's, held from its next link as that file names the
/// machine it reaches ([`Followed::takes`]). One that can't be read
/// takes none, since nothing could take the line out of it after.
/// Where no other names it, its machine is named no longer, its link
/// ends, and the line comes back.
fn passed_on(files: &mut [Followed], from: usize, gone: String, naming: Naming) -> Option<String> {
    let left = files[from].file.display().to_string();
    let lined = files[from].records.remove(&gone);
    let other = files
        .iter_mut()
        .enumerate()
        .filter(|(at, file)| *at != from && file.unreadable.is_none())
        .find(|(_, file)| file.named.contains(&gone));
    let Some((_, other)) = other else {
        said!("the links file {left} no longer names {gone}, so its link ends");
        naming.unname();
        return Some(gone);
    };
    said!(
        "the links file {left} no longer names {gone}, which {} names, so its link goes on",
        other.file.display()
    );
    if let Some((destination, lined)) = lined {
        other.takes(&gone, destination, lined);
    }
    other.filed.takes(gone, naming);
    None
}

/// One links file as it is followed: what it said, read after read.
struct Followed {
    /// The file.
    file: PathBuf,
    /// Each line of it said on the log as one that can't be dialled,
    /// and each said there as held to no name as it was dialled
    /// ([`Self::lined`]).
    misread: HashSet<String>,
    /// Why it couldn't be read at the last read, where it couldn't.
    unreadable: Option<String>,
    /// The lines it said.
    lines: Lines,
    /// What the last read that took it named, each as it is known.
    named: HashSet<String>,
    /// What it said at the last read that took it.
    said: String,
    /// What names each machine dialled from it.
    filed: Filing,
    /// The name of the machine each SSH line that is this file's
    /// reaches, dialled from it or passed to it, by how the line is
    /// known, with the destination it dials: the record its dial
    /// reads, told what another file gives as the line passes to it
    /// ([`Self::takes`]).
    records: HashMap<String, (String, Lined)>,
    /// The record of which machine made this one, where this is
    /// the file written from the ways the node holds, whose names
    /// are weighed by them ([`Self::weighed`]).
    from_ways: Option<Places>,
}

/// What a read of a links file took from it: its text, and the lines
/// of it that name something to dial.
struct Taken {
    /// The file's text.
    said: String,
    /// Its lines to dial.
    lines: Vec<String>,
    /// Its last line where no newline ends it yet, taken or not,
    /// and it names a line to dial.
    unended: Option<String>,
}

impl Followed {
    /// `file`, not read yet.
    fn new(file: PathBuf) -> Self {
        Self {
            file,
            misread: HashSet::new(),
            unreadable: None,
            lines: Lines::default(),
            named: HashSet::new(),
            said: String::new(),
            filed: Filing::default(),
            records: HashMap::new(),
            from_ways: None,
        }
    }

    /// Reads the file again, or says once why it can't be, and again
    /// once it can. An `early` read, one a change woke, may be one of
    /// several inside a write, so it settles no last line, nor is it
    /// one a line is found gone at ([`Self::gone`]).
    async fn read(&mut self, early: bool) -> Option<Taken> {
        // Read on a thread of its own, so a file on a stalled disk
        // holds up nothing but the files of links.
        let path = self.file.clone();
        let said = tokio::task::spawn_blocking(move || read(&path))
            .await
            .unwrap_or_else(|error| Err(error.to_string()));
        let said = match said {
            Ok(said) => said,
            Err(error) => {
                if self.unreadable.as_ref() != Some(&error) {
                    let file = self.file.display();
                    said!("the links file {file} can't be read: {error}");
                    self.unreadable = Some(error);
                }
                return None;
            }
        };
        if self.unreadable.take().is_some() {
            said!("the links file {} can be read again", self.file.display());
        }
        let (lines, unended) = self.lines.taken(&said, early);
        Some(Taken {
            said,
            lines,
            unended,
        })
    }

    /// Keeps what `taken`, this read of the file, names.
    fn names(&mut self, taken: &Taken, reading: &Reading) {
        let still = taken.lines.iter().map(String::as_str);
        let still = still.chain(taken.unended.as_deref());
        self.named = still.filter_map(|line| reading.described(line)).collect();
        self.said.clone_from(&taken.said);
    }

    /// Each line dialled from the file that `taken`, the read just
    /// kept, names no longer, with what names its machine: none
    /// for an `early` read, which only names afresh.
    fn gone(&mut self, taken: &Taken, early: bool) -> Vec<(String, Naming)> {
        if early {
            self.filed.written(&taken.said, &self.named);
            return Vec::new();
        }
        self.filed.read(&taken.said, self.named.iter().cloned())
    }

    /// How each of `lines`, those a read of the file took, is
    /// dialled, one that can't be said on the log the once. None is
    /// named here: a line dialled already is named as it was
    /// ([`Self::lined`]).
    fn dials(&mut self, lines: &[String], reading: &Reading) -> Vec<Way> {
        let mut dials = Vec::new();
        for line in lines {
            match reading.dial(line) {
                Ok(dial) => dials.push(dial),
                Err(why) => {
                    if self.misread.insert(line.clone()) {
                        said!("the links file {}: {why}", self.file.display());
                    }
                }
            }
        }
        dials
    }

    /// `ssh`, the dial of a line of this file as it is first
    /// dialled, with the name the file, which said `said` at this
    /// read, gives the machine that line reaches ([`named_in`]): the
    /// word of whoever wrote the line, which holds its far end to
    /// that name before it says one ([`Ssh::lined`]). Two names for
    /// one line are no word of which machine it reaches, so it is
    /// held to neither, as a line its file names nothing for, which
    /// the log says the once. So is one the file's last line names,
    /// or may go on to name, with no newline to end it
    /// ([`names_unended`]), whatever else names it: the file may be
    /// a write caught part-way, with the name cut short or one that
    /// was to be taken out, and the log says that the once too,
    /// each with what has the name read anew. No read after judges
    /// the line again while it is this file's, whatever the file
    /// says by then: it stays held as it was dialled, and nothing
    /// is said of it (our council 000038: F1, F9, F14 and F18). It
    /// is judged anew only as it passes to another file
    /// ([`Self::takes`]).
    fn lined(&mut self, ssh: Ssh, said: &str) -> Ssh {
        Ssh {
            lined: Some(self.gives(&ssh.destination, said)),
            ..ssh
        }
    }

    /// Keeps the record that names the machine `ssh` reaches, the
    /// dial of the line known as `described` as this file names it,
    /// for the file the line may pass to ([`Self::takes`]).
    fn keeps(&mut self, described: &str, ssh: &Ssh) {
        if let Some(lined) = &ssh.lined {
            let kept = (ssh.destination.clone(), lined.clone());
            self.records.insert(described.to_owned(), kept);
        }
    }

    /// Takes the line known as `gone`, which dials `destination`,
    /// as the file it was the line of lets it go: `lined`, the
    /// record its dial reads, is told what this file gives the
    /// machine it reaches by what it said at this read, so the next
    /// link over the line is held as this file has it, and the one
    /// that stands is held as it opened ([`Lined::passes`]). A name
    /// this file gives where it is the one written from the ways
    /// the node holds waits for a way kept to bear it out, as the
    /// link that opens weighs it ([`Lined::awaiting`]): nothing
    /// weighs it here, since no link is held by it until one opens.
    /// Where that file names nothing for the line it is its line
    /// all the same, at a place a way kept gave
    /// ([`Lined::unnamed_of_ways`]).
    fn takes(&mut self, gone: &str, destination: String, lined: Lined) {
        let said = self.said.clone();
        let mut gives = self.gives(&destination, &said);
        if self.from_ways.is_some() {
            gives = (gives.holds()).map_or_else(Lined::unnamed_of_ways, |name| {
                Lined::awaiting(name.to_owned())
            });
        }
        lined.passes(&gives, self.file.display().to_string());
        self.records.insert(gone.to_owned(), (destination, lined));
    }

    /// What the file, which said `said` at this read, gives the
    /// machine its line to `destination` reaches: the one name it
    /// gives, as its writer's word, or none, by the rules of
    /// [`Self::lined`], with what the log is told the once.
    fn gives(&mut self, destination: &str, said: &str) -> Lined {
        if names_unended(said, destination) {
            if self
                .misread
                .insert(format!("# {destination} is named, unended"))
            {
                said!(
                    "the links file {} gives the machine {} reaches a name on a last line no \
                     newline ends: its line is dialled held to no name, as one it names \
                     nothing for, until it is taken out of its files for two reads and put \
                     back, or the node starts again",
                    self.file.display(),
                    destination
                );
            }
            return Lined::unnamed();
        }
        let names = named_in(said, destination);
        if names.len() > 1 {
            if self.misread.insert(format!("# {destination} is named")) {
                let names: Vec<String> = names.into_iter().collect();
                said!(
                    "the links file {} gives the machine {} reaches more than one name, {}: \
                     its line is dialled held to none of them, as one it names nothing for, \
                     until it is taken out of its files for two reads and put back, or the \
                     node starts again",
                    self.file.display(),
                    destination,
                    names.join(", ")
                );
            }
            return Lined::unnamed();
        }
        names
            .into_iter()
            .next()
            .map_or_else(Lined::unnamed, Lined::held)
    }

    /// `ssh`, the dial of a line of this file as [`Self::lined`]
    /// names it, held to no name yet where this is the file written
    /// from the ways the node holds and no way kept bears the name
    /// out for the machine at the address the line dials
    /// ([`unborne`]), which the log says, each time such a line is
    /// dialled, with why. It is weighed here as it is after, so a
    /// way kept under the name at another address bears nothing
    /// out from the first: one that did held the far end to the
    /// name once that way lapsed, with no way kept under it at all
    /// (our council 000051: F1). The name then waits
    /// ([`Lined::awaiting`]): each link over the line weighs it
    /// again, as it opens and as the ways kept change, and holds
    /// its far end to the name from the moment a way kept bears it
    /// out, so a room started while its ways were a day unsaid has
    /// its names back as its maker says each again (our council
    /// 000048: F1, F14, F21). One a way kept bears out here
    /// ([`Lined::borne`]) is weighed again all the same as each
    /// link over the line opens: one never weighed after held the
    /// far end of a line whose way had moved, once that way lapsed
    /// (our council on the first weighing, 000053: F1, F8, F11).
    /// A line that file names nothing for is marked its line all
    /// the same ([`Lined::unnamed_of_ways`]): the place it dials is
    /// one a way kept gave, whatever names it. So is a dial that
    /// comes with no record of what its file names, which none
    /// does today: left unmarked, the link over it read as a
    /// hand's (the security desk's second fact on the dial of a
    /// ways line, 92ab893a; our council on it, 000072: F22).
    /// Read on a thread of its own, as the file is.
    async fn weighed(&mut self, ssh: Ssh) -> Ssh {
        let Some(places) = self.from_ways.clone() else {
            return ssh;
        };
        let name = (ssh.lined.as_ref())
            .and_then(Lined::holds)
            .map(str::to_owned);
        let Some(name) = name else {
            return Ssh {
                lined: Some(Lined::unnamed_of_ways()),
                ..ssh
            };
        };
        let (named, at) = (name.clone(), ssh.address().to_owned());
        let read = move || unborne(&places, &named, Some(at.as_str()), ways::now());
        let why = tokio::task::spawn_blocking(read)
            .await
            .unwrap_or_else(|error| Some(format!("the ways kept couldn't be read ({error})")));
        let Some(why) = why else {
            return Ssh {
                lined: Some(Lined::borne(name)),
                ..ssh
            };
        };
        said!(
            "the links file {}, written from the ways this node holds, names the machine {} \
             reaches {name}, and {why}: its line is dialled held to no name, as one it names \
             nothing for, until a way kept bears that name out",
            self.file.display(),
            ssh.destination
        );
        Ssh {
            lined: Some(Lined::awaiting(name)),
            ..ssh
        }
    }
}

/// Why `kept`, what this process keeps as the way under `name`, is
/// no word that bears that name out, the name a file written from
/// the ways the node holds gives a line; or none where it is one:
/// a way kept under the name as heard from the very machine it
/// names, or from the one `places` keeps
/// as having made this machine, by a record laid as the machine
/// was made. One kept on the first word of an end that said it
/// made this machine names no maker for this, as it names none
/// for whose word of a sibling is believed. A way heard from any
/// other machine is that machine's word of the name, and no way
/// kept is no word at all. The record is read before its mark is
/// looked for: the mark is laid first, so a record a first word
/// lays between the two is never read as laid with the machine.
pub(super) fn unvouched(
    places: &Places,
    name: &str,
    kept: &Result<Option<Heard>, Unkept>,
) -> Option<String> {
    let heard = match kept {
        Ok(Some(heard)) => heard,
        Ok(None) | Err(Unkept::None | Unkept::Empty | Unkept::NoWay(_) | Unkept::Lapsed(_)) => {
            return Some("no way is kept under that name".to_owned());
        }
        Err(Unkept::Refused(why)) => {
            return Some(format!("the way kept under that name isn't taken ({why})"));
        }
    };
    if heard.from == name {
        return None;
    }
    let from = heard.from.as_str();
    let maker = match places.maker() {
        Ok(maker) => maker,
        Err(error) => {
            return Some(format!(
                "the way kept under that name was heard from {from}, which is not that \
                 machine, and the record of which machine made this one couldn't be read \
                 ({error})"
            ));
        }
    };
    if maker.as_deref() != Some(from) {
        return Some(format!(
            "the way kept under that name was heard from {from}, which is neither that \
             machine nor the one kept as having made this one"
        ));
    }
    match places.maker_said_first() {
        Ok(false) => None,
        Ok(true) => Some(format!(
            "the way kept under that name was heard from {from}, which is kept as having \
             made this one only on its own first word"
        )),
        Err(error) => Some(format!(
            "the way kept under that name was heard from {from}, which is kept as having \
             made this one, and whether on its own first word couldn't be read ({error})"
        )),
    }
}

/// The names `said`, what a file of SSH links says, gives the machine
/// its line `destination` reaches, each on a line of its own that
/// opens with `#`, which a node that reads no such line passes over
/// as a comment: `# DESTINATION is named NAME`, those four words and
/// no more, the destination letter for letter as its own line has it.
/// A last line no newline ends names nothing: it may be one caught
/// half written, and a name is read the once, as its line is first
/// dialled, so one cut short would hold for as long as its line
/// stays dialled.
fn named_in(said: &str, destination: &str) -> BTreeSet<String> {
    said.split_inclusive('\n')
        .filter_map(|line| line.strip_suffix('\n'))
        .filter_map(|line| line.trim().strip_prefix('#'))
        .filter_map(|words| {
            let words: Vec<&str> = words.split_whitespace().collect();
            let [at, "is", "named", name] = words.as_slice() else {
                return None;
            };
            (*at == destination).then(|| (*name).to_owned())
        })
        .collect()
}

/// Whether `said` ends, with no newline, on a line that would name
/// the machine its line `destination` reaches were it ended
/// ([`named_in`]), or may go on to: a `#`, then as much of
/// `DESTINATION is named NAME` as is written, the last word of it
/// cut anywhere where no space ends it. A write caught a word
/// before the name is one caught part-way as much as one caught
/// within it (our council 000038: F3, F10, F16 and F19).
fn names_unended(said: &str, destination: &str) -> bool {
    let last = said.rsplit('\n').next().unwrap_or_default();
    let Some(written) = last.trim_start().strip_prefix('#') else {
        return false;
    };
    let begins = [destination, "is", "named"];
    let ended = written.ends_with(char::is_whitespace);
    let words: Vec<&str> = written.split_whitespace().collect();
    let (whole, cut) = match words.split_last() {
        None => return true,
        Some(_) if words.len() > 4 => return false,
        Some((_, whole)) if words.len() == 4 => (whole, None),
        Some((last, whole)) if !ended => (whole, Some(*last)),
        Some(_) => (words.as_slice(), None),
    };
    let goes_on = |cut: &str| {
        begins
            .get(whole.len())
            .is_some_and(|word| word.starts_with(cut))
    };
    begins.starts_with(whole) && cut.is_none_or(goes_on)
}

/// What names each machine a links file named, read after read.
#[derive(Debug, Default)]
struct Filing {
    /// What names each line dialled from the file, by how it is known.
    naming: HashMap<String, Naming>,
    /// The lines dialled from the file that the last read didn't name.
    missing: HashSet<String>,
    /// What the file said at the last read.
    said: Option<String>,
    /// How many reads have found the file changed.
    writes: u64,
}

impl Filing {
    /// Takes a read of the file, `said`, which names `still`. Where the
    /// file's text changed, each line it still has is named afresh, but
    /// none it lacks, so a stopped machine's line taken out isn't dialled
    /// again on its way out. A line no longer
    /// there is answered, with what names its machine, for the caller
    /// to unname or pass to another file, only once the read before
    /// didn't name it either, since one read may have caught a write
    /// part-way; what else changed between the two doesn't matter, so
    /// a file a tool writes afresh each time still has its lines leave.
    fn read(&mut self, said: &str, still: impl Iterator<Item = String>) -> Vec<(String, Naming)> {
        let still: HashSet<String> = still.collect();
        self.written(said, &still);
        let absent: HashSet<String> = self
            .naming
            .keys()
            .filter(|line| !still.contains(*line))
            .cloned()
            .collect();
        let mut gone: Vec<String> = absent.intersection(&self.missing).cloned().collect();
        gone.sort();
        self.missing = absent;
        let gone = gone.into_iter().filter_map(|line| {
            self.missing.remove(&line);
            let naming = self.naming.remove(&line)?;
            Some((line, naming))
        });
        gone.collect()
    }

    /// Names afresh each line the file, which says `said` and names
    /// `still`, still has, where its text changed since the last read.
    fn written(&mut self, said: &str, still: &HashSet<String>) {
        if self.said.as_deref() != Some(said) {
            self.said = Some(said.to_owned());
            self.writes += 1;
            for (line, naming) in &self.naming {
                if still.contains(line) {
                    naming.afresh(self.writes);
                }
            }
        }
    }

    /// Takes `line`, dialled for another file that names it no longer,
    /// as this file's, with what names its machine, `naming`. This
    /// file's writes count on from the write that names it, so the
    /// next change of its text names the machine afresh.
    fn takes(&mut self, line: String, naming: Naming) {
        self.writes = self.writes.max(naming.write());
        self.missing.remove(&line);
        self.naming.insert(line, naming);
    }

    /// What names `line`, dialled now, as of the last read.
    fn names(&mut self, line: String) -> Named {
        let (naming, named) = naming(self.writes);
        self.missing.remove(&line);
        self.naming.insert(line, naming);
        named
    }
}

/// Why [`read`] refuses what isn't a plain file.
const NOT_PLAIN: &str = "it isn't a plain file";

/// Why [`read`] refuses a file a user other than this one or root owns.
const OTHERS_OWN: &str = "another user owns it";

/// Why [`read`] refuses a file its group or anyone may write.
const OTHERS_MAY_WRITE: &str = "its group or anyone may write it";

/// Why a file isn't taken as this user's own to read ([`read_within`]).
#[derive(Debug)]
pub(crate) enum Untaken {
    /// It isn't a plain file: a pipe, a folder or a device.
    NotPlain,
    /// A user other than this one or root owns it.
    OthersOwn,
    /// Its group or anyone may write it.
    OthersMayWrite,
    /// It holds more than this many bytes.
    TooLong(u64),
    /// It couldn't be opened, asked about or read, which may be this
    /// process's own fault and none of the file's.
    Unread(std::io::Error),
}

impl std::fmt::Display for Untaken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotPlain => f.write_str(NOT_PLAIN),
            Self::OthersOwn => f.write_str(OTHERS_OWN),
            Self::OthersMayWrite => f.write_str(OTHERS_MAY_WRITE),
            Self::TooLong(most) => write!(f, "it holds more than {most} bytes"),
            Self::Unread(error) => error.fmt(f),
        }
    }
}

/// Whether the user `me` takes a file as its own to read: one that is
/// `plain` or not, that the user `owner` owns, and of the mode `mode`.
/// What it is comes first, since a pipe or a device would hold a read
/// up until something wrote; then whose it is, root's passing as the
/// user's own does; then who may write it.
pub(crate) fn judged(plain: bool, owner: u32, mode: u32, me: u32) -> Result<(), Untaken> {
    if !plain {
        return Err(Untaken::NotPlain);
    }
    if ![0, me].contains(&owner) {
        return Err(Untaken::OthersOwn);
    }
    if mode & 0o022 != 0 {
        return Err(Untaken::OthersMayWrite);
    }
    Ok(())
}

/// What the links file at `file` says, refused where a user other than
/// this one or root owns it, or its group or anyone may write it. The
/// taints file is held to the same ([`crate::node::demand::Demand::tainted`]).
/// What is judged is what was opened, so a file put in its place between
/// the two is never read.
pub(crate) fn read(file: &Path) -> Result<String, String> {
    read_within(file, u64::MAX).map_err(|why| why.to_string())
}

/// What the file at `file` says, as [`read`] reads a links file, where
/// it holds no more than `most` bytes: one longer is refused unread,
/// so a path that came to name a large file costs no more than asking
/// after it. Why it isn't taken is told apart, since a file refused
/// and one this process couldn't read mean different things to whoever
/// wrote it.
pub(crate) fn read_within(file: &Path, most: u64) -> Result<String, Untaken> {
    read_as(file, most, rustix::process::getuid().as_raw())
}

/// What the file at `file` says, as [`read_within`] reads it, with why
/// it isn't taken said in words: the door for the command, which holds
/// a file of keys it is told of to what a links file is held to.
///
/// # Errors
///
/// When it isn't a plain file, a user other than this one or root owns
/// it, its group or anyone may write it, it holds more than `most`
/// bytes or it can't be read.
pub fn taken_within(file: &Path, most: u64) -> Result<String, String> {
    read_within(file, most).map_err(|why| why.to_string())
}

/// What the file at `file` says to the user `me`, as [`read_within`]
/// reads it for this one: whose the file is is asked of the file
/// opened, and judged against `me`.
pub(crate) fn read_as(file: &Path, most: u64, me: u32) -> Result<String, Untaken> {
    use rustix::fs::{Mode, OFlags};
    use std::io::Read as _;
    // Opened without waiting, as a pipe opened to read waits for a writer,
    // and never as the node's terminal, should a terminal be named.
    let opened = rustix::fs::open(
        file,
        OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .map_err(|error| Untaken::Unread(error.into()))?;
    let opened = std::fs::File::from(opened);
    let about = opened.metadata().map_err(Untaken::Unread)?;
    judged(about.is_file(), about.uid(), about.mode(), me)?;
    if about.len() > most {
        return Err(Untaken::TooLong(most));
    }
    // One byte past the most, so a file that grew since it was asked
    // after is still told from one that fits.
    let mut said = Vec::new();
    opened
        .take(most.saturating_add(1))
        .read_to_end(&mut said)
        .map_err(Untaken::Unread)?;
    if u64::try_from(said.len()).is_ok_and(|held| held > most) {
        return Err(Untaken::TooLong(most));
    }
    String::from_utf8(said).map_err(|_| {
        Untaken::Unread(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "stream did not contain valid UTF-8",
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a read of the file takes out where it takes out nothing.
    const NONE: [String; 0] = [];

    /// How long a test waits on what it needs before failing.
    const PATIENCE: Duration = Duration::from_secs(10);

    /// Reads `found` until it has `count` dials, described, failing past
    /// [`PATIENCE`] rather than waiting on a dial that never comes.
    async fn described(
        found: &mut mpsc::UnboundedReceiver<Found<Way>>,
        count: usize,
    ) -> Vec<String> {
        named(found, count)
            .await
            .into_iter()
            .map(|(described, _)| described)
            .collect()
    }

    /// Reads `found` until it has `count` dials, each described with what
    /// names it, failing past [`PATIENCE`].
    async fn named(
        found: &mut mpsc::UnboundedReceiver<Found<Way>>,
        count: usize,
    ) -> Vec<(String, Named)> {
        let mut said = Vec::new();
        while said.len() < count {
            let found = tokio::time::timeout(PATIENCE, found.recv())
                .await
                .expect("a dial in time")
                .expect("a dial");
            said.push((found.dial.describe(), found.named));
        }
        said
    }

    /// Writes `said` aside and moves it in whole as the links file in
    /// `dir`, so no read finds half of it.
    fn written(dir: &Path, said: &str) {
        let aside = dir.join("vias.new");
        std::fs::write(&aside, said).expect("written");
        std::fs::rename(&aside, dir.join("vias")).expect("moved in");
    }

    #[tokio::test]
    async fn a_line_taken_out_of_the_file_ends_its_link_and_is_dialled_afresh_put_back() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        written(dir.path(), "moorage-link:tern\nmoorage-link:skiff\n");
        let listed = vec![Way::Program(
            Program::parse("moorage-link:kestrel").expect("a via"),
        )];
        let mut found = Filed {
            listed,
            file: vec![dir.path().join("vias")],
            ssh_file: None,
            every: Duration::from_millis(10),
        }
        .found();
        let first = named(&mut found, 3).await;
        let [(_, kestrel), (_, tern), (_, skiff)] = &first[..] else {
            panic!(
                "three dials: {:?}",
                first.iter().map(|(said, _)| said).collect::<Vec<_>>()
            );
        };

        // Kestrel, named up front, is in the file too until it isn't; skiff
        // is still being written back as a last line with no newline.
        written(dir.path(), "moorage-link:kestrel\nmoorage-link:skiff");
        tokio::time::timeout(PATIENCE, tern.unnamed())
            .await
            .expect("a line taken out of the file ends its link");
        written(dir.path(), "moorage-link:skiff\nmoorage-link:tern\n");
        assert_eq!(
            described(&mut found, 1).await,
            ["moorage-link tern"],
            "a line put back is dialled afresh"
        );
        let unnamed_too = async {
            tokio::select! {
                () = kestrel.unnamed() => "kestrel",
                () = skiff.unnamed() => "skiff",
            }
        };
        assert!(
            tokio::time::timeout(Duration::from_millis(100), unnamed_too)
                .await
                .is_err(),
            "neither a machine named up front nor a line still being written is unnamed"
        );
    }

    #[tokio::test]
    async fn a_file_written_afresh_names_its_lines_afresh() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        written(dir.path(), "moorage-link:tern\n");
        let mut found = Filed {
            listed: Vec::new(),
            file: vec![dir.path().join("vias")],
            ssh_file: None,
            every: Duration::from_millis(10),
        }
        .found();
        let first = named(&mut found, 1).await;
        let (_, tern) = &first[0];
        let write = tern.write();

        written(dir.path(), "# tern is running again\nmoorage-link:tern\n");
        tokio::time::timeout(PATIENCE, tern.afresh(write))
            .await
            .expect("a file changed names its lines afresh");
        let again = tern.write();
        assert!(again > write, "by a later write: {again} after {write}");
        assert_eq!(
            Named::for_good().afresh_by(),
            "the node starts again",
            "while one named up front is named afresh only as the node starts"
        );
    }

    #[test]
    fn a_last_line_with_no_newline_is_taken_once_it_reads_the_same_twice() {
        let mut lines = Lines::default();

        let first = lines.read("# links\nmoorage-link:tern\n\nmoorage-link:sk");
        let grown = lines.read("moorage-link:tern\nmoorage-link:skiff");
        let settled = lines.read("moorage-link:tern\nmoorage-link:skiff");

        assert_eq!(first, ["moorage-link:tern"]);
        assert_eq!(grown, ["moorage-link:tern"], "a line still growing waits");
        assert_eq!(settled, ["moorage-link:tern", "moorage-link:skiff"]);
    }

    // Our council on #973 (F30): the rule was tested as it is given a
    // file's owner and this user, and nothing held that a read gives it
    // them the right way round, or gives it the file's owner at all.
    #[test]
    fn a_read_judges_the_owner_of_the_file_it_opened_against_the_user_it_reads_for() {
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("links");
        std::fs::write(&file, "tern\n").expect("written");
        let mode = std::os::unix::fs::PermissionsExt::from_mode(0o644);
        std::fs::set_permissions(&file, mode).expect("its mode set");
        let me = rustix::process::getuid().as_raw();
        assert_eq!(
            read_as(&file, u64::MAX, me).map_err(|why| why.to_string()),
            Ok("tern\n".to_owned())
        );
        // Root owns no file a test wrote, so another user is neither
        // its owner nor root.
        let another = me.max(1) + 1;
        assert_eq!(
            read_as(&file, u64::MAX, another).map_err(|why| why.to_string()),
            Err(OTHERS_OWN.to_owned())
        );
    }

    // Round judge-20261205T085658155-000002 (F55) on #954: who may
    // own a file had no test, since none can give a file away without
    // being root; the rule could go, or turn about, and nothing failed.
    #[test]
    fn a_file_is_taken_only_as_a_plain_one_this_user_or_root_owns_and_none_other_may_write() {
        const ME: u32 = 1000;
        let plain = 0o100_000;
        for (is_plain, owner, mode, why) in [
            (true, ME, plain | 0o644, None),
            (true, ME, plain | 0o600, None),
            (true, 0, plain | 0o444, None),
            (true, 1001, plain | 0o644, Some(OTHERS_OWN)),
            (true, 1001, plain | 0o600, Some(OTHERS_OWN)),
            (true, ME, plain | 0o664, Some(OTHERS_MAY_WRITE)),
            (true, ME, plain | 0o646, Some(OTHERS_MAY_WRITE)),
            (true, 0, plain | 0o664, Some(OTHERS_MAY_WRITE)),
            // What it is comes before whose it is, and that before
            // who may write it.
            (false, ME, 0o644, Some(NOT_PLAIN)),
            (false, 1001, 0o666, Some(NOT_PLAIN)),
            (true, 1001, plain | 0o666, Some(OTHERS_OWN)),
        ] {
            assert_eq!(
                judged(is_plain, owner, mode, ME)
                    .err()
                    .map(|why| why.to_string()),
                why.map(str::to_owned),
                "a file {owner} owns, of mode {mode:o}, plain or not ({is_plain}), read by {ME}"
            );
        }
        assert_eq!(
            judged(true, ME, plain | 0o644, 0)
                .err()
                .map(|why| why.to_string()),
            Some(OTHERS_OWN.to_owned()),
            "root takes its own alone"
        );
    }

    #[test]
    fn a_links_file_others_may_write_is_refused() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("vias");
        std::fs::write(&file, "moorage-link:tern\n").expect("written");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o664)).expect("set");

        let refused = read(&file);
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).expect("set");

        assert_eq!(refused, Err("its group or anyone may write it".to_owned()));
        assert_eq!(read(&file), Ok("moorage-link:tern\n".to_owned()));
    }

    #[tokio::test]
    async fn a_machine_added_to_the_file_is_dialled_once_without_a_restart() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("vias");
        std::fs::write(&file, "# links\nmoorage-link:tern\n\n").expect("written");
        let listed = vec![Way::Program(
            Program::parse("moorage-link:kestrel").expect("a via"),
        )];
        let mut found = Filed {
            listed,
            file: vec![file.clone()],
            ssh_file: None,
            every: Duration::from_millis(10),
        }
        .found();

        let first = described(&mut found, 2).await;
        written(
            dir.path(),
            "moorage-link:tern\nmoorage-link:kestrel\nnot a via\nmoorage-link:osprey\n",
        );
        let then = described(&mut found, 1).await;

        assert_eq!(
            first,
            ["moorage-link kestrel", "moorage-link tern"],
            "up front first, then the file's"
        );
        assert_eq!(
            then,
            ["moorage-link osprey"],
            "only the new line, the rest dialled already"
        );
        written(
            dir.path(),
            "moorage-link:tern\nmoorage-link:osprey\nmoorage-link:skiff",
        );
        assert_eq!(
            described(&mut found, 1).await,
            ["moorage-link skiff"],
            "a last line with no newline, once it reads the same twice"
        );
    }

    // A file rewritten in place, as an editor or a shell's `>` does,
    // can be read half-written, which took every line past the cut out.
    #[test]
    fn a_line_is_taken_out_only_once_two_reads_running_find_it_gone() {
        fn read(filing: &mut Filing, said: &str) -> Vec<String> {
            let gone = filing.read(said, said.lines().map(str::to_owned));
            gone.into_iter().map(|(line, _)| line).collect()
        }
        let mut filing = Filing::default();
        let (whole, half) = ("tern\nskiff\n", "tern\n");
        assert_eq!(read(&mut filing, whole), NONE, "a first read");
        let _tern = filing.names("tern".to_owned());
        let _skiff = filing.names("skiff".to_owned());

        assert!(
            read(&mut filing, half).is_empty(),
            "a read that catches it mid-write takes nothing out"
        );
        assert!(
            read(&mut filing, whole).is_empty(),
            "nor does the read that finds it whole again"
        );
        assert!(
            read(&mut filing, half).is_empty(),
            "a line gone at one read only may be coming back"
        );
        assert_eq!(
            read(&mut filing, half),
            ["skiff"],
            "one gone two reads running is taken out"
        );
    }

    // A file a tool writes afresh at each read, as with a header saying
    // when, never read the same twice, so no line ever left it.
    #[test]
    fn a_line_gone_two_reads_running_is_taken_out_whatever_else_changed() {
        fn read(filing: &mut Filing, said: &str) -> Vec<String> {
            let lines = said.lines().filter(|line| !line.starts_with('#'));
            let gone = filing.read(said, lines.map(str::to_owned));
            gone.into_iter().map(|(line, _)| line).collect()
        }
        let mut filing = Filing::default();
        assert_eq!(read(&mut filing, "# at 1\ntern\nskiff\n"), NONE);
        let _tern = filing.names("tern".to_owned());
        let _skiff = filing.names("skiff".to_owned());

        assert!(
            read(&mut filing, "# at 2\ntern\n").is_empty(),
            "gone at one read only, it may be coming back"
        );
        assert_eq!(
            read(&mut filing, "# at 3\ntern\n"),
            ["skiff"],
            "gone two reads running, it is taken out, though the rest changed"
        );
    }

    // A line taken out of a changed file was named afresh by the same
    // read, so a stopped machine its line was taken from to leave it be
    // was dialled once more before its link ended.
    #[test]
    fn a_line_a_changed_file_lacks_is_not_named_afresh() {
        fn read(filing: &mut Filing, said: &str) -> Vec<String> {
            let gone = filing.read(said, said.lines().map(str::to_owned));
            gone.into_iter().map(|(line, _)| line).collect()
        }
        let mut filing = Filing::default();
        assert_eq!(read(&mut filing, "tern\nskiff\n"), NONE);
        let tern = filing.names("tern".to_owned());
        let skiff = filing.names("skiff".to_owned());
        let named = skiff.write();

        assert_eq!(read(&mut filing, "tern\n"), NONE, "gone at one read only");
        assert!(
            tern.write() > named,
            "the line it still has is named afresh"
        );
        assert_eq!(skiff.write(), named, "the line it lacks isn't");
        assert_eq!(read(&mut filing, "tern\nskiff\n"), NONE, "put back");
        assert!(skiff.write() > named, "put back, it is named afresh");
    }

    #[tokio::test]
    async fn a_links_file_that_cant_be_read_takes_nothing_out() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("vias");
        written(dir.path(), "moorage-link:tern\n");
        let mut found = Filed {
            listed: Vec::new(),
            file: vec![file.clone()],
            ssh_file: None,
            every: Duration::from_millis(10),
        }
        .found();
        let first = named(&mut found, 1).await;
        let (_, tern) = &first[0];

        // Refused, as others may write it, and emptied meanwhile.
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o666)).expect("set");
        std::fs::write(&file, "").expect("emptied");
        assert!(
            tokio::time::timeout(Duration::from_millis(200), tern.unnamed())
                .await
                .is_err(),
            "a file refused takes nothing out, whatever it says"
        );
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).expect("set");
        tokio::time::timeout(PATIENCE, tern.unnamed())
            .await
            .expect("read again, it takes out what it no longer names");
    }

    #[tokio::test]
    async fn with_no_file_only_the_listed_are_found() {
        let listed = vec![Way::Program(
            Program::parse("moorage-link:kestrel").expect("a via"),
        )];
        let mut found = Filed {
            listed,
            file: Vec::new(),
            ssh_file: None,
            every: READ_EVERY,
        }
        .found();

        assert_eq!(described(&mut found, 1).await, ["moorage-link kestrel"]);
        assert!(found.recv().await.is_none(), "and nothing after");
    }

    /// Writes the links file `file` as `said`: aside and moved in
    /// whole, so no read finds half, and for its owner alone to write
    /// whatever the mask of whoever runs this, since none else is read.
    fn put(file: &Path, said: &str) {
        use std::os::unix::fs::PermissionsExt as _;
        let aside = file.with_extension("new");
        std::fs::write(&aside, said).expect("written");
        std::fs::set_permissions(&aside, std::fs::Permissions::from_mode(0o644)).expect("set");
        std::fs::rename(&aside, file).expect("moved in");
    }

    // What reads a room's ways leaves out of its file each machine
    // home's list comes to name. A machine dialled for the ways' file
    // while home slept was unnamed as that file let it go: its link
    // ended and its sessions left the realm, though the file of home's
    // list named it by then, and the read after dialled it again (our
    // round on the pull that read several files: F2, F13, F18).
    #[tokio::test]
    async fn a_machine_another_file_names_stays_named_as_the_file_it_was_dialled_for_lets_it_go() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (homes, ways) = (dir.path().join("homes"), dir.path().join("ways"));
        put(&ways, "mycelium@192.0.2.7\n");
        let mut found = Filed {
            listed: Vec::new(),
            file: Vec::new(),
            ssh_file: Some(SshFile {
                files: vec![homes.clone(), ways.clone()],
                options: Vec::new(),
                command: "/bin/mycelium".to_owned(),
            }),
            every: Duration::from_millis(10),
        }
        .found();
        let (machine, held) = named(&mut found, 1).await.remove(0);
        assert_eq!(
            machine, "ssh mycelium@192.0.2.7",
            "dialled for the ways' file"
        );

        // Home's list comes to name it, with one more whose dial says
        // that file was read. Then the ways' file lets it go, each of
        // two reads of that shown by the dial of a line new to it.
        put(&homes, "mycelium@192.0.2.7\nmycelium@192.0.2.8\n");
        assert_eq!(described(&mut found, 1).await, ["ssh mycelium@192.0.2.8"]);
        put(&ways, "mycelium@192.0.2.9\n");
        assert_eq!(described(&mut found, 1).await, ["ssh mycelium@192.0.2.9"]);
        put(&ways, "mycelium@192.0.2.9\nmycelium@192.0.2.10\n");
        assert_eq!(
            described(&mut found, 1).await,
            ["ssh mycelium@192.0.2.10"],
            "and it is dialled no second time"
        );
        assert!(
            held.write() > 0,
            "named still, by the file of home's list, so its link never ended"
        );

        // It is that file's now: let go there too, nothing names it.
        put(&homes, "mycelium@192.0.2.8\n");
        tokio::time::timeout(PATIENCE, held.unnamed())
            .await
            .expect("named no longer once no file names it");
    }

    // A file that could be read no longer took a line on the word of
    // its last read, and nothing took it out after: a machine taken out
    // of the one file that could be read stayed linked until the node
    // started again (our round on the pull that passed lines on: F1,
    // F9, F17, F20).
    #[tokio::test]
    async fn a_line_passes_to_no_file_that_can_be_read_no_longer() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = |name: &str| dir.path().join(name);
        let (homes, lost, ways) = (file("homes"), file("lost"), file("ways"));
        put(&ways, "mycelium@192.0.2.7\nmycelium@192.0.2.8\n");
        let mut found = Filed {
            listed: Vec::new(),
            file: Vec::new(),
            ssh_file: Some(SshFile {
                files: vec![homes.clone(), lost.clone(), ways.clone()],
                options: Vec::new(),
                command: "/bin/mycelium".to_owned(),
            }),
            every: Duration::from_millis(10),
        }
        .found();
        let mut dialled = named(&mut found, 2).await;
        let (_, kept) = dialled.remove(1);
        let (_, let_go) = dialled.remove(0);

        // Two more files come to name one each, with one more apiece
        // whose dial says the file was read. Then one of them is gone.
        put(&homes, "mycelium@192.0.2.8\nmycelium@192.0.2.20\n");
        assert_eq!(described(&mut found, 1).await, ["ssh mycelium@192.0.2.20"]);
        put(&lost, "mycelium@192.0.2.7\nmycelium@192.0.2.21\n");
        assert_eq!(described(&mut found, 1).await, ["ssh mycelium@192.0.2.21"]);
        std::fs::remove_file(&lost).expect("taken away");

        // The ways' file lets both go, each of two reads of that shown
        // by the dial of a line new to it.
        put(&ways, "mycelium@192.0.2.9\n");
        assert_eq!(described(&mut found, 1).await, ["ssh mycelium@192.0.2.9"]);
        put(&ways, "mycelium@192.0.2.9\nmycelium@192.0.2.10\n");
        assert_eq!(described(&mut found, 1).await, ["ssh mycelium@192.0.2.10"]);
        assert!(
            kept.write() > 0,
            "the one a file that can be read names is named still"
        );
        tokio::time::timeout(PATIENCE, let_go.unnamed())
            .await
            .expect("the one only a file gone names is named no longer");
    }

    // Machines made by one machine each linked only to it, so a session on
    // one machine reached a session on the next only through that machine.
    #[tokio::test]
    async fn a_machine_added_to_the_ssh_file_is_dialled_over_ssh_without_a_restart() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        written(
            dir.path(),
            "mycelium@tern\n-oProxyCommand=true\nmycelium@skiff true\n",
        );
        let mut found = Filed {
            listed: Vec::new(),
            file: Vec::new(),
            ssh_file: Some(SshFile {
                files: vec![dir.path().join("vias")],
                options: vec!["IdentityFile=/k".to_owned()],
                command: "/bin/mycelium".to_owned(),
            }),
            every: Duration::from_millis(10),
        }
        .found();

        let first = tokio::time::timeout(PATIENCE, found.recv())
            .await
            .expect("a dial in time")
            .expect("a dial");
        let Way::Ssh(tern) = &first.dial else {
            panic!("a dial over SSH: {:?}", first.dial);
        };
        assert_eq!(tern.destination, "mycelium@tern");
        assert_eq!(tern.options, ["IdentityFile=/k"], "with the options given");
        assert_eq!(tern.command, "/bin/mycelium", "and the command given");
        written(dir.path(), "mycelium@tern\nmycelium@osprey\n");
        assert_eq!(
            described(&mut found, 1).await,
            ["ssh mycelium@osprey"],
            "only the new line, neither a flag nor a line with a space dialled"
        );
    }

    /// The dials found in the file of SSH links in `dir`, read every
    /// ten milliseconds.
    fn ssh_filed(dir: &Path) -> mpsc::UnboundedReceiver<Found<Way>> {
        Filed {
            listed: Vec::new(),
            file: Vec::new(),
            ssh_file: Some(SshFile {
                files: vec![dir.join("vias")],
                options: Vec::new(),
                command: "mycelium".to_owned(),
            }),
            every: Duration::from_millis(10),
        }
        .found()
    }

    /// The next dial `found` has, which is one over SSH, with what
    /// names it, failing past [`PATIENCE`].
    async fn over_ssh(found: &mut mpsc::UnboundedReceiver<Found<Way>>) -> (Ssh, Named) {
        let found = tokio::time::timeout(PATIENCE, found.recv())
            .await
            .expect("a dial in time")
            .expect("a dial");
        let Way::Ssh(ssh) = found.dial else {
            panic!("a dial over SSH: {:?}", found.dial);
        };
        (ssh, found.named)
    }

    // A name is read as its line is first dialled, and a line taken
    // out of its file and put back is dialled afresh, so it is
    // named as its file says by then. Nothing held that (our council
    // 000038: F4 and F13).
    #[tokio::test]
    async fn a_line_put_back_is_named_as_its_file_then_says() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (wren, osprey) = ("mycelium@192.0.2.10", "mycelium@192.0.2.11");
        written(
            dir.path(),
            &format!("{wren}\n# {wren} is named wren\n{osprey}\n"),
        );
        let mut found = ssh_filed(dir.path());
        let (first, named) = over_ssh(&mut found).await;
        assert_eq!(
            (first.destination.as_str(), first.lined.as_deref()),
            (wren, Some("wren")),
            "a line is named as its file says when it is first dialled"
        );
        let (other, _still) = over_ssh(&mut found).await;
        assert_eq!(
            other.destination, osprey,
            "the line after it is dialled too"
        );

        written(dir.path(), &format!("{osprey}\n"));
        tokio::time::timeout(PATIENCE, named.unnamed())
            .await
            .expect("a line taken out of the file ends its link");
        written(
            dir.path(),
            &format!("{osprey}\n{wren}\n# {wren} is named gull\n"),
        );
        let (again, _) = over_ssh(&mut found).await;
        assert_eq!(
            (again.destination.as_str(), again.lined.as_deref()),
            (wren, Some("gull")),
            "a line put back is named as its file says by then"
        );
    }

    // A name is read as its line is first dialled, yet every read
    // judged each line's names anew: of a line long dialled, and
    // held to the name it was dialled with, a later read said it
    // «is held to no name», which was untrue and spent the once it
    // is said (our council 000038: F1, F9, F14 and F18).
    #[tokio::test]
    async fn a_read_says_of_no_line_dialled_already_that_it_is_held_to_no_name() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (wren, osprey) = ("mycelium@192.0.2.10", "mycelium@192.0.2.11");
        let heron = "mycelium@192.0.2.12";
        written(dir.path(), &format!("{wren}\n# {wren} is named wren\n"));
        let mut found = ssh_filed(dir.path());
        let (first, _named) = over_ssh(&mut found).await;
        assert_eq!(
            (first.destination.as_str(), first.lined.as_deref()),
            (wren, Some("wren")),
            "a line is named as its file says when it is first dialled"
        );

        // Its file then gives it a second name, and a line more:
        // the read that dials that line has read the first's too.
        written(
            dir.path(),
            &format!("{wren}\n# {wren} is named wren\n# {wren} is named gull\n{osprey}\n"),
        );
        let (second, _still) = over_ssh(&mut found).await;
        assert_eq!(second.destination, osprey, "the line added is dialled");
        // And then ends on a name for it cut short, with one more.
        written(
            dir.path(),
            &format!("{wren}\n# {wren} is named wren\n{osprey}\n{heron}\n# {wren} is named gu"),
        );
        let (third, _kept) = over_ssh(&mut found).await;
        assert_eq!(third.destination, heron, "the line added is dialled");

        let said = crate::lines::said();
        let judged: Vec<&String> = (said.iter())
            .filter(|line| line.contains("held to no"))
            .collect();
        assert!(
            judged.is_empty(),
            "a line dialled already, held to the name it was dialled with, was said to be \
             held to none: {judged:?}"
        );
    }

    // A last line no newline ends was taken for a naming line cut
    // short only once the first letter of its name was written: a
    // write caught a word sooner left the name before it standing,
    // and said nothing (our council 000038: F3, F10, F16 and F19).
    // It is one wherever what is written so far could go on to
    // name the destination.
    #[test]
    fn a_last_line_cut_short_at_any_word_of_a_naming_line_is_one_no_newline_ends() {
        let at = "mycelium@192.0.2.1";
        let whole = format!("{at}\n# {at} is named wren\n");
        let cut = [
            "#",
            "# ",
            "# myc",
            "# mycelium@192.0.2.1",
            "# mycelium@192.0.2.1 ",
            "# mycelium@192.0.2.1 i",
            "# mycelium@192.0.2.1 is",
            "# mycelium@192.0.2.1 is nam",
            "# mycelium@192.0.2.1 is named",
            "# mycelium@192.0.2.1 is named ",
            "# mycelium@192.0.2.1 is named gu",
            "  # mycelium@192.0.2.1 is named gu ",
        ];
        for tail in cut {
            assert!(
                names_unended(&format!("{whole}{tail}"), at),
                "{tail:?} may go on to name the line's machine"
            );
        }
        let other = [
            "",
            "# note",
            "# mycelium@192.0.2.10",
            "# mycelium@192.0.2.1 was",
            "# mycelium@192.0.2.1 isn",
            "# mycelium@192.0.2.1x is named gu",
            "# mycelium@192.0.2.1 is named gull too",
            "mycelium@192.0.2.2",
        ];
        for tail in other {
            assert!(
                !names_unended(&format!("{whole}{tail}"), at),
                "{tail:?} can go on to no name for the line's machine"
            );
        }
    }

    // What a file of SSH links may say of the machine a line reaches
    // had no test beside its reader (our council 000032: F5, F12, F17
    // and F24). A naming line is `#`, then four words and no more,
    // the destination letter for letter; the same name twice is one
    // name, and two names are both given back for the caller to
    // refuse.
    #[test]
    fn a_naming_line_is_four_words_after_its_hash_for_its_destination_letter_for_letter() {
        let said = "mycelium@192.0.2.1\n\
                    # mycelium@192.0.2.1 is named wren\n\
                    #mycelium@192.0.2.2 is named osprey\n\
                    \t #  mycelium@192.0.2.3   is  named  tern  \n\
                    # mycelium@192.0.2.4 is named gull too\n\
                    # mycelium@192.0.2.4 named gull\n\
                    mycelium@192.0.2.4 is named gull\n\
                    # mycelium@192.0.2.11 is named heron\n\
                    # mycelium@192.0.2.5 is named plover\n\
                    # mycelium@192.0.2.5 is named plover\n\
                    # mycelium@192.0.2.6 is named egret\n\
                    # mycelium@192.0.2.6 is named dunlin\n";
        let names = |destination: &str| -> Vec<String> {
            named_in(said, destination).into_iter().collect()
        };
        assert_eq!(names("mycelium@192.0.2.1"), ["wren"], "and no other line's");
        assert_eq!(
            names("mycelium@192.0.2.2"),
            ["osprey"],
            "no space after `#`"
        );
        assert_eq!(names("mycelium@192.0.2.3"), ["tern"], "spaces between");
        assert_eq!(
            names("mycelium@192.0.2.4"),
            NONE,
            "five words, three, no `#`"
        );
        assert_eq!(
            names("mycelium@192.0.2.5"),
            ["plover"],
            "one name said twice"
        );
        assert_eq!(
            names("mycelium@192.0.2.6"),
            ["dunlin", "egret"],
            "two names"
        );
        assert_eq!(names("192.0.2.1"), NONE, "the destination whole");
        assert_eq!(
            names("mycelium@192.0.2.7"),
            NONE,
            "a line the file names none for"
        );
    }

    // A name is read the once, as its line is first dialled, and a
    // last line no newline ends may be one caught half written: a
    // name cut short would be read for good (our council 000032: F5,
    // F12, F17 and F24).
    #[test]
    fn a_naming_line_no_newline_ends_names_nothing() {
        let said = "mycelium@192.0.2.1\n# mycelium@192.0.2.1 is named wr";
        assert_eq!(
            named_in(said, "mycelium@192.0.2.1"),
            BTreeSet::new(),
            "a last line no newline ends is read as whole"
        );
        let whole = format!("{said}en\n");
        assert_eq!(
            named_in(&whole, "mycelium@192.0.2.1"),
            BTreeSet::from(["wren".to_owned()]),
            "once a newline ends it, it names"
        );
    }

    /// The name that holds the far end of a line, and the name the
    /// ways are to bear out for it ([`Lined::holds`],
    /// [`Lined::weighed`]), as its dial says them.
    type HeldBy = (Option<String>, Option<String>);

    /// What holds the far end of the line to 192.0.2.7 as two files
    /// of SSH links name it, one after the other: as it is first
    /// dialled for the file given first, and again once that file
    /// has let it go and the second has taken it. Each file names
    /// the machine there as `names` says, or names nothing for it.
    /// The file written from the ways is the first where
    /// `ways_first`, and else the second; no way is kept, so a name
    /// it gives waits.
    async fn handed_on(names: [Option<&str>; 2], ways_first: bool) -> [HeldBy; 2] {
        handed_over(names, ways_first).await.0
    }

    /// What [`handed_on`] gives, and beside it whether the line is
    /// marked a line of the file written from the ways
    /// ([`Lined::of_ways`]), as it is first dialled and again once
    /// the second file has taken it.
    async fn handed_over(names: [Option<&str>; 2], ways_first: bool) -> ([HeldBy; 2], [bool; 2]) {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (apart, beside) = (dir.path().join("apart"), dir.path().join("ways"));
        std::fs::create_dir(&apart).expect("a folder apart");
        std::fs::create_dir(&beside).expect("the folder the ways are written to");
        let (homes, ways) = (apart.join("ssh-file"), beside.join("ssh-file"));
        let files = if ways_first {
            [ways, homes]
        } else {
            [homes, ways]
        };
        let line = "mycelium@192.0.2.7";
        let said = |name: Option<&str>| match name {
            Some(name) => format!("{line}\n# {line} is named {name}\n"),
            None => format!("{line}\n"),
        };
        put(&files[0], &said(names[0]));
        put(&files[1], &said(names[1]));
        let places = Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().to_owned(),
            state: dir.path().join("state"),
        };
        let mut found = Filed {
            listed: Vec::new(),
            file: Vec::new(),
            ssh_file: Some(SshFile {
                files: files.to_vec(),
                options: Vec::new(),
                command: "/bin/mycelium".to_owned(),
            }),
            every: Duration::from_millis(10),
        }
        .weighed_by(Some(beside.join("written").as_path()), &places)
        .found();
        let (ssh, held) = over_ssh(&mut found).await;
        assert_eq!(ssh.destination, line, "dialled for the file given first");
        let held_by = |ssh: &Ssh| {
            let lined = ssh.lined.as_ref();
            (
                lined.and_then(Lined::holds).map(str::to_owned),
                lined.and_then(Lined::weighed).map(str::to_owned),
            )
        };
        let of_ways = |ssh: &Ssh| ssh.lined.as_ref().is_some_and(Lined::of_ways);
        let first = (held_by(&ssh), of_ways(&ssh));

        // The first file lets it go, each of two reads of that shown
        // by the dial of a line new to it, and the second takes it.
        put(&files[0], "mycelium@192.0.2.9\n");
        assert_eq!(described(&mut found, 1).await, ["ssh mycelium@192.0.2.9"]);
        put(&files[0], "mycelium@192.0.2.9\nmycelium@192.0.2.10\n");
        assert_eq!(described(&mut found, 1).await, ["ssh mycelium@192.0.2.10"]);
        assert!(held.write() > 0, "named still, so its link never ended");
        ([first.0, held_by(&ssh)], [first.1, of_ways(&ssh)])
    }

    // A line two files name is dialled for the first, and passes to
    // the second as the first lets it go, its link going on. Its
    // name was read as it was first dialled and at no read after,
    // so it stayed for the dial's whole life what its first file
    // made it, whatever the file that had taken it gave: until the
    // node started again (our council on weighing a name at each
    // link, 000059: F22). A name the file written from the ways
    // gave, which waits for a way kept to bear it out, is its
    // writer's word once a file that lies apart takes the line.
    #[tokio::test]
    async fn a_line_the_ways_file_named_is_held_by_its_writers_word_once_another_file_takes_it() {
        let [first, passed] = handed_on([Some("plover"), Some("plover")], true).await;
        assert_eq!(
            first,
            (None, Some("plover".to_owned())),
            "dialled for the file written from the ways, its name waits for a way kept"
        );
        assert_eq!(
            passed,
            (Some("plover".to_owned()), None),
            "a line a file that lies apart took is weighed by the ways still"
        );
    }

    // And the other way about, which is a made machine's: its maker's list
    // is read first and names each line, and a line that file lets go, as
    // its maker lists the machine no longer, passes to the file written
    // from the ways. A name that file gives is one for the ways kept to
    // bear out, and it held as its writer's word, weighed by nothing.
    #[tokio::test]
    async fn a_line_a_writer_named_has_its_name_weighed_once_the_ways_file_takes_it() {
        let [first, passed] = handed_on([Some("plover"), Some("plover")], false).await;
        assert_eq!(
            first,
            (Some("plover".to_owned()), None),
            "dialled for a file that lies apart, it is held to its writer's word"
        );
        assert_eq!(
            passed,
            (None, Some("plover".to_owned())),
            "a line the file written from the ways took is held by a word that file never gave"
        );
    }

    // A line its first file named nothing for was held to no name
    // for good, though the file that took it names it.
    #[tokio::test]
    async fn a_line_no_name_was_given_takes_the_name_of_the_file_it_passes_to() {
        let [first, passed] = handed_on([None, Some("plover")], true).await;
        assert_eq!(first, (None, None), "its first file names nothing for it");
        assert_eq!(
            passed,
            (Some("plover".to_owned()), None),
            "a line the file that took it names is held to no name still"
        );
    }

    // And a line its first file named stayed held to that name
    // though the file that took it names nothing for it, as the
    // file a machine writes from its ways names none today.
    #[tokio::test]
    async fn a_line_a_writer_named_is_held_to_no_name_once_a_file_that_names_none_takes_it() {
        let [first, passed] = handed_on([Some("plover"), None], false).await;
        assert_eq!(
            first,
            (Some("plover".to_owned()), None),
            "dialled for a file that lies apart, it is held to its writer's word"
        );
        assert_eq!(
            passed,
            (None, None),
            "a line the file that took it names nothing for is held to a name no file gives"
        );
    }

    // The mark of a line of the file written from the ways follows
    // the file that has the line, a name or none: a line no file
    // names is that file's once it takes it, and a hand's once a
    // file apart does (#2407, whose council, 000072: F1, F8, F18,
    // F25, found the passing's half reached by no case).
    #[tokio::test]
    async fn a_line_is_marked_the_ways_files_as_that_file_takes_it_and_not_once_it_lets_it_go() {
        for names in [None, Some("plover")] {
            let (_, of_ways) = handed_over([None, names], false).await;
            assert_eq!(
                of_ways,
                [false, true],
                "taken by the file written from the ways, which names it {names:?}"
            );
            let (_, of_ways) = handed_over([names, None], true).await;
            assert_eq!(
                of_ways,
                [true, false],
                "let go by the file written from the ways, which named it {names:?}"
            );
        }
    }

    // A dial that reaches the weighing with no record of what its
    // file names is a line of the file written from the ways all
    // the same, and was left unmarked: the link over it read as a
    // hand's, which a maker kept on an end's own first word still
    // vouches for (the security desk's second fact on #2407,
    // 92ab893a; our council on it, 000072: F22). No road makes such
    // a dial today, each line being given its record before it is
    // weighed, so this holds the weighing itself.
    #[tokio::test]
    async fn a_dial_no_record_names_is_marked_a_line_of_the_ways_file_as_it_is_weighed() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut file = Followed::new(dir.path().join("ssh-file"));
        file.from_ways = Some(Places {
            quests: dir.path().join("quests"),
            scratch: dir.path().join("scratch"),
            home: dir.path().to_owned(),
            state: dir.path().join("state"),
        });
        let ssh = Ssh {
            destination: "mycelium@192.0.2.7".to_owned(),
            options: Vec::new(),
            command: "/bin/mycelium".to_owned(),
            named: Some(Arc::default()),
            held: None,
            lined: None,
        };

        let ssh = file.weighed(ssh).await;

        assert!(
            ssh.lined.as_ref().is_some_and(Lined::of_ways),
            "weighed with no record, it is marked a line of the file written from the ways"
        );
    }
}
