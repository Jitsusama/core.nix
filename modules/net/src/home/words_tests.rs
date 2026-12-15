//! The tests of the words the daemon is handed: read where they hold
//! Home's own things, and none where the file can't be read, isn't JSON or
//! is a vocabulary of another shape, so Home serves no rows then.

use std::{env, fs};

use super::*;

/// A file of the case's own holding `text`, its path given back.
fn written(name: &str, text: &str) -> String {
    let folder = env::temp_dir().join(format!("net-words-{}", std::process::id()));
    fs::create_dir_all(&folder).expect("the folder is made");
    let path = folder.join(name);
    fs::write(&path, text).expect("the file is written");
    path.to_string_lossy().into_owned()
}

#[test]
fn the_launchers_words_are_read_and_say_homes_things() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/words.json");
    let read = Words::read(path).expect("the launcher's words were read");
    assert_eq!(
        read.said("home:thermostat", "silent", &[]),
        Words::launchers().said("home:thermostat", "silent", &[]),
        "the words read say Home's things otherwise than the launcher's"
    );
}

#[test]
fn words_that_cant_be_read_or_hold_none_of_homes_are_none() {
    let missing = env::temp_dir().join("net-words-none-such.json");
    let cases = [
        (missing.to_string_lossy().into_owned(), "a file not there"),
        (
            written("broken.json", "{\"things\": ["),
            "a file that isn't JSON",
        ),
        (
            written("other.json", r#"{"things": [{"id": "desk:clock"}]}"#),
            "a vocabulary without Home's things",
        ),
        (
            written("shape.json", "[1, 2]"),
            "a vocabulary of another shape",
        ),
    ];
    for (path, what) in cases {
        assert!(Words::read(&path).is_none(), "{what} was read as words");
    }
}
