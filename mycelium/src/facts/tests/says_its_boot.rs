//! The tests of what a machine says of its boot: when its kernel
//! says it booted, what its network has carried since over the
//! interfaces its default routes leave by, and how such a word is
//! read when another node says it.

use std::path::Path;

use serde_json::{Value, json};

use super::super::{Machine, Sources, measure};
use super::says_what_it_was_built_from::{heard_from_text, held_first, said_with};

/// A kernel's word of when it booted: 16:48:05 UTC on 13 December
/// 2026.
const STAT: &str = "cpu  1 2 3 4 5 6 7 8 9 0\nbtime 1797180485\nprocesses 7\n";

/// The line a kernel's table of IPv4 routes opens with.
const COLUMNS: &str =
    "Iface\tDestination\tGateway \tFlags\tRefCnt\tUse\tMetric\tMask\t\tMTU\tWindow\tIRTT\n";

/// What a kernel counts of three interfaces: the loopback, and two
/// more, of which `ens4` received 100 bytes and sent 40, and `ens5`
/// received 7 and sent 3.
const COUNTS: &str = "\
Inter-|   Receive                                                |  Transmit
 face |bytes    packets errs drop fifo frame compressed multicast|bytes    packets errs drop
    lo:     900       9    0    0    0     0          0         0      900       9    0    0
  ens4:     100       2    0    0    0     0          0         0       40       1    0    0
  ens5:       7       1    0    0    0     0          0         0        3       1    0    0
";

/// A line of a kernel's table of IPv6 routes: one of no prefix, with
/// `flags`, that leaves by `by`.
fn default_v6(flags: &str, by: &str) -> String {
    let nought = "0".repeat(32);
    format!("{nought} 00 {nought} 00 {nought} 00000064 00000001 00000000 {flags} {by:>8}\n")
}

/// What is measured of a machine whose kernel's folder, under
/// `home`, holds `files`, each under its name there.
fn a_kernel_saying(home: &Path, files: &[(&str, &str)]) -> Sources {
    let procs = home.join("proc");
    for (name, said) in files {
        let file = procs.join(name);
        let folder = file.parent().expect("the folder it is in");
        std::fs::create_dir_all(folder).expect("the kernel's folder");
        std::fs::write(&file, said).expect("what its kernel says");
    }
    Sources {
        procs,
        ..Sources::nowhere()
    }
}

/// What a machine measured from `sources` says of its boot, as its
/// record holds it; null where it says nothing.
fn booted(sources: &Sources) -> Value {
    let machine = serde_json::to_value(measure("tern", sources)).expect("a machine's record");
    machine["booted"].clone()
}

// A machine says the second its kernel booted, and the bytes it has
// received and sent since over the interface its default route
// leaves by: not over the loopback, nor over an interface that only
// a route to one address, or a default route that is down, leaves
// by.
#[test]
fn a_machine_says_when_it_booted_and_what_its_way_out_has_carried_since() {
    let home = tempfile::tempdir().expect("a folder");
    let routes = format!(
        "{COLUMNS}\
         ens4\t00000000\t0101800A\t0003\t0\t0\t100\t00000000\t0\t0\t0\n\
         ens5\t0101800A\t00000000\t0005\t0\t0\t100\tFFFFFFFF\t0\t0\t0\n\
         ens5\t00000000\t0101800A\t0002\t0\t0\t100\t00000000\t0\t0\t0\n"
    );
    let sources = a_kernel_saying(
        home.path(),
        &[
            ("stat", STAT),
            ("net/route", routes.as_str()),
            ("net/dev", COUNTS),
        ],
    );
    assert_eq!(
        booted(&sources),
        json!({"at": "2026-12-13T16:48:05Z", "received": 100, "sent": 40}),
        "the boot's second, and the bytes of the one interface that leads out"
    );
}

// A machine with a default route of each family sums what each one's
// interface carried, and counts an interface both leave by once. The
// default route a kernel keeps on its loopback, which is how it
// refuses, adds nothing, up or not.
#[test]
fn the_ways_out_of_both_families_are_summed_and_each_interface_is_counted_once() {
    let home = tempfile::tempdir().expect("a folder");
    let routes = format!("{COLUMNS}ens4\t00000000\t0101800A\t0003\t0\t0\t100\t00000000\t0\t0\t0\n");
    let routes_v6 = [
        default_v6("00000003", "ens4"),
        default_v6("00000003", "ens5"),
        default_v6("00200200", "lo"),
        default_v6("00000001", "lo"),
    ]
    .concat();
    let sources = a_kernel_saying(
        home.path(),
        &[
            ("stat", STAT),
            ("net/route", routes.as_str()),
            ("net/ipv6_route", routes_v6.as_str()),
            ("net/dev", COUNTS),
        ],
    );
    assert_eq!(
        booted(&sources),
        json!({"at": "2026-12-13T16:48:05Z", "received": 107, "sent": 43}),
        "ens4 once and ens5 once, and nothing of the loopback"
    );
}

// A machine with no default route says when it booted and nothing
// of bytes, each key left out and neither said as nought; one whose
// kernel says no boot time, as a Mac's does, says nothing of its
// boot at all.
#[test]
fn a_machine_with_no_way_out_says_its_boot_alone_and_one_with_no_boot_time_says_nothing() {
    let home = tempfile::tempdir().expect("a folder");
    let alone = a_kernel_saying(
        home.path(),
        &[("stat", STAT), ("net/route", COLUMNS), ("net/dev", COUNTS)],
    );
    assert_eq!(
        booted(&alone),
        json!({"at": "2026-12-13T16:48:05Z"}),
        "no way out, so no count is said, and none as nought"
    );
    let elsewhere = tempfile::tempdir().expect("a folder");
    let untold = a_kernel_saying(
        elsewhere.path(),
        &[("stat", "cpu  1 2 3 4\n"), ("net/dev", COUNTS)],
    );
    assert_eq!(
        (booted(&untold), booted(&Sources::nowhere())),
        (Value::Null, Value::Null),
        "a kernel that says no boot time, and no kernel's folder at all"
    );
}

// What another node says of a machine's boot is kept and said again
// as it was heard; a word in no shape known here is read as none
// said, and costs the record nothing else.
#[test]
fn a_boot_heard_is_said_again_and_one_in_no_shape_known_costs_the_record_only_itself() {
    let heard = |word: Value| {
        let mut said =
            serde_json::to_value(measure("tern", &Sources::nowhere())).expect("a machine's record");
        said["booted"] = word;
        let machine: Machine = serde_json::from_value(said).expect("a record that is read");
        let again = serde_json::to_value(&machine).expect("the record said again");
        (machine.name, again["booted"].clone())
    };
    let whole = json!({"at": "2026-12-13T16:48:05Z", "received": 100, "sent": 40});
    let alone = json!({"at": "2026-12-13T16:48:05Z"});
    assert_eq!(
        [heard(whole.clone()), heard(alone.clone())],
        [("tern".to_owned(), whole), ("tern".to_owned(), alone)],
        "a word in the shape known here is kept as it was said"
    );
    for unknown in [
        json!(1_797_180_485),
        json!({"received": 100, "sent": 40}),
        json!({"at": "2026-12-13T16:48:05Z", "received": "many"}),
    ] {
        assert_eq!(
            heard(unknown.clone()),
            ("tern".to_owned(), Value::Null),
            "{unknown} is no word known here, and the machine is read all the same"
        );
    }
}

// A record read from the text a node sends keeps the rest of a
// machine whose word of its boot can't be read at all: a number past
// any counted, or a word nested deeper than is read, is none said,
// as a word in no shape known here is.
#[test]
fn a_boot_that_cant_be_read_at_all_costs_a_record_read_from_text_only_itself() {
    let kept = |word: &str| heard_from_text("booted", word);
    let whole = json!({"at": "2026-12-13T16:48:05Z", "received": 100, "sent": 40});
    assert_eq!(
        kept(&whole.to_string()),
        whole,
        "a boot said whole is kept from text too"
    );
    let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
    for word in [
        "1e999".to_owned(),
        "{\"at\":\"2026-12-13T16:48:05Z\",\"received\":1e999}".to_owned(),
        format!("{{\"at\":\"2026-12-13T16:48:05Z\",\"by\":{deep}}}"),
        deep,
    ] {
        assert_eq!(kept(&word), Value::Null, "{word:.60} is none said");
    }
}

// A reader that holds a record whole before it reads it hands the
// boot as a value and never as text: under an untagged enum, a
// flattened field and an enum tagged from within, the boot is kept
// as through a plain read, and one in no shape is none said there
// too.
#[test]
fn a_boot_is_kept_through_each_reader_that_holds_the_record_whole_first() {
    let whole = json!({"at": "2026-12-13T16:48:05Z", "received": 100, "sent": 40});
    for (word, kept) in [(whole.clone(), whole), (json!(7), Value::Null)] {
        let said = said_with("booted", &word.to_string());
        for (reader, read) in held_first(&said) {
            let machine =
                read.unwrap_or_else(|why| panic!("{word} under {reader} costs the record: {why}"));
            assert_eq!(machine.name, "tern", "the rest of it under {reader}");
            assert_eq!(
                serde_json::to_value(machine).expect("a record")["booted"],
                kept,
                "{word} under {reader}"
            );
        }
    }
}
