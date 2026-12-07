//! Why a survey says it offered a producer nothing, read from the
//! producer's folder as it stands.

use std::fs;

/// Why a survey offered a producer nothing is read from its folder, each
/// cause told apart: the log's one line is what a person asking why a
/// cleanup hasn't run has to go on. A link to a folder is read through,
/// as the survey reads it, so it isn't said to be no folder.
#[test]
fn why_a_producer_was_offered_nothing_is_read_from_its_folder() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    fs::create_dir_all(root.join("plain")).unwrap();
    fs::write(root.join("file"), "").unwrap();
    std::os::unix::fs::symlink(root.join("plain"), root.join("link")).unwrap();
    for (folder, why) in [
        ("gone", "its folder gone"),
        ("file", "its path not a folder"),
        ("file/under", "its folder unreadable: "),
        ("link", "its disk unknown"),
        ("plain", "its disk unknown"),
    ] {
        let said = disk_guard::survey::unoffered(&root.join(folder));
        let told = if why.ends_with(": ") {
            said.starts_with(why) && said.len() > why.len()
        } else {
            said == why
        };
        assert!(told, "{folder} was said to be offered nothing for {said:?}");
    }
}
