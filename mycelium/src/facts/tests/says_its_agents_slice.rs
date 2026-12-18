//! The tests of what a machine says of its agents' slice: what its
//! kernel counts of the group its account's service manager keeps
//! for agents, when a machine says nothing of it, and how such a
//! word is read when another node says it.

use std::path::Path;

use serde_json::{Value, json};

use super::super::{Sources, measure};
use super::notes_what_it_reads_as_none::noted;
use super::says_what_it_was_built_from::heard_from_text;

/// The group of the service manager of the account a node runs as.
const MANAGER: &str = "user.slice/user-1000.slice/user@1000.service";

/// What a kernel says of the processor time a group has used: some
/// 95,336 seconds in all.
const CPU: &str = "usage_usec 95335783765\nuser_usec 85320543355\nsystem_usec 10015240409\n";

/// What a kernel says of the memory a group uses now: some 53 GB.
const MEMORY: &str = "53278404608\n";

/// The node's own group as its kernel says it, where the node is a
/// service of the manager at `manager`.
fn a_service_of(manager: &str) -> String {
    format!("0::/{manager}/app.slice/mycelium.service\n")
}

/// What is measured of a machine whose kernel, under `home`, says
/// the node's own group as `own` and holds the group `group` below
/// where groups are mounted, saying each of `counts` under its name.
fn a_kernel_saying(home: &Path, own: &str, group: &str, counts: &[(&str, &str)]) -> Sources {
    let (procs, cgroups) = (home.join("proc"), home.join("cgroup"));
    std::fs::create_dir_all(procs.join("self")).expect("the kernel's folder");
    std::fs::write(procs.join("self").join("cgroup"), own).expect("the node's own group");
    let group = cgroups.join(group);
    std::fs::create_dir_all(&group).expect("the group");
    for (name, said) in counts {
        std::fs::write(group.join(name), said).expect("what its kernel counts");
    }
    Sources {
        procs,
        cgroups,
        ..Sources::nowhere()
    }
}

/// The agents' slice of the manager at [`MANAGER`].
fn slice() -> String {
    format!("{MANAGER}/agents.slice")
}

/// A machine's record, measured from `sources`.
fn record(sources: &Sources) -> Value {
    serde_json::to_value(measure("tern", sources)).expect("a machine's record")
}

/// What a machine whose kernel, in a folder of its own, says the
/// node's own group as `own` and `counts` of the group `group` says
/// of its agents' slice, less when it was read; null where it says
/// nothing.
fn said_of(own: &str, group: &str, counts: &[(&str, &str)]) -> Value {
    let home = tempfile::tempdir().expect("a folder");
    let mut said = record(&a_kernel_saying(home.path(), own, group, counts))["agents_slice"].take();
    if let Some(said) = said.as_object_mut() {
        said.remove("at");
    }
    said
}

// A machine whose node runs under its account's service manager says
// what its kernel counts of that manager's agents' slice, as the
// kernel says them and with when they were read, which is when the
// machine was measured: the processor time since the slice began and
// the memory it uses now.
#[test]
fn a_machine_says_what_its_kernel_counts_of_its_agents_slice_and_when() {
    let home = tempfile::tempdir().expect("a folder");
    let counts = [("cpu.stat", CPU), ("memory.current", MEMORY)];
    let sources = a_kernel_saying(home.path(), &a_service_of(MANAGER), &slice(), &counts);
    let machine = record(&sources);
    assert_eq!(
        machine["agents_slice"],
        json!({
            "at": machine["measured_at"],
            "cpu_usec": 95_335_783_765_u64,
            "memory_bytes": 53_278_404_608_u64,
        }),
        "the counts of the slice below the manager its node runs under"
    );
}

// A machine that keeps no such slice says nothing of it, never
// nought: one whose node runs under no account's manager, though a
// group of the slice's name stands elsewhere; one whose manager
// keeps no slice for agents; one whose kernel names the node a
// group that climbs; and one whose kernel says no boot at all, as a
// Mac's. Nor does one whose slice says only one of the two counts,
// or says one as no count.
#[test]
fn a_machine_that_keeps_no_agents_slice_or_counts_half_of_it_says_nothing_of_it() {
    let whole = [("cpu.stat", CPU), ("memory.current", MEMORY)];
    let said = json!({"cpu_usec": 95_335_783_765_u64, "memory_bytes": 53_278_404_608_u64});
    let own = a_service_of(MANAGER);
    assert_eq!(
        said_of(&own, &slice(), &whole),
        said,
        "a slice counted whole"
    );
    for (why, own, group) in [
        (
            "a node under no account's manager",
            "0::/system.slice/mycelium.service\n".to_owned(),
            "system.slice/agents.slice".to_owned(),
        ),
        (
            "a manager that keeps no such slice",
            own.clone(),
            MANAGER.to_owned(),
        ),
        (
            "a group that climbs",
            format!("0::/../{MANAGER}/app.slice/mycelium.service\n"),
            slice(),
        ),
        (
            "a kernel that names the node no group",
            String::new(),
            slice(),
        ),
    ] {
        assert_eq!(said_of(&own, &group, &whole), Value::Null, "{why}");
    }
    for (why, counts) in [
        ("no memory counted", &[("cpu.stat", CPU)][..]),
        (
            "no processor time counted",
            &[("memory.current", MEMORY)][..],
        ),
        (
            "a processor count with no time used in all",
            &[("cpu.stat", "user_usec 7\n"), ("memory.current", MEMORY)][..],
        ),
        (
            "memory said as no count",
            &[("cpu.stat", CPU), ("memory.current", "max\n")][..],
        ),
    ] {
        assert_eq!(said_of(&own, &slice(), counts), Value::Null, "{why}");
    }
    assert_eq!(
        record(&Sources::nowhere())["agents_slice"],
        Value::Null,
        "no kernel's folder at all"
    );
}

// What another node says of a machine's agents' slice is kept and
// said again as it was heard. A word in no shape known here, or
// past reading, is read as none said, costs the record nothing else
// and is noted for the log; one known, and null, are not noted.
#[test]
fn an_agents_slice_heard_is_said_again_and_one_in_no_shape_known_is_noted_as_none_said() {
    let key = "agents_slice";
    let whole = json!({"at": "2026-12-18T04:30:00Z", "cpu_usec": 7, "memory_bytes": 9});
    kept_as_it_was_said(key, &whole);
    let unknown = [
        json!(7).to_string(),
        json!(["2026-12-18T04:30:00Z", 7, 9]).to_string(),
        json!({"cpu_usec": 7, "memory_bytes": 9}).to_string(),
        json!({"at": "2026-12-18T04:30:00Z", "cpu_usec": "many", "memory_bytes": 9}).to_string(),
        json!({"at": "2026-12-18T04:30:00Z", "cpu_usec": 7, "memory_bytes": -9}).to_string(),
        "1e999".to_owned(),
    ];
    read_as_none_said(key, &unknown);
}

/// Holds `whole`, a word under `key` in the shape known here, to
/// being kept as it was said, and it and null to being noted under
/// no key.
pub(super) fn kept_as_it_was_said(key: &str, whole: &Value) {
    assert_eq!(
        heard_from_text(key, &whole.to_string()),
        *whole,
        "a word in the shape known here is kept as it was said"
    );
    for known in [whole.to_string(), "null".to_owned()] {
        let read = noted(key, &known);
        assert!(
            read.is_empty(),
            "{known} is read whole, and was noted: {read:?}"
        );
    }
}

/// Holds each of `words`, a word under `key` in no shape known
/// here or past reading, to being read as none said, costing the
/// record nothing else, and to being noted under `key` alone.
pub(super) fn read_as_none_said(key: &str, words: &[String]) {
    for unknown in words {
        assert_eq!(
            heard_from_text(key, unknown),
            Value::Null,
            "{unknown} is no word known here, and the machine is read all the same"
        );
        assert_eq!(
            noted(key, unknown),
            [key],
            "{unknown} is noted as none said"
        );
    }
}
