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

#[test]
fn cores_own_table_reads_and_every_part_holds_a_noun() {
    let table = Table::read(include_str!("../../routes.json"));
    let table = table.unwrap_or_else(|why| panic!("core's routes.json was refused: {why}"));
    assert_eq!(table.system, ["system"]);
    for part in &table.parts {
        assert!(!part.nouns.is_empty(), "{} holds no noun", part.name);
    }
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
fn a_noun_with_neither_actions_nor_a_whole_command_is_refused() {
    let empty = table(r#"{ "name": "disk", "about": "the disk" }"#);
    assert_eq!(
        Table::read(&empty).err(),
        Some("disk needs either actions or a command it runs whole".to_owned())
    );
}

#[test]
fn a_route_that_runs_no_command_is_refused() {
    let empty = table(DISK).replace(r#"["disk-guard", "status"]"#, r#"[]"#);
    assert_eq!(
        Table::read(&empty).err(),
        Some("disk show runs no command".to_owned())
    );
}
