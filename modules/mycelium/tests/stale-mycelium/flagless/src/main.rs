//! A node's words as a source from before `--vias-taints`,
//! `--eases-onto-file` and `--eases-carries-a-day` might hold them: no
//! line of code names any of the three, only a comment and a longer
//! name that opens the same.

use std::path::PathBuf;

struct Node {
    // vias_taints: Option<PathBuf>,
    vias_taints_before: Option<PathBuf>,
    // eases_onto_file: Option<PathBuf>,
    eases_onto_file_before: Option<PathBuf>,
    // eases_carries_a_day: Option<u32>,
    eases_carries_a_day_before: Option<u32>,
}

fn main() {}
