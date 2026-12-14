//! The question the cell shown asks him, answered from a float over
//! it: `:Answer` asks the node what that cell's session asks, and
//! once it has said, the finder floats on the answers to it, as it
//! does on a look's a level in from the looks (pointing.rs). The
//! float is titled by the question, its first row goes to the cell
//! that asks, which is the one he stands on, and Return on an
//! answer tells its session that one, as a pick in the panel its
//! session draws does (looks/asked.rs).
//!
//! Nothing floats before the node has said: a list that came up
//! empty, or as the node last listed it, would be one he couldn't
//! trust to be the question asked now. And nothing floats where he
//! has gone on since he asked: to another cell, into a list, or to
//! typing, which a list coming up under his hands would take.

use std::io::Write;

use serde_json::Value;
use terminal_kit::layout::cut;

use super::super::Window;
use super::NAMED;
use crate::cells;
use crate::finder::Lists;
use crate::looks::{self, Kind, Look};
use crate::modes::{Mode, Step};
use crate::reach::Asked;

impl<Out: Write> Window<Out> {
    /// What the cell shown is called, as a note has room to say it.
    fn asker(&self) -> String {
        cut(&self.cell.name, NAMED)
    }

    /// Asks the node what the cell shown asks him, at his `:Answer`:
    /// the answers float once it has said.
    pub(super) fn asks_what_it_asks(&mut self) {
        // A thread that has gone asks nothing, which is said.
        if self.gathers.send(Asked::Lines).is_ok() {
            self.beheld.asks = Some(self.cell.address.clone());
        } else {
            let unasked = format!("nothing here can ask what {} asks", self.asker());
            self.modes.note = Some(vec![unasked]);
        }
    }

    /// Says the node gave no answer to what the cell shown asks,
    /// which is not that it asks nothing.
    pub(super) fn asks_unsaid(&mut self) {
        let unsaid = format!("the node didn't say what {} asks", self.asker());
        self.modes.note = Some(vec![unsaid]);
    }

    /// The questions the node's `sessions` ask him that are
    /// answered from here, each named to the cell the node holds
    /// for its session.
    fn asked_among(&self, sessions: &[Value]) -> Vec<Look> {
        let all = cells::sessions(&self.held);
        let by = |id: &str| {
            let cell = all.iter().find(|cell| cell.session == id)?;
            Some((cell.address.clone(), cell.name.clone()))
        };
        looks::asked::among(sessions, cells::now(), by)
    }

    /// Floats the answers to what the cell shown asks, among what
    /// the node's `sessions` say, the choice on the row that goes
    /// to its cell; or says that it asks nothing to pick from. Where
    /// he is typing to the cell by now the line says what came, and
    /// where he is typing a command or a search nothing is said
    /// over it.
    pub(super) fn floats_what_it_asks(&mut self, sessions: Vec<Value>) {
        match self.modes.mode {
            Mode::Normal => {}
            Mode::Cell => {
                let came = "what it asks came as you typed: :Answer floats it";
                self.modes.note = Some(vec![came.to_owned()]);
                return;
            }
            _ => return,
        }
        let here = Some(self.cell.address.as_str());
        let asked = self.asked_among(&sessions).into_iter();
        let Some(question) = asked
            .into_iter()
            .find(|look| look.address.as_deref() == here)
        else {
            let none = format!("{} asks nothing to pick from here", self.asker());
            self.modes.note = Some(vec![none]);
            return;
        };
        self.modes.relisted(String::new());
        self.finding.lists = Lists::Look;
        self.finding.look = Some(question);
        self.finding.lines = Some(sessions);
        self.choose(Step::First);
    }

    /// What the node lists now under the key of `drawn`, a look or
    /// a question whose answers he went in to: a look among what
    /// cells point him at, a question among what their sessions ask.
    pub(super) fn stands_now(&self, drawn: &Look) -> Option<Look> {
        let listed = match drawn.kind {
            Kind::Asked => self.asked_among(self.finding.lines.as_deref().unwrap_or_default()),
            _ => self.pointed(&cells::sessions(&self.held)),
        };
        listed.into_iter().find(|look| look.key == drawn.key)
    }
}
