//! New work to start a session on, as either socket of a node is
//! asked for it, what it says of the screen its session has, the
//! models it says the person named ([`PersonsModel`]), the kind of
//! work it hands over ([`KindOfWork`]) and why it says its session
//! stays on the machine it starts on ([`WhyItStays`]).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::{Model, Rehearsal, Typed, Unattended};
use crate::placement::Need;

#[path = "kind.rs"]
mod kind;
#[path = "persons_model.rs"]
mod persons_model;
#[path = "stays.rs"]
mod stays;

pub use kind::KindOfWork;
pub use persons_model::PersonsModel;
pub use stays::WhyItStays;

/// New work to start a session on: the session's first words come from
/// `words`, a link or what the work is, and its folder is the one named,
/// the checkout a link's repository has under home, or where the asker
/// is, judged as the asker could reach it and never home itself. It
/// starts on `on`; else where `needs` say, wherever its folder is; else
/// where placement chooses, where its folder is a repository's own
/// checkout under `~/src` fetching from a remote, or a bare repository's
/// trunk, beginning here instead where the machine chosen hasn't it; here
/// otherwise. It goes to one that costs money only where it names one or
/// needs the cloud, or, the person's, where every machine heard is past
/// its room and a cloud machine linked has room. A field it doesn't know
/// is refused, so work needing what this node can't read, as `needs` was
/// to nodes before it, never starts here unsaid.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
// For a test's helper alone: an ask built outside the tests says
// every field, so one added later is never sent as nothing unsaid.
#[cfg_attr(test, derive(Default))]
#[serde(deny_unknown_fields)]
pub struct Sprout {
    /// The work: a link alone, or words.
    pub words: Vec<String>,
    /// The repository's folder it works in, as the asker names it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<PathBuf>,
    /// The cell it comes from, by its address or its quest's id
    /// ([`crate::sprout::origin_cell`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// The cell that asks it, by its address, where its asker says a
    /// cell asks and not the person ([`crate::sprout::asker`]): its
    /// session is then told what a worker socket's lane is, that a
    /// cell's words began it, to be weighed as a peer's. It is its
    /// asker's word alone, at the node's own socket, which proves no
    /// asker: the node keeps nothing of it and trusts nothing by it,
    /// and it only lowers what the words may ask. Said with words,
    /// never a link alone, and never with `typed` or `behind`. Left
    /// out where it names none. A node from before it refuses a
    /// sprout that says it, as any field it doesn't know, so no
    /// session is told the person asked where a cell did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asker: Option<String>,
    /// The machine it starts on, by name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<String>,
    /// What the machine it starts on must be, such as `cloud`, where no
    /// machine is named; placement chooses among those that are.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub needs: Vec<Need>,
    /// The taints of the machine it starts on that its work doesn't
    /// mind, each by its key, such as `on-battery`: placement weighs
    /// that machine as it does for any work that tolerates them, and
    /// they lift nothing that no toleration lifts. Left out where it
    /// says none. A node from before it refuses a sprout that says
    /// one, as any field it doesn't know, naming the field, so none
    /// begins as work that tolerates nothing where a key was said.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tolerates: Vec<String>,
    /// Where the asker says it is, which counts only for the person and
    /// only where the node can't see where the asker is itself, as on a
    /// Mac.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<PathBuf>,
    /// The model its session runs on, where it names one; the machine
    /// it starts on chooses where it names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<Model>,
    /// What its asker says the person typed to it, which the work
    /// comes of ([`Typed`]): a session's word alone, which the node
    /// keeps with the start only of a cell's sprout, beside its own
    /// reading of the hold that session runs in, and only from a
    /// process that session's pi started itself. One that couldn't be
    /// so is read as none and the sprout starts all the same.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "Typed::or_none"
    )]
    pub typed: Option<Typed>,
    /// Whether its asker says the person is behind it: a session's
    /// word alone, which the node keeps and judges as it does what
    /// that session says was typed, and tells the session the sprout
    /// starts. On the wire `true`, and left out where it says
    /// nothing. A node from before it refuses a sprout that says it,
    /// as any field it doesn't know, naming the field.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub behind: bool,
    /// The quest its session works, by that quest's id, where it
    /// names one ([`crate::sprout::a_quests_id`]): its session is told
    /// to load that quest and make none
    /// ([`crate::sprout::works_in`]), and its seed says so. A node
    /// shares a quest only where the sprout asks (`give`, below),
    /// and one judges whose it is only so far: a
    /// quest a session the node holds extends takes no second
    /// session, so a sprout that names it is refused and starts
    /// nothing. Left out where it names none. A node from
    /// before it refuses a sprout that says it, as any field it
    /// doesn't know, so none begins making a quest of its own where
    /// one was named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quest: Option<String>,
    /// Whether it asks that the machine its session lands on be
    /// given the quest it names, to write, before anything starts
    /// there: a worker socket gives a ramus of the hypha its asker
    /// works to a worker machine beside it so, on its own word, or
    /// starts nothing, and the node's own socket, which gives
    /// nothing so, refuses a sprout that says it. It means nothing
    /// without `quest`, and such a sprout is refused. One asked
    /// again under a `once` its node holds a start by is answered
    /// its first before any gift is judged, so nothing is given
    /// twice. A yes or a no and no rider: any other shape refuses
    /// the sprout whole. On the wire `true`, and left out where it
    /// asks none. A node from before it refuses a sprout that says
    /// it, as any field it doesn't know, naming the field, so none
    /// begins a session where the quest it was to load isn't held.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub give: bool,
    /// Whether nobody attends its session ([`Unattended`]): its
    /// start says so, and the node that keeps the session keeps the
    /// word. A sprout asked from a hold kept so is kept so whatever
    /// this says. On the wire `true`, and left out where it says
    /// nothing. A node from before it refuses a sprout that says it,
    /// as any field it doesn't know, so none starts as one somebody
    /// attends where this was said.
    #[serde(default, skip_serializing_if = "Unattended::unsaid")]
    pub unattended: Unattended,
    /// Whether its session is a rehearsal ([`Rehearsal`]): its
    /// start says so, and the node that keeps the session keeps the
    /// word and says it of the session. A sprout asked from a hold
    /// kept so is kept so whatever this says. On the wire `true`,
    /// and left out where it says nothing. A node from before it
    /// refuses a sprout that says it, as any field it doesn't know,
    /// so none starts as real work where this was said.
    #[serde(default, skip_serializing_if = "Rehearsal::unsaid")]
    pub rehearsal: Rehearsal,
    /// Its asker's own name for the start, as a [`super::Start`]'s
    /// `once` is and for as long: asked again under it by the same
    /// asker, the session that began, landing or landed, is answered
    /// and no second is begun. Left out where it names none. A node
    /// from before it refuses a sprout that says it, as any field it
    /// doesn't know, so none begins a second session where its asker
    /// named the first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub once: Option<String>,
    /// Which of the person's surfaces asks it, as its asker says: one
    /// word of lowercase letters, such as `launcher`. The node keeps
    /// the word only of an asker it proves to be the program its
    /// machine declares as proving its surfaces
    /// ([`crate::declared::ProvesSurfaces`]), and the one word
    /// [`Self::COMMAND`] of any asker it proves the person's own,
    /// and [`Self::PORTAL`] of the program its machine declares as
    /// saying where the person's keys go;
    /// any other's is dropped, its log saying why, and the sprout
    /// goes on as one that named none. Left out where it names none. A node from before it
    /// refuses a sprout that says it, as any field it doesn't know,
    /// naming the field, so its asker asks again without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surface: Option<String>,
    /// Whether its asker says the person typed its words where it
    /// was asked, as a surface that takes their words says: the
    /// start's mark then says `typed`
    /// ([`super::marked::WasStarted`]), and nothing else comes of
    /// it. The person's sprout of words alone says it: one that
    /// names its `asker`, one of a link alone and one whose asker
    /// the node can't see as the person's own login are each
    /// refused with it. On the wire `true`, and left out where it
    /// says nothing. A node from before it refuses a sprout that
    /// says it, as any field it doesn't know, naming the field, so
    /// its asker asks again without it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub typed_here: bool,
    /// The screen its session has ([`Screen`]): on the wire `"none"`
    /// where pi is to draw nothing of it, since what asks draws it
    /// itself, and left out where pi draws it as it draws any. Its
    /// command then sets pi's own variable just before pi
    /// ([`crate::sprout::is_a_sprouts`]). The person's sprout alone
    /// says it: one that names its `asker` is refused with it. A node
    /// from before it refuses a sprout that says it, as any field it
    /// doesn't know, naming the field, so none begins a session pi
    /// draws where one it doesn't was asked for.
    #[serde(default, skip_serializing_if = "Screen::is_pis")]
    pub screen: Screen,
    /// The id its session's quest is made under, where its asker
    /// names one: an id the asker minted for a quest no session has
    /// made, written as a quest's id is ([`crate::sprout::made_as`]),
    /// so its asker can say the cell's address before a session of
    /// it is up. It goes into the start's seed and nowhere else: the
    /// session's harness makes the quest under it, or says why it
    /// didn't, and no node keeps the id or judges whose it is. Never
    /// said with `quest`, which names a quest that stands. Left out
    /// where it names none. A node from before it refuses a sprout
    /// that says it, as any field it doesn't know, naming the field,
    /// so its asker asks again without it and learns the id once the
    /// session is up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quest_as: Option<String>,
    /// The fence its session is declared, where its asker says one:
    /// `"strict"` alone, so the word tightens a lane and never
    /// loosens one, and any other is refused. An agent's sprout that
    /// says it starts as a strict agent's whatever fence its asker
    /// runs in; the person's own that says it is refused, since the
    /// node begins the person's starts in no fence. Left out where
    /// it says none. A node from before it refuses a sprout that
    /// says it, as any field it doesn't know, naming the field, so
    /// none begins a lane looser than the one asked for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fence: Option<String>,
    /// The models its asker says the person named, each with when
    /// they typed it ([`PersonsModel`]): a session's word alone,
    /// which the node keeps and drops as it does what that session
    /// says was typed, and lays in the seed its start hands its
    /// session and nowhere else. Left out where it says none, and
    /// any other shape is no sprout. A node from before it refuses
    /// a sprout that says it, as any field it doesn't know, naming
    /// the field, so its asker asks again without it and the
    /// session is told none.
    #[serde(default, skip_serializing_if = "PersonsModel::unsaid")]
    pub persons_model: PersonsModel,
    /// The kind of work the sprout hands over, where its asker says
    /// one ([`KindOfWork`]): one word, such as `build`, and no
    /// hypha's kind nor a document's. It is its asker's word alone,
    /// laid in the seed its start hands its session, of either
    /// shape, and nowhere else: where it names no `model`, its
    /// session's harness may choose one by the word, and where it
    /// names one that model stands and the seed says no kind. No
    /// node lists kinds, keeps one or judges by one. Left out where
    /// it says none, and any other shape is no sprout. A node from
    /// before it refuses a sprout that says it, as any field it
    /// doesn't know, naming the field, so its asker asks again
    /// without it and the session is handed none.
    #[serde(
        default,
        deserialize_with = "KindOfWork::said",
        skip_serializing_if = "Option::is_none"
    )]
    pub kind: Option<KindOfWork>,
    /// Why its session stays on the machine it starts on, where
    /// its asker says so ([`WhyItStays`]): one line, a sentence of
    /// its asker's own, of 1 to 240 characters counted once each
    /// run of whitespace in it is read as one space and none opens
    /// or ends it, a letter among them and no control character.
    /// That line is what is kept and written. A session nobody
    /// attends is sent off a machine a person works at, and one
    /// started there for work only that machine serves must stay.
    /// It is its asker's word alone, laid in the seed its start
    /// hands its session, of either shape, and nowhere else: no
    /// node keeps it, counts it or reads it between asks, and the
    /// node that takes the sprout judges one thing by it, that its
    /// start lands on a machine a person works at, and refuses it
    /// otherwise. A sprout asked again under a `once` its node
    /// holds a start by is answered that start before this is
    /// judged. Left out where it says none, and any other shape is
    /// no sprout, `null` among them: it is never read as left out.
    /// A node from before it refuses a sprout that says it, as any
    /// field it doesn't know, naming the field, and its asker asks
    /// nothing in its stead: a session started without the word
    /// is carried as any other.
    #[serde(
        default,
        deserialize_with = "WhyItStays::said",
        skip_serializing_if = "Option::is_none"
    )]
    pub stays: Option<WhyItStays>,
}

impl Sprout {
    /// The surface the `mycelium sprout` command says asks, where the
    /// person asks it and no session does, typed or run by a unit of
    /// theirs.
    pub const COMMAND: &str = "command";

    /// The surface a portal says asks, where the person asks from
    /// one in a terminal they opened: kept, where the node doesn't
    /// prove it as any surface's word, of the program its machine
    /// declares as saying where the person's keys go
    /// ([`crate::declared::ProvesKeys`]).
    pub const PORTAL: &str = "portal";

    /// The longest word a surface is named by.
    pub const SURFACE_LONGEST: usize = 32;

    /// Whether `word` is one a surface is named by: lowercase
    /// letters, one at the least and [`Self::SURFACE_LONGEST`] at
    /// the most.
    #[must_use]
    pub fn is_a_surface(word: &str) -> bool {
        (1..=Self::SURFACE_LONGEST).contains(&word.len())
            && word.bytes().all(|letter| letter.is_ascii_lowercase())
    }
}

/// The one value `screen` takes, on the wire and in pi's own
/// variable alike.
const NONE: &str = "none";

/// What a [`Sprout`] says of the screen its session has (`screen`):
/// on the wire `"none"` where pi is to draw nothing of it, and left
/// out where it says nothing, so pi draws it as it draws any. Read as
/// that one string and nothing else: a word of any other shape is no
/// sprout at all, since a sprout read without it would begin a
/// session pi draws where what asked draws it itself, and its refusal
/// says the one value the word takes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub enum Screen {
    /// Nothing is said of it, so pi draws the session. It is left off
    /// the wire and never written.
    #[default]
    #[serde(skip_serializing)]
    Pis,
    /// The session has no screen of pi's: what asked for it draws all
    /// of it there is to see.
    #[serde(rename = "none")]
    Absent,
}

impl Screen {
    /// Whether it says nothing, so is left off the wire.
    #[must_use]
    pub fn is_pis(&self) -> bool {
        matches!(self, Self::Pis)
    }

    /// Whether it says the session has no screen of pi's.
    #[must_use]
    pub fn is_absent(&self) -> bool {
        matches!(self, Self::Absent)
    }
}

/// What refuses a word of `screen` that is `other` than the one the
/// key takes.
fn refused(other: &str) -> String {
    format!(
        "`screen` takes the one value \"{NONE}\", for a session with no screen of pi's, and \
         this is {other}: say \"{NONE}\", or leave it out for a session pi draws"
    )
}

impl std::str::FromStr for Screen {
    type Err = String;

    /// Reads the one word, letter for letter, and refuses any other
    /// ending on what to say in its stead.
    fn from_str(said: &str) -> Result<Self, Self::Err> {
        if said == NONE {
            Ok(Self::Absent)
        } else {
            Err(refused("another string"))
        }
    }
}

impl<'de> Deserialize<'de> for Screen {
    /// Reads the one string and refuses anything else by what it is,
    /// never by what it holds, ending with what a sprout says there
    /// instead.
    fn deserialize<D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        match crate::heard::string_or_shape(said)? {
            Ok(said) => said.parse().map_err(serde::de::Error::custom),
            Err(other) => Err(serde::de::Error::custom(refused(other))),
        }
    }
}
