use super::*;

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
