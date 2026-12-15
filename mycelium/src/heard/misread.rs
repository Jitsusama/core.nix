//! The keys of a record that were said and that this build read as
//! none said, or without a part it couldn't read. A stand-in: its
//! cases come first, and what they ask for is laid after them.

/// Notes that `key` was said and read as none said, or without a
/// part of it.
pub(crate) fn note(_key: &'static str) {
    todo!("the key kept until whatever reads the record takes it")
}

/// The keys noted on this thread since they were last taken.
pub(crate) fn taken() -> Vec<&'static str> {
    todo!("each key noted, once, and none left noted")
}
