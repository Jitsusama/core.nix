//! The results of a realm run as parts, read as one: each measure
//! with every part's figure beside it, and the count of the realm,
//! which held a size only where every part did.
//!
//! They are one run's only where each says the same second its hold
//! began, which the first part set and told the others: a result an
//! earlier run left where a part of this one died before writing its
//! own is refused, and so is one of other cells, hold or day.
//!
//! Nothing is summed or averaged: a part's figure is of its own
//! machine, cells and nodes, and which of them add is the reader's to
//! say. The first part's table alone has the person's node and the
//! views.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// One measure of one size, as each part said it.
struct Row {
    /// The part of the mycelium it is of, what was measured and what
    /// it is counted in.
    named: (String, String, String),
    /// What it came to on each part, none where a part did not say it.
    values: Vec<Option<f64>>,
    /// The bound it is held to, where it has one.
    bound: Option<f64>,
    /// The parts it was past its bound on.
    past: Vec<usize>,
}

/// What `file` holds, and which part it says it is.
fn read(file: &Path) -> io::Result<(usize, usize, Value)> {
    let result: Value = serde_json::from_slice(&fs::read(file)?)?;
    let number = |field: &str| {
        result["part"][field]
            .as_u64()
            .and_then(|number| usize::try_from(number).ok())
    };
    match (number("part"), number("of")) {
        (Some(part), Some(of)) => Ok((part, of, result)),
        _ => Err(io::Error::other(format!(
            "{} is no result of a part",
            file.display()
        ))),
    }
}

/// The results in `files` in their parts' order, where they are every
/// part of one run, each once.
fn every_part(files: &[PathBuf]) -> io::Result<Vec<Value>> {
    let mut parts: Vec<Option<Value>> = files.iter().map(|_| None).collect();
    for file in files {
        let (part, of, result) = read(file)?;
        let place = parts.get_mut(part).filter(|_| of == files.len());
        match place {
            Some(place) if place.is_none() => *place = Some(result),
            _ => {
                return Err(io::Error::other(format!(
                    "{} is part {part} of {of}, and {} results are given, each part once",
                    file.display(),
                    files.len()
                )));
            }
        }
    }
    let parts: Vec<Value> = parts.into_iter().flatten().collect();
    let asked = |result: &Value| {
        let sizes: Vec<Option<u64>> = result["steps"]
            .as_array()
            .map(|steps| steps.iter().map(|step| step["cells"].as_u64()).collect())
            .unwrap_or_default();
        let alike = (result["day"].clone(), result["cells_a_machine"].clone());
        (result["hold_seconds"].as_u64(), sizes, alike)
    };
    let first = parts.first().map(asked);
    if parts.iter().any(|result| Some(asked(result)) != first) {
        return Err(io::Error::other(
            "the parts did not run the same sizes of the same day for the same hold: a \
             part still running has not written its last, and one asked otherwise is of \
             another run",
        ));
    }
    begun_together(&parts)?;
    Ok(parts)
}

/// Whether every part's hold began at the one second the first part
/// set: a part that was never told it is one whose realm could not
/// be held, and says so in its own table.
fn begun_together(parts: &[Value]) -> io::Result<()> {
    let mut begun = parts.iter().map(|result| result["part"]["begin"].as_u64());
    let first = begun.next().flatten();
    for (part, (begin, result)) in begun.zip(parts.iter().skip(1)).enumerate() {
        let failed = (result["steps"].as_array().into_iter().flatten()).any(|step| {
            step["past_bound"]
                .as_array()
                .is_some_and(|past| !past.is_empty())
        });
        let one_run = first.is_some() && (begin == first || (begin.is_none() && failed));
        if !one_run {
            return Err(io::Error::other(format!(
                "part {}'s hold began at {begin:?} and the first part's at {first:?}: \
                 they are not of one run, or the first never began one",
                part + 1
            )));
        }
    }
    Ok(())
}

/// The measures of the `size`th size, every part's figures together,
/// in the order the parts said them.
fn rows(parts: &[Value], size: usize) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    for (part, result) in parts.iter().enumerate() {
        let measures = result["steps"][size]["measures"].as_array();
        for measure in measures.into_iter().flatten() {
            let word = |field: &str| measure[field].as_str().unwrap_or_default().to_owned();
            let named = (word("part"), word("name"), word("unit"));
            let at = rows
                .iter()
                .position(|row| row.named == named)
                .unwrap_or_else(|| {
                    rows.push(Row {
                        named,
                        values: vec![None; parts.len()],
                        bound: None,
                        past: Vec::new(),
                    });
                    rows.len() - 1
                });
            let row = &mut rows[at];
            row.values[part] = measure["value"].as_f64();
            row.bound = row.bound.or_else(|| measure["bound"].as_f64());
            if measure["past"].as_bool() == Some(true) {
                row.past.push(part);
            }
        }
    }
    rows
}

/// Prints the results in `files` as one realm's, and writes the same
/// to `out` as JSON where one is asked.
pub fn said(files: &[PathBuf], out: Option<&Path>) -> io::Result<()> {
    let parts = every_part(files)?;
    let sizes: Vec<u64> = parts
        .first()
        .and_then(|result| result["steps"].as_array())
        .map(|steps| {
            steps
                .iter()
                .filter_map(|step| step["cells"].as_u64())
                .collect()
        })
        .unwrap_or_default();
    let mut held = 0;
    let mut failed: Option<(u64, Vec<String>)> = None;
    let mut steps = Vec::new();
    for (size, &cells) in sizes.iter().enumerate() {
        let rows = rows(&parts, size);
        println!(
            "{:>6}  {:<9} {:<44} {:<10} {:>10}  each part's",
            "cells", "part", "measure", "unit", "bound"
        );
        let mut over = Vec::new();
        for row in &rows {
            let (part, name, unit) = &row.named;
            let values: Vec<String> = (row.values.iter())
                .map(|value| value.map_or_else(|| "-".to_owned(), |value| format!("{value:.1}")))
                .collect();
            let bound = row
                .bound
                .map_or_else(|| "-".to_owned(), |bound| format!("{bound:.1}"));
            let on: Vec<String> = row.past.iter().map(usize::to_string).collect();
            let marked = if on.is_empty() {
                String::new()
            } else {
                over.push(format!("{part}, {name}, on part {}", on.join(" and ")));
                format!("  PAST on part {}", on.join(" and "))
            };
            println!(
                "{cells:>6}  {part:<9} {name:<44} {unit:<10} {bound:>10}  {}{marked}",
                values.join("  ")
            );
        }
        if over.is_empty() && failed.is_none() {
            held = cells;
        } else if failed.is_none() {
            failed = Some((cells, over.clone()));
        }
        steps.push(json!({
            "cells": cells,
            "past_bound": over,
            "measures": rows.iter().map(|row| json!({
                "part": row.named.0,
                "name": row.named.1,
                "unit": row.named.2,
                "values": row.values,
                "bound": row.bound,
                "past_on_parts": row.past,
            })).collect::<Vec<_>>(),
        }));
    }
    let seconds = parts
        .first()
        .and_then(|result| result["hold_seconds"].as_u64());
    let seconds = seconds.unwrap_or_default();
    println!(
        "THE COUNT, OF {} PARTS TOGETHER: {held} cells held for {seconds} s with every \
         measure of every part inside its bound",
        parts.len()
    );
    if let Some((cells, past)) = &failed {
        println!("past its bound at {cells} cells:");
        for past in past {
            println!("  - {past}");
        }
    }
    println!("not exercised, as each part's own result says whole:");
    let left = parts
        .first()
        .and_then(|result| result["not_exercised"].as_array());
    for left in left.into_iter().flatten().filter_map(Value::as_str) {
        println!("  - {left}");
    }
    if let Some(out) = out {
        let result = json!({
            "at": jiff::Timestamp::now().to_string(),
            "parts": parts.len(),
            "hold_seconds": seconds,
            "count": {
                "cells_held": held,
                "failed_first": failed.map(|(cells, past)| json!({"cells": cells, "past_bound": past})),
            },
            "steps": steps,
            "not_exercised": parts.first().map(|result| result["not_exercised"].clone()),
        });
        fs::write(out, format!("{result:#}\n"))?;
        println!("written whole to {}", out.display());
    }
    Ok(())
}
