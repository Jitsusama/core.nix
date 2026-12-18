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
//! one machine: a short name is said only where it names one.
//!
//! The shell words some lines of its own from a record of this daemon's
//! that names a machine: where a session elsewhere lives, where new
//! work started, where an act went. Each such record says `called`
//! beside its `machine` where the machine is said as something else, so
//! the shell says the same name the rows do and still matches by the
//! whole one. A record with no `called` names a machine said whole.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::{Value, json};

use crate::peered::Answers;

/// The longest a name a person can say is, as the node holds one.
const LONGEST: usize = 64;

/// What `machine`'s record says it is called, where that is a name of
/// the node's shape: one line, not empty, of `LONGEST` characters at
/// the most.
#[must_use]
pub fn of(machine: &Value) -> Option<&str> {
    let called = machine["declared"]["called"].as_str()?.trim();
    let fits = !called.is_empty() && called.chars().count() <= LONGEST;
    (fits && !called.chars().any(char::is_control)).then_some(called)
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

/// What each of the realm's machines is said as, by its whole name:
/// those said by another name alone. Each name is kept as its own
/// text, since a reading that borrows the records would hold whoever
/// keeps it to their one lifetime (realm.rs).
#[derive(Debug, Default)]
pub struct Called(HashMap<String, String>);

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
        let said = machines.iter().filter_map(|machine| {
            let called = of(machine)?;
            let alone = claims.get(&alike(called)) == Some(&1);
            alone.then(|| (name_of(machine).to_owned(), called.to_owned()))
        });
        Self(said.collect())
    }

    /// What the machine going by `name` is said as: what it is called
    /// where that names it alone, else `name`, as of a machine the node
    /// lists no more.
    #[must_use]
    pub fn said<'n>(&'n self, name: &'n str) -> &'n str {
        self.0.get(name).map_or(name, String::as_str)
    }

    /// The whole name of the machine going by `name`, where it is said
    /// as something else: what a row said by a short name is still
    /// found by.
    #[must_use]
    pub fn whole<'n>(&self, name: &'n str) -> Option<&'n str> {
        self.0.contains_key(name).then_some(name)
    }

    /// What the machine going by `name` is called, where that is said
    /// in place of its whole name: what a record says as `called`
    /// beside its `machine`.
    #[must_use]
    pub fn other(&self, name: &str) -> Option<&str> {
        self.0.get(name).map(String::as_str)
    }
}

/// The answers that name the machine something happened on: an act
/// steered, and new work started.
const NAMING: [&str; 2] = ["steered", "sprouted"];

/// What each machine is said as, as the daemon's loop last read them:
/// held for the answers made off that loop, which are given the moment
/// the node answers and wait on no making.
#[derive(Clone, Debug, Default)]
pub struct Held(Arc<Mutex<Called>>);

impl Held {
    /// Holds `called` as what every answer from now says.
    pub fn hold(&self, called: Called) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = called;
    }

    /// `answer` saying what the machine it names is `called`, beside
    /// its `machine`, where that machine is said as something else. Any
    /// other answer is given back as it came.
    #[must_use]
    pub fn onto(&self, mut answer: Value) -> Value {
        let held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        for naming in NAMING {
            let machine = answer[naming]["machine"].as_str();
            let called = machine.and_then(|name| held.other(name)).map(str::to_owned);
            if let Some(called) = called {
                answer[naming]["called"] = json!(called);
            }
        }
        answer
    }

    /// `answers` with each answer saying what its machine is called
    /// ([`Held::onto`]), as held when it is given.
    #[must_use]
    pub fn answering(&self, answers: Answers) -> Answers {
        let held = self.clone();
        Arc::new(move |said, pressed| answers(said, pressed).map(|answer| held.onto(answer)))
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
                called.whole("provider-k4t2-1700000001"),
                called.whole("harbour")
            ],
            [Some("provider-k4t2-1700000001"), None],
            "only one said by another name is still found by its whole one"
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
        let own = [machine("tern", &json!("tern"))];
        assert_eq!(
            said(&own, "tern"),
            "tern",
            "its own whole name is no other's"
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
        let steered = json!({"steered": {"machine": "provider-k4t2-1700000001"}});
        assert_eq!(
            (
                held.onto(started)["sprouted"].clone(),
                held.onto(steered)["steered"].clone(),
            ),
            (
                json!({"machine": "provider-k4t2-1700000001", "held": "h-1", "called": "gull"}),
                json!({"machine": "provider-k4t2-1700000001", "called": "gull"}),
            ),
            "work started and an act steered each keep the whole name and say the short \
             one beside it"
        );
        let whole = [
            json!({"steered": {"machine": "heron"}}),
            json!({"steered": {"machine": "wren"}}),
            json!({"error": {"code": "refused", "message": "no"}}),
            json!({"kept": "TIDE01"}),
        ];
        assert_eq!(
            whole.clone().map(|answer| held.onto(answer)),
            whole,
            "a machine said whole, one the node lists no more, and an answer naming none \
             are given as they came"
        );
        // Held as the rows are made, of what the inputs read then.
        let kept = Held::default();
        let (routes, served) = Default::default();
        crate::contract::inputs().routed((&routes, &kept), &served);
        assert_eq!(
            kept.onto(json!({"steered": {"machine": "tern"}}))["steered"]["called"],
            "petrel",
            "a making of the rows holds what the realm's machines are called"
        );
        let answers: Answers =
            Arc::new(|said, _| said["gives"].as_object().map(|_| said["gives"].clone()));
        let answering = held.answering(answers);
        let asked = json!({"gives": {"steered": {"machine": "provider-k4t2-1700000001"}}});
        assert_eq!(
            (
                answering(&asked, None).map(|answer| answer["steered"]["called"].clone()),
                answering(&json!({}), None),
            ),
            (Some(json!("gull")), None),
            "each answer of the daemon's own says it, and an ask that isn't its own is \
             still nobody's"
        );
    }

    #[test]
    fn a_name_that_is_no_name_a_person_can_say_is_passed_over() {
        let long = "g".repeat(LONGEST + 1);
        for unsaid in [
            json!(""),
            json!("  "),
            json!("two\nlines"),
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
            ["heron", "tern"].map(|name| row(name).get("keywords")),
            [None, Some(&json!("tern"))],
            "a row said by its whole name needs no second word to be found by"
        );
    }
}
