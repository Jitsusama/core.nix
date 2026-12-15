//! A cell a basin makes names the basin it is one of.

use std::fs;

use super::super::read;

#[test]
fn a_cell_names_the_basin_it_is_one_of() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let file = folder.path().join("declared.json");
    fs::write(
        &file,
        r#"{"reach": ["internet", "moorage"], "outlives": [],
                "costs_money": true, "taints": [], "basin": "shoal"}"#,
    )
    .expect("the configuration is written");
    let declared = read(&file).expect("it reads");
    assert_eq!(
        declared.basin.as_deref(),
        Some("shoal"),
        "the basin reads as declared"
    );
    let longest = format!("b{}", "-1".repeat(31));
    for named in ["basin-1", "9", longest.as_str()] {
        fs::write(
            &file,
            format!(
                r#"{{"reach": [], "outlives": [], "costs_money": false, "taints": [],
                        "basin": "{named}"}}"#
            ),
        )
        .expect("written");
        assert_eq!(
            read(&file).expect("it reads").basin.as_deref(),
            Some(named),
            "{named} is a basin's name"
        );
    }
    let said = serde_json::to_value(&declared).expect("it says itself");
    assert_eq!(
        said["basin"], "shoal",
        "and is said again when the declaration is written out"
    );
    for misshapen in [
        "7",
        r#"{"name": "shoal"}"#,
        r#""""#,
        r#""Shoal Basin""#,
        r#""Shoal""#,
        r#""shoal<script>""#,
        r#""-""#,
        r#""-shoal""#,
        r#""shoal-""#,
    ] {
        fs::write(
            &file,
            format!(
                r#"{{"reach": ["internet"], "outlives": [], "costs_money": true,
                        "taints": [], "basin": {misshapen}}}"#
            ),
        )
        .expect("written");
        let spoiled = read(&file).expect("a misshapen basin spoils only itself");
        assert_eq!(spoiled.basin, None, "{misshapen} names no basin");
        assert!(
            spoiled.costs_money,
            "{misshapen} leaves the rest of the declaration standing"
        );
    }
    fs::write(
        &file,
        format!(
            r#"{{"reach": [], "outlives": [], "costs_money": false, "taints": [],
                    "basin": "{}"}}"#,
            "b".repeat(64)
        ),
    )
    .expect("written");
    assert_eq!(
        read(&file).expect("it reads").basin,
        None,
        "a basin's name past 63 characters names none"
    );
    fs::write(
        &file,
        r#"{"reach": [], "outlives": [], "costs_money": false, "taints": []}"#,
    )
    .expect("written");
    let lasting = read(&file).expect("it reads");
    assert_eq!(lasting.basin, None, "a machine of no basin names none");
    assert_eq!(lasting.kept_lively, None, "nor is it kept lively");
    assert!(
        serde_json::to_value(&lasting)
            .expect("it says itself")
            .get("basin")
            .is_none(),
        "and says nothing of one"
    );
}
