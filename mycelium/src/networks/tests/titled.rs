//! What a network is called, which every network says: by what gave
//! it a title, else as most of its cells' quests are titled, else by
//! the repository most of them work in, else by its own name. Which
//! of them gave it, the one line of a title's length it is held to,
//! and that only a title something gave finds a network or is drawn
//! in a terminal.

use super::*;

/// What `network` of `mycelium` says under `field` on its line of
/// JSON, as a place reading the node's record of it does: null where
/// it leaves the field out.
pub(super) fn said(mycelium: &Mycelium, network: &str, field: &str) -> Value {
    let line = json!(mycelium.network(network).expect("the network"));
    line.get(field).cloned().unwrap_or_default()
}

/// A network's title and which gave it, as [`said`] reads them.
fn titled(mycelium: &Mycelium, network: &str) -> (Value, Value) {
    let title = said(mycelium, network, "title");
    (title, said(mycelium, network, "title_by"))
}

/// An idle session `address`, numbered `n`, its window titled `Deck`,
/// hearing the group `crew.deck`: on the quest titled `quest` and
/// working in `repo`, where it is given either.
fn crew(address: &str, n: u8, quest: Option<&str>, repo: Option<&str>) -> Value {
    let mut made = session(address, n, "Deck", "idle", &["crew.deck"]);
    if let Some(title) = quest {
        made = on_quest(made, title, title);
    }
    if let Some(repo) = repo {
        made["presence"]["repo"] = json!(repo);
    }
    made
}

/// What the group `crew.deck` is titled and by which, where `sessions`
/// are the realm's.
fn deck(sessions: &[Value]) -> (Value, Value) {
    titled(&Mycelium::of("work", &[], sessions, &[]), "crew.deck")
}

/// `record` cut of its id and saying it began at `since`, as a record
/// read for another lane does, so two can say they began together.
pub(super) fn begun_at(mut record: Value, since: Option<&str>) -> Value {
    record.as_object_mut().expect("a record").remove("id");
    record["since"] = json!(since);
    record
}

#[test]
fn a_title_something_gave_is_kept_and_said_as_given() {
    let harbour = mycelium().sensing(&[receptor("finch", "skiff", "reading", 3)]);
    let outside = harbour
        .networks
        .iter()
        .find(|each| each.shape == Shape::Outside)
        .expect("the source's network");
    for (network, title) in [
        ("orchestration.kelp01", "Kelp: Tides"),
        ("orchestration.harbor", "Harbour Ships"),
        ("quest.harbor", "Harbour Ships"),
        ("machines", "the realm's machines"),
        (outside.name.as_str(), "finch"),
    ] {
        assert_eq!(
            titled(&harbour, network),
            (json!(title), json!("given")),
            "{network} is titled as it was, and says something gave it"
        );
    }
    let shared = Mycelium::of(
        "work",
        &[],
        &[
            sharing("REEF01", 1, &json!([scratch("/home/reef/harbour")])),
            sharing("REEF02", 2, &json!([scratch("/home/kelp/harbour")])),
        ],
        &[],
    );
    assert_eq!(
        titled(&shared, HARBOUR),
        (json!("Harbour Ships"), json!("given")),
        "a folder's by what its cells say it is for"
    );
}

#[test]
fn a_repository_is_titled_by_the_name_its_group_was_made_from() {
    let in_repo = |address: &str, n: u8, repo: Option<&str>| {
        let mut cell = session(address, n, address, "idle", &["repo.skiff-rs", "repo.oars"]);
        cell["presence"] = json!({"repo": repo});
        cell
    };
    let mycelium = Mycelium::of(
        "work",
        &[],
        &[
            in_repo("REEF01", 1, None),
            in_repo("REEF02", 2, Some("Skiff.rs")),
            in_repo("REEF03", 3, Some("skiff.rs")),
        ],
        &[],
    );
    assert_eq!(
        titled(&mycelium, "repo.skiff-rs"),
        (json!("Skiff.rs"), json!("given")),
        "the first cell's name its group's spells gives its title"
    );
    assert_eq!(
        titled(&mycelium, "repo.oars"),
        (json!("Skiff.rs"), json!("repository")),
        "no cell's spells oars, so it is titled as any network nothing titles: by the \
         repository most of its cells work in, the longest standing's of two as common"
    );
    let tree = overview(&mycelium, &look(), false, false);
    assert!(
        tree.contains("Skiff.rs") && !tree.contains("skiff-rs"),
        "drawn by its name, without the group's spelling of it again:\n{tree}"
    );
    assert_eq!(
        (tree.matches("Skiff.rs").count(), tree.contains("oars")),
        (1, true),
        "and a title reckoned is drawn nowhere in a terminal, which draws oars by its \
         short name as before:\n{tree}"
    );
    assert_eq!(
        mycelium
            .named_network("Skiff.rs")
            .map(|one| one.name.as_str()),
        Ok("repo.skiff-rs"),
        "nor does a title reckoned find its network, so the name still finds one"
    );
}

#[test]
fn a_network_nothing_titles_is_titled_as_most_of_its_cells_quests_are() {
    assert_eq!(
        deck(&[
            crew("WREN01", 1, Some("Oars"), None),
            crew("GULL01", 2, Some("Tides"), None),
            crew("TERN01", 3, Some("Tides"), None),
            crew("FINCH1", 4, None, Some("skiff")),
        ]),
        (json!("Tides"), json!("quests")),
        "the title two of its cells' quests bear, over the longest standing's and over \
         a repository"
    );
    assert_eq!(
        deck(&[
            crew("WREN01", 2, Some("Oars"), None),
            crew("GULL01", 1, Some("Tides"), None),
        ]),
        (json!("Tides"), json!("quests")),
        "of two as common, the one whose cell has stood longest"
    );
    let together = |address: &str, quest: &str| {
        begun_at(
            crew(address, 1, Some(quest), None),
            Some("2026-11-12T15:00:00Z"),
        )
    };
    assert_eq!(
        deck(&[together("WREN01", "Tides"), together("GULL01", "Oars")]),
        (json!("Oars"), json!("quests")),
        "and of two whose cells began together, the first by name"
    );
    assert_eq!(
        deck(&[
            crew("WREN01", 1, None, None),
            crew("GULL01", 2, None, None),
            crew("TERN01", 3, Some("Tides"), None),
        ]),
        (json!("Tides"), json!("quests")),
        "a session on no quest is titled by its window, which is no quest's title, so \
         two windows titled alike have no say"
    );
}

#[test]
fn one_whose_cells_are_on_no_quest_is_titled_by_the_repository_most_work_in() {
    assert_eq!(
        deck(&[
            crew("WREN01", 1, None, Some("skiff")),
            crew("GULL01", 2, None, Some("github:harbour/oars")),
            crew("TERN01", 3, None, Some("harbour/oars")),
            crew("FINCH1", 4, None, None),
        ]),
        (json!("oars"), json!("repository")),
        "by its plain name, with no host and no owner, however each cell says it"
    );
    assert_eq!(
        deck(&[
            crew("WREN01", 2, None, Some("skiff")),
            crew("GULL01", 1, None, Some("harbour/oars")),
        ]),
        (json!("oars"), json!("repository")),
        "of two as common, the one whose cell has stood longest"
    );
}

#[test]
fn one_whose_cells_say_no_quest_and_no_repository_is_titled_by_its_own_name() {
    let groups = [
        "crew.deck",
        "repo.oars",
        "quest.tides",
        "orchestration.reef09",
    ];
    let cell = |address: &str, n: u8| {
        let mut made = session(address, n, "Deck", "idle", &groups);
        made["presence"] = json!({
            "trees": [tides()],
            "shares": [{"key": "quest:QEST-20261112-HARBOR", "folder": "/home/reef/harbour"}],
        });
        made
    };
    let mycelium = Mycelium::of("work", &[], &[cell("WREN01", 1), cell("GULL01", 2)], &[]);
    for (network, title) in [
        ("crew.deck", "crew/deck"),
        ("repo.oars", "oars"),
        ("quest.tides", "tides"),
        ("orchestration.reef09", "reef09"),
        ("tree.github:harbour/oars:jsama/tides", "oars@jsama/tides"),
        (HARBOUR, "quest:qest-20261112-harbor"),
    ] {
        assert_eq!(
            titled(&mycelium, network),
            (json!(title), json!("name")),
            "{network} is titled by the short name a person says for it"
        );
    }
}

#[test]
fn a_title_is_one_line_of_a_titles_length_that_steers_no_terminal() {
    let long = format!("Tides\n\u{1b}[2J \u{202e}of {}", "oars ".repeat(40));
    let (title, by) = deck(&[
        crew("WREN01", 1, Some(&long), None),
        crew("GULL01", 2, Some(&long), None),
    ]);
    let kept: String = format!("Tides  [2J of {}", "oars ".repeat(40))
        .chars()
        .take(crate::networks::SHARE_FOR_MOST)
        .collect();
    assert_eq!(
        (title, by),
        (json!(kept.trim_end()), json!("quests")),
        "a break and an escape each a space, a mark turning its text gone, and cut to \
         the length a folder's title is"
    );
    let led_by = |title: &str| {
        let teams = [json!({"key": "team:HARBOR", "title": title})];
        let cell = session("WREN01", 1, "Deck", "idle", &["orchestration.harbor"]);
        let mycelium = Mycelium::of("work", &teams, &[cell], &[]);
        titled(&mycelium, "orchestration.harbor")
    };
    assert_eq!(
        led_by("Harbour\n\u{202e}Ships"),
        (json!("Harbour Ships"), json!("given")),
        "a title something gave is held to one line too"
    );
    let (title, by) = led_by("\u{202e}\n");
    assert_eq!(
        (title.as_str().is_some_and(|title| !title.is_empty()), by),
        (true, json!("name")),
        "and one that holds nothing a line keeps gives none, so the next that does titles it"
    );
}

#[test]
fn every_network_says_a_title_and_which_gave_it() {
    let harbour = mycelium()
        .sensing(&[receptor("finch", "skiff", "reading", 3)])
        .with_builders(&builders());
    for network in &harbour.networks {
        let (title, by) = titled(&harbour, &network.name);
        assert!(
            title.as_str().is_some_and(|title| !title.is_empty()),
            "{} says a title: {title}",
            network.name
        );
        assert!(
            ["given", "quests", "repository", "name"]
                .iter()
                .any(|word| by == *word),
            "{} says which gave it: {by}",
            network.name
        );
    }
}
