//! A node's words as a source from before `--vias-taints`,
//! `--eases-onto-file`, `--eases-carries-a-day` and `--guards` might
//! hold them: no line of code names any of the four, only a comment
//! and a longer name that opens the same.

use std::path::PathBuf;

struct Node {
    // vias_taints: Option<PathBuf>,
    vias_taints_before: Option<PathBuf>,
    // eases_onto_file: Option<PathBuf>,
    eases_onto_file_before: Option<PathBuf>,
    // eases_carries_a_day: Option<u32>,
    eases_carries_a_day_before: Option<u32>,
    // guards: Vec<String>,
    guards_before: Vec<String>,
}

fn main() {}
