//! Every test of a kind sent, by how its name opens.
//!
//! `tests`, in `elsewhere.json`, names each test sent, one by one, by
//! the hand of the machines' keeper. `every` names how a test's name
//! opens instead, with the quiet seconds of any test that opens so and
//! has no row of its own: `vm-` sends every VM test, and an empty
//! opening every check there is. Where two openings fit a name, the
//! longer says more of the test and gives its seconds. A plan with an
//! `every` names no machine a run must be made on, unless it pins one:
//! a run is counted from whichever machine says it took it.

use std::collections::BTreeMap;

use serde_json::Value;

/// The openings the `every` of what a plan's file `said` names, each
/// with its quiet seconds: none where it has no `every`.
pub(super) fn openings(said: &Value) -> Result<BTreeMap<String, u64>, String> {
    let table = match &said["every"] {
        Value::Null => return Ok(BTreeMap::new()),
        Value::Object(table) => table,
        _ => {
            return Err(
                "`every` isn't a table of how names open and their quiet seconds".to_owned(),
            );
        }
    };
    table
        .iter()
        .map(|(opens, quiet)| {
            quiet
                .as_u64()
                .filter(|seconds| *seconds > 0)
                .map(|seconds| (opens.clone(), seconds))
                .ok_or_else(|| format!("`every` gives `{opens}` no quiet seconds of one or more"))
        })
        .collect()
}

/// The quiet seconds `check` is sent with by the longest of `openings`
/// its name opens with: none where it opens with none.
pub(super) fn quiet(openings: &BTreeMap<String, u64>, check: &str) -> Option<u64> {
    openings
        .iter()
        .filter(|(opens, _)| check.starts_with(opens.as_str()))
        .max_by_key(|(opens, _)| opens.len())
        .map(|(_, quiet)| *quiet)
}

/// The comment lines the `alone` of what a plan's file `said` gives a
/// second run (`second.rs`): none where it has no `alone`.
pub(super) fn alone(said: &Value) -> Result<Option<Vec<String>>, String> {
    let lines = match &said["alone"] {
        Value::Null => return Ok(None),
        // A list of none would count a failure where it was made and
        // ask its second run of no machine to itself.
        Value::Array(lines) if !lines.is_empty() => lines,
        _ => return Err("`alone` isn't a list of one comment line or more".to_owned()),
    };
    lines
        .iter()
        .map(|line| {
            line.as_str()
                .filter(|line| line.starts_with('#') && !line.contains('\n'))
                .map(str::to_owned)
                .ok_or_else(|| format!("the `alone` line {line} isn't one comment"))
        })
        .collect::<Result<Vec<_>, _>>()
        .map(Some)
}
