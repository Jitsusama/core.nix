//! Dialling: how one machine reaches another's end of a link, as a byte
//! stream each way. SSH carries it ([`Ssh`]), or a provider's program for
//! machines SSH can't reach, such as a cloud machine behind its provider's
//! gateway ([`Program`]); [`Way`] is either, so one node links over both.
//!
//! Long because its tests, nearly half of it, stand in for each way a
//! provider's program answers a dial and a release, each with its own
//! script.

use std::io;
use std::path::PathBuf;
use std::pin::Pin;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::task::{Context, Poll};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::task::JoinHandle;

use crate::link::refused;
use crate::rejoin;

/// A link's byte streams, and whatever must live as long as they do.
pub struct Connection {
    /// Kept until the link is over, such as the process carrying it.
    /// It stands first, so it is let go ahead of the streams: a
    /// process is looked at for its end before this end closes its
    /// input, and never found ended by that ([`Carrier`]).
    pub keep: Box<dyn Send>,
    /// What the other end sends.
    pub reading: Box<dyn AsyncRead + Unpin + Send>,
    /// What this end sends.
    pub writing: Box<dyn AsyncWrite + Unpin + Send>,
    /// What the way in said of the other machine, known once it has
    /// ended: that it turned this machine away, or that its provider says
    /// it is gone; none for a way in that never says either.
    pub said: Option<JoinHandle<Option<refused::Said>>>,
    /// Whether the way in can release the machine it reaches once that
    /// machine hands over ([`Dial::release`]).
    pub releases: bool,
    /// Whether the machine reached is a worker: one a provider lent this
    /// machine, which it asks of and which asks nothing back. Its end
    /// starts, steers and updates nothing here, is sent and served nothing
    /// this machine shares, and speaks only for its own sessions, while
    /// the mesh's messages and presence cross as with any machine.
    pub worker: bool,
    /// What held the dial that made this link to one file of keys,
    /// where it is the dial of the machine that keeps copies of the
    /// quests this machine shares ([`Held`]); none for every other
    /// way in. Only that dial sets it ([`Ssh::dialled`]'s caller),
    /// and it sets `worker` with it: such a machine is refused all a
    /// worker is, is given nothing a worker is, and is sent what an
    /// open view of a quest reads and no more.
    pub keeps_copies: Option<Held>,
    /// The name the machine reached must say in its hello, where the way
    /// in pins it rather than taking the other end's word: a made
    /// machine's, known before it links, or else the first one said over
    /// that way. None for a way whose ends prove their own names, as
    /// SSH's known hosts and the realm's keys do.
    pub named: Option<Arc<OnceLock<String>>>,
    /// The name a make booked for the machine this way reaches, known
    /// before any link said it, which its provider said as it made it
    /// ([`Program::booked`]); none for any other way. The first name
    /// said over a way is held to that way after and was still only
    /// said: any machine the way let in first could have said it. The
    /// name itself is carried, never a mark beside `named`, which a
    /// first hello fills alike.
    pub booked: Option<String>,
    /// The name the file of SSH links this way's line was read from
    /// gives the machine it reaches ([`Ssh::lined`]), known before
    /// any link said it, and whether it holds yet ([`Lined`]); none
    /// for any other way. The name itself is carried, as `booked`
    /// is, and it is no booking: nothing a make is lent or carried
    /// back by reads it.
    pub lined: Option<Lined>,
    /// What names the way in past its node ([`Dial::lasting`]), where it
    /// pins a name: the first said over it is kept by this in the store,
    /// so a node started again knows the machine before any link says it.
    pub way: Option<String>,
    /// The address this node's own dial over SSH went to, as its
    /// destination names it past any user: what a way kept for the
    /// machine there is held against ([`crate::link::reached`]). None
    /// for a link that came in, or one a program carries.
    pub reached: Option<String>,
    /// How long the other end has to say hello before the link gives up:
    /// [`HELLO_WITHIN`] for an end that answers at once,
    /// [`HEARD_HELLO_WITHIN`] for a provider's program whose way was
    /// heard over already in this run of its node,
    /// [`UNHEARD_HELLO_WITHIN`] for one whose way was not yet, or
    /// none for an end that needs no bound, as a link that came in.
    pub hello_within: Option<Duration>,
}

/// How long an end that answers at once, as `mycelium link` over SSH
/// does, has to say hello.
pub const HELLO_WITHIN: Duration = Duration::from_secs(30);

/// How long the end a provider's program reaches has to say hello,
/// once the program runs, over a way heard over already in this run
/// of its node ([`Program::heard`]): one its program's output has
/// brought a byte over, as the way of a machine linked before in
/// this run is. Such a machine needn't be made again, so an end
/// silent this long is wedged, as rooms 4, 5 and 7 were for over an
/// hour on 2 December while their machines ran, and is dialled
/// afresh rather than waited on for good. Long enough for a stopped
/// machine to be started again first. While a way's name was the
/// only mark of one heard over it was named for a machine named,
/// and it was renamed for hearing on 11 December 2026.
pub const HEARD_HELLO_WITHIN: Duration = Duration::from_secs(300);

/// How long the end a provider's program reaches has to say hello,
/// once the program runs, over a way not yet heard over in this run
/// of its node. Its machine may be met for the first time, its
/// program reading the key it is proved by as it boots, which takes
/// minutes; but on a node just started every way is unheard, and
/// until 9 December 2026 no way that held no name was bounded, so a
/// program that wedged silently then was waited on for good and its
/// machine never dialled again. The way a node dials a machine it
/// made by is
/// named from its book before any link, and until the change after
/// 11 December 2026 [`HEARD_HELLO_WITHIN`] bounded it from its
/// first dial, the very one whose program may first read that key,
/// so that dial was ended once and made again. It has this bound
/// now until it is heard over, as a `--via` or a vias line to that
/// machine has, which is a way of its own.
/// Fifteen minutes is past every
/// honest run its keeper could derive (9R6RA6 34ab0aa0: about half a
/// minute, and five to eight more the once a place's key is first
/// read), a number reasoned and not measured. A program ended at it
/// loses nothing: the machine stands and a key once read is kept.
pub const UNHEARD_HELLO_WITHIN: Duration = Duration::from_secs(900);

/// How long a provider's program has to say hello over a way that
/// `heard` holds as heard over in this run or not, read as a dial
/// of it begins: [`UNHEARD_HELLO_WITHIN`] until it is, whatever
/// name the way holds, and [`HEARD_HELLO_WITHIN`] once it is.
fn program_hello_within(heard: &OnceLock<()>) -> Duration {
    if heard.get().is_some() {
        HEARD_HELLO_WITHIN
    } else {
        UNHEARD_HELLO_WITHIN
    }
}

/// A way to reach another machine's end of a link.
pub trait Dial: Send + Sync + 'static {
    /// Where it dials, as a person reads it.
    fn describe(&self) -> String;

    /// Reaches the other end, which runs in `realm`.
    fn dial(&self, realm: &str) -> impl Future<Output = io::Result<Connection>> + Send;

    /// The words that run `words` on the machine it reaches, from a
    /// terminal here, where `mycelium` names that machine's own.
    fn there(&self, words: &[String]) -> Vec<String>;

    /// The words that join, from a terminal here, a session on `machine`,
    /// given `joins`, the words that join it there: [`Dial::there`]'s, for
    /// a way that never says it dropped.
    fn joins(&self, machine: &str, joins: &[String]) -> Vec<String> {
        let _ = machine;
        self.there(joins)
    }

    /// Lets the machine it reaches go, once that machine has handed over,
    /// as a provider destroys a machine it lent; none for a way that can't,
    /// which SSH never does.
    fn release(&self) -> impl Future<Output = Option<io::Result<()>>> + Send {
        std::future::ready(None)
    }

    /// The name of the machine it reaches: the one a link over it
    /// said, or, of the way a node dials a machine it made by, the
    /// one its book says, before any link. None for a way that
    /// keeps no name, and for one that holds none yet.
    fn machine(&self) -> Option<String> {
        None
    }

    /// What names the way past a restart of its node and an update, which
    /// moves a program's path, where it keeps its machine's name
    /// ([`Dial::machine`]); none for a way that doesn't.
    fn lasting(&self) -> Option<String> {
        None
    }

    /// Whether the way keeps the name its machine says
    /// ([`Dial::machine`]), though no link may have said one yet: a
    /// way that does names its machine from its first hello on, or
    /// from its node's book before any, so its node can see a link
    /// over it stand, and one that doesn't never names it.
    fn names(&self) -> bool {
        self.machine().is_some() || self.lasting().is_some()
    }
}

/// A machine reached over SSH, whose end of the link is `mycelium link`
/// run there, speaking over the session's pipes.
#[derive(Debug, Clone)]
pub struct Ssh {
    /// Where SSH connects, such as `jsama@192.0.2.32`.
    pub destination: String,
    /// SSH options, each as `-o` takes it.
    pub options: Vec<String>,
    /// The `mycelium` command on that machine.
    pub command: String,
    /// The name the machine first said over this way, pinned from then,
    /// for a way the node may stop dialling while it runs, as a line taken
    /// out of `--ssh-file` is, so its machine can leave the realm as it
    /// ends. None for the node's own `--ssh`, which lasts as long as it
    /// does, and whose ends SSH's known hosts prove.
    pub named: Option<Arc<OnceLock<String>>>,
    /// What holds this dial to one file of keys, where it is the dial
    /// of the machine that keeps copies of the quests this machine
    /// shares ([`Held`]). None for any other.
    pub held: Option<Held>,
    /// The name the file this way's line is read from gives the
    /// machine it reaches, on a line of its own beside it
    /// (`# DESTINATION is named NAME`), as it stood when the line was
    /// first dialled and as each file the line passed to since has
    /// it: the word of whoever wrote the line, known before any link
    /// says a name, and whether it holds yet ([`Lined`]). It names
    /// nothing for a line its file names nothing for, or by two
    /// names. None for any other way.
    pub lined: Option<Lined>,
}

/// The name a file of SSH links gives the machine one of its lines
/// reaches, and whether it holds that line's far end yet. One a
/// file that lies apart from the ways its node writes gives holds
/// from the first: it is its writer's word. One the file written
/// from those ways gives holds only where a way kept bears it out:
/// it is weighed as its line is first dialled and again as each
/// link over the line opens, since the way that bore it out may
/// have moved or lapsed since, and where none bears it out it
/// waits for one, weighed again as the ways kept change. Over one
/// link it is weighed upward only, so a name a link holds its far
/// end to is never let go while that link stands. It reads as the
/// name it carries, which is empty where its file gives none.
///
/// A line two files name is dialled for the first and passes to
/// the second as the first lets it go, its link going on. It is
/// then named as the file that took it names it, or names nothing
/// for it ([`Self::passes`]): read as its line was first dialled
/// and at no read after, it stayed for the dial's whole life what
/// its first file made it, a name no file gave any more or none
/// where one did, until its node started again (our council on
/// weighing a name at each link, 000059: F22; the owner's seat,
/// 68f9abb8, 10 December 2026). Each link over the line is opened
/// with what its file gives by then ([`Self::opened`]), so a link
/// that stands is held as it was opened, whatever passes under
/// it, and the next is the first held as the new file has it,
/// which that link's log says the once ([`Self::tells`]). Every
/// copy of the dial reads the one record, so whatever follows the
/// files tells the dial its node keeps.
#[derive(Debug, Clone)]
pub struct Lined {
    /// What the file its line was first dialled for gave it, and
    /// after that what each file the line passed to gave.
    first: Arc<Given>,
}

/// What one file of SSH links gives the machine a line reaches.
#[derive(Debug)]
struct Given {
    /// The name, empty where the file gives none.
    name: String,
    /// Whose word it is, and how it stood as the file took the line.
    stood: Stood,
    /// The line's passing to this file, where it passed to it; none
    /// for the file it was first dialled for.
    passed: Option<Arc<Passed>>,
    /// What the file the line passed to next gave, once it passed.
    next: OnceLock<Arc<Self>>,
}

/// A line's passing from one file of SSH links to another.
#[derive(Debug)]
struct Passed {
    /// The file the line passed to.
    to: String,
    /// What the file it passed from gave, as the log says it:
    /// where it passed `between` others, the file before those.
    gave: String,
    /// Whether it came to that file by way of one or more that
    /// gave what it gives, by the same word, with no link told
    /// meanwhile ([`Lined::passes`]).
    between: bool,
    /// Whether a link's log was told of it: one mark for a passing
    /// and each it is carried on by, so it is told the once.
    told: Arc<AtomicBool>,
}

impl Given {
    /// What the file gives, as the log says it of the file that has
    /// the line `now`, or of the one it passed from.
    fn says(&self, now: bool) -> String {
        let weighed = if self.stood.weighed() {
            ", for the ways this node holds to bear out"
        } else {
            ""
        };
        match (self.stood, now) {
            (Stood::Unnamed, true) => "gives its machine no name".to_owned(),
            (Stood::Unnamed, false) => "gave it no name".to_owned(),
            (Stood::UnnamedOfWays, true) => {
                "gives its machine no name, as the file written from the ways this node holds"
                    .to_owned()
            }
            (Stood::UnnamedOfWays, false) => {
                "gave it no name, as the file written from the ways this node holds".to_owned()
            }
            (_, true) => format!("names its machine {}{weighed}", self.name),
            (_, false) => format!("named it {}{weighed}", self.name),
        }
    }
}

/// Whose word the name a file gives a line is, and how it stood as
/// the file took the line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stood {
    /// No word: the file names nothing for the line.
    Unnamed,
    /// No word, of the file written from the ways the node holds:
    /// it names nothing for the line, whose place a way kept gave
    /// all the same.
    UnnamedOfWays,
    /// Its writer's word, which holds from the first.
    Written,
    /// The word of the ways the node holds, which a way kept bore
    /// out.
    Borne,
    /// The word of the ways the node holds, which no way kept bore
    /// out.
    Awaited,
}

impl Stood {
    /// Whether it is the word of the ways the node holds, borne out
    /// or not.
    const fn weighed(self) -> bool {
        matches!(self, Self::Borne | Self::Awaited)
    }

    /// Whether the file written from the ways the node holds gave
    /// it, a name or none: the place its line dials is then one a
    /// way kept gave.
    const fn of_ways(self) -> bool {
        matches!(self, Self::UnnamedOfWays | Self::Borne | Self::Awaited)
    }
}

impl Lined {
    /// `name` as `stood`, what the file a line is first dialled for
    /// gives.
    fn of(name: String, stood: Stood) -> Self {
        let first = Given {
            name,
            stood,
            passed: None,
            next: OnceLock::new(),
        };
        Self {
            first: Arc::new(first),
        }
    }

    /// `name`, its writer's word, which holds from the first.
    #[must_use]
    pub fn held(name: String) -> Self {
        Self::of(name, Stood::Written)
    }

    /// `name`, given by the file written from the ways the node
    /// holds, which a way kept bore out as its line was first
    /// dialled.
    #[must_use]
    pub fn borne(name: String) -> Self {
        Self::of(name, Stood::Borne)
    }

    /// `name`, given by the file written from the ways the node
    /// holds, which waits for a way kept to bear it out.
    #[must_use]
    pub fn awaiting(name: String) -> Self {
        Self::of(name, Stood::Awaited)
    }

    /// No name: its file names nothing for the line, or names it
    /// in no way that is read as one.
    #[must_use]
    pub fn unnamed() -> Self {
        Self::of(String::new(), Stood::Unnamed)
    }

    /// No name, where the file written from the ways the node
    /// holds names nothing for the line, or names it in no way
    /// that is read as one: the place the line dials is one a way
    /// kept gave all the same ([`Self::of_ways`]). A name that
    /// file gives which nothing bears out waits instead
    /// ([`Self::awaiting`]), as the line is first dialled and as
    /// it passes to that file.
    #[must_use]
    pub fn unnamed_of_ways() -> Self {
        Self::of(String::new(), Stood::UnnamedOfWays)
    }

    /// What the file that has the line by now gives.
    fn last(&self) -> &Given {
        let mut given = &*self.first;
        while let Some(next) = given.next.get() {
            given = next.as_ref();
        }
        given
    }

    /// The name, where it held as the file that has its line took
    /// it.
    #[must_use]
    pub fn holds(&self) -> Option<&str> {
        let given = self.last();
        matches!(given.stood, Stood::Written | Stood::Borne).then_some(given.name.as_str())
    }

    /// The name, where the file written from the ways the node
    /// holds gives it, so that each link over its line weighs it as
    /// it opens, whether or not it held as that file took the line.
    #[must_use]
    pub fn weighed(&self) -> Option<&str> {
        let given = self.last();
        given.stood.weighed().then_some(given.name.as_str())
    }

    /// Whether the file that has the line by now is the one
    /// written from the ways the node holds, whatever it names for
    /// the line. The place the line dials is then one a way kept
    /// gave: the word of whichever machine said that way, and no
    /// hand's, as a key pinned from a way passed on is. So what
    /// vouches for the far end of a link over it holds that end as
    /// it holds one such a key let in, and a maker kept on an end's
    /// own first word vouches for neither: read as a hand's line,
    /// the far end of a line written from such a maker's way, held
    /// to no name, had its saying of that very way borne out by
    /// the maker's word, and passed on ways under any name not
    /// held (our council on the cut, 000067: F55, F62, F66, F72;
    /// the security desk's row on a line passed on, 295c125e).
    #[must_use]
    pub fn of_ways(&self) -> bool {
        self.last().stood.of_ways()
    }

    /// Has the line named from now as `taken` has it, what the
    /// links file `to` gives the machine it reaches, as the line
    /// passes to that file. Where that is the name it had, by the
    /// same word, nothing passes, and the line is held as it was;
    /// but a passing before it that no link was told of is `to`'s
    /// from then, so the link that is told names the file that has
    /// the line and never one between that no longer has it (our
    /// councils on a link's page, 000077 and 000078: F5). It is
    /// told the once still, by the one mark, and says it came by
    /// way of others, since what it says the file before gave is
    /// the word of the file before those (our council on this,
    /// 000081: F1, F2, F3). Whatever follows the files is the one
    /// hand that passes a line on, so nothing else has named it
    /// meanwhile.
    pub fn passes(&self, taken: &Self, to: String) {
        let (had, taken) = (self.last(), taken.last());
        let same_word = had.stood == taken.stood || (had.stood.weighed() && taken.stood.weighed());
        let next = if had.name == taken.name && same_word {
            let untold =
                (had.passed.as_ref()).filter(|passed| !passed.told.load(Ordering::Relaxed));
            let Some(untold) = untold else {
                return;
            };
            let passed = Passed {
                to,
                gave: untold.gave.clone(),
                between: true,
                told: Arc::clone(&untold.told),
            };
            Given {
                name: had.name.clone(),
                stood: had.stood,
                passed: Some(Arc::new(passed)),
                next: OnceLock::new(),
            }
        } else {
            let passed = Passed {
                to,
                gave: had.says(false),
                between: false,
                told: Arc::new(AtomicBool::new(false)),
            };
            Given {
                name: taken.name.clone(),
                stood: taken.stood,
                passed: Some(Arc::new(passed)),
                next: OnceLock::new(),
            }
        };
        let _ = had.next.set(Arc::new(next));
    }

    /// The name as a link opening now is held by it: what the file
    /// that has the line gives by now, and nothing a later passing
    /// brings, so the link is held as it opened for as long as it
    /// stands.
    #[must_use]
    pub fn opened(&self) -> Self {
        let last = self.last();
        let first = Given {
            name: last.name.clone(),
            stood: last.stood,
            passed: last.passed.clone(),
            next: OnceLock::new(),
        };
        Self {
            first: Arc::new(first),
        }
    }

    /// What the log is told as a link opens over a line that passed
    /// to another file since the link before it opened, the far end
    /// having said it is `said`: the file that has the line, what
    /// it gives, and what the file it passed from gave. Told by the
    /// first link opened since alone, so each passing that changes
    /// what holds a far end is on the log the once, at the link it
    /// first holds. Where the line came to that file by way of
    /// others that gave the same, it says so, and what the file
    /// before those gave.
    #[must_use]
    pub fn tells(&self, said: &str) -> Option<String> {
        let last = self.last();
        let passed = last.passed.as_ref()?;
        if passed.told.swap(true, Ordering::Relaxed) {
            return None;
        }
        let (by, from) = if passed.between {
            (
                " by way of one or more that gave the same",
                "the file before those",
            )
        } else {
            ("", "the file it passed from")
        };
        Some(format!(
            "{said} is reached by a line of this node's SSH file that passed to the links file \
             {to}{by}, which {gives}, where {from} {gave}: this is the first link held as that \
             file has it",
            to = passed.to,
            gives = last.says(true),
            gave = passed.gave,
        ))
    }
}

impl std::ops::Deref for Lined {
    type Target = str;

    fn deref(&self) -> &str {
        &self.last().name
    }
}

/// What holds a dial over SSH to the keys in one file: the mark of
/// the dial of the machine that keeps copies of the quests this
/// machine shares, which whatever gives that machine anything knows
/// its link by, never by a name or an address. Such a dial reads no
/// configuration file, the account's or the system's, so nothing
/// applies to it but what its own line says ([`Self::options`], then
/// the node's): a file could say what an SSH knows and this never
/// heard of, and what proves the far end is then no longer the whole
/// of what was said here (the security seat's ruling of 9 December
/// 2026).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    /// The one file the far end's key is read from.
    pub keys: PathBuf,
    /// The name this node was told that machine says in its hello,
    /// the node's own word and never the far end's: a far end of
    /// this dial that says another is refused, so whatever goes by
    /// that machine's name goes by the name the node was told.
    pub name: String,
}

impl Held {
    /// What the dial says before any other option, so it proves the
    /// far end's key itself and takes none but one in the file: SSH
    /// takes the first it is told of each, so no option said after
    /// says otherwise. A key found in DNS, by a command or in the
    /// system's file counts for nothing; SSH writes no key into the
    /// file, the far end's other keys or its address among them; none
    /// is taken unproved for a name that is this machine's own; and
    /// the dial rides no connection opened before it, which would
    /// prove no key at all, nor leaves one open for another to ride.
    #[must_use]
    pub fn options(&self) -> [String; 10] {
        [
            "StrictHostKeyChecking=yes".to_owned(),
            "VerifyHostKeyDNS=no".to_owned(),
            "KnownHostsCommand=none".to_owned(),
            format!("UserKnownHostsFile={}", self.keys.display()),
            "GlobalKnownHostsFile=/dev/null".to_owned(),
            "UpdateHostKeys=no".to_owned(),
            "CheckHostIP=no".to_owned(),
            "NoHostAuthenticationForLocalhost=no".to_owned(),
            "ControlPath=none".to_owned(),
            "ControlMaster=no".to_owned(),
        ]
    }

    /// What the file of keys holds now, said in one line for the log
    /// as a link over this dial is taken: how many of its lines could
    /// name a key, the first [`KEYS_SAID`] by their fingerprints as
    /// `ssh-keygen -l` prints them, and whether this account may
    /// write the file. SSH read the file itself as it dialled, so a
    /// file written between the two reads otherwise here than there,
    /// and which line answered stays SSH's to say.
    #[must_use]
    pub fn said(&self) -> String {
        let file = self.keys.display();
        let may_write = rustix::fs::access(&self.keys, rustix::fs::Access::WRITE_OK).is_ok();
        let writes = if may_write { "can" } else { "can't" };
        let said = match crate::link::discovery::taken_within(&self.keys, KEYS_MOST) {
            Ok(said) => said,
            Err(why) => {
                return format!(
                    "{file}, which isn't taken as it stands now ({why}) and which this \
                     node's account {writes} write"
                );
            }
        };
        let names_a_key = |line: &&str| !line.is_empty() && !line.starts_with('#');
        let lines: Vec<&str> = said.lines().map(str::trim).filter(names_a_key).collect();
        let mut named: Vec<String> = (lines.iter().take(KEYS_SAID))
            .map(|line| fingerprint(line))
            .collect();
        if lines.len() > KEYS_SAID {
            named.push(format!("{} more", lines.len() - KEYS_SAID));
        }
        let count = match lines.len() {
            1 => "1 line".to_owned(),
            lines => format!("{lines} lines"),
        };
        format!(
            "{file}, which holds {count} that could name a key ({}) and which this node's \
             account {writes} write",
            named.join(", ")
        )
    }
}

/// The most bytes of a file of keys a node reads to see that it names
/// a key, as it starts and as it says what the file holds
/// ([`Held::said`]).
pub const KEYS_MOST: u64 = 1 << 20;

/// How many lines of a file of keys the log is told the fingerprints
/// of ([`Held::said`]): a file kept for one machine holds a key or
/// two of each kind.
const KEYS_SAID: usize = 4;

/// How the log names a `line` of a file of keys: the kind of its key
/// and the key's fingerprint, `SHA256:` and the hash of the key in
/// base64 without its padding, as `ssh-keygen -l` prints it, behind
/// the line's marker where it has one. A line no key reads from, or
/// whose kind is no short word of plain letters, is said as that:
/// nothing of the file but a fingerprint and such a word is repeated.
fn fingerprint(line: &str) -> String {
    use base64::Engine as _;
    use base64::engine::general_purpose::{STANDARD, STANDARD_NO_PAD};
    use sha2::Digest as _;
    let mut words = line.split_whitespace();
    let marker = match words.clone().next() {
        Some(marker @ ("@cert-authority" | "@revoked")) => {
            words.next();
            Some(marker)
        }
        _ => None,
    };
    let (_names, kind, key) = (words.next(), words.next(), words.next());
    let plain = |kind: &&str| {
        let letter = |letter: char| letter.is_ascii_alphanumeric() || "-.@".contains(letter);
        kind.len() <= 64 && kind.chars().all(letter)
    };
    let print = key
        .and_then(|key| STANDARD.decode(key).ok())
        .map(|key| STANDARD_NO_PAD.encode(sha2::Sha256::digest(key)));
    match (kind.filter(plain), print) {
        (Some(kind), Some(print)) => {
            let marker = marker
                .map(|marker| format!("{marker} "))
                .unwrap_or_default();
            format!("{marker}{kind} SHA256:{print}")
        }
        _ => "a line no key reads from".to_owned(),
    }
}

impl Dial for Ssh {
    fn describe(&self) -> String {
        format!("ssh {}", self.destination)
    }

    fn dial(&self, realm: &str) -> impl Future<Output = io::Result<Connection>> + Send {
        // SSH is running once it is spawned, so there is nothing to wait
        // on here: the link's first line is the wait.
        std::future::ready(self.spawn(realm))
    }

    fn there(&self, words: &[String]) -> Vec<String> {
        let mut there = vec!["ssh".to_owned(), "-t".to_owned()];
        // What holds the dial holds a join over it too, though a
        // join reads the terminal's own configuration, which names
        // the person's way in, and carries no quest.
        for option in self.held.iter().flat_map(Held::options) {
            there.extend(["-o".to_owned(), option]);
        }
        for option in self
            .options
            .iter()
            .filter(|option| !names_the_links_own(option))
        {
            there.extend(["-o".to_owned(), option.clone()]);
        }
        // After the machine's own, so an option it gives wins, as SSH
        // takes the first of each.
        for option in KEPT_ALIVE {
            if !self
                .options
                .iter()
                .any(|given| named(given) == named(option))
            {
                there.extend(["-o".to_owned(), option.to_owned()]);
            }
        }
        there.extend(["--".to_owned(), self.destination.clone()]);
        // SSH hands the other machine one line its shell reads, so each
        // word is quoted for that shell.
        there.extend(words.iter().enumerate().map(|(at, word)| {
            if at == 0 && word == "mycelium" {
                quoted(&self.command)
            } else {
                quoted(word)
            }
        }));
        there
    }

    /// A `mycelium attach --on` here, joining again each time SSH ends
    /// with its code for a dropped link ([`rejoin::DROPPED`]), so a window
    /// outlives the link it joined over.
    fn joins(&self, machine: &str, joins: &[String]) -> Vec<String> {
        rejoin::served(machine, joins, self.there(joins))
    }

    fn machine(&self) -> Option<String> {
        self.named.as_ref().and_then(|named| named.get().cloned())
    }

    fn names(&self) -> bool {
        self.named.is_some()
    }
}

/// The SSH options that choose which key the link signs with, the node's
/// own, as `ssh_config` names keys: a person's terminal leaves them to its
/// own `ssh_config`, which names that person's way in, since an option
/// given on the line wins over any `ssh_config` gives (ISXEG8, 21
/// November).
const THE_LINKS_OWN: [&str; 2] = ["identityagent", "identitiesonly"];

/// The SSH options a person's terminal is joined with, so a way that
/// dies unsaid, as a dock's address does when it is undocked, leaving
/// what was sent unanswered and no error, ends within 15 seconds, and
/// the join is joined again ([`rejoin`]). The link's own SSH waits 45,
/// since a link dropped costs more than a window redrawn.
pub const KEPT_ALIVE: [&str; 2] = ["ServerAliveInterval=5", "ServerAliveCountMax=3"];

/// Whether `option`, as `-o` takes it, chooses the link's own key
/// ([`THE_LINKS_OWN`]).
fn names_the_links_own(option: &str) -> bool {
    let name = named(option);
    THE_LINKS_OWN
        .iter()
        .any(|own| own.eq_ignore_ascii_case(&name))
}

/// The name `option`, as `-o` takes it, gives, in lower case as SSH
/// reads names.
#[must_use]
pub fn named(option: &str) -> String {
    option
        .trim_start()
        .split(|at: char| at == '=' || at.is_whitespace())
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
}

/// `word` as a shell reads it back whole, a POSIX shell and fish alike,
/// as SSH hands it to the other machine's login shell and the person
/// may paste it into their own, either of which may be fish. Whole, it
/// is one word, so nothing in it can end the command and start another
/// there. Inside single quotes fish reads a backslash before a quote or
/// another backslash as an escape, which a POSIX shell doesn't, so
/// neither is left there: a quote is closed around, as `'\''`, and a
/// backslash too, as `'\\'`, an unquoted `\\` that csh also reads as one
/// backslash, where it keeps both of a double-quoted `"\\"`. csh still
/// reads a `!` or a newline its own way, even within single quotes.
pub(crate) fn quoted(word: &str) -> String {
    let plain = |byte: u8| byte.is_ascii_alphanumeric() || b"-_./=:@%+,".contains(&byte);
    if !word.is_empty() && word.bytes().all(plain) {
        return word.to_owned();
    }
    let mut quoted = String::from("'");
    for letter in word.chars() {
        match letter {
            '\'' => quoted.push_str(r"'\''"),
            '\\' => quoted.push_str(r"'\\'"),
            letter => quoted.push(letter),
        }
    }
    quoted.push('\'');
    quoted
}

/// A machine reached through a program of its provider's, which mycelium
/// knows nothing of but this: run as `PROGRAM link --realm REALM PLACE`, it
/// carries the link over its own input and output to `mycelium link` on
/// the machine it calls `PLACE`; run as `PROGRAM run PLACE -- WORDS` from a
/// terminal, it runs `WORDS` there in that terminal; run as `PROGRAM
/// release PLACE`, it lets that machine go. What it says on its error
/// output is passed on, and a line saying the other end "turned this
/// machine away" is a refusal, waited out as SSH's are. Its `run` that
/// ends with SSH's code for a way that dropped ([`rejoin::DROPPED`]) is
/// read as having dropped, since a program reaches its machine over
/// SSH in the end and hands on how that ended; so a window joined
/// through it is joined again when its way drops, as one over SSH is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    /// The program, by its path or as found on `PATH`.
    pub program: String,
    /// Which machine it reaches, in the program's own words.
    pub place: String,
    /// The name the machine it reaches says for itself: the one its
    /// provider said it made, or else the first it says, kept across
    /// redials so a machine can't come back as another.
    pub named: Arc<OnceLock<String>>,
    /// The name a provider said of the machine it made, where the way
    /// was made with one, rather than left for the machine's first
    /// hello to fill. A lend that names one machine whole follows such
    /// a name, and none a hello alone said ([`Connection::booked`]).
    /// The way is pinned to it as it is dialled, where its pin holds
    /// none yet, so no hello fills the pin of a way that books; one
    /// whose pin holds another name books nothing.
    pub booked: Option<String>,
    /// Set once anything has come from its program's output in this
    /// run of its node, which carries the far end's words and none
    /// of the program's own: until then the program may be reading
    /// for the first time the key its machine is proved by, so its
    /// hello has the longer bound ([`UNHEARD_HELLO_WITHIN`]) whatever
    /// name the way holds. Every copy of the way shares it, as each
    /// shares its name.
    pub heard: Arc<OnceLock<()>>,
    /// Whether the machine it reaches is a worker ([`Connection::worker`]),
    /// as every one is but a machine the node made for the person, which
    /// is theirs as any machine of the realm is.
    pub worker: bool,
}

impl Program {
    /// Reads `PROGRAM:PLACE`, as `--via` takes it, such as
    /// `aquifer-link:sandbox-1`.
    ///
    /// # Errors
    ///
    /// When either half is missing.
    pub fn parse(via: &str) -> Result<Self, String> {
        match via.split_once(':') {
            Some((program, place)) if !program.is_empty() && !place.is_empty() => Ok(Self {
                program: program.to_owned(),
                place: place.to_owned(),
                named: Arc::default(),
                booked: None,
                heard: Arc::default(),
                worker: true,
            }),
            _ => Err(format!(
                "{via} isn't a program and a place, written PROGRAM:PLACE, such as aquifer-link:sandbox-1"
            )),
        }
    }

    /// Releases the machine it reaches, its words waited on for `within`
    /// once its program ends.
    async fn release_within(&self, within: Duration) -> io::Result<()> {
        let mut release = tokio::process::Command::new(&self.program);
        release
            .args(["release", self.place.as_str()])
            .stdin(Stdio::null())
            // What it says is read here and said escaped, so a provider's
            // words can't turn into lines of this node's own.
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            // A release given up on ends with its asker, rather than
            // running on beside the one asked after it.
            .kill_on_drop(true);
        let status = ended(release, &format!("release of {}", self.place), within).await?;
        if status.success() {
            Ok(())
        } else {
            Err(io::Error::other(format!(
                "{} release {} ended {status}",
                self.program, self.place
            )))
        }
    }
}

impl Dial for Program {
    fn describe(&self) -> String {
        format!("{} {}", self.program, self.place)
    }

    fn dial(&self, realm: &str) -> impl Future<Output = io::Result<Connection>> + Send {
        let mut program = tokio::process::Command::new(&self.program);
        program.args(["link", "--realm", realm, self.place.as_str()]);
        // As with SSH, the link's first line is the wait, but a longer
        // one while nothing is heard over the way in this run: its
        // program may first read the key a machine just made is proved
        // by, which takes minutes, whatever name the way holds. A
        // machine heard is bounded sooner.
        let from = format!("link to {}", self.place);
        // A way that books a name is pinned to it before any hello: a
        // pin left for a hello to fill would hold whatever the far end
        // said, and the next dial would take that for booked. A pin
        // that holds another name books nothing.
        let booked = self
            .booked
            .clone()
            .filter(|booked| self.named.get_or_init(|| booked.clone()) == booked);
        let hello_within = Some(program_hello_within(&self.heard));
        let heard = Arc::clone(&self.heard);
        std::future::ready(carried(program, from).map(|connection| Connection {
            reading: Box::new(Marking {
                reading: connection.reading,
                heard,
            }),
            releases: true,
            worker: self.worker,
            named: Some(self.named.clone()),
            booked,
            way: self.lasting(),
            hello_within,
            ..connection
        }))
    }

    fn there(&self, words: &[String]) -> Vec<String> {
        [self.program.as_str(), "run", self.place.as_str(), "--"]
            .map(str::to_owned)
            .into_iter()
            .chain(words.iter().cloned())
            .collect()
    }

    /// A `mycelium attach --on` here, as [`Ssh::joins`] is, carrying
    /// the program's own words: joined again each time they end with
    /// [`rejoin::DROPPED`], and kept, where its person is at it, while
    /// they end otherwise on a session still running. Served bare
    /// until 9 December 2026, they ran once, and a window on a room's
    /// session closed with the first of them to end.
    fn joins(&self, machine: &str, joins: &[String]) -> Vec<String> {
        rejoin::served(machine, joins, self.there(joins))
    }

    fn machine(&self) -> Option<String> {
        self.named.get().cloned()
    }

    fn lasting(&self) -> Option<String> {
        // Its file name alone, as an update moves the rest of its path.
        let program = std::path::Path::new(&self.program)
            .file_name()
            .and_then(std::ffi::OsStr::to_str)
            .unwrap_or(&self.program);
        Some(format!("{program} {}", self.place))
    }

    async fn release(&self) -> Option<io::Result<()>> {
        Some(self.release_within(RELEASE_SAID_WITHIN).await)
    }
}

/// Whether `way`, as a provider's program names its own past its
/// node ([`Dial::lasting`]: its program's file name, a space, its
/// place), is the way to the place `name`: what tells a machine that
/// says it is the place this node dialled from one that says another
/// name. A program or a name that holds a space is read as neither
/// half, so the two can't be cut apart at another space to agree,
/// and no name is no place.
pub(super) fn places(way: &str, name: &str) -> bool {
    matches!(
        way.split_once(' '),
        Some((program, place))
            if !program.is_empty() && !name.is_empty() && place == name && !name.contains(' ')
    )
}

/// How long a release's words are waited on once its program has ended,
/// for a child it left holding its pipes, which may never close them.
const RELEASE_SAID_WITHIN: Duration = Duration::from_secs(5);

/// How `command` ended, each line it says on its piped output and error
/// output said escaped as it comes, behind `from`. Its words are waited
/// on for `within` once it ends, and any after that are said as they
/// come, while it returns: each line is kept only up to
/// `refused::LINE_MOST`, so words that never end can't grow the node.
async fn ended(
    mut command: tokio::process::Command,
    from: &str,
    within: Duration,
) -> io::Result<std::process::ExitStatus> {
    let mut child = command.spawn()?;
    // Each pipe is read as the link's own error output is; what that
    // reading makes of a refusal means nothing here, so it is let go.
    let saying: Vec<JoinHandle<Option<refused::Said>>> = [
        child.stdout.take().map(|said| said_as_it_comes(said, from)),
        child.stderr.take().map(|said| said_as_it_comes(said, from)),
    ]
    .into_iter()
    .flatten()
    .collect();
    let status = child.wait().await?;
    let all_said = async {
        for said in saying {
            let _ = said.await;
        }
    };
    let _ = tokio::time::timeout(within, all_said).await;
    Ok(status)
}

/// Says each line `said` holds, escaped, behind `from`, as it comes.
fn said_as_it_comes(
    said: impl AsyncRead + Unpin + Send + 'static,
    from: &str,
) -> JoinHandle<Option<refused::Said>> {
    tokio::spawn(refused::turned_away(said, from.to_owned()))
}

/// Any way a node dials, so one node links over SSH and programs at once.
#[derive(Debug, Clone)]
pub enum Way {
    /// Over SSH.
    Ssh(Ssh),
    /// Through a provider's program.
    Program(Program),
}

impl Dial for Way {
    fn describe(&self) -> String {
        match self {
            Self::Ssh(ssh) => ssh.describe(),
            Self::Program(program) => program.describe(),
        }
    }

    async fn dial(&self, realm: &str) -> io::Result<Connection> {
        match self {
            Self::Ssh(ssh) => ssh.dial(realm).await,
            Self::Program(program) => program.dial(realm).await,
        }
    }

    fn there(&self, words: &[String]) -> Vec<String> {
        match self {
            Self::Ssh(ssh) => ssh.there(words),
            Self::Program(program) => program.there(words),
        }
    }

    fn joins(&self, machine: &str, joins: &[String]) -> Vec<String> {
        match self {
            Self::Ssh(ssh) => ssh.joins(machine, joins),
            Self::Program(program) => program.joins(machine, joins),
        }
    }

    async fn release(&self) -> Option<io::Result<()>> {
        match self {
            Self::Ssh(ssh) => ssh.release().await,
            Self::Program(program) => program.release().await,
        }
    }

    fn machine(&self) -> Option<String> {
        match self {
            Self::Ssh(ssh) => ssh.machine(),
            Self::Program(program) => program.machine(),
        }
    }

    fn lasting(&self) -> Option<String> {
        match self {
            Self::Ssh(ssh) => ssh.lasting(),
            Self::Program(program) => program.lasting(),
        }
    }

    fn names(&self) -> bool {
        match self {
            Self::Ssh(ssh) => ssh.names(),
            Self::Program(program) => program.names(),
        }
    }
}

/// How long a way in's process is waited on to end once its output
/// closed, before it is stopped as any is when its link is over. A
/// process that closed its output is ending, so this is waited out
/// only by one that closes it and runs on. The node that dialled it
/// holds it under the time it gives a way in to finish saying why
/// its link ended, which such a process holds open, and to half the
/// least it waits before it dials again, so the process is stopped
/// ahead of the next dial though the wait on it began up to a wait
/// of this length late. A release, and a dial
/// after a refusal or a name read afresh, wait on neither: one that
/// closed its error output too and runs on may still run, this long
/// at most, beside the next.
pub(crate) const ENDS_WITHIN: Duration = Duration::from_secs(1);

/// What a way in's process sends, noting when it closes: that is all
/// a link reads of a far end that leaves, and of one ended from
/// outside, and of a way in that lost it.
struct Closing<R> {
    reading: R,
    /// Set once a read finds the output closed.
    closed: Arc<AtomicBool>,
}

impl<R: AsyncRead + Unpin> AsyncRead for Closing<R> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let (before, room) = (buffer.filled().len(), buffer.remaining());
        let read = Pin::new(&mut self.reading).poll_read(context, buffer);
        if matches!(read, Poll::Ready(Ok(()))) && room > 0 && buffer.filled().len() == before {
            self.closed.store(true, Ordering::Relaxed);
        }
        read
    }
}

/// What a provider's program sends, marking its way as heard over
/// at the first of it ([`Program::heard`]). A read that finds the
/// output closed brought nothing.
struct Marking<R> {
    reading: R,
    /// Set once a read brings anything.
    heard: Arc<OnceLock<()>>,
}

impl<R: AsyncRead + Unpin> AsyncRead for Marking<R> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let before = buffer.filled().len();
        let read = Pin::new(&mut self.reading).poll_read(context, buffer);
        if buffer.filled().len() > before {
            self.heard.get_or_init(|| ());
        }
        read
    }
}

/// The process carrying a link, kept until the link is over, when it
/// is stopped.
///
/// One whose output closed first says how it ended: a link whose far
/// end's words stop is one that ended and no more, so on 7 December
/// 2026 a home's links to its rooms ended about twelve times an hour,
/// by nobody's hand, and its log told none that left from one ended
/// from outside or an SSH that failed. It is waited on for
/// [`ENDS_WITHIN`], on the runtime, and stopped then.
///
/// One whose output still stood is a link this end ended, which the
/// node says why of: it is stopped at once, with nothing waited on,
/// as one dropped off any runtime is. Either says how it ended where
/// it has by then, since a link learns that its way in died by a
/// write that fails as often as by a read; one still running says
/// nothing, nor does one still ending, whose write failed before
/// it could be waited on: with nothing waited on, the line is said
/// where it can be and promised nowhere (council 000105). It is
/// looked at ahead of the link's writer being let go, so a way in
/// that ends as its input closes says nothing of a link this end
/// ended (council 000107, F34).
///
/// The line is the node's own word, so it names the link (`from`)
/// within it and never starts with it: what the process itself says
/// on its error output is relayed behind `from`
/// ([`refused::turned_away`]), the far machine's words among it, and
/// a line that began so could be written from there. Over SSH the
/// status is the far command's, passed on, and 255 is SSH's own for
/// a failure of its own too, so 255 alone doesn't say which failed.
struct Carrier {
    /// The process, until it is dropped.
    child: Option<tokio::process::Child>,
    /// The link it carries, as its lines name it.
    from: String,
    /// Whether its output closed ([`Closing`]).
    closed: Arc<AtomicBool>,
}

impl Drop for Carrier {
    fn drop(&mut self) {
        let Some(mut child) = self.child.take() else {
            return;
        };
        let from = std::mem::take(&mut self.from);
        let closed = self.closed.load(Ordering::Relaxed);
        let runtime = tokio::runtime::Handle::try_current().ok();
        let Some(runtime) = runtime.filter(|_| closed) else {
            if let Some(read) = child.try_wait().transpose() {
                said!("{}", its_end(&from, closed, &how_read(read)));
            }
            return;
        };
        runtime.spawn(async move {
            let how = match tokio::time::timeout(ENDS_WITHIN, child.wait()).await {
                Ok(read) => how_read(read),
                Err(_) => format!(
                    "still ran {} s later, so it is stopped",
                    ENDS_WITHIN.as_secs()
                ),
            };
            said!("{}", its_end(&from, true, &how));
        });
    }
}

/// What the log says of the process that carried the link `from`,
/// which `how` says the end of: after its output `closed`, or before
/// any read found it so. `how` ends the line either way, since it
/// may end with an error's own words.
fn its_end(from: &str, closed: bool, how: &str) -> String {
    if closed {
        format!("the process carrying the {from} closed its output and {how}")
    } else {
        format!("the process carrying the {from}, its output not read to its end, {how}")
    }
}

/// How a process ended as `read`, for the log, or that it can't be
/// asked, which is no word that it ended.
fn how_read(read: io::Result<std::process::ExitStatus>) -> String {
    match read {
        Ok(status) => how_ended(status),
        Err(error) => format!("can't be asked how it ended: {error}"),
    }
}

/// How a process ended, for the log: with its status, or by which
/// signal.
fn how_ended(status: std::process::ExitStatus) -> String {
    use std::os::unix::process::ExitStatusExt;
    match (status.code(), status.signal()) {
        (Some(code), _) => format!("ended with status {code}"),
        (None, Some(signal)) => format!("was ended by signal {signal}"),
        (None, None) => "ended, with no status to read".to_owned(),
    }
}

/// Runs `command` with the link over its input and output, passing on
/// what it says on its error output behind `from` and reading that for a
/// refusal. Its process says how it ended where its output closed,
/// or where it had ended as its link was dropped ([`Carrier`]).
fn carried(mut command: tokio::process::Command, from: String) -> io::Result<Connection> {
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let mut child = command.spawn()?;
    let (Some(writing), Some(reading)) = (child.stdin.take(), child.stdout.take()) else {
        return Err(io::Error::other("the link's program gave no pipes"));
    };
    let said = child
        .stderr
        .take()
        .map(|said| tokio::spawn(refused::turned_away(said, from.clone())));
    let closed = Arc::new(AtomicBool::new(false));
    let reading = Closing {
        reading,
        closed: Arc::clone(&closed),
    };
    let keep = Carrier {
        child: Some(child),
        from,
        closed,
    };
    Ok(Connection {
        reading: Box::new(reading),
        writing: Box::new(writing),
        keep: Box::new(keep),
        said,
        releases: false,
        worker: false,
        keeps_copies: None,
        named: None,
        booked: None,
        lined: None,
        way: None,
        reached: None,
        hello_within: Some(HELLO_WITHIN),
    })
}

impl Ssh {
    fn spawn(&self, realm: &str) -> io::Result<Connection> {
        self.spawn_through("ssh", realm)
    }

    /// The link over SSH, run as `program`, which a test names a stand-in
    /// for SSH.
    fn spawn_through(&self, program: &str, realm: &str) -> io::Result<Connection> {
        let mut ssh = tokio::process::Command::new(program);
        ssh.args(self.dialled(realm));
        carried(ssh, self.source()).map(|connection| Connection {
            // The one place a link is marked the machine's that keeps
            // copies: by the dial held to its file of keys, never by
            // a name, a hello or what a machine declares.
            worker: self.held.is_some(),
            keeps_copies: self.held.clone(),
            named: self.named.clone(),
            lined: self.lined.as_ref().map(Lined::opened),
            reached: Some(self.address().to_owned()),
            ..connection
        })
    }

    /// The words SSH is run with for this dial into `realm`, whole and
    /// in the order SSH reads them, its own name apart. They are one
    /// list, and the dial runs no other, so what a held dial says
    /// first is proved by a test that reads the list, where a merge
    /// waits, and not only by one that runs the command.
    #[must_use]
    pub fn dialled(&self, realm: &str) -> Vec<String> {
        let mut words = Vec::new();
        if let Some(held) = &self.held {
            // No configuration file is read, the empty one standing
            // in for the account's and the system's, and what holds
            // the dial comes before all else it is told.
            words.extend(["-F".to_owned(), "/dev/null".to_owned()]);
            for option in held.options() {
                words.extend(["-o".to_owned(), option]);
            }
        }
        // Never a prompt, and a dead link found within 45 seconds.
        let own = [
            "BatchMode=yes",
            "ServerAliveInterval=15",
            "ServerAliveCountMax=3",
        ];
        for option in own {
            words.extend(["-o".to_owned(), option.to_owned()]);
        }
        for option in &self.options {
            words.extend(["-o".to_owned(), option.clone()]);
        }
        // Nothing after `--` is read as an option, whatever its name.
        let link = [
            "--",
            self.destination.as_str(),
            self.command.as_str(),
            "link",
            "--realm",
            realm,
        ];
        words.extend(link.map(str::to_owned));
        words
    }

    /// The address SSH dials: the destination past any user it names.
    pub(super) fn address(&self) -> &str {
        let destination = self.destination.as_str();
        destination
            .rsplit_once('@')
            .map_or(destination, |(_, address)| address)
    }

    /// What SSH's lines are said behind: the machine it links to.
    fn source(&self) -> String {
        format!("link to {}", self.destination)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    use super::*;

    // Council 000164 (F3, F9), 7 December 2026: a hello's name is
    // shaped by nothing before it is weighed against the way dialled,
    // so a far end may say one that holds a space. Cut at its first
    // space, the way `lender a tern` has the place `a tern`, which a
    // far end saying just that would equal. A name that holds a space
    // is no place, nor is no name, nor a way with no program.
    #[test]
    fn a_way_places_only_a_name_that_is_whole_past_its_programs_one_space() {
        assert!(
            places("lender tern", "tern"),
            "a program, a space, the name"
        );
        for (way, name, why) in [
            ("lender a tern", "a tern", "a name that holds a space"),
            ("lender a tern", "tern", "a way cut at another space"),
            ("lender ", "", "no name"),
            (" tern", "tern", "no program"),
            ("tern", "tern", "no space between the two"),
            ("lender wren", "tern", "another place"),
        ] {
            assert!(
                !places(way, name),
                "{why} is the place dialled: {way:?} for {name:?}"
            );
        }
    }

    #[tokio::test]
    async fn ssh_says_its_lines_behind_the_machine_it_links_to() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let asked = dir.path().join("asked");
        let stand_in = provider(
            dir.path(),
            &format!(
                "printf '%s\\n' \"$@\" > '{}'\n\
                 echo 'tern@kestrel: Permission denied (publickey).' >&2\n",
                asked.display()
            ),
        );
        let ssh = Ssh {
            destination: "tern@kestrel".to_owned(),
            options: vec!["IdentitiesOnly=yes".to_owned()],
            command: "mycelium".to_owned(),
            named: None,
            held: None,
            lined: None,
        };

        let connection = ssh.spawn_through(&stand_in, "work").expect("ssh starts");
        let said = connection
            .said
            .expect("ssh's error output is read")
            .await
            .expect("the reading ends");

        assert_eq!(
            said,
            Some(refused::Said::TurnedAway(
                "tern@kestrel: Permission denied (publickey).".to_owned()
            )),
            "ssh's refusal is told"
        );
        assert_eq!(
            crate::lines::said(),
            ["link to tern@kestrel: tern@kestrel: Permission denied (publickey)."],
            "and said behind the machine it links to"
        );
        assert_eq!(
            fs::read_to_string(&asked).expect("ssh was asked"),
            "-o\nBatchMode=yes\n-o\nServerAliveInterval=15\n-o\nServerAliveCountMax=3\n\
             -o\nIdentitiesOnly=yes\n--\ntern@kestrel\nmycelium\nlink\n--realm\nwork\n",
            "ssh is asked to link in the realm, its options before the destination"
        );
    }

    // 1OGSE7's round on #725 (F1): a line taken out of the SSH file ended
    // its link, but its machine never left the realm, as no name was kept.
    #[tokio::test]
    async fn an_ssh_way_that_pins_names_the_machine_its_link_said() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let stand_in = provider(dir.path(), "exit 0\n");
        let ssh = Ssh {
            destination: "mycelium@tern".to_owned(),
            options: Vec::new(),
            command: "mycelium".to_owned(),
            named: Some(Arc::default()),
            held: None,
            lined: None,
        };
        assert_eq!(ssh.machine(), None, "no name before a link says one");

        let connection = ssh.spawn_through(&stand_in, "work").expect("ssh starts");
        let named = connection.named.expect("the link pins the name it is told");
        named
            .set("tern".to_owned())
            .expect("nothing named it before its hello");

        assert_eq!(
            ssh.machine().as_deref(),
            Some("tern"),
            "the way names the machine its link said"
        );
    }

    // Councils 000002 and 000003 of 9 December 2026 (F1, F8, F27,
    // F32, F40, F46): the node counts a dial among those out unheard
    // by what its way answers here, and nothing read the answer off
    // a way a node is given, only off a stand-in's.
    #[test]
    fn a_way_says_whether_it_keeps_its_machines_name_before_any_link_said_one() {
        let ssh = |named: Option<Arc<OnceLock<String>>>| Ssh {
            destination: "mycelium@tern".to_owned(),
            options: Vec::new(),
            command: "mycelium".to_owned(),
            named,
            held: None,
            lined: None,
        };
        let program = Program::parse("reach:place-1").expect("a program and a place");
        assert!(
            program.names() && program.machine().is_none(),
            "a provider's program keeps the name its machine says, and has none yet"
        );
        assert!(
            ssh(Some(Arc::default())).names() && ssh(Some(Arc::default())).machine().is_none(),
            "a line of a file pins the name its machine says, and has none yet"
        );
        assert!(
            !ssh(None).names(),
            "a destination the node was started with keeps no name"
        );
        assert!(
            Way::Program(program).names() && Way::Ssh(ssh(Some(Arc::default()))).names(),
            "and a way answers as what it holds does"
        );
        assert!(!Way::Ssh(ssh(None)).names(), "for one that keeps none too");
    }

    #[test]
    fn a_word_is_quoted_alike_for_a_posix_shell_and_fish() {
        assert_eq!(quoted("h1"), "h1", "a plain word as it is");
        assert_eq!(quoted(""), "''", "an empty word kept as one");
        assert_eq!(
            quoted("it's $HOME"),
            r"'it'\''s $HOME'",
            "a quote closed around"
        );
        // Our round on #612 (2026-11-29, F39): csh keeps both backslashes
        // of a double-quoted `"\\"`, where an unquoted `\\` is one to each.
        assert_eq!(
            quoted(r"C:\ends\"),
            r"'C:'\\'ends'\\''",
            "a backslash escaped outside the quotes, never inside them"
        );
    }

    // Our round on #612 (2026-11-29, F49): the quoting was checked only
    // against the words it was written to give, never by a shell. Read
    // back as the one argument the shell is given (#701's round), so a
    // word split in two, or an empty one lost, fails too.
    #[test]
    fn a_shell_reads_each_quoted_word_back_whole() {
        for word in [
            "it's $HOME",
            r"C:\ends\",
            r"\'",
            r"'\",
            "`id` $(id) \"; id",
            "a\nb\tc",
            "caf\u{e9} \u{2603}",
            "",
        ] {
            let said = std::process::Command::new("sh")
                .args([
                    "-c",
                    &format!(r#"set -- {}; printf '%s:%s' "$#" "$1""#, quoted(word)),
                ])
                .output()
                .expect("sh runs");
            assert_eq!(
                String::from_utf8_lossy(&said.stdout),
                format!("1:{word}"),
                "read back as given: {}",
                quoted(word)
            );
        }
    }

    #[test]
    fn a_way_through_a_program_names_the_program_and_its_place() {
        assert_eq!(
            Program::parse("moorage-link:sandbox-1:2"),
            Ok(Program {
                program: "moorage-link".to_owned(),
                place: "sandbox-1:2".to_owned(),
                named: Arc::default(),
                booked: None,
                heard: Arc::default(),
                worker: true,
            }),
            "the place is everything after the first colon"
        );
        for wrong in ["moorage-link", ":sandbox-1", "moorage-link:"] {
            assert!(Program::parse(wrong).is_err(), "{wrong} is refused");
        }
    }

    #[test]
    fn a_way_written_wrong_is_refused_with_how_one_is_written() {
        assert_eq!(
            Program::parse("moorage-link").expect_err("no place"),
            "moorage-link isn't a program and a place, written PROGRAM:PLACE, such as \
             moorage-link:sandbox-1",
            "the refusal says the way as given, how one is written and a made-up example"
        );
    }

    // WCJQSG (2026-11-21): a person's window to a Mac was refused, as the
    // node's own agent, named on the line, beat the one `ssh_config` names
    // for that Mac.
    #[test]
    fn a_terminal_leaves_the_key_to_its_own_ssh_config_but_keeps_the_rest() {
        let ssh = Ssh {
            destination: "skiff".to_owned(),
            options: [
                "IdentityAgent=SSH_AUTH_SOCK",
                "AddKeysToAgent=no",
                "identitiesonly no",
                "ForwardAgent=no",
            ]
            .map(str::to_owned)
            .to_vec(),
            command: "mycelium".to_owned(),
            named: None,
            held: None,
            lined: None,
        };
        assert_eq!(
            ssh.there(&[
                "mycelium".to_owned(),
                "attach".to_owned(),
                "5e55".to_owned()
            ]),
            [
                "ssh",
                "-t",
                "-o",
                "AddKeysToAgent=no",
                "-o",
                "ForwardAgent=no",
                "-o",
                "ServerAliveInterval=5",
                "-o",
                "ServerAliveCountMax=3",
                "--",
                "skiff",
                "mycelium",
                "attach",
                "5e55"
            ],
            "no key of the link's, and still no agent forwarded or added to"
        );
    }

    // A way's words name its program's path, which an update moves into
    // a new store path, so they can't keep its machine's name past one.
    #[test]
    fn a_program_way_is_known_past_an_update_by_its_programs_name_and_place() {
        // Light round council-20261202T174248699-000023: as a node holds
        // it, a way among ways, so one that didn't say the program's own
        // would pin a name nothing reads.
        let way = |via: &str| Way::Program(Program::parse(via).expect("a way")).lasting();
        let before = way("/nix/store/aaaa-lent-link/bin/lent-link:lent-1");
        assert_eq!(
            before.as_deref(),
            Some("lent-link lent-1"),
            "by its program's name and its place"
        );
        assert_eq!(
            before,
            way("/nix/store/bbbb-lent-link/bin/lent-link:lent-1"),
            "the same past an update"
        );
        assert_ne!(
            before,
            way("/nix/store/aaaa-lent-link/bin/lent-link:lent-2"),
            "another place is another way"
        );
    }

    #[test]
    fn a_program_runs_words_there_as_given() {
        let program = Program::parse("moorage-link:sandbox-1").expect("a way");
        assert_eq!(
            program.there(&["mycelium".to_owned(), "attach".to_owned(), "a b".to_owned()]),
            [
                "moorage-link",
                "run",
                "sandbox-1",
                "--",
                "mycelium",
                "attach",
                "a b"
            ],
            "the program is given each word apart, never a line for a shell"
        );
    }

    #[tokio::test]
    async fn a_program_carries_the_link_and_says_when_it_was_turned_away() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let asked = dir.path().join("asked");
        let program = provider(
            dir.path(),
            &format!(
                "printf '%s\\n' \"$@\" > '{}'\n\
                 echo 'the gateway turned this machine away: no login' >&2\nexec cat\n",
                asked.display()
            ),
        );
        let way = Way::Program(Program {
            program,
            place: "sandbox-1".to_owned(),
            named: Arc::default(),
            booked: None,
            heard: Arc::default(),
            worker: true,
        });

        let mut connection = way.dial("work").await.expect("the program starts");
        assert_eq!(
            connection.hello_within,
            Some(Duration::from_secs(900)),
            "the link waits fifteen minutes on the program of a machine not yet heard"
        );
        connection
            .writing
            .write_all(b"hello\n")
            .await
            .expect("the link takes words");
        drop(connection.writing);
        let mut heard = String::new();
        connection
            .reading
            .read_to_string(&mut heard)
            .await
            .expect("the link gives words back");
        assert_eq!(
            heard, "hello\n",
            "the link runs over the program's own pipes"
        );
        let said = connection
            .said
            .expect("a program's error output is read")
            .await
            .expect("the reading ends");
        assert_eq!(
            said,
            Some(refused::Said::TurnedAway(
                "the gateway turned this machine away: no login".to_owned()
            )),
            "a program says a refusal as SSH does"
        );
        assert_eq!(
            crate::lines::said(),
            ["link to sandbox-1: the gateway turned this machine away: no login"],
            "and its words are said behind the link they came over"
        );
        assert_eq!(
            fs::read_to_string(&asked).expect("the provider was asked"),
            "link\n--realm\nwork\nsandbox-1\n",
            "the program is asked to link in the realm, to its place"
        );
    }

    /// A way in to `sandbox-1` through a provider's program running
    /// `body`.
    fn through(dir: &std::path::Path, body: &str) -> Way {
        Way::Program(Program {
            program: provider(dir, body),
            place: "sandbox-1".to_owned(),
            named: Arc::default(),
            booked: None,
            heard: Arc::default(),
            worker: true,
        })
    }

    // K205V7 b2d96903, 7 December 2026: a home's links to its rooms
    // ended about twelve times an hour, its log saying of each only
    // that it ended, so nothing there told a far end that left from
    // one ended from outside or a way in that failed.
    #[tokio::test]
    async fn a_way_in_whose_output_closed_says_how_its_process_ended() {
        let mut each = Vec::new();
        for (body, how) in [
            ("exit 3\n", "ended with status 3"),
            ("kill -TERM $$\n", "was ended by signal 15"),
        ] {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let way = through(dir.path(), body);
            let mut connection = way.dial("work").await.expect("the program starts");
            let mut heard = Vec::new();
            connection
                .reading
                .read_to_end(&mut heard)
                .await
                .expect("its output closes");

            drop(connection);

            let line =
                format!("the process carrying the link to sandbox-1 closed its output and {how}");
            until_said(&line).await;
            each.push(line);
        }
        assert_eq!(
            crate::lines::said(),
            each,
            "each end is said once and alone"
        );
    }

    // One that closes its output and runs on is waited on a second and
    // no longer, so no link's end leaves a process behind it.
    #[tokio::test]
    async fn a_way_in_that_runs_on_past_its_output_is_stopped_and_said() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let pid = dir.path().join("pid");
        let body = format!("echo $$ > '{}'\nexec >&-\nexec sleep 600\n", pid.display());
        let way = through(dir.path(), &body);
        let mut connection = way.dial("work").await.expect("the program starts");
        let mut heard = Vec::new();
        connection
            .reading
            .read_to_end(&mut heard)
            .await
            .expect("its output closes");

        drop(connection);

        let line = "the process carrying the link to sandbox-1 closed its output and still ran \
                    1 s later, so it is stopped";
        until_said(line).await;
        assert_eq!(crate::lines::said(), [line], "it is said once and alone");
        let pid = fs::read_to_string(&pid).expect("the program's pid is kept");
        let stopped = tokio::time::timeout(Duration::from_secs(60), until_stopped(pid.trim()));
        assert!(stopped.await.is_ok(), "the program was left running");
    }

    // Council 000104 (F9), 7 December 2026: both ways in above have
    // ended, or never do, by the time their link is dropped, so
    // neither showed the second's wait being waited. SSH leaves as
    // this one does: its output closes, and it ends a moment after,
    // here only once the link's own drop closes its input. The clock
    // is paused and never moves while this task yields, so the
    // second it is given never runs out under a loaded machine, and
    // only its end being waited on says the line (council 000105).
    #[tokio::test(start_paused = true)]
    async fn a_way_in_that_ends_as_its_link_is_dropped_is_waited_on_for_how() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let way = through(dir.path(), "exec >&-\nread gone\nexit 3\n");
        let mut connection = way.dial("work").await.expect("the program starts");
        let mut heard = Vec::new();
        connection
            .reading
            .read_to_end(&mut heard)
            .await
            .expect("its output closes");

        drop(connection);

        let line = "the process carrying the link to sandbox-1 closed its output and ended \
                    with status 3";
        until_said(line).await;
        assert_eq!(crate::lines::said(), [line], "it is said once and alone");
    }

    // The same round (F1, F10, F15 and F18): a link learns that its
    // way in died by a write that fails as often as by a read, and
    // then no read had found the output closed, so the process, its
    // status there to be read, was stopped as a living one is and
    // nothing said how it ended. That is the SSH that failed under a
    // busy link, which the line was written for. One that has ended
    // says so as its link is dropped, with nothing waited on.
    #[tokio::test]
    async fn a_way_in_whose_process_ended_unread_says_how_as_its_link_is_dropped() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let pid = dir.path().join("pid");
        let body = format!("echo $$ > '{}'\nexit 3\n", pid.display());
        let way = through(dir.path(), &body);
        let connection = way.dial("work").await.expect("the program starts");
        until_ended_unreaped(&pid).await;

        drop(connection);

        assert_eq!(
            crate::lines::said(),
            [
                "the process carrying the link to sandbox-1, its output not read to its end, \
                 ended with status 3"
            ],
            "a process that had ended says how as its link is dropped"
        );
    }

    // Council 000107 (F22, F25, F29 and F33), 7 December 2026: where
    // no read had found the output closed and the process couldn't be
    // asked, the line read `the process carrying the link to X how
    // it ended can't be read: E before its output was read to its
    // end`: no verb, and the error amid the node's words. Neither
    // line promises that it ended, which nothing read, and each ends
    // with the error.
    #[test]
    fn a_way_in_that_cant_be_asked_how_it_ended_says_so_with_the_error_last() {
        let unasked = || how_read(Err(io::Error::other("no child of this one")));
        assert_eq!(
            its_end("link to kestrel", true, &unasked()),
            "the process carrying the link to kestrel closed its output and can't be asked how \
             it ended: no child of this one",
        );
        assert_eq!(
            its_end("link to kestrel", false, &unasked()),
            "the process carrying the link to kestrel, its output not read to its end, can't \
             be asked how it ended: no child of this one",
        );
    }

    // The same round asked for each wording pinned with no process
    // run for it: a status, a signal, and an end with neither, which
    // a stopped process reads as and no stand-in here could be made
    // to give.
    #[test]
    fn each_way_a_process_ended_is_said_after_its_output_closed() {
        use std::os::unix::process::ExitStatusExt;
        for (raw, how) in [
            (3 << 8, "ended with status 3"),
            (15, "was ended by signal 15"),
            (0x137f, "ended, with no status to read"),
        ] {
            let status = std::process::ExitStatus::from_raw(raw);
            assert_eq!(
                its_end("link to kestrel", true, &how_read(Ok(status))),
                format!("the process carrying the link to kestrel closed its output and {how}"),
            );
        }
    }

    // The same round (F34): a link this end ended closed its way
    // in's input and looked a few drops later whether the process
    // had ended, so one that ends as its input closes said by a race
    // that it ended before its output was read, as though it had
    // gone first. What carries a link is let go ahead of its writer,
    // so the look finds ended only what ended before this end let go.
    #[test]
    fn a_link_let_go_whole_drops_what_carries_it_ahead_of_its_writer() {
        use std::sync::Mutex;
        struct Noted(Arc<Mutex<Vec<&'static str>>>, &'static str);
        impl Drop for Noted {
            fn drop(&mut self) {
                self.0.lock().expect("the notes").push(self.1);
            }
        }
        struct Writer {
            to: tokio::io::Sink,
            _noted: Noted,
        }
        impl AsyncWrite for Writer {
            fn poll_write(
                mut self: Pin<&mut Self>,
                cx: &mut Context<'_>,
                bytes: &[u8],
            ) -> Poll<io::Result<usize>> {
                Pin::new(&mut self.to).poll_write(cx, bytes)
            }
            fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
                Pin::new(&mut self.to).poll_flush(cx)
            }
            fn poll_shutdown(
                mut self: Pin<&mut Self>,
                cx: &mut Context<'_>,
            ) -> Poll<io::Result<()>> {
                Pin::new(&mut self.to).poll_shutdown(cx)
            }
        }
        let dropped = Arc::new(Mutex::new(Vec::new()));
        let connection = Connection {
            reading: Box::new(tokio::io::empty()),
            writing: Box::new(Writer {
                to: tokio::io::sink(),
                _noted: Noted(Arc::clone(&dropped), "its writer"),
            }),
            keep: Box::new(Noted(Arc::clone(&dropped), "what carries it")),
            said: None,
            releases: false,
            worker: false,
            keeps_copies: None,
            hello_within: None,
            named: None,
            booked: None,
            lined: None,
            way: None,
            reached: None,
        };

        drop(connection);

        assert_eq!(
            *dropped.lock().expect("the notes"),
            ["what carries it", "its writer"],
            "a link's writer was let go while what carries it still stood"
        );
    }

    // The same round (F5 and F12): a way in dropped off any runtime
    // has nothing to wait on its process with, and no test dropped
    // one so. It says how a process that has ended did.
    #[test]
    fn a_way_in_dropped_off_any_runtime_says_how_its_process_ended() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let pid = dir.path().join("pid");
        let body = format!("echo $$ > '{}'\nexit 3\n", pid.display());
        let way = through(dir.path(), &body);
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("a runtime");
        let connection = runtime.block_on(async {
            let mut connection = way.dial("work").await.expect("the program starts");
            let mut heard = Vec::new();
            connection
                .reading
                .read_to_end(&mut heard)
                .await
                .expect("its output closes");
            until_ended_unreaped(&pid).await;
            connection
        });

        drop(connection);

        assert_eq!(
            crate::lines::said(),
            [
                "the process carrying the link to sandbox-1 closed its output and ended with \
              status 3"
            ],
            "a process that has ended says how, with no runtime to wait on it"
        );
    }

    /// Yields until the process whose pid the file `pid` holds has
    /// ended, leaving it to be waited on by whoever started it. It
    /// asks the kernel, as [`until_stopped`] does, and gives up after
    /// a real minute.
    async fn until_ended_unreaped(pid: &std::path::Path) {
        use rustix::process::{Pid, WaitId, WaitIdOptions, waitid};
        let given_up = std::time::Instant::now() + Duration::from_secs(60);
        let ended = WaitIdOptions::EXITED | WaitIdOptions::NOHANG | WaitIdOptions::NOWAIT;
        loop {
            assert!(
                std::time::Instant::now() < given_up,
                "the program never ended"
            );
            let raw = fs::read_to_string(pid).ok();
            let raw = raw.and_then(|raw| raw.trim().parse().ok());
            if let Some(pid) = raw.and_then(Pid::from_raw) {
                match waitid(WaitId::Pid(pid), ended) {
                    Ok(Some(_)) => return,
                    Ok(None) => {}
                    Err(error) => panic!("its state couldn't be read: {error}"),
                }
            }
            tokio::task::yield_now().await;
        }
    }

    // A link this end ended, its way in's output still open, has its
    // process stopped as the link is dropped, with nothing waited on,
    // and no line says how: the node's own line says why it ended.
    // Council 000104 (F3, F8, F17 and F20): bounded by a minute alone,
    // a stop that waited a second and said nothing passed. The clock
    // is paused and never moves while this task yields, so a stop
    // that waits on a timer never comes.
    #[tokio::test(start_paused = true)]
    async fn a_way_in_whose_link_ended_here_is_stopped_at_once_saying_nothing() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let pid = dir.path().join("pid");
        let body = format!(
            "echo $$ > '{}'\necho ready\nexec sleep 600\n",
            pid.display()
        );
        let way = through(dir.path(), &body);
        let mut connection = way.dial("work").await.expect("the program starts");
        let mut ready = [0; 6];
        connection
            .reading
            .read_exact(&mut ready)
            .await
            .expect("it says it is ready");

        drop(connection);

        let pid = fs::read_to_string(&pid).expect("the program's pid is kept");
        assert!(
            stopped_with_no_timer(pid.trim()).await,
            "the program wasn't stopped as its link was dropped"
        );
        assert_eq!(
            crate::lines::said(),
            [""; 0],
            "a process stopped with its link says nothing of its end"
        );
    }

    /// Whether this process's child `pid` runs no longer within a
    /// real minute, this task yielding the while, so a paused clock
    /// never moves and no timer set before comes due.
    async fn stopped_with_no_timer(pid: &str) -> bool {
        let given_up = std::time::Instant::now() + Duration::from_secs(60);
        let stopped = until_stopped(pid);
        tokio::pin!(stopped);
        std::future::poll_fn(|context| {
            if stopped.as_mut().poll(context).is_ready() {
                return Poll::Ready(true);
            }
            if std::time::Instant::now() >= given_up {
                return Poll::Ready(false);
            }
            Poll::Pending
        })
        .await
    }

    // The same round (F5 and F12): how a process ended is worded
    // from its status alone, so each wording is held with no process:
    // a status, a signal, and an end that says neither.
    #[test]
    fn how_a_process_ended_is_said_by_its_status_or_its_signal() {
        use std::os::unix::process::ExitStatusExt;
        use std::process::ExitStatus;
        for (raw, how) in [
            (3 << 8, "ended with status 3"),
            (15, "was ended by signal 15"),
            (0x137f, "ended, with no status to read"),
        ] {
            assert_eq!(how_ended(ExitStatus::from_raw(raw)), how, "{raw:#x}");
        }
    }

    /// A provider program at `dir`/provider running `body`.
    fn provider(dir: &std::path::Path, body: &str) -> String {
        let program = dir.join("provider");
        crate::stand_in::program(&program, &format!("#!/bin/sh\n{body}"));
        program.display().to_string()
    }

    // The second commit of home's half: the machine that keeps copies
    // is a worker by the dial that reaches it, held to a file of keys,
    // so it is refused all a worker is whatever it says of itself.
    #[tokio::test]
    async fn a_dial_held_to_a_file_of_keys_reaches_a_worker() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let stand_in = provider(dir.path(), "exit 0\n");
        let reaches_a_worker = |held: Option<Held>| {
            let ssh = Ssh {
                destination: "tern@kestrel".to_owned(),
                options: Vec::new(),
                command: "mycelium".to_owned(),
                named: None,
                held,
                lined: None,
            };
            let connection = ssh.spawn_through(&stand_in, "work").expect("ssh starts");
            connection.worker
        };
        let held = Held {
            keys: dir.path().join("known"),
            name: "kestrel".to_owned(),
        };
        assert!(
            reaches_a_worker(Some(held)),
            "the dial held to a file of keys reaches a worker"
        );
        assert!(
            !reaches_a_worker(None),
            "and a dial held to none reaches a machine as it declares itself"
        );
    }

    #[tokio::test]
    async fn a_program_releases_the_machine_it_reaches_and_ssh_never_does() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let asked = dir.path().join("asked");
        let program = provider(
            dir.path(),
            &format!("printf '%s\\n' \"$@\" > '{}'\n", asked.display()),
        );
        let way = Way::Program(Program {
            program,
            place: "sandbox-1".to_owned(),
            named: Arc::default(),
            booked: None,
            heard: Arc::default(),
            worker: true,
        });

        let released = way.release().await.expect("a program can release");

        assert!(released.is_ok(), "it is released: {released:?}");
        assert_eq!(
            fs::read_to_string(&asked).expect("the provider was asked"),
            "release\nsandbox-1\n",
            "the program is asked to release its place"
        );
        let ssh = Way::Ssh(Ssh {
            destination: "kestrel".to_owned(),
            options: Vec::new(),
            command: "mycelium".to_owned(),
            named: None,
            held: None,
            lined: None,
        });
        assert!(ssh.release().await.is_none(), "SSH releases nothing");
    }

    // A way says the name a make booked only where one did, however
    // often it is dialled: a name its first hello filled in is held
    // to the way after, and was only said. A way that books is pinned
    // as it dials, so no hello fills its pin and has it read as booked
    // from the second dial on.
    #[tokio::test]
    async fn a_way_is_booked_only_where_a_make_booked_the_name_it_holds() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let way = |booked: Option<&str>| Program {
            program: provider(dir.path(), "exec cat\n"),
            place: "sandbox-1".to_owned(),
            named: Arc::new(
                booked.map_or_else(OnceLock::new, |name| OnceLock::from(name.to_owned())),
            ),
            booked: booked.map(str::to_owned),
            heard: Arc::default(),
            worker: true,
        };
        let made = way(Some("skiff"));
        let dialled = made.dial("work").await.expect("the program starts");
        assert_eq!(
            dialled.booked.as_deref(),
            Some("skiff"),
            "a name a make booked"
        );
        let unpinned = Program {
            named: Arc::default(),
            ..way(Some("skiff"))
        };
        for dial in ["first", "second"] {
            let dialled = unpinned.dial("work").await.expect("the program starts");
            assert_eq!(
                (
                    dialled.booked.as_deref(),
                    unpinned.named.get().map(String::as_str)
                ),
                (Some("skiff"), Some("skiff")),
                "a way that books a name is pinned to it before any hello, at its {dial} dial"
            );
        }
        let pinned_elsewhere = Program {
            named: Arc::new(OnceLock::from("tern".to_owned())),
            ..way(Some("skiff"))
        };
        for dial in ["first", "second"] {
            let dialled = pinned_elsewhere
                .dial("work")
                .await
                .expect("the program starts");
            assert_eq!(
                (
                    dialled.booked.as_deref(),
                    pinned_elsewhere.named.get().map(String::as_str)
                ),
                (None, Some("tern")),
                "a way whose pin holds another name books nothing, at its {dial} dial"
            );
        }
        let unbooked = way(None);
        let first = unbooked.dial("work").await.expect("the program starts");
        assert_eq!(first.booked, None, "a way that holds no name yet");
        unbooked
            .named
            .set("skiff".to_owned())
            .expect("its first hello names it");
        let again = unbooked.dial("work").await.expect("the program starts");
        assert_eq!(
            again.booked, None,
            "the name its first hello said is held to the way since, and is no make's"
        );
    }

    // Joel (2026-12-09): two windows on sessions in rooms closed
    // themselves, the sessions still running. A room is reached by a
    // provider's program, whose join was served bare and so run once.
    #[test]
    fn a_program_s_join_is_served_as_one_here_that_joins_again() {
        let program = Program {
            program: "skiff-link".to_owned(),
            place: "sandbox-1".to_owned(),
            named: Arc::default(),
            booked: None,
            heard: Arc::default(),
            worker: true,
        };
        let joins: Vec<String> = "mycelium --realm work attach 5e55"
            .split(' ')
            .map(str::to_owned)
            .collect();

        let served = program.joins("tern", &joins);

        assert_eq!(
            served.join(" "),
            "mycelium --realm work attach --on tern 5e55 -- skiff-link run sandbox-1 -- mycelium \
             --realm work attach 5e55",
            "a join here that carries the program's words whole, to run them again"
        );
        assert_eq!(
            Way::Program(program).joins("tern", &joins),
            served,
            "however the way is held"
        );
    }

    /// Has the far end of `connection`, a program that says back
    /// what it is told, say a line this end reads.
    async fn said_back(connection: &mut Connection) {
        connection
            .writing
            .write_all(b"hello\n")
            .await
            .expect("the link takes words");
        let mut said = [0; 6];
        connection
            .reading
            .read_exact(&mut said)
            .await
            .expect("the far end says them back");
    }

    // Council 000002 of 9 December 2026 (F16, F23): a program that
    // had named no machine this run had no bound on its hello, and
    // on a node just started every way is such a one but the way
    // its node dials a machine it made by, so a tunnel that
    // wedged silently then was waited on for good: nothing ended its
    // program and nothing dialled its machine again. The sooner
    // bound came with the machine's name until the change after 11
    // December 2026, and comes now once the far end is first heard
    // over the way in this run of its node.
    #[tokio::test]
    async fn a_program_bounds_the_hello_of_a_machine_not_yet_heard_and_sooner_once_it_is() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut program = Program::parse("link:sandbox-1").expect("a program and a place");
        program.program = provider(dir.path(), "exec cat\n");

        let mut making = program.dial("work").await.expect("the program starts");
        assert_eq!(
            making.hello_within,
            Some(Duration::from_secs(900)),
            "a machine not yet heard may be met for the first time, so its hello has \
             fifteen minutes, and no longer"
        );
        said_back(&mut making).await;
        let made = program
            .dial("work")
            .await
            .expect("the program starts again");
        assert_eq!(
            made.hello_within,
            Some(HEARD_HELLO_WITHIN),
            "a machine heard is dialled afresh when it doesn't say hello in time"
        );
    }

    // The way a node dials a machine it made by is named from its
    // book before any link, so the five minutes of a machine named
    // bounded its first dial: the one whose program may first read
    // the key its machine is proved by, which takes five to eight
    // minutes the once (9R6RA6 34ab0aa0), and was so ended once and
    // dialled again (KP0L6A 2b4621f7). The longer bound stands until
    // the far end is first heard over the way in this run, whatever
    // name the way holds, and a way that closed unheard heard nothing.
    #[tokio::test]
    async fn a_way_named_ahead_has_the_long_hello_until_its_far_end_is_heard() {
        let named_ahead = |dir: &std::path::Path, body: &str| {
            let mut way = Program::parse("link:sandbox-1").expect("a program and a place");
            way.program = provider(dir, body);
            way.named = Arc::new(OnceLock::from("skiff".to_owned()));
            way.booked = Some("skiff".to_owned());
            way
        };
        let dir = tempfile::tempdir().expect("a temporary folder");
        let way = named_ahead(dir.path(), "exec cat\n");
        let copied = way.clone();
        for dial in ["first", "second"] {
            let unheard = way.dial("work").await.expect("the program starts");
            assert_eq!(
                unheard.hello_within,
                Some(UNHEARD_HELLO_WITHIN),
                "a way named ahead and not yet heard over has fifteen minutes, at its {dial} dial"
            );
        }
        let mut heard = way.dial("work").await.expect("the program starts");
        said_back(&mut heard).await;
        for (way, which) in [(&way, "the way"), (&copied, "a copy of it made before")] {
            let after = way.dial("work").await.expect("the program starts");
            assert_eq!(
                after.hello_within,
                Some(HEARD_HELLO_WITHIN),
                "once its far end is heard, {which} is bounded sooner"
            );
        }

        let dir = tempfile::tempdir().expect("a temporary folder");
        let way = named_ahead(dir.path(), "exit 0\n");
        let mut closed = way.dial("work").await.expect("the program starts");
        let mut said = Vec::new();
        closed
            .reading
            .read_to_end(&mut said)
            .await
            .expect("its output closes");
        assert_eq!(said, b"", "the program said nothing");
        let after = way.dial("work").await.expect("the program starts");
        assert_eq!(
            after.hello_within,
            Some(UNHEARD_HELLO_WITHIN),
            "a way that closed with nothing said was not heard over"
        );
    }

    // Our council 000155 (F3, F8) and the tests' keeper's row of 11
    // December 2026: each case that had a way heard had its stand-in
    // say back what it was told, so a mark set as this end wrote to
    // the program, or by words on its error output, passed them
    // all. A way is heard over by what its program's output brings
    // and by nothing else.
    #[tokio::test]
    async fn a_way_is_heard_over_by_what_its_program_says_on_its_output_alone() {
        let cases = [
            (
                "read told\nexit 0\n",
                true,
                "took this end's words and said none",
            ),
            (
                "echo starting >&2\nexit 0\n",
                false,
                "spoke on its error output alone",
            ),
        ];
        for (body, told, what) in cases {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let mut way = Program::parse("link:sandbox-1").expect("a program and a place");
            way.program = provider(dir.path(), body);
            let mut silent = way.dial("work").await.expect("the program starts");
            if told {
                let written = silent.writing.write_all(b"hello\n").await;
                written.expect("the link takes words");
            }
            let mut said = Vec::new();
            let closed = silent.reading.read_to_end(&mut said).await;
            closed.expect("its output closes");
            assert_eq!(
                said, b"",
                "a program that {what} said nothing on its output"
            );
            let after = way.dial("work").await.expect("the program starts");
            assert_eq!(
                after.hello_within,
                Some(Duration::from_secs(900)),
                "a way whose program {what} was not heard over"
            );
        }
    }

    #[tokio::test]
    async fn a_release_that_fails_says_so() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let way = Way::Program(Program {
            program: provider(dir.path(), "echo 'no such sandbox' >&2\nexit 3\n"),
            place: "sandbox-1".to_owned(),
            named: Arc::default(),
            booked: None,
            heard: Arc::default(),
            worker: true,
        });

        let released = way.release().await.expect("a program can release");

        assert!(released.is_err(), "a release ending 3 failed");
        assert_eq!(
            crate::lines::said(),
            [release_said("no such sandbox")],
            "and its reason is said"
        );
    }

    #[tokio::test]
    async fn a_release_ends_though_a_child_it_left_holds_its_pipes() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let go = dir.path().join("go");
        let way = Program {
            program: provider(dir.path(), &child_saying_once_let_go(&go, "after")),
            place: "sandbox-1".to_owned(),
            named: Arc::default(),
            booked: None,
            heard: Arc::default(),
            worker: true,
        };

        // Told to wait on its words not at all, it ends with its program,
        // though its child holds the pipes open, and what it said is still
        // said.
        let released =
            tokio::time::timeout(Duration::from_secs(60), way.release_within(Duration::ZERO))
                .await
                .expect("the release ended with its program, not its child");
        assert!(
            released.is_ok(),
            "it ended as its program did: {released:?}"
        );
        until_said(&release_said("freeing")).await;

        // What its child says once the release has returned is still said,
        // since its words are read for as long as it holds the pipes.
        fs::write(&go, "").expect("the child is let go");
        until_said(&release_said("after")).await;
    }

    #[tokio::test(start_paused = true)]
    async fn a_release_waits_on_a_child_holding_its_pipes_for_seconds_alone() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let go = dir.path().join("go");
        let way = Program {
            program: provider(dir.path(), &child_saying_once_let_go(&go, "after")),
            place: "sandbox-1".to_owned(),
            named: Arc::default(),
            booked: None,
            heard: Arc::default(),
            worker: true,
        };

        // On a paused clock, the wait on its words is the only thing to
        // advance it, so the clock reads that wait whole.
        let started = tokio::time::Instant::now();
        let released = way.release().await.expect("a program can release");
        let waited = started.elapsed();
        // Waited on with no bound, the release would end only once its
        // child had, saying its line.
        let unbounded = crate::lines::said().contains(&release_said("after"));
        fs::write(&go, "").expect("the child is let go");
        until_said(&release_said("after")).await;

        assert!(
            released.is_ok(),
            "it ended as its program did: {released:?}"
        );
        assert!(!unbounded, "the release waited on its child's end");
        assert!(
            waited <= Duration::from_secs(5),
            "a child holding its pipes kept the release {waited:?}"
        );
        assert_eq!(
            waited, RELEASE_SAID_WITHIN,
            "the release waits on its words as long as it says, no longer"
        );
        // It waits out seconds while the child holds the pipes, rather than
        // ending with its program.
        assert!(
            waited >= Duration::from_secs(1),
            "the release gave its words only {waited:?}"
        );
    }

    /// A provider's body that says `freeing` and ends, leaving a child that
    /// holds its pipes until `go` is made, then says `line` and ends. The
    /// child ends as well once the folder `go` would be made in is gone, as
    /// a test that fails leaves it, or after about a minute, as a test that
    /// is killed leaves it, so no run leaves it behind.
    fn child_saying_once_let_go(go: &std::path::Path, line: &str) -> String {
        let folder = go.parent().expect("go is made in a folder");
        format!(
            "echo 'freeing'\n\
             ( n=0\n\
               while [ ! -e '{}' ] && [ -d '{}' ] && [ \"$n\" -lt 1200 ]; do\n\
                 sleep 0.05; n=$((n + 1))\n\
               done\n\
               echo '{line}' ) &\n",
            go.display(),
            folder.display()
        )
    }

    /// `line` as the node says it, relayed from the release of sandbox-1.
    fn release_said(line: &str) -> String {
        format!("release of sandbox-1: {line}")
    }

    /// Yields until `line` is said, as a reader in a task of its own says
    /// it, so a test waits on the line rather than on a clock. A line never
    /// said fails the test after a minute, rather than spinning for good.
    /// The minute is the real clock's, since a paused one never moves while
    /// a task keeps yielding.
    async fn until_said(line: &str) {
        let given_up = std::time::Instant::now() + Duration::from_secs(60);
        while !crate::lines::said().iter().any(|said| said == line) {
            assert!(
                std::time::Instant::now() < given_up,
                "{line} was never said: {:?}",
                crate::lines::said()
            );
            tokio::task::yield_now().await;
        }
    }

    #[tokio::test]
    async fn a_release_given_up_on_has_said_its_words() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let pid = dir.path().join("pid");
        let way = Program {
            program: provider(
                dir.path(),
                &format!(
                    "echo $$ > '{}'\necho 'freeing'\nexec sleep 600\n",
                    pid.display()
                ),
            ),
            place: "sandbox-1".to_owned(),
            named: Arc::default(),
            booked: None,
            heard: Arc::default(),
            worker: true,
        };

        let freeing = release_said("freeing");
        tokio::select! {
            released = way.release_within(Duration::ZERO) => {
                panic!("a release still asleep ended: {released:?}");
            }
            () = until_said(&freeing) => {}
        }

        // Given up on, the release is dropped, and its program with it.
        assert_eq!(
            crate::lines::said(),
            [release_said("freeing")],
            "what it said before it was given up on is said once"
        );
        let pid = fs::read_to_string(&pid).expect("the program's pid is kept");
        let stopped = tokio::time::timeout(Duration::from_secs(60), until_stopped(pid.trim()));
        assert!(
            stopped.await.is_ok(),
            "the program given up on was left running"
        );
    }

    /// Yields until this process's child `pid` runs no longer: reaped
    /// here, or already reaped by the runtime that spawned it. It asks the
    /// kernel, so it needs no program the build may lack.
    async fn until_stopped(pid: &str) {
        use rustix::io::Errno;
        use rustix::process::{Pid, WaitOptions, waitpid};
        let raw = pid.parse().expect("the pid is a number");
        let pid = Pid::from_raw(raw).expect("the pid is a process's");
        loop {
            match waitpid(Some(pid), WaitOptions::NOHANG) {
                Ok(Some(_)) | Err(Errno::CHILD) => return,
                Ok(None) => tokio::task::yield_now().await,
                Err(error) => panic!("its state couldn't be read: {error}"),
            }
        }
    }

    #[tokio::test]
    async fn what_a_release_says_is_said_escaped() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let way = Way::Program(Program {
            program: provider(
                dir.path(),
                "printf 'wren\\342\\200\\256 freed\\n'\nprintf 'gone\\r\\n' >&2\n",
            ),
            place: "sandbox-1".to_owned(),
            named: Arc::default(),
            booked: None,
            heard: Arc::default(),
            worker: true,
        });

        let released = way.release().await.expect("a program can release");

        assert!(released.is_ok(), "it is released: {released:?}");
        let mut said = crate::lines::said();
        said.sort();
        assert_eq!(
            said,
            [release_said("gone"), release_said("wren\\u{202e} freed")],
            "the provider's words reach the log as lines of their own, escaped"
        );
    }

    /// What `lined` says holds its line's far end, and what the
    /// ways are to bear out for it.
    fn held_by(lined: &Lined) -> (Option<&str>, Option<&str>) {
        (lined.holds(), lined.weighed())
    }

    // A link is held as it opened for as long as it stands: what
    // its line passes to after reaches the dial, and each link
    // opened from then, and never the link that stands (the
    // owner's seat, 68f9abb8).
    #[test]
    fn a_link_that_stands_is_held_as_it_opened_whatever_its_line_passes_to() {
        let lined = Lined::held("plover".to_owned());
        let stands = lined.opened();

        lined.passes(&Lined::unnamed(), "/ways/ssh-file".to_owned());

        assert_eq!(
            held_by(&stands),
            (Some("plover"), None),
            "the link that stands is held to the name it opened with"
        );
        assert_eq!(
            (held_by(&lined), &*lined),
            ((None, None), ""),
            "the dial is named as the file that took its line has it"
        );
        assert_eq!(
            held_by(&lined.opened()),
            (None, None),
            "and so is the next link over the line"
        );
        assert_eq!(
            stands.tells("plover"),
            None,
            "a link opened before the passing has nothing to tell of it"
        );
    }

    // The log is told of a passing by the first link opened since,
    // and by none after, whichever copy of the dial opens it.
    #[test]
    fn a_passing_is_told_by_the_first_link_opened_since_alone() {
        let lined = Lined::held("plover".to_owned());
        let dial = lined.clone();
        assert_eq!(lined.opened().tells("plover"), None, "nothing passed yet");

        lined.passes(
            &Lined::awaiting("plover".to_owned()),
            "/ways/ssh-file".to_owned(),
        );

        assert_eq!(
            held_by(&dial),
            (None, Some("plover")),
            "every copy of the dial reads the one record"
        );
        let (first, second) = (dial.opened(), lined.opened());
        assert_eq!(
            first.tells("plover").as_deref(),
            Some(
                "plover is reached by a line of this node's SSH file that passed to the links \
                 file /ways/ssh-file, which names its machine plover, for the ways this node \
                 holds to bear out, where the file it passed from named it plover: this is the \
                 first link held as that file has it"
            ),
            "the first link opened since says what changed, and which file gives it"
        );
        assert_eq!(second.tells("plover"), None, "the next has nothing to tell");
        assert_eq!(
            first.tells("plover"),
            None,
            "nor has the first, asked again"
        );
    }

    // A line whose new file gives what its old one gave, by the same
    // word, changes nothing a link is held by, so nothing is told.
    // One that passes a second time tells of the second.
    #[test]
    fn a_line_passed_on_tells_only_of_a_file_that_gives_it_another_name_or_word() {
        let lined = Lined::borne("plover".to_owned());
        lined.passes(&Lined::awaiting("plover".to_owned()), "/a".to_owned());
        assert_eq!(
            (held_by(&lined), lined.opened().tells("gull")),
            ((Some("plover"), Some("plover")), None),
            "a name the ways' file gives is one word, borne out or waiting"
        );

        lined.passes(&Lined::unnamed(), "/b".to_owned());
        lined.passes(&Lined::held("wren".to_owned()), "/c".to_owned());

        assert_eq!(
            lined.opened().tells("gull").as_deref(),
            Some(
                "gull is reached by a line of this node's SSH file that passed to the links \
                 file /c, which names its machine wren, where the file it passed from gave it \
                 no name: this is the first link held as that file has it"
            ),
            "a link says the passing that makes it what it is, with what was given before"
        );
        lined.passes(&Lined::unnamed(), "/d".to_owned());
        assert_eq!(
            lined.opened().tells("gull").as_deref(),
            Some(
                "gull is reached by a line of this node's SSH file that passed to the links \
                 file /d, which gives its machine no name, where the file it passed from named \
                 it wren: this is the first link held as that file has it"
            ),
            "and one that takes its name away says so"
        );
    }

    // A file that gives another name by the same word changes what
    // a link is held by, and one that gives the very name by the
    // very word changes nothing: the name and the word are each
    // compared (our council on these pins, 000073: F1, F2, F7, F8,
    // F21).
    #[test]
    fn a_line_passed_on_tells_of_another_name_by_the_same_word_and_of_no_same_one() {
        let lined = Lined::held("plover".to_owned());
        lined.passes(&Lined::held("plover".to_owned()), "/a".to_owned());
        assert_eq!(
            (held_by(&lined), lined.opened().tells("gull")),
            ((Some("plover"), None), None),
            "the very name by its writer's word is no passing"
        );

        lined.passes(&Lined::held("wren".to_owned()), "/b".to_owned());

        assert_eq!(
            held_by(&lined),
            (Some("wren"), None),
            "another name by the same word holds from the passing"
        );
        assert_eq!(
            lined.opened().tells("gull").as_deref(),
            Some(
                "gull is reached by a line of this node's SSH file that passed to the links \
                 file /b, which names its machine wren, where the file it passed from named \
                 it plover: this is the first link held as that file has it"
            ),
            "and the first link opened since says so"
        );

        let unnamed = Lined::unnamed();
        unnamed.passes(&Lined::unnamed(), "/c".to_owned());
        assert_eq!(
            unnamed.opened().tells("gull"),
            None,
            "nor is no name a passing where none was given"
        );
    }

    // A line that passed, and passes again by the same word before
    // any link was told, is the next file's by then: the first link
    // told named the file between, which no longer has the line
    // (our councils on a link's page, 000077 and 000078: F5). It is
    // told once all the same, a link that opened before the second
    // passing among those it may be told to, and what holds the
    // far end is as the file between left it (our council on this
    // fix, 000081: F1, F2, F3).
    #[test]
    fn a_line_passed_on_again_by_the_same_word_untold_says_the_file_that_has_it() {
        let lined = Lined::held("plover".to_owned());
        lined.passes(&Lined::held("wren".to_owned()), "/a".to_owned());
        let opened_between = lined.opened();

        lined.passes(&Lined::held("wren".to_owned()), "/b".to_owned());

        assert_eq!(
            lined.opened().tells("gull").as_deref(),
            Some(
                "gull is reached by a line of this node's SSH file that passed to the links \
                 file /b by way of one or more that gave the same, which names its machine \
                 wren, where the file before those named it plover: this is the first link \
                 held as that file has it"
            ),
            "the file that has the line is the one said, and what it left plover's for"
        );
        assert_eq!(
            opened_between.tells("gull"),
            None,
            "one passing that changed the name is told to one link"
        );
        lined.passes(&Lined::held("wren".to_owned()), "/c".to_owned());
        assert_eq!(
            (held_by(&lined), lined.opened().tells("gull")),
            ((Some("wren"), None), None),
            "a passing by the same word, the one before it told, says nothing more"
        );

        let weighed = Lined::held("plover".to_owned());
        weighed.passes(&Lined::borne("wren".to_owned()), "/a".to_owned());
        weighed.passes(&Lined::awaiting("wren".to_owned()), "/b".to_owned());
        assert_eq!(
            held_by(&weighed),
            (Some("wren"), Some("wren")),
            "a name borne out holds through a passing by the same word, told or not"
        );
    }

    // What a passing from the file written from the ways says that
    // file gave: its name, as one for the ways to bear out (our
    // council on these pins, 000073: F3).
    #[test]
    fn a_line_passed_on_from_the_ways_file_says_its_name_was_for_the_ways_to_bear_out() {
        let lined = Lined::borne("plover".to_owned());

        lined.passes(&Lined::unnamed(), "/a".to_owned());

        assert_eq!(
            lined.opened().tells("gull").as_deref(),
            Some(
                "gull is reached by a line of this node's SSH file that passed to the links \
                 file /a, which gives its machine no name, where the file it passed from \
                 named it plover, for the ways this node holds to bear out: this is the first \
                 link held as that file has it"
            ),
            "the name a way kept bore out is said as the ways' to bear out"
        );
    }

    // Which lines are the ways-written file's: one it names nothing
    // for, one whose name a way bore out and one whose name waits,
    // and never a hand's, named or not. The nameless one holds its
    // far end to nothing and leaves the ways nothing to bear out
    // (#2407, whose own cases run the binary alone).
    #[test]
    fn a_line_of_the_ways_file_is_known_as_one_whatever_that_file_names_for_it() {
        let cases = [
            (Lined::unnamed(), false),
            (Lined::held("plover".to_owned()), false),
            (Lined::unnamed_of_ways(), true),
            (Lined::borne("plover".to_owned()), true),
            (Lined::awaiting("plover".to_owned()), true),
        ];
        for (lined, of_ways) in cases {
            assert_eq!(lined.of_ways(), of_ways, "{lined:?}");
        }
        assert_eq!(
            held_by(&Lined::unnamed_of_ways()),
            (None, None),
            "a line the ways' file names nothing for holds no name and weighs none"
        );
    }

    // A line that passes between a hand's file and the ways-written
    // one, neither naming it, passes all the same: the link that
    // stands is held as it opened, the next as the file that has
    // the line, and the log is told which file gives no name
    // (#2407; our council on it, 000072: F3, F12, F21, F28).
    #[test]
    fn a_nameless_line_passed_to_or_from_the_ways_file_is_told_and_held_from_the_next_link() {
        let lined = Lined::unnamed();
        let stands = lined.opened();

        lined.passes(&Lined::unnamed_of_ways(), "/a".to_owned());

        assert_eq!(
            (stands.of_ways(), lined.opened().of_ways()),
            (false, true),
            "the link that stands is a hand's line's still, the next the ways' file's"
        );
        assert_eq!(
            lined.opened().tells("gull").as_deref(),
            Some(
                "gull is reached by a line of this node's SSH file that passed to the links \
                 file /a, which gives its machine no name, as the file written from the ways \
                 this node holds, where the file it passed from gave it no name: this is the \
                 first link held as that file has it"
            ),
            "the passing to the ways' file is told as one"
        );

        lined.passes(&Lined::unnamed(), "/b".to_owned());

        assert!(
            !lined.opened().of_ways(),
            "passed on to a hand's file, it is a hand's line"
        );
        assert_eq!(
            lined.opened().tells("gull").as_deref(),
            Some(
                "gull is reached by a line of this node's SSH file that passed to the links \
                 file /b, which gives its machine no name, where the file it passed from gave \
                 it no name, as the file written from the ways this node holds: this is the \
                 first link held as that file has it"
            ),
            "and the passing from the ways' file says what that file was"
        );
    }
}
