//! Each part judged from its owner's own answer, as that owner's JSON
//! says it. An answer is a `Result`: the owner's record, or why it couldn't
//! be had, which makes the part not read. Every field is read leniently,
//! since an owner adds fields freely and a newer one may say a word this
//! build doesn't know: an unknown word costs the part that word, never the
//! part.

use serde_json::Value;

use crate::record::{Deeper, Health, Part};
use crate::words::grouped;

mod builders;
mod machines;
mod ties;
mod why;

pub use machines::{Backup, backup, machines};

/// An owner's answer: its record, or why it couldn't be had.
pub type Answer = Result<Value, String>;

/// The most items a side says of a part, so thousands of machines worth a
/// look still make a short list: past it, the last says how many more.
const SIDE_ITEMS: usize = 3;

/// The most machines a side names in its links down; past it, it counts
/// them, so no name is ever cut.
const LINKS_NAMED: usize = 2;

/// What a builder or a machine is said as when nothing of its name is left
/// once plain: a thing that can't be named still has to be seen, and one
/// that isn't answering most of all, so it is kept under this word rather
/// than dropped. One word for both, so the reader learns it once.
const UNNAMED: &str = "unnamed";

/// The name the node gave a builder or a machine, made plain as any text
/// the system shows is (`plain::words`), or `UNNAMED` where nothing of it
/// is left: none given, one that isn't a string, or one only of what hides.
fn plain_name(said: &Value) -> String {
    let name = said.get("name").and_then(Value::as_str).unwrap_or_default();
    match crate::plain::words(name) {
        name if name.is_empty() => UNNAMED.to_owned(),
        name => name,
    }
}

/// The mycelium, from `mycelium health`: its links, its sessions, and the
/// presences left behind by sessions whose process has gone, which it
/// holds rather than judges.
pub fn mycelium(health: &Answer) -> Part {
    let deeper = Deeper {
        command: "mycelium networks",
        site: "mycelium/",
        launcher: "Agents",
    };
    let said = match health {
        Ok(said) => said,
        Err(why) => return unread("mycelium", why, deeper),
    };
    let mut worst = Health::Good;
    let mut words = Vec::new();
    let mut side = Vec::new();
    let links = said
        .get("links")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let state = |link: &Value| link.get("state").and_then(Value::as_str).map(str::to_owned);
    // A link to a machine stopped on purpose is down because it was
    // meant to be, so it is held rather than judged.
    let stopped = links
        .iter()
        .filter(|link| state(link).as_deref() == Some("stopped"))
        .count();
    let down: Vec<&str> = links
        .iter()
        .filter(|link| !matches!(state(link).as_deref(), Some("up" | "stopped")))
        .filter_map(|link| link.get("machine").and_then(Value::as_str))
        .collect();
    if !down.is_empty() {
        worst = Health::Bad;
        // Past a few, the links are counted: the machines' line names
        // the machines out of reach, and dozens named twice filled a
        // screen.
        words.push(match down.len() {
            named if named <= LINKS_NAMED => format!("the link to {} is down", and(&down)),
            many => format!("{many} links are down"),
        });
        side.push(match down.len() {
            1 => format!("link to {} down", down[0]),
            named if named <= LINKS_NAMED => format!("links to {} down", and(&down)),
            many => format!("{many} links down"),
        });
    }
    let dead = said
        .get("deadPresences")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    // What it holds, its sessions and links, is for the drawer.
    let machines = said.get("sessions").and_then(Value::as_object);
    let of = |key: &str| {
        machines.map_or(0, |machines| {
            machines
                .values()
                .map(|one| one.get(key).and_then(Value::as_u64).unwrap_or(0))
                .sum::<u64>()
        })
    };
    let (busy, idle) = (of("busy"), of("idle"));
    let across = machines.map_or(0, serde_json::Map::len);
    let mut held = vec![format!(
        "{} busy and {} idle sessions on {}",
        grouped(busy),
        grouped(idle),
        count(across as u64, "machine", "machines")
    )];
    // A session whose process has gone is an agent's leftover, as a gone
    // tree is, which Joel can't act on from Agents: it's held, never a
    // look.
    if dead > 0 {
        held.push(count(dead, "session gone", "sessions gone"));
    }
    if down.is_empty() && links.len() > stopped {
        let up = links.len() - stopped;
        held.push(format!("{} up", count(up as u64, "link", "links")));
    }
    if stopped > 0 {
        held.push(count(
            stopped as u64,
            "link to a stopped machine",
            "links to stopped machines",
        ));
    }
    let holds = held.join("; ");
    words.extend(held);
    Part {
        name: "mycelium",
        health: worst,
        says: words.join("; "),
        side: side_of(side),
        holds: Some(holds),
        things: Vec::new(),
        deeper,
    }
}

/// The home network, from `net status --json`: its sources, then what net finds
/// worth a look, in net's own words. The internet as the narrowest point
/// is how the network is, not something wrong, so it's left to net.
pub fn network(net: &Answer) -> Part {
    let deeper = Deeper {
        command: "net",
        site: "network/",
        launcher: "Network",
    };
    let said = match net {
        Ok(said) => said,
        Err(why) => return unread("network", why, deeper),
    };
    let mut worst = Health::Good;
    let mut words = Vec::new();
    // A source net says is carrying, a switch whose own pages are silent
    // while every cable through it holds at full speed, takes nothing from
    // the network: it's said quietly, and is an outage again only once
    // net sees a cable through it drop or slow.
    let (carrying, silent): (Vec<&Value>, Vec<&Value>) = said
        .get("sources")
        .and_then(Value::as_array)
        .map(|sources| {
            sources
                .iter()
                .filter(|source| source.get("state").and_then(Value::as_str) != Some("answering"))
                .partition(|source| source.get("carrying").and_then(Value::as_bool) == Some(true))
        })
        .unwrap_or_default();
    let (carrying, silent) = (named(&carrying), named(&silent));
    if !silent.is_empty() {
        worst = Health::Bad;
        let isnt = if silent.len() == 1 { "isn't" } else { "aren't" };
        words.push(format!("{} {isnt} answering", and(&silent)));
    }
    let quiet = (!carrying.is_empty()).then(|| {
        let (carries, its, doesnt) = if carrying.len() == 1 {
            ("carries", "its own page", "doesn't")
        } else {
            ("carry", "their own pages", "don't")
        };
        format!(
            "{} {carries} traffic, though {its} {doesnt} answer",
            and(&carrying)
        )
    });
    let looks: Vec<&str> = said
        .get("concerns")
        .and_then(Value::as_array)
        .map(|concerns| {
            concerns
                .iter()
                .filter(|concern| concern.get("kind").and_then(Value::as_str) != Some("ceiling"))
                .filter_map(|concern| concern.get("says").and_then(Value::as_str))
                .collect()
        })
        .unwrap_or_default();
    let mut side = words.clone();
    if let Some(first) = looks.first() {
        worst = worst.max(Health::Watch);
        words.push((*first).to_owned());
        match looks.len() - 1 {
            0 => {}
            1 => words.push("1 more is worth a look".to_owned()),
            more => words.push(format!("{more} more are worth a look")),
        }
        // Net words its first look best, and orders them so.
        side.push(lowered(unstopped(first)));
        if looks.len() > 1 {
            side.push(format!("and {} more worth a look", looks.len() - 1));
        }
    }
    let devices = said
        .get("devices")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    let holds = count(devices as u64, "device", "devices");
    // Said after every look and before the count, and never on the side,
    // which holds only what's worth a look.
    words.extend(quiet);
    words.push(holds.clone());
    Part {
        name: "network",
        health: worst,
        // Net says each look as a sentence that may hold its own
        // semicolons, so the network is said in sentences too, and a look
        // never runs into what follows it. A count alone is said bare, as
        // the other parts say theirs.
        says: match words.as_slice() {
            [holds] => holds.clone(),
            _ => sentences(&words),
        },
        side: side_of(side),
        holds: Some(holds),
        things: Vec::new(),
        deeper,
    }
}

/// The code, from `repos --json`: its repositories and trees, and the trees
/// still listed whose folders have gone. Those are agents' leftovers,
/// which the work tool's tidy clears and Joel can't act on from the code,
/// so they are a fact of what the code holds and never worth his look.
pub fn code(repos: &Answer) -> Part {
    let deeper = Deeper {
        command: "repos",
        site: "code/",
        launcher: "Code",
    };
    let said = match repos {
        Ok(said) => said,
        Err(why) => return unread("code", why, deeper),
    };
    let repositories = said
        .get("repositories")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let trees: Vec<Value> = repositories
        .iter()
        .flat_map(|repository| array(repository, "checkouts"))
        .flat_map(|checkout| array(&checkout, "trees"))
        .collect();
    let gone = trees
        .iter()
        .filter(|tree| tree.get("present").and_then(Value::as_bool) == Some(false))
        .count();
    let gone = match gone {
        0 => String::new(),
        1 => ", 1 with its folder gone".to_owned(),
        many => format!(", {} with their folders gone", grouped(many as u64)),
    };
    let holds = format!(
        "{} with {}{gone}",
        count(repositories.len() as u64, "repository", "repositories"),
        count(trees.len() as u64, "tree", "trees")
    );
    Part {
        name: "code",
        health: Health::Good,
        says: holds.clone(),
        side: Vec::new(),
        holds: Some(holds),
        things: Vec::new(),
        deeper,
    }
}

fn array(said: &Value, key: &str) -> Vec<Value> {
    said.get(key)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn unread(name: &'static str, why: &str, deeper: Deeper) -> Part {
    Part {
        name,
        health: Health::Unread,
        says: why.to_owned(),
        side: vec![lowered(why)],
        holds: None,
        things: Vec::new(),
        deeper,
    }
}

/// A side's items, at most `SIDE_ITEMS` of them, the last saying how many
/// more there were when there were.
fn side_of(mut items: Vec<String>) -> Vec<String> {
    if items.len() > SIDE_ITEMS {
        let more = items.len() - (SIDE_ITEMS - 1);
        items.truncate(SIDE_ITEMS - 1);
        items.push(format!("and {more} more worth a look"));
    }
    items
}

/// An owner's words as an item of a side, which starts lower case unless
/// a name leads. An owner starts a sentence with "The", which is no name;
/// any other capital is taken as one, since only the owner knows.
fn lowered(said: &str) -> String {
    match said.strip_prefix("The ") {
        Some(rest) => format!("the {rest}"),
        None => said.to_owned(),
    }
}

/// An owner's sentence as an item of a list, without its closing full
/// stop. An ellipsis is kept whole.
fn unstopped(said: &str) -> &str {
    match said.strip_suffix('.') {
        Some(rest) if !rest.ends_with('.') => rest,
        _ => said,
    }
}

/// Clauses said as sentences, each ended once: an owner's may end its own.
fn sentences(clauses: &[String]) -> String {
    clauses
        .iter()
        .map(|clause| {
            if clause.ends_with(['.', '?', '!', '…']) {
                clause.clone()
            } else {
                format!("{clause}.")
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// A count and its noun, in the singular for one.
fn count(n: u64, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{} {many}", grouped(n))
    }
}

/// Words joined as a sentence lists them: a, b and c.
/// The names of net's sources, as it gives them.
fn named<'a>(sources: &[&'a Value]) -> Vec<&'a str> {
    sources
        .iter()
        .filter_map(|source| source.get("name").and_then(Value::as_str))
        .collect()
}

fn and(words: &[&str]) -> String {
    match words {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// A side with nothing worth a look on it.
    pub(super) const NO_LOOK: [&str; 0] = [];

    /// What `mycelium health` answers for a laptop linked to a studio.
    pub(super) fn said_health() -> Value {
        json!({"links": [{"machine": "studio", "state": "up"}],
               "sessions": {"laptop": {"busy": 55, "idle": 33, "ended": 27},
                            "studio": {"busy": 2, "idle": 1, "ended": 0}},
               "deadPresences": 0})
    }

    #[test]
    fn an_owner_that_fails_leaves_its_part_not_read_with_why() {
        let part = machines(
            &Err("mycelium isn't installed".into()),
            &Ok(said_health()),
            None,
            None,
            None,
        );
        assert_eq!(part.health, Health::Unread);
        assert_eq!(part.says, "mycelium isn't installed");
        assert_eq!(
            part.side,
            ["mycelium isn't installed"],
            "why is worth a look"
        );
        assert_eq!(
            network(&Err("net said nothing".into())).health,
            Health::Unread
        );
        assert_eq!(code(&Err("repos timed out".into())).says, "repos timed out");
        assert_eq!(part.holds, None, "a part not read holds nothing it can say");
    }

    #[test]
    fn the_mycelium_says_its_sessions_and_its_links() {
        let part = mycelium(&Ok(said_health()));
        assert_eq!(part.health, Health::Good);
        assert_eq!(
            part.says,
            "57 busy and 34 idle sessions on 2 machines; 1 link up"
        );
        assert_eq!(part.side, NO_LOOK, "what it holds is no look");
        assert_eq!(
            part.holds.as_deref(),
            Some("57 busy and 34 idle sessions on 2 machines; 1 link up"),
            "what it holds is said apart"
        );
    }

    #[test]
    fn links_to_stopped_machines_are_held_and_many_down_counted() {
        let link = |machine: &str, state: &str| json!({"machine": machine, "state": state});
        let mut said = said_health();
        said["links"] = json!([
            link("studio", "up"),
            link("kite", "stopped"),
            link("wren", "stopped")
        ]);
        let part = mycelium(&Ok(said.clone()));
        assert_eq!(
            part.health,
            Health::Good,
            "a link to a stopped machine is meant"
        );
        assert_eq!(
            part.says,
            "57 busy and 34 idle sessions on 2 machines; 1 link up; \
             2 links to stopped machines"
        );
        said["links"] = json!([
            link("a", "unreachable"),
            link("b", "unreachable"),
            link("c", "unreachable"),
            link("kite", "stopped")
        ]);
        let part = mycelium(&Ok(said));
        assert_eq!(part.health, Health::Bad);
        assert_eq!(
            part.says,
            "3 links are down; 57 busy and 34 idle sessions on 2 machines; \
             1 link to a stopped machine",
            "past two, the links down are counted: the machines' line names them"
        );
    }

    #[test]
    fn a_link_down_is_bad_and_a_dead_session_only_held() {
        let mut said = said_health();
        said["deadPresences"] = json!(7);
        let held = mycelium(&Ok(said.clone()));
        assert_eq!(
            held.health,
            Health::Good,
            "a dead session is an agent's leftover, which Joel can't act on from Agents"
        );
        assert_eq!(held.side, NO_LOOK);
        assert_eq!(
            held.holds.as_deref(),
            Some("57 busy and 34 idle sessions on 2 machines; 7 sessions gone; 1 link up")
        );
        said["links"][0]["state"] = json!("unreachable");
        let part = mycelium(&Ok(said));
        assert_eq!(part.health, Health::Bad);
        assert!(
            part.says.starts_with("the link to studio is down; 57 busy"),
            "{}",
            part.says
        );
        assert_eq!(
            part.side,
            ["link to studio down"],
            "a side is worded for a row, its verb dropped"
        );
    }

    #[test]
    fn links_down_are_named_up_to_two_and_counted_past_them() {
        let down = |machines: &[&str]| {
            let links: Vec<Value> = machines
                .iter()
                .map(|machine| json!({"machine": machine, "state": "unreachable"}))
                .collect();
            mycelium(&Ok(json!({"links": links}))).side
        };
        assert_eq!(
            down(&["studio", "skiff"]),
            ["links to studio and skiff down"]
        );
        assert_eq!(
            down(&["studio", "skiff", "spare"]),
            ["3 links down"],
            "no name is ever cut"
        );
    }

    fn net(states: &[(&str, &str)], concerns: &[(&str, &str)]) -> Value {
        json!({
            "sources": states.iter().map(|(name, state)| json!({"name": name, "state": state}))
                .collect::<Vec<_>>(),
            "concerns": concerns.iter().map(|(kind, says)| json!({"kind": kind, "says": says}))
                .collect::<Vec<_>>(),
            "devices": [{}, {}, {}],
        })
    }

    #[test]
    fn the_network_says_nets_first_look_in_its_words() {
        let part = network(&Ok(net(
            &[("eero", "answering")],
            &[
                ("ceiling", "The internet is the narrowest point"),
                ("busy", "Main Floor's radio is busy"),
                ("weak", "iphone has a weak signal"),
            ],
        )));
        assert_eq!(part.health, Health::Watch);
        assert_eq!(
            part.says, "Main Floor's radio is busy. 1 more is worth a look. 3 devices.",
            "the internet's ceiling is how the network is, not a look"
        );
        assert_eq!(
            part.side,
            ["Main Floor's radio is busy", "and 1 more worth a look"],
            "a name leading keeps its capital, and the devices are left out"
        );
    }

    #[test]
    fn nets_sentences_stay_whole_and_stop_once() {
        let busy = "Hall's 5 GHz radio, on channel 36, is busy 60% of the time; \
                    80% at its busiest, 20 hours ago.";
        let part = network(&Ok(net(
            &[("eero", "answering")],
            &[
                ("busy", busy),
                ("weak", "iphone has a weak signal."),
                ("slow", "The modem is slow."),
            ],
        )));
        assert_eq!(
            part.says,
            format!("{busy} 2 more are worth a look. 3 devices."),
            "net's own semicolon stays inside its sentence, which ends once"
        );
        assert_eq!(
            part.side,
            [
                "Hall's 5 GHz radio, on channel 36, is busy 60% of the time; \
                 80% at its busiest, 20 hours ago",
                "and 2 more worth a look"
            ],
            "an item of a side carries no stop"
        );
        let alone = network(&Ok(net(&[("eero", "answering")], &[("weak", "Wait...")])));
        assert_eq!(
            alone.says, "Wait... 3 devices.",
            "a single look, its ellipsis whole"
        );
        assert_eq!(alone.side, ["Wait..."]);
    }

    #[test]
    fn an_owners_leading_the_starts_a_side_lower_case() {
        let part = network(&Ok(net(
            &[("modem", "unreachable")],
            &[("loss", "The modem's downstream channel 16 has lost 878")],
        )));
        assert_eq!(
            part.side,
            [
                "modem isn't answering",
                "the modem's downstream channel 16 has lost 878"
            ]
        );
        assert_eq!(
            part.says,
            "modem isn't answering. The modem's downstream channel 16 has lost 878. 3 devices.",
            "a silent source and a look are each a sentence"
        );
    }

    #[test]
    fn a_carrying_switch_is_said_quietly_and_takes_nothing_from_the_network() {
        let mut said = net(&[("eero", "answering"), ("switch", "unreachable")], &[]);
        said["sources"][1]["carrying"] = json!(true);
        let part = network(&Ok(said));
        assert_eq!(
            part.health,
            Health::Good,
            "a switch whose cables hold at full speed isn't an outage"
        );
        assert_eq!(
            part.says,
            "switch carries traffic, though its own page doesn't answer. 3 devices."
        );
        assert!(part.side.is_empty(), "a quiet note isn't worth a look");
    }

    #[test]
    fn a_switch_no_longer_carrying_is_bad_again() {
        let part = network(&Ok(net(
            &[("eero", "answering"), ("switch", "unreachable")],
            &[],
        )));
        assert_eq!(part.health, Health::Bad);
        assert_eq!(part.says, "switch isn't answering. 3 devices.");
    }

    #[test]
    fn a_look_ending_its_own_way_keeps_its_ending() {
        for ending in ["?", "!", "\u{2026}"] {
            let look = format!("Is the modem on{ending}");
            let part = network(&Ok(net(
                &[("eero", "answering")],
                &[("slow", &look), ("weak", "iphone has a weak signal.")],
            )));
            assert_eq!(
                part.says,
                format!("{look} 1 more is worth a look. 3 devices."),
                "{ending} ends the sentence without a stop after it"
            );
        }
    }

    #[test]
    fn a_source_not_answering_is_bad() {
        let part = network(&Ok(net(
            &[
                ("eero", "answering"),
                ("modem", "unreachable"),
                ("hp", "signed-out"),
            ],
            &[],
        )));
        assert_eq!(part.health, Health::Bad);
        assert_eq!(part.says, "modem and hp aren't answering. 3 devices.");
        let calm = network(&Ok(net(&[("eero", "answering")], &[("ceiling", "")])));
        assert_eq!(
            (calm.health, calm.says.as_str()),
            (Health::Good, "3 devices")
        );
        assert_eq!(calm.holds.as_deref(), Some("3 devices"));
    }

    #[test]
    fn the_code_counts_its_trees_and_the_gone_ones() {
        let tree = |present: bool| json!({"present": present});
        let said = json!({"repositories": [
            {"checkouts": [{"trees": [tree(true), tree(false)]}, {"trees": [tree(true)]}]},
            {"checkouts": [{"trees": []}]},
        ]});
        let part = code(&Ok(said));
        assert_eq!(
            part.health,
            Health::Good,
            "a gone tree isn't the code's fault"
        );
        assert_eq!(
            part.side, NO_LOOK,
            "a gone tree is an agent's leftover, which Joel can't act on from the code"
        );
        assert_eq!(
            part.holds.as_deref(),
            Some("2 repositories with 3 trees, 1 with its folder gone"),
            "the gone trees are a fact of what it holds, for whoever tidies"
        );
        assert_eq!(
            part.says,
            "2 repositories with 3 trees, 1 with its folder gone"
        );
        let none = code(&Ok(
            json!({"repositories": [{"checkouts": [{"trees": []}]}]}),
        ));
        assert_eq!(none.says, "1 repository with 0 trees");
        assert_eq!(none.side, NO_LOOK, "trees it holds are no look");
        let trees: Vec<Value> = (0..3289).map(|_| tree(true)).collect();
        let many = code(&Ok(
            json!({"repositories": [{"checkouts": [{"trees": trees}]}]}),
        ));
        assert_eq!(
            many.says, "1 repository with 3,289 trees",
            "a count past a thousand is grouped, as a machine's card says it"
        );
        let gone: Vec<Value> = (0..1204).map(|_| tree(false)).collect();
        let lost = code(&Ok(
            json!({"repositories": [{"checkouts": [{"trees": gone}]}]}),
        ));
        assert_eq!(
            lost.says, "1 repository with 1,204 trees, 1,204 with their folders gone",
            "the gone trees are grouped as the trees are"
        );
    }

    #[test]
    fn sessions_past_a_thousand_are_grouped() {
        let mut said = said_health();
        said["sessions"]["laptop"] = json!({"busy": 1_200, "idle": 3_400, "ended": 0});
        assert_eq!(
            mycelium(&Ok(said)).says,
            "1,202 busy and 3,401 idle sessions on 2 machines; 1 link up",
            "a session count is grouped, as a machine's card says it"
        );
    }
}
