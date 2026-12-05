//! Which `flake.lock` changes may leave the lock's area untouched:
//! those moving only inputs `lock-after.txt` names, which nothing else in
//! the lock reads, so their VM tests run after the merge.

/// The list of flake inputs whose lock may move alone with no VM test run
/// first. It is read from a change's merge base, never built in as the
/// areas are, so a change editing it beside the lock can't let itself
/// through.
pub const LOCK_AFTER: &str = "tools/merge-net/lock-after.txt";

/// The lock file, whose area this list lets a change leave untouched.
pub const LOCK: &str = "flake.lock";

/// The inputs a `lock-after.txt` of `text` names, one a line, skipping
/// comments and blank lines.
pub fn lock_after(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

/// The nodes of a lock file that differ between `base` and `head`, those
/// one holds and the other doesn't among them, read from each file's
/// `nodes`, so a change of its layout alone moves none. `None` when either
/// doesn't read as a lock.
pub fn lock_moved(base: &str, head: &str) -> Option<Vec<String>> {
    let (base, head) = (nodes(base)?, nodes(head)?);
    let mut moved: Vec<String> = base
        .keys()
        .chain(head.keys())
        .filter(|name| base.get(*name) != head.get(*name))
        .cloned()
        .collect();
    moved.sort();
    moved.dedup();
    Some(moved)
}

/// A lock's `nodes`, or `None` when it doesn't read as one.
fn nodes(text: &str) -> Option<serde_json::Map<String, serde_json::Value>> {
    serde_json::from_str::<serde_json::Value>(text)
        .ok()?
        .get("nodes")?
        .as_object()
        .cloned()
}

/// The nodes of the lock of `text` that the root's inputs `after` name,
/// each beside the input naming it, as
/// the root's own `inputs` resolves each, so a node keyed apart from its
/// input's name is still found, and an input that follows another names
/// none. Refused, saying why, when it doesn't read, or when anything else
/// reads one of them, by its key or by a follow through its input: a node
/// other than those, since moving it would move what that node builds, or
/// another of the root's own inputs, which would move with it unexamined.
/// An input written in neither form counts as reading one.
fn let_through(text: &str, after: &[String]) -> Result<Vec<(String, String)>, String> {
    let unread = || "it doesn't read as a lock".to_owned();
    let nodes = nodes(text).ok_or_else(unread)?;
    let lock: serde_json::Value = serde_json::from_str(text).map_err(|_| unread())?;
    let root = lock
        .get("root")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(unread)?;
    let inputs = nodes
        .get(root)
        .and_then(|node| node.get("inputs"))
        .and_then(serde_json::Value::as_object)
        .ok_or_else(unread)?;
    let named_by: Vec<(String, String)> = after
        .iter()
        .filter_map(|name| Some((name.clone(), inputs.get(name)?.as_str()?.to_owned())))
        .collect();
    let keys: Vec<&String> = named_by.iter().map(|(_, key)| key).collect();
    let reads_one = |input: &serde_json::Value| match input {
        serde_json::Value::String(key) => keys.contains(&key),
        serde_json::Value::Array(path) => path
            .first()
            .and_then(serde_json::Value::as_str)
            .is_some_and(|first| after.iter().any(|name| name == first)),
        _ => true,
    };
    let named = after.join(" ");
    let reader = nodes
        .iter()
        .filter(|(key, _)| *key != root && !keys.contains(key))
        .find(|(_, node)| {
            node.get("inputs")
                .and_then(serde_json::Value::as_object)
                .is_some_and(|inputs| inputs.values().any(&reads_one))
        });
    if let Some((key, _)) = reader {
        return Err(format!("its node {key} reads {named}"));
    }
    let follower = inputs
        .iter()
        .filter(|(name, _)| !after.contains(name))
        .find(|(_, input)| reads_one(input));
    if let Some((name, _)) = follower {
        return Err(format!("the root's input {name} reads {named}"));
    }
    Ok(named_by)
}

/// Whether a lock moving from `base` to `head` may run its VM tests after
/// the merge. It may when it moves at least one node, every node it
/// moves is that of an input `after` names on both sides, and it keeps
/// its version, which says how Nix reads every node. Otherwise it says
/// why not: a lock that doesn't read, moves any other node (the root's
/// own list of inputs among them), or has anything else reading one of
/// those, on either side, runs them first.
///
/// `Ok` holds the inputs whose nodes it moves, each by the name the root
/// gives it, sorted, as `lock-after.txt` and must-run.txt's `lock:`
/// areas name an input, never by its node's key. Nix numbers a key apart
/// (`mycelium_2`) once the plain one is taken by another node's own
/// mycelium: named by that key, a let-through lock touched no area, and
/// merged with no VM test named for it. The refusal names the nodes by
/// their keys, and says so, since the list a person then opens names
/// inputs.
pub fn lock_judged(base: &str, head: &str, after: &[String]) -> Result<Vec<String>, String> {
    let moved = lock_moved(base, head).ok_or("it doesn't read as a lock")?;
    if moved.is_empty() {
        return Err("it moves no input".to_owned());
    }
    if version(base) != version(head) {
        return Err(
            "it changes the lock's version, which says how Nix reads every node".to_owned(),
        );
    }
    let before = let_through(base, after).map_err(|why| format!("at the merge base, {why}"))?;
    let now = let_through(head, after)?;
    let keyed = |side: &[(String, String)], node: &String| side.iter().any(|(_, key)| key == node);
    let others: Vec<&str> = moved
        .iter()
        .filter(|node| !(keyed(&before, node) && keyed(&now, node)))
        .map(String::as_str)
        .collect();
    if others.is_empty() {
        let mut inputs: Vec<String> = now
            .into_iter()
            .filter(|(_, key)| moved.contains(key))
            .map(|(name, _)| name)
            .collect();
        inputs.sort();
        Ok(inputs)
    } else {
        // #8111's council, F21: a key that reads as a listed input's
        // name sent a person to a list that names it.
        let apart: Vec<String> = now
            .iter()
            .filter(|(name, key)| name != key)
            .map(|(name, key)| format!("its input {name} is the node keyed {key}"))
            .collect();
        let apart = if apart.is_empty() {
            String::new()
        } else {
            format!(" ({})", apart.join(", "))
        };
        Err(format!(
            "it moves the node keyed {}, which isn't the node of a root input \
             lock-after.txt names{apart}; only the root's own inputs can be named there",
            others.join(", the node keyed ")
        ))
    }
}

/// A lock's `version`, or nothing when it doesn't read or holds none.
fn version(text: &str) -> Option<serde_json::Value> {
    serde_json::from_str::<serde_json::Value>(text)
        .ok()?
        .get("version")
        .cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str) -> Vec<String> {
        text.split_whitespace().map(str::to_owned).collect()
    }

    /// A lock holding a root and the nodes named, each at `rev` beside it.
    fn lock(nodes: &[(&str, &str)]) -> String {
        let mut all = serde_json::Map::new();
        let inputs: serde_json::Map<String, serde_json::Value> = nodes
            .iter()
            .map(|(name, _)| ((*name).to_owned(), serde_json::json!(name)))
            .collect();
        all.insert("root".to_owned(), serde_json::json!({ "inputs": inputs }));
        for (name, rev) in nodes {
            all.insert(
                (*name).to_owned(),
                serde_json::json!({ "locked": { "rev": rev, "narHash": format!("sha256-{rev}") } }),
            );
        }
        serde_json::json!({ "nodes": all, "root": "root", "version": 7 }).to_string()
    }

    /// Whether `lock_judged` lets a lock moving from `base` to `head` run
    /// its VM tests after the merge.
    fn lock_runs_after(base: &str, head: &str, after: &[String]) -> bool {
        lock_judged(base, head, after).is_ok()
    }

    #[test]
    fn a_lock_moving_only_mycelium_runs_its_vm_tests_after() {
        let after = words("mycelium");
        let base = lock(&[("mycelium", "a"), ("nixpkgs", "n")]);
        let head = lock(&[("mycelium", "b"), ("nixpkgs", "n")]);
        assert_eq!(lock_moved(&base, &head), Some(words("mycelium")));
        assert!(
            lock_runs_after(&base, &head, &after),
            "a lock moving only mycelium should run its VM tests after"
        );
    }

    #[test]
    fn a_lock_moving_mycelium_and_nixpkgs_runs_its_vm_tests_first() {
        let after = words("mycelium");
        let base = lock(&[("mycelium", "a"), ("nixpkgs", "n")]);
        let head = lock(&[("mycelium", "b"), ("nixpkgs", "m")]);
        assert_eq!(lock_moved(&base, &head), Some(words("mycelium nixpkgs")));
        assert!(
            !lock_runs_after(&base, &head, &after),
            "a lock moving nixpkgs too should run its VM tests first"
        );
    }

    #[test]
    fn a_lock_gaining_an_input_runs_its_vm_tests_first() {
        // The new node and the root's list of inputs both move, and
        // neither is one that may move alone.
        let after = words("mycelium");
        let base = lock(&[("mycelium", "a")]);
        let head = lock(&[("mycelium", "b"), ("extra", "e")]);
        assert_eq!(lock_moved(&base, &head), Some(words("extra mycelium root")));
        assert!(
            !lock_runs_after(&base, &head, &after),
            "a lock gaining an input should run its VM tests first"
        );
    }

    #[test]
    fn a_lock_that_does_not_read_runs_its_vm_tests_first() {
        let after = words("mycelium");
        let base = lock(&[("mycelium", "a")]);
        assert_eq!(lock_moved(&base, "{ not a lock"), None);
        assert!(
            !lock_runs_after(&base, "{ not a lock", &after),
            "a lock that doesn't parse should run its VM tests first"
        );
        assert!(
            !lock_runs_after(&base, "{\"version\": 7}", &after),
            "a lock with no nodes should run its VM tests first"
        );
    }

    #[test]
    fn a_lock_whose_nodes_stay_runs_its_vm_tests_first() {
        // Only its layout moved, so nothing says the change is one of the
        // inputs let through.
        let after = words("mycelium");
        let base = lock(&[("mycelium", "a")]);
        let spaced = serde_json::to_string_pretty(
            &serde_json::from_str::<serde_json::Value>(&base).unwrap(),
        )
        .unwrap();
        assert_eq!(lock_moved(&base, &spaced), Some(Vec::new()));
        assert!(
            !lock_runs_after(&base, &spaced, &after),
            "a lock whose layout alone moved should run its VM tests first"
        );
    }

    #[test]
    fn the_inputs_let_through_are_mycelium() {
        assert_eq!(
            lock_after(include_str!("../../lock-after.txt")),
            words("mycelium")
        );
    }

    /// A lock whose root names `inputs`, holding `nodes` as given.
    fn shaped(inputs: &serde_json::Value, nodes: &[(&str, serde_json::Value)]) -> String {
        let mut all = serde_json::Map::new();
        all.insert("root".to_owned(), serde_json::json!({ "inputs": inputs }));
        for (key, node) in nodes {
            all.insert((*key).to_owned(), node.clone());
        }
        serde_json::json!({ "nodes": all, "root": "root", "version": 7 }).to_string()
    }

    fn at(rev: &str) -> serde_json::Value {
        serde_json::json!({ "locked": { "rev": rev } })
    }

    #[test]
    fn an_input_is_found_by_the_node_its_root_names() {
        let after = words("mycelium");
        let inputs = serde_json::json!({ "mycelium": "mycelium_2", "nixpkgs": "nixpkgs" });
        let base = shaped(&inputs, &[("mycelium_2", at("a")), ("nixpkgs", at("n"))]);
        let head = shaped(&inputs, &[("mycelium_2", at("b")), ("nixpkgs", at("n"))]);
        assert!(
            lock_runs_after(&base, &head, &after),
            "a node keyed apart from its input's name should still be let through"
        );
        // #8100's council, F27, F34, F42 and F48: named by its node's
        // key, such a lock stood as `lock:mycelium_2`, which no area of
        // must-run.txt names, so the window test wasn't asked of it.
        assert_eq!(
            lock_judged(&base, &head, &after),
            Ok(words("mycelium")),
            "a lock let through didn't name its input as the root names it"
        );
        let keyed = serde_json::json!({ "mycelium": "nixpkgs", "nixpkgs": "mycelium" });
        let base = shaped(&keyed, &[("mycelium", at("a")), ("nixpkgs", at("n"))]);
        let head = shaped(&keyed, &[("mycelium", at("b")), ("nixpkgs", at("n"))]);
        assert!(
            !lock_runs_after(&base, &head, &after),
            "a node keyed mycelium that the root reads as another input should run first"
        );
    }

    #[test]
    fn a_node_reading_a_let_through_input_runs_its_vm_tests_first() {
        let after = words("mycelium");
        let inputs = serde_json::json!({ "mycelium": "mycelium", "tool": "tool" });
        let tool = |reads: serde_json::Value| serde_json::json!({ "locked": { "rev": "t" }, "inputs": { "m": reads } });
        for (reads, how) in [
            (serde_json::json!("mycelium"), "by its key"),
            (serde_json::json!(["mycelium", "nixpkgs"]), "by a follow"),
        ] {
            let base = shaped(
                &inputs,
                &[("mycelium", at("a")), ("tool", tool(reads.clone()))],
            );
            let head = shaped(&inputs, &[("mycelium", at("b")), ("tool", tool(reads))]);
            assert!(
                !lock_runs_after(&base, &head, &after),
                "another node reading mycelium {how} should run its VM tests first"
            );
        }
    }

    #[test]
    fn a_let_through_node_following_another_input_is_let_through() {
        // mycelium's own nixpkgs follows the root's, as core's lock has it.
        let after = words("mycelium");
        let inputs = serde_json::json!({ "mycelium": "mycelium", "nixpkgs": "nixpkgs" });
        let mycelium = |rev: &str| serde_json::json!({ "locked": { "rev": rev }, "inputs": { "nixpkgs": ["nixpkgs"] } });
        let base = shaped(
            &inputs,
            &[("mycelium", mycelium("a")), ("nixpkgs", at("n"))],
        );
        let head = shaped(
            &inputs,
            &[("mycelium", mycelium("b")), ("nixpkgs", at("n"))],
        );
        assert!(
            lock_runs_after(&base, &head, &after),
            "mycelium following the root's nixpkgs should still be let through"
        );
    }

    #[test]
    fn a_root_input_reading_a_let_through_input_runs_its_vm_tests_first() {
        // An input of the root's own that follows mycelium, or names its
        // node, would move with each bump unexamined.
        let after = words("mycelium");
        for (reads, how) in [
            (serde_json::json!(["mycelium"]), "by a follow"),
            (serde_json::json!("mycelium"), "by its key"),
        ] {
            let inputs = serde_json::json!({ "mycelium": "mycelium", "foo": reads });
            let base = shaped(&inputs, &[("mycelium", at("a"))]);
            let head = shaped(&inputs, &[("mycelium", at("b"))]);
            let judged = lock_judged(&base, &head, &after);
            assert!(
                judged.as_ref().is_err_and(|why| why.contains("foo")),
                "a root input reading mycelium {how} should run first, naming it, not {judged:?}"
            );
        }
    }

    #[test]
    fn let_through_inputs_may_read_each_other() {
        // Both move only when the list names both, so one reading the
        // other is no reader from outside.
        let after = words("mycelium tool");
        let inputs = serde_json::json!({ "mycelium": "mycelium", "tool": "tool" });
        let tool = serde_json::json!({ "locked": { "rev": "t" }, "inputs": { "m": "mycelium" } });
        let base = shaped(&inputs, &[("mycelium", at("a")), ("tool", tool.clone())]);
        let head = shaped(&inputs, &[("mycelium", at("b")), ("tool", tool)]);
        assert!(
            lock_runs_after(&base, &head, &after),
            "a listed input reading another listed one should still be let through"
        );
        // #8111's council, F1 and F7: every case that read what was let
        // through listed one input, so naming each listed input, moved
        // or not, passed them all.
        assert_eq!(
            lock_judged(&base, &head, &words("tool mycelium")),
            Ok(words("mycelium")),
            "a listed input whose node didn't move was named as moved"
        );
        let moved = serde_json::json!({ "locked": { "rev": "u" }, "inputs": { "m": "mycelium" } });
        let both = shaped(&inputs, &[("mycelium", at("b")), ("tool", moved)]);
        assert_eq!(
            lock_judged(&base, &both, &words("tool mycelium")),
            Ok(words("mycelium tool")),
            "the inputs a lock moves weren't named in their order"
        );
    }

    #[test]
    fn a_refusal_names_a_node_by_its_key_and_says_which_input_is_keyed_apart() {
        // The root's mycelium is the node `mycelium_2`, and its agents'
        // own is keyed `mycelium`, the word lock-after.txt holds.
        let after = words("mycelium");
        let inputs = serde_json::json!({ "agents": "agents", "mycelium": "mycelium_2" });
        let agents = serde_json::json!({ "locked": { "rev": "t" }, "inputs": { "m": "mycelium" } });
        let nodes = |ours: &str, theirs: &str| {
            shaped(
                &inputs,
                &[
                    ("mycelium_2", at(ours)),
                    ("mycelium", at(theirs)),
                    ("agents", agents.clone()),
                ],
            )
        };
        let judged = lock_judged(&nodes("a", "x"), &nodes("b", "y"), &after);
        let why = judged.expect_err("a lock moving another input's own mycelium was let through");
        assert!(
            why.contains("the node keyed mycelium,")
                && why.contains("its input mycelium is the node keyed mycelium_2"),
            "the refusal reads as though the listed input were unlisted: {why}"
        );
    }

    #[test]
    fn an_input_written_in_neither_form_runs_its_vm_tests_first() {
        let after = words("mycelium");
        let inputs = serde_json::json!({ "mycelium": "mycelium", "odd": "odd" });
        let odd = serde_json::json!({ "locked": { "rev": "o" }, "inputs": { "x": 3 } });
        let base = shaped(&inputs, &[("mycelium", at("a")), ("odd", odd.clone())]);
        let head = shaped(&inputs, &[("mycelium", at("b")), ("odd", odd)]);
        assert!(
            !lock_runs_after(&base, &head, &after),
            "an input that is neither a key nor a follow should count as reading mycelium"
        );
    }

    #[test]
    fn a_lock_changing_its_version_runs_its_vm_tests_first() {
        let after = words("mycelium");
        let base = lock(&[("mycelium", "a")]);
        let mut head: serde_json::Value =
            serde_json::from_str(&lock(&[("mycelium", "b")])).unwrap();
        head["version"] = serde_json::json!(8);
        let judged = lock_judged(&base, &head.to_string(), &after);
        assert!(
            judged.as_ref().is_err_and(|why| why.contains("version")),
            "a lock changing its version beside mycelium should run first, not {judged:?}"
        );
    }

    #[test]
    fn a_let_through_input_gaining_a_node_of_its_own_says_it_cant_be_named() {
        // Round 2 of #6039: mycelium taking up a crane of its own moved a
        // node no root input names, and the refusal pointed at a list
        // entry that could never let it through.
        let after = words("mycelium");
        let inputs = serde_json::json!({ "mycelium": "mycelium" });
        let mycelium =
            serde_json::json!({ "locked": { "rev": "b" }, "inputs": { "crane": "crane" } });
        let base = shaped(&inputs, &[("mycelium", at("a"))]);
        let head = shaped(&inputs, &[("mycelium", mycelium), ("crane", at("c"))]);
        let judged = lock_judged(&base, &head, &after);
        assert!(
            judged
                .as_ref()
                .is_err_and(|why| why.contains("crane") && why.contains("root's own inputs")),
            "a node only mycelium reads should run first, saying the list can't name it, not \
             {judged:?}"
        );
    }

    #[test]
    fn an_empty_list_lets_no_lock_through() {
        let base = lock(&[("mycelium", "a")]);
        let head = lock(&[("mycelium", "b")]);
        let judged = lock_judged(&base, &head, &[]);
        assert!(
            judged.as_ref().is_err_and(|why| why.contains("mycelium")),
            "with nothing listed, a mycelium move should run first, naming it, not {judged:?}"
        );
    }
}
