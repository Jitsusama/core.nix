//! What a machine's line says of its system, its harness, its node
//! and its disks, from what the node's record of the machine already
//! holds: a cell that waits on a machine's update, on a harness laid
//! there, on its node's start or on its disk filling senses the
//! machine and is told, where it once asked the node for every
//! machine again and again. A field the record lacks is left unsaid,
//! and a disk is said in steps of five that move only once it stands
//! a whole step from the one last said.

use std::time::Duration;

use super::*;
use crate::facts;
use crate::sense::kept;
use crate::store::Change;

/// The commit tern's system was built from.
const SYSTEM: &str = "5f9f7f0e3a271bc2c2f9a9bee12e1e24c2c6b0cf";

/// The commit of the harness tern's sessions start under.
const HARNESS: &str = "23b03447dadd2882886346a90d34cf1f9741b31d";

/// The second tern's node's build was committed at.
const REVISION: i64 = 1_797_561_405;

/// The second tern's node started.
const STARTED: i64 = 1_797_566_149;

/// When tern's last update ended.
const UPDATED: &str = "2026-12-18T03:49:04Z";

/// The machine `name` as its record says it: what a measure from
/// nowhere finds, no disk among it, with `more` laid over it.
fn machine(name: &str, more: &Value) -> facts::Machine {
    let measured = facts::measure(name, &facts::Sources::nowhere());
    let mut said = serde_json::to_value(measured).expect("a machine as its record says it");
    let said_of = said.as_object_mut().expect("a record is an object");
    for lacked in ["disk", "disk_free", "work_disk"] {
        said_of.remove(lacked);
    }
    for (key, value) in more.as_object().expect("what is laid over is an object") {
        said_of.insert(key.clone(), value.clone());
    }
    serde_json::from_value(said).expect("a machine's record")
}

/// What tern's record says of its system, its harness and its node.
fn built() -> Value {
    json!({
        "built_from": {"commit": SYSTEM, "since": 1_797_565_734},
        "starts_under": {"commit": HARNESS, "since": 1_797_566_207},
        "revision": REVISION,
        "node": {"since": STARTED, "seconds": 600},
        "updated": {"applied": "now", "at": UPDATED, "step": "done"},
    })
}

/// `second` as a field holds a time.
fn time(second: i64) -> String {
    jiff::Timestamp::from_second(second)
        .expect("a second a time holds")
        .to_string()
}

/// What AAAAAA was last told `unit` holds at the node of `shared`.
fn fields_told<S: Store>(shared: &Shared<S>, unit: &str) -> Value {
    let records = read(&shared.sensing.tray, 0);
    let told = |record: &Value| record["told"].as_array().cloned().unwrap_or_default();
    let mut of_unit = records.iter().flat_map(told);
    let last = of_unit.rfind(|told| told["unit"] == unit);
    last.map_or(Value::Null, |told| told["fields"].clone())
}

/// A node, skiff's, whose cell AAAAAA senses every machine it lists.
fn sensing(dir: &Path) -> (Shared<Memory>, i64) {
    let shared = node(dir);
    let mark = jiff::Timestamp::now().as_millisecond();
    shared.sensing.tray.stand(&one(&["machines/skiff"]), mark);
    (shared, mark)
}

/// Keeps `machine` in the store of `shared` as its record.
fn kept_as<S: Store>(shared: &Shared<S>, machine: &facts::Machine) {
    shared.store.put_machine(machine).expect("its record");
}

// A cell that waits on a laptop's update or a harness's lay polled
// the node for every machine: the node already holds what each was
// built from, so the machine's line says it and the cell is told.
#[tokio::test]
async fn a_machine_is_said_with_what_its_record_holds_of_its_system_node_and_disks() {
    let dir = tempfile::tempdir().expect("a folder");
    let (shared, mark) = sensing(dir.path());
    let mut said = built();
    said["disk"] = json!(1000);
    said["disk_free"] = json!(280);
    said["work_disk"] = json!({"size": 2000, "free": 1300});
    kept_as(&shared, &machine("tern", &said));
    kept_as(&shared, &machine("wren", &json!({})));
    shared.say_kept_asking_by(|| mark).await;
    assert_eq!(
        fields_told(&shared, "machines/skiff/tern"),
        json!({
            "reach": "unreachable", "sessions": "0",
            "system": SYSTEM, "harness": HARNESS, "updated": UPDATED,
            "revision": time(REVISION), "started": time(STARTED),
            "disk": "70", "workdisk": "35",
        }),
        "wanted each field tern's record holds said, a disk as hundredths in use by fives"
    );
    assert_eq!(
        fields_told(&shared, "machines/skiff/wren"),
        json!({"reach": "unreachable", "sessions": "0"}),
        "wanted no field said of what wren's record lacks"
    );
}

// The node's own machine is the one a cell on it most often waits
// on: its line says what its minute's measure found, ready as before.
#[tokio::test]
async fn the_nodes_own_machine_is_said_with_what_its_measure_found() {
    let dir = tempfile::tempdir().expect("a folder");
    let (shared, mark) = sensing(dir.path());
    let skiff = machine("skiff", &built());
    *shared.measured.lock().expect("the measure kept") = Some(skiff);
    shared.say_kept_asking_by(|| mark).await;
    assert_eq!(
        fields_told(&shared, "machines/skiff/skiff"),
        json!({
            "reach": "ready", "sessions": "0",
            "system": SYSTEM, "harness": HARNESS, "updated": UPDATED,
            "revision": time(REVISION), "started": time(STARTED),
        }),
        "wanted the node's own machine said ready, with what its measure found"
    );
}

// The tray refuses whole a line that holds one thing out of shape,
// so a word of a record that is no time would cost a machine its
// line: that field is left unsaid and the rest said.
#[tokio::test]
async fn a_word_of_the_record_in_no_shape_a_field_holds_is_left_unsaid_alone() {
    let dir = tempfile::tempdir().expect("a folder");
    let (shared, mark) = sensing(dir.path());
    let mut said = built();
    said["updated"] = json!({"at": "soon", "step": "done"});
    kept_as(&shared, &machine("tern", &said));
    shared.say_kept_asking_by(|| mark).await;
    let told = fields_told(&shared, "machines/skiff/tern");
    assert_eq!(
        (&told["system"], &told["reach"]),
        (&json!(SYSTEM), &json!("unreachable")),
        "wanted the line said with what is in shape"
    );
    assert_eq!(
        told.get("updated"),
        None,
        "wanted no time said of a word that is none"
    );
}

// A disk that rests at a step's edge would move its line at each
// look: a step moves only once the disk stands a whole step of five
// from the one last said, up or down, whoever has the lists said.
#[tokio::test]
async fn a_disk_is_said_by_fives_and_moves_once_a_whole_step_from_the_last_said() {
    let dir = tempfile::tempdir().expect("a folder");
    let (shared, mark) = sensing(dir.path());
    let stood = [
        (280, "70", "72 in use is said as 70"),
        (320, "70", "68 stands under a step from 70"),
        (350, "65", "65 stands a whole step under 70"),
        (310, "65", "69 stands under a step from 65"),
        (300, "70", "70 stands a whole step over 65"),
        (240, "75", "76 stands a whole step over 70"),
        (600, "40", "40 is said as it stands, many steps under"),
    ];
    for (look, (free, said, why)) in (0_i64..).zip(stood) {
        let tern = json!({"disk": 1000, "disk_free": free});
        kept_as(&shared, &machine("tern", &tern));
        shared.say_kept_asking_by(|| mark + look * 1_000).await;
        assert_eq!(
            fields_told(&shared, "machines/skiff/tern")["disk"],
            json!(said),
            "{why}"
        );
    }
}

/// The node of `shared` started again over what its tray rested in
/// `dir`, reading a table that opens nothing, AAAAAA saying its
/// sense again at `now`: with the count its tray stood at once that
/// was taken.
fn started_again(shared: &Shared<Memory>, dir: &Path, now: i64) -> (Shared<Memory>, u64) {
    shared.sensing.tray.rest().expect("it rests");
    let again = node(dir);
    again.sensing.opened(&Open::shut());
    again.sensing.tray.stand(&one(&["machines/skiff"]), now);
    let count = again.sensing.tray.seq();
    (again, count)
}

/// Each unit AAAAAA was told `field` moved of after `count` at the
/// node of `shared`, with what it was told the field holds.
fn told_moved(shared: &Shared<Memory>, count: u64, field: &str) -> Vec<(Value, Value)> {
    let records = read(&shared.sensing.tray, count);
    let told = |record: &Value| record["told"].as_array().cloned().unwrap_or_default();
    let moved = |told: &Value| {
        let after = told["seq"].as_u64()? > count;
        (after && told["changed"].as_array()?.contains(&json!(field))).then_some(())
    };
    let of_field = records.iter().flat_map(told);
    of_field
        .filter(|told| moved(told).is_some())
        .map(|told| (told["unit"].clone(), told["fields"][field].clone()))
        .collect()
}

// A node that started again let go of each machine's line that
// rested, the table it reads naming no source of its own, and kept
// no step: so a start said every machine anew and each cell holding
// its disk was told a move that never was. What rested of a machine
// is taken up, and its first reading settles against the step that
// rested, so only a disk a whole step from that is told.
#[tokio::test]
async fn a_node_that_starts_again_tells_a_disk_only_a_whole_step_from_the_one_it_rested() {
    let dir = tempfile::tempdir().expect("a folder");
    let (shared, mark) = sensing(dir.path());
    let unit = "machines/skiff/tern";
    let tern = |free: u64| machine("tern", &json!({"disk": 1000, "disk_free": free}));
    for (look, free) in (0_i64..).zip([240, 280]) {
        kept_as(&shared, &tern(free));
        shared.say_kept_asking_by(|| mark + look * 1_000).await;
    }
    assert_eq!(
        fields_told(&shared, unit)["disk"],
        json!("75"),
        "72 stands under a step from the 75 said of 76"
    );
    let (again, count) = started_again(&shared, dir.path(), mark + 2_000);
    kept_as(&again, &tern(280));
    again.say_kept_asking_by(|| mark + 2_000).await;
    for field in ["disk", "reach", "sessions"] {
        assert_eq!(
            told_moved(&again, count, field),
            [],
            "wanted no cell told {field} moved of a machine that stood as it was at the start"
        );
    }
    assert_eq!(
        fields_told(&again, unit)["disk"],
        json!("75"),
        "wanted 72 still said as 75, the step that rested"
    );
    let (once_more, count) = started_again(&again, dir.path(), mark + 3_000);
    kept_as(&once_more, &tern(190));
    once_more.say_kept_asking_by(|| mark + 3_000).await;
    assert_eq!(
        told_moved(&once_more, count, "disk"),
        [(json!(unit), json!("80"))],
        "wanted a disk that filled a whole step while the node was down told at its start"
    );
    assert_eq!(
        told_moved(&once_more, count, "reach"),
        [],
        "wanted tern's reach, which stood, told to nobody"
    );
}

// What rests is the node's own file, yet it is read back as a line
// is taken: a unit that is no machine whole, a field the source has
// none of or a value its field can't hold keeps nothing, so a file
// written by another hand gives a cell no word a line couldn't.
#[test]
fn what_rested_of_a_machine_is_kept_only_in_the_shape_a_line_leaves() {
    let tern = "machines/skiff/tern";
    // A tray started over `rested`, the one unit its file holds, as
    // having moved at the count the file stands at.
    let started_over = |rested: &Value| {
        let dir = tempfile::tempdir().expect("a folder");
        let unit = rested["unit"].as_str().expect("a unit");
        let planted = json!({"seq": 1, "units": [rested], "moved": {unit: 1}});
        fs::write(dir.path().join(FILE), planted.to_string()).expect("planted");
        let (tray, why) = Tray::at(Some(dir.path()));
        assert_eq!(
            (why, tray.unrested()),
            (None, false),
            "the file is a tray's, and holds what the tray does"
        );
        tray.opened(&Open::shut());
        tray
    };
    // Whether AAAAAA, sensing tern at a node started over `fields`
    // resting of it, is told tern's sessions moved as the node first
    // says it, ready and with the three sessions that rested.
    let told_sessions_moved = |fields: &Value| {
        let tray = started_over(&json!({"unit": tern, "fields": fields}));
        tray.stand(&one(&[tern]), 1_000);
        let count = tray.seq();
        let ready = json!({"unit": tern, "fields": {"reach": "ready", "sessions": 3}});
        let found = said(&tray, "machines", &[ready], 61);
        assert_eq!(
            (found.refused, found.unwanted),
            (0, 0),
            "the node's line of tern is taken"
        );
        let records = read(&tray, count);
        let told = records.first().and_then(|record| record["told"].as_array());
        let told = told.and_then(|told| told.last());
        let moved = told.and_then(|told| told["changed"].as_array());
        moved.is_some_and(|moved| moved.contains(&json!("sessions")))
    };
    assert!(
        !told_sessions_moved(&json!({"reach": "stopped", "sessions": "3"})),
        "wanted a line as it was said kept, so its sessions, which stood, told to nobody"
    );
    for (field, held, why) in [
        ("reach", json!("gone"), "a word its field holds none of"),
        ("tide", json!("high"), "a field the source has none of"),
        ("disk", json!("seventy"), "a count that is none"),
        ("disk", json!("070"), "a count no line writes so"),
        ("disk", json!(["70", "75"]), "two values in one field"),
        ("system", json!("main"), "a commit that is no hex"),
    ] {
        let mut fields = json!({"sessions": "3"});
        fields[field] = held;
        assert!(
            told_sessions_moved(&fields),
            "wanted nothing kept of {why}, so tern said as new"
        );
    }
    let skiff = started_over(&json!({"unit": "machines/skiff", "fields": {"sessions": "3"}}));
    assert!(
        skiff.unrested(),
        "wanted nothing kept of a unit that is no machine whole, so its file is to be written anew"
    );
}

// A machine's record lacks its disk for a look, as before its node
// has said one to a node just started: the step last said stands
// through it, where it was once forgotten and the disk said anew.
#[tokio::test]
async fn a_disk_unread_for_a_look_keeps_the_step_last_said_of_it() {
    let dir = tempfile::tempdir().expect("a folder");
    let (shared, mark) = sensing(dir.path());
    let read_as = [
        json!({"disk": 1000, "disk_free": 240}),
        json!({}),
        json!({"disk": 1000, "disk_free": 280}),
    ];
    for (look, tern) in (0_i64..).zip(&read_as) {
        kept_as(&shared, &machine("tern", tern));
        shared.say_kept_asking_by(|| mark + look * 1_000).await;
    }
    assert_eq!(
        fields_told(&shared, "machines/skiff/tern")["disk"],
        json!("75"),
        "wanted 72 said as 75 still, the step said before its disk went unread"
    );
}

// A machine's update is a move of its record, which the node says
// as it comes: the cell is told the commit with no minute passing.
#[tokio::test]
async fn a_machines_new_system_is_told_as_its_record_moves_with_no_minute_passing() {
    let dir = tempfile::tempdir().expect("a folder");
    let (shared, _) = sensing(dir.path());
    let saying = tokio::spawn(shared.clone().say_unread());
    let mut moves = shared.sensing.tray.moves();
    kept_as(&shared, &machine("tern", &built()));
    shared.changed(Change::Machine("tern".to_owned()));
    let looking = async {
        while fields_told(&shared, "machines/skiff/tern")["system"] != json!(SYSTEM) {
            moves.changed().await.expect("the tray tells of its moves");
        }
    };
    let waited = tokio::time::timeout(Duration::from_secs(30), looking).await;
    saying.abort();
    assert!(
        waited.is_ok(),
        "wanted tern's system told as its record moved, of {}",
        fields_told(&shared, "machines/skiff/tern")
    );
}

// The node says these lines itself, and a line out of shape is
// refused whole: each new field is held as a value a term compares
// with, a commit as its hex, a time to the second, a disk as a count.
#[test]
fn a_machines_line_holds_a_commit_a_time_and_a_disk_as_values() {
    let line = json!({"unit": "machines/tern/skiff", "fields": {
        "system": SYSTEM, "harness": HARNESS, "updated": "2026-12-18T03:49:04.5Z",
        "revision": time(REVISION), "started": time(STARTED), "disk": 70, "workdisk": 35,
    }});
    let said = kept::said(&line).expect("each field is one of the source's");
    let held = |field: &str| said.fields.get(field).map(|held| held.join(","));
    assert_eq!(held("system").as_deref(), Some(SYSTEM), "a commit as said");
    assert_eq!(
        held("updated").as_deref(),
        Some(UPDATED),
        "a time is held to the second"
    );
    assert_eq!(held("workdisk").as_deref(), Some("35"), "a count as digits");
    for (field, value, why) in [
        ("system", json!("5F9F7F0"), "lowercase hex"),
        ("harness", json!("23b03"), "lowercase hex"),
        ("revision", json!(REVISION), "a time"),
        ("started", json!("2026-12-18"), "a time"),
        ("disk", json!("70"), "a count"),
    ] {
        let line = json!({"unit": "machines/tern/skiff", "fields": {field: value}});
        let refused = kept::said(&line).expect_err("refused");
        assert!(
            refused.contains(&format!("the field {field} holds")) && refused.contains(why),
            "wanted {field} refused as holding {why}: {refused}"
        );
    }
}

// A worker's node takes its maker's lines of the maker's machines,
// and the two take a new build an hour apart: a field the maker
// says that this build names none for is left out, where the line
// was once refused whole and the machine's reach went unsaid.
#[test]
fn a_field_this_build_names_none_for_is_left_out_and_the_line_taken() {
    let line = json!({"unit": "machines/tern/skiff", "fields": {
        "reach": "stopped", "tide": "high",
    }});
    let said = kept::said(&line).expect("a line a newer node says is taken");
    assert_eq!(
        said.fields.keys().collect::<Vec<_>>(),
        ["reach"],
        "wanted the field this build names kept and the other left out"
    );
}

// A sense that names a field is refused as it is said where no line
// could answer it, so a cell learns at once which fields a machine
// has and what each may hold.
#[test]
fn a_sense_of_a_machine_may_name_each_field_and_a_value_it_could_hold() {
    for said in [
        "machines/tern/skiff on=system,harness,updated",
        "machines/tern on=revision,started",
        "machines/tern/skiff on=disk disk=70,75,80,85,90,95,100",
        "machines/tern/skiff system=5f9f7f0e3a271bc2c2f9a9bee12e1e24c2c6b0cf",
        "machines/tern/skiff on=workdisk updated=2026-12-18T03:49:04Z",
    ] {
        let sense = Sense::parse(said).expect("a sense");
        assert_eq!(kept::answers(&sense), Ok(()), "{said}");
    }
    for (said, why) in [
        ("machines/tern/skiff system=main", "lowercase hex"),
        ("machines/tern/skiff updated=today", "a time"),
        ("machines/tern/skiff disk=full", "a count"),
    ] {
        let sense = Sense::parse(said).expect("a sense");
        let refused = kept::answers(&sense).expect_err("refused");
        assert!(
            refused.contains(why) && refused.contains("names none it could"),
            "{said}: {refused}"
        );
    }
}

/// The hold that went first on the harness laid for tern's sessions.
const HOLD: &str = "5e551011";

// A lay that stopped on a machine was said in its node's log alone,
// so the machine sat on an old harness unseen: its line says how its
// lay stands, which hold went first and why, and a harness laid anew
// is said with no hold and no cause standing over from the last.
#[tokio::test]
async fn a_machine_is_said_with_how_its_lay_stands_and_which_hold_went_first_and_why() {
    let dir = tempfile::tempdir().expect("a folder");
    let (shared, mark) = sensing(dir.path());
    let stopped = json!({"state": "stopped", "hold": HOLD, "at": UPDATED, "why": "ended"});
    kept_as(&shared, &machine("tern", &json!({"lay": stopped})));
    kept_as(&shared, &machine("wren", &json!({})));
    shared.say_kept_asking_by(|| mark).await;
    assert_eq!(
        fields_told(&shared, "machines/skiff/tern"),
        json!({
            "reach": "unreachable", "sessions": "0",
            "lay": "stopped", "layhold": HOLD, "laywhy": "ended",
        }),
        "wanted the lay said stopped, with the hold that went first and why"
    );
    assert_eq!(
        fields_told(&shared, "machines/skiff/wren"),
        json!({"reach": "unreachable", "sessions": "0"}),
        "wanted nothing said of a lay wren's record says none of"
    );
    let stood = [
        (json!({"state": "laid"}), ["laid", "_", "_"]),
        (
            json!({"state": "waiting", "hold": HOLD, "at": UPDATED}),
            ["waiting", HOLD, "_"],
        ),
        (
            json!({"state": "followed", "hold": HOLD, "at": UPDATED}),
            ["followed", HOLD, "_"],
        ),
    ];
    for (look, (lay, said)) in (1_i64..).zip(stood) {
        kept_as(&shared, &machine("tern", &json!({"lay": lay})));
        shared.say_kept_asking_by(|| mark + look * 1_000).await;
        let told = fields_told(&shared, "machines/skiff/tern");
        assert_eq!(
            json!([told["lay"], told["layhold"], told["laywhy"]]),
            json!(said),
            "wanted {lay} said whole, nothing standing over from the lay before"
        );
    }
}

// A lay's state is one of four words and its hold and its cause are
// names, so a term compares with each: a state that is none of the
// four is refused, as any line out of shape is.
#[test]
fn a_machines_line_holds_its_lay_as_a_word_and_its_hold_and_cause_as_names() {
    let line = json!({"unit": "machines/tern/skiff", "fields": {
        "lay": "stopped", "layhold": HOLD, "laywhy": "",
    }});
    let said = kept::said(&line).expect("each field is one of the source's");
    let held = |field: &str| said.fields.get(field).map(|held| held.join(","));
    assert_eq!(held("lay").as_deref(), Some("stopped"), "a state as said");
    assert_eq!(held("layhold").as_deref(), Some(HOLD), "a hold as a name");
    assert_eq!(held("laywhy").as_deref(), Some("_"), "no cause as no name");
    let line = json!({"unit": "machines/tern/skiff", "fields": {"lay": "gone"}});
    let refused = kept::said(&line).expect_err("refused");
    assert!(
        refused.contains("the field lay holds one of laid, waiting, followed, stopped"),
        "wanted a state that is none of the four refused: {refused}"
    );
}

// Whoever follows a harness laid on machines senses them for a lay
// that stopped, and is refused as it asks where it names a state no
// lay stands in.
#[test]
fn a_sense_of_a_machine_may_name_its_lay_and_a_state_it_could_stand_in() {
    for said in [
        "machines/tern on=lay",
        "machines/tern/skiff on=lay lay=stopped",
        "machines/tern/skiff on=lay,layhold,laywhy lay=laid,followed",
        "machines/tern/skiff laywhy=ended",
    ] {
        let sense = Sense::parse(said).expect("a sense");
        assert_eq!(kept::answers(&sense), Ok(()), "{said}");
    }
    let sense = Sense::parse("machines/tern/skiff lay=gone").expect("a sense");
    let refused = kept::answers(&sense).expect_err("refused");
    assert!(
        refused.contains("one of laid, waiting, followed, stopped")
            && refused.contains("names none it could"),
        "{refused}"
    );
}
