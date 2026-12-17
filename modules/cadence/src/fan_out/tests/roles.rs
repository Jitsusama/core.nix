//! Who leads a cell where the node names no orchestration: read from
//! the roles each session's presence states.

use std::collections::BTreeMap;

use serde_json::json;

use super::session;
use crate::fan_out::led::{led, with_roles};
use crate::mesh::Mesh;

/// A presence of the session going by `address`, as a harness that
/// lists no orchestration group writes it, with what `said` adds.
fn written(mesh: &Mesh, address: &str, said: &serde_json::Value) {
    let mut presence = json!({
        "session": address.to_lowercase(),
        "addresses": [address],
        "state": "listening",
        "groups": ["#repo/core-nix"],
    });
    for (key, value) in said.as_object().into_iter().flatten() {
        presence[key] = value.clone();
    }
    let folder = mesh.root.join("mesh-workflow/presence");
    std::fs::create_dir_all(&folder).expect("the presences' folder made");
    std::fs::write(
        folder.join(format!("{}.json", address.to_lowercase())),
        presence.to_string(),
    )
    .expect("a presence written");
}

// The node names a cell's orchestrations from the groups its session
// lists. A harness that lists none leaves every cell with no lead but
// its quest's path or its starter, so a lead was told of none of its
// own. Each cell then takes its orchestrations from its presence: a
// head by the one it says it heads, a cell under it by the orchestrator
// it names; one under a lead outside, one with no presence and one whose
// presence only keeps the name beside its own stay as the node said.
#[test]
fn a_cell_the_node_names_no_orchestration_for_is_led_as_its_presence_says() {
    let dir = tempfile::tempdir().expect("a folder");
    let mesh = Mesh {
        root: dir.path().to_path_buf(),
    };
    written(&mesh, "LEAD01", &json!({"orchestrates": "LEAD01"}));
    written(
        &mesh,
        "HUBAAA",
        &json!({"orchestrates": "HUBAAA", "orchestratedBy": "LEAD01"}),
    );
    // Keeps KEPT01 beside its own: a cell of that name takes nothing
    // from it.
    written(
        &mesh,
        "WORK01",
        &json!({"orchestratedBy": "HUBAAA", "addresses": ["WORK01", "KEPT01"]}),
    );
    written(&mesh, "WORK02", &json!({"orchestratedBy": "lead01"}));
    written(&mesh, "OUTSID", &json!({"orchestratedBy": "OTHER1"}));
    let mut cells = vec![
        session("LEAD01", "moving", "main", &[]),
        session("HUBAAA", "moving", "main", &[]),
        session("WORK01", "moving", "room-000001", &[]),
        session("WORK02", "quiet", "room-000001", &["orchestration.lead01"]),
        session("OUTSID", "moving", "room-000009", &[]),
        session("UNSAID", "moving", "room-000009", &[]),
        session("KEPT01", "moving", "room-000009", &[]),
    ];
    assert_eq!(
        led(&cells, "LEAD01"),
        BTreeMap::from([("WORK02".to_owned(), "LEAD01".to_owned())]),
        "the node's word alone led more than the one cell it names an orchestration for"
    );
    with_roles(&mut cells, &mesh.all());
    let leads = |of: &[&str]| -> BTreeMap<String, String> {
        of.chunks(2)
            .map(|pair| (pair[0].to_owned(), pair[1].to_owned()))
            .collect()
    };
    assert_eq!(
        led(&cells, "LEAD01"),
        leads(&["HUBAAA", "LEAD01", "WORK01", "HUBAAA", "WORK02", "LEAD01"]),
        "a cell wasn't led by the head its presence names, or one outside the lead's, \
         with no presence or only keeping a name was"
    );
    assert_eq!(
        cells[3].networks,
        ["orchestration.lead01"],
        "an orchestration the node named already was added again"
    );
}
