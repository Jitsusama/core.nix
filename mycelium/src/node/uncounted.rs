//! The joins of the conversations a pi host here holds that a node
//! can't count, and the file that tells a node started again which
//! those are.
//!
//! A node counts the joins of such a conversation said at its own
//! socket ([`super::joins`]), and says how many stand and since
//! when none does. A join it was never told of, or was told of
//! before it began, it can't count. Of a conversation such a join
//! may stand on it says how many stand only while one it knows of
//! does, and never that none does: nobody there is said only where
//! the node can tell it.
//!
//! Two kinds of join are so. One begun under a build from before
//! joins said their own says nothing for as long as it runs. It can
//! only be of a conversation that stood as the first node that
//! keeps this file began, so each of those is kept as untold until
//! no presence here says a host holds it. And one told a node that
//! has since stopped tells the node started in its place only after
//! its own wait ([`crate::rejoin::tells`]). So each join taken is
//! kept here by the process that told it, and a node started again
//! owes each to that process: a conversation is counted again once
//! every join owed of it was told again by its process, or it
//! ended. A process that left while no node ran never tells again,
//! so its conversation stays uncounted until it ends. A number
//! another process took since is that process's, the one that had
//! it being gone, so it tells in its place. A node owes as many
//! joins as one keeps at the most ([`OWED_MOST`]): where the file
//! names more, as it can once nodes have started over joins that
//! never told again, each conversation it names is untold rather.
//!
//! The file is of one boot: no join outlasts the machine's start,
//! so one kept in another boot says nothing. It is written as a
//! join of a conversation hosted here is taken or leaves and as one
//! kept is let go. Where it can't be written none is left, so the
//! node after this one finds none and takes every conversation
//! standing then for untold, rather than read a count that is no
//! longer so. The log says that once, as first the node holds
//! something the file would say: one that keeps nothing yet and
//! leaves no file says nothing of where it would keep it.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The most joins a node owes the processes that told the nodes
/// before it: as many as a node keeps.
const OWED_MOST: usize = super::joins::MOST;

/// A conversation a pi host on this node's machine holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hosted {
    /// The host's key.
    pub host: String,
    /// The conversation's id.
    pub conversation: String,
}

impl Hosted {
    /// The conversation `presence` says a pi host holds, where it
    /// says one.
    #[must_use]
    pub fn said_by(presence: &serde_json::Value) -> Option<Self> {
        let said = presence.get("hosted")?;
        Some(Self {
            host: said.get("host")?.as_str()?.to_owned(),
            conversation: said.get("conversation")?.as_str()?.to_owned(),
        })
    }

    /// Each conversation the presences of this machine's own
    /// sessions among `presences` say a pi host holds, whatever
    /// each says of running: one woken whose pi hasn't named itself
    /// yet is held as much as one that runs.
    #[must_use]
    pub fn among(presences: &[crate::store::Presence]) -> Vec<Self> {
        let here = |presence: &&crate::store::Presence| presence.elsewhere.is_none();
        let said = |presence: &crate::store::Presence| Self::said_by(&presence.body);
        presences.iter().filter(here).filter_map(said).collect()
    }
}

/// A join of a conversation hosted here, by the process that told
/// a node of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Told {
    /// The host's key.
    pub host: String,
    /// The conversation's id.
    pub conversation: String,
    /// The number of the process that told it, where the node could
    /// tell one.
    pub process: Option<i32>,
}

impl Told {
    fn is_of(&self, host: &str, conversation: &str) -> bool {
        self.host == host && self.conversation == conversation
    }
}

/// The file as written.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Written {
    /// The boot it was kept in, where the machine told one.
    boot: Option<String>,
    /// Each conversation a join that never tells may stand on.
    untold: Vec<Hosted>,
    /// Each join told and not known to have left.
    told: Vec<Told>,
}

/// What a node can't count of the joins of the conversations hosted
/// here.
#[derive(Debug, Default)]
pub struct Uncounted {
    /// Where it is kept. A node given none keeps nothing and owes
    /// nothing.
    file: Option<PathBuf>,
    /// This boot, where the machine told one.
    boot: Option<String>,
    /// Each conversation that stood as the first node that kept
    /// this began, until it ends.
    untold: Vec<Hosted>,
    /// Each join a node before this one was told, until its process
    /// tells this one or its conversation ends.
    owed: Vec<Told>,
    /// Whether the log was told the file can't be written, and it
    /// has not been written since.
    unwritten: bool,
}

/// How the file a node began by read.
enum Read {
    /// As written in this boot, or in one the machine can't tell
    /// from this.
    Kept(Written),
    /// Written in another boot, so nothing in it stands.
    Another,
    /// Not there, or not to be read, and why.
    Unkept(String),
}

/// Whether `error` says no file is at the path asked: none by its
/// name, or a folder on the way to it being no folder.
fn none_there(error: &io::Error) -> bool {
    use io::ErrorKind::{NotADirectory, NotFound};
    matches!(error.kind(), NotFound | NotADirectory)
}

fn read(file: &Path, boot: Option<&str>) -> Read {
    let bytes = match fs::read(file) {
        Ok(bytes) => bytes,
        Err(error) if none_there(&error) => {
            return Read::Unkept("isn't there".to_owned());
        }
        Err(error) => return Read::Unkept(format!("can't be read ({error})")),
    };
    match serde_json::from_slice::<Written>(&bytes) {
        Ok(written) => match (written.boot.as_deref(), boot) {
            (Some(kept), Some(now)) if kept != now => Read::Another,
            _ => Read::Kept(written),
        },
        Err(error) => Read::Unkept(format!("can't be read ({error})")),
    }
}

impl Uncounted {
    /// What the node beginning now in `boot` can't count, by what
    /// `file` says the nodes before it kept. Where no node kept
    /// one that can be read, each conversation `hosted` says a host
    /// here holds now is untold, and the file is written.
    #[must_use]
    pub fn began(
        file: PathBuf,
        boot: Option<String>,
        hosted: impl FnOnce() -> Vec<Hosted>,
    ) -> Self {
        let kept = read(&file, boot.as_deref());
        let mut began = Self {
            file: Some(file),
            boot,
            ..Self::default()
        };
        match kept {
            Read::Kept(written) => {
                began.untold = written.untold;
                began.owe(written.told);
            }
            Read::Another => began.keep(Vec::new()),
            Read::Unkept(why) => {
                began.untold = hosted();
                began.says_untold(&why);
                began.keep(Vec::new());
            }
        }
        began
    }

    /// Tells the log what a node that found no file takes for
    /// untold, where it takes any.
    fn says_untold(&self, why: &str) {
        let (Some(file), false) = (&self.file, self.untold.is_empty()) else {
            return;
        };
        said!(
            "{} {why}, so this node takes it that none before it kept the joins told it: \
             of every conversation a pi host here holds now, {} in all, it says how many \
             joins stand only while one told it does, and never that none does, until that \
             conversation ends",
            file.display(),
            self.untold.len()
        );
    }

    /// Owes each of `told`, the joins the nodes before this one
    /// kept as told them, and tells the log. Past [`OWED_MOST`] of
    /// them it owes none: each conversation they name is untold
    /// until it ends, so what a node holds of the nodes before it
    /// stays bounded however many started over joins that never
    /// told again, and the file is written so.
    fn owe(&mut self, told: Vec<Told>) {
        if told.len() <= OWED_MOST {
            self.owed = told;
            self.says_owed();
            return;
        }
        said!(
            "the nodes before this one kept {} joins of conversations a pi host here holds \
             as told them, more than the {OWED_MOST} a node owes: it owes none of them, and \
             of each conversation they name it says how many joins stand only while one \
             told it does, and never that none does, until that conversation ends",
            told.len()
        );
        for Told {
            host, conversation, ..
        } in told
        {
            if !self.of(&host, &conversation) {
                self.untold.push(Hosted { host, conversation });
            }
        }
        self.keep(Vec::new());
    }

    /// Tells the log how many joins this node owes, where it owes
    /// any.
    fn says_owed(&self) {
        if self.owed.is_empty() {
            return;
        }
        said!(
            "joins of conversations a pi host here holds, {} in all, were told the node \
             before this one and not this one yet: of each such conversation it says how \
             many joins stand only while one told it does, and never that none does, until \
             every join owed of it was told again by its process or that conversation ends",
            self.owed.len()
        );
    }

    /// Whether a join this node can't count may stand on
    /// `conversation` of `host`.
    #[must_use]
    pub fn of(&self, host: &str, conversation: &str) -> bool {
        let untold = |one: &Hosted| one.host == host && one.conversation == conversation;
        self.untold.iter().any(untold) || self.owed.iter().any(|one| one.is_of(host, conversation))
    }

    /// Whether this node can't count some join.
    #[must_use]
    pub fn any(&self) -> bool {
        !(self.untold.is_empty() && self.owed.is_empty())
    }

    /// Lets go of one join owed that `told` is, where one is: its
    /// process told this node again. One no process is named for is
    /// nobody's to tell again.
    pub fn told_again(&mut self, told: &Told) {
        let same = |owed: &Told| told.process.is_some() && owed == told;
        if let Some(place) = self.owed.iter().position(same) {
            self.owed.remove(place);
        }
    }

    /// Lets go of each conversation untold, and each join owed,
    /// that `held` no longer says a host here holds. Answers
    /// whether any went.
    pub fn ended(&mut self, held: &[Hosted]) -> bool {
        let before = self.untold.len() + self.owed.len();
        let holds = |host: &str, conversation: &str| {
            (held.iter()).any(|one| one.host == host && one.conversation == conversation)
        };
        self.untold
            .retain(|one| holds(&one.host, &one.conversation));
        self.owed.retain(|one| holds(&one.host, &one.conversation));
        before != self.untold.len() + self.owed.len()
    }

    /// Writes the file anew: what is untold, and each join told and
    /// not known to have left, those in `standing` and those owed.
    /// Where it can't be written none is left, and the log is told
    /// once until it is written again. A node that holds nothing
    /// the file would say, and leaves none, says nothing yet: the
    /// node after it finds none and says so itself.
    pub fn keep(&mut self, standing: Vec<Told>) {
        let Some(file) = &self.file else {
            return;
        };
        let written = Written {
            boot: self.boot.clone(),
            untold: self.untold.clone(),
            told: standing.into_iter().chain(self.owed.clone()).collect(),
        };
        let Err(error) = write(file, &written) else {
            self.unwritten = false;
            return;
        };
        let says_nothing = written.untold.is_empty() && written.told.is_empty();
        let left = match fs::remove_file(file) {
            Err(left) if !none_there(&left) => format!(
                "it can't be taken away either ({left}), so a node started here after this \
                 one reads it as it stood"
            ),
            _ if says_nothing => return,
            _ => "no such record is left, so a node started here after this one counts \
                  none of the conversations standing as it begins until each ends"
                .to_owned(),
        };
        if !self.unwritten {
            said!(
                "the joins told this node of the conversations a pi host here holds can't \
                 be kept ({}: {error}); {left}",
                file.display()
            );
        }
        self.unwritten = true;
    }
}

/// Writes `written` to `file` whole, beside it first and renamed
/// into place, so a reader never finds it half written. Nothing is
/// flushed to the disk: the file says nothing in another boot, and
/// a node's own end loses nothing the machine holds.
fn write(file: &Path, written: &Written) -> io::Result<()> {
    let beside = file.with_extension("json.new");
    fs::write(&beside, serde_json::to_vec(written)?)?;
    fs::rename(&beside, file)
}
