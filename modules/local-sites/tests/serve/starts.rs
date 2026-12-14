//! The server's start (../serve.rs runs this): what a machine that can
//! give it no thread for its clock is told, before anything is served.

use std::os::unix::fs::MetadataExt;
use std::process::Command;

use serde_json::json;

#[test]
fn a_server_given_no_thread_for_its_clock_says_so_and_ends() {
    let folder =
        std::env::temp_dir().join(format!("local-sites-threadless-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("the folder");
    // It is told to listen on a port only root may, so it can serve
    // nothing whatever it does and takes no port another case's server
    // could be given: it ends, and what it says shows how far it got.
    let config = json!({
        "listen": "127.0.0.1:1",
        "names": ["localhost"],
        "documents": folder
    });
    let file = folder.join("config.json");
    std::fs::write(&file, config.to_string()).expect("the config");
    // No limit on an account's threads holds root, nor is that port kept
    // from it, so as root the server would be given its thread, and the
    // case could judge nothing.
    let account = std::fs::metadata("/proc/self").map(|own| own.uid());
    assert_ne!(
        account.ok(),
        Some(0),
        "this case can't be judged as root, which no limit on threads holds"
    );
    // A shell that limits the threads its account may run to fewer than
    // run already, then becomes the server, which is then given none.
    let ended = Command::new("bash")
        .args(["-c", r#"ulimit -u 1 && exec "$0" --config "$1""#])
        .arg(env!("CARGO_BIN_EXE_local-sites"))
        .arg(&file)
        .output()
        .expect("the shell runs");
    let _ = std::fs::remove_dir_all(&folder);
    let said = String::from_utf8_lossy(&ended.stderr);
    assert!(
        said.contains("local-sites can't start the clock its watches are timed by"),
        "a server given no thread for its clock ended, {}, saying {said:?}",
        ended.status
    );
    assert_eq!(
        ended.status.code(),
        Some(1),
        "a server given no thread for its clock ended otherwise than as failed"
    );
}
