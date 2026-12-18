//! Cells that no word picks alone: two sessions each named as the
//! other's id ends, and cells named alike but for their case, which a
//! session that says its own address can make of any other. What is
//! said of them names each, says that no word picks one, and says who
//! is told. And sessions doubled on one hypha, which its title says
//! alike: a line that draws one says what it works on or who started
//! it, so the list tells them apart.

use super::*;
use crate::acts::TELLS;

// Two sessions each named as the other's id ends: every word either
// goes by is the other's too. No call asks for one, so the refusal
// says so and who is told, never the person by default.
#[test]
fn where_no_word_picks_any_of_several_no_call_is_named_and_who_is_told_is() {
    let mycelium = harbour_with(vec![
        ending_in("AAAA0001", 5, "bbbb0002"),
        ending_in("BBBB0002", 6, "aaaa0001"),
    ]);

    // Each is said in the order it was found: by its name, then by
    // the end of its id.
    for (asked, either) in [
        ("AAAA0001", "AAAA0001 or BBBB0002"),
        ("bbbb0002", "BBBB0002 or AAAA0001"),
    ] {
        assert_eq!(
            named(&mycelium, asked),
            Err(format!(
                "{asked} could be {either}, and no word picks one of them alone. It isn't yours \
                 to mend: a session that meets this tells its orchestrator, as a \
                 finding"
            )),
            "a word that asks for neither alone is said to"
        );
    }
}

/// The harbour with three more sessions named `names`, in that order,
/// each titled as it is named.
fn harbour_naming(names: [&str; 3]) -> Mycelium {
    let one = |(n, name): (u8, &&str)| session(name, 5 + n, name, "idle", &[]);
    harbour_with((0..).zip(&names).map(one).collect())
}

/// What is said of the twins of the cell of `mycelium` named `name`,
/// letter for letter, where `asked` found it.
fn twins_of(mycelium: &Mycelium, asked: &str, name: &str) -> Option<String> {
    let cell = (mycelium.cells.iter())
        .find(|each| each.name == name)
        .expect("a cell of that name");
    mycelium.case_twins(asked, cell)
}

// A session says its own address, so one may name itself as another
// is named but for its case, and each word that finds either finds
// both. Whichever is found, and by whichever word, the same is said:
// each of them, by the order of their letters and not the order they
// were read in, that no word picks one, and who is told.
#[test]
fn cells_named_alike_but_for_case_are_said_as_twins_whichever_was_found() {
    let mycelium = harbour_naming(["twin01", "Twin01", "TWIN01"]);

    for (asked, found) in [
        ("twin01", "twin01"),
        ("twin01", "TWIN01"),
        ("TWIN01", "Twin01"),
    ] {
        assert_eq!(
            twins_of(&mycelium, asked, found),
            Some(format!(
                "{asked} could be TWIN01, Twin01 or twin01, and no word picks one of them \
                 alone. It isn't yours to mend: {TELLS}"
            )),
            "what is said of {found}, found by {asked}"
        );
    }
}

// A session alone on its hypha is drawn by its title, whatever it
// says it works on and whoever started it.
#[test]
fn pin_that_a_session_alone_on_its_hypha_is_drawn_by_its_title() {
    let mut alone = session("LONE01", 1, "Deck", "idle", &[]);
    alone["quest"] = json!("QEST-20261112-DREDGE");
    alone["working_on"] = json!("Sound the bar at low water");
    alone["started_by"] = json!("LEAD01");
    let sessions = [on_quest(alone, "dredge", "Harbour Works")];
    let mycelium = Mycelium::of("work", &[], &sessions, &[]);

    let shown = cells(&mycelium, &look(), true, &[]);

    let line = shown.lines().find(|line| line.contains("LONE01"));
    let line = line.unwrap_or_else(|| panic!("its line:\n{shown}"));
    assert!(
        line.trim_end().ends_with("LONE01  Harbour Works"),
        "its title alone: {line}"
    );
    let told = json!(mycelium.cell("LONE01").expect("its cell"));
    assert_eq!(told.get("doubles"), None, "and it says no doubles: {told}");
}

// A cell is a twin only of one whose name is its own but for case. A
// name that holds another's, or is held by it, is another name, and a
// word that asks for either whole finds it alone.
#[test]
fn a_cell_no_other_is_named_as_but_for_case_has_no_twin() {
    let mycelium = harbour_naming(["twin01", "TWIN010", "WIN01"]);

    for name in ["twin01", "TWIN010", "WIN01"] {
        assert_eq!(
            twins_of(&mycelium, name, name),
            None,
            "{name} is named as no other cell is, whatever its case"
        );
    }
}
