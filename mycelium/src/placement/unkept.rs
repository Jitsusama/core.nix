//! Kits newly heard, on their way into the file a node keeps them
//! in.

/// Kits newly heard, to be kept in the file their [`Kits`](super::Kits) reads.
#[derive(Debug)]
#[must_use]
pub struct Unkept {
    pub(super) file: std::path::PathBuf,
    pub(super) lines: String,
}

impl Unkept {
    /// Appends them to their file. One it can't keep there is said, and
    /// heard while the node runs.
    pub fn keep(self) {
        use std::io::Write as _;
        let kept = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.file)
            .and_then(|mut kept| kept.write_all(self.lines.as_bytes()));
        if let Err(error) = kept {
            said!(
                "the kits this node heard aren't kept past it in {}: {error}",
                self.file.display()
            );
        }
    }
}
