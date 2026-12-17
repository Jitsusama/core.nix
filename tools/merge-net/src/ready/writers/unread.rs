//! The case of a head whose writers' gate's pass no folder here
//! names: the ask refuses it, and its no is written over no yes
//! GitHub holds on the head, since nothing was read of it. A folder
//! that is named and holds no pass was read, so its no is written.

use std::cell::RefCell;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use super::*;
use crate::ready::stands::asked_with;

/// A head's whole name, as `ready` is asked of it.
const HEAD: &str = "7c1d0e5b9a3f4826d0b1c2e3f4a5968778695a4b";

// As on 17 December: a seat with no folder named asked again of a
// head the gate had passed, and its refusal took the head's yes.
#[test]
fn a_head_no_folder_is_named_for_is_refused_and_its_no_is_written_over_no_yes() {
    let files = ["mycelium/src/main.rs".to_owned()];
    let empty =
        std::env::temp_dir().join(format!("merge-net-writers-unread-{}", std::process::id()));
    let _ = fs::remove_dir_all(&empty);
    fs::create_dir_all(&empty).expect("the case's folder wasn't made");
    let written = RefCell::new(Vec::new());
    let write = |main: &str| written.borrow_mut().push(main.to_owned());
    // An ask as `ready` makes one, its weighing the gate's own say.
    let asked = |named: Option<&Path>| {
        let owed = RefCell::new(String::new());
        let weigh = |_: &str| -> Result<ExitCode, String> {
            match judged(HEAD, &files, named, &|_| Vec::new()) {
                Ok(_) => Ok(ExitCode::SUCCESS),
                Err(why) => {
                    owed.replace(why);
                    Ok(ExitCode::FAILURE)
                }
            }
        };
        let answer = asked_with(&weigh, &|| Ok("aaaa".to_owned()), &|_| {}, &write);
        (answer, owed.into_inner(), written.take())
    };
    let (unnamed, unread, over_unread) = asked(None);
    let (named, passless, over_passless) = asked(Some(&empty));
    let _ = fs::remove_dir_all(&empty);
    assert!(
        unread.contains("WRITERS_GATE_OUT names no folder here to read that pass from")
            && passless.contains("is no pass of it"),
        "a head with no folder named, or one whose folder holds no pass of it, wasn't \
         refused for that: {unread} | {passless}"
    );
    assert_eq!(
        (unnamed, over_unread),
        (Ok(ExitCode::FAILURE), vec![]),
        "a head no folder was named for was let by, or its refusal was told as a no \
         said of the head, which writes a failure over the yes GitHub holds on it"
    );
    assert_eq!(
        (named, over_passless),
        (Ok(ExitCode::FAILURE), vec!["aaaa".to_owned()]),
        "a head whose named folder holds no pass of it was let by, or its refusal \
         wasn't told as a no said of the head, so a yes it no longer has would stand"
    );
}
