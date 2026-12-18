//! One pick from the cell he stands on. A cell that asks him to
//! pick was answered from a float, `:Answer` and then Return on a
//! row, and the row under the line named only the key that types:
//! on 18 December 2026 he read there that an act was held for his
//! word, typed his yes into the cell twice, and neither was taken
//! as the pick, which stood in his launcher the whole time.
//!
//! So as the window comes to say what a cell asks, it asks the node
//! what that cell's session asks, and once the node has said, the
//! row names each answer with a key (named.rs): Alt and the
//! answer's number, a figure alone being a count. That key gives
//! the answer by the road a Return on its row in the float takes
//! (pointing.rs), as a pick and never as words typed to the
//! session, and the line says so as it says that one.
//!
//! A key picks only from what the row named for the cell shown. The
//! question is kept as he read it then, with what the cell asked,
//! and is let go as he answers it. It is named over the cell's own
//! ask or over nothing, and not over another note, a look's among
//! them, nor while the keys are the cell's or a line is typed on.
//! With none named the key answers nothing: it has the node asked
//! and the row name them, or say that the cell asks nothing to pick
//! from, and pressed again it picks. Where the cell asks something
//! else by the time he presses, or needs him no more, nothing is
//! sent and the line says which; the session holds a pick to the
//! raising he read besides.
//!
//! Unfinished: it reads what the node says the session asks, as
//! `:Answer` does, so an ask kept only by the agents daemon, its
//! session out of reach, names nothing here; and a question's
//! pick goes by the node, an approval's alone by that daemon. A
//! window made narrower after the row named them still takes the
//! keys, though the row then says the ask alone.

use std::io::Write;

use serde_json::Value;

use super::super::Window;
use crate::cells;
use crate::looks::Look;
use crate::modes::Mode;
use crate::reach::Asked;

/// What the row is to name, and named, of the answers to what a
/// cell asks.
#[derive(Debug, Default)]
pub(in crate::window) struct Picks {
    /// The address of the cell whose answers the node is asked
    /// for, until it says what its session asks, and whether a
    /// key of his asked: he is then told where there are none.
    asked: Option<(String, bool)>,
    /// The question whose answers the row named, as he read it,
    /// with what its cell asked of him then by the node's word.
    named: Option<(Look, Option<String>)>,
}

impl Picks {
    /// Whether the node is asked what the cell at `address` asks,
    /// and whether a key of his asked; the ask is spent by it.
    pub(super) fn asked_of(&mut self, address: &str) -> Option<bool> {
        let (of, keyed) = self.asked.take()?;
        (of == address).then_some(keyed)
    }

    /// Whether the node is asked what the cell at `address` asks
    /// and hasn't said: what it says then says what that cell
    /// points him at besides, and it isn't asked twice.
    pub(super) fn waits_on(&self, address: &str) -> bool {
        self.asked.as_ref().is_some_and(|(of, _)| of == address)
    }
}

impl<Out: Write> Window<Out> {
    /// What the node says the cell shown asks of him now.
    fn asks_now(&self) -> Option<String> {
        let mut wants = cells::wants(&self.held).into_iter();
        let here = wants.find(|want| want.address == self.cell.address)?;
        Some(here.asks)
    }

    /// Asks the node what the cell shown asks, for the row to name
    /// its answers: as the window says what the cell asks, or at a
    /// key of his that picks with none named, which is `keyed`. A
    /// thread that has gone names nothing, and a key is told so.
    pub(in crate::window) fn asks_its_picks(&mut self, keyed: bool) {
        if self.gathers.send(Asked::Lines).is_ok() {
            self.beheld.picks.asked = Some((self.cell.address.clone(), keyed));
        } else if keyed {
            let unasked = format!("nothing here can ask what {} asks", self.asker());
            self.modes.note = Some(vec![unasked]);
        }
    }

    /// Names on the row the answers to what the cell shown asks,
    /// among what the node's `sessions` say, and keeps the question
    /// for a key of his to pick from. One named before for this
    /// cell is let go first: the node has said anew. Nothing is
    /// named over a note that isn't the cell's own ask, nor while
    /// the keys aren't the window's; a key of his that asked for
    /// them, `keyed`, is told where the cell asks nothing to pick
    /// from, and has them named over whatever the line said.
    pub(super) fn names_its_picks(&mut self, sessions: &[Value], keyed: bool) {
        self.beheld.picks.named = None;
        let question = self.asked_by(sessions, &self.cell.address);
        let question = question.filter(|question| !question.offers.choices.is_empty());
        let Some(question) = question else {
            if keyed {
                let none = format!("{} asks nothing to pick from here", self.asker());
                self.modes.note = Some(vec![none]);
            }
            return;
        };
        let free = keyed || self.says_only_its_ask();
        if self.modes.mode != Mode::Normal || !free {
            return;
        }
        let choices = &question.offers.choices;
        let labels: Vec<&str> = choices.iter().map(|choice| &*choice.label).collect();
        if self.names_its_answers(&question.title, &labels, question.offers.words) {
            self.beheld.picks.named = Some((question, self.asks_now()));
        }
    }

    /// Gives the `nth` answer, counted from none, to what the cell
    /// shown asks, at his key for it: the one the row named so,
    /// where the cell asks of him what it asked then. With none
    /// named for this cell nothing is answered and the node is
    /// asked, for the row to name them.
    pub(super) fn picks_named(&mut self, nth: usize) {
        let here = Some(self.cell.address.as_str());
        let named = self
            .beheld
            .picks
            .named
            .take_if(|(asked, _)| asked.address.as_deref() == here);
        let Some((question, asked)) = named else {
            self.asks_its_picks(true);
            return;
        };
        let by = &question.by;
        let now = self.asks_now();
        let said = if nth >= question.offers.choices.len() {
            // The question stays named: another key answers it.
            let none = format!("no answer {} was named for {by}: nothing was sent", nth + 1);
            self.beheld.picks.named = Some((question, asked));
            none
        } else if now.is_none() && asked.is_some() {
            "that question is gone: nothing was sent".to_owned()
        } else if now != asked {
            format!("{by} asks something else now: nothing was sent")
        } else {
            self.tells_its_pick(&question, Some(&question), nth)
        };
        self.modes.note = Some(vec![said]);
    }
}
