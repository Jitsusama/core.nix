use super::*;

/// The root's file with `folders` as the lines of its list, each as a
/// test writes it, and `own` among the checks it gives itself.
fn root(own: &str, folders: &[&str]) -> String {
    let mut text = format!("{{\n  these = [\n    {{ {own} = 1; }}\n  ];\n  folders = [\n");
    for line in folders {
        text.push_str(line);
        text.push('\n');
    }
    text.push_str("  ];\n}\n");
    text
}

/// The files `named` names, as a list's are kept.
fn files(named: &[&str]) -> BTreeSet<String> {
    named.iter().map(|one| (*one).to_owned()).collect()
}

const TWO: [&str; 2] = ["    ./modules/a/checks.nix", "    ./modules/b/checks.nix"];

#[test]
fn a_line_added_to_the_list_or_taken_from_it_moved_the_list_alone() {
    let before = root("own", &TWO);
    let named = files(&["modules/a/checks.nix", "modules/b/checks.nix"]);
    let added = root("own", &[TWO[0], "    ./modules/a/b/checks.nix", TWO[1]]);
    let taken = root("own", &TWO[..1]);

    for after in [added, taken] {
        assert_eq!(
            lines_alone(&before, &after),
            Some(named.clone()),
            "a change of the list's lines alone wasn't read as one: {after}"
        );
    }
}

#[test]
fn a_line_of_the_list_beside_any_other_change_moved_more_than_the_list() {
    let before = root("own", &TWO);
    let after = root("another", &[TWO[0], TWO[1], "    ./modules/c/checks.nix"]);

    assert_eq!(
        lines_alone(&before, &after),
        None,
        "a check the file gives itself moved too, and the change was read as the list's alone"
    );
}

#[test]
fn a_list_holding_anything_but_a_folders_file_is_read_as_none() {
    for odd in [
        "    # ./modules/c/checks.nix",
        "    ./modules/c/default.nix",
        "    ./modules/../checks.nix",
        "    (./modules/c + \"/checks.nix\")",
        "    ./checks.nix",
        "",
    ] {
        let after = root("own", &[TWO[0], odd, TWO[1]]);
        assert_eq!(
            lines_alone(&root("own", &TWO), &after),
            None,
            "a list gaining the line {odd:?} was read as naming folders' files alone"
        );
    }
}

#[test]
fn a_file_with_no_list_or_two_is_read_as_none() {
    let one = root("own", &TWO);
    let twice = format!("{one}{one}");

    for odd in [
        "{ }\n",
        twice.as_str(),
        "{\n  folders = [\n    ./a/checks.nix\n",
    ] {
        assert_eq!(
            lines_alone(&one, odd).or(lines_alone(odd, &one)),
            None,
            "a file whose list can't be told apart was read as moved by its list alone: {odd}"
        );
    }
}

/// What a check read: the root's file and each of `gathered`.
fn read(gathered: &[&str]) -> Reads {
    let mut reads = Reads::default();
    reads.read.insert(ROOT.to_owned());
    reads.read.extend(files(gathered));
    reads
}

#[test]
fn the_list_moved_alone_reaches_only_a_record_holding_every_file_it_named() {
    let listed = Listed(Some(files(&["a/checks.nix", "b/checks.nix"])));
    let never = |_: &str| false;
    let changed = (ROOT, Touched::Changed);

    assert!(
        listed.reaches(&read(&["a/checks.nix", "b/checks.nix"]), changed, &never),
        "a check that keeps every gathered file wasn't reached by a line of the list"
    );
    assert!(
        !listed.reaches(&read(&["a/checks.nix"]), changed, &never),
        "a check that keeps its own folder's file alone was reached by a line of the list"
    );
    assert!(
        listed.reaches(&read(&[]), ("a/checks.nix", Touched::Added), &never)
            == read(&[]).reached_by("a/checks.nix", Touched::Added, &never)
            && listed.reaches(
                &read(&["a/checks.nix"]),
                ("a/checks.nix", Touched::Changed),
                &never
            ),
        "another file than the root's wasn't judged as every change to it is"
    );
}

#[test]
fn a_root_moved_otherwise_reaches_every_record_that_read_it() {
    let never = |_: &str| false;

    assert!(
        Listed(None).reaches(&read(&[]), (ROOT, Touched::Changed), &never),
        "a root that moved by more than its list didn't reach a check that read it"
    );
    assert!(
        Listed(Some(BTreeSet::new())).reaches(&read(&[]), (ROOT, Touched::Changed), &never),
        "a list that named nothing spared a check its change"
    );
}
