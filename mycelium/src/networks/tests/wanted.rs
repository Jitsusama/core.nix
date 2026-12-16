//! What a receptor's cell says its node counted of it: how many units
//! cells want of its source, how many cells sense it and how often it
//! fed them, each said where its node said a count and never where a
//! receptor's own file would.

use super::*;

#[test]
fn a_receptor_of_a_said_source_is_a_cell_that_says_how_many_units_are_wanted_of_it() {
    let wanting = |source: &str, wanted: Value| {
        let mut record = receptor(source, "skiff", "quiet", 0);
        record["wanted"] = wanted;
        record
    };
    let receptors = [
        wanting("threads", json!(0)),
        wanting("changes", json!(3)),
        wanting("mail", json!(1)),
        wanting("slack", json!("many")),
        wanting("sensed", json!(0)),
    ];
    let mycelium = mycelium().sensing(&receptors);
    let wanted: Vec<(&str, Option<u64>)> = mycelium
        .cells
        .iter()
        .filter(|cell| cell.is == Is::Receptor)
        .map(|cell| (cell.name.as_str(), cell.wanted))
        .collect();
    assert_eq!(
        wanted,
        [
            ("threads@skiff", Some(0)),
            ("changes@skiff", Some(3)),
            ("mail@skiff", Some(1)),
            ("slack@skiff", None),
        ],
        "a receptor of changes or a said source is a cell as any, each saying its node's \
         count where that is a number; none is of the name the tray rests under"
    );
    let threads = mycelium.network("outside.threads").expect("its own");
    assert_eq!(
        (threads.shape, threads.title.as_deref()),
        (Shape::Outside, Some("threads")),
        "on its source's outside network, titled by its name"
    );
    let line = json!(
        mycelium
            .cell("threads@skiff")
            .expect("the threads' on skiff")
    );
    assert_eq!(line["wanted"], json!(0), "and its line says the count");
    let shown = cells(&mycelium, &look(), false, &[]);
    let said = |name: &str| {
        shown
            .lines()
            .find(|line| line.trim_start().starts_with(name))
            .map(|line| line.rsplit(" · ").next().unwrap_or_default().to_owned())
    };
    assert_eq!(
        [
            "threads@skiff",
            "changes@skiff",
            "mail@skiff",
            "slack@skiff"
        ]
        .map(said),
        [
            Some("wanted by no cell".to_owned()),
            Some("3 units wanted".to_owned()),
            Some("1 unit wanted".to_owned()),
            Some("0 today, 2 to you".to_owned()),
        ],
        "{shown}"
    );
}

#[test]
fn a_receptor_cell_says_how_many_cells_sense_its_source_and_how_often_it_fed_them() {
    let counted = |source: &str, sensed_by: Value, fed: Value| {
        let mut record = receptor(source, "skiff", "quiet", 0);
        record["wanted"] = json!(2);
        record["sensed_by"] = sensed_by;
        record["fed"] = fed;
        record
    };
    let receptors = [
        counted("threads", json!(0), json!({"hour": 0, "today": 0})),
        counted("changes", json!(3), json!({"hour": 4, "today": 9})),
        counted("mail", json!(1), json!({"hour": 0, "today": 1})),
        counted("slack", json!("many"), json!({"hour": -1, "today": 2})),
    ];
    let mycelium = mycelium().sensing(&receptors);
    let line = json!(
        mycelium
            .cell("changes@skiff")
            .expect("the changes' on skiff")
    );
    assert_eq!(
        (&line["sensed_by"], &line["fed"]),
        (&json!(3), &json!({"hour": 4, "today": 9})),
        "its line says both counts as its node said them"
    );
    let shown = cells(&mycelium, &look(), false, &[]);
    let said = |name: &str| {
        shown
            .lines()
            .find(|line| line.trim_start().starts_with(name))
            .map(|line| {
                line.split_once(" units wanted")
                    .map_or("", |(_, on)| on)
                    .to_owned()
            })
    };
    assert_eq!(
        [
            "threads@skiff",
            "changes@skiff",
            "mail@skiff",
            "slack@skiff"
        ]
        .map(said),
        [
            Some(" · sensed by no cell".to_owned()),
            Some(" · sensed by 3 cells, fed them 4 this hour, 9 today".to_owned()),
            Some(" · sensed by 1 cell, fed it 0 this hour, 1 today".to_owned()),
            Some(String::new()),
        ],
        "a count that is no number says nothing, nor does what is fed beside it\n{shown}"
    );
}
