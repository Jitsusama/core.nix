//! A rule another machine's node said in a shape this build doesn't
//! read: left out, and told to the log by its shape alone.

use crate::declared::Declared;

/// What another machine's node declares, saying `rules` as what its
/// work needs in its folders.
fn heard(rules: &str) -> Declared {
    let said = format!(
        "{{\"reach\":[],\"outlives\":[],\"costs_money\":false,\"taints\":[],\
         \"needs_in\":{rules}}}"
    );
    serde_json::from_str(&said).unwrap_or_else(|why| panic!("{rules} costs the word: {why}"))
}

/// The lines the log was told on this thread that hold `words`.
fn told(words: &str) -> Vec<String> {
    crate::lines::said_holding(words)
}

// Rules said as text are left out, and the log is told once that
// they came as text, in no word of theirs, however often they are
// said.
#[test]
fn rules_another_node_said_as_no_list_are_told_by_their_shape_alone() {
    for _ in 0..3 {
        let declared = heard("\"gannet-says-so\"");
        assert!(
            declared.needs_in.is_empty(),
            "rules said as text are read: {:?}",
            declared.needs_in
        );
    }
    let said = told("gannet-says-so");
    assert!(
        said.is_empty(),
        "the log holds a word the node said: {said:?}"
    );
    assert_eq!(
        told("what a machine declares as needs_in"),
        [
            "what a machine declares as needs_in was said as text, which this build doesn't know \
          and is left out"
        ],
        "one line, of the shape"
    );
}

// A rule in a shape of its own among the rules is left out alone,
// and the log is told once of its shape: no line a rule, and none
// in the words of the fault.
#[test]
fn a_rule_another_node_said_in_a_shape_not_read_is_told_once_by_its_shape() {
    let rules = "[7,8,9,{\"folders\":[\"build\"],\"needs\":[{\"system\":\"linux\"}]}]";
    for _ in 0..3 {
        let declared = heard(rules);
        assert_eq!(
            declared.needs_in.len(),
            1,
            "the rule this build reads stands and the three counts are left out: {:?}",
            declared.needs_in
        );
    }
    let said = told("isn't read, so it's left out");
    assert!(
        said.is_empty(),
        "the log holds the fault's own words: {said:?}"
    );
    assert_eq!(
        told("a rule a machine declares as needs_in"),
        [
            "a rule a machine declares as needs_in was said as a number, which this build doesn't \
          know and is left out"
        ],
        "one line for the three rules, said three times"
    );
}

// Cores and memory are left out of a rule another node said as they
// are of this machine's own, and the log is told nothing: that
// node's own log was told as it read its file.
#[test]
fn cores_left_out_of_a_rule_another_node_said_are_told_of_nowhere() {
    let rules = "[{\"folders\":[\"build\"],\
                 \"needs\":[{\"cores\":12},{\"memory\":64},{\"system\":\"linux\"}]}]";
    let declared = heard(rules);
    let needs: Vec<_> = declared
        .needs_in
        .iter()
        .map(|rule| rule.needs.len())
        .collect();
    assert_eq!(needs, [1], "the rule keeps what else it needs alone");
    let said = told("is a run's need, never a start's");
    let cores = told("are a run's need, never a start's");
    assert!(
        said.is_empty() && cores.is_empty(),
        "the log was told of what a rule another node said names: {said:?} {cores:?}"
    );
}
