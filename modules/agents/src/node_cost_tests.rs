//! The cases of `node_cost.rs`: what Footprint's part, its list and a
//! machine's page say of each machine's node, from made-up records of
//! one laid on the fixture's machines.

use super::*;
use crate::survey::fixture::Read;

/// A node's record, `busy` sessions busy, with the bar it's held to.
fn node(processor: f64, written: u64, busy: u64) -> Value {
    json!({
        "since": 1_797_240_000_u64, "seconds": 600, "processor": processor,
        "read": 2_404_352, "written": written, "read_calls": 99,
        "read_calls_bytes": 26_192, "memory": 56_782_848, "sent": 3_200_000,
        "disk": 16_384_000, "busy_sessions": busy,
        "bar": {"processor": 0.05, "read": 10_000_000, "written": 1_000_000},
    })
}

/// The fixture's machines, each named in `nodes` saying that node and
/// the rest saying none.
fn machines(read: &Read, nodes: &[(&str, Value)]) -> Vec<Value> {
    let machines = read.survey().machines.into_iter().cloned();
    let with = |mut machine: Value| {
        let named = nodes.iter().find(|(name, _)| machine["name"] == *name);
        let node = named.map_or(Value::Null, |(_, node)| node.clone());
        machine["node"] = node;
        machine
    };
    machines.map(with).collect()
}

fn surveyed<'a>(read: &'a Read, machines: &'a [Value]) -> Survey<'a> {
    Survey {
        machines: machines.iter().collect(),
        ..read.survey()
    }
}

fn row<'a>(made: &'a Made, key: &str) -> &'a Value {
    let found = made.rows.iter().find(|row| row["key"] == key);
    found.unwrap_or_else(|| panic!("{key} is made"))
}

fn saids(row: &Value) -> Vec<&str> {
    let side = row["side"].as_array().expect("a row's side");
    side.iter()
        .filter_map(|item| item["said"].as_str())
        .collect()
}

const REACHED: [&str; 5] = ["harbour", "heron", "osprey", "tern", "lighthouse"];

#[test]
fn with_no_node_read_the_part_says_unread_and_steps_nowhere() {
    let read = Read::new();
    let machines = machines(&read, &[]);
    let survey = surveyed(&read, &machines);
    let made = footprint::place(&survey);
    let part = row(&made, "row:footprint:node");
    assert_eq!(
        (&part["name"], &part["side"], &part["acts"]),
        (
            &json!("The Node Itself"),
            &json!([{"said": "\u{2026}"}]),
            &json!([])
        ),
        "no machine says what its node takes, which is never nought"
    );
    assert_eq!(
        made.rows.last().map(|row| &row["key"]),
        Some(&json!("row:footprint:node")),
        "it is Footprint's last part, with nothing under it"
    );
    assert!(
        place(&survey).rows.is_empty(),
        "and its list holds no machine"
    );
}

#[test]
fn the_part_sums_the_nodes_read_whole_and_steps_to_their_list() {
    let read = Read::new();
    let all: Vec<(&str, Value)> = REACHED
        .iter()
        .map(|name| (*name, node(0.004, 40_000, 0)))
        .collect();
    let machines = machines(&read, &all);
    let survey = surveyed(&read, &machines);
    let made = footprint::place(&survey);
    let part = row(&made, "row:footprint:node");
    assert_eq!(
        saids(part),
        [
            "0.0200 cores",
            "284 MB memory",
            "16.0+ MB sent in the last hour",
            "81.9 MB on disk"
        ],
        "five nodes at rest under their bars: one quiet line, of all five"
    );
    assert_eq!(
        part["acts"],
        json!([{"key": "verb:more", "step": "rows", "to": "footprint/node"}]),
        "it steps to the list of them"
    );
    assert_eq!(
        made.rows.last().map(|row| &row["key"]),
        Some(&json!("row:footprint:node")),
        "and names no machine under it while none is over its bar"
    );
    let short = machines
        .iter()
        .filter(|machine| machine["name"] != "tern")
        .cloned();
    let mut short: Vec<Value> = short.collect();
    let lighthouse = short.iter_mut().find(|one| one["name"] == "lighthouse");
    let lighthouse = lighthouse.expect("lighthouse is listed");
    lighthouse["node"]
        .as_object_mut()
        .expect("its node")
        .remove("processor");
    let made = footprint::place(&surveyed(&read, &short));
    assert_eq!(
        saids(row(&made, "row:footprint:node")),
        [
            "0.0120+ cores",
            "227 MB memory",
            "12.8+ MB sent in the last hour",
            "65.5 MB on disk"
        ],
        "a node that says no processor is in every sum but that one, which is a floor of \
         the three that say it; what was sent is a least wherever it is said"
    );
}

#[test]
fn a_node_over_its_bar_leads_with_what_is_furthest_over() {
    let read = Read::new();
    // The bar a node with two sessions busy says once it raises its own
    // (the node's keeper, 16 December); one of before says the bar at rest.
    let mut busy = node(0.9, 40_000_000, 2);
    busy["bar"] = json!({"processor": 0.07, "read": 10_000_000, "written": 1_500_000});
    let nodes = [
        ("harbour", node(0.012, 10_700_000, 0)),
        ("heron", node(0.12, 40_000, 0)),
        ("osprey", busy),
        ("tern", node(0.004, 40_000, 0)),
        ("skiff", node(0.9, 40_000, 0)),
    ];
    let machines = machines(&read, &nodes);
    let survey = surveyed(&read, &machines);
    let made = footprint::place(&survey);
    let part = row(&made, "row:footprint:node");
    assert_eq!(
        (&part["side"][0], saids(part)[5]),
        (
            &json!({"said": "3 of 4 over their bar", "hue": "warning", "keep": 5}),
            "4 of 5 machines read"
        ),
        "three of the four read are over, the busy one among them; lighthouse says none, \
         and skiff, out of reach, is no part of what is taken now"
    );
    let under: Vec<(&str, &str)> = made
        .rows
        .iter()
        .filter(|row| row["parent"] == "row:footprint:node")
        .map(|row| {
            let said = row["side"][0]["said"].as_str();
            (row["name"].as_str().unwrap_or(""), said.unwrap_or(""))
        })
        .collect();
    assert_eq!(
        under,
        [
            (
                "osprey",
                "40.0 MB written a minute, over its bar of 1.50 MB"
            ),
            (
                "harbour",
                "10.7 MB written a minute, over its bar of 1.00 MB"
            ),
            ("heron", "12.0% of a core, over its bar of 5.00%"),
        ],
        "the part names those over, the furthest first, by what is over"
    );
    let list = place(&survey);
    let names: Vec<&str> = list
        .rows
        .iter()
        .filter_map(|row| row["name"].as_str())
        .collect();
    assert_eq!(
        names,
        ["osprey", "harbour", "heron", "petrel"],
        "the list: the furthest over its own bar first, then the one under"
    );
    assert_eq!(
        (saids(&list.rows[1]), &list.rows[1]["side"][0]["hue"]),
        (
            vec![
                "10.7 MB written a minute, over its bar of 1.00 MB",
                "1.20% of a core",
                "56.8 MB memory",
                "3.20+ MB sent in the last hour",
                "16.4 MB on disk"
            ],
            &Value::Null
        ),
        "a row over on its writing leads with that, then its four figures, in no hue \
         while more than half of those read are over"
    );
    assert_eq!(
        saids(&list.rows[2]),
        [
            "12.0% of a core, over its bar of 5.00%",
            "56.8 MB memory",
            "3.20+ MB sent in the last hour",
            "16.4 MB on disk"
        ],
        "one over on its processor says that once"
    );
    assert_eq!(
        (
            saids(&list.rows[0])[..2].to_vec(),
            &list.rows[0]["side"][0]["hue"]
        ),
        (
            vec![
                "40.0 MB written a minute, over its bar of 1.50 MB",
                "90.0% of a core"
            ],
            &Value::Null
        ),
        "a node with sessions busy is held to the bar its record says, as its node \
         raised it"
    );
}

/// What warns of `nodes`: Footprint's part, the first row of its list
/// and that machine's own page, each by what leads its side.
fn warned(nodes: &[(&str, Value)]) -> [Value; 3] {
    let read = Read::new();
    let machines = machines(&read, nodes);
    let survey = surveyed(&read, &machines);
    let made = footprint::place(&survey);
    let list = place(&survey);
    let first = list.rows[0]["name"].as_str().expect("a row's name");
    let named = figure(
        &format!("machine/{first}"),
        "footprint:node",
        "The Node Itself",
        "\u{2026}",
    );
    let machine = survey.machine(first).expect("the row's machine");
    let paged = on_page(&survey, machine, named).made();
    [
        row(&made, "row:footprint:node")["side"][0].clone(),
        list.rows[0]["side"][0].clone(),
        paged["side"][0].clone(),
    ]
}

// His lead cell's rule of 17 December, when 35 of the 36 nodes read
// were over their bar and every row wore the warning.
#[test]
fn past_half_the_nodes_read_over_only_footprints_part_wears_the_warning() {
    let (over, under) = (node(0.12, 40_000, 0), node(0.004, 40_000, 0));
    let words = "12.0% of a core, over its bar of 5.00%";
    let worn = json!({"said": words, "hue": "warning", "keep": 5});
    let half = [
        ("harbour", over.clone()),
        ("heron", over.clone()),
        ("osprey", under.clone()),
        ("tern", under),
    ];
    assert_eq!(
        warned(&half),
        [
            json!({"said": "2 over the bar", "hue": "warning", "keep": 5}),
            worn.clone(),
            worn
        ],
        "with half of those that say a bar over, each over wears the warning on its own \
         row and on its machine's page"
    );
    let mut most = half;
    most[2].1 = over;
    assert_eq!(
        warned(&most),
        [
            json!({"said": "3 of 4 over their bar", "hue": "warning", "keep": 5}),
            json!({"said": words, "keep": 5}),
            json!({"said": words, "keep": 5}),
        ],
        "with more than half over, the part says how many of those that say a bar and \
         warns once; each row keeps its words and wears no hue"
    );
}

#[test]
fn one_node_over_alone_keeps_its_warning_and_only_a_node_that_says_a_bar_is_counted() {
    let (over, under) = (node(0.12, 40_000, 0), node(0.004, 40_000, 0));
    let words = "12.0% of a core, over its bar of 5.00%";
    let worn = json!({"said": words, "hue": "warning", "keep": 5});
    let alone = json!({"said": "1 over the bar", "hue": "warning", "keep": 5});
    assert_eq!(
        warned(&[("harbour", over.clone())]),
        [alone.clone(), worn.clone(), worn.clone()],
        "the one node read is over: it is said once on its row already, so the row keeps \
         its warning and the part counts it as it does half or fewer"
    );
    // A node from before the bar rode in its record says none, and one
    // just begun says its bar and no rate yet: neither can be over.
    let mut unbarred = under.clone();
    unbarred.as_object_mut().expect("a node").remove("bar");
    let mut unrated = under.clone();
    for key in ["processor", "read", "written"] {
        unrated.as_object_mut().expect("a node").remove(key);
    }
    let both = [("harbour", over.clone()), ("heron", over.clone())];
    assert_eq!(
        warned(&both),
        [
            json!({"said": "2 of 2 over their bar", "hue": "warning", "keep": 5}),
            json!({"said": words, "keep": 5}),
            json!({"said": words, "keep": 5}),
        ],
        "two read and both over is more than half: the part warns once for the two"
    );
    let mixed = [
        ("harbour", over.clone()),
        ("heron", over.clone()),
        ("osprey", unbarred.clone()),
        ("tern", unrated),
    ];
    assert_eq!(
        warned(&mixed),
        [
            json!({"said": "2 of 3 over their bar", "hue": "warning", "keep": 5}),
            json!({"said": words, "keep": 5}),
            json!({"said": words, "keep": 5}),
        ],
        "a node that says no bar can't be over its bar and is in neither number, and one \
         that says its bar and no rate isn't over and is counted: two of three"
    );
    let halved = [
        ("harbour", over.clone()),
        ("heron", under.clone()),
        ("osprey", unbarred.clone()),
    ];
    assert_eq!(
        warned(&halved),
        [alone, worn.clone(), worn],
        "one over of the two that say a bar is half and one alone: it keeps its warning"
    );
    let most = [
        ("harbour", over.clone()),
        ("heron", over.clone()),
        ("osprey", over),
        ("tern", unbarred),
        ("lighthouse", under),
    ];
    assert_eq!(
        warned(&most)[0],
        json!({"said": "3 of 4 over their bar", "hue": "warning", "keep": 5}),
        "and the part says them of those that say a bar, the one that says none left out"
    );
}

#[test]
fn a_key_the_record_leaves_out_says_unread_and_never_nought() {
    let read = Read::new();
    let first = json!({"since": 1_797_249_560_u64, "seconds": 40, "memory": 41_000_000,
        "sent": 0, "disk": 16_384});
    let mut barless = node(0.5, 40_000, 0);
    barless["bar"]["processor"] = json!(0.0);
    let nodes = [
        ("tern", first),
        ("heron", node(0.004, 40_000, 0)),
        ("osprey", barless),
    ];
    let machines = machines(&read, &nodes);
    let survey = surveyed(&read, &machines);
    let list = place(&survey);
    assert_eq!(
        (&list.rows[1]["name"], &list.rows[1]["side"][0]),
        (
            &json!("osprey"),
            &json!({"said": "50.0% of a core", "keep": 4})
        ),
        "a bar of nought holds a figure to nothing: it is said, and never as over"
    );
    let tern = &list.rows[2];
    assert_eq!(
        (&tern["name"], saids(tern)),
        (
            &json!("petrel"),
            vec![
                "\u{2026}",
                "41.0 MB memory",
                "0+ B sent in the last hour",
                "16.4 kB on disk"
            ]
        ),
        "a node in its first minute says no rate, listed after the one held to its bar; \
         what it does say, nothing sent among it, is said"
    );
    let facts = tern["drawer"]["facts"].as_array().expect("its drawer");
    let fact = |name: &str| {
        let found = facts.iter().find(|fact| fact["name"] == name);
        found.and_then(|fact| fact["said"].as_str())
    };
    assert_eq!(
        [
            fact("Processor"),
            fact("Read"),
            fact("Written"),
            fact("Read Calls"),
            fact("Received"),
            fact("Busy Sessions"),
            fact("Bar"),
            fact("Measured Over"),
        ],
        [
            Some("\u{2026}"),
            Some("\u{2026}"),
            Some("\u{2026}"),
            Some("\u{2026}"),
            Some("\u{2026}"),
            Some("\u{2026}"),
            Some("\u{2026}"),
            Some("the last 40 seconds"),
        ],
        "its drawer says each figure unread too, and how long it has measured"
    );
}

#[test]
fn a_nodes_drawer_and_a_machines_page_say_every_figure_of_it() {
    let read = Read::new();
    let machines = machines(&read, &[("heron", node(0.004, 40_000, 0))]);
    let survey = surveyed(&read, &machines);
    let list = place(&survey);
    let heron = &list.rows[0];
    let peek = json!({"key": "verb:details", "step": "drawer"});
    assert_eq!(
        heron["acts"],
        json!([{"key": "verb:more", "step": "rows", "to": "machine/heron"}, peek]),
        "a row steps to its machine's page and opens its drawer"
    );
    assert_eq!(
        heron["drawer"],
        json!({"title": "heron", "facts": [
            {"name": "Processor", "said": "0.400% of a core"},
            {"name": "Memory", "said": "56.8 MB"},
            {"name": "Read", "said": "2.40 MB a minute"},
            {"name": "Written", "said": "40.0 kB a minute"},
            {"name": "Read Calls", "said": "99 a minute \u{b7} 26.2 kB"},
            {"name": "Sent", "said": "3.20+ MB in the last hour"},
            {"name": "Received", "said": "\u{2026}"},
            {"name": "Disk", "said": "16.4 MB"},
            {"name": "Busy Sessions", "said": "0"},
            {"name": "Measured Over", "said": "the last 600 seconds"},
            {"name": "Bar", "said": "5.00% of a core \u{b7} 10.0 MB read a minute \
                \u{b7} 1.00 MB written a minute"},
        ]}),
        "the drawer says what the row hasn't room for, what was received as not yet \
         counted, and the bar"
    );
    let named = || {
        figure(
            "machine/heron",
            "footprint:node",
            "The Node Itself",
            "\u{2026}",
        )
    };
    let paged = on_page(&survey, survey.machine("heron").expect("heron"), named()).made();
    assert_eq!(
        (&paged["side"], &paged["acts"], &paged["drawer"]["facts"]),
        (&heron["side"], &json!([peek]), &heron["drawer"]["facts"]),
        "the machine's own page says the same figures, under the part's name"
    );
    assert_eq!(paged["drawer"]["title"], "The Node Itself");
    let unsaid = on_page(&survey, survey.machine("tern").expect("tern"), named()).made();
    assert_eq!(
        (&unsaid["side"], &unsaid["drawer"]),
        (&json!([{"said": "\u{2026}"}]), &Value::Null),
        "a machine that says no node holds the row's place, unread"
    );
    let mut taking = node(0.004, 40_000, 0);
    taking["received"] = json!(1_000_000);
    let counted = super::tests::machines(&read, &[("heron", taking)]);
    let list = place(&surveyed(&read, &counted));
    assert_eq!(
        list.rows[0]["drawer"]["facts"][6],
        json!({"name": "Received", "said": "1.00+ MB in the last hour"}),
        "what its links took in is said once a node counts it, a least as what they sent"
    );
}

#[test]
fn a_node_is_held_to_its_bar_whatever_runs_and_is_over_only_past_it() {
    let read = Read::new();
    let mut unsaid = node(0.9, 40_000, 0);
    unsaid
        .as_object_mut()
        .expect("a node")
        .remove("busy_sessions");
    let mut fractional = node(0.004, 40_000, 0);
    fractional["written"] = json!(1_500_000.5);
    let nodes = [
        ("harbour", node(0.12, 10_700_000, 3)),
        ("heron", node(0.05, 1_000_000, 0)),
        ("osprey", unsaid),
        ("tern", node(-0.5, 40_000, 0)),
        ("lighthouse", fractional),
    ];
    let machines = machines(&read, &nodes);
    let survey = surveyed(&read, &machines);
    let made = footprint::place(&survey);
    assert_eq!(
        row(&made, "row:footprint:node")["side"][0]["said"],
        "2 over the bar",
        "one at its bar isn't over it, nor one whose figure can't be said; one with \
         three sessions busy and one that doesn't say how many are held to their bars"
    );
    let list = place(&survey);
    let names = list.rows.iter().filter_map(|row| row["name"].as_str());
    assert_eq!(
        names.collect::<Vec<_>>(),
        ["osprey", "harbour", "heron", "lighthouse", "petrel"],
        "each by how near its bar it is, the furthest over first"
    );
    assert_eq!(
        saids(&list.rows[1])[..2],
        [
            "10.7 MB written a minute, over its bar of 1.00 MB",
            "12.0% of a core"
        ],
        "over on two figures, it leads with the one furthest over and says the other plain"
    );
    let first = |at: usize| &list.rows[at]["side"][0];
    assert_eq!(
        [first(2), first(4), first(0)],
        [
            &json!({"said": "5.00% of a core", "keep": 4}),
            &json!({"said": "\u{2026}", "keep": 4}),
            &json!({"said": "90.0% of a core, over its bar of 5.00%", "hue": "warning",
                "keep": 5}),
        ],
        "at its bar is said plain; a share below nought isn't said; a node that doesn't \
         say how many sessions are busy leads with what is over"
    );
}

#[test]
fn footprint_names_three_over_at_most_and_sums_what_each_node_says() {
    let read = Read::new();
    let shares = [0.1, 0.2, 0.3, 0.4, 0.5];
    let over = REACHED.iter().zip(shares);
    let mut nodes: Vec<(&str, Value)> = over
        .map(|(name, share)| (*name, node(share, 40_000, 0)))
        .collect();
    nodes.push(("skiff", node(0.9, 40_000, 0)));
    let machines = machines(&read, &nodes);
    let survey = surveyed(&read, &machines);
    let made = footprint::place(&survey);
    let under = made
        .rows
        .iter()
        .filter(|row| row["parent"] == "row:footprint:node");
    let under: Vec<&str> = under.filter_map(|row| row["name"].as_str()).collect();
    assert_eq!(
        (&row(&made, "row:footprint:node")["side"][0]["said"], under),
        (
            &json!("5 of 5 over their bar"),
            vec!["lighthouse", "petrel", "osprey"]
        ),
        "all five over are counted, and the three furthest over are named"
    );
    let spoken = survey.spoken;
    let named = figure(
        "machine/skiff",
        "footprint:node",
        "The Node Itself",
        "\u{2026}",
    );
    let skiff = survey.machine("skiff").expect("skiff is listed");
    let paged = on_page(&survey, skiff, named).made();
    assert_eq!(
        (&paged["side"], &paged["drawer"]),
        (&json!([{"said": "\u{2026}"}]), &Value::Null),
        "a machine out of reach says nothing of what its node takes now"
    );
    let first = json!({"seconds": 40, "memory": u64::MAX, "sent": 0});
    let mut small = first.clone();
    small["memory"] = json!(2);
    let nodes = [("tern", first), ("heron", small)];
    let short = super::tests::machines(&read, &nodes);
    let made = footprint::place(&surveyed(&read, &short));
    let most = floor(&spoken.bytes(u64::MAX));
    assert_eq!(
        saids(row(&made, "row:footprint:node")),
        [
            "\u{2026}",
            &format!("{most} memory"),
            "0+ B sent in the last hour",
            "\u{2026}",
            "2 of 5 machines read"
        ],
        "what no node says is unread, never nought; the rest are floors of the two read, \
         and a sum past what a number holds stops there"
    );
}

#[test]
fn the_list_holds_fifty_rows_at_most_however_many_machines_say_a_node() {
    let read = Read::new();
    let many: Vec<Value> = (0..120)
        .map(|at| {
            json!({"name": format!("m{at:03}"), "state": "ready",
            "node": node(f64::from(at) / 1000.0, 40_000, 0)})
        })
        .collect();
    let survey = surveyed(&read, &many);
    let list = place(&survey);
    assert_eq!(list.rows.len(), 50, "no list runs past fifty rows");
    assert_eq!(
        (&list.rows[0]["name"], &list.rows[49]["kind"]),
        (&json!("m119"), &json!("heading")),
        "the furthest over its bar leads, and the last row says how many more there are"
    );
}

// The first two records real nodes said, as their keeper read them at
// home on 16 December: a laptop's node with four sessions busy, and a
// cloud machine's at rest.
#[test]
fn the_first_records_real_nodes_said_read_as_their_figures() {
    let read = Read::new();
    let laptop = json!({"since": 1_797_414_474_u64, "seconds": 600, "processor": 0.227,
        "read": 45_875, "written": 9_203_712, "read_calls": 583_720,
        "read_calls_bytes": 164_222_454, "memory": 1_554_665_472_u64, "sent": 60_880_224,
        "disk": 2_117_906_432_u64, "busy_sessions": 4,
        "bar": {"processor": 0.05, "read": 10_000_000, "written": 1_000_000}});
    let cloud = json!({"since": 1_797_415_355_u64, "seconds": 601, "processor": 0.076,
        "read": 0, "written": 845_234, "read_calls": 32_767, "read_calls_bytes": 6_909_957,
        "memory": 74_022_912, "sent": 2_585_066, "disk": 25_219_072, "busy_sessions": 0,
        "bar": {"processor": 0.05, "read": 10_000_000, "written": 1_000_000}});
    let machines = machines(&read, &[("harbour", laptop), ("heron", cloud)]);
    let survey = surveyed(&read, &machines);
    let list = place(&survey);
    assert_eq!(
        [saids(&list.rows[0]), saids(&list.rows[1])],
        [
            vec![
                "9.20 MB written a minute, over its bar of 1.00 MB",
                "22.7% of a core",
                "1.55 GB memory",
                "60.9+ MB sent in the last hour",
                "2.12 GB on disk"
            ],
            vec![
                "7.60% of a core, over its bar of 5.00%",
                "74.0 MB memory",
                "2.59+ MB sent in the last hour",
                "25.2 MB on disk"
            ],
        ],
        "the laptop's node leads with its writing, nine times its bar, though four \
         sessions are busy; the cloud machine's, at rest, with its processor"
    );
    assert_eq!(
        list.rows[0]["drawer"]["facts"][6],
        json!({"name": "Received", "said": "\u{2026}"}),
        "neither says what its links took in yet, which is unread and never nought"
    );
    let made = footprint::place(&survey);
    assert_eq!(
        saids(row(&made, "row:footprint:node")),
        [
            "2 of 2 over their bar",
            "0.303+ cores",
            "1.63+ GB memory",
            "63.5+ MB sent in the last hour",
            "2.14+ GB on disk",
            "2 of 5 machines read"
        ],
        "Footprint sums the two as floors of the five machines reached"
    );
}
