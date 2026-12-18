//! What a sprout asks, as the worker socket takes it, what the lane
//! it starts is told first and runs as, what its asker is answered
//! of that lane, and what the node says of its asking: how the
//! asking hold stood, and what the lane's session is told of it.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::beside::said_looser;
use crate::hold::Held;
use crate::lines::RefusalLine;
use crate::node::Shared;
use crate::node::asking_hold;
use crate::node::starts::Kept;
use crate::placement::{FenceKind, Need};
use crate::store::Store;
use crate::wire::{
    Asked, Asker, KindOfWork, Maker, Model, PersonsModel, Started, Typed, Unattended, WhyItStays,
};

/// A sprout as the worker socket takes it: its words, where it
/// begins and what a person's sprout may name too, nothing else. Any
/// other field refuses the ask, so nothing a session adds can choose
/// a fence or a setting.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::node::worker) struct Sprouting {
    /// What the lane is for, joined by spaces.
    pub(super) words: Vec<String>,
    /// Where it begins: a folder within the asking hold's tree, named
    /// from it or whole, or the tree itself where it names none; or
    /// the word that asks for no repository, where that tree holds
    /// nothing so named ([`super::asks_none`]).
    #[serde(default)]
    pub(super) folder: Option<PathBuf>,
    /// The worker beside this one it begins on, where it names one
    /// ([`super::beside::begins`]); else it begins here, as it does
    /// where it names this machine itself and no zone.
    #[serde(default)]
    pub(super) on: Option<String>,
    /// The zone that machine cuts a tree of its own for, where the lane
    /// begins: named with `on`, and only with it.
    #[serde(default)]
    pub(super) zone: Option<PathBuf>,
    /// Its asker's own name for the start asked of that machine, as a
    /// [`crate::wire::Start`]'s `once` is: asked again under it, the lane
    /// that began is answered and no second is begun, here as on that
    /// machine.
    #[serde(default)]
    pub(super) once: Option<String>,
    /// The model its session runs on, as pi names one; where it names
    /// none, the one the machine it begins on chooses.
    #[serde(default)]
    pub(super) model: Option<Model>,
    /// What the machine it begins on must be, beside being this one or
    /// the machine named: placement judges each as it does a person's, and
    /// no machine is made for one.
    #[serde(default)]
    pub(super) needs: Vec<Need>,
    /// The taints of the machine it begins on that its work doesn't
    /// mind, each by its key: laid on its start's work, so the judge
    /// that places any start weighs them, and none of them lifts
    /// what no toleration lifts.
    #[serde(default)]
    pub(super) tolerates: Vec<String>,
    /// The cell its work comes from, which the lane answers, where
    /// that isn't the cell that asks. It is told to the lane and
    /// nothing more: who asked is the kernel's word, and the start
    /// counts toward that cell alone.
    #[serde(default)]
    pub(super) from: Option<String>,
    /// The cell its asker says asks it, as a sprout at the node's own
    /// socket may: read only to be refused ([`super::early`]), in any
    /// shape, since the node here proves who asks by its hold and a
    /// said one could only be a lie or a repeat. Nothing of it is
    /// kept, so no reader of a heard word is asked for it.
    #[serde(default)]
    pub(super) asker: Option<serde::de::IgnoredAny>,
    /// The quest its lane works, where it names one ([`a_quests_id`]):
    /// the lane is told to load that quest and make none, and to say
    /// a load refused to its asker ([`first_words`]). It is told to
    /// the lane, and this node judges of whose it is only that a
    /// session it holds extends none ([`Shared::lane_extended`]).
    /// The start counts toward the asking cell and that cell's quest
    /// whatever quest is named.
    #[serde(default)]
    pub(super) quest: Option<String>,
    /// Whether it asks that the machine its lane lands on be given
    /// the quest it names, to write, before its start is asked there
    /// ([`super::gives`]): a ramus of the hypha its asker works, and
    /// where it can't be given nothing starts. Said with `quest`
    /// alone ([`super::early`]), and as a yes or a no: any other
    /// shape refuses the ask.
    #[serde(default)]
    pub(super) give: bool,
    /// The id its lane's quest is made under, where it names one, as
    /// a sprout at the node's own socket may
    /// ([`crate::sprout::made_as`]): an id its asker minted for a
    /// quest no session has made, held and refused as that socket
    /// holds it ([`super::early`]). It goes into the seed the lane's
    /// command hands its session ([`lane`]) and nowhere else: this
    /// node keeps no id and judges nothing of whose it is.
    #[serde(default)]
    pub(super) quest_as: Option<String>,
    /// What its asker says the person typed to it, which the lane
    /// comes of ([`Typed`]): its word alone, kept with the start
    /// beside how the asking hold stood ([`stood`]) and told to the
    /// lane's session ([`told`]). One that couldn't be so, or that a
    /// command the session fenced may have said
    /// ([`asking_hold::stood`]), is dropped whole and the lane starts
    /// all the same.
    #[serde(default, deserialize_with = "Typed::or_none")]
    pub(super) typed: Option<Typed>,
    /// Whether its asker says the person is behind it: its word
    /// alone, kept and dropped as what it says was typed is, and told
    /// to the lane's session beside how the asking hold stood
    /// ([`told`]).
    #[serde(default)]
    pub(super) behind: bool,
    /// Whether nobody attends its lane ([`Unattended`]): its asker's
    /// word, which the lane's start says. A lane asked from a hold
    /// kept so is kept so whatever this says.
    #[serde(default)]
    pub(super) unattended: Unattended,
    /// Whether its lane is a rehearsal ([`crate::wire::Rehearsal`]):
    /// its asker's word, which the lane's start says. A lane asked
    /// from a hold kept so is kept so whatever this says, and one
    /// kept so that names a hypha or an id for one is refused.
    #[serde(default)]
    pub(super) rehearsal: crate::wire::Rehearsal,
    /// The fence it asks for its lane, where it says one: the strict
    /// one alone, so the word tightens a lane and never loosens one.
    /// Any other is refused ([`crate::node::sprouted::looser_refused`]).
    #[serde(default)]
    pub(super) fence: Option<String>,
    /// The models its asker says the person named, each with when
    /// they typed it ([`PersonsModel`]): its word alone, kept and
    /// dropped as what it says was typed is ([`stood`]), and laid
    /// in the seed the lane's command hands its session ([`lane`])
    /// and nowhere else. Any other shape refuses the ask.
    #[serde(default)]
    pub(super) persons_model: PersonsModel,
    /// The kind of work it hands over, where its asker says one, as
    /// a sprout at the node's own socket may ([`KindOfWork`]): its
    /// asker's word alone, laid in the seed the lane's command
    /// hands its session ([`lane`]) and nowhere else, and left out
    /// of it where the sprout names a `model`, which then stands.
    /// This node keeps no kind and judges nothing by one. Any other
    /// shape refuses the ask.
    #[serde(default, deserialize_with = "KindOfWork::said")]
    pub(super) kind: Option<KindOfWork>,
    /// Why its lane's session stays on the machine it starts on,
    /// where its asker says so, as a sprout at the node's own
    /// socket may ([`WhyItStays`]): its asker's word alone, laid
    /// in the seed the lane's command hands its session ([`lane`])
    /// and nowhere else. This node keeps no why and judges one
    /// thing by it, that the lane lands on a machine a person works
    /// at ([`Self::hands`]); and since a seed alone carries it, a
    /// lane that names the `quest` it works on, which is handed none,
    /// is refused with it ([`super::early`]). Any other shape
    /// refuses the ask.
    #[serde(default, deserialize_with = "WhyItStays::said")]
    pub(super) stays: Option<WhyItStays>,
}

/// What a lane's command is handed beside its words, each where
/// there is one: the model its sprout names, the models its asker
/// said the person named as the node kept them, the kind of work it
/// hands over and why its session stays on its machine.
pub(super) type Handed<'a> = (
    Option<&'a Model>,
    &'a PersonsModel,
    Option<&'a KindOfWork>,
    Option<&'a WhyItStays>,
);

impl Sprouting {
    /// Whether its read kept what it says was typed.
    pub(in crate::node::worker) fn says_typed(&self) -> bool {
        self.typed.is_some()
    }

    /// What it says of the person, its asker's word alone.
    pub(super) fn says(&self) -> asking_hold::Words {
        asking_hold::Words {
            typed: self.typed.clone(),
            behind: self.behind,
            models: self.persons_model.clone(),
            ask: asking_hold::Ask::Sprout,
        }
    }

    /// What its lane's command is handed ([`Handed`]), `models`
    /// being those the node kept of what it said, where the lane
    /// the cell at `address` sprouts from `hold` lands on `on`.
    ///
    /// # Errors
    ///
    /// Where it says why its session stays and `on` is no machine
    /// a person works at ([`Shared::stays_refused`]): in the words
    /// its asker hears, which the log says too. One asked again
    /// under a name the node holds a start by is left to that
    /// start.
    pub(super) fn hands<'a, S: Store>(
        &'a self,
        shared: &Shared<S>,
        ((hold, address), on): ((&str, &str), &str),
        models: &'a PersonsModel,
    ) -> Result<Handed<'a>, String> {
        let stays = self.stays.as_ref();
        let once = self.once.as_deref();
        if let Some(why) = stays.and_then(|_| shared.stays_refused(Some(on), once)) {
            RefusalLine::SproutedNothing
                .say(&format!("{address} in {hold} sprouted nothing: {why}"));
            return Err(why);
        }
        Ok((self.model.as_ref(), models, self.kind.as_ref(), stays))
    }

    /// Whether its lane from `hold` may be looser than strict: as
    /// this node's own word says of that hold ([`said_looser`]),
    /// and never where the sprout asks for the strict fence itself.
    ///
    /// # Errors
    ///
    /// Why it may not, as a clause a refusal or the log goes on from.
    pub(super) fn looser<S>(&self, shared: &Shared<S>, hold: &str) -> Result<(), String> {
        if self.fence.is_some() {
            return Err("its sprout asks for the strict fence".to_owned());
        }
        said_looser(shared, hold)
    }
}

/// How the hold `own` a sprout is asked from stood, as its record
/// says, and what its session at `address` `says` of the person,
/// kept only where the process `client` that asks is its harness's
/// own ([`asking_hold::stood`]), whose line of what it dropped is
/// said in the node's log here: read before the lane's command is
/// made, since the models kept go into that command's seed
/// ([`lane`]). How the hold stood is left out where its record
/// counts no terminals.
pub(super) fn stood<S: Store>(
    shared: &Shared<S>,
    (own, address): (&Held, &str),
    client: (i32, Option<u64>),
    says: asking_hold::Words,
) -> Stood {
    let who = format!("{address} in {}", own.id);
    let (asker, dropped, models) = asking_hold::stood(own, &who, client, &shared.processes, says);
    if let Some(dropped) = dropped {
        said!("{dropped}");
    }
    Stood { asker, models }
}

/// What this node read of the hold a sprout is asked from
/// ([`stood`]): how it stood, and the models its session said the
/// person named, where the node kept that session's words.
pub(super) struct Stood {
    asker: Option<Asker>,
    models: PersonsModel,
}

impl Stood {
    /// The models kept of the asking session's word.
    pub(super) fn models(&self) -> &PersonsModel {
        &self.models
    }

    /// What this node says asked the sprout whose lane's command is
    /// counted as `hashed` ([`lane`]), which the session `id` at
    /// `address` asks, the one session the node lists in the asking
    /// hold: that cell, now, that id as the session that asks
    /// ([`Asked::asking_session`]), and that hash, which its session
    /// makes again of what it was handed; and with them how that
    /// hold stood. The start says who and when again as it counts
    /// it and keeps the rest ([`Shared::sprout_asked`]). Who asks is
    /// said where how the hold stood is left out too: which session
    /// that is rests on no count.
    pub(super) fn asked(self, (id, address): (&str, &str), hashed: String) -> Asked {
        Asked {
            by: Maker::Cell(address.to_owned()),
            at: jiff::Timestamp::now().as_millisecond(),
            words: Some(hashed),
            surface: None,
            asking_session: Some(id.to_owned()),
            gives: None,
            asker: self.asker.map(Box::new),
        }
    }
}

/// What a hold's session is told of the asking of its start, among who
/// started it ([`super::own::started`]): `typed`, what the session
/// that asked it said the person typed, and `behind`, that it said
/// the person is behind it, each that session's word alone; and
/// `asked_of`, the node's own reading of that session's hold as it
/// counted the start. Each is left out where the book keeps none,
/// and the session's words are never told without that reading.
#[derive(Debug, Default, Serialize)]
pub(in crate::node::worker) struct Told {
    #[serde(skip_serializing_if = "Option::is_none")]
    typed: Option<Typed>,
    #[serde(skip_serializing_if = "Option::is_none")]
    asked_of: Option<AskedOf>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    behind: bool,
}

/// How the hold a start was asked from stood, as the node that
/// counted the start read it: the `address` its session answered to,
/// `at` which that node counted the start, in milliseconds since the
/// epoch, the hash of the seed's `words` it started with, left out
/// where its start's line keeps none, as of a start whose command
/// handed its session no seed, how many
/// terminals were `joined` to the hold then and since when none was,
/// and the machine whose node said so where it relayed the start
/// here, which is this machine's own where it names none.
#[derive(Debug, Serialize)]
struct AskedOf {
    address: String,
    at: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    words: Option<String>,
    joined: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    unjoined_since: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    from: Option<String>,
}

/// What the line `kept` of a hold's start says of its asking, for
/// that hold's session: nothing where there is no line, or its line keeps
/// no reading of an asking hold, which only a sprout this node counted for
/// a hold of its own, a start at its own socket that said the person is
/// behind its asker and a relay it took as its maker's leave on one
/// ([`Kept::asked`]).
pub(in crate::node::worker) fn told(kept: Option<&Kept>) -> Told {
    let asking = kept.and_then(|kept| {
        let said = kept.asked.as_ref()?;
        let (Maker::Cell(address), Some(asker)) = (&said.by, &said.asker) else {
            return None;
        };
        let asked_of = AskedOf {
            address: address.clone(),
            at: said.at,
            words: said.words.clone(),
            joined: asker.joined,
            unjoined_since: asker.unjoined_since.clone(),
            from: kept.relayed_from.clone(),
        };
        Some((asker.typed.clone(), asked_of, asker.behind))
    });
    match asking {
        Some((typed, asked_of, behind)) => Told {
            typed,
            asked_of: Some(asked_of),
            behind,
        },
        None => Told::default(),
    }
}

/// The lane a sprout started, as its asker is answered it: the
/// machine that holds it, its hold there, and the address a session
/// of it is present as, where this node waited for one and one alone
/// says that hold ([`super::beside::present`]), a lane begun below
/// its asker's hold as one begun beside. Where none was present
/// within its patience, or more than one says that hold, it says no
/// address; the word is left out then, as a node from before it
/// leaves it. With them it says the `fence` this node declared for
/// the lane's start, which the machine that begins the lane runs it
/// in or refuses, so its asker knows what the lane can't reach that
/// its own hold can: this node's word of what it asked, and no word
/// of that machine's. A lane begun with no repository, asked for so
/// or begun so because it named nothing and none began where its
/// asker's hold lies ([`super::placed`]), says `no_repository` and
/// `folder`, the folder its start answered it began in, so its asker
/// knows from the answer that the lane holds no tree of its asker's
/// hold; both words are left out of every other lane.
#[derive(Debug, Serialize)]
pub(in crate::node::worker) struct Lane {
    machine: String,
    held: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    address: Option<String>,
    fence: FenceKind,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    no_repository: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    folder: Option<PathBuf>,
}

/// A lane as its start answered it, the fence declared for that
/// start and whether it began with no repository.
impl From<(Started, (FenceKind, bool))> for Lane {
    fn from((started, (fence, own)): (Started, (FenceKind, bool))) -> Self {
        Self {
            machine: started.machine,
            held: started.held,
            address: started.address,
            fence,
            no_repository: own,
            folder: own.then_some(started.folder),
        }
    }
}

/// What a sprout names that its lane is told: the cell its work
/// comes from, the quest it works and the id its quest is made
/// under, each where it names one.
pub(super) type Named<'a> = (Option<&'a str>, Option<&'a str>, Option<&'a str>);

/// The command of the lane the cell at `address` sprouts from `hold`
/// by `words`, naming what `named` says, and the hash its start says
/// of what that command hands its session. The lane is told first
/// that a cell sprouted it ([`first_words`]), and after that that it
/// has no repository where it is one of its `own`.
///
/// A lane that names no quest to work makes one, so it runs a
/// sprout's own command here as beside, since only that hands its
/// session a seed to make it from: the one a sprout at the node's
/// own socket naming its asker makes
/// ([`crate::sprout::Sprouted::lane_made_under`]), in it the id its
/// quest is made under where it names one, the `models` the
/// person named where its asker said some, kept of it ([`stood`]),
/// the `kind` of work it hands over where it says one and names
/// no `model`, which stands where it names one, and why its
/// session `stays` on its machine where it says so.
/// The hash is that seed's ([`crate::sprout::seed_hash`]). What the
/// seed leaves out is said in the node's log here, by who asked;
/// where it leaves the seed out whole, the lane is told its first
/// words alone, as one that names its quest is.
///
/// A lane that names the quest it works makes none, so its session
/// is handed no seed, and none that holds the models or says the
/// kind: the log says so of each said. One that says why its
/// session stays is refused before its lane is made here
/// ([`super::early`]), so none that names its quest says one. It
/// runs a bare `pi` told its first words here, or a sprout's
/// own command where its machine is to tell it apart
/// ([`told_apart`]): a machine keeps a fence looser than strict only
/// for a session it can tell, as it can a sprout's own command word
/// for word, whose guard ends it where it would begin in that
/// machine's home. Its hash is the one a seed of those first words
/// and no link would have ([`crate::sprout::hash_of`]), which its
/// session makes of the first words it was handed, parsing nothing.
/// After either command comes the `model` named, if any.
pub(super) fn lane(
    (hold, address): (&str, &str),
    (from, quest, under): Named<'_>,
    words: &str,
    (own, told_apart): (bool, bool),
    (model, models, kind, stays): Handed<'_>,
) -> (Vec<String>, String) {
    let note = own.then_some(crate::sprout::NO_REPOSITORY);
    let mut first = first_words(address, from, quest, words);
    if let Some(note) = note {
        first = format!("{first} {note}");
    }
    let naming = match (under, models.unsaid()) {
        (Some(_), _) => " naming an id for its hypha",
        (None, false) => " naming models the person named",
        (None, true) => " handed a seed",
    };
    // One that names the id names no quest to work ([`made_as`]).
    let seeds = quest.is_none();
    if !seeds && !models.unsaid() {
        said!(
            "{address} in {hold} sprouts a lane and says which models the person named: its \
             lane works a hypha the sprout names, and a session started so is handed no seed \
             to hold them, so its session is told of none"
        );
    }
    if !seeds && kind.is_some() {
        said!(
            "{address} in {hold} sprouts a lane and says the kind of work it hands over: its \
             lane works a hypha the sprout names, and a session started so is handed no seed \
             to hold it, so its session is handed none"
        );
    }
    let seeded = seeds.then(|| {
        let asks = (address, from);
        let said = (under, models, (kind, model), stays);
        let (command, left_out) = crate::sprout::Sprouted::lane_made_under(asks, words, note, said);
        for why in left_out {
            said!("{address} in {hold} sprouts a lane{naming}: {why}");
        }
        command
    });
    let seeded = seeded.flatten();
    let hashed = seeded.as_deref().and_then(crate::sprout::seed_hash);
    let hashed = hashed.unwrap_or_else(|| crate::sprout::hash_of(&first, ""));
    let mut command = match seeded {
        Some(seeded) => seeded,
        None if told_apart => crate::sprout::command(&first, None),
        None => vec!["pi".to_owned(), first],
    };
    if let Some(model) = model {
        crate::sprout::runs_on(&mut command, model);
    }
    (command, hashed)
}

/// The quest a sprout names for its lane to work, where `quest` is
/// written as a quest's id is, as a sprout at the node's own socket
/// is held to ([`crate::sprout::a_quests_id`]), at a socket of the
/// node of `realm`.
///
/// # Errors
///
/// When `quest` is anything else, naming its key and what it takes,
/// and ending on the call that lists the quests in `realm`.
pub(super) fn a_quests_id<'a>(quest: &'a str, realm: &str) -> Result<&'a str, String> {
    crate::sprout::a_quests_id(quest, crate::sprout::QUEST_KEY, Some(realm))
}

/// What a sprouted lane is told first, of the cell the node proves
/// asked: the one sentence a sprout at the node's own socket says
/// too, where its asker says a cell asks it.
pub(super) use crate::sprout::cells_first as first_words;

/// Whether the lane `session` sprouts is one its machine tells
/// apart by its command: one begun `beside`, or one begun here whose
/// asker's presence says a starter chose its realm
/// ([`crate::node::document::chosen::by_a_starter`]). Only a sprout's
/// own command says a sprout chose its session's realm, which the
/// node has it say as it begins here
/// ([`crate::node::Shared::tells_its_realm`]), so such a lane runs
/// one here as beside.
pub(super) fn told_apart<S: Store>(shared: &Shared<S>, session: &str, beside: bool) -> bool {
    beside || crate::node::document::chosen::by_a_starter(&shared.store.reading(), session)
}
