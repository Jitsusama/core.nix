//! What a cell wrote whose session has no log on this machine, as one
//! that runs on another has none: asked of the node, whose `recall`
//! hands the words typed to a reader on the machine that holds the
//! log and answers with the lines that hold them (mycelium's
//! PROTOCOL.md, The Daemon Interface). The portal reads no other
//! machine's files, and the node answers only Joel's own login, at
//! the socket only his account reads.
//!
//! Only a session one cell alone names is asked of, and only where
//! the reader of this machine's logs said it has none here
//! (wrote.rs): what is read here stands before what a node answers.
//! The words go as he typed them, without their capitals, and only
//! within what the node takes of one ask: eight words at most, each
//! of 64 characters at most, 64 sessions an ask. A search past
//! those asks the node nothing, and finds what this machine's logs
//! hold alone. How many cells a word wasn't looked for in, the node
//! not asked or answering nothing for them, the list says beside
//! what's typed (`Far::unsearched`, finder.rs).
//!
//! Each line answered is held as a line read here is, one printable
//! line of bounded length, shown as text and never acted on, and is
//! kept nowhere but in the window that asked. A line shown is found
//! again here among those held, by the rule a line read here is, so
//! none shows that doesn't hold what is typed now, whatever a node
//! answered.

use std::collections::HashMap;
use std::sync::Arc;

use serde_json::{Value, json};

use crate::cells::Cell;
use crate::node::{self, Node, Unrecalled};
use crate::wrote::{self, MOST, Who, Written, Wrote};

/// The most sessions one ask names, as the node takes them.
const SESSIONS: usize = 64;
/// The most words a session is searched for, and the most characters
/// of one, counted as the longest of the node's and its reader's
/// counts would be.
const WORDS: usize = 8;
const WORD: usize = 64;
/// The most letters of a session's id.
const ID: usize = 96;
/// How long a machine's reader is given to answer, in thousandths of
/// a second: a search is waited on, so half what the node gives one
/// unsaid.
const WITHIN: u64 = 5000;

/// One session searched: the words each line found holds every one
/// of, and those it holds one of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sought {
    pub id: String,
    pub all: Vec<String>,
    pub any: Vec<String>,
}

impl Sought {
    /// As a `recall` names a session.
    fn said(&self) -> Value {
        json!({"id": self.id, "all": self.all, "any": self.any})
    }
}

/// One thing asked of the node: the words typed, and each session
/// they are looked for in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    pub words: Vec<String>,
    pub sessions: Vec<Sought>,
}

impl Ask {
    /// What to ask for the words `typed` of `cells`, each naming a
    /// session no other cell does, of which those among `unlogged`
    /// are asked: none where nothing is typed, no session is left to
    /// ask of, or what's typed is past what the node takes. A line
    /// answers as one read here does (`wrote::beside`): it holds
    /// every word that isn't in what its cell goes by, and where
    /// every word is in that, one of them. A session whose id
    /// couldn't name one to the node is left out, which would else
    /// have the whole ask refused.
    pub fn of(
        cells: &[Cell],
        unlogged: &[String],
        typed: &str,
        quest: impl Fn(&Cell) -> String,
    ) -> Option<Self> {
        let words = wrote::words(typed);
        let fits = |word: &String| {
            word.encode_utf16().count() <= WORD && !word.chars().any(char::is_control)
        };
        if words.is_empty() || words.len() > WORDS || !words.iter().all(fits) {
            return None;
        }
        let asked = |cell: &&Cell| {
            let id = &cell.session;
            unlogged.contains(id) && node::plain(id) && id.len() <= ID
        };
        let sought = |cell: &Cell| {
            let goes_by = wrote::goes_by(cell, &quest(cell));
            let named = |word: &String| goes_by.contains(word.as_str());
            let (any, all): (Vec<String>, Vec<String>) = words.iter().cloned().partition(named);
            Sought {
                id: cell.session.clone(),
                any: if all.is_empty() { any } else { Vec::new() },
                all,
            }
        };
        let mut sessions: Vec<Sought> = cells.iter().filter(asked).map(sought).collect();
        // The cells come in the order they are listed, which changes
        // as they take turns: the same ask is then the same.
        sessions.sort_by(|one, other| one.id.cmp(&other.id));
        (!sessions.is_empty()).then_some(Self { words, sessions })
    }
}

/// What one session wrote that holds the words asked: its newest
/// lines, the oldest first, as `wrote` holds a session's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    wrote: Arc<Vec<Wrote>>,
    /// Whether the first of them stands for older lines the reader
    /// counted, which is so of the words asked alone.
    counted: bool,
}

impl Found {
    /// One session of a node's answer to `ask`, by its id; none for
    /// one out of the shape a `recall` answers in, or that wasn't
    /// asked of. Where older lines hold the words too, the oldest
    /// line gives its row to one that counts them, itself among
    /// them: so a session lists no more rows than it holds lines.
    fn read(said: &Value, ask: &Ask) -> Option<(String, Self)> {
        let id = said.get("id")?.as_str()?;
        if !ask.sessions.iter().any(|sought| sought.id == id) {
            return None;
        }
        let lines = said.get("lines")?.as_array()?.iter().take(MOST);
        let mut wrote: Vec<Wrote> = lines.map(line).collect::<Option<_>>()?;
        // A node says the newest first.
        wrote.reverse();
        let older = match said.get("older") {
            Some(Value::String(more)) if more == "more" => Some("more".to_owned()),
            Some(Value::Number(count)) => count
                .as_u64()
                .filter(|count| *count > 0)
                .map(|count| count.saturating_add(1).to_string()),
            _ => None,
        };
        let counted = older.filter(|_| wrote.len() > 1);
        if let Some(how_many) = &counted {
            wrote[0] = Wrote::older(how_many, &ask.words);
        }
        let found = Self {
            wrote: Arc::new(wrote),
            counted: counted.is_some(),
        };
        Some((id.to_owned(), found))
    }

    /// Its lines, with the one that counts older ones only where
    /// what's typed is still what was asked.
    fn held(&self, asked: bool) -> Arc<Vec<Wrote>> {
        if self.counted && !asked {
            return Arc::new(self.wrote[1..].to_vec());
        }
        Arc::clone(&self.wrote)
    }
}

/// One line of a node's answer; none for one out of shape.
fn line(said: &Value) -> Option<Wrote> {
    let who = match said.get("who")?.as_str()? {
        "person" => Who::Person,
        "model" => Who::Model,
        _ => return None,
    };
    let entry = said.get("entry")?.as_str().filter(|id| node::plain(id))?;
    let nth = said.get("nth")?.as_u64()?;
    let text = said.get("text")?.as_str()?;
    Some(Wrote::afar(who, format!("{entry} {nth}"), text))
}

/// What the node answered an ask.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Told {
    /// It is from before the word, and is asked no more.
    Unknown,
    /// Each session a reader answered for, by its id. One the node
    /// said unread, or said nothing of, is none of them.
    Found(HashMap<String, Found>),
}

/// Asks the node `ask`, and gives what it answered.
pub fn asked(node: &Node, ask: &Ask) -> Told {
    told(ask, |sessions| node::recall(node, sessions, MOST, WITHIN))
}

/// What `recall` answers `ask`, asked as many sessions at once as the
/// node takes. A node that doesn't answer for some isn't asked for
/// those after them, which would wait as long to hear the same.
fn told(ask: &Ask, recall: impl Fn(&[Value]) -> Result<Value, Unrecalled>) -> Told {
    let mut found = HashMap::new();
    for sessions in ask.sessions.chunks(SESSIONS) {
        let named: Vec<Value> = sessions.iter().map(Sought::said).collect();
        match recall(&named) {
            Ok(answer) => {
                let recalled = answer.get("recalled").and_then(Value::as_array);
                let read = recalled.into_iter().flatten();
                found.extend(read.filter_map(|said| Found::read(said, ask)));
            }
            Err(Unrecalled::Unknown) => return Told::Unknown,
            Err(Unrecalled::Unsaid) => break,
        }
    }
    Told::Found(found)
}

/// What is held of `answer`, a node's whole answer to `ask`.
#[cfg(test)]
pub fn answering(ask: &Ask, answer: &Value) -> Told {
    told(ask, |_| Ok(answer.clone()))
}

/// What a window holds of the cells with no log on this machine.
#[derive(Debug, Default)]
pub struct Far {
    /// The sessions the reader of this machine's logs last said have
    /// none here.
    unlogged: Vec<String>,
    /// What the node was last asked, which it isn't asked again
    /// while nothing of it changes.
    asked: Option<Ask>,
    /// The words it last answered for, and what each session wrote
    /// that holds them.
    words: Vec<String>,
    found: HashMap<String, Found>,
    /// Whether the node said it knows no such word.
    unknown: bool,
}

impl Far {
    /// Takes which sessions have no log on this machine.
    pub fn unlogged(&mut self, sessions: Vec<String>) {
        self.unlogged = sessions;
    }

    /// What to ask the node now for the words `typed` of `cells`
    /// (`Ask::of`): none where it is what the node was asked last,
    /// or the node knows no such word.
    pub fn asks(
        &mut self,
        cells: &[Cell],
        typed: &str,
        quest: impl Fn(&Cell) -> String,
    ) -> Option<Ask> {
        let ask = Ask::of(cells, &self.unlogged, typed, quest).filter(|_| !self.unknown);
        let changed = ask != self.asked;
        self.asked = ask;
        self.asked.clone().filter(|_| changed)
    }

    /// Takes what the node answered `ask`, in place of what it
    /// answered before.
    pub fn told(&mut self, ask: Ask, told: Told) {
        match told {
            Told::Unknown => self.unknown = true,
            Told::Found(found) => {
                self.words = ask.words;
                self.found = found;
            }
        }
    }

    /// What was `read` of the sessions on this machine, and with it
    /// what the node answered of each session one cell alone among
    /// `cells` names that isn't among them. The row that counts a
    /// session's older lines is held only while `typed` is what was
    /// asked: it counts the lines that hold those words.
    pub fn beside(&self, mut read: Written, cells: &[Cell], typed: &str) -> Written {
        let asked = self.words == wrote::words(typed);
        for id in wrote::sessions(cells) {
            if let Some(found) = self.found.get(&id).filter(|_| !read.contains_key(&id)) {
                read.insert(id, found.held(asked));
            }
        }
        read
    }

    /// How many of `cells`, each naming a session no other does,
    /// the words `typed` weren't looked for in: those with no log
    /// on this machine that the node didn't answer for, as it
    /// answers for none it says unread, and every one of them where
    /// it isn't asked at all, being from before the word or what's
    /// typed past what it takes. None where nothing is typed, which
    /// searches no cell. Until the node answers what's typed now,
    /// a session it last answered for counts as it did then.
    pub fn unsearched(&self, cells: &[Cell], typed: &str) -> usize {
        if wrote::words(typed).is_empty() {
            return 0;
        }
        let asked = self.asked.is_some() && !self.unknown;
        let answered = |id: &String| asked && self.found.contains_key(id);
        let left = |cell: &&Cell| self.unlogged.contains(&cell.session) && !answered(&cell.session);
        cells.iter().filter(left).count()
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;
    use crate::wrote::tests::cell;

    fn ids(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| (*id).to_owned()).collect()
    }

    fn rooms(_: &Cell) -> String {
        "Rooms".to_owned()
    }

    /// The two cells every test here asks of, and an ask for `typed`
    /// of them where neither has a log here.
    fn two() -> [Cell; 2] {
        [
            cell("MIRROR", "The Mirror Builds", "s2"),
            cell("GATE01", "Gate on a Room", "s1"),
        ]
    }

    fn ask(typed: &str) -> Ask {
        Ask::of(&two(), &ids(&["s1", "s2"]), typed, rooms).expect("something to ask")
    }

    fn said(who: &str, entry: &str, nth: u64, text: &str) -> Value {
        json!({"entry": entry, "nth": nth, "who": who, "text": text})
    }

    /// What is held of a node's answer to `ask` that recalls
    /// `recalled`.
    fn answered(ask: &Ask, recalled: &Value) -> HashMap<String, Found> {
        let answer = json!({"recalled": recalled, "unread": []});
        match answering(ask, &answer) {
            Told::Found(found) => found,
            Told::Unknown => panic!("the node answered"),
        }
    }

    #[test]
    fn a_word_in_what_a_cell_goes_by_needn_t_be_in_the_line_asked_for() {
        let asked = ask("Mirror KEYS rooms");
        assert_eq!(asked.words, ["mirror", "keys", "rooms"], "without capitals");
        // In the order of their ids, whatever order the cells are in.
        let gate = &asked.sessions[0];
        assert_eq!(gate.id, "s1", "the ask is the same however they turn");
        assert_eq!(gate.all, ["mirror", "keys"], "words it doesn't go by");
        assert_eq!(gate.any, [""; 0], "its quest's name is no word to find");
        let mirror = &asked.sessions[1];
        assert_eq!(mirror.id, "s2", "the other cell's session");
        assert_eq!(mirror.all, ["keys"], "the word it doesn't go by");
        assert_eq!(mirror.any, [""; 0], "its name is no word to find");
        // Where every word is in what it goes by, a line holds one.
        let named = ask("mirror rooms");
        assert_eq!(named.sessions[1].all, [""; 0], "none it must hold");
        assert_eq!(named.sessions[1].any, ["mirror", "rooms"], "one of them");
        assert_eq!(
            named.sessions[1].said(),
            json!({"id": "s2", "all": [], "any": ["mirror", "rooms"]}),
            "as the node takes a session"
        );
    }

    #[test]
    fn nothing_is_asked_past_what_the_node_takes_of_one_ask() {
        let both = ids(&["s1", "s2"]);
        let of = |typed: &str| Ask::of(&two(), &both, typed, rooms);
        assert_eq!(of("  "), None, "nothing typed");
        assert!(of("a b c d e f g h").is_some(), "eight words");
        assert_eq!(of("a b c d e f g h i"), None, "nine words");
        assert!(of(&"k".repeat(64)).is_some(), "a word of 64");
        assert_eq!(of(&"k".repeat(65)), None, "a word of 65");
        // Counted as the reader counts: this letter is two there.
        assert_eq!(of(&"\u{1d11e}".repeat(33)), None, "33 that count 66");
        assert_eq!(of("keys\u{7}"), None, "a word that is no printable line");
        // Only a session with no log here is asked of, and only one
        // whose id the node would take.
        assert_eq!(Ask::of(&two(), &[], "keys", rooms), None, "both logged");
        let one = Ask::of(&two(), &ids(&["s2"]), "keys", rooms).expect("one to ask");
        assert_eq!(one.sessions.len(), 1, "the one with no log here");
        let long = "s".repeat(97);
        let odd = [
            cell("A", "a", "../s"),
            cell("B", "b", &long),
            cell("C", "c", &long[1..]),
        ];
        let unlogged = ids(&["../s", &long, &long[1..]]);
        let plain = Ask::of(&odd, &unlogged, "keys", rooms).expect("one to ask");
        assert_eq!(plain.sessions.len(), 1, "no path, and none over 96");
        assert_eq!(plain.sessions[0].id.len(), 96, "an id of 96 is asked");
    }

    #[test]
    fn a_node_s_answer_is_held_oldest_first_as_one_printable_line_each() {
        let asked = ask("keys");
        let recalled = json!([
            {"id": "s1", "older": 0, "lines": [
                said("model", "e9", 1, "The keys are\u{7} cut.\tNothing else."),
                said("person", "e8", 0, "Cut the KEYS"),
            ]},
            // One the ask didn't name is nobody's.
            {"id": "s9", "older": 0, "lines": [said("model", "e1", 0, "keys")]},
        ]);
        let found = answered(&asked, &recalled);
        assert_eq!(found.len(), 1, "only what was asked of: {found:?}");
        let wrote = &found["s1"].wrote;
        assert_eq!(
            wrote[0],
            Wrote::afar(Who::Person, "e8 0".to_owned(), "Cut the KEYS")
        );
        assert_eq!((wrote[1].who, wrote[1].at.as_str()), (Who::Model, "e9 1"));
        let drawn = &wrote[1].words;
        assert!(
            !drawn.chars().any(char::is_control),
            "no control character is kept: {drawn:?}"
        );
        assert!(!found["s1"].counted, "no older line was counted");
        // A line however long is cut as one read here is.
        let long = json!([{"id": "s1", "lines": [said("model", "e1", 0, &"k ".repeat(900))]}]);
        let long = answered(&asked, &long);
        let cut = &long["s1"].wrote[0].words;
        assert!(cut.chars().count() <= 400, "cut to a line's length");
    }

    #[test]
    fn a_session_out_of_shape_is_held_as_unread() {
        let asked = ask("keys");
        let whole = said("model", "e1", 0, "keys");
        for (odd, why) in [
            (
                json!({"entry": "e1", "nth": 0, "who": "tool", "text": "keys"}),
                "who",
            ),
            (
                json!({"entry": "../e", "nth": 0, "who": "model", "text": "k"}),
                "entry",
            ),
            (
                json!({"entry": "e1", "nth": -1, "who": "model", "text": "k"}),
                "nth",
            ),
            (
                json!({"entry": "e1", "nth": 0, "who": "model", "text": 7}),
                "text",
            ),
            (json!("keys"), "no line"),
        ] {
            let recalled = json!([{"id": "s1", "lines": [whole, odd]}]);
            assert!(answered(&asked, &recalled).is_empty(), "an odd {why}");
        }
        let unlisted = json!([{"id": "s1", "lines": "keys"}, {"lines": [whole]}, 7]);
        assert!(answered(&asked, &unlisted).is_empty(), "no lines, no id");
        let nothing = told(&asked, |_| Ok(json!({"unread": ["s1", "s2"]})));
        assert_eq!(nothing, Told::Found(HashMap::new()), "nothing recalled");
    }

    #[test]
    fn older_lines_a_reader_counted_are_one_row_in_the_oldest_line_s_place() {
        let asked = ask("keys cut");
        let lines: Vec<Value> = (0..25_u64)
            .map(|nth| said("model", "e1", 24 - nth, &format!("keys cut {nth}")))
            .collect();
        let recalled = json!([
            {"id": "s1", "older": 4, "lines": lines},
            {"id": "s2", "older": "more", "lines": [lines[0], lines[1]]},
        ]);
        let found = answered(&asked, &recalled);
        let gate = &found["s1"];
        assert_eq!(gate.wrote.len(), MOST, "the most a session lists");
        assert_eq!(gate.wrote[MOST - 1].words, "keys cut 0", "the newest last");
        assert_eq!(
            gate.wrote[1].words, "keys cut 18",
            "the oldest but one kept"
        );
        let counts = Wrote::older("5", &asked.words);
        assert_eq!(gate.wrote[0], counts, "the oldest is counted with the rest");
        assert_eq!(counts.words, "\u{2026} and 5 older lines hold keys cut");
        assert!(gate.counted, "its first line counts");
        assert_eq!(found["s2"].wrote[0], Wrote::older("more", &asked.words));
        assert_eq!(found["s2"].wrote.len(), 2, "one line and the count");
        // The count is of the words asked: typed on, it is no row.
        assert_eq!(gate.held(true).len(), MOST, "asked still");
        let since = gate.held(false);
        assert_eq!(since.len(), MOST - 1, "typed on since");
        assert_eq!(since[0].words, "keys cut 18", "the lines alone");
        // One line alone is shown rather than counted, and a count
        // that is none or no count is no row.
        for older in [json!("more"), json!(3), json!(0), json!("many"), json!(-2)] {
            let one = json!([{"id": "s1", "older": older, "lines": [lines[0]]}]);
            let found = answered(&asked, &one);
            assert_eq!(found["s1"].wrote.len(), 1, "older: {older}");
            assert!(!found["s1"].counted, "nothing counted of {older}");
        }
        for older in [json!(0), json!("many"), json!(-2), json!(null)] {
            let two = json!([{"id": "s1", "older": older, "lines": [lines[0], lines[1]]}]);
            assert!(!answered(&asked, &two)["s1"].counted, "older: {older}");
        }
    }

    #[test]
    fn the_node_is_asked_64_sessions_at_once_and_no_more_once_it_says_nothing() {
        let cells: Vec<Cell> = (0..130)
            .map(|nth| cell(&format!("C{nth}"), "a cell", &format!("s{}", 1000 + nth)))
            .collect();
        let unlogged: Vec<String> = cells.iter().map(|cell| cell.session.clone()).collect();
        let asked = Ask::of(&cells, &unlogged, "keys", rooms).expect("something to ask");
        let named = RefCell::new(Vec::new());
        let answers = |sessions: &[Value]| {
            named.borrow_mut().push(sessions.len());
            Ok(answers_one(sessions))
        };
        let Told::Found(found) = told(&asked, answers) else {
            panic!("the node answered");
        };
        assert_eq!(*named.borrow(), [64, 64, 2], "each ask within the most");
        let mut read: Vec<&String> = found.keys().collect();
        read.sort_unstable();
        assert_eq!(read, ["s1000", "s1064", "s1128"], "every answer is kept");
        // A node that says nothing isn't asked for the rest, and what
        // it said before stands; one from before the word says so.
        named.borrow_mut().clear();
        let silent = |sessions: &[Value]| {
            named.borrow_mut().push(sessions.len());
            match named.borrow().len() {
                1 => Ok(answers_one(sessions)),
                _ => Err(Unrecalled::Unsaid),
            }
        };
        let Told::Found(found) = told(&asked, silent) else {
            panic!("the node answered once");
        };
        assert_eq!(*named.borrow(), [64, 64], "the third lot is never asked");
        assert_eq!(found.len(), 1, "what it said before it went silent");
        let unknown = told(&asked, |_| Err(Unrecalled::Unknown));
        assert_eq!(unknown, Told::Unknown, "a node from before the word");
    }

    /// A node's answer for the first session of a lot.
    fn answers_one(sessions: &[Value]) -> Value {
        let lines = [said("model", "e1", 0, "keys")];
        json!({"recalled": [{"id": sessions[0]["id"], "older": 0, "lines": lines}]})
    }

    #[test]
    fn the_node_is_asked_once_for_the_same_words_and_never_once_it_knows_none() {
        let mut far = Far::default();
        let cells = two();
        assert_eq!(
            far.asks(&cells, "keys", rooms),
            None,
            "no log is unread yet"
        );
        far.unlogged(ids(&["s1"]));
        let first = far
            .asks(&cells, "keys", rooms)
            .expect("a session to ask of");
        assert_eq!(first.sessions.len(), 1, "the one with no log here");
        assert_eq!(far.asks(&cells, "keys", rooms), None, "asked already");
        assert_eq!(far.asks(&cells, "KEYS  ", rooms), None, "the same words");
        assert!(far.asks(&cells, "keys cut", rooms).is_some(), "a word more");
        // Nothing typed asks nothing, and the words typed again are
        // asked again: what was written since is then read.
        assert_eq!(far.asks(&cells, "", rooms), None, "nothing typed");
        assert!(far.asks(&cells, "keys", rooms).is_some(), "typed again");
        far.unlogged(ids(&["s1", "s2"]));
        let both = far.asks(&cells, "keys", rooms).expect("one more to ask of");
        assert_eq!(both.sessions.len(), 2, "another session has no log here");
        far.told(both, Told::Unknown);
        assert_eq!(far.asks(&cells, "other", rooms), None, "it knows no recall");
    }

    #[test]
    fn the_cells_the_node_didn_t_answer_for_are_counted_as_not_searched() {
        let mut far = Far::default();
        let cells = two();
        assert_eq!(far.unsearched(&cells, "keys"), 0, "none lacks a log yet");
        far.unlogged(ids(&["s1", "s2"]));
        assert_eq!(
            far.unsearched(&cells, " "),
            0,
            "nothing typed searches none"
        );
        let asked = far.asks(&cells, "keys", rooms).expect("something to ask");
        assert_eq!(far.unsearched(&cells, "keys"), 2, "not answered yet");
        // A session the node says unread is none it answered for; one
        // it found no line of was searched.
        let answer = json!({"recalled": [{"id": "s2", "older": 0, "lines": []}],
            "unread": ["s1"]});
        far.told(asked.clone(), answering(&asked, &answer));
        assert_eq!(far.unsearched(&cells, "keys"), 1, "the one said unread");
        assert_eq!(
            far.unsearched(&cells[..1], "keys"),
            0,
            "of the mirror alone"
        );
        // Past what the node takes of one ask it is asked nothing.
        let wordy = "a b c d e f g h i";
        assert_eq!(far.asks(&cells, wordy, rooms), None, "nine words");
        assert_eq!(far.unsearched(&cells, wordy), 2, "the node wasn't asked");
        // Nor is a node from before the word asked again.
        let again = far.asks(&cells, "keys", rooms).expect("asked again");
        assert_eq!(far.unsearched(&cells, "keys"), 1, "as it last answered");
        far.told(again, Told::Unknown);
        assert_eq!(far.unsearched(&cells, "keys"), 2, "it knows no recall");
    }

    #[test]
    fn what_the_node_answered_stands_beside_what_is_read_here_and_never_before_it() {
        let mut far = Far::default();
        let cells = two();
        far.unlogged(ids(&["s1", "s2"]));
        let asked = far.asks(&cells, "keys", rooms).expect("something to ask");
        let lines = [
            said("model", "e2", 0, "keys two"),
            said("person", "e1", 0, "keys one"),
        ];
        let recalled = json!([
            {"id": "s1", "older": 2, "lines": lines},
            {"id": "s2", "older": 0, "lines": [lines[0]]},
        ]);
        far.told(asked.clone(), Told::Found(answered(&asked, &recalled)));
        let read = far.beside(Written::new(), &cells, "Keys");
        assert_eq!(read["s1"].len(), 2, "its lines, the oldest counted");
        assert_eq!(read["s1"][0], Wrote::older("3", &ids(&["keys"])));
        assert_eq!(read["s2"][0].words, "keys two", "the other's line");
        // Typed on, the count is no line; what's read here stands
        // before what the node said of the same session.
        let typed_on = far.beside(Written::new(), &cells, "keys two");
        assert_eq!(typed_on["s1"].len(), 1, "the count was of other words");
        assert_eq!(typed_on["s2"].len(), 1, "a line that counts none stays");
        let here = Arc::new(vec![Wrote::afar(
            Who::Model,
            "e7 0".to_owned(),
            "read here",
        )]);
        let logged = Written::from([("s1".to_owned(), Arc::clone(&here))]);
        let both = far.beside(logged, &cells, "keys");
        assert_eq!(both["s1"], here, "this machine's log is the one read");
        assert_eq!(both.len(), 2, "and the other cell's is the node's");
        // A session two cells name is neither's, as one read here.
        let twice = [cells[0].clone(), cell("TWIN", "A Twin", "s2")];
        let shared = far.beside(Written::new(), &twice, "keys");
        assert!(shared.is_empty(), "two cells name it: {shared:?}");
        // A later answer stands in the earlier one's place whole.
        far.told(asked, Told::Found(HashMap::new()));
        assert!(
            far.beside(Written::new(), &cells, "keys").is_empty(),
            "replaced"
        );
    }
}
