//! The start a session carried at rest lands parked by, on the machine
//! it was carried to, and the reading of one word for word.
//!
//! A carry software orders of a session at rest starts no pi where it
//! lands: its start's program is `pi-carry arrive` alone, which lays
//! the session, names the hold's next start and parks the hold. So
//! its script ends where a waking arrival's goes on to pi, and says
//! `--parked`. It says who ordered the carry and why as an ordered
//! arrival does, each a word of the start and never part of the
//! script, so every judging of an ordered arrival reads it the same.

use super::super::{
    Arrives, BY_THE_PERSON, Done, Ordered, OrderedArrival, PI_CARRY, ordered_arrival,
    sessions_why_holds,
};
use super::{arrival_name, arriving};
use crate::wire::Start;

/// The script a parked arrival's start runs, whole: `pi-carry arrive`
/// in the shell's own place, so the hold's program ends as it does,
/// told the hypha, the machine left and the session as a waking
/// arrival tells them, then who ordered the carry and why, each
/// joined to its flag so a reason opening with a dash isn't read as
/// an option, and that it lands parked. One constant, so the builder
/// and the reader can't differ by a letter.
const SCRIPT: &str =
    r#"exec pi-carry arrive "$1" --from "$2" --session "$3" --by="$4" --why="$5" --parked"#;

/// Whether `by` and `why` may ride a parked arrival as who ordered
/// its carry and why: each said, and within what a session's own
/// arrival may say as its reason ([`sessions_why_holds`]), since
/// both go to what runs; and `by` never the person, whose carry
/// lands awake.
fn rides(by: &str, why: &str) -> bool {
    let said = |word: &str| !word.is_empty() && sessions_why_holds(word);
    said(by) && said(why) && !by.eq_ignore_ascii_case(BY_THE_PERSON)
}

/// The start that lands `one` parked on `to`, carried from `from` by
/// the order `ordered`: what [`arriving`] says of an ordered
/// arrival's start, but for its command, which runs `pi-carry
/// arrive` alone ([`SCRIPT`]) and tells pi nothing first, and the
/// name it is asked under, its own, so it joins no waking arrival
/// of the same session. None where the shape can't say it: the
/// hypha's own trees, which no pi starts for either way, or an
/// order whose who or why wouldn't be read back ([`parked_arrival`]),
/// the person's among them; its caller asks the waking arrival.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the node a session leaves asks it")
)]
pub(crate) fn parked_arriving(
    quest: &str,
    from: &str,
    to: &str,
    one: &Done,
    ordered: &Ordered,
) -> Option<Start> {
    if one.session == quest || !rides(&ordered.by, &ordered.why) {
        return None;
    }
    let mut start = arriving(quest, from, to, one, Some(ordered));
    start.command = [
        "sh",
        "-c",
        SCRIPT,
        PI_CARRY,
        quest,
        from,
        &one.session,
        &ordered.by,
        &ordered.why,
    ]
    .map(str::to_owned)
    .to_vec();
    start.once = Some(arrival_name(quest, to, one, true));
    Some(start)
}

/// The parked arrival `command` starts, where it is word for word
/// what [`parked_arriving`] gives a start and nothing more, so no
/// other work hides behind one, with who it says ordered it and why;
/// or none, as for a shape that says neither, says either out of
/// bounds ([`rides`]) or names the hypha's own trees. Its words
/// prove nothing of who ordered it: its caller holds them to the
/// carry it kept, as it holds an ordered arrival's.
pub(crate) fn parked_arrival(command: &[String]) -> Option<OrderedArrival<'_>> {
    let [sh, c, script, name, quest, from, session, by, why] = command else {
        return None;
    };
    let exact = sh == "sh"
        && c == "-c"
        && script == SCRIPT
        && name == PI_CARRY
        && session != quest
        && rides(by, why);
    exact.then_some(OrderedArrival {
        arrives: Arrives {
            quest,
            from,
            session,
        },
        by,
        why,
    })
}

/// The arrival a carry was ordered for that `command` starts, waking
/// ([`ordered_arrival`]) or parked ([`parked_arrival`]), read word
/// for word either way; or none.
pub(crate) fn arrives_ordered(command: &[String]) -> Option<OrderedArrival<'_>> {
    ordered_arrival(command).or_else(|| parked_arrival(command))
}

/// Whether `script` opens as a parked arrival's does: `pi-carry
/// arrive` in the shell's own place.
pub(in crate::carry) fn opens(script: &str) -> bool {
    script.starts_with("exec pi-carry arrive ")
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use serde_json::json;

    use super::super::super::{
        Arrives, BY_THE_PERSON, Done, Ordered, OrderedArrival, SiblingArrival, arrives, arriving,
        lays, opens_as_an_arrival, ordered_arrival, sessions_own_arrival, sibling_arrival,
        told_by_its_maker, unordered_arrival,
    };
    use super::{arrives_ordered, parked_arrival, parked_arriving};
    use crate::placement::Need;
    use crate::wire::Start;

    const QUEST: &str = "QEST-20261112-HARBOR";

    /// The session `id` as a carry's done file names it.
    fn done(id: &str) -> Done {
        Done {
            session: id.to_owned(),
            started_before: None,
        }
    }

    /// An order of `by`'s, for the reason `why`.
    fn ordered(by: &str, why: &str) -> Ordered {
        Ordered {
            by: by.to_owned(),
            why: why.to_owned(),
        }
    }

    /// The start that lands `s1` of [`QUEST`] parked on skiff from
    /// tern, ordered by the cell 7WRKR1 since tern is short of memory.
    fn landing() -> Start {
        let by = ordered("7WRKR1", "tern is short of memory");
        parked_arriving(QUEST, "tern", "skiff", &done("s1"), &by)
            .expect("an order of a cell's, with its reason, rides a parked arrival")
    }

    /// `words` as a command.
    fn command(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| (*word).to_owned()).collect()
    }

    /// What a test does to a command so it lacks one thing, or says
    /// one thing more.
    type Altered = fn(&mut Vec<String>);

    // The shape is a word on the wire between two nodes, so its words
    // are said here once more, letter for letter: the shell runs
    // `pi-carry arrive` in its own place and nothing after it, and
    // who ordered the carry and why are words of the start that the
    // script only names.
    #[test]
    fn a_parked_arrival_runs_pi_carry_alone_and_says_who_ordered_it_and_why() {
        let start = landing();
        let script =
            r#"exec pi-carry arrive "$1" --from "$2" --session "$3" --by="$4" --why="$5" --parked"#;
        assert_eq!(
            start.command,
            command(&[
                "sh",
                "-c",
                script,
                "pi-carry",
                QUEST,
                "tern",
                "s1",
                "7WRKR1",
                "tern is short of memory",
            ]),
            "the start's words, each where the script names it"
        );
        assert_eq!(
            parked_arrival(&start.command),
            Some(OrderedArrival {
                arrives: Arrives {
                    quest: QUEST,
                    from: "tern",
                    session: "s1",
                },
                by: "7WRKR1",
                why: "tern is short of memory",
            }),
            "read back, it says the arrival, who ordered it and why"
        );
        let node = ordered("node@tern", "tern is being emptied");
        let eased = parked_arriving(QUEST, "tern", "skiff", &done("s1"), &node)
            .expect("a carry the machine's own node ordered rides one too");
        let read = parked_arrival(&eased.command).map(|one| (one.by, one.why));
        assert_eq!(
            read,
            Some(("node@tern", "tern is being emptied")),
            "a node's name is read as a cell's is"
        );
    }

    // No more is said of this start than a waking arrival says of its
    // own, so the machine it lands on judges it by the same words.
    // Its name is its own: a parked start that was refused and the
    // waking arrival asked in its place never answer one another.
    #[test]
    fn a_parked_arrival_says_of_its_start_what_an_ordered_one_does_under_a_name_of_its_own() {
        let by = ordered("7WRKR1", "tern is short of memory");
        let parked = landing();
        let waking = arriving(QUEST, "tern", "skiff", &done("s1"), Some(&by));
        assert_eq!(
            parked.work.needs,
            [Need::Machine("skiff".to_owned())],
            "it needs the machine it lands on by name"
        );
        let name = parked.once.clone();
        assert!(
            name.as_deref().is_some_and(|name| !name.is_empty()) && name != waking.once,
            "asked under a name the waking arrival isn't: {name:?} and {:?}",
            waking.once
        );
        assert_eq!(landing().once, name, "asked twice, it is one start");
        let other = parked_arriving(QUEST, "tern", "skiff", &done("s2"), &by);
        assert_ne!(
            other.and_then(|other| other.once),
            name,
            "another session's is another start"
        );
        let mut same = parked;
        same.command.clone_from(&waking.command);
        same.once.clone_from(&waking.once);
        assert_eq!(
            same, waking,
            "its command and its name aside, it says what a waking arrival does"
        );
    }

    // Only a carry software
    // ordered lands parked, so a shape that says no orderer, or the
    // person, or a reason that is none, is no parked arrival, and
    // none is built for such an order. Nor is one a word longer, a
    // word shorter or reworded, so no other work hides behind it.
    #[test]
    fn a_shape_that_misses_who_or_why_or_says_a_word_more_is_no_parked_arrival() {
        let whole = landing().command;
        assert!(parked_arrival(&whole).is_some(), "the shape whole is one");
        let long = "y".repeat(1025);
        let cases: [(&str, Altered); 13] = [
            ("no reason", |words| words.truncate(8)),
            ("neither who nor why", |words| words.truncate(7)),
            ("a word more", |words| words.push("more".to_owned())),
            ("nobody", |words| words[7].clear()),
            ("the person", |words| words[7] = "person".to_owned()),
            ("the person, in capitals", |words| {
                words[7] = "PERSON".to_owned();
            }),
            ("an empty reason", |words| words[8].clear()),
            ("a reason past its most", |words| {
                words[8] = "y".repeat(1025);
            }),
            ("a who past its most", |words| words[7] = "y".repeat(1025)),
            ("a reason of two lines", |words| {
                words[8].push_str("\nand more");
            }),
            ("a who that ends a line", |words| words[7].push('\r')),
            ("a script that goes on", |words| {
                words[2].push_str("; true");
            }),
            ("the hypha's own trees", |words| {
                words[6] = QUEST.to_owned();
            }),
        ];
        for (what, lacking) in cases {
            let mut words = whole.clone();
            lacking(&mut words);
            assert_eq!(parked_arrival(&words), None, "{what}: {words:?}");
        }
        let by = ordered("7WRKR1", "tern is short of memory");
        let waking = arriving(QUEST, "tern", "skiff", &done("s1"), Some(&by));
        assert_eq!(
            parked_arrival(&waking.command),
            None,
            "a waking arrival is no parked one"
        );
        let unbuilt: [(&str, Ordered, &str); 6] = [
            ("the person's", Ordered::by_the_person(), "s1"),
            ("nobody's", ordered("", "tern is short of memory"), "s1"),
            ("for no reason", ordered("7WRKR1", ""), "s1"),
            ("for a reason past its most", ordered("7WRKR1", &long), "s1"),
            ("for a reason of two lines", ordered("7WRKR1", "a\nb"), "s1"),
            ("of the hypha's own trees", by, QUEST),
        ];
        assert_eq!(BY_THE_PERSON, "person", "the word the person's goes by");
        for (what, order, session) in unbuilt {
            let built = parked_arriving(QUEST, "tern", "skiff", &done(session), &order);
            assert_eq!(built, None, "an order {what} rides no parked arrival");
        }
    }

    // The readers of a waking arrival, word for word, read no parked
    // one, so `ordered_arrival` answers what it did; the reader a
    // hold's own session is found by reads it, and so does the one
    // reader each judging of an ordered arrival asks.
    #[test]
    fn a_parked_arrival_is_read_as_an_arrival_and_as_no_waking_one() {
        let parked = landing().command;
        let arrival = Arrives {
            quest: QUEST,
            from: "tern",
            session: "s1",
        };
        assert_eq!(
            arrives(&parked),
            Some(arrival),
            "it is a session's arrival, as a hold's command is read"
        );
        assert_eq!(ordered_arrival(&parked), None, "no ordered waking arrival");
        assert_eq!(unordered_arrival(&parked), None, "nor one nobody ordered");
        assert_eq!(lays(&parked), None, "and no arrival of a hypha's own trees");
        let read = arrives_ordered(&parked).map(|one| (one.arrives.session, one.by, one.why));
        assert_eq!(
            read,
            Some(("s1", "7WRKR1", "tern is short of memory")),
            "the reader of either reads it with who and why"
        );
        let by = ordered("7WRKR1", "tern is short of memory");
        let waking = arriving(QUEST, "tern", "skiff", &done("s1"), Some(&by)).command;
        assert_eq!(
            arrives_ordered(&waking),
            ordered_arrival(&waking),
            "and a waking ordered arrival as it was read"
        );
        assert!(arrives_ordered(&waking).is_some(), "which is one");
        let unordered = arriving(QUEST, "tern", "skiff", &done("s1"), None).command;
        assert_eq!(
            arrives_ordered(&unordered),
            None,
            "one nobody ordered is neither"
        );
    }

    /// The start [`landing`] gives, as tern's node sends it on to
    /// skiff: under a name of that node's own.
    fn siblings() -> Start {
        let mut start = landing();
        start.once = Some("tern-0123456789abcdef".to_owned());
        start
    }

    /// A carry of [`QUEST`] from tern to skiff ordered at eleven by
    /// `by` for `why`, as skiff keeps one the end that made it told.
    fn makers_line(by: &str, why: &str) -> serde_json::Value {
        json!({"at": "2026-12-05T11:30:00Z", "by": by, "why": why, "quest": QUEST,
               "from": "tern", "to": "skiff", "left": false, "maker": true})
    }

    /// Whose word lets `asked` start on skiff at noon, where kestrel
    /// told it `line`, or why none does.
    fn let_by(line: serde_json::Value, asked: &SiblingArrival<'_>) -> Result<String, String> {
        let now: jiff::Timestamp = "2026-12-05T12:00:00Z".parse().expect("a time");
        let told = BTreeMap::from([("kestrel".to_owned(), vec![line])]);
        told_by_its_maker(&told, asked, "skiff", now).map(str::to_owned)
    }

    // A sibling's end judges a
    // parked arrival as the ordered arrival it says it is, by who and
    // why, and none loosens: held to its maker's told carry by both
    // words, let as a session's own only by a cell's address or the
    // asking machine's node, and never as the person's.
    #[test]
    fn a_sibling_judges_a_parked_arrival_by_who_it_says_ordered_it_and_why() {
        let start = siblings();
        assert!(
            opens_as_an_arrival(&start.command),
            "it is weighed as an arrival, never as any other start"
        );
        let asked = sibling_arrival(&start, "tern", "skiff").expect("tern may ask it of skiff");
        assert_eq!(
            (asked.arrives.session, asked.ordered),
            ("s1", Some(("7WRKR1", "tern is short of memory"))),
            "it says who ordered it and why"
        );
        assert_eq!(
            sessions_own_arrival(&start, &asked),
            Ok("7WRKR1"),
            "as a session's own it is its cell's"
        );
        assert_eq!(
            let_by(makers_line("7WRKR1", "tern is short of memory"), &asked),
            Ok("kestrel".to_owned()),
            "its maker's told carry lets it by the same who and why"
        );
        for (by, why) in [
            ("person", "tern is short of memory"),
            ("7WRKR1", "another reason"),
            ("OTHER1", "tern is short of memory"),
        ] {
            let refused = let_by(makers_line(by, why), &asked);
            assert!(
                refused
                    .as_ref()
                    .is_err_and(|why| why.contains("wasn't ordered as this arrival says")),
                "a carry told by {by} for {why:?} lets none of it: {refused:?}"
            );
        }
        let from_wren = sibling_arrival(&start, "wren", "skiff").map(|asked| asked.ordered);
        assert_eq!(
            from_wren,
            Err("it names another machine than wren as the one its session left".to_owned()),
            "asked by another machine than it left"
        );
    }

    // And the other half of that term: a parked shape that says
    // neither who nor why is weighed as an arrival, so it never goes
    // whole to the node as a sibling's other starts do, and is
    // refused in the words a reworded arrival is, let neither as the
    // person's nor as a session's own.
    #[test]
    fn a_sibling_refuses_a_parked_arrival_that_says_neither_who_nor_why() {
        let whole = siblings();
        assert!(
            sibling_arrival(&whole, "tern", "skiff").is_ok(),
            "the shape whole is let"
        );
        let reworded = "its command isn't word for word a carried session's arrival";
        for words in [7, 8] {
            let mut bare = siblings();
            bare.command.truncate(words);
            assert!(
                opens_as_an_arrival(&bare.command),
                "of {words} words, it opens as an arrival"
            );
            let refused = sibling_arrival(&bare, "tern", "skiff").map(|asked| asked.ordered);
            assert_eq!(refused, Err(reworded.to_owned()), "of {words} words");
        }
        let mut persons = siblings();
        persons.command[7] = "person".to_owned();
        let refused = sibling_arrival(&persons, "tern", "skiff").map(|asked| asked.ordered);
        assert_eq!(
            refused,
            Err(reworded.to_owned()),
            "one that names the person is no parked arrival"
        );
    }
}
