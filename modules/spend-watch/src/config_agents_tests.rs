//! Where agents' logs are, as a config names them.

use super::Config;

fn with_agents(pattern: &str, kind: &str) -> Result<(), String> {
    let config = serde_json::json!({
        "sessions": "/s", "runs": "/r", "registry": "/g", "quests": "/q",
        "state": "/t", "agents": [{ "pattern": pattern, "kind": kind }],
    });
    serde_json::from_value::<Config>(config)
        .map_err(|error| error.to_string())?
        .check()
}

// A pattern is a whole path whose each star is one name, so finding
// agents' logs never walks a tree, and a kind is one word.
#[test]
fn agents_logs_are_named_by_a_whole_path() {
    with_agents("/w/*/agents/*/session/*.jsonl", "swarm")
        .expect("a whole path with one name to each star was refused");
    with_agents("w/*/session/*.jsonl", "swarm").expect_err("a relative pattern was taken");
    with_agents("/w/**/*.jsonl", "swarm").expect_err("a pattern that walks a tree was taken");
    with_agents("/w/*.jsonl", "").expect_err("an empty kind was taken");
    with_agents("/w/*.jsonl", "two words").expect_err("a kind of two words was taken");
}
