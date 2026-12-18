//! What a machine is said as: the name its node says a person can say
//! for it (`declared.called`, mycelium's the-socket.md), where its
//! record gives one, and its whole name otherwise. A machine a provider
//! made is named for its place there, thirty letters and digits nobody
//! reads; what its maker called it is the word Joel knows it by.
//!
//! One rule for every place that says a machine, so a row, a page's
//! headline and a cell's drawer can't say one machine two ways. A
//! machine's `thing`, its place, its drawer's key and every key made of
//! it keep its whole name: what it is called names it to a person and
//! to nothing else.
//!
//! Two machines said alike would be one row twice. Where what a machine
//! is called is also what another is called, or another's whole name,
//! each of those says its whole name instead, which the node holds to
//! one machine: a short name is said only where it names one. Such a
//! machine is still found by what it is called, the word Joel knows it
//! by, as one said short is still found by its whole name.
//!
//! Words the node wrote itself, as why a carry waits, are passed on as
//! it wrote them and name a machine as the node does.
//!
//! The shell words some lines of its own from a record of this daemon's
//! that names a machine: where a session elsewhere lives, where new
//! work started, where a quest is carried home to. Each such record says `called`
//! beside its `machine` where the machine is said as something else, so
//! the shell says the same name the rows do and still matches by the
//! whole one. A record with no `called` names a machine said whole.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::{Value, json};

/// The longest a name a person can say is, as the node holds one.
const LONGEST: usize = 64;

/// What `machine`'s record says it is called, where that is a name a
/// row can say: one line, not empty, of `LONGEST` characters at the
/// most, holding nothing that [`unsayable`] names. The node holds a
/// name to more as it reads one (mycelium's `declared`); this is the
/// daemon's own line, for a record that came by no such reading.
#[must_use]
pub fn of(machine: &Value) -> Option<&str> {
    let called = machine["declared"]["called"].as_str()?.trim();
    let fits = !called.is_empty() && called.chars().count() <= LONGEST;
    (fits && !called.chars().any(unsayable)).then_some(called)
}

/// Whether a name holding `c` is no name a row can say: one that
/// breaks its line, one that isn't drawn and so reads as another name
/// or turns the line it is in, or a brace, which is how a line of the
/// launcher's words marks the part a name is filled into (said.rs).
fn unsayable(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '{' | '}'
                | '\u{ad}'
                | '\u{61c}'
                | '\u{200b}'..='\u{200f}'
                | '\u{2028}'..='\u{202e}'
                | '\u{2060}'..='\u{206f}'
                | '\u{feff}'
                | '\u{e0000}'..='\u{e007f}'
        )
}

/// A record's whole name, or nothing where it says none.
fn name_of(machine: &Value) -> &str {
    machine["name"].as_str().unwrap_or_default()
}

/// A name as two are held alike by: without regard to case, since
/// `Heron` beside `heron` reads as one machine.
fn alike(name: &str) -> String {
    name.to_lowercase()
}

/// What each of the realm's machines is called, by its whole name:
/// those called by another name alone. Each name is kept as its own
/// text, since a reading that borrows the records would hold whoever
/// keeps it to their one lifetime (realm.rs).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Called {
    /// Those said as they are called, which names each alone.
    said: HashMap<String, String>,
    /// Those called as another is, said by their whole names.
    alike: HashMap<String, String>,
}

impl Called {
    /// What each of `machines` is said as.
    #[must_use]
    pub fn among(machines: &[&Value]) -> Self {
        // How many machines lay claim to each name: every machine to
        // its whole name and to what it is called, once where the two
        // are one.
        let mut claims: HashMap<String, usize> = HashMap::new();
        for machine in machines {
            let whole = alike(name_of(machine));
            let called = of(machine).map(alike).filter(|called| *called != whole);
            for name in std::iter::once(whole).chain(called) {
                *claims.entry(name).or_default() += 1;
            }
        }
        let mut names = Self::default();
        for machine in machines {
            let (whole, Some(called)) = (name_of(machine), of(machine)) else {
                continue;
            };
            // A record that says no name is no machine to say, and one
            // called by its own whole name has no second name.
            if whole.is_empty() || called == whole {
                continue;
            }
            let alone = claims.get(&alike(called)) == Some(&1);
            let held = if alone {
                &mut names.said
            } else {
                &mut names.alike
            };
            held.insert(whole.to_owned(), called.to_owned());
        }
        names
    }

    /// What the machine going by `name` is said as: what it is called
    /// where that names it alone, else `name`, as of a machine the node
    /// lists no more.
    #[must_use]
    pub fn said<'n>(&'n self, name: &'n str) -> &'n str {
        self.said.get(name).map_or(name, String::as_str)
    }

    /// What the machine going by `name` is called, said so or not:
    /// none where its node calls it nothing but its whole name.
    #[must_use]
    pub fn goes_by(&self, name: &str) -> Option<&str> {
        let called = self.said.get(name).or_else(|| self.alike.get(name));
        called.map(String::as_str)
    }

    /// The name of the machine going by `name` that its row doesn't
    /// say and is still found by: its whole name where it is said as it
    /// is called, and what it is called where it is said whole since
    /// another is called alike.
    #[must_use]
    pub fn found_by<'n>(&'n self, name: &'n str) -> Option<&'n str> {
        if self.said.contains_key(name) {
            return Some(name);
        }
        self.alike.get(name).map(String::as_str)
    }

    /// What the machine going by `name` is called where it is said
    /// whole all the same, since another goes by that name too: what
    /// its page says of it, so a whole name where he knows a short one
    /// says why.
    #[must_use]
    pub fn shared(&self, name: &str) -> Option<&str> {
        self.alike.get(name).map(String::as_str)
    }

    /// What the machine going by `name` is called, where that is said
    /// in place of its whole name: what a record says as `called`
    /// beside its `machine`.
    #[must_use]
    pub fn other(&self, name: &str) -> Option<&str> {
        self.said.get(name).map(String::as_str)
    }
}

/// The answer that names the machine something happened on, in words
/// the shell says: new work started.
const NAMING: &str = "sprouted";

/// What each machine is said as, as the daemon last heard them called:
/// held for the answers made off its loop, which are given the moment
/// the node answers and wait on no making. It is held anew as a
/// telling of the machines moves a name (sources.rs), so an answer is
/// never behind the rows.
#[derive(Clone, Debug, Default)]
pub struct Held(Arc<Mutex<Called>>);

impl Held {
    /// Holds `called` as what every answer from now says.
    pub fn hold(&self, called: Called) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = called;
    }

    /// `answer` saying what the machine it names is `called`, beside
    /// its `machine`, where that machine is said as something else. The
    /// word is the daemon's alone: a `called` the node's answer came
    /// with is taken out, since nothing held it to what a row can say
    /// or to naming one machine. Any other answer is given back as it
    /// came.
    #[must_use]
    pub fn onto(&self, mut answer: Value) -> Value {
        let Some(named) = answer.get_mut(NAMING).and_then(Value::as_object_mut) else {
            return answer;
        };
        named.remove("called");
        let held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let machine = named.get("machine").and_then(Value::as_str);
        let called = machine.and_then(|name| held.other(name)).map(str::to_owned);
        if let Some(called) = called {
            named.insert("called".to_owned(), json!(called));
        }
        answer
    }

    /// The answer to new work as the shell is given it, having had
    /// `keep` keep the very same: what a shell that starts again is
    /// told of a start says its machine as the answer did.
    #[must_use]
    pub fn started(&self, answer: Value, keep: impl FnOnce(&Value)) -> Value {
        let answer = self.onto(answer);
        keep(&answer);
        answer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn machine(name: &str, called: &Value) -> Value {
        json!({"name": name, "declared": {"called": called}})
    }

    fn said(machines: &[Value], name: &str) -> String {
        Called::among(&machines.iter().collect::<Vec<_>>())
            .said(name)
            .to_owned()
    }

    #[test]
    fn a_machine_is_said_as_its_node_calls_it_and_by_its_whole_name_where_it_says_none() {
        let machines = [
            machine("provider-k4t2-1700000001", &json!("gull")),
            json!({"name": "harbour"}),
            json!({"name": "skiff", "declared": {"reach": ["internet"]}}),
        ];
        assert_eq!(said(&machines, "provider-k4t2-1700000001"), "gull");
        assert_eq!(said(&machines, "harbour"), "harbour");
        assert_eq!(said(&machines, "skiff"), "skiff");
        assert_eq!(
            said(&machines, "released-long-ago"),
            "released-long-ago",
            "a machine the node lists no more is said as it was named"
        );
        let listed: Vec<&Value> = machines.iter().collect();
        let called = Called::among(&listed);
        assert_eq!(
            [
                called.found_by("provider-k4t2-1700000001"),
                called.found_by("harbour")
            ],
            [Some("provider-k4t2-1700000001"), None],
            "only one said by another name is still found by its whole one"
        );
        assert_eq!(
            [
                called.goes_by("provider-k4t2-1700000001"),
                called.goes_by("harbour")
            ],
            [Some("gull"), None]
        );
    }

    #[test]
    fn two_machines_called_alike_each_say_their_whole_name() {
        let machines = [
            machine("provider-a-1", &json!("gull")),
            machine("provider-b-2", &json!("Gull")),
            machine("provider-c-3", &json!("heron")),
            json!({"name": "heron"}),
            machine("provider-d-4", &json!("tern")),
        ];
        let says = ["provider-a-1", "provider-b-2", "provider-c-3", "heron"];
        assert_eq!(
            says.map(|name| said(&machines, name)),
            says.map(str::to_owned),
            "one called as another is, in any case, or as another is named, says its whole name"
        );
        assert_eq!(
            said(&machines, "provider-d-4"),
            "tern",
            "and one called as no other is keeps its short name beside them"
        );
        let listed: Vec<&Value> = machines.iter().collect();
        let called = Called::among(&listed);
        assert_eq!(
            ["provider-a-1", "provider-b-2", "provider-c-3", "heron"]
                .map(|name| (called.found_by(name), called.goes_by(name))),
            [
                (Some("gull"), Some("gull")),
                (Some("Gull"), Some("Gull")),
                (Some("heron"), Some("heron")),
                (None, None)
            ],
            "one said whole since another is called alike is still found by what it is called"
        );
        // Tern beside tern is one claim, so its own name takes nothing
        // from it; were it two, it would say tern in place of Tern.
        let own = [
            machine("tern", &json!("Tern")),
            machine("skiff", &json!("skiff")),
        ];
        let listed: Vec<&Value> = own.iter().collect();
        let called = Called::among(&listed);
        assert_eq!(
            [called.said("tern"), called.said("skiff")],
            ["Tern", "skiff"],
            "its own whole name is no other's"
        );
        assert_eq!(
            [called.found_by("tern"), called.found_by("skiff")],
            [Some("tern"), None],
            "and one called exactly its whole name has no second name to be found by"
        );
    }

    // The shell said «started on» and where an act went by the whole
    // name of a machine every row says by its short one.
    #[test]
    fn an_answer_naming_a_machine_says_what_it_is_called_only_where_that_is_another_name() {
        let machines = [
            machine("provider-k4t2-1700000001", &json!("gull")),
            machine("heron", &Value::Null),
        ];
        let held = Held::default();
        let started = json!({"sprouted": {"machine": "provider-k4t2-1700000001", "held": "h-1"}});
        assert_eq!(
            held.onto(started.clone()),
            started,
            "before any machine is read an answer is given as it came"
        );
        held.hold(Called::among(&machines.iter().collect::<Vec<_>>()));
        assert_eq!(
            held.onto(started.clone())["sprouted"],
            json!({"machine": "provider-k4t2-1700000001", "held": "h-1", "called": "gull"}),
            "work started keeps the whole name and says the short one beside it"
        );
        let whole = [
            json!({"sprouted": {"machine": "heron"}}),
            json!({"sprouted": {"machine": "wren"}}),
            json!({"steered": {"machine": "provider-k4t2-1700000001"}}),
            json!({"error": {"code": "refused", "message": "no"}}),
            json!({"kept": "TIDE01"}),
        ];
        assert_eq!(
            whole.clone().map(|answer| held.onto(answer)),
            whole,
            "a machine said whole, one the node lists no more, an answer no line of the \
             shell's is worded from and one naming no machine are given as they came"
        );
        let nodes = [
            json!({"sprouted": {"machine": "heron", "called": "gull"}}),
            json!({"sprouted": {"machine": "provider-k4t2-1700000001", "called": "{quest}"}}),
        ];
        assert_eq!(
            nodes.map(|answer| held.onto(answer)["sprouted"]["called"].clone()),
            [Value::Null, json!("gull")],
            "what a node's answer calls a machine is never passed on: the word is the \
             daemon's, held to what a row can say"
        );
        // The start kept for a shell that starts again says it too.
        let mut kept = crate::starts::Starts::default();
        kept.begun("t-1", 7);
        let answer = held.started(started, |answer| kept.ended("t-1", answer));
        assert_eq!(
            (
                answer["sprouted"]["called"].clone(),
                kept.records()[0]["start"]["ended"]["sprouted"]["called"].clone(),
            ),
            (json!("gull"), json!("gull")),
            "the answer and the start kept of it say the machine alike"
        );
    }

    #[test]
    fn a_name_that_is_no_name_a_person_can_say_is_passed_over() {
        let long = "g".repeat(LONGEST + 1);
        for unsaid in [
            json!(""),
            json!("  "),
            json!("two\nlines"),
            json!("two\u{2028}lines"),
            json!("heron\u{200b}"),
            json!("\u{202e}noreh"),
            json!("{by}"),
            json!(long),
            json!(7),
            Value::Null,
        ] {
            let machines = [machine("provider-a-1", &unsaid)];
            assert_eq!(said(&machines, "provider-a-1"), "provider-a-1", "{unsaid}");
        }
        let kept = [machine("provider-a-1", &json!(" gull "))];
        assert_eq!(
            said(&kept, "provider-a-1"),
            "gull",
            "without the space around it"
        );
        let longest = "\u{e9}".repeat(LONGEST);
        let kept = [machine("provider-a-1", &json!(longest))];
        assert_eq!(
            said(&kept, "provider-a-1"),
            longest,
            "one of the most letters a name holds, whatever each takes to write"
        );
        let unnamed = [json!({"declared": {"called": "gull"}})];
        assert_eq!(
            said(&unnamed, ""),
            "",
            "a record that says no name lends what it is called to no machine unknown"
        );
    }

    /// The contract's realm, where tern's node calls it petrel, made
    /// into `place` and the records `keys` name.
    fn made(place: &str, keys: &[&str]) -> std::collections::BTreeMap<String, Value> {
        crate::contract::made(place, keys)
    }

    #[test]
    fn a_cells_page_says_its_machine_as_called_and_leads_to_it_by_its_whole_name() {
        let page = made("cell/KELP01", &[]);
        let machine = &page["row:cell/KELP01:machine"]["row"];
        assert_eq!(
            (&machine["side"][0]["said"], &machine["thing"]),
            (&json!("petrel"), &json!("machine:tern")),
            "said as its node calls it; the thing it is keeps its whole name"
        );
        assert_eq!(
            machine["acts"][0]["to"], "machine/tern",
            "and the door is to the place its whole name keys"
        );
    }

    #[test]
    fn a_machines_page_is_headed_as_called_and_keeps_its_whole_name_as_a_fact() {
        const DRAWN: &str = "drawer:machine:tern";
        let page = made("machine/tern", &[DRAWN]);
        assert_eq!(
            page["head:machine/tern"]["head"]["name"], "petrel",
            "the page is headed by what its node calls it"
        );
        assert_eq!(
            page["row:machine/tern:name"]["row"]["side"][0]["said"], "tern",
            "its Name, which is copied to reach it, stays whole"
        );
        let drawer = &page[DRAWN]["drawer"];
        let name = drawer["nerd"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|fact| fact["name"] == "Name");
        assert_eq!(
            (&drawer["title"], name.map(|fact| &fact["said"])),
            (&json!("petrel"), Some(&json!("tern"))),
            "its drawer is titled as called and holds the whole name as a fact"
        );
    }

    #[test]
    fn two_of_the_realms_machines_called_alike_are_rows_by_their_whole_names() {
        let alike = crate::contract::inputs_but(|realm| {
            realm["machine"]["heron"]["declared"]["called"] = json!("gull");
            realm["machine"]["osprey"]["declared"]["called"] = json!("gull");
        });
        let machines = crate::contract::made_of(&alike, "machines", &[]);
        let row = |name: &str| &machines[&format!("row:machines:machine:{name}")]["row"];
        assert_eq!(
            ["heron", "osprey", "tern"].map(|name| &row(name)["name"]),
            [&json!("heron"), &json!("osprey"), &json!("petrel")],
            "no two rows read alike: each of the two says its whole name, and one \
             called as no other is keeps its short one"
        );
        assert_eq!(
            ["heron", "osprey", "tern", "harbour"].map(|name| row(name).get("keywords")),
            [
                Some(&json!("gull")),
                Some(&json!("gull")),
                Some(&json!("tern")),
                None
            ],
            "each is still found by the name its row doesn't say, and one with no \
             second name needs no second word"
        );
    }

    // A whole name where he knows a short one read as a fault until its
    // page said why.
    #[test]
    fn a_machine_said_whole_since_another_goes_by_its_name_says_so() {
        let alike = crate::contract::inputs_but(|realm| {
            realm["machine"]["heron"]["declared"]["called"] = json!("gull");
            realm["machine"]["osprey"]["declared"]["called"] = json!("Gull");
        });
        let told = |name: &str| {
            let (place, drawn) = (format!("machine/{name}"), format!("drawer:machine:{name}"));
            let page = crate::contract::made_of(&alike, &place, &[&drawn]);
            let row = page.get(&format!("row:{place}:called"));
            let row =
                row.map(|record| (record["row"]["side"].clone(), record["row"]["acts"].clone()));
            let drawer = &page[&drawn]["drawer"];
            let folded = drawer["nerd"].as_array().into_iter().flatten();
            let folded = folded.filter(|fact| fact["name"] == "Called").count();
            (
                row,
                drawer["title"].clone(),
                drawer["facts"][0].clone(),
                folded,
            )
        };
        let why = "another goes by it too";
        assert_eq!(
            told("heron"),
            (
                Some((
                    json!([{"said": "gull"}, {"said": why}]),
                    json!([{"key": "verb:copy", "copy": "gull"}])
                )),
                json!("heron"),
                json!({"name": "Called", "said": format!("gull \u{b7} {why}")}),
                0
            ),
            "its page says what it is called and why that isn't said, Return copying \
             the name alone, and its drawer says it first, not folded with what names it"
        );
        assert_eq!(
            told("osprey").0.map(|(side, _)| side),
            Some(json!([{"said": "Gull"}, {"said": why}])),
            "and so does the other, as its own node calls it"
        );
        let (row, title, first, _) = told("tern");
        assert_eq!(
            (row, title, first["name"] == "Called"),
            (None, json!("petrel"), false),
            "a machine said as it is called has nothing to explain"
        );
    }
}
