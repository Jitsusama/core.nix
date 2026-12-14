//! Open work's count, for Health's Asked For (signs.rs): the file the
//! Open Work page's own pass writes each quarter hour,
//! `open-work-page/count.json` in the state folder
//! (modules/open-quests), saying how many open items of quests no live
//! session is on should be moving. The pass replaces it whole by a
//! rename, so it is heard as it lands (file.rs) and never read on a
//! clock; how old it may be is judged where it is read.

use std::io;
use std::path::PathBuf;
use std::thread;

use serde_json::Value;

use crate::file::{self, Files};

/// Where the count is kept, under the state folder `state`.
#[must_use]
pub fn kept_in(state: &std::path::Path) -> PathBuf {
    state.join("open-work-page").join("count.json")
}

/// Follows the count at `file`, handing `tell` what it holds as it
/// stands and again each time it lands or goes, none while it isn't
/// there or can't be read whole, until `tell` says its hearer has gone.
///
/// # Errors
///
/// Its folder can't be watched.
pub fn follow(
    file: PathBuf,
    tell: impl Fn(Option<Value>) -> bool + Send + 'static,
) -> io::Result<()> {
    let mut files = Files::open(std::slice::from_ref(&file))?;
    thread::spawn(move || {
        while tell(file::read(&file)) {
            if let Err(why) = files.heard() {
                let file = file.display();
                eprintln!(
                    "agents: open work's count at {file} is heard no more until this daemon \
                     starts again, so Asked For keeps its last until that is too old: {why}"
                );
                return;
            }
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::sync::mpsc;
    use std::time::Duration;

    use serde_json::json;

    use super::*;

    /// Long past what hearing a file takes, so one never heard fails
    /// rather than hangs, on a machine under load too.
    const HEARING: Duration = Duration::from_secs(20);

    #[test]
    fn the_count_is_told_as_it_stands_and_again_as_the_pass_replaces_it() {
        let name = format!("agents-open-work-{}", std::process::id());
        let state = std::env::temp_dir().join(name);
        let _ = fs::remove_dir_all(&state);
        let file = kept_in(&state);
        let folder = file.parent().expect("the count's folder");
        fs::create_dir_all(folder).expect("a folder for the count");
        let (told, heard) = mpsc::channel();
        follow(file.clone(), move |count| told.send(count).is_ok()).expect("the watch opens");
        assert_eq!(
            heard.recv_timeout(HEARING).ok(),
            Some(None),
            "no file yet is told as none, so Asked For says nothing of open work"
        );
        let count = json!({"heartbeat": 1_797_249_000, "items": 111, "active": 19,
            "stopped": false});
        let writing = folder.join("count.json.new");
        fs::write(&writing, count.to_string()).expect("the pass writes beside it");
        fs::rename(&writing, &file).expect("and renames it into place");
        assert_eq!(
            heard.recv_timeout(HEARING).ok(),
            Some(Some(count)),
            "the count as the pass wrote it, heard as it landed"
        );
        let _ = fs::remove_dir_all(&state);
    }
}
