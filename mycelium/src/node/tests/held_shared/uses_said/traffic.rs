//! What a held session's scope sent and received. The kernel counts
//! a scope's processor time, memory and disk, and nothing of its
//! network, so a list said no figure of a session's traffic. A
//! machine's firewall may count it by the scope and write the counts
//! to one file: these hold the node to saying that file's counts of a
//! session's own scope, with since when they run, and to saying why
//! where it says none, never a nought in a count's place.

use super::*;

/// Has the machine in `dir` hold `written` as the file its firewall's
/// counts are written to, beside the stand-in kernel's folders.
fn tally(dir: &Path, written: &str) {
    let folder = dir.join("run/slice-tally");
    fs::create_dir_all(&folder).expect("the tally's folder");
    fs::write(folder.join("counters.json"), written).expect("the tally is written");
}

/// A tally written at the second `at` that holds `groups`, each a
/// group's path and its counts.
fn written(at: i64, groups: &Value) -> String {
    json!({"at": at, "groups": groups}).to_string()
}

/// What a tally says of a group that began counting at the second
/// `since`: what it received and sent on the line, and within the
/// machine.
fn counts_since(since: i64) -> Value {
    json!({"since": since, "received": 70_000, "sent": 5_000,
           "received_here": 300, "sent_here": 2_000_000})
}

/// What a list says the one session's hold uses on a machine in
/// whose folder `lay` has laid what it will of a tally.
fn uses_over(lay: impl FnOnce(&Path)) -> Value {
    let dir = tempfile::tempdir().expect("a temporary folder");
    lay(dir.path());
    let (skiff, _holds) = one_in_its_scope(dir.path());
    uses(&skiff, "s-1")
}

/// What a list says the one session's hold uses on a machine whose
/// tally file holds `written`, or that has none.
fn uses_with(written: Option<&str>) -> Value {
    uses_over(|dir| {
        if let Some(written) = written {
            tally(dir, written);
        }
    })
}

// The settled key: since when the counts run, as a time, and the
// four counts as the file says them of the session's own scope,
// whatever it says of the slice the scope is in.
#[tokio::test]
async fn a_list_says_what_the_firewall_counted_of_a_held_sessions_scope() {
    let now = jiff::Timestamp::now().as_second();
    let groups =
        json!({AGENTS: counts_since(1_796_670_000), scope("ab12"): counts_since(1_796_670_005)});

    let said = uses_with(Some(&written(now, &groups)));

    assert_eq!(
        said["traffic"],
        json!({"since": "2026-12-07T19:00:05Z", "received": 70_000, "sent": 5_000,
               "received_here": 300, "sent_here": 2_000_000}),
        "its scope's counts and since when they run: {said}"
    );
    assert_eq!(said.get("traffic_unsaid"), None, "and no cause: {said}");
    assert_eq!(
        said["cpu_usec"],
        json!(50_553_974_u64),
        "beside the kernel's"
    );

    // Three of its writer's half minutes old, the file is its last
    // reading still.
    let said = uses_with(Some(&written(now - 100, &groups)));

    assert_eq!(
        said["traffic"]["received"],
        json!(70_000),
        "a file written inside two minutes is said: {said}"
    );
}

// A client reads a list from its text, and writes a session it read
// as it was said: the counts its list said go with it.
#[test]
fn a_record_keeps_the_traffic_its_list_said() {
    let mut uses = all_counted(&json!("2026-12-16T21:00:00Z"), SINCE);
    let counted = uses
        .as_object_mut()
        .expect("what a scope uses is an object");
    counted.remove("traffic_unsaid");
    counted.insert(
        "traffic".to_owned(),
        json!({"since": "2026-12-07T19:00:05Z", "received": 70_000, "sent": 5_000,
               "received_here": 300, "sent_here": 2_000_000}),
    );
    let record = json!({"id": "019a0000-0000-7000-8000-000000000000", "address": "REEF01",
                        "machine": "kestrel", "groups": [], "state": "busy", "held": "ab12",
                        "uses": uses, "at": "2026-11-15T15:50:00Z"});

    let read: Session = serde_json::from_value(record).expect("the record reads");
    let said = serde_json::to_value(&read).expect("a record is said");

    assert_eq!(said["uses"], uses, "as said");
}

// Something where the file would be that is no file is a tally the
// node can't read, not a machine that keeps none.
#[tokio::test]
async fn a_folder_where_the_tally_would_be_is_unread_and_not_uncounted() {
    let said = uses_over(|dir| {
        fs::create_dir_all(dir.join("run/slice-tally/counters.json")).expect("a folder there");
    });

    assert_eq!(said["traffic_unsaid"], json!("unread"), "why: {said}");
    assert_eq!(said.get("traffic"), None, "and no count: {said}");
}

// Each way the node finds no count of the scope is a word of its
// own, and no count is said in its place.
#[tokio::test]
async fn a_scope_the_node_finds_no_count_of_says_why_and_no_count() {
    let now = jiff::Timestamp::now().as_second();
    let its_own = json!({scope("ab12"): counts_since(1_796_670_005)});
    let anothers =
        json!({AGENTS: counts_since(1_796_670_000), scope("cd34"): counts_since(1_796_670_005)});
    let misshapen = json!({scope("ab12"): {"since": "then", "received": 1, "sent": 1}});
    for (written, why) in [
        (None, "uncounted"),
        (Some(written(now - 600, &its_own)), "stale"),
        (Some(written(now, &anothers)), "unseen"),
        (Some(written(now, &misshapen)), "unread"),
        (Some("{\"at\": ".to_owned()), "unread"),
        (Some("[]".to_owned()), "unread"),
        (Some(written(now, &json!([]))), "unread"),
        (Some(json!({"at": now}).to_string()), "unread"),
    ] {
        let said = uses_with(written.as_deref());

        assert_eq!(
            said["traffic_unsaid"],
            json!(why),
            "why no count is said, of a tally that holds {written:?}: {said}"
        );
        assert_eq!(said.get("traffic"), None, "and no count: {said}");
        assert_eq!(
            said["cpu_usec"],
            json!(50_553_974_u64),
            "beside the kernel's"
        );
    }
}
