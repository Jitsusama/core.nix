//! The question the cell shown asks him, answered from a float over
//! it: `:Answer` asks the node what that cell's session asks, and
//! once it has said, the finder floats on the answers to it, as it
//! does on a look's a level in from the looks (pointing.rs). The
//! float is titled by the question, its first row goes to the cell
//! that asks, which is the one he stands on, and Return on an
//! answer tells its session that one, as a pick in the panel its
//! session draws does (looks/asked.rs).
//!
//! Among the cells that need him the same answers are a level in
//! from the cell that asks: Return on its row goes in to them, as
//! it does to a look's choices, and `-` comes out on that cell.
//! A cell that asks nothing to pick from, and one the node hasn't
//! yet said the question of, is opened by Return as any cell is:
//! nothing waits on the node.
//!
//! A question he answered is his no more (`Answers`), though the
//! node list it a moment longer, its session not having taken the
//! answer yet: after a pick he is back on the cell he answered,
//! and a Return that went in to the same answers would send a
//! second pick. It is his again a minute on, where the node lists
//! it still, since an answer may reach no session and no record
//! say so, and says then over all else that he answered it and
//! when, the journal told once as he meets it, with the seconds
//! since (journal/untaken.rs); and at once where the pick that
//! answered it went
//! nowhere or was refused, which gives back no other session's
//! and says nothing of it: the line said why.
//! And Return goes in only by what the node listed
//! since he came to a list it keeps listed: lines an earlier list
//! was told may be of a question asked no more.
//!
//! Nothing floats before the node has said: a list that came up
//! empty, or as the node last listed it, would be one he couldn't
//! trust to be the question asked now. And nothing floats where he
//! has gone on since he asked: to another cell, into a list, or to
//! typing, which a list coming up under his hands would take.

use std::io::Write;

use serde_json::Value;
use terminal_kit::layout::cut;
use terminal_kit::local::{self, Local};

use super::super::Window;
use super::pointing::PICKED;
use super::{NAMED, taken};
use crate::cells::{self, Cell};
use crate::finder::Lists;
use crate::looks::answer::{Tell, Unsent};
use crate::looks::{self, Kind, Look, answer};
use crate::modes::{Mode, Step};
use crate::reach::Asked;

/// How many answered questions are kept at once. One whose session
/// never says another gives way to those answered after it.
const MOST: usize = 32;

/// How long a question he answered is kept as answered, in
/// seconds. Its session takes an answer in a moment and the node
/// lists the question no more; one listed still by then had an
/// answer that reached nobody, which no record may ever say.
const KEPT: i64 = 60;

/// One question he answered.
#[derive(Debug)]
struct Kept {
    /// The question as he read it.
    read: Look,
    /// What its session is called, as the tell that answers it
    /// says when it comes back.
    by: String,
    /// When he answered it, in seconds since 1970.
    at: i64,
    /// Whether the journal was told he met it again, untaken.
    back: bool,
}

/// What a question says that he meets again after his answer,
/// nothing become of that: when he answered it, as his machine's
/// clock read it `at`, and no when where it read none.
fn untaken(at: Option<Local>) -> String {
    let at = at.map(|at| format!(" at {:02}:{:02}", at.hour, at.minute));
    let at = at.unwrap_or_default();
    format!("Answered{at}: its session has not taken it yet")
}

impl Kept {
    /// Whether it is kept still at `now`.
    fn stands(&self, now: i64) -> bool {
        now.saturating_sub(self.at) < KEPT
    }

    /// Whether it is of `asked`: a question as he read it, whole,
    /// and a to-do as its session said it then, whatever its row
    /// has come to say of his Dones since (turned.rs, untaken.rs),
    /// which would else tell a to-do he said done twice from the
    /// one he read. What names a to-do holds its key, and names no
    /// question.
    fn of(&self, asked: &Look) -> bool {
        if asked.kind == Kind::ToDo {
            return self.read.offers.names == asked.offers.names;
        }
        self.read == answer::read(asked)
    }
}

/// What he picked an answer of from here whose session was told,
/// each as he read it, so a question the node still lists is his
/// no more and another its session asks is.
#[derive(Debug, Default)]
pub(in crate::window) struct Answers(Vec<Kept>);

impl Answers {
    /// Keeps `asked` as answered at `now`, where it is a session's
    /// own question or a to-do he said is done, which is listed
    /// no more while it is kept (levels.rs): a look's pick is
    /// answered among the looks, and nothing asks of one here.
    /// To-dos kept their time are let go first, having no more
    /// use here (untaken.rs keeps them). A question kept its time
    /// stays, to say it is back untaken where the node lists it
    /// still, until he answers it again or the oldest gives way.
    pub(super) fn keeps(&mut self, asked: &Look, now: i64) {
        if !matches!(asked.kind, Kind::Asked | Kind::ToDo) {
            return;
        }
        let read = answer::read(asked);
        self.0.retain(|kept| match kept.read.kind {
            Kind::ToDo => kept.stands(now),
            _ => kept.read != read,
        });
        if self.0.len() == MOST {
            self.0.remove(0);
        }
        self.0.push(Kept {
            read,
            by: asked.by.clone(),
            at: now,
            back: false,
        });
    }

    /// When he answered `asked`, where it is a question kept past
    /// its time at `now`: the node lists it still, so nothing has
    /// become of his answer.
    fn back(&self, asked: &Look, now: i64) -> Option<i64> {
        let past = |kept: &&Kept| asked.kind == Kind::Asked && !kept.stands(now);
        let kept = self.0.iter().filter(past).find(|kept| kept.of(asked));
        kept.map(|kept| kept.at)
    }

    /// The seconds since his answer to `asked` at `now`, where it
    /// is back so and the journal hasn't been told: told once for
    /// each answer.
    fn tells_back(&mut self, asked: &Look, now: i64) -> Option<i64> {
        let at = self.back(asked, now)?;
        let untold = |kept: &&mut Kept| !kept.back && kept.at == at && kept.of(asked);
        let kept = self.0.iter_mut().find(untold)?;
        kept.back = true;
        Some(now.saturating_sub(at))
    }

    /// Whether `asked` is a question he answered, as he read it,
    /// and is kept so still at `now`.
    pub(super) fn holds(&self, asked: &Look, now: i64) -> bool {
        let same = |kept: &&Kept| kept.of(asked);
        self.0.iter().filter(same).any(|kept| kept.stands(now))
    }

    /// Gives back what the session called `by` asked: his pick
    /// went nowhere or was refused, so its question is his again
    /// where it stands, and no other session's is.
    pub(super) fn gives_back(&mut self, by: &str) {
        self.0.retain(|kept| kept.by != by);
    }
}

impl<Out: Write> Window<Out> {
    /// What the cell shown is called, as a note has room to say it.
    pub(super) fn asker(&self) -> String {
        cut(&self.cell.name, NAMED)
    }

    /// Asks the node what the cell shown asks him, at his `:Answer`:
    /// the answers float once it has said. `words` after it, over
    /// the answers of a question he reads, are his own answer to
    /// that one; with no such list up they go nowhere, and the
    /// question floats for him to read first.
    pub(super) fn asks_what_it_asks(&mut self, words: &str) {
        let over = self.finding.lists == Lists::Look && !words.is_empty();
        let read = self.finding.look.clone().filter(|_| over);
        if let Some(drawn) = read.filter(|look| look.kind == Kind::Asked) {
            self.says_his_words(&drawn, words);
            return;
        }
        // A thread that has gone asks nothing, which is said.
        if self.gathers.send(Asked::Lines).is_ok() {
            self.beheld.asks = Some(self.cell.address.clone());
        } else {
            let unasked = format!("nothing here can ask what {} asks", self.asker());
            self.modes.note = Some(vec![unasked]);
        }
    }

    /// Tells the session that asks `drawn` his own `words`, where
    /// it takes words and is the question he read still, as a pick
    /// of his is held to (looks/answer.rs), and says what was done:
    /// one told is his no more. The command put its list away.
    fn says_his_words(&mut self, drawn: &Look, words: &str) {
        let by = &drawn.by;
        if !drawn.offers.words {
            let none = format!("{by} takes no words of yours: nothing was sent");
            self.modes.note = Some(vec![none]);
            return;
        }
        let did = format!("said \"{}\"", cut(words, PICKED));
        let stands = self.stands_now(drawn);
        let answer = answer::worded(drawn, stands.as_ref(), words);
        let tell = answer.map(|answer| Tell {
            answer,
            by: by.clone(),
        });
        // A thread that has gone tells nobody: the question stays.
        let said = match tell.map(|tell| self.lowers.send(tell)) {
            Ok(Ok(())) => {
                let now = (self.clock)();
                self.beheld.answers.keeps(drawn, now);
                taken::telling(by, &did)
            }
            Ok(Err(_)) => format!("couldn't tell {by} you {did}"),
            Err(Unsent::Gone) => "that question is gone: nothing was sent".to_owned(),
            Err(Unsent::Another) => format!("{by} asks something else now: nothing was sent"),
            Err(Unsent::Unnamed) => format!("nothing here can tell {by} you {did}"),
            Err(Unsent::Long) => "those words are too long to send from here".to_owned(),
        };
        self.modes.note = Some(vec![said]);
    }

    /// Says the node gave no answer to what the cell shown asks,
    /// which is not that it asks nothing.
    pub(super) fn asks_unsaid(&mut self) {
        let unsaid = format!("the node didn't say what {} asks", self.asker());
        self.modes.note = Some(vec![unsaid]);
    }

    /// The questions the node's `sessions` ask him that are
    /// answered from here, each named to the cell the node holds
    /// for its session, but those he answered already.
    fn asked_among(&self, sessions: &[Value]) -> Vec<Look> {
        let all = cells::sessions(&self.held);
        let by = |id: &str| {
            let cell = all.iter().find(|cell| cell.session == id)?;
            Some((cell.address.clone(), cell.name.clone()))
        };
        let now = (self.clock)();
        let mut asked = looks::asked::among(sessions, now, by);
        asked.retain(|asked| !self.beheld.answers.holds(asked, now));
        for asked in &mut asked {
            let at = self.beheld.answers.back(asked, now);
            asked.offers.back = at.map(|at| untaken(local::at(at)));
        }
        asked
    }

    /// Tells the journal that `question`, whose answers he comes
    /// to, is one he answered that nothing has become of: once for
    /// each answer of his, with the seconds since.
    fn tells_it_is_back(&mut self, question: &Look) {
        let now = (self.clock)();
        if let Some(seconds) = self.beheld.answers.tells_back(question, now) {
            self.journal.answer_untaken(&question.by, seconds);
        }
    }

    /// The one of those the cell at `address` asks.
    pub(super) fn asked_by(&self, sessions: &[Value], address: &str) -> Option<Look> {
        let mut asked = self.asked_among(sessions).into_iter();
        asked.find(|look| look.address.as_deref() == Some(address))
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
        let Some(question) = self.asked_by(&sessions, &self.cell.address) else {
            let none = format!("{} asks nothing to pick from here", self.asker());
            self.modes.note = Some(vec![none]);
            return;
        };
        self.tells_it_is_back(&question);
        self.modes.relisted(String::new());
        self.finding.lists = Lists::Look;
        self.finding.look = Some(question);
        self.finding.lines = Some(sessions);
        self.choose(Step::First);
    }

    /// Goes in to the answers to what `cell` asks, where the list
    /// is of the cells that need him and the node has said, since
    /// he came to a list it keeps listed, that its session asks a
    /// question answered from here; and says whether it did.
    pub(super) fn goes_in_to_what_it_asks(&mut self, cell: &Cell) -> bool {
        if self.finding.lists != Lists::Needing || self.finding.stale {
            return false;
        }
        let said = self.finding.lines.as_deref().unwrap_or_default();
        let Some(question) = self.asked_by(said, &cell.address) else {
            return false;
        };
        self.tells_it_is_back(&question);
        self.goes_in(Lists::Look, None);
        self.finding.look = Some(question);
        self.find();
        true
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// Half past 01:02 on 14 December 2026, in seconds since 1970.
    const NOW: i64 = 1_797_210_150;

    /// What the mirror's session asks as it raises it the
    /// `raised`th time, read at `now`.
    fn asked(raised: u64, now: i64) -> Look {
        let ask = json!({"choices": [{"value": "yes"}], "raised": raised});
        let wants = json!({"kind": "question", "since": "2026-12-14T01:00:00.250Z",
            "said": "Run it now?", "asked": "Run it now?", "ask": ask});
        let session = json!({"key": "session:s1", "wants": wants});
        let cell = |_: &str| Some(("MIRROR".to_owned(), "The Mirror Builds".to_owned()));
        let mut all = looks::asked::among(&[session], now, cell);
        all.pop().expect("it asks a question")
    }

    #[test]
    fn a_question_answered_is_held_as_he_read_it_until_its_session_s_are_given_back() {
        let mut answers = Answers::default();
        assert!(!answers.holds(&asked(1, NOW), NOW), "held before any was");
        answers.keeps(&asked(1, NOW), NOW);
        // However long it has stood by then, it is the one he read.
        let later = asked(1, NOW + 59);
        assert_ne!(later.ago, asked(1, NOW).ago, "it stood no longer");
        assert!(
            answers.holds(&later, NOW + 59),
            "what he answered isn't held"
        );
        assert!(!answers.holds(&later, NOW + 60), "held a minute on");
        let again = asked(2, NOW);
        assert!(!answers.holds(&again, NOW), "one raised again is held");
        answers.gives_back("Another");
        assert!(answers.holds(&later, NOW), "given back for another's");
        answers.gives_back("The Mirror Builds");
        assert!(!answers.holds(&later, NOW), "held once given back");
    }

    #[test]
    fn a_pick_of_a_look_takes_no_place_among_the_questions_he_answered() {
        let mut answers = Answers::default();
        let mut look = asked(1, NOW);
        look.kind = Kind::Page;
        answers.keeps(&look, NOW);
        assert!(answers.0.is_empty(), "a look's pick took a place");
    }

    #[test]
    fn the_oldest_answered_gives_way_once_the_most_are_kept() {
        let mut answers = Answers::default();
        let most = u64::try_from(MOST).expect("a count");
        for raised in 1..=most {
            answers.keeps(&asked(raised, NOW), NOW);
        }
        let held = |answers: &Answers, raised| answers.holds(&asked(raised, NOW), NOW);
        assert!(held(&answers, 1), "the first went too soon");
        answers.keeps(&asked(most + 1, NOW), NOW);
        assert_eq!(answers.0.len(), MOST, "more are kept than the most");
        assert!(!held(&answers, 1), "the oldest was kept");
        assert!(held(&answers, 2), "the next oldest went");
        assert!(held(&answers, most + 1), "the newest went");
        // A minute on they are kept still, each to say it is back
        // untaken, and one answered then takes the oldest's place.
        answers.keeps(&asked(most + 2, NOW), NOW + 60);
        assert_eq!(answers.0.len(), MOST, "those kept their time went");
        // A to-do kept its time is let go as the next is kept.
        let mut answers = Answers::default();
        let mut todo = asked(1, NOW);
        todo.kind = Kind::ToDo;
        answers.keeps(&todo, NOW);
        answers.keeps(&asked(2, NOW), NOW + 60);
        assert_eq!(answers.0.len(), 1, "a to-do kept its time stayed");
    }

    #[test]
    fn a_question_listed_still_a_minute_after_his_answer_is_back_and_told_of_once() {
        let mut answers = Answers::default();
        answers.keeps(&asked(1, NOW), NOW);
        let still = asked(1, NOW + 60);
        assert_eq!(answers.back(&still, NOW + 59), None, "back while kept");
        assert_eq!(
            answers.back(&still, NOW + 60),
            Some(NOW),
            "when he answered"
        );
        assert_eq!(answers.back(&asked(2, NOW), NOW + 60), None, "raised again");
        let mut todo = still.clone();
        todo.kind = Kind::ToDo;
        assert_eq!(answers.back(&todo, NOW + 60), None, "a to-do says its own");
        // The journal is told once for each answer of his.
        assert_eq!(answers.tells_back(&still, NOW + 59), None, "told too soon");
        assert_eq!(answers.tells_back(&still, NOW + 75), Some(75));
        assert_eq!(answers.tells_back(&still, NOW + 90), None, "told twice");
        // What it says of that is no part of what he read: answered
        // again it is kept in the first one's place, and told of anew.
        let mut met = still.clone();
        met.offers.back = Some(untaken(None));
        let unclocked = "Answered: its session has not taken it yet";
        assert_eq!(met.offers.back.as_deref(), Some(unclocked), "no when");
        answers.keeps(&met, NOW + 100);
        assert_eq!(answers.0.len(), 1, "the answer before it was kept too");
        assert!(
            answers.holds(&still, NOW + 159),
            "answered again, his still"
        );
        assert_eq!(answers.tells_back(&still, NOW + 160), Some(60));
        // One whose pick was refused is his again and says nothing.
        answers.gives_back("The Mirror Builds");
        assert_eq!(answers.back(&still, NOW + 200), None, "one given back");
        let noon = Local {
            year: 2026,
            month: 12,
            day: 14,
            weekday: 1,
            hour: 11,
            minute: 51,
            second: 7,
        };
        let clocked = "Answered at 11:51: its session has not taken it yet";
        assert_eq!(untaken(Some(noon)), clocked, "when, by his clock");
    }
}
