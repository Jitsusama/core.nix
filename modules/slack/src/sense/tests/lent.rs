//! A direct message read with what is lent to the machine, as a cloud
//! machine's token for a tool gateway is: its units are read for the
//! cell that names them as a channel's are, and told their sort beside
//! what was read; with the person's own sign-in they are read for none.

use super::*;

/// The units of `wants` a round reads for cells, each as it was said.
fn read(sense: &Sense, wants: &[(Unit, Wanted)], listed: &Listed) -> Vec<String> {
    sense
        .read_for_cells(wants, listed)
        .into_iter()
        .map(|(unit, _)| unit.as_str().to_owned())
        .collect()
}

#[test]
fn a_direct_message_is_read_for_its_cell_only_where_what_reads_it_is_lent() {
    let wants = shaped(&["slack/harbour/channels/C2", "slack/harbour/channels/D1"]);
    let listed = lists(&["D1"]);
    assert_eq!(
        read(&sense(), &wants, &listed),
        ["slack/harbour/channels/C2"],
        "with the person's own sign-in a direct message is read for no cell"
    );
    assert_eq!(
        read(&sense().lent(), &wants, &listed),
        ["slack/harbour/channels/C2", "slack/harbour/channels/D1"],
        "with what is lent to the machine it is read as a channel is"
    );
}

#[test]
fn a_direct_message_read_for_its_cell_is_told_its_sort_beside_what_was_read() {
    let sense = sense().lent();
    let wants = shaped(&["slack/harbour/channels/D1", "slack/harbour/channels/G1"]);
    let listed = lists(&["D1", "G1"]);
    let mut latest = Map::new();
    latest.insert("latest".to_owned(), json!("1796497100.000300"));
    let mut handed = vec![(unit("slack/harbour/channels/D1"), latest)];
    sense.tell_direct(&mut handed, &wants, &listed);
    let told: Vec<(String, Value)> = handed
        .into_iter()
        .map(|(unit, fields)| (unit.as_str().to_owned(), Value::Object(fields)))
        .collect();
    assert_eq!(
        told,
        [
            (
                "slack/harbour/channels/D1".to_owned(),
                json!({"latest": "1796497100.000300", "sort": "direct"})
            ),
            (
                "slack/harbour/channels/G1".to_owned(),
                json!({"sort": "direct"})
            ),
        ],
        "one read is told its sort in the same line, and one not read this round its \
         sort alone, each once"
    );
}
