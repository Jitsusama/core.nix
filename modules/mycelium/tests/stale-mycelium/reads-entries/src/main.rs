//! A node's words as a source that reads `--entries-with` holds them:
//! the flag's own item, written as mycelium's own is, and no item for
//! `--recalls-with`, only a comment that names it.

struct Words(Vec<String>);

struct Node {
    // recalls_with: Option<Words>,
    entries_with: Option<Words>,
}

fn main() {}
