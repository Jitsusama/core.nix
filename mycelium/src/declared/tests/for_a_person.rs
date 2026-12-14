//! What a machine says for a person to read: what an hour of work
//! there costs and what it is called, each read by itself and left
//! out alone where its shape isn't read, the log told why once.

use serde_json::json;

use super::super::Declared;

/// What a machine declares that says `more` beside the little every
/// machine must say, as read and then said again.
fn said_again(more: &serde_json::Value) -> serde_json::Value {
    let mut said = json!({
        "reach": ["internet"], "outlives": [], "costs_money": true, "taints": [],
    });
    let extra = more.as_object().expect("a map of what more it says");
    (said.as_object_mut().expect("a map")).extend(extra.clone());
    let declared: Declared = serde_json::from_value(said).expect("it reads");
    serde_json::to_value(declared).expect("it is said again")
}

// A machine says what an hour of work there costs, in an offer's own
// words, and a name a person can say for it, and both are read and
// said on as they were.
#[test]
fn a_machine_declares_what_an_hour_costs_and_what_it_is_called() {
    let costs = json!({"hourly": "0.47", "currency": "USD"});
    let said = said_again(&json!({"costs": costs, "called": "the person's laptop"}));

    assert_eq!(said["costs"], costs, "its costs are read as an offer's are");
    assert_eq!(
        said["called"], "the person's laptop",
        "and its name as said"
    );
}

// Each shape of the two that isn't read is left out by itself: the
// other is read, and so is all else the machine declares. The log is
// told why, once however often the shape is read.
#[test]
fn a_cost_or_a_name_in_no_shape_that_is_read_is_left_out_alone_and_said_once() {
    let costs = json!({"hourly": "0.47", "currency": "USD"});
    let long = "n".repeat(65);
    let unread = [
        ("called", json!(7), "it is no text"),
        (
            "called",
            json!("  "),
            "it is empty or longer than 64 characters",
        ),
        (
            "called",
            json!(long),
            "it is empty or longer than 64 characters",
        ),
        ("called", json!("two\nlines"), "more than a line"),
        (
            "called",
            json!("turned\u{202e}"),
            "a character that isn't drawn",
        ),
        ("costs", json!("0.47 USD"), "`hourly` and `currency` alone"),
        (
            "costs",
            json!({"hourly": "0.47"}),
            "`hourly` and `currency` alone",
        ),
        (
            "costs",
            json!({"hourly": "half", "currency": "USD"}),
            "a decimal written out",
        ),
        (
            "costs",
            json!({"hourly": "0.47", "currency": "dollars"}),
            "a three-letter code",
        ),
    ];
    for (field, shape, why) in unread {
        let mut more = json!({"costs": costs, "called": "skiff", "cores": 4});
        more[field] = shape.clone();
        let other = if field == "costs" { "called" } else { "costs" };
        let kept = more[other].clone();

        let said = [said_again(&more), said_again(&more)];

        for said in said {
            assert!(said.get(field).is_none(), "{shape} is no {field}: {said}");
            assert_eq!(said[other], kept, "its {other} is still read");
            assert_eq!(said["cores"], 4, "and so is all else it declares");
            assert_eq!(said["reach"], json!(["internet"]), "its reach among it");
        }
        let told = crate::lines::said_holding(&format!("a machine's `{field}` is left out"));
        let told: Vec<_> = told.iter().filter(|line| line.contains(why)).collect();
        assert_eq!(told.len(), 1, "{shape} is told once, with why: {told:?}");
    }
    let told = crate::lines::said_holding("a machine's `called` is left out");
    assert!(
        told.iter().any(|line| line.ends_with(
            "a machine's `called` is left out of what it declares, and the rest still read, \
             since it is no text"
        )),
        "the line is said whole, naming the field and why: {told:?}"
    );
}

// A name of sixty-four characters is one, counted as a person reads
// them and not as bytes.
#[test]
fn a_name_of_sixty_four_characters_is_read_however_many_bytes_it_is() {
    let longest = "é".repeat(64);

    let said = said_again(&json!({"called": longest}));

    assert_eq!(said["called"], json!(longest), "sixty-four are read");
}
