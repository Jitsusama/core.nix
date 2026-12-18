//! What a machine asks to be told of an outside source its maker's machine
//! reads: the ask as it crosses, its bounds, what a link holds of the asks,
//! whether the fences a machine says are handed to the node, and the end's
//! answer to one, asked of its machine's node.

use std::collections::BTreeMap;
use std::collections::HashMap;
use std::collections::HashSet;
use std::io;
use std::path::PathBuf;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::{mpsc, oneshot};

use crate::link::{Dialled, End};
use crate::store::Store;
use crate::wire::{Reply, Response};

/// What a machine asks to be told of an outside source ([`Frame::Senses`]).
///
/// [`Frame::Senses`]: crate::link::Frame::Senses
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Senses {
    /// Which ask, so what it answers finds it.
    pub ask: u64,
    /// The source, as a unit opens with it.
    pub source: String,
    /// The units the machine's cells sense of that source.
    pub units: Vec<String>,
    /// The count the machine has read up to, or none for all.
    #[serde(default)]
    pub after: u64,
    /// The fence the cell that senses each unit runs in on the machine, by
    /// the unit as `units` says it, which this end hands its node only
    /// where [`Fences::HandedOn`]: as the machine's node asked
    /// ([`starts::Asks::senses`]), and none from an end built before the
    /// word.
    ///
    /// [`starts::Asks::senses`]: crate::link::starts::Asks::senses
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub fences: BTreeMap<String, crate::declared::Kind>,
}

/// The most units one ask of what a machine senses names.
pub(crate) const SENSES_MOST: usize = 1024;

/// The most lines one answer to it holds, and the most units it says
/// are shut.
pub(crate) const SENSED_MOST: usize = 1024;

/// The longest line this machine's node answers one in, in bytes,
/// its end counted: what one answer may cost this end to hold and
/// its link to write. It isn't sized from what a line holds, and an
/// answer within the counts can pass it, as a source whose fields
/// run long does; one past it is refused whole, so a node is to cut
/// what it answers to fit and say the count to ask on from.
pub(crate) const SENSED_LONGEST: usize = 1024 * 1024;

/// How many sources' asks a link holds at once.
const SENSES_AT_ONCE: usize = 8;

/// How long this machine's node is waited on to answer one: the hour
/// the node itself holds an ask nothing moved for, and a minute for
/// its answer to come.
pub(in crate::link) const SENSES_WITHIN: Duration = Duration::from_secs(61 * 60);

/// What a link holds of what the other end's machine, an agents' machine,
/// asks to be told of outside sources this machine reads
/// ([`End::senses_here`]).
pub(in crate::link) struct Sensing {
    /// Whether both ends said they carry it.
    said: bool,
    /// Whether the other end is a worker of this machine or a machine
    /// its way in releases, one its node made.
    made: bool,
    /// Whether the other end's way in pinned its name.
    pinned: bool,
    /// Whether the fence the other end says each unit's cell runs in
    /// is handed to this machine's node.
    fences: Fences,
    /// The ask held of each source, and what ends its wait as it is
    /// dropped.
    pub(in crate::link) held: HashMap<String, (u64, oneshot::Sender<()>)>,
    /// How long this machine's node is waited on for one answer.
    within: Duration,
    /// What the log said of asks refused or dropped, each once.
    told: HashSet<String>,
    /// The other way about: the asks of what this machine, an agents'
    /// machine, senses that its node made of an end that never said it
    /// tells one, after the first, which was told so; none until that first
    /// ([`End::too_old`]).
    pub(in crate::link) unheard: Option<Vec<oneshot::Sender<Reply>>>,
}

/// Whether the fence a machine says each unit's cell runs in is handed to
/// this machine's node ([`Senses::fences`]): only where this end dialled it
/// by a way of its node's own program, which releases it, and knew its name
/// before its hello ([`fences_of`]): a make of this node's booked that very
/// name, or the place the program was given, as by a line of the node's
/// links file, is that name letter for letter, or a link over that way said
/// the name before this one. A way keeps the names any machine said over
/// it, so the last is "some machine this program reached at that place said
/// it", and a way's first link at a place that isn't its name hands none
/// until it is dialled again. Whoever asked the make or wrote the line, an
/// agent or the person, the machine's node is the same, and it says
/// the fence. An end that came in, a key let in, a line of the SSH
/// file reached or a hand dialled by its own way says none this
/// node takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::link) enum Fences {
    /// Handed on as the machine says them.
    HandedOn,
    /// Dropped, so the node judges every unit at the strictest, for
    /// the reason said, which the log says once a link.
    Dropped(String),
}

/// Whether the fences a machine says reach this machine's node
/// ([`Fences`]), by what this end knew of its far end, which said it
/// is `said`, before its hello: whether its way in `releases` it,
/// whether a make of this node's booked that name (`name_booked`),
/// what this node's dial says of it ([`dialled_over`]), and the
/// names its way reached before, read before the hello, where it
/// has a way ([`Store::reached_over`]). A read that fails hands none
/// by it. `name_booked` itself, which a lend follows, is left as it
/// is: a place or a way's names book nothing.
///
/// [`dialled_over`]: crate::link::dialled::dialled_over
pub(in crate::link) fn fences_of(
    releases: bool,
    name_booked: bool,
    dialled: Dialled,
    reached: Option<io::Result<Vec<String>>>,
    said: &str,
) -> Fences {
    if !releases {
        return Fences::Dropped(
            "no program of this node's that releases it dialled it: it came in, a key let it \
             in or a line of the SSH file reached it"
                .to_owned(),
        );
    }
    if name_booked || dialled == Dialled::Placed {
        return Fences::HandedOn;
    }
    let unbooked = format!("no make of this node's booked {said} and no place dialled is it");
    match reached {
        Some(Ok(names)) if names.iter().any(|name| name == said) => Fences::HandedOn,
        Some(Ok(_)) => Fences::Dropped(format!(
            "{unbooked}, and no link over its way said that name before this one"
        )),
        Some(Err(error)) => Fences::Dropped(format!(
            "{unbooked}, and what its way reached before can't be read ({error})"
        )),
        None => Fences::Dropped(format!("{unbooked}, and no way of a program reached it")),
    }
}

impl Sensing {
    /// Why this end takes no word the other end's node says of where
    /// its sessions run, where it takes none: a hold said is read by
    /// the proof a fence said is handed on by ([`Fences`]), since a
    /// session's fence is its hold's.
    pub(in crate::link) fn untaken(&self) -> Option<&str> {
        match &self.fences {
            Fences::HandedOn => None,
            Fences::Dropped(why) => Some(why),
        }
    }

    /// A link that holds no ask yet.
    pub(in crate::link) fn new(said: bool, made: bool, pinned: bool, fences: Fences) -> Self {
        Self {
            said,
            made,
            pinned,
            fences,
            held: HashMap::new(),
            within: SENSES_WITHIN,
            told: HashSet::new(),
            unheard: None,
        }
    }

    /// Says `line` on the log, unless this link said it before.
    fn tell(&mut self, line: String) {
        if !self.told.contains(&line) {
            said!("{line}");
            self.told.insert(line);
        }
    }
}

/// Asks this machine's node at `node` what the room `asked` names is
/// told of the units it senses, and answers `ask` with it through
/// `back`: the node's answer where it is one to that ask and within
/// its bounds, at most [`SENSED_MOST`] lines and as many units shut
/// in a line of at most [`SENSED_LONGEST`] bytes, and else why none.
/// The node holds the ask until something moved, its own hour at
/// most, so it is waited on for `within` and no longer; a node
/// built before 10 December 2026 answers at once, and its room
/// asks again a minute on. Once
/// `stopped` is dropped, as a later ask of the source takes this
/// one's place or the link ends, the node is hung up on, which ends
/// its wait, and the ask is answered that it was let go.
pub(in crate::link) async fn sensed_by_node(
    (node, here): (PathBuf, String),
    asked: crate::wire::Request,
    (ask, back): (u64, mpsc::UnboundedSender<(u64, Reply)>),
    within: Duration,
    mut stopped: oneshot::Receiver<()>,
) {
    let asking = async {
        let unanswered = |error: io::Error| format!("{here}'s node didn't answer: {error}");
        let (reading, mut writing) = tokio::net::UnixStream::connect(&node)
            .await
            .map_err(unanswered)?
            .into_split();
        let mut line = serde_json::to_string(&asked).map_err(|error| error.to_string())?;
        line.push('\n');
        writing
            .write_all(line.as_bytes())
            .await
            .map_err(unanswered)?;
        let over = || format!("{here}'s node answered more than an answer holds");
        // A byte past the longest, so a longer line shows as one.
        let most = SENSED_LONGEST as u64 + 1;
        let mut reading = BufReader::new(tokio::io::AsyncReadExt::take(reading, most));
        let mut said = Vec::new();
        let read = reading.read_until(b'\n', &mut said).await;
        if !read.is_ok_and(|read| read > 0) {
            return Err(format!("{here}'s node stopped answering"));
        }
        // Held to here, since closing it could read to the node as
        // its asker hanging up.
        drop(writing);
        if said.len() > SENSED_LONGEST {
            return Err(over());
        }
        match serde_json::from_slice::<Reply>(&said) {
            Ok(Ok(Response::MachineSensed { lines, count, shut }))
                if lines.len() <= SENSED_MOST && shut.len() <= SENSED_MOST =>
            {
                Ok(Response::MachineSensed { lines, count, shut })
            }
            Ok(Ok(Response::MachineSensed { .. })) => Err(over()),
            Ok(Err(why)) => Err(format!("{here}'s node refused it: {why}")),
            _ => Err(format!("{here}'s node answered what is no answer to it")),
        }
    };
    let reply = tokio::select! {
        reply = tokio::time::timeout(within, asking) => reply.unwrap_or_else(|_| {
            Err(format!("{here}'s node gave no answer within its hour; ask again"))
        }),
        // Hanging up on the node ends its wait.
        _ = &mut stopped => Err(format!("{here} let it go for a later ask of its source")),
    };
    // A link that dropped meanwhile has nobody to answer.
    let _ = back.send((ask, reply));
}

impl<S: Store> End<S> {
    /// Answers what the other end's machine, an agents' machine, asks to be
    /// told of an outside source this machine reads, away from the link's
    /// own work: refused where [`Self::lets_senses`] says why, and
    /// else asked of this machine's node under the name the other
    /// end's way in pinned, never one the frame says, with the ask's
    /// number and when this link opened, which tell the node a later
    /// ask from an earlier one, with the fence each unit's cell runs
    /// in only where [`Fences::HandedOn`], and held until the node
    /// answers ([`sensed_by_node`]). A later ask of a source
    /// takes the place of the one held of it, which is answered that
    /// it was let go. An end that never said it carries senses is
    /// answered nothing: it couldn't have asked, and an answer whose
    /// body it can't read would end its link. The log says each
    /// reason once a link.
    pub(in crate::link) fn senses_here(&mut self, asked: Senses) {
        let Senses {
            ask,
            source,
            units,
            after,
            fences,
        } = asked;
        let (here, other) = (self.here.clone(), self.other.clone());
        if !self.sensing.said {
            self.sensing.tell(format!(
                "senses: {other} asked what {here} senses though the two never both said they \
                 carry that, which is dropped"
            ));
            return;
        }
        let node = match self.lets_senses(&source, &units) {
            Ok(node) => node,
            Err(why) => {
                self.sensing.tell(format!(
                    "senses: refused what {other} asked to be told of: {why}"
                ));
                let refused = Err(format!("{here} senses nothing for {other}: {why}"));
                // The link outlives this call, so its loop is there to send it.
                let _ = self.answering.send((ask, refused));
                return;
            }
        };
        let (stop, stopped) = oneshot::channel();
        // Dropping the one held of this source ends its wait, which
        // answers it that it was let go.
        self.sensing.held.insert(source.clone(), (ask, stop));
        let dropped = match &self.sensing.fences {
            Fences::HandedOn => None,
            Fences::Dropped(why) => Some(why.clone()),
        };
        let fences = match dropped {
            None => fences,
            Some(why) => {
                if !fences.is_empty() {
                    let line = format!(
                        "senses: the fence {other} says each unit's cell runs in is dropped, so \
                         {here}'s node judges each at the strictest: {why}"
                    );
                    self.sensing.tell(line);
                }
                BTreeMap::new()
            }
        };
        let asked = crate::wire::Request::MachineSenses(crate::wire::MachineSenses {
            machine: other,
            source,
            units,
            after,
            ask,
            opened: self.opened,
            fences,
        });
        tokio::spawn(sensed_by_node(
            (node, here),
            asked,
            (ask, self.answering.clone()),
            self.sensing.within,
            stopped,
        ));
    }

    /// This machine's node's socket, where what the other end asks to
    /// be told of `source` is let, or why it isn't. The other end is a
    /// worker of this machine or a machine its way in releases, one
    /// its node made, as for a lend and a quest. Its way in pinned its
    /// name: a key its link came in by, or this end's own dial, which
    /// holds its far end to the name first said over it. The source
    /// is a source's word, the units are at most [`SENSES_MOST`], and
    /// each is a unit of that source by the grammar: one amiss
    /// refuses the ask whole, and no refusal says a unit back. And
    /// the link holds asks of fewer than [`SENSES_AT_ONCE`] other
    /// sources.
    fn lets_senses(&self, source: &str, units: &[String]) -> Result<PathBuf, String> {
        let here = &self.here;
        if !self.sensing.made {
            return Err(format!(
                "it is neither a worker of {here}'s nor a machine {here} made"
            ));
        }
        if !self.sensing.pinned {
            let unpinned = "nothing pinned its name, neither a key its link came in by nor \
                            the way it was dialled by";
            return Err(unpinned.to_owned());
        }
        if crate::sense::source(source).is_err() {
            return Err("the source it names is none".to_owned());
        }
        if units.len() > SENSES_MOST {
            return Err(format!("it names more than {SENSES_MOST} units"));
        }
        for unit in units {
            let unit = crate::sense::Unit::parse(unit).map_err(|_| "a unit it names is none")?;
            if unit.source() != source {
                return Err("a unit it names is of another source".to_owned());
            }
        }
        let held = &self.sensing.held;
        if !held.contains_key(source) && held.len() >= SENSES_AT_ONCE {
            return Err(format!(
                "it holds asks of {SENSES_AT_ONCE} sources over this link already"
            ));
        }
        let node = self.node.clone();
        node.ok_or_else(|| format!("this link reaches no node of {here}'s"))
    }
}
