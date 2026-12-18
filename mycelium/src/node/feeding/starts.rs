//! The cell a node starts for a desk that holds changes and has none:
//! where the person's table says `starts` of the desk, no cell of its
//! quest runs in reach and none parked here can be woken, the node
//! asks itself a sprout, as an agent in the agent fence, charged to
//! no cell and held by the person's stop of agents' starts as any
//! agent's is; for the desk for the rest, in the strict fence, and
//! not at all where this machine declares no launcher for it. Its
//! session works the desk's quest, begins with no repository, is told
//! the desk's feeding as its first words and that nobody attends it,
//! and what it was fed is kept on its start's line of the book, which
//! nothing but this asking writes there.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use jiff::Timestamp;
use tokio::task::JoinHandle;

use super::super::{FIRST_TEXT, SPROUT_PRESENT_WITHIN, Shared, Vouched, started_at, starts};
use crate::declared::Kind;
use crate::feed::{self, Feeder, Ground, Unstaffed};
use crate::receptor::Source;
use crate::sprout;
use crate::stimuli::{self, Desk};
use crate::store::Store;
use crate::wire::{Answer, By, PersonsModel, Response, Screen, Sprout, Start, Unattended};

/// The fence a sprout asks for to be begun strictly.
const STRICT: &str = "strict";

/// What a pass over what was read came to.
pub(super) struct Pass {
    /// Whether what is served of the feedings moved.
    pub(super) moved: bool,
    /// What each feeder fed its desks that its file doesn't hold yet.
    pub(super) to_keep: Vec<(Source, feed::Desks)>,
    /// The desks with no cell that each source's feeder asks a cell
    /// started for.
    pub(super) unstaffed: Vec<(Source, Vec<Unstaffed>)>,
}

/// The starts asked for desks that a pass reckons with, read once
/// as it begins, over every source's feeder.
pub(super) struct Asked {
    /// The desks, by quest, a start was asked for within ten minutes:
    /// none is asked for again meanwhile, by any source.
    pub(super) lately: BTreeSet<String>,
    /// The table's desks but those whose start isn't answered yet.
    /// A cell that comes to sit at one of those is fed nothing
    /// until the answer says whether it is that start's, which was
    /// told all its desk held already.
    pub(super) answered: Vec<Desk>,
}

impl Asked {
    /// What `feeders` asked for of `desks`, as it stands at `now`.
    pub(super) fn of(feeders: &BTreeMap<Source, Feeder>, desks: &[Desk], now: Timestamp) -> Self {
        let each = feeders.values();
        let lately = each.clone().flat_map(|feeder| feeder.asked_lately(now));
        let asking: BTreeSet<&str> = each.flat_map(|feeder| feeder.asking(now)).collect();
        let answered = desks.iter().filter(|desk| !asking.contains(desk.quest()));
        Self {
            lately: lately.map(str::to_owned).collect(),
            answered: answered.cloned().collect(),
        }
    }
}

/// What a sprout the node asks itself for a desk carries past its
/// judging: what it was fed, for its start's line of the book, and
/// the words and quest its session is told.
pub(in crate::node) struct DeskStart {
    /// What the node was fed, as the book keeps it.
    pub(in crate::node) fed: starts::Fed,
    /// The desk's feeding, the sprout's own words, with no space
    /// before or after.
    words: String,
    /// The desk's quest.
    quest: String,
}

impl DeskStart {
    /// The start `source`'s feeder found `desk` to want.
    fn of(source: Source, desk: &Unstaffed) -> Self {
        let item = &desk.feeding.fed.item;
        let reason = serde_json::to_value(item.reason()).ok();
        let reason = reason.as_ref().and_then(serde_json::Value::as_str);
        Self {
            fed: starts::Fed {
                source: source.name().to_owned(),
                change: item.named().claim(),
                reason: reason.unwrap_or_default().to_owned(),
                since: item.since().to_string(),
                ground: desk.feeding.ground.to_string(),
            },
            // As a sprout's judging reads its words, so what its
            // session is told first can be found by them.
            words: desk.feeding.words(source).trim().to_owned(),
            quest: desk.quest.clone(),
        }
    }

    /// The name its start is asked under, so one asked again while
    /// the change it is of still stands unsaid begins no second
    /// session: of the source, the change, why it was said and when
    /// it was first read, hashed to a name's length.
    fn once(&self) -> String {
        let fed = &self.fed;
        let of = format!("{} {} {}", fed.source, fed.change, fed.reason);
        let hash = sprout::hash_of(&of, &fed.since);
        format!("fed-{}", &hash[..40])
    }

    /// The sprout the node asks itself: the feeding as its words, in
    /// the desk's quest, on the machine `on`, with no repository,
    /// nobody attending and nothing said of the person, of a model
    /// the person named or of why it stays, in the strict fence
    /// where `strictly`.
    fn sprout(&self, on: String, strictly: bool) -> Sprout {
        Sprout {
            words: vec![self.words.clone()],
            folder: Some(sprout::NONE.into()),
            from: None,
            asker: None,
            on: Some(on),
            needs: Vec::new(),
            tolerates: Vec::new(),
            cwd: None,
            model: None,
            typed: None,
            behind: false,
            quest: Some(self.quest.clone()),
            quest_as: None,
            give: false,
            unattended: Unattended::Said,
            rehearsal: crate::wire::Rehearsal::Unsaid,
            once: Some(self.once()),
            surface: None,
            typed_here: false,
            screen: Screen::Pis,
            fence: strictly.then(|| STRICT.to_owned()),
            persons_model: PersonsModel::default(),
            kind: None,
            stays: None,
        }
    }

    /// Has `command`, the one a sprout of these words in this quest
    /// makes, tell its session the feeding first and then to work it
    /// in the desk's quest, in the place of the words that say the
    /// person sprouted it: whether it does now. It doesn't where the
    /// command holds no such words, and nothing of it is changed.
    pub(in crate::node) fn tells(&self, command: &mut [String]) -> bool {
        let persons = sprout::first_words(
            &sprout::Seed::Words(self.words.clone()),
            None,
            Some(&self.quest),
        );
        let works = sprout::works_in("this feeding", &self.quest, None);
        command.iter_mut().any(|word| {
            let said = word.strip_prefix(FIRST_TEXT);
            let Some(rest) = said.and_then(|said| said.strip_prefix(persons.as_str())) else {
                return false;
            };
            let told = format!("{FIRST_TEXT}{} {works}{rest}", self.words);
            *word = told;
            true
        })
    }

    /// What `machine`'s node answers a sprout whose `command` can't
    /// be told what it was `fed` ([`Self::tells`]), which is then
    /// told it: nothing of a sprout the node doesn't ask itself.
    pub(in crate::node) fn untold(
        fed: Option<&Self>,
        command: &mut [String],
        machine: &str,
    ) -> Option<String> {
        let untold = fed.filter(|fed| !fed.tells(command))?;
        Some(format!(
            "{machine}: the node's own start for a desk has no first words it can tell the \
             feeding in; nothing is started, and what the desk holds is told to the cell that \
             next takes {} up",
            untold.quest
        ))
    }
}

impl<S: Store> Shared<S> {
    /// The line of the book a start `asked` here by `by` at `at` is
    /// first written as ([`starts::Kept::asked`]), keeping what the
    /// node was fed where it asks the start itself for a desk.
    pub(in crate::node) fn asked_line(&self, at: i64, by: By, asked: &Start) -> starts::Kept {
        let asking = self.sprout_asking.as_ref();
        starts::Kept {
            fed: asking.and_then(|asking| asking.fed.clone()),
            ..starts::Kept::asked(at, by, asked)
        }
    }
}

impl<S: Store + Clone + Send + Sync + 'static> Shared<S> {
    /// Asks a cell started for each of `desks`, which `source`'s
    /// feeder found with none ([`crate::feed::Feeder::unstaffed`]),
    /// each on a task of its own, so a pass waits for no start: the
    /// tasks, for whoever would wait.
    pub(super) fn start_for_desks(
        &self,
        source: Source,
        desks: Vec<Unstaffed>,
    ) -> Vec<JoinHandle<()>> {
        desks
            .into_iter()
            .map(|desk| {
                let node = self.clone();
                tokio::spawn(async move { node.start_for_desk(source, desk).await })
            })
            .collect()
    }

    /// Asks this node a sprout for `desk` as an agent in the agent
    /// fence, by its own process and charged to no cell, on its own
    /// machine, where a desk's cells start whether its table names
    /// the machine or not, and takes its answer to `source`'s
    /// feeder: where a session of the start is present, everything
    /// the desk held counts as fed to it. One refused, or whose
    /// session wasn't present in time, is said in the log and counts
    /// nothing as fed, so the desk is asked for again once its ten
    /// minutes are over. The desk for the rest's cell reads a change
    /// by an author the table names nowhere, so it is begun in the
    /// strict fence, and nowhere where this machine declares no
    /// launcher for it, which is said as a refusal is.
    async fn start_for_desk(&self, source: Source, desk: Unstaffed) {
        let start = DeskStart::of(source, &desk);
        let strictly = desk.feeding.ground == Ground::Unarranged;
        if strictly && !self.launches(Kind::Strict) {
            let receptor = stimuli::cell(source, &self.machine);
            let why = format!(
                "{} is by an author the table names nowhere, so its cell is begun only in the \
                 strict fence, and {} declares no launcher for it",
                start.fed.change, self.machine
            );
            self.no_desk_start(&receptor, &desk.quest, &why);
            self.desk_answered(source, &desk, None);
            return;
        }
        let asked = start.sprout(self.machine.clone(), strictly);
        let mut asking = self.clone();
        asking.client = i32::try_from(std::process::id()).ok();
        asking.client_started = started_at(asking.client, &self.processes);
        asking.vouched = Some(Arc::new(Vouched {
            by: By::Agent(Kind::Fence),
            charged: None,
            unfenced: None,
            sprouted_from: None,
        }));
        let answered = asking
            .sprouted_fed(asked, SPROUT_PRESENT_WITHIN, Some(start))
            .await;
        let receptor = stimuli::cell(source, &self.machine);
        let held = desk.held.len();
        let cell = match answered {
            Answer::Ok(Response::Started(started)) => {
                said!(
                    "mycelium: {receptor} had a cell started for desk {}, which had none: {} \
                     on {}, told all the desk held, {held} in all",
                    desk.quest,
                    started.held,
                    started.machine
                );
                started.address
            }
            Answer::Ok(other) => {
                said!(
                    "mycelium: {receptor} asked a cell started for desk {}, and was answered \
                     no start: {other:?}",
                    desk.quest
                );
                None
            }
            Answer::Refused(refused) => {
                self.no_desk_start(&receptor, &desk.quest, &refused.why);
                None
            }
            Answer::Err(why) => {
                self.no_desk_start(&receptor, &desk.quest, &why);
                None
            }
        };
        self.desk_answered(source, &desk, cell.as_deref());
    }

    /// Takes the answer to the start asked for `desk`, the address of
    /// the `cell` it started where one is present, to `source`'s
    /// feeder, saying the feedings moved where they did.
    fn desk_answered(&self, source: Source, desk: &Unstaffed, cell: Option<&str>) {
        let moved = {
            let mut feeders = self
                .feeders
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            // Counted as fed at the pass that asked, as its feeding says.
            let at = desk.feeding.fed.at;
            feeders
                .get_mut(&source)
                .is_some_and(|feeder| feeder.desk_answered(&desk.quest, cell, &desk.held, at))
        };
        if moved {
            self.said.fed.send_modify(|said| *said += 1);
        }
    }

    /// Says in the log that `receptor` had no cell started for the
    /// desk of `quest`, and `why`, in the refusal's own words.
    fn no_desk_start(&self, receptor: &str, quest: &str, why: &str) {
        let _ = self;
        said!(
            "mycelium: {receptor} had no cell started for desk {quest}, which has none, and \
             asks again in ten minutes while it holds what no cell was said: {why}"
        );
    }
}
