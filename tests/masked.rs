//! A file the node's account writes in a folder of the mesh's that
//! other accounts may write in is its alone to write in place whatever
//! mask the node runs under: a file another account may write in place
//! is none the account vouches for, so one written so would read as
//! another account's from the moment it stood. Alone in its process,
//! since a mask is a whole process's and this one is taken away.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use mycelium::store::Store;
use mycelium::store::folders::Folders;
use serde_json::json;

/// The mode of the file at `path`, its permission bits alone.
fn mode_of(path: &Path) -> u32 {
    let found = fs::metadata(path).expect("the file");
    found.permissions().mode() & 0o777
}

#[test]
fn what_a_node_writes_where_others_may_is_its_alone_to_write_under_any_mask() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mesh = dir.path().join("mesh");
    for shared in ["presence", "messages"] {
        fs::create_dir_all(mesh.join(shared)).expect("the folder");
        fs::set_permissions(mesh.join(shared), fs::Permissions::from_mode(0o770)).expect("shared");
    }
    let claims = dir.path().join("claims");
    fs::create_dir_all(&claims).expect("the claims");
    fs::set_permissions(&claims, fs::Permissions::from_mode(0o700)).expect("its own");
    let store = Folders::open(&mesh, &claims).expect("the folders open");

    // No mask at all: whatever a write asks for, it gets.
    rustix::process::umask(rustix::fs::Mode::empty());
    let id = "1800000000000-OSPREY01-1-a1";
    let said = json!({"id": id, "from": "OSPREY01", "intent": "fyi", "text": "word"});
    assert!(store.put_message(id, &said).expect("put"), "newly put");
    let present = json!({"session": "s-osprey", "addresses": ["OSPREY01"], "groups": [],
                         "state": "listening"});
    store.put_own_presence("s-osprey", &present).expect("held");

    for written in [
        mesh.join("messages").join(format!("{id}.json")),
        mesh.join("presence").join("s-osprey.json"),
    ] {
        assert_eq!(
            mode_of(&written),
            0o644,
            "{}: read by any, written in place by its account alone",
            written.display()
        );
    }
    assert_eq!(store.message(id), Some(said), "and read as its own");
}
