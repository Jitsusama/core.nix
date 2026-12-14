//! The table of what speaks is read from a plain file alone, and a
//! pipe laid in its place is never waited on.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;

use super::super::Table;
use super::declarers;

// The table is read as its node starts. It was sealed and then
// opened by its path, and that open waited on whatever stood there.
// A pipe its declarer owns is sealed as a file is, so one laid there
// held the node's start for a writer that need never come.
#[test]
fn a_pipe_where_the_table_stands_is_silent_and_is_never_waited_on() {
    let folder = tempfile::tempdir().expect("a folder");
    let file = folder.path().join("stimuli.json");
    crate::stand_in::piped::lay(&file);
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).expect("it is its own");
    let came = crate::stand_in::piped::read_apart(&file, |file| {
        Table::read(Some(file), &declarers(), "kestrel")
    });
    let why = format!(
        "every source is silent, since {} isn't taken: it isn't a plain file",
        file.display()
    );
    assert_eq!(
        came,
        Some((Table::silent(), Some(why))),
        "a pipe is never waited on, and the line says what stands there"
    );
}
