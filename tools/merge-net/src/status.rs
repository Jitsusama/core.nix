//! Where the net is, as `merge-net status` says it.

use std::fs;
use std::io::ErrorKind;
use std::process::ExitCode;

use crate::state::{State, short};

/// Say where the net is: the head its next round compares with, which
/// is the last it judged, passed or not, and is printed as `passed`,
/// as it was while each round ended whole; the newest head that is
/// green (`green.rs`), each with the count it passed but for where
/// that is one over its figure (`watch/over.rs`); what it looked at
/// last, any hold, how many
/// findings it has written, and the count it last started at with what
/// was wrong with the one its environment said.
pub fn say() -> ExitCode {
    let state = State::from_env();
    let (passed, seen) = state.heads();
    let name = |head: Option<String>| {
        head.map_or_else(|| "none".to_owned(), |head| short(&head).to_owned())
    };
    let but_for = |head: Option<String>| {
        let said = |head: String| crate::watch::over::in_status(&state, &head);
        head.map_or_else(|| "none".to_owned(), said)
    };
    println!("passed  {}", but_for(passed));
    println!("green   {}", but_for(crate::green::newest(&state)));
    println!("seen    {}", name(seen));
    match state.hold() {
        // One its search couldn't settle leaves switches alone, and says so.
        Some(hold) if hold["unsettled"] == true => println!("unsettled {hold}, switches go on"),
        Some(hold) if hold["already_runs"] == true => {
            println!("hold    {hold}, which the machine already runs, so switches go on");
        }
        Some(hold) => println!("hold    {hold}"),
        None => println!("hold    none"),
    }
    let folder = state.root.join("findings");
    match fs::read_dir(&folder) {
        Ok(findings) => println!("findings {}, in {}", findings.count(), folder.display()),
        // A net that has found nothing has made no folder for it.
        Err(error) if error.kind() == ErrorKind::NotFound => {
            println!("findings 0, in {}", folder.display());
        }
        Err(error) => println!("findings unread, in {}: {error}", folder.display()),
    }
    match state.count() {
        Some((count, Some(wrong))) => println!("at once {count}, as {wrong}"),
        Some((count, None)) => println!("at once {count}"),
        None => {}
    }
    if state.paused() {
        println!("paused");
    }
    ExitCode::SUCCESS
}
