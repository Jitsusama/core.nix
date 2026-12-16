//! What a model that's named no more left on the disk.
//!
//! The smaller model compiles into a cache folder of its own, 6.6 GB
//! on the XPS 14, which only its own load ever clears (dictation's
//! cache.rs). A machine that stops naming a smaller model, as the XPS
//! 14 did when Gemma 4 E4B became its one model (2026-12-15), would
//! keep that folder for good, read by nothing. So the service removes
//! it as it starts where it's given no smaller model's program.

use std::io;
use std::path::Path;

/// Removes the folder `cache` and all in it, answering whether there
/// was one.
///
/// # Errors
///
/// When there's one that can't be removed.
pub fn forget(cache: &Path) -> io::Result<bool> {
    match std::fs::remove_dir_all(cache) {
        Ok(()) => Ok(true),
        Err(why) if why.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(why) => Err(why),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_model_compiled_goes_with_its_folder_and_no_folder_is_no_failure() {
        let caches = tempfile::tempdir().expect("no folder to keep the caches in");
        let cache = caches.path().join("gemma-smaller");
        std::fs::create_dir_all(cache.join("505b4e1bbbf4093e")).expect("no cache folder made");
        std::fs::write(cache.join("505b4e1bbbf4093e/model.blob"), b"compiled")
            .expect("no compiled model written");
        assert_eq!(
            (
                forget(&cache).map_err(|why| why.kind()),
                cache.exists(),
                forget(&cache).map_err(|why| why.kind()),
                caches.path().exists(),
            ),
            (Ok(true), false, Ok(false), true),
            "a folder nothing reads is kept, more than it is removed, or none is a failure"
        );
    }
}
