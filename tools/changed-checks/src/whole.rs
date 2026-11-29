//! A kept file written whole or not at all.
//!
//! Every keep wrote its text beside the file and renamed it into place,
//! but a rename can reach the disk before the text it names, so a builder
//! stopped soon after could keep the name with only part of what was
//! written. On 29 November a cache cut short at 98,304 bytes failed every
//! run that read it, and the train blamed its riders; nix-offload's copy
//! between lent builders could cut one the same way, and takes in only a
//! whole one now. Each keep goes through `written`, which puts the text on
//! disk before the rename.

use std::fs;
use std::io::Write as _;
use std::path::Path;

/// Put `text` at `at` by way of `writing`, on disk before it takes the name.
pub fn written(at: &Path, writing: &Path, text: &str) -> std::io::Result<()> {
    let mut file = fs::File::create(writing)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    fs::rename(writing, at)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch::Scratch;

    #[test]
    fn what_is_written_takes_the_name_and_leaves_nothing_beside_it() {
        let folder = Scratch::new("whole-written");
        fs::create_dir_all(&folder).expect("folder made");
        let at = folder.join("kept");
        let writing = folder.join("kept.writing");
        fs::write(&at, "old").expect("old written");
        written(&at, &writing, "new").expect("written");
        assert_eq!(fs::read_to_string(&at).expect("read"), "new");
        assert!(!writing.exists(), "the text written beside it was left");
    }
}
