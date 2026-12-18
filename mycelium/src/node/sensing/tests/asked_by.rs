//! Who asks decides what it is answered, each a case of `super`: the
//! person's own login reads any cell's tray, moved here whole from
//! `../../sensing.rs`, and what may be sensed here is told to each
//! asker with the units of the table open to it.

use super::*;

#[tokio::test]
async fn the_persons_own_login_reads_any_cells_tray_and_no_agent_does() {
    use crate::wire::Response;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut shared = sensing_node(dir.path());
    let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
    assert_eq!(why, None, "the node's table is taken");
    let (one, other) = ((58, 500), (62, 900));
    runs_pi(dir.path(), one, "aaaaaa", "HOME=/home/jsama\0");
    runs_pi(dir.path(), other, "bbbbbb", "HOME=/home/jsama\0");
    let (tern, skiff) = (format!("{TERN}/12"), format!("{SKIFF}/3"));
    let store = &shared.store;
    store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[&tern]), true);
    store.start_here("bbbbbb", presence("BBBBBB", Some(other), &[&skiff]), true);
    shared.gather_senses_once(&open).await;
    let said = |read: crate::wire::Reply| -> Vec<Value> {
        let Ok(Response::Sensed(records)) = read else {
            panic!("the person's own login reads a cell's tray: {read:?}");
        };
        records
            .iter()
            .map(|record| record["said"].clone())
            .collect()
    };
    // A terminal of the person's, which is no session of any cell.
    runs_in(dir.path(), 70, TERMINAL);
    (shared.client, shared.client_started) = (Some(70), None);
    assert_eq!(
        said(shared.sensed("AAAAAA".to_owned(), 0).await),
        [json!(tern)],
        "the person looks at what a cell of this machine is told"
    );
    assert_eq!(
        said(shared.sensed("BBBBBB".to_owned(), 0).await),
        [json!(skiff)],
        "each cell's by its address, of a unit open to some fences only too"
    );
    let read = shared.sensing.tray.seq();
    assert_eq!(
        said(shared.sensed("BBBBBB".to_owned(), read).await),
        [json!(null); 0],
        "after a count, as a cell reads its own"
    );
    let unheld = |read: crate::wire::Reply| match read {
        Ok(Response::Unheld(why)) => why,
        other => panic!("told it holds none: {other:?}"),
    };
    assert_eq!(
        unheld(shared.sensed("CCCCCC".to_owned(), 0).await),
        "no cell of this machine senses by that address: `mycelium --realm work cells --all` \
         lists each cell by its address, and the same ask naming one of this machine's reads \
         what it senses",
        "the person naming an address no cell here senses by is told where they're listed"
    );
    // A unit an agent started lands among the agents' own.
    runs_in(dir.path(), 71, "jobs.slice/jobs-work.slice/look.service");
    (shared.client, shared.client_started) = (Some(71), None);
    let agent = unheld(shared.sensed("AAAAAA".to_owned(), 0).await);
    assert!(agent.contains("no session"), "{agent}");
    // On a machine no person works on, every asker is an agent's.
    shared.processes = Arc::new((*shared.processes).clone().unattended());
    (shared.client, shared.client_started) = (Some(70), None);
    let unattended = unheld(shared.sensed("AAAAAA".to_owned(), 0).await);
    assert!(unattended.contains("no session"), "{unattended}");
}

/// What `shared`'s node answers whoever it says asks what may be
/// sensed, naming `address` where one is given, as its socket takes
/// the ask and says the answer.
async fn senseable(shared: &Shared<Memory>, address: Option<&str>) -> Value {
    let asked = json!({"Senseable": {"address": address}});
    let asked = serde_json::from_value::<crate::wire::Request>(asked);
    let answer = crate::node::answered(shared, asked.map_err(|why| why.to_string())).await;
    let answer = serde_json::to_value(&answer).expect("an answer is said as JSON");
    let said = &answer["Ok"]["Senseable"];
    assert!(
        said.is_object(),
        "what may be sensed is refused to nobody: {answer}"
    );
    said.clone()
}

/// The fence `said` was judged by, and the units of `changes` it
/// says are open.
fn judged(said: &Value) -> (Value, Vec<&str>) {
    (said["fence"].clone(), open_of(said, "changes"))
}

/// The units `said` says are open under the source `source`.
fn open_of<'a>(said: &'a Value, source: &str) -> Vec<&'a str> {
    let open = said["sources"][source]["open"].as_array();
    open.map(|open| open.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default()
}

/// The names of the sources `said` holds, as they sort.
fn names(said: &Value) -> Vec<&str> {
    let sources = said["sources"].as_object().expect("sources by name");
    sources.keys().map(String::as_str).collect()
}

/// The pi of a session in no fence, and of one that began fenced, each
/// by its id and when it started.
const UNFENCED: (i32, u64) = (58, 500);
const FENCED: (i32, u64) = (62, 900);

/// Stands two sessions on `shared`'s node that sense nothing yet, so
/// each asks before it says its first: `AAAAAA` in no fence and
/// `BBBBBB` fenced, each proved by the pi [`runs_pi`] writes in `dir`.
fn two_stand(dir: &Path, shared: &Shared<Memory>) {
    runs_pi(dir, UNFENCED, "aaaaaa", "HOME=/home/jsama\0");
    runs_pi(dir, FENCED, "bbbbbb", "PI_SANDBOX=fence\0");
    let store = &shared.store;
    store.start_here("aaaaaa", presence("AAAAAA", Some(UNFENCED), &[]), true);
    store.start_here("bbbbbb", presence("BBBBBB", Some(FENCED), &[]), true);
}

/// Has `shared`'s node take `text` as its table, in the place of the
/// one it was given.
fn takes(shared: &Shared<Memory>, text: &str) {
    let file = shared.sensing.file.as_deref().expect("its table's file");
    fs::write(file, text).expect("written");
    let (open, why) = Open::read(Some(file), &shared.runs.declarers);
    assert_eq!(why, None, "a sealed table within its bounds is taken");
    shared.sensing.opened(&open);
}

/// A table of a laptop: two repositories' changes open to every
/// session, the disks to a fenced one, and what the person typed to
/// an unfenced one alone, which one more list names a repository to.
const LAPTOP: &str = r#"{
    "open": ["changes/git.example/jsama/tern", "changes/git.example/jsama/skiff"],
    "fenced": ["disks/kestrel"],
    "unfenced": ["typed/kestrel", "changes/git.example/jsama/tern"],
    "sources": {
        "disks": {"units": [[["kestrel", "osprey"], "name"]],
                  "fields": {"used": "count", "state": ["ok", "full"]},
                  "about": "A disk of a machine, by its mount's name.",
                  "means": {"used": "the percent of it in use, 0 to 100"}},
        "typed": {"units": [[["kestrel"], "id"]], "fields": {"chars": "count"}}
    }}"#;

// A session learnt what it could sense from its tool's words, written
// by hand, and what its machine's table opened only by being refused
// a unit at a time. The node says both to whoever asks, and a
// session that senses nothing yet is judged as one that does.
#[tokio::test]
async fn what_may_be_sensed_tells_each_asker_the_units_open_to_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut shared = sensing_node(dir.path());
    let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
    assert_eq!(why, None, "the node's table is taken");
    assert_eq!(
        names(&senseable(&shared, None).await),
        ["cells", "machines"],
        "until the node has read its table it says its own sources alone"
    );
    shared.sensing.opened(&open);
    two_stand(dir.path(), &shared);
    let every = (json!("strict"), vec![TERN]);
    (shared.client, shared.client_started) = (Some(UNFENCED.0), Some(UNFENCED.1));
    let own = senseable(&shared, Some("AAAAAA")).await;
    assert_eq!(
        judged(&own),
        (json!("none"), vec![TERN, SKIFF]),
        "a session proved to be the cell it names is told the units open to its fence"
    );
    assert_eq!(
        judged(&senseable(&shared, Some("BBBBBB")).await),
        every,
        "one that names another's address is told what every session is"
    );
    assert_eq!(
        judged(&senseable(&shared, None).await),
        every,
        "as is one that names none"
    );
    (shared.client, shared.client_started) = (Some(FENCED.0), Some(FENCED.1));
    assert_eq!(
        judged(&senseable(&shared, Some("BBBBBB")).await),
        (json!("fence"), vec![TERN]),
        "a session whose process began fenced is judged by that fence"
    );
    // A terminal of the person's, which is no session of any cell.
    runs_in(dir.path(), 70, TERMINAL);
    (shared.client, shared.client_started) = (Some(70), None);
    assert_eq!(
        judged(&senseable(&shared, None).await),
        (Value::Null, vec![TERN, SKIFF]),
        "the person's own login is told every unit, in no fence"
    );
    // A unit an agent started lands among the agents' own.
    runs_in(dir.path(), 71, "jobs.slice/jobs-work.slice/look.service");
    (shared.client, shared.client_started) = (Some(71), None);
    assert_eq!(
        judged(&senseable(&shared, Some("AAAAAA")).await),
        every,
        "an agent's process that is no session is told what every session is"
    );
    (shared.client, shared.client_started) = (None, None);
    assert_eq!(
        judged(&senseable(&shared, Some("AAAAAA")).await),
        every,
        "as is an asker the node can't name at all"
    );
}

#[tokio::test]
async fn a_source_is_said_only_to_an_asker_a_unit_of_it_is_open_to_each_unit_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut shared = sensing_node(dir.path());
    takes(&shared, LAPTOP);
    two_stand(dir.path(), &shared);
    let changes = vec![TERN, SKIFF];
    let strict = senseable(&shared, None).await;
    assert_eq!(names(&strict), ["cells", "changes", "machines"]);
    assert_eq!(open_of(&strict, "changes"), changes, "in the table's order");
    (shared.client, shared.client_started) = (Some(FENCED.0), Some(FENCED.1));
    let fenced = senseable(&shared, Some("BBBBBB")).await;
    assert_eq!(names(&fenced), ["cells", "changes", "disks", "machines"]);
    assert_eq!(open_of(&fenced, "disks"), ["disks/kestrel"]);
    let every = ["cells", "changes", "disks", "machines", "typed"];
    (shared.client, shared.client_started) = (Some(UNFENCED.0), Some(UNFENCED.1));
    let unfenced = senseable(&shared, Some("AAAAAA")).await;
    assert_eq!(names(&unfenced), every);
    assert_eq!(
        open_of(&unfenced, "changes"),
        changes,
        "a unit two lists name is said once"
    );
    runs_in(dir.path(), 70, TERMINAL);
    (shared.client, shared.client_started) = (Some(70), None);
    let person = senseable(&shared, None).await;
    assert_eq!(names(&person), every, "as the person is told");
    assert_eq!(open_of(&person, "typed"), ["typed/kestrel"]);
}

#[tokio::test]
async fn the_nodes_own_sources_are_said_to_every_asker_at_its_nodes_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = sensing_node(dir.path());
    let shut = senseable(&shared, None).await;
    takes(&shared, LAPTOP);
    let open = senseable(&shared, None).await;
    for said in [&shut, &open] {
        assert_eq!(open_of(said, "cells"), ["cells/skiff"]);
        assert_eq!(open_of(said, "machines"), ["machines/skiff"]);
    }
    let cells = &open["sources"]["cells"];
    assert_eq!(
        cells["units"],
        json!([
            ["NODE"],
            ["NODE", "MACHINE"],
            ["NODE", "MACHINE", "ADDRESS"]
        ]),
        "each depth a unit goes to, a level by the capitals it is written in"
    );
    assert_eq!(cells["fields"]["machine"], "name", "a name says so");
    assert!(
        cells["fields"]["state"].is_array(),
        "a word of a list says its list"
    );
    let machines = &open["sources"]["machines"];
    assert_eq!(machines["fields"]["sessions"], "count");
    for source in [cells, machines] {
        assert!(source["about"].is_string(), "each says what it is");
        let fields = source["fields"].as_object().expect("fields by name");
        let means = source["means"].as_object().expect("sentences by field");
        assert!(
            means.keys().all(|field| fields.contains_key(field)),
            "and only a field it has is said what it means"
        );
    }
}

#[tokio::test]
async fn a_source_of_the_table_is_said_in_the_tables_own_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut shared = sensing_node(dir.path());
    takes(&shared, LAPTOP);
    runs_in(dir.path(), 70, TERMINAL);
    (shared.client, shared.client_started) = (Some(70), None);
    let said = senseable(&shared, None).await;
    assert_eq!(
        said["sources"]["disks"],
        json!({
            "units": [[["kestrel", "osprey"], "name"]],
            "fields": {"used": "count", "state": ["full", "ok"]},
            "about": "A disk of a machine, by its mount's name.",
            "means": {"used": "the percent of it in use, 0 to 100"},
            "open": ["disks/kestrel"],
        }),
        "its sentences with it, and a field's words as they sort"
    );
    assert_eq!(
        said["sources"]["typed"],
        json!({"units": [[["kestrel"], "id"]], "fields": {"chars": "count"},
               "open": ["typed/kestrel"]}),
        "a source that says no sentence is said without one"
    );
}

#[tokio::test]
async fn a_unit_of_a_source_nothing_says_comes_with_what_is_open_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = sensing_node(dir.path());
    takes(&shared, r#"{"open": ["tides/harbour"]}"#);
    let said = senseable(&shared, None).await;
    assert_eq!(said["sources"]["tides"], json!({"open": ["tides/harbour"]}),);
}

#[tokio::test]
async fn changes_says_every_field_a_line_of_it_may_hold_and_what_each_means() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = sensing_node(dir.path());
    takes(&shared, LAPTOP);
    let said = senseable(&shared, None).await;
    let changes = &said["sources"]["changes"];
    assert_eq!(
        changes["units"],
        json!([
            ["HOST", "OWNER", "NAME"],
            ["HOST", "OWNER", "NAME", "NUMBER"]
        ]),
    );
    let fields = changes["fields"].as_object().expect("fields by name");
    let means = changes["means"].as_object().expect("sentences by field");
    assert_eq!(fields["failing"], "count");
    assert_eq!(fields["head"], "hex");
    assert_eq!(fields["updated"], "time");
    assert_eq!(fields["failed"], "names");
    assert!(fields["state"].is_array(), "a word of a list says its list");
    let held: Vec<&String> = fields.keys().collect();
    let explained: Vec<&String> = means.keys().collect();
    assert_eq!(
        held, explained,
        "and each field is said what it means, no other"
    );
    for (field, sentence) in means {
        let sentence = sentence.as_str().expect("a sentence");
        assert!(sentence.len() <= 240, "{field} within a table's own bound");
    }
}

/// What a node says is wanted of one source and refused.
fn counted(sessions: u64, shut: u64, unshaped: u64, fields: &Value) -> Value {
    json!({
        "sessions": sessions,
        "shut": shut,
        "unshaped": unshaped,
        "fields": fields,
    })
}

// A session refused a sense was the only one to know it, so a source
// or a field came to a table by a guess at what would be wanted. The
// node says what its sessions want and are refused to whoever asks
// what may be sensed, counted from what it holds as it is asked.
#[tokio::test]
async fn what_is_wanted_and_refused_is_said_by_source_to_every_asker() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut shared = sensing_node(dir.path());
    takes(&shared, LAPTOP);
    let file = shared.sensing.file.as_deref().expect("its table's file");
    let (open, why) = Open::read(Some(file), &shared.runs.declarers);
    assert_eq!(why, None, "the node's table is taken");
    two_stand(dir.path(), &shared);
    shared.gather_senses_once(&open).await;
    let nothing = senseable(&shared, None).await;
    assert_eq!(
        nothing.get("unmet"),
        None,
        "where nothing is refused the answer says no such thing"
    );
    let wanted = [
        "builds/shop/main on=state",
        "disks/kestrel/root on=heat",
        "disks/kestrel/root/deep",
        "changes/git.example/jsama/tern",
    ];
    let store = &shared.store;
    store.start_here("aaaaaa", presence("AAAAAA", Some(UNFENCED), &wanted), true);
    let typed = ["typed/kestrel/3", "builds/shop/main", "not a sense"];
    store.start_here("bbbbbb", presence("BBBBBB", Some(FENCED), &typed), true);
    // One strictly fenced reads what a stranger wrote, so no word of
    // its choosing is said: a source nothing says, or a field.
    let stranger = (66, 700);
    runs_pi(dir.path(), stranger, "cccccc", "PI_SANDBOX=strict\0");
    let spelled = ["readthis/now", "disks/kestrel/root on=dothis"];
    store.start_here("cccccc", presence("CCCCCC", Some(stranger), &spelled), true);
    shared.gather_senses_once(&open).await;
    let unmet = json!({
        "builds": counted(2, 2, 0, &json!({})),
        "disks": counted(2, 1, 1, &json!({"heat": 1})),
        "typed": counted(1, 1, 0, &json!({})),
    });
    let strict = senseable(&shared, None).await;
    assert_eq!(strict["fence"], "strict");
    assert_eq!(
        strict["unmet"], unmet,
        "a source no table says, a unit shut by a fence, a unit of no shape and a field its \
         source lacks, and nothing of the sense that was taken or the one that is none"
    );
    assert!(
        !names(&strict).contains(&"builds"),
        "a source wanted that nothing says is absent from the sources: one to add"
    );
    runs_in(dir.path(), 70, TERMINAL);
    (shared.client, shared.client_started) = (Some(70), None);
    assert_eq!(
        senseable(&shared, None).await["unmet"],
        unmet,
        "the person is told the same, and no unit, address or session is said to either"
    );
    // A sense its session says no longer is counted no more.
    store.start_here("aaaaaa", presence("AAAAAA", Some(UNFENCED), &[]), true);
    shared.gather_senses_once(&open).await;
    assert_eq!(
        senseable(&shared, None).await["unmet"],
        json!({
            "builds": counted(1, 1, 0, &json!({})),
            "disks": counted(1, 1, 0, &json!({})),
            "typed": counted(1, 1, 0, &json!({})),
        }),
        "nothing is kept of what was counted before"
    );
}

// A machine's lay may be sensed, so what may be sensed says its
// three fields, what each holds and what each means.
#[tokio::test]
async fn a_machines_lay_is_said_as_fields_that_may_be_sensed_and_what_each_means() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = sensing_node(dir.path());
    let open = senseable(&shared, None).await;
    let machines = &open["sources"]["machines"];
    assert_eq!(
        machines["fields"]["lay"],
        json!(["laid", "waiting", "followed", "stopped"]),
        "a lay stands in one of four words"
    );
    for field in ["layhold", "laywhy"] {
        assert_eq!(machines["fields"][field], "name", "{field} is a name");
    }
    for field in ["lay", "layhold", "laywhy"] {
        assert!(
            machines["means"][field].is_string(),
            "{field} is said what it means"
        );
    }
}
