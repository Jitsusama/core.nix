use super::*;

#[test]
fn a_lent_builder_traces_twenty_at_once() {
    assert_eq!(at_once(64, 500 << 30), 20);
}

#[test]
fn a_builder_traces_no_more_than_half_its_memory_has_room_for() {
    assert_eq!(at_once(64, 72 << 30), 18);
}

#[test]
fn a_builder_traces_on_a_third_of_its_cores() {
    assert_eq!(at_once(54, 500 << 30), 18);
}

#[test]
fn a_builder_traces_between_sixteen_and_twenty_at_once() {
    assert_eq!(at_once(8, 16 << 30), AT_ONCE);
    assert_eq!(at_once(0, 0), AT_ONCE);
    assert_eq!(at_once(256, 2 << 40), AT_ONCE_MOST);
}

/// What a check read: `paths`, and the input sources `inputs`, or none
/// said.
fn reads(paths: &[&str], inputs: Option<&[&str]>) -> Reads {
    let set = |paths: &[&str]| paths.iter().map(|&path| path.to_owned()).collect();
    Reads {
        read: set(paths),
        missing: BTreeSet::new(),
        listed: BTreeSet::new(),
        inputs: inputs.map(set),
        distrusted: None,
    }
}

#[test]
fn a_record_gives_back_each_checks_inputs_and_none_where_none_were_said() {
    let each = BTreeMap::from([
        ("a", reads(&["a.nix"], Some(&["/nix/store/one-source"]))),
        ("b", reads(&["b.nix", "a.nix"], None)),
        ("c", reads(&["c.nix"], Some(&[]))),
    ]);
    let names = ["a".to_owned(), "b".to_owned(), "c".to_owned()];

    let record = kept("tree", names.iter(), &each).to_string();

    let back = from_kept(&record, "tree").expect("the record read back");
    let given: BTreeMap<&str, Reads> = back
        .iter()
        .map(|(name, r)| (name.as_str(), r.clone()))
        .collect();
    assert_eq!(given, each, "the record didn't give back what was kept");
}

#[test]
fn a_record_kept_before_inputs_were_traced_says_none_of_any_check() {
    let record = r#"{"tree": "tree", "names": ["a"], "paths": ["a.nix"],
        "checks": {"a": {"read": [0], "missing": [], "listed": []}}}"#;

    let back = from_kept(record, "tree").expect("the old record read");

    assert_eq!(
        back["a"].inputs, None,
        "an old record said its check's inputs"
    );
    assert_eq!(
        back["a"].read,
        BTreeSet::from(["a.nix".to_owned()]),
        "{back:?}"
    );
}
