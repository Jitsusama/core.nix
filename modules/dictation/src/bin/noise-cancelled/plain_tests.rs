use serde_json::json;

use super::*;

/// The MV7's own source, running or not.
fn mv7(state: &str) -> Value {
    json!({
        "id": 30, "type": "PipeWire:Interface:Node",
        "info": {"state": state, "props": {
            "media.class": "Audio/Source", "node.name": "alsa_input.mv7", "device.id": 70,
        }},
    })
}

/// Chrome recording, as a call does.
fn chrome() -> Value {
    json!({
        "id": 40, "type": "PipeWire:Interface:Node",
        "info": {"state": "running", "props": {
            "media.class": "Stream/Input/Audio", "application.process.binary": "chrome",
        }},
    })
}

fn the_mv7() -> BTreeSet<String> {
    BTreeSet::from(["alsa_input.mv7".to_owned()])
}

#[test]
fn a_microphone_running_with_no_call_is_not_heard() {
    let mut follower = Follower::default();
    follower.take(&json!([mv7("running")]));
    let now = Instant::now();
    assert_eq!(
        follower.stepped(now),
        None,
        "the MV7 was heard with no call on"
    );
    assert_eq!(
        follower.stepped(now + Duration::from_secs(10)),
        None,
        "the MV7 was heard with no call on"
    );
}

#[test]
fn a_call_on_hears_the_microphone_it_records_from_until_its_over() {
    let mut follower = Follower::default();
    let start = Instant::now();
    follower.take(&json!([mv7("running"), chrome()]));
    follower.take(&wired_from(31));
    assert_eq!(
        follower.stepped(start),
        None,
        "a moment's recording was taken for a call"
    );
    let on = start + Duration::from_secs(3);
    assert_eq!(
        follower.stepped(on),
        Some(the_mv7()),
        "the call's microphone wasn't heard"
    );
    assert_eq!(
        follower.stepped(on),
        None,
        "the same microphones were told twice"
    );
    follower.take(&json!([{"id": 40, "info": null}]));
    let gone = on + Duration::from_secs(1);
    assert_eq!(
        follower.stepped(gone),
        None,
        "a call a moment away was taken as over"
    );
    assert_eq!(
        follower.stepped(gone + Duration::from_secs(6)),
        Some(BTreeSet::new()),
        "the call's microphone was still heard after it ended"
    );
}

/// Chrome recording from `from`'s one port, as pw-dump prints the wiring.
fn wired_from(from: u64) -> Value {
    json!([
        {"id": 31, "type": "PipeWire:Interface:Port",
         "info": {"direction": "output", "props": {"node.id": 30}}},
        {"id": 36, "type": "PipeWire:Interface:Port",
         "info": {"direction": "output", "props": {"node.id": 35}}},
        {"id": 35, "type": "PipeWire:Interface:Node", "info": {"state": "running", "props": {
            "media.class": "Audio/Source", "node.name": "noise-cancelled.alsa_input.mv7",
        }}},
        {"id": 41, "type": "PipeWire:Interface:Port",
         "info": {"direction": "input", "props": {"node.id": 40}}},
        {"id": 45, "type": "PipeWire:Interface:Link",
         "info": {"output-port-id": from, "input-port-id": 41}},
    ])
}

#[test]
fn the_call_is_said_once_on_and_again_when_what_it_records_from_changes() {
    let mut follower = Follower::default();
    let start = Instant::now();
    follower.take(&json!([mv7("running"), chrome()]));
    follower.take(&wired_from(31));
    follower.stepped(start);
    assert_eq!(
        follower.recording(),
        None,
        "a moment's recording was said as a call"
    );
    follower.stepped(start + Duration::from_secs(3));
    assert_eq!(
        follower.recording().as_deref(),
        Some("the call in chrome records from alsa_input.mv7"),
        "the call's app and microphone weren't said"
    );
    assert_eq!(follower.recording(), None, "the same call was said twice");
    follower.take(&wired_from(36));
    follower.stepped(start + Duration::from_secs(4));
    assert_eq!(
        follower.recording().as_deref(),
        Some("the call in chrome records from noise-cancelled.alsa_input.mv7"),
        "the call moving to the twin wasn't said"
    );
    follower.take(&json!([{"id": 45, "info": null}]));
    follower.stepped(start + Duration::from_secs(5));
    assert_eq!(
        follower.recording(),
        None,
        "a call let go of its microphone was said to record from nothing"
    );
}

#[test]
fn a_microphone_running_once_a_call_is_on_is_heard_then() {
    let mut follower = Follower::default();
    let start = Instant::now();
    follower.take(&json!([mv7("suspended"), chrome()]));
    follower.take(&wired_from(31));
    follower.stepped(start);
    let on = start + Duration::from_secs(3);
    assert_eq!(
        follower.stepped(on),
        None,
        "a suspended microphone was heard"
    );
    follower.take(&json!([mv7("running")]));
    assert_eq!(
        follower.stepped(on + Duration::from_secs(1)),
        Some(the_mv7()),
        "the microphone the call woke wasn't heard"
    );
}

// pw-dump may print a call's link gone an array before its recorder, and
// its app back an array before its link: one call still, heard
// throughout, where two pieces would each need a minute of their own.
#[test]
fn a_call_whose_link_goes_first_and_comes_back_last_is_heard_throughout() {
    let mut follower = Follower::default();
    let start = Instant::now();
    follower.take(&json!([mv7("running"), chrome()]));
    follower.take(&wired_from(31));
    follower.stepped(start);
    let on = start + Duration::from_secs(3);
    assert_eq!(follower.stepped(on), Some(the_mv7()));
    follower.take(&json!([{"id": 45, "info": null}]));
    assert_eq!(
        follower.stepped(on + Duration::from_secs(1)),
        None,
        "a call whose link went before its recorder was heard no longer"
    );
    follower.take(&json!([{"id": 40, "info": null}]));
    assert_eq!(
        follower.stepped(on + Duration::from_secs(2)),
        None,
        "a call a moment away was heard no longer"
    );
    follower.take(&json!([chrome()]));
    assert_eq!(
        follower.stepped(on + Duration::from_secs(4)),
        None,
        "a call back before its link was heard no longer"
    );
    follower.take(&wired_from(31));
    assert_eq!(
        follower.stepped(on + Duration::from_secs(5)),
        None,
        "a call back on its microphone was told again"
    );
}

/// A second recording of Chrome's, from the twin's port.
fn another_on_the_twin() -> Value {
    json!([
        {"id": 42, "type": "PipeWire:Interface:Node", "info": {"state": "running", "props": {
            "media.class": "Stream/Input/Audio", "application.process.binary": "chrome",
        }}},
        {"id": 43, "type": "PipeWire:Interface:Port",
         "info": {"direction": "input", "props": {"node.id": 42}}},
        {"id": 46, "type": "PipeWire:Interface:Link",
         "info": {"output-port-id": 36, "input-port-id": 43}},
    ])
}

// A recording linked from nothing may stay running, as one in a node
// group with what its app plays does: its microphone is held `HELD`
// and no longer, and held though another recording stays linked.
#[test]
fn a_call_linked_from_nothing_holds_its_microphone_a_moment_and_no_longer() {
    let mut follower = Follower::default();
    let start = Instant::now();
    follower.take(&json!([mv7("running"), chrome()]));
    follower.take(&wired_from(31));
    follower.take(&another_on_the_twin());
    follower.stepped(start);
    let on = start + Duration::from_secs(3);
    assert_eq!(follower.stepped(on), Some(the_mv7()));
    follower.take(&json!([{"id": 45, "info": null}]));
    let left = on + Duration::from_secs(1);
    assert_eq!(
        follower.stepped(left),
        None,
        "a call between links was cut short by another's recording"
    );
    assert_eq!(
        follower.due(left + Duration::from_secs(1)),
        Some(HELD - Duration::from_secs(1)),
        "nothing wakes the follower as the hold ends"
    );
    assert_eq!(
        follower.stepped(left + HELD),
        Some(BTreeSet::new()),
        "a microphone no call records from was held past its moment"
    );
    assert_eq!(follower.due(left + HELD), None);
}

/// Noise-cancelled's own capture recording from the MV7's port, which
/// keeps the MV7 running for as long as it's heard.
fn our_capture() -> Value {
    json!([
        {"id": 50, "type": "PipeWire:Interface:Node", "info": {"state": "running", "props": {
            "media.class": "Stream/Input/Audio",
            "node.name": "noise-cancelled.alsa_input.mv7.capture",
        }}},
        {"id": 51, "type": "PipeWire:Interface:Port",
         "info": {"direction": "input", "props": {"node.id": 50}}},
        {"id": 52, "type": "PipeWire:Interface:Link",
         "info": {"output-port-id": 31, "input-port-id": 51}},
    ])
}

// 8 December: a call fell back to the laptop's microphone for two
// seconds, and noise-cancelled's capture kept it running and heard for
// the 41 minutes the call went on, which then offered Choose by Ear for
// a microphone no call was made on.
#[test]
fn a_microphone_the_call_leaves_is_heard_no_longer_though_our_capture_runs_it() {
    let mut follower = Follower::default();
    let start = Instant::now();
    follower.take(&json!([mv7("running"), chrome()]));
    follower.take(&wired_from(31));
    follower.stepped(start);
    let on = start + Duration::from_secs(3);
    assert_eq!(follower.stepped(on), Some(the_mv7()));
    follower.take(&our_capture());
    assert_eq!(
        follower.stepped(on + Duration::from_secs(1)),
        None,
        "our capture beside the call changed what's heard"
    );
    follower.take(&wired_from(36));
    let left = on + Duration::from_secs(2);
    assert_eq!(
        follower.stepped(left),
        None,
        "a microphone the call left wasn't held a moment"
    );
    assert_eq!(
        follower.stepped(left + HELD),
        Some(BTreeSet::new()),
        "a microphone the call left was heard on, kept running by our capture alone"
    );
}
