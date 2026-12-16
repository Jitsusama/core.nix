//! The cases of who started a cell as its page says it (`started_by.rs`,
//! read by `cell_page.rs`), in a file of their own beside the page's
//! other cases: the cell the node's book names, him, the cell the node
//! read asking, the orchestrator a presence claims, and nobody.

use serde_json::{Value, json};

use crate::contract;

#[test]
fn who_started_a_cell_is_the_cell_its_record_names_else_him_else_its_orchestrator() {
    let by = |address: &str| {
        let page = contract::made(&format!("cell/{address}"), &[]);
        page[&format!("row:cell/{address}:started-by")]["row"]["side"][0]["said"].clone()
    };
    assert_eq!(
        (by("TIDE01"), by("REEF02"), by("CHAN01")),
        (json!("you"), json!("Tide Tables"), json!("\u{2026}")),
        "him where the node read him asking; else the cell its presence says orchestrates it; \
         else unread"
    );
    let inputs = contract::inputs_but(|realm| {
        realm["session"]["s-reef02"]["started_by"] = json!("reef02");
        realm["session"]["s-nets01"]["presence"]["orchestratedBy"] = json!("nets01");
        for (session, started, leads) in [
            ("s-lamp02", "joel", "TIDE01"),
            ("s-chan01", "not an address", "TIDE01"),
            ("s-kelp01", "", "TIDE01"),
            ("s-reef01", "", "TIDE01"),
            ("s-hlog01", "", "Joel"),
            ("s-dory01", "", "you"),
            ("s-oldc01", "", "person"),
            ("s-lamp01", "", "TIDE01"),
        ] {
            realm["session"][session]["started_by"] = json!(started);
            realm["session"][session]["presence"]["orchestratedBy"] = json!(leads);
        }
        realm["session"]["s-lamp01"]["asked_by"] = json!("person");
        realm["session"]["s-reef01"]["made_by"] = json!("person");
        realm["session"]["s-void01"]["asked_by"] = json!({"cell": "REEF02"});
        realm["session"]["s-void01"]["presence"]["orchestratedBy"] = json!("TIDE01");
    });
    let by = |address: &str| {
        let page = contract::made_of(&inputs, &format!("cell/{address}"), &[]);
        page[&format!("row:cell/{address}:started-by")]["row"]["side"][0]["said"].clone()
    };
    assert_eq!(
        (by("REEF02"), by("NETS01")),
        (json!("Tide Tables"), json!("\u{2026}")),
        "no cell starts itself: its own address is passed over, in any case"
    );
    assert_eq!(
        (by("LAMP02"), by("CHAN01"), by("REEF01"), by("HLOG01")),
        (
            json!("JOEL"),
            json!("\u{2026}"),
            json!("Tide Tables"),
            json!("\u{2026}")
        ),
        "the record's starter names a cell and reads as him in no spelling; a word of the \
         book's of no address's shape names nobody, its orchestrator not standing in; one \
         whose maker alone says the person falls to its orchestrator; and a presence, the \
         session's own writing, can't say he started it"
    );
    assert_eq!(
        by("KELP01"),
        json!("\u{2026}"),
        "a cell the node's carries say arrived elsewhere, of whose starter the node says \
         nothing, is started by nobody said: the orchestrator it claims may only have carried it"
    );
    let mut unread = contract::inputs();
    unread.answered.carries = false;
    let page = contract::made_of(&unread, "cell/REEF02", &[]);
    assert_eq!(
        page["row:cell/REEF02:started-by"]["row"]["side"][0]["said"],
        json!("\u{2026}"),
        "with the node's carries unread no cell can be said to have stayed where it began, \
         so one the node names no starter of is started by nobody said until they are read"
    );
    assert_eq!(
        (by("DORY01"), by("OLDC01"), by("LAMP01"), by("VOID01")),
        (
            json!("YOU"),
            json!("\u{2026}"),
            json!("you"),
            json!("Reef Survey")
        ),
        "an address no cell goes by is said in capitals, never as the word for him; a \
         presence saying person names nobody; and the node's reading, of him or of a cell, \
         stands over what the presence names"
    );
}

/// What Tide Tables' page says started it, its record first changed.
fn tide_started_by(change: &dyn Fn(&mut Value)) -> Value {
    let inputs = contract::inputs_but(|realm| change(&mut realm["session"]["s-tide01"]));
    let page = contract::made_of(&inputs, "cell/TIDE01", &[]);
    page["row:cell/TIDE01:started-by"]["row"]["side"][0]["said"].clone()
}

/// The same with the node reading `asker` as who asked and its presence
/// claiming Keep the Lamp Lit as its orchestrator, so what an asker or
/// a starter falls to shows.
fn tide_asked_by(asker: &Value, more: &dyn Fn(&mut Value)) -> Value {
    tide_started_by(&|one| {
        one["asked_by"] = asker.clone();
        one["presence"]["orchestratedBy"] = json!("LAMP01");
        more(one);
    })
}

#[test]
fn a_cell_the_node_read_asking_is_named_and_one_that_cant_be_names_nobody() {
    let tide = tide_started_by;
    let asked = |asker: Value, more: &dyn Fn(&mut Value)| tide_asked_by(&asker, more);
    let as_is = |_: &mut Value| {};
    assert_eq!(
        (
            tide(&|one| one["started_by"] = json!("REEF02")),
            asked(json!({"cell": "KELP01"}), &|one| one["started_by"] =
                json!("REEF02")),
            asked(json!({"cell": "KELP01"}), &as_is),
            asked(json!({"cell": "kelp01"}), &as_is),
        ),
        (
            json!("Reef Survey"),
            json!("Reef Survey"),
            json!("Kelp Count"),
            json!("Kelp Count")
        ),
        "a cell the book names is said over him, and over another cell the node read \
         asking; and the cell the node read asking is said over the orchestrator the \
         presence claims, in whatever case the node wrote its address"
    );
    let unnamed = [
        json!({"cell": "A".repeat(33)}),
        json!({"cell": "REEF02", "machine": "kestrel"}),
        json!({"cell": 7}),
        json!("Person"),
        json!(["cell", "REEF02"]),
    ];
    for asker in unnamed {
        assert_eq!(
            asked(asker.clone(), &as_is),
            json!("\u{2026}"),
            "an asker the node said that the page can name nobody from ({asker}), one past \
             the node's own length or of a shape or spelling a later node writes, names \
             nobody: the presence's orchestrator doesn't stand in for the node's word"
        );
    }
    assert_eq!(
        (
            asked(json!({"cell": "tide01"}), &as_is),
            asked(Value::Null, &as_is),
        ),
        (json!("Keep the Lamp Lit"), json!("Keep the Lamp Lit")),
        "the cell itself asking is none, as sessions of one quest share an address; that \
         and no asker at all, of a cell never carried, fall to the orchestrator the \
         presence names"
    );
}

#[test]
fn a_starter_the_book_says_names_its_cell_or_nobody_and_one_unsaid_is_none() {
    let booked =
        |book: &Value, asker: Value| tide_asked_by(&asker, &|one| one["started_by"] = book.clone());
    let unbooked = [
        json!("A".repeat(33)),
        json!({"address": "A".repeat(33)}),
        json!({"cell": "REEF02"}),
        json!({"address": 7}),
        json!({"address": null}),
        json!({}),
        json!(7),
    ];
    for book in unbooked {
        assert_eq!(
            (
                booked(&book, Value::Null),
                booked(&book, json!({"cell": "tide01"})),
                booked(&book, json!({"cell": "KELP01"})),
                booked(&book, json!("person"))
            ),
            (
                json!("\u{2026}"),
                json!("\u{2026}"),
                json!("Kelp Count"),
                json!("you")
            ),
            "a starter the book holds that the page can name nobody from ({book}) names \
             nobody, the presence's orchestrator not standing in for it, whether the node \
             read nobody asking or the cell itself; what the node read of who asked, a cell \
             or him, is the node's word and is still said"
        );
    }
    let unsaid = [
        Value::Null,
        json!(""),
        json!({"address": ""}),
        json!("tide01"),
    ];
    for book in unsaid {
        assert_eq!(
            booked(&book, Value::Null),
            json!("Keep the Lamp Lit"),
            "a starter the book leaves out, says as empty or says as the cell itself ({book}) \
             is none said, so the orchestrator the presence names is said"
        );
    }
    assert_eq!(
        (
            booked(&json!({"address": "REEF02"}), Value::Null),
            booked(&json!({"address": "reef02"}), json!("person")),
            booked(&json!("abcdefghijklm"), json!({"cell": "KELP01"})),
        ),
        (
            json!("Reef Survey"),
            json!("Reef Survey"),
            json!("ABCDEFGHIJKLM")
        ),
        "a starter the book writes as a record holding its address names its cell as a bare \
         address does, in whatever case, and over him; and one past twelve letters, within \
         the node's thirty-two, is said whole in capitals, over a cell read asking"
    );
}

#[test]
fn listing_an_address_among_its_own_un_says_nobody_and_names_nobody() {
    // Tide Tables lists `listed` after its own address and claims Keep
    // the Lamp Lit as its orchestrator; a cell that needs him, so found
    // ahead of Tide Tables by an address both only list, lists it too.
    let by = |listed: &'static str, change: &dyn Fn(&mut Value)| {
        let inputs = contract::inputs_but(|realm| {
            let lists = |own: &str| json!([own, listed]);
            realm["session"]["s-reef01"]["presence"]["addresses"] = lists("REEF01");
            let tide = &mut realm["session"]["s-tide01"];
            tide["presence"]["addresses"] = lists("TIDE01");
            tide["presence"]["orchestratedBy"] = json!("LAMP01");
            tide["asked_by"] = Value::Null;
            change(tide);
        });
        let page = contract::made_of(&inputs, "cell/TIDE01", &[]);
        page["row:cell/TIDE01:started-by"]["row"]["side"][0]["said"].clone()
    };
    assert_eq!(
        (
            by("REEF02", &|one| one["asked_by"] = json!({"cell": "REEF02"})),
            by("REEF02", &|one| one["started_by"] = json!("REEF02")),
        ),
        (json!("Reef Survey"), json!("Reef Survey")),
        "a session can't un-say the cell that asked for it or the one its book names by \
         listing that address after its own"
    );
    assert_eq!(
        (
            by("OLDT01", &|one| one["asked_by"] = json!({"cell": "OLDT01"})),
            by("OLDT01", &|one| one["started_by"] = json!("OLDT01")),
        ),
        (json!("OLDT01"), json!("OLDT01")),
        "a starter no cell goes by is said as its address though sessions list it: neither \
         the lister's claimed orchestrator nor another that lists it stands in"
    );
}
