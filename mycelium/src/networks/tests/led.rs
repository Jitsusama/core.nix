//! Who stands for a network, which every network holding a session
//! says: the cell its team names as its lead, where that cell is one
//! of its own, else the session that has stood longest. Which of
//! them gave it, that a network of machines or of receptors alone
//! says neither, and that a cell's `leads` lists what it is named to
//! lead alone.

use super::titled::{begun_at, said};
use super::*;

/// A network's lead and which gave it, as [`said`] reads them: null
/// each where its line leaves them out.
fn led(mycelium: &Mycelium, network: &str) -> (Value, Value) {
    let lead = said(mycelium, network, "lead");
    (lead, said(mycelium, network, "lead_by"))
}

#[test]
fn a_network_is_led_by_the_cell_its_team_names_where_it_holds_it() {
    let harbour = mycelium();
    assert_eq!(
        led(&harbour, "orchestration.harbor"),
        (json!("BUSY01"), json!("named")),
        "Harbour's team names the busy one's session, which hears its group"
    );
    for network in &harbour.networks {
        let (lead, by) = led(&harbour, &network.name);
        if by == "named" {
            let cell = lead.as_str().and_then(|name| harbour.cell(name));
            assert!(
                cell.is_some_and(|cell| cell.leads.contains(&network.name)),
                "{}'s named lead says it leads it",
                network.name
            );
        }
    }
    assert_eq!(
        harbour.cell("BUSY01").expect("the busy one").leads,
        ["orchestration.harbor"],
        "which lists what it is named to lead alone: it stands longest on Harbour's \
         quest and in skiff too, and says neither"
    );

    // Kelp's team names the busy one too, which hears Harbour's group
    // and not Kelp's.
    let [mut teams, sessions, machines] = records();
    teams[1]["lead"] = json!("01a1d045-d581-7000-8000-000000000000");
    let far = Mycelium::of("work", &teams, &sessions, &machines);
    assert_eq!(
        led(&far, "orchestration.kelp01"),
        (json!("ASKS01"), json!("standing")),
        "a lead is a cell of its network, so one named from outside it leaves the \
         session standing longest within"
    );
    assert_eq!(
        far.cell("BUSY01").expect("the busy one").leads,
        ["orchestration.harbor", "orchestration.kelp01"],
        "while the session named still says it leads both, as it did"
    );
}

#[test]
fn a_network_no_team_names_a_cell_of_is_led_by_the_session_standing_longest() {
    let harbour = mycelium();
    for (network, lead, why) in [
        ("orchestration.kelp01", "ASKS01", "its team names none"),
        ("quest.harbor", "BUSY01", "begun before the parked one"),
        ("repo.skiff", "BUSY01", "begun before the one asking"),
        ("dock.crew", "NAPS01", "a dormant session is a session"),
    ] {
        assert_eq!(
            led(&harbour, network),
            (json!(lead), json!("standing")),
            "{network}: {why}"
        );
    }
    let cut = |address: &str, since: Option<&str>| {
        let record = session(address, 1, address, "idle", &["crew.deck"]);
        begun_at(record, since)
    };
    let deck = |sessions: &[Value]| led(&Mycelium::of("work", &[], sessions, &[]), "crew.deck");
    let at = Some("2026-11-12T15:00:00Z");
    assert_eq!(
        deck(&[cut("WREN01", at), cut("GULL01", at)]),
        (json!("GULL01"), json!("standing")),
        "of two begun together, the first by name"
    );
    assert_eq!(
        deck(&[cut("GULL01", None), cut("WREN01", at)]),
        (json!("WREN01"), json!("standing")),
        "and one saying when it began before one that doesn't"
    );
}

#[test]
fn a_network_holding_no_session_says_no_lead_and_every_other_says_one() {
    let [mut teams, sessions, machines] = records();
    teams.push(json!({"key": "team:REEF09", "title": "Reef"}));
    let realm = Mycelium::of("work", &teams, &sessions, &machines)
        .sensing(&[receptor("finch", "skiff", "reading", 3)]);
    let outside = realm
        .networks
        .iter()
        .find(|each| each.shape == Shape::Outside)
        .expect("the source's network");
    for name in ["machines", "orchestration.reef09", &outside.name] {
        let line = json!(realm.network(name).expect("the network"));
        assert_eq!(
            (line.get("lead"), line.get("lead_by")),
            (None, None),
            "{name} holds machines, receptors or nothing, so its line leaves both out"
        );
    }
    for network in &realm.networks {
        let holds = network
            .cells
            .iter()
            .filter_map(|name| realm.cell(name))
            .any(|cell| cell.is == Is::Session);
        let line = json!(network);
        let names_a_cell = line["lead"]
            .as_str()
            .is_some_and(|lead| network.cells.iter().any(|cell| cell == lead));
        assert_eq!(
            (names_a_cell, line.get("lead_by").is_some()),
            (holds, holds),
            "{} says one of its cells as its lead, and which gave it, only where it \
             holds a session",
            network.name
        );
    }
}
