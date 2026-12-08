use super::Table;

/// A table of one part, its nouns as given.
fn table(nouns: &str) -> String {
    format!(
        r#"{{
          "system": {{ "runs": ["system"], "about": "how it stands" }},
          "parts": [
            {{ "name": "solum", "about": "the machines", "nouns": [{nouns}] }},
            {{ "name": "vita", "about": "how it lives", "nouns": [
              {{ "name": "vita", "about": "health", "actions": [
                {{ "name": "show", "runs": ["health"], "about": "how it is" }}
              ] }}
            ] }}
          ]
        }}"#
    )
}

const DISK: &str = r#"{ "name": "disk", "plural": "disks", "about": "the disk", "actions": [
  { "name": "show", "runs": ["disk-guard", "status"], "about": "how full" }
] }"#;

/// Two parts, solum and vita, each holding the nouns given.
fn parts(solum: &str, vita: &str) -> String {
    format!(
        r#"{{
          "system": {{ "runs": ["system"], "about": "how it stands" }},
          "parts": [
            {{ "name": "solum", "about": "the machines", "nouns": [{solum}] }},
            {{ "name": "vita", "about": "how it lives", "nouns": [{vita}] }}
          ]
        }}"#
    )
}

#[test]
fn cores_own_table_reads() {
    let table = Table::read(include_str!("../../routes.json"));
    let table = table.unwrap_or_else(|why| panic!("core's routes.json was refused: {why}"));
    assert_eq!(table.system, ["system", "status"]);
}

// Every part holding a noun is the reader's rule, not core's table's
// luck: a part with none is refused as it's read.
#[test]
fn a_part_holding_no_noun_is_refused() {
    let empty = table(DISK).replace(&format!("[{DISK}]"), "[]");
    assert_eq!(
        Table::read(&empty).err(),
        Some("solum has no nouns".to_owned())
    );
}

#[test]
fn a_part_listed_twice_is_refused() {
    let twice = table(DISK).replace(
        r#"{ "name": "vita", "about": "how it lives""#,
        &format!(
            r#"{{ "name": "solum", "about": "again", "nouns": [{DISK}] }},
            {{ "name": "vita", "about": "how it lives""#
        ),
    );
    assert_eq!(
        Table::read(&twice).err(),
        Some("the part solum is in the table twice".to_owned())
    );
}

// Typing a noun alone would reach only the first part holding it, so a
// noun two parts hold is refused, by its plural as by its name.
#[test]
fn a_noun_two_parts_hold_is_refused() {
    let both = parts(DISK, DISK);
    assert_eq!(
        Table::read(&both).err(),
        Some("disk is a noun of both solum and vita".to_owned())
    );
    let plural = parts(
        DISK,
        r#"{ "name": "drive", "plural": "disks", "about": "x", "runs": ["x"] }"#,
    );
    assert_eq!(
        Table::read(&plural).err(),
        Some("disks is a noun of both solum and vita".to_owned())
    );
}

#[test]
fn an_action_a_noun_holds_twice_is_refused() {
    let twice = table(DISK).replace(
        r#""about": "how full" }"#,
        r#""about": "how full" },
          { "name": "show", "runs": ["df"], "about": "again" }"#,
    );
    assert_eq!(
        Table::read(&twice).err(),
        Some("disk has the action show twice".to_owned())
    );
}

#[test]
fn a_noun_is_found_by_its_name_or_its_plural_in_any_part() {
    let table = Table::read(&table(DISK)).unwrap_or_else(|why| panic!("refused: {why}"));
    let by_name = table.noun("disk").map(|noun| noun.name.as_str());
    let by_plural = table.noun("disks").map(|noun| noun.name.as_str());
    assert_eq!((by_name, by_plural), (Some("disk"), Some("disk")));
}

#[test]
fn a_word_that_would_name_two_things_is_refused() {
    let doubled = table(r#"{ "name": "vita", "about": "x", "runs": ["x"] }"#);
    assert_eq!(
        Table::read(&doubled).err(),
        Some("vita is a noun of solum and a part".to_owned())
    );
    let plural = table(&format!(
        r#"{DISK}, {{ "name": "drive", "plural": "disk", "about": "x", "runs": ["x"] }}"#
    ));
    assert_eq!(
        Table::read(&plural).err(),
        Some("disk names two nouns of solum".to_owned())
    );
}

#[test]
fn an_action_that_would_hide_a_noun_of_its_own_part_is_refused() {
    let hidden = r#"{
      "system": { "runs": ["system"], "about": "how it stands" },
      "parts": [ { "name": "vita", "about": "how it lives", "nouns": [
        { "name": "pain", "about": "what hurts", "runs": ["pain-points"] },
        { "name": "vita", "about": "health", "actions": [
          { "name": "pain", "runs": ["pain-points"], "about": "what hurts" }
        ] }
      ] } ]
    }"#;
    assert_eq!(
        Table::read(hidden).err(),
        Some("vita pain is both vita's action and a noun of the part".to_owned())
    );
}

#[test]
fn a_noun_and_an_action_answer_to_the_words_they_went_by() {
    let renamed = table(
        r#"{ "name": "drive", "plural": "drives", "was": ["disk", "disks"], "about": "x",
             "actions": [{ "name": "show-all", "was": ["show"], "runs": ["df"], "about": "x" }] }"#,
    );
    let table = Table::read(&renamed).unwrap_or_else(|why| panic!("refused: {why}"));
    for word in ["drive", "drives", "disk", "disks"] {
        let noun = table.noun(word).map(|noun| noun.name.as_str());
        assert_eq!(noun, Some("drive"), "{word}");
    }
    let action = table.noun("disk").and_then(|noun| noun.action("show"));
    assert_eq!(action.map(|action| action.name.as_str()), Some("show-all"));
}

#[test]
fn a_word_a_noun_went_by_that_another_holds_is_refused() {
    let both = table(&format!(
        r#"{DISK}, {{ "name": "drive", "was": ["disks"], "about": "x", "runs": ["x"] }}"#
    ));
    assert_eq!(
        Table::read(&both).err(),
        Some("disks names two nouns of solum".to_owned())
    );
    let action = table(DISK).replace(
        r#""about": "how full" }"#,
        r#""about": "how full" },
          { "name": "show-all", "was": ["show"], "runs": ["df"], "about": "again" }"#,
    );
    assert_eq!(
        Table::read(&action).err(),
        Some("disk has the action show twice".to_owned())
    );
}

#[test]
fn a_word_omni_answers_itself_is_refused_as_a_part_or_noun() {
    for word in ["status", "help", "completion"] {
        let noun = table(&format!(
            r#"{{ "name": "{word}", "about": "x", "runs": ["x"] }}"#
        ));
        assert_eq!(
            Table::read(&noun).err(),
            Some(format!("{word} is omni's own word, so no noun may take it"))
        );
        let part = table(DISK).replace(r#""name": "solum""#, &format!(r#""name": "{word}""#));
        assert_eq!(
            Table::read(&part).err(),
            Some(format!("{word} is omni's own word, so no part may take it"))
        );
    }
}

#[test]
fn a_noun_whose_words_may_be_private_is_read_so() {
    let unsaid = table(DISK).replace(
        r#""plural": "disks","#,
        r#""plural": "disks", "unsaid": true,"#,
    );
    let table = Table::read(&unsaid).unwrap_or_else(|why| panic!("refused: {why}"));
    assert_eq!(table.noun("disk").map(|noun| noun.unsaid), Some(true));
    let core = crate::testing::core();
    assert_eq!(core.noun("secret").map(|noun| noun.unsaid), Some(true));
}

#[test]
fn a_noun_a_part_held_before_is_another_parts() {
    let lamp = r#"{ "name": "lamp", "about": "the lamp", "runs": ["lamp"] }"#;
    let had = |words: &str| {
        parts(DISK, lamp).replace(
            r#""name": "vita", "about": "how it lives","#,
            &format!(r#""name": "vita", "about": "how it lives", "had": [{words}],"#),
        )
    };
    let table = Table::read(&had(r#""disk""#)).unwrap_or_else(|why| panic!("refused: {why}"));
    assert_eq!(
        table.part("vita").map(|part| part.had.clone()),
        Some(vec!["disk".to_owned()])
    );
    for word in ["lamp", "oven"] {
        assert_eq!(
            Table::read(&had(&format!(r#""{word}""#))).err(),
            Some(format!("vita had {word}, which no other part holds"))
        );
    }
    assert_eq!(
        Table::read(&had(r#""""#)).err(),
        Some("vita's had holds an empty word or none".to_owned())
    );
}

#[test]
fn a_noun_with_neither_actions_nor_a_whole_command_is_refused() {
    let empty = table(r#"{ "name": "disk", "about": "the disk" }"#);
    assert_eq!(
        Table::read(&empty).err(),
        Some("disk needs either actions or a command it runs whole".to_owned())
    );
}

#[test]
fn a_route_that_runs_no_command_is_refused() {
    let empty = table(DISK).replace(r#"["disk-guard", "status"]"#, r"[]");
    assert_eq!(
        Table::read(&empty).err(),
        Some("disk show runs no command".to_owned())
    );
}

#[test]
fn a_program_said_to_complete_is_one_a_route_runs() {
    let completing =
        |programs: &str| table(DISK).replacen('{', &format!(r#"{{ "completes": {programs},"#), 1);
    let read = Table::read(&completing(r#"["health", "disk-guard"]"#));
    let read = read.unwrap_or_else(|why| panic!("two programs its routes run were refused: {why}"));
    assert_eq!(read.completes, ["health", "disk-guard"]);
    assert_eq!(
        Table::read(&completing(r#"["disk-guard", "portal"]"#)).err(),
        Some("portal completes, and no route runs it".to_owned())
    );
    assert_eq!(
        Table::read(&completing(r#"["disk-guard", ""]"#)).err(),
        Some("the table's completes holds an empty word or none".to_owned())
    );
    // Core's own names the portal, which going to a session runs.
    let core = Table::read(include_str!("../../routes.json"));
    let core = core.unwrap_or_else(|why| panic!("core's routes.json was refused: {why}"));
    assert_eq!(core.completes, ["portal"]);
}
