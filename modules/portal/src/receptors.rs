//! The receptors the node says, as the finder lists them: each is a
//! cell that takes in what comes from outside, such as Slack or mail,
//! and says how it stands and how much it brought in today. Each is
//! read from the `cell` records the portal already watches, where the
//! node keeps a receptor beside the sessions, so nothing more is
//! asked of it. The counts are numbers alone: no receptor's record
//! holds what it read.

use serde_json::Value;
use terminal_kit::layout::one_line;

use crate::cells::Standing;

/// How a receptor stands, in the node's own words (mycelium's
/// PROTOCOL.md, Receptors).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// It read nothing for three of its rounds.
    Failing,
    /// The process that kept it is gone.
    Off,
    Reading,
    Quiet,
    /// The node says no state, or one the portal doesn't know.
    Unheard,
}

impl State {
    fn of(said: &str) -> Self {
        match said {
            "failing" => Self::Failing,
            "off" => Self::Off,
            "reading" => Self::Reading,
            "quiet" => Self::Quiet,
            _ => Self::Unheard,
        }
    }

    /// The word the node's own list of cells says it in.
    pub fn word(self) -> &'static str {
        match self {
            Self::Failing => "failing",
            Self::Off => "off",
            Self::Reading => "reading",
            Self::Quiet => "quiet",
            Self::Unheard => "unheard",
        }
    }

    /// Where it comes in the list: what fails, then what is off, then
    /// the rest together, so a receptor that goes between reading and
    /// quiet as it works keeps its row.
    fn rank(self) -> u8 {
        match self {
            Self::Failing => 0,
            Self::Off => 1,
            Self::Reading | Self::Quiet | Self::Unheard => 2,
        }
    }

    /// The standing whose mark says it, so a receptor that fails is
    /// marked as a cell that is stuck is, and one that is off as a
    /// cell that sleeps.
    pub fn stands(self) -> Standing {
        match self {
            Self::Failing => Standing::Stuck,
            Self::Off => Standing::Dormant,
            Self::Reading => Standing::Moving,
            Self::Quiet => Standing::Quiet,
            Self::Unheard => Standing::Unsaid,
        }
    }
}

/// How much a receptor brought in, as its record counts it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counts {
    pub hour: u64,
    pub today: u64,
    /// Of today's, those addressed to its person.
    pub addressed: u64,
}

/// One receptor, as the node says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receptor {
    /// Its source and its machine, such as `slack@kestrel`.
    pub name: String,
    pub machine: String,
    pub state: State,
    /// None where its record says no counts.
    pub counts: Option<Counts>,
    /// How many units cells want of its source, where the node says.
    pub wanted: Option<u64>,
}

impl Receptor {
    /// What its row ends in: what it brought in today and how much of
    /// it is to him, in the words the node's own list says them, or
    /// how it stands where it has no counts.
    pub fn brought(&self) -> String {
        self.counts.map_or_else(
            || self.state.word().to_owned(),
            |counts| format!("{} today, {} to you", counts.today, counts.addressed),
        )
    }

    /// How many units are wanted of it, as the node's own list says
    /// it; none where the node didn't say.
    pub fn wanted_by(&self) -> Option<String> {
        self.wanted.map(|wanted| match wanted {
            0 => "by no cell".to_owned(),
            1 => "1 unit".to_owned(),
            more => format!("{more} units"),
        })
    }
}

fn receptor(record: &Value) -> Option<Receptor> {
    let text = |field: &str| record.get(field).and_then(Value::as_str).unwrap_or("");
    let count = |field: &str| record["counts"].get(field).and_then(Value::as_u64);
    let counts = || {
        Some(Counts {
            hour: count("hour")?,
            today: count("today")?,
            addressed: count("addressed")?,
        })
    };
    // Its name and machine are words from outside, drawn on one line.
    let name = one_line(text("name")).trim().to_owned();
    (text("type") == "receptor" && !name.is_empty()).then(|| Receptor {
        name,
        machine: one_line(text("machine")).trim().to_owned(),
        state: State::of(text("state")),
        counts: counts(),
        wanted: record.get("wanted").and_then(Value::as_u64),
    })
}

/// Every receptor among the records the node holds: those that fail
/// first, then those that are off, then the rest, each by its name, so
/// what is wrong is at the head of the list as it is among the cells.
pub fn among<'a>(records: impl Iterator<Item = &'a Value>) -> Vec<Receptor> {
    let mut all: Vec<Receptor> = records.filter_map(receptor).collect();
    all.sort_by(|one, other| (one.state.rank(), &one.name).cmp(&(other.state.rank(), &other.name)));
    all
}

/// Whether a receptor answers what's typed: its name or how it stands
/// holds every word of it, whatever the case.
pub fn answers(receptor: &Receptor, typed: &str) -> bool {
    let said = format!("{} {}", receptor.name, receptor.state.word()).to_lowercase();
    let mut words = typed.split_whitespace();
    words.all(|word| said.contains(&word.to_lowercase()))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// The receptors among some records, as an array holds them.
    fn said(records: &Value) -> Vec<Receptor> {
        among(records.as_array().into_iter().flatten())
    }

    fn sensing(name: &str, state: &str, counts: (u64, u64, u64), wanted: Option<u64>) -> Value {
        let (hour, today, addressed) = counts;
        json!({"key": format!("cell:{name}"), "kind": "cell", "type": "receptor",
            "name": name, "machine": "kestrel", "state": state, "wanted": wanted,
            "counts": {"hour": hour, "today": today, "addressed": addressed}})
    }

    #[test]
    fn the_receptors_are_read_from_the_cells_and_what_fails_comes_first() {
        let all = said(&json!([
            sensing("slack@kestrel", "reading", (2, 12, 3), Some(4)),
            sensing("calls@kestrel", "quiet", (0, 0, 0), Some(0)),
            sensing("mail@kestrel", "failing", (0, 5, 1), Some(1)),
            sensing("github@kestrel", "off", (0, 0, 0), None),
            {"key": "cell:GATE01", "kind": "cell", "type": "session", "name": "GATE01",
                "state": "reading"},
            {"key": "cell:kestrel", "kind": "cell", "type": "machine", "name": "kestrel",
                "state": "ready"},
        ]));
        let named: Vec<&str> = all.iter().map(|one| one.name.as_str()).collect();
        assert_eq!(
            named,
            [
                "mail@kestrel",
                "github@kestrel",
                "calls@kestrel",
                "slack@kestrel"
            ],
            "one that reads came before a quiet one of an earlier name"
        );
        let slack = &all[3];
        assert_eq!(slack.machine, "kestrel");
        assert_eq!(slack.brought(), "12 today, 3 to you");
        assert_eq!(slack.wanted_by().as_deref(), Some("4 units"));
        assert_eq!(all[0].wanted_by().as_deref(), Some("1 unit"));
        assert_eq!(all[2].wanted_by().as_deref(), Some("by no cell"));
        assert_eq!(all[1].wanted_by(), None, "the node said none wanted");
        assert_eq!(all[0].state.stands(), Standing::Stuck);
        assert_eq!(all[1].state.stands(), Standing::Dormant);
    }

    #[test]
    fn a_receptor_with_no_counts_says_how_it_stands_and_a_state_unknown_is_unheard() {
        let all = said(&json!([
            {"key": "cell:mail@kestrel", "kind": "cell", "type": "receptor",
                "name": "mail@kestrel", "state": "napping", "counts": {"hour": 1}},
        ]));
        assert_eq!(all[0].state, State::Unheard);
        assert_eq!(all[0].counts, None, "a count is missing");
        assert_eq!(all[0].brought(), "unheard");
    }

    #[test]
    fn a_receptor_s_name_and_machine_are_one_line_each_whatever_the_node_said() {
        let all = said(&json!([
            {"key": "cell:mail", "kind": "cell", "type": "receptor",
                "name": "ma\u{1b}[31mil@kes\ntrel", "machine": "kes\u{7}trel\r"},
            {"key": "cell:none", "kind": "cell", "type": "receptor", "name": "\n"},
        ]));
        let drawn: Vec<_> = all.iter().map(|one| (&*one.name, &*one.machine)).collect();
        assert_eq!(drawn, [("ma[31mil@kes trel", "kestrel")]);
    }

    #[test]
    fn a_receptor_answers_by_its_name_or_how_it_stands_whatever_the_case() {
        let state = sensing("slack@kestrel", "failing", (0, 0, 0), Some(0));
        let slack = &said(&json!([state]))[0];
        assert!(answers(slack, " "), "nothing typed is answered by all");
        assert!(answers(slack, "SLACK kes"), "words of its name, any case");
        assert!(answers(slack, "fail"), "how it stands");
        assert!(!answers(slack, "slack mail"), "a word it doesn't hold");
    }
}
