//! The levels of the finder's tree: what each list holds as the node
//! now says it, and the way out of one and in to another, as `-` and
//! Return go through the folders of his file buffer.

use std::io::Write;

use terminal_kit::local;

use super::super::Window;
use super::answers;
use crate::cells::{self, Cell, Standing};
use crate::finder::{self, Found, Lists};
use crate::help;
use crate::lines::{self, Under};
use crate::looks;
use crate::modes::Step;
use crate::outline;
use crate::quests::{self, Quest};
use crate::receptors;
use crate::talks;
use crate::wrote;

/// A cell's row with each line found under it.
fn rows((cell, lines): Under) -> impl Iterator<Item = Found> {
    let lines = lines.into_iter().map(Found::Line);
    std::iter::once(Found::Cell(cell)).chain(lines)
}

/// What the cells in `order` say, `kept`, and wrote, `read`, that
/// answers the words typed, each line under its cell, a quest among
/// `quests` standing for its cells by name. What each cell wrote is
/// found only once the node has listed what the cells say: before
/// that the list says it is unread, and holds nothing.
fn holding(
    order: &[Cell],
    kept: Option<Vec<Under>>,
    read: &wrote::Written,
    typed: &str,
    quests: &[Quest],
) -> Vec<Under> {
    let quested = |cell: &Cell| {
        let named = quests.iter().find(|quest| quest.id == cell.quest);
        named.map(|quest| quest.name.clone()).unwrap_or_default()
    };
    let Some(kept) = kept else {
        return Vec::new();
    };
    let kept = lines::answering(kept, typed, quested);
    wrote::beside(order, kept, read, typed, quested)
}

/// The keys' rows that answer the words typed.
fn keys(typed: &str) -> Vec<Found> {
    let answering = help::answering(typed).into_iter();
    answering.map(Found::Help).collect()
}

impl<Out: Write> Window<Out> {
    /// What cells point him at, newest first, with what they wait
    /// on him to do among it (looks/todos.rs): it is in what the
    /// node last listed of its sessions, each named by its
    /// session's cell among `all` where the node holds one. A
    /// to-do whose Done its session turned back says so
    /// (turned.rs), and one he said is done a moment ago, its
    /// session told, is listed no more unless that is turned back
    /// (asking.rs); listed again with nothing become of his Done,
    /// it says that (untaken.rs).
    pub(super) fn pointed(&self, all: &[Cell]) -> Vec<looks::Look> {
        let by = |id: &str| {
            let cell = all.iter().find(|cell| cell.session == id)?;
            Some((cell.address.clone(), cell.name.clone()))
        };
        let listed = self.finding.lines.as_deref().unwrap_or_default();
        let now = cells::now();
        let mut looks = looks::todos::beside(looks::among(listed, now, by), listed, now, by);
        self.beheld.turned.said_on(&mut looks, local::at);
        self.beheld.untaken.said_on(&mut looks, local::at);
        let now = (self.clock)();
        looks.retain(|look| !self.beheld.answers.holds(look, now));
        looks
    }

    /// The rows of what cells point him at that answer the words
    /// typed; and a level in from one of them, the rows of that
    /// look alone: what Return did with it, and each of its choices
    /// as it offered them when he went in.
    fn pointing(&self, all: &[Cell], typed: &str) -> Vec<Found> {
        let within = self.finding.lists == Lists::Look;
        if let Some(look) = self.finding.look.as_ref().filter(|_| within) {
            let rows = looks::offers::listed(look, typed).into_iter();
            return rows.map(Found::Offer).collect();
        }
        let answering = |look: &_| looks::answers(look, typed);
        let answering = self.pointed(all).into_iter().filter(answering);
        answering.map(Found::Look).collect()
    }

    /// What the float is titled by where its list is one thing's:
    /// the name of the quest whose cells it lists, or the title of
    /// the look whose answers it does.
    pub(super) fn titled(&self) -> Option<&str> {
        let quest = self.finding.quest.as_ref().map(|(_, name)| name.as_str());
        let look = self.finding.look.as_ref().map(|look| look.title.as_str());
        quest.or(look)
    }

    /// The list that floats now, by its title, with how many rows
    /// it has; none where no list floats. Under a command line
    /// opened from it, it floats still.
    pub(in crate::window) fn floating(&self) -> Option<(&'static str, usize)> {
        let list = (self.finding.lists.title(), self.finding.found.len());
        self.sought().map(|_| list)
    }

    /// Finds again over what's typed and what the node now holds, in
    /// the order the list was last laid in, and has the node asked
    /// what the cells with no log on this machine wrote that holds
    /// what's typed, which is found as it answers.
    pub(super) fn find(&mut self) {
        self.lay();
        self.tells_of_the_untaken();
        self.recalls_afar();
    }

    /// Tells the journal of each to-do the list of looks now holds
    /// again after he said it is done, nothing become of that: once
    /// for each, with the seconds since (untaken.rs).
    fn tells_of_the_untaken(&mut self) {
        if self.finding.lists != Lists::Looks || self.sought().is_none() {
            return;
        }
        let listed = self.finding.found.iter().filter_map(|found| match found {
            Found::Look(look) => Some(look),
            _ => None,
        });
        let now = (self.clock)();
        for (by, seconds) in self.beheld.untaken.backs(listed, now) {
            self.journal.untaken(&by, seconds);
        }
    }

    /// Lays the list over what's typed and what is held now.
    fn lay(&mut self) {
        // Another window of the realm's may have shown a cell since
        // the list was last found, and what it wrote is a small file.
        self.seen.read();
        let Some(typed) = self.sought() else {
            return;
        };
        let all = self.stood();
        let here = wrote::alone(&self.wrote, &all);
        let read = self.far.beside(here, &all, typed);
        let needs = |cell: &Cell| cell.standing == Standing::NeedsYou;
        // The cell shown is never one: each turn it takes is seen as
        // the node says it.
        let changed = |cell: &Cell| {
            let turn = self.order.turns.get(&cell.address).map(String::as_str);
            self.seen.changed(&cell.address, turn)
        };
        let ordered = |typed: &str| finder::matching(&all, typed, &self.finding.order);
        // A quest stands where the first of its cells does in the list
        // of every cell, so the first row is the quest of that list's.
        let grouped = || quests::among(&ordered(""));
        let within = |quest: &Quest| quests::answers(quest, typed);
        let quest = self.finding.quest.as_ref().map(|(id, _)| id);
        let works = |cell: &Cell| Some(&cell.quest) == quest;
        // The node keeps a receptor among its cells, beside the
        // sessions, so the watch that holds them holds these.
        let sensing = || receptors::among(self.held.records().map(|(_, record)| record));
        // What he said is held by a watch of its own, each named by
        // what the cell it went to is called now, as that cell's own
        // row calls it.
        let named = |address: &str| cells::at(&self.held, address).map(|cell| cell.name);
        let talked = || talks::among(self.said.records(), cells::now(), named);
        let lists = self.finding.lists;
        // The screen of the cell shown is read once, and only where
        // its parts are listed or counted: it holds ten thousand rows.
        let parted = match lists {
            Lists::Outline | Lists::All => self.joined.outline().0,
            _ => Vec::new(),
        };
        // What each cell says of itself is as the node last listed
        // it, under the cells in the order the list of every cell has
        // them; a quest's name stands for its cells there. Until it
        // has listed them no cell is a row, one that asks or was
        // told something neither: what the cells ask and he said
        // alone would read as all there is.
        let every = || {
            let listed = self.finding.lines.as_ref()?;
            let wants = cells::wants(&self.held);
            Some(lines::among(&ordered(""), listed, &wants, &talked()))
        };
        let said = |quests: &[Quest]| holding(&ordered(""), every(), &read, typed, quests);
        let holds = |lists: Lists| match lists {
            Lists::Needing => all.iter().filter(|cell| needs(cell)).count(),
            Lists::Changed => all.iter().filter(|cell| changed(cell)).count(),
            Lists::Cells => all.len(),
            Lists::Quests => grouped().len(),
            // A quest's cells, and once a word is typed every row
            // it could find: what each of them says and wrote too.
            Lists::Quest => {
                let kept = (!typed.trim().is_empty()).then(every).flatten();
                let under = |cell: &Cell| {
                    let kept = kept.as_ref();
                    1 + kept.map_or(0, |kept| wrote::under(cell, kept, &read))
                };
                all.iter().filter(|cell| works(cell)).map(under).sum()
            }
            Lists::Receptors => sensing().len(),
            Lists::Said => talked().len(),
            Lists::Outline => parted.len(),
            // Every row a word could find, the older things a cell
            // did and what it wrote among them, which nothing typed
            // doesn't list: a word then never finds more than the
            // list is said to hold.
            Lists::Search => every().map_or(0, |kept| wrote::could(&ordered(""), &kept, &read)),
            Lists::Keys => help::holds(),
            Lists::Buffers => self.buffers.addresses().count(),
            Lists::Looks | Lists::Look => self.pointing(&all, "").len(),
            Lists::All => Lists::WITHIN.len(),
        };
        let cells = || ordered(typed).into_iter();
        let found = match lists {
            Lists::All => finder::lists(typed, holds),
            Lists::Cells => cells().map(Found::Cell).collect(),
            // In the order the list of every cell has them at its
            // head, so the first row is the same cell in both.
            Lists::Needing => cells().filter(needs).map(Found::Cell).collect(),
            Lists::Changed => cells().filter(changed).map(Found::Cell).collect(),
            Lists::Quests => {
                let answering = grouped().into_iter().filter(within);
                answering.map(Found::Quest).collect()
            }
            // A word typed is looked for in what a quest's cells say
            // as in what they go by, each line under its cell: the
            // search across every cell, kept to this quest's, whose
            // name stands for none of them here, being every one's.
            // A cell found by what it goes by unfolds nothing it
            // says: the list is where he picks a cell of the quest.
            Lists::Quest => {
                let lane: Vec<Cell> = ordered("").into_iter().filter(works).collect();
                let named: Vec<Cell> = cells().filter(works).collect();
                let within = lines::within(&lane, &named, said(&[]), typed);
                within.into_iter().flat_map(rows).collect()
            }
            Lists::Receptors => {
                let answering = |receptor: &_| receptors::answers(receptor, typed);
                let answering = sensing().into_iter().filter(answering);
                answering.map(Found::Receptor).collect()
            }
            Lists::Said => {
                let answering = |talk: &_| talks::answers(talk, typed);
                let answering = talked().into_iter().filter(answering);
                answering.map(Found::Said).collect()
            }
            Lists::Outline => {
                let answering = |part: &&_| outline::answers(part, typed);
                let answering = parted.iter().filter(answering).cloned();
                answering.map(Found::Part).collect()
            }
            Lists::Search => said(&grouped()).into_iter().flat_map(rows).collect(),
            Lists::Keys => keys(typed),
            Lists::Buffers => self.buffers_answering(typed),
            Lists::Looks | Lists::Look => self.pointing(&all, typed),
        };
        // A quest's name follows its cells, so the title over them
        // does; one whose last cell has gone keeps the name it had.
        let named = |held: &Quest| Some(&held.id) == quest;
        let renamed = match lists {
            Lists::Quest => grouped().into_iter().find(named),
            _ => None,
        };
        self.finding.all = holds(lists);
        self.finding.found = found;
        if let (Some(now), Some((_, name))) = (renamed, self.finding.quest.as_mut()) {
            *name = now.name;
        }
    }

    /// Goes out a level from the finder's list, as `-` goes up to the
    /// folder that holds the one his file buffer shows: to the list
    /// that holds the one he is in, the choice on the row he came out
    /// of, with what he typed there. From the list that names every
    /// other there's no further out, which it says, changing nothing.
    /// A session's own question is of a cell that needs him and is
    /// no look: out from its answers are those cells, the choice on
    /// the one that asks.
    pub(in crate::window) fn out(&mut self) {
        if !self.floats() {
            return;
        }
        let from = self.finding.lists;
        let asker = self.finding.look.as_ref().filter(|_| from == Lists::Look);
        let asker = asker.filter(|look| look.kind == looks::Kind::Asked);
        let asker = asker.and_then(|look| look.address.clone());
        let to = match asker {
            Some(_) => Some(Lists::Needing),
            None => from.parent(),
        };
        let Some(to) = to else {
            self.modes.note = Some(vec!["nothing is further out".to_owned()]);
            return;
        };
        // A quest's row is known by the quest's id, a look's by its
        // key, a list's by its title.
        let quest = self.finding.quest.take().filter(|_| from == Lists::Quest);
        let look = self.finding.look.take().filter(|_| from == Lists::Look);
        let left = quest.map(|(id, _)| id).or(asker);
        let left = left.or(look.map(|look| look.key));
        let left = left.unwrap_or_else(|| from.title().to_owned());
        let mut outer = std::mem::take(&mut self.finding.outer);
        let typed = outer.pop().unwrap_or_default();
        self.leaves(outer);
        self.modes.relisted(typed);
        self.finding.lists = to;
        self.finding.order.clone_from(&self.order);
        self.find();
        let choice = &mut self.finding.choice;
        choice.rest_on(&left, &self.finding.found);
        self.read_lines();
    }

    /// Forgets the list he leaves for another level, but what the
    /// finder keeps through every level: what was typed at each
    /// level `outer`, and the lines the node last listed it. Those
    /// are stale once they come through a list the node isn't
    /// asked them for, until it lists them anew.
    fn leaves(&mut self, outer: Vec<String>) {
        let lines = std::mem::take(&mut self.finding.lines);
        let stale = self.finding.stale || !answers::listed(self.finding.lists);
        self.forgets();
        self.finding.outer = outer;
        self.finding.lines = lines;
        self.finding.stale = stale;
    }

    /// Goes in to a list from the one that names it, as Return goes
    /// into a folder: nothing is typed over it, the choice is on its
    /// first row, and the keys stay the prompt's or the list's. Where
    /// it's a quest's cells he goes in to, `quest` is its id and name.
    /// The outline is gone in to on the part he stands in, as `g O`
    /// floats it: its first row is the oldest the screen keeps, as
    /// far from what he reads as the list goes.
    pub(super) fn goes_in(&mut self, lists: Lists, quest: Option<(String, String)>) {
        let mut outer = std::mem::take(&mut self.finding.outer);
        outer.push(self.sought().unwrap_or_default().to_owned());
        self.leaves(outer);
        self.finding.lists = lists;
        self.finding.quest = quest;
        self.modes.relisted(String::new());
        self.choose(Step::First);
        self.read_lines();
        if lists == Lists::Outline {
            self.rests_where_he_stands();
        }
    }

    /// Floats the finder on the outline of the cell shown, as `gO`
    /// lists a page's headings in his editor: the choice rests on the
    /// part the window's own cursor stands in, so the list opens on
    /// where he is, and on the first part where he stands over it.
    pub(in crate::window) fn outlines(&mut self) {
        self.finding.lists = Lists::Outline;
        self.choose(Step::First);
        self.rests_where_he_stands();
    }

    /// Floats the finder on the portal's own keys, as `:help` opens
    /// a page in his editor: in the place of whatever list was
    /// floating, as if he had gone out of that one and in to this,
    /// the choice on the first place keys work in and the keys the
    /// list's from the first.
    pub(in crate::window) fn lists_keys(&mut self) {
        self.finding.lists = Lists::Keys;
        // Rows selected in the list it takes the place of were that
        // list's, as rows of a level he left are.
        self.finding.repicks = None;
        self.choose(Step::First);
    }

    /// Rests the outline's choice on the part the window's own cursor
    /// is in, or the nearest above it, and leaves it on the first
    /// where the cursor is over every part.
    pub(super) fn rests_where_he_stands(&mut self) {
        let (parts, stands) = self.joined.outline();
        if let Some(part) = outline::holding(&parts, stands) {
            let choice = &mut self.finding.choice;
            choice.rest_on(&part.key, &self.finding.found);
        }
    }
}
