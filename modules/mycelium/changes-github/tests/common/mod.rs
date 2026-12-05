//! What the readings' cases share: a stand-in GitHub that answers each
//! query from what it was told to and keeps what it was asked, and the
//! lines a reading says.

use changes_github::open::Open;
use changes_github::read::{Reading, read};
use sense_reader::line::Line;
use sense_reader::unit::Unit;
use serde_json::{Value, json};

pub const TERN: &str = "changes/github.com/jsama/tern";

fn units(said: &[&str]) -> Vec<Unit> {
    said.iter()
        .map(|said| Unit::parse(said).unwrap_or_else(|| panic!("{said} is a unit")))
        .collect()
}

/// A change as GitHub answers one, standing at `state`.
pub fn node(number: u64, state: &str) -> Value {
    json!({"number": number, "state": state})
}

/// A stand-in GitHub: its answers, in the order it gives them, and each
/// query it was asked.
pub struct GitHub {
    answers: Vec<Result<Value, String>>,
    pub asked: Vec<String>,
}

impl GitHub {
    pub fn answering(answers: Vec<Result<Value, String>>) -> Self {
        Self {
            answers: answers.into_iter().rev().collect(),
            asked: Vec::new(),
        }
    }

    pub fn read(&mut self, wanted: &[&str], open: &mut Open) -> Reading {
        let mut ask = |query: &str| {
            self.asked.push(query.to_owned());
            self.answers.pop().expect("an answer for each query")
        };
        let reading = read(units(wanted), open, &mut ask);
        // Whatever a case is of, each line is one the reader takes.
        for line in &reading.lines {
            assert!(
                Line::parse(&line.to_string()).is_some(),
                "sense-reader would take nothing of {line}"
            );
        }
        reading
    }
}

pub fn holds(unit: &str, state: &str, ends: bool) -> Value {
    json!({"unit": unit, "fields": {"state": state}, "ends": ends})
}

pub fn refused(unit: &str, why: &str) -> Value {
    json!({"unit": unit, "refused": why})
}
