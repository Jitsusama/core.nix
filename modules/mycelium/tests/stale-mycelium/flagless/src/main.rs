//! A node's words as a source from before `--vias-taints` might hold
//! them: no line of code names the flag, only a comment and a longer
//! name that opens the same.

use std::path::PathBuf;

struct Node {
    // vias_taints: Option<PathBuf>,
    vias_taints_before: Option<PathBuf>,
}

fn main() {}
