//! What ties a machine to the other three parts, so a view can draw each
//! machine whole: the mycelium's cells on it, the network it reaches
//! through, the code it holds, its own figures, and what Joel can do with
//! it. The machine is the bridge between the others (Joel, 2026-11-17),
//! and its own module because each tie changes for its owner's reasons
//! and none of them changes what makes a machine worth a look. Long
//! because its tests, which hold each tie to an entry as the node says
//! one, are more than half of it; the code they judge stays one part.

use serde_json::{Value, json};

/// A gigabyte, the finest a machine's bytes are said in.
const GIGABYTE: f64 = 1e9;

/// The fewest steps a processor's share is said in: tenths, or a step a
/// core where it has more than ten.
const TENTHS: f64 = 10.0;

/// The most steps a processor's share is said in, more than any machine
/// has cores: the count is the machine's own word, and one that says more is
/// said no finer. It bounds how fine a machine's word makes its share,
/// not how often a machine is told again: a share in steps this fine
/// moves at nearly every reading of a machine at work, as its other
/// figures do.
const STEPS_AT_MOST: f64 = 1024.0;

/// The longest name mycelium-link takes for a machine.
const LONGEST_NAME: usize = 64;

/// The ties of one machine, as the node says it (`said`), with its
/// sessions from `mycelium health` (`Null` for a health read that lists
/// none on it), the network's `net status --json` and this machine's
/// `repos --json`, each where it was read. A figure is said only as finely
/// as a view says it, so a watch is told a machine again only when what
/// it would say of it moves, not at every reading's change.
pub fn ties(
    said: &Value,
    sessions: Option<&Value>,
    net: Option<&Value>,
    repos: Option<&Value>,
) -> Value {
    let name = said.get("name").and_then(Value::as_str).unwrap_or("");
    // Whether the node reaches it, so a view can set one out of reach
    // apart rather than read its words, and when it was last heard, said
    // only then: a machine in reach is measured every reading, and saying
    // that would tell every watch of it again each time. A machine stopped
    // on purpose is no more reached than one lost, so a page never draws it
    // whole as one ready.
    // One stopped is said so too, so a page sets it apart from those lost
    // rather than naming it among them.
    let state = said.get("state").and_then(Value::as_str);
    let reached = !matches!(state, Some("unreachable" | "stopped"));
    let stopped = state == Some("stopped");
    let heard = if reached {
        Value::Null
    } else {
        said.get("measured_at").cloned().unwrap_or(Value::Null)
    };
    json!({
        "reached": reached,
        "stopped": stopped,
        "heard_at": heard,
        "cells": sessions.map(cells),
        "network": net.map(|net| places(name, net)),
        "code": repos.and_then(|repos| code(name, repos)),
        "figures": figures(said),
        "acts": acts(name),
    })
}

/// What Joel can do with a machine: the launcher's link to its row, and
/// the commands, for a name mycelium-link would take (its `named`); none
/// for any other, since the name is the node's and a page offers both.
fn acts(name: &str) -> Value {
    let shaped = name.len() <= LONGEST_NAME
        && name.starts_with(|first: char| first.is_ascii_alphanumeric())
        && name
            .chars()
            .all(|each| each.is_ascii_alphanumeric() || matches!(each, '.' | '_' | '-'));
    if !shaped {
        return Value::Null;
    }
    json!({
        "link": format!("mycelium:machine/{name}?from=system"),
        "commands": [
            format!("mycelium sprout --on {name}"),
            format!("mycelium update {name}"),
        ],
    })
}

/// `value` said in whole `unit`s, or as it was where it isn't a number.
fn coarse(value: Option<&Value>, unit: f64) -> Value {
    match value.and_then(Value::as_f64) {
        // A figure here is a count of bytes, a share or a rate, all well
        // inside what an f64 carries whole.
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a machine's bytes and rates are positive and far below 2^53"
        )]
        Some(number) if unit >= 1.0 => json!(((number / unit).round() * unit) as u64),
        Some(number) => json!((number / unit).round() * unit),
        None => value.cloned().unwrap_or(Value::Null),
    }
}

/// The mycelium's cells on a machine: the busy, the idle and the ended,
/// as the node's health counts them.
fn cells(sessions: &Value) -> Value {
    let of = |key: &str| sessions.get(key).and_then(Value::as_u64).unwrap_or(0);
    json!({"busy": of("busy"), "idle": of("idle"), "ended": of("ended")})
}

/// Where a machine meets the network: each device the network names for
/// it, by its band or a wire, through the first point on its way out.
fn places(name: &str, net: &Value) -> Value {
    let devices = net
        .get("devices")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let point = |id: &str| {
        devices
            .iter()
            .find(|device| device.get("id").and_then(Value::as_str) == Some(id))
            .and_then(|device| device.get("name"))
            .and_then(Value::as_str)
            .unwrap_or(id)
            .to_owned()
    };
    devices
        .iter()
        .filter(|device| {
            device
                .get("name")
                .and_then(Value::as_str)
                .is_some_and(|said| !name.is_empty() && said.eq_ignore_ascii_case(name))
        })
        .map(|device| {
            let eero = device.pointer("/detail/eero");
            let wired = eero.and_then(|eero| eero.get("ethernet")?.as_bool()) == Some(true);
            let radio = |key: &str| {
                (!wired)
                    .then(|| eero?.get(key).cloned())
                    .flatten()
                    .unwrap_or(Value::Null)
            };
            let by = if wired { json!("wired") } else { radio("band") };
            json!({
                "device": device.get("id"),
                "by": by,
                "point": device
                    .pointer("/path/through/0")
                    .and_then(Value::as_str)
                    .map(point),
                "bars": radio("bars"),
                "room_mbps": coarse(device.pointer("/path/down/room_mbps"), 1.0),
            })
        })
        .collect()
}

/// The code a machine holds, counted, when `repos` was read on it; none
/// for another machine, since repos reads only the one it runs on.
fn code(name: &str, repos: &Value) -> Option<Value> {
    if repos.get("machine").and_then(Value::as_str) != Some(name) {
        return None;
    }
    let repositories = repos
        .get("repositories")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let checkouts: Vec<&Value> = repositories
        .iter()
        .flat_map(|repository| listed(repository, "checkouts"))
        .collect();
    let trees = checkouts
        .iter()
        .flat_map(|checkout| listed(checkout, "trees"))
        .filter(|tree| tree.get("present").and_then(Value::as_bool) != Some(false))
        .count();
    let behind = checkouts
        .iter()
        .filter(|checkout| {
            checkout
                .pointer("/head/upstream/count/behind")
                .and_then(Value::as_u64)
                .is_some_and(|behind| behind > 0)
        })
        .count();
    let changes: usize = repositories
        .iter()
        .map(|repository| listed(repository, "changes").len())
        .sum();
    Some(json!({
        "repositories": repositories.len(),
        "checkouts": checkouts.len(),
        "trees": trees,
        "behind": behind,
        "changes": changes,
    }))
}

fn listed<'a>(said: &'a Value, key: &str) -> &'a [Value] {
    said.get(key)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default()
}

/// A machine's own figures, as the node says them, its bytes in whole
/// gigabytes and its processor's share to the core, and its names plain,
/// as they reach a terminal; what it didn't say, or a name with nothing
/// plain left in it, is said as unknown. Whether it costs money is what
/// the machine declares of itself, a yes or a no, and one that declares
/// neither is unknown, never guessed from what it was made for. Whether it
/// is lent is the page's word for which machines are the cloud's, unknown
/// where the entry can't say. The cells it holds at most are its own
/// declared `sessions_at_most`, unknown where it declares none, since it
/// then takes any number.
fn figures(said: &Value) -> Value {
    let at = |pointer: &str| said.pointer(pointer).cloned().unwrap_or(Value::Null);
    let named = |pointer: &str| match said.pointer(pointer) {
        Some(Value::String(name)) => {
            let name = crate::plain::words(name);
            if name.is_empty() {
                Value::Null
            } else {
                Value::from(name)
            }
        }
        other => other.cloned().unwrap_or(Value::Null),
    };
    let bytes = |pointer: &str| coarse(said.pointer(pointer), GIGABYTE);
    json!({
        "model": named("/model_name"),
        "system": named("/system"),
        "os": named("/os"),
        "disk": bytes("/disk"),
        "disk_free": bytes("/disk_free"),
        "cores": at("/cpu/cores"),
        "cpu_busy": busy(said),
        "memory": bytes("/memory"),
        "memory_available": bytes("/room/memory_available"),
        "charge": at("/power/charge"),
        "on_battery": at("/power/on_battery"),
        "updated_at": at("/updated/at"),
        "update_step": step(said.pointer("/updated/step")),
        "update_why": super::why::update_why(said.get("updated").unwrap_or(&Value::Null)),
        "costs_money": said
            .pointer("/declared/costs_money")
            .filter(|costs| costs.is_boolean())
            .cloned()
            .unwrap_or(Value::Null),
        "lent": lent(said),
        "cells_at_most": said
            .pointer("/declared/sessions_at_most")
            .filter(|most| most.is_u64())
            .cloned()
            .unwrap_or(Value::Null),
    })
}

/// How busy a machine's processor is, as a share said to the core: a machine
/// of 96 cores in steps of one of them, where a tenth is nearly ten cores
/// and seven busy read as none or as ten. A machine of ten cores or fewer,
/// or one that says no cores, keeps the tenth, so none is said coarser than
/// it was, and one that says more cores than any machine has is said in
/// `STEPS_AT_MOST`, so no machine's word makes its share finer than that.
fn busy(said: &Value) -> Value {
    let steps = said
        .pointer("/cpu/cores")
        .and_then(Value::as_f64)
        .map_or(TENTHS, |cores| cores.clamp(TENTHS, STEPS_AT_MOST));
    match said.pointer("/cpu/busy").and_then(Value::as_f64) {
        Some(share) => json!((share * steps).round() / steps),
        None => said.pointer("/cpu/busy").cloned().unwrap_or(Value::Null),
    }
}

/// Whether the node's entry makes a machine lent or paid for, and none of
/// Joel's own: its node reached it as a worker, which mycelium marks
/// `worker` and never takes from the machine's own word, or it declares a
/// cost or a time it leaves. The three signs the launcher's `lent`
/// (modules/quickshell/launcher/RealmMachines.js) and cadence's `worker`
/// (modules/cadence/src/hour/measures/carried.rs) read the same entry by,
/// so the page, the launcher and cadence say one thing of a machine.
///
/// With none of the three it is his own only where the entry can say so.
/// What a machine declared is kept with its record through its link's
/// loss, but the node's mark of a worker is in its memory alone
/// (mycelium's store), laid on each entry as it answers: one in reach is
/// read over a link that stands, and one out of reach or stopped has the
/// mark only where a link has spoken of it since the node began, which
/// `heard_this_run` says. Without that, as after the node's restart, no
/// mark is no word either way, and it is said as unknown: such a
/// machine was told as one of his own.
fn lent(said: &Value) -> Value {
    let declared = &said["declared"];
    if said["worker"] == true || declared["costs_money"] == true || !declared["leaves_at"].is_null()
    {
        return json!(true);
    }
    let away = matches!(
        said.get("state").and_then(Value::as_str),
        Some("unreachable" | "stopped")
    );
    if away && said["heard_this_run"] != true {
        Value::Null
    } else {
        json!(false)
    }
}

/// The step a machine's last update reached, when it reads as one: a short
/// word of lowercase letters, since it reaches a terminal as it is.
fn step(said: Option<&Value>) -> Value {
    said.and_then(Value::as_str)
        .filter(|step| {
            (1..=STEP_AT_MOST).contains(&step.len())
                && step
                    .chars()
                    .all(|each| each.is_ascii_lowercase() || each == '-')
        })
        .map_or(Value::Null, Value::from)
}

/// The longest a step's name may be.
const STEP_AT_MOST: usize = 32;

#[cfg(test)]
mod tests {
    use super::*;

    fn laptop() -> Value {
        json!({"name": "laptop", "state": "ready", "system": "linux",
               "os": "NixOS 26.11 (Zokor)", "model_name": "Example 14",
               "cpu": {"cores": 16, "busy": 0.89}, "memory": 66_898_141_184_u64,
               "disk": 1_023_117_623_296_u64, "disk_free": 169_270_915_072_u64,
               "power": {"on_battery": false, "charge": 79},
               "room": {"memory_available": 30_279_519_437_u64, "over": ["memory"]},
               "updated": {"at": "2026-11-17T22:45:18Z", "step": "done"}})
    }

    fn net() -> Value {
        let point = |id: &str, name: &str| json!({"id": id, "name": name, "roles": ["node"]});
        json!({"devices": [
            point("eero:1", "Hall"),
            point("eero:2", "Den"),
            {"id": "mac:a8", "name": "laptop",
             "path": {"through": ["eero:1", "eero:2", "modem"],
                      "down": {"room_mbps": 183.7}},
             "detail": {"eero": {"ethernet": false, "band": "2.4 GHz", "bars": 5,
                                 "signal_dbm": -36}}},
            {"id": "mac:d0", "name": "desk",
             "path": {"through": ["eero:2", "modem"], "down": {"room_mbps": 369.85}},
             "detail": {"eero": {"ethernet": true, "band": null, "bars": 5,
                                 "signal_dbm": 0}}},
            {"id": "mac:ff", "name": "kettle", "path": {"through": ["eero:2"]}},
            {"id": "mac:3c", "name": "Laptop",
             "path": {"through": ["switch:9"], "down": {"room_mbps": 941.2}},
             "detail": {"eero": {"ethernet": true}}},
        ]})
    }

    fn repos() -> Value {
        let tree = |present: bool| json!({"present": present});
        let checkout = |behind: u64, trees: Vec<Value>| {
            json!({"head": {"upstream": {"count": {"ahead": 0, "behind": behind}}},
                   "trees": trees})
        };
        json!({"machine": "laptop", "repositories": [
            {"checkouts": [checkout(100, vec![tree(true), tree(false)]),
                           checkout(0, vec![tree(true)])],
             "changes": [{}, {}]},
            {"checkouts": [{"head": {"upstream": null}, "trees": []}], "changes": [{}]},
        ]})
    }

    #[test]
    fn a_machine_carries_its_cells_as_busy_idle_and_ended() {
        let sessions = json!({"busy": 45, "idle": 27, "ended": 50, "unreachable": 0});
        let ties = ties(&laptop(), Some(&sessions), None, None);
        assert_eq!(ties["cells"], json!({"busy": 45, "idle": 27, "ended": 50}));
        let unread = super::ties(&laptop(), None, None, None);
        assert_eq!(unread["cells"], Value::Null, "unread health says no cells");
        let unlisted = super::ties(&laptop(), Some(&Value::Null), None, None);
        assert_eq!(
            unlisted["cells"],
            json!({"busy": 0, "idle": 0, "ended": 0}),
            "a health read that lists none on it says none"
        );
    }

    #[test]
    fn a_machine_reaches_the_network_through_each_device_named_for_it() {
        let ties = ties(&laptop(), None, Some(&net()), None);
        assert_eq!(
            ties["network"],
            json!([{"device": "mac:a8", "by": "2.4 GHz", "point": "Hall",
                    "bars": 5, "room_mbps": 184},
                   {"device": "mac:3c", "by": "wired", "point": "switch:9",
                    "bars": null, "room_mbps": 941}]),
            "each device named for it, whatever its case, in the network's order, a point \
             the network doesn't list said by its id"
        );
        let mut desk = laptop();
        desk["name"] = json!("desk");
        let wired = super::ties(&desk, None, Some(&net()), None);
        assert_eq!(
            wired["network"],
            json!([{"device": "mac:d0", "by": "wired", "point": "Den",
                    "bars": null, "room_mbps": 370}]),
            "a wire has no bars to say"
        );
        let unread = super::ties(&laptop(), None, None, None);
        assert_eq!(unread["network"], Value::Null, "unread net says no network");
    }

    #[test]
    fn this_machines_code_is_counted_and_anothers_is_not_read_from_here() {
        let ties = ties(&laptop(), None, None, Some(&repos()));
        assert_eq!(
            ties["code"],
            json!({"repositories": 2, "checkouts": 3, "trees": 2, "behind": 1,
                   "changes": 3}),
            "a tree whose folder is gone isn't counted as one"
        );
        let mut studio = laptop();
        studio["name"] = json!("studio");
        let other = super::ties(&studio, None, None, Some(&repos()));
        assert_eq!(
            other["code"],
            Value::Null,
            "repos reads only its own machine"
        );
    }

    #[test]
    fn an_update_step_is_carried_only_when_it_reads_as_one() {
        let step_of = |step: Value| {
            let mut machine = laptop();
            machine["updated"] = json!({"step": step});
            super::ties(&machine, None, None, None)["figures"]["update_step"].clone()
        };
        assert_eq!(
            step_of(json!("refused")),
            json!("refused"),
            "a step is carried"
        );
        for (step, what) in [
            (
                json!("\u{1b}[2Jdone"),
                "a step that would act on a terminal",
            ),
            (json!("Done"), "a step not in update-to-main's form"),
            (
                json!("x".repeat(STEP_AT_MOST + 1)),
                "a step too long to be one",
            ),
            (json!(4), "a step that isn't words"),
        ] {
            assert_eq!(step_of(step), Value::Null, "{what} is not carried");
        }
    }

    #[test]
    fn a_machine_carries_its_own_figures() {
        let ties = ties(&laptop(), None, None, None);
        assert_eq!(
            ties["figures"],
            json!({"model": "Example 14", "system": "linux",
                   "os": "NixOS 26.11 (Zokor)",
                   "disk": 1_023_000_000_000_u64, "disk_free": 169_000_000_000_u64,
                   "cores": 16, "cpu_busy": 0.875,
                   "memory": 67_000_000_000_u64, "memory_available": 30_000_000_000_u64,
                   "charge": 79, "on_battery": false,
                   "updated_at": "2026-11-17T22:45:18Z", "update_step": "done",
                   "update_why": null, "costs_money": null, "lent": false,
                   "cells_at_most": null})
        );
        let mut odd = laptop();
        odd["model_name"] = json!("\u{1b}[2JExample\u{202e} 14");
        odd["os"] = json!("NixOS\t26.11");
        let odd = super::ties(&odd, None, None, None);
        assert_eq!(
            (&odd["figures"]["model"], &odd["figures"]["os"]),
            (&json!("Example 14"), &json!("NixOS 26.11")),
            "a machine's names reach a terminal plain"
        );
        let mut blank = laptop();
        blank["model_name"] = json!("\u{1b}[2J");
        blank["os"] = json!("\u{202e}");
        let blank = super::ties(&blank, None, None, None);
        assert_eq!(
            (&blank["figures"]["model"], &blank["figures"]["os"]),
            (&Value::Null, &Value::Null),
            "a name with nothing plain in it is said as unknown, not as nothing"
        );
        let mut mac = laptop();
        mac["updated"] = json!({"at": "2026-11-17T23:00:00Z", "step": "refused",
                                "why": "the Mac is over its room; it waits."});
        assert_eq!(
            super::ties(&mac, None, None, None)["figures"]["update_why"],
            json!("the Mac is over its room, it waits"),
            "an update put off carries why, as one clause of the machine's line"
        );
        let bare = super::ties(
            &json!({"name": "spare", "state": "unreachable"}),
            None,
            None,
            None,
        );
        assert_eq!(
            bare["figures"]["disk"],
            Value::Null,
            "what the node didn't say is said as unknown"
        );
    }

    #[test]
    fn a_processor_is_said_to_the_core_where_it_has_more_than_ten() {
        let busy = |cores: Value, busy: f64| {
            let mut machine = laptop();
            machine["cpu"] = json!({"cores": cores, "busy": busy});
            super::ties(&machine, None, None, None)["figures"]["cpu_busy"].clone()
        };
        assert_eq!(
            busy(json!(96), 0.0712),
            json!(7.0 / 96.0),
            "a machine of 96 cores with seven busy read as a tenth busy, or as none"
        );
        assert_eq!(
            busy(json!(96), 0.0755),
            json!(7.0 / 96.0),
            "a share that moves no whole core moved what is said"
        );
        assert_eq!(
            busy(json!(8), 0.89),
            json!(0.9),
            "a machine of ten cores or fewer is said coarser than the tenth it was"
        );
        assert_eq!(
            busy(Value::Null, 0.89),
            json!(0.9),
            "one that says no cores isn't said to the tenth"
        );
        assert_eq!(
            busy(json!(96), 1.0),
            json!(1.0),
            "a processor all busy wasn't said so"
        );
        // The count is the machine's own word, and past 1,024 it makes its
        // share no finer. The share lies between two steps of 1,024, so it
        // is said as another figure in any other count of steps, one more
        // or one fewer among them.
        for cores in [json!(4_000_000_000_u32), json!(1e12), json!(100_000)] {
            assert_eq!(
                busy(cores.clone(), 73.3 / 1024.0),
                json!(73.0 / 1024.0),
                "a machine saying {cores} cores wasn't said in 1,024 steps"
            );
        }
        assert_eq!(
            busy(json!(1024), 513.0 / 1024.0),
            json!(513.0 / 1024.0),
            "a machine of 1,024 cores wasn't said to the core"
        );
        assert_eq!(
            busy(json!(1025), 513.0 / 1024.0),
            json!(513.0 / 1024.0),
            "a machine of 1,025 cores was said finer than 1,024 steps"
        );
    }

    #[test]
    fn a_machine_says_the_cells_it_holds_at_most_only_where_it_declares_them() {
        let most = |declared: Value| {
            let mut machine = laptop();
            machine["declared"] = declared;
            super::ties(&machine, None, None, None)["figures"]["cells_at_most"].clone()
        };
        assert_eq!(
            most(json!({"costs_money": true, "sessions_at_most": 8})),
            json!(8),
            "the most sessions a machine declares it holds went unsaid"
        );
        for (declared, what) in [
            (Value::Null, "a machine that declares nothing"),
            (json!({"costs_money": true}), "one that declares no most"),
            (json!({"sessions_at_most": "8"}), "a most that is no count"),
            (json!({"sessions_at_most": -1}), "a most below none"),
        ] {
            assert_eq!(most(declared), Value::Null, "{what} takes any number");
        }
    }

    #[test]
    fn a_machine_says_whether_it_costs_money_only_where_its_node_does() {
        let costs = |declared: Value| {
            let mut machine = laptop();
            machine["declared"] = declared;
            super::ties(&machine, None, None, None)["figures"]["costs_money"].clone()
        };
        assert_eq!(
            costs(json!({"costs_money": true, "reach": "public", "outlives": false})),
            json!(true),
            "a machine its node says costs money is the cloud's"
        );
        assert_eq!(
            costs(json!({"costs_money": false, "reach": "home"})),
            json!(false),
            "a machine its node says costs nothing is one at hand"
        );
        for (declared, what) in [
            (Value::Null, "a machine that declares nothing of itself"),
            (json!({"reach": "home"}), "one that declares no cost"),
            (json!({"costs_money": "yes"}), "a cost that is no yes or no"),
            (json!({"costs_money": 1}), "a cost said as a number"),
        ] {
            assert_eq!(costs(declared), Value::Null, "{what} says neither");
        }
        assert_eq!(
            super::ties(&laptop(), None, None, None)["figures"]["costs_money"],
            Value::Null,
            "a node too old to declare anything says neither"
        );
        let mut worker = laptop();
        worker["worker"] = json!(true);
        assert_eq!(
            super::ties(&worker, None, None, None)["figures"]["costs_money"],
            Value::Null,
            "a machine made to hold cells isn't said to cost money for it"
        );
    }

    #[test]
    fn a_machine_is_lent_where_any_of_its_nodes_three_signs_says_so() {
        let lent =
            |machine: Value| super::ties(&machine, None, None, None)["figures"]["lent"].clone();
        let entry = |extra: Value| {
            let mut machine = laptop();
            for (key, value) in extra.as_object().into_iter().flatten() {
                machine[key] = value.clone();
            }
            machine
        };
        for (extra, what) in [
            (
                json!({"worker": true}),
                "one its node reached as a worker, declaring nothing",
            ),
            (
                json!({"worker": true, "declared": {"costs_money": false}}),
                "a worker that declares no cost",
            ),
            (
                json!({"declared": {"costs_money": true}}),
                "one that declares a cost, made by another node",
            ),
            (
                json!({"declared": {"leaves_at": "2026-12-11T00:00:00Z"}}),
                "one that declares a time it leaves",
            ),
        ] {
            assert_eq!(lent(entry(extra)), json!(true), "{what} is lent");
        }
        for (extra, what) in [
            (json!({}), "an entry that says none of the three"),
            (json!({"declared": null}), "one that declares nothing"),
            (
                json!({"worker": false,
                       "declared": {"costs_money": false, "leaves_at": null}}),
                "one that says no to each",
            ),
            (json!({"worker": "yes"}), "a mark that is no yes"),
        ] {
            assert_eq!(lent(entry(extra)), json!(false), "{what} is his own");
        }
        assert_eq!(
            lent(json!({"name": "spare", "state": "unreachable", "worker": true})),
            json!(true),
            "one the node marks a worker is lent, whatever else its entry lost"
        );
        let mut paid = laptop();
        paid["declared"] = json!({"leaves_at": "2026-12-11T00:00:00Z"});
        assert_eq!(
            super::ties(&paid, None, None, None)["figures"]["costs_money"],
            Value::Null,
            "a time it leaves says nothing of whether it costs money"
        );
    }

    /// A machine another node made, as this node's answer to `"Machines"` says
    /// one it can't reach (mycelium's facts.rs and node/mod.rs at the commit
    /// flake.lock holds): the record its store keeps, so all the machine
    /// last said of itself, what it declared included, and none of the node's
    /// own marks. `worker` is laid on from the node's memory alone and
    /// `heard_this_run` is said only once a link has spoken of the machine
    /// since the node began, so after its restart the entry carries neither.
    fn machine_out_of_reach(declared: &Value) -> Value {
        json!({"name": "tern", "measured_at": "2026-12-09T12:00:00Z",
               "state": "unreachable", "os": "NixOS 26.11", "system": "linux",
               "arch": "x86_64", "model": null,
               "cpu": {"model": null, "cores": 96, "busy": 0.07},
               "memory": 378_000_000_000_u64, "disk": 492_000_000_000_u64,
               "disk_free": 440_000_000_000_u64, "accelerators": null,
               "power": null, "room": null, "declared": declared})
    }

    #[test]
    fn a_machine_no_link_reaches_is_lent_or_not_only_where_its_entry_can_say() {
        let lent =
            |machine: Value| super::ties(&machine, None, None, None)["figures"]["lent"].clone();
        let declares = json!({"reach": ["internet"], "outlives": [], "costs_money": true,
                              "taints": []});
        assert_eq!(
            lent(machine_out_of_reach(&declares)),
            json!(true),
            "a machine keeps what it declared through its link's loss, so its cost still says"
        );
        let quiet = json!({"reach": ["internet"], "outlives": [], "costs_money": false,
                           "taints": []});
        for (declared, what) in [
            (Value::Null, "a machine that declares nothing"),
            (quiet, "one that declares no cost, as a worker may"),
        ] {
            assert_eq!(
                lent(machine_out_of_reach(&declared)),
                Value::Null,
                "{what}, lost since its node began, was told as his own: the node's mark of \
                 a worker is in its memory alone, so nothing says"
            );
            let mut stopped = machine_out_of_reach(&declared);
            stopped["state"] = json!("stopped");
            assert_eq!(
                lent(stopped),
                Value::Null,
                "{what}, stopped, was told so too"
            );
            // The node leaves the word out of one unheard and never says it
            // as false (its facts.rs); a false is how it reads one back, so
            // a build that said it would be told the same.
            let mut unheard = machine_out_of_reach(&declared);
            unheard["heard_this_run"] = json!(false);
            assert_eq!(
                lent(unheard),
                Value::Null,
                "{what} said unheard was told so too"
            );
            let mut heard = machine_out_of_reach(&declared);
            heard["heard_this_run"] = json!(true);
            assert_eq!(
                lent(heard.clone()),
                json!(false),
                "{what} a link spoke of this run has the node's marks, so none is a no"
            );
            heard["worker"] = json!(true);
            assert_eq!(
                lent(heard),
                json!(true),
                "{what} marked a worker this run is lent"
            );
            let mut back = machine_out_of_reach(&declared);
            back["state"] = json!("ready");
            assert_eq!(
                lent(back),
                json!(false),
                "{what} in reach is read over a link that stands, so no mark is a no"
            );
        }
        assert_eq!(
            lent(json!({"name": "spare", "state": "unreachable"})),
            Value::Null,
            "an entry that says nothing at all was told as his own"
        );
    }

    #[test]
    fn a_machine_out_of_reach_says_so_and_when_it_was_last_heard() {
        let mut here = laptop();
        here["measured_at"] = json!("2026-11-23T22:45:09Z");
        let ties = ties(&here, None, None, None);
        assert_eq!(ties["reached"], json!(true));
        assert_eq!(
            ties["heard_at"],
            Value::Null,
            "one in reach is measured every reading, so when isn't said"
        );
        let away = super::ties(
            &json!({"name": "spare", "state": "unreachable",
                    "measured_at": "2026-11-23T19:02:00Z"}),
            None,
            None,
            None,
        );
        assert_eq!(away["reached"], json!(false));
        assert_eq!(away["heard_at"], json!("2026-11-23T19:02:00Z"));
        let never = super::ties(
            &json!({"name": "spare", "state": "unreachable"}),
            None,
            None,
            None,
        );
        assert_eq!(never["reached"], json!(false));
        assert_eq!(
            never["heard_at"],
            Value::Null,
            "one never heard has no time to say"
        );
        assert_eq!(
            (&ties["stopped"], &away["stopped"]),
            (&json!(false), &json!(false)),
            "neither one in reach nor one lost is stopped"
        );
    }

    #[test]
    fn a_stopped_machine_is_unreached_and_said_stopped() {
        let stopped = ties(
            &json!({"name": "kite", "state": "stopped"}),
            None,
            None,
            None,
        );
        assert_eq!(
            (&stopped["reached"], &stopped["stopped"]),
            (&json!(false), &json!(true)),
            "a page sets a stopped machine apart from those lost and those ready"
        );
    }

    #[test]
    fn a_figure_moving_less_than_it_is_said_leaves_the_ties_as_they_were() {
        let mut later = laptop();
        later["disk_free"] = json!(169_301_000_000_u64);
        later["cpu"]["busy"] = json!(0.9);
        later["room"]["memory_available"] = json!(30_112_000_000_u64);
        let mut moved = net();
        moved["devices"][2]["path"]["down"]["room_mbps"] = json!(183.9);
        moved["devices"][2]["detail"]["eero"]["signal_dbm"] = json!(-41);
        assert_eq!(
            ties(&laptop(), None, Some(&net()), None),
            ties(&later, None, Some(&moved), None),
            "a watch is told a machine again only when what it says of it moves"
        );
    }

    #[test]
    fn a_machines_acts_go_through_the_launcher_and_its_commands() {
        let ties = ties(&laptop(), None, None, None);
        assert_eq!(
            ties["acts"],
            json!({"link": "mycelium:machine/laptop?from=system",
                   "commands": ["mycelium sprout --on laptop", "mycelium update laptop"]})
        );
        for misshaped in [
            "",
            "-h",
            ".hidden",
            "lap top",
            "lap;rm",
            "lap/top",
            "\u{e9}t\u{e9}",
        ] {
            let mut machine = laptop();
            machine["name"] = json!(misshaped);
            let refused = super::ties(&machine, None, None, None);
            assert_eq!(
                refused["acts"],
                Value::Null,
                "{misshaped:?} names no machine"
            );
        }
        let long = "a".repeat(65);
        let mut machine = laptop();
        machine["name"] = json!(long);
        assert_eq!(super::ties(&machine, None, None, None)["acts"], Value::Null);
        let nameless = super::ties(&json!({"state": "ready"}), None, None, None);
        assert_eq!(
            nameless["acts"],
            Value::Null,
            "a machine with no name has no acts"
        );
    }
}
