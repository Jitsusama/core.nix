//! `node-keys ATTRIBUTE INTO MYCELIUM TRIES`: keeps in the folder INTO the
//! keys sshd lets in, from what the VM's metadata says now, with ATTRIBUTE
//! the program printing the attribute it's given, or failing with why,
//! and MYCELIUM the program mycelium's key runs. It asks until the
//! metadata says the realm, the machine and both keys, which the provider
//! always says, TRIES times two seconds apart, and keeps nothing without
//! them, so nobody is let in. Asked again once kept, on the boot disk, in
//! this boot or a later one, it keeps what it kept, syncing the folder
//! holding it again, and asks the metadata nothing, but makes mycelium's
//! line run MYCELIUM where it names another program, as one the first
//! boot wrote names that boot's system's. It exits 0 once
//! kept, 1 when it kept nothing or that folder won't sync, and 64 when
//! it isn't asked as it expects. Each way an ask failed is said the first
//! time it fails so, since a run its unit ends before its last try never
//! gets to say why it gave up.

use node_keys::{follow, keep, keys, quotable, read, synced_above};
use std::collections::HashSet;
use std::path::Path;
use std::process::{Command, ExitCode};
use std::thread::sleep;
use std::time::Duration;

/// The metadata's `name`, as ATTRIBUTE prints it.
fn attribute(program: &str, name: &str) -> Result<Vec<u8>, String> {
    let ran = Command::new(program)
        .arg(name)
        .output()
        .map_err(|error| format!("{program} didn't run: {error}"))?;
    if ran.status.success() {
        Ok(ran.stdout)
    } else {
        Err(format!("{program} {name}: {}", ran.status))
    }
}

fn main() -> ExitCode {
    let asked: Vec<String> = std::env::args().skip(1).collect();
    let [program, into, mycelium, tries] = asked.as_slice() else {
        eprintln!("node-keys: asked as node-keys ATTRIBUTE INTO MYCELIUM TRIES");
        return ExitCode::from(64);
    };
    let (Ok(tries @ 1..), true) = (tries.parse::<u32>(), quotable(mycelium)) else {
        eprintln!("node-keys: TRIES is a count, and MYCELIUM a path sshd can quote");
        return ExitCode::from(64);
    };
    let into = Path::new(into);
    if into.symlink_metadata().is_ok() {
        return kept_earlier(into, mycelium);
    }
    // The metadata server answers once the network is up, which the
    // machine's unit waits for, but not always at once.
    let mut told = HashSet::new();
    let said = read(
        |name| {
            let asked = attribute(program, name);
            if let Err(why) = &asked
                && told.insert(why.clone())
            {
                eprintln!("node-keys: an ask failed: {why}");
            }
            asked
        },
        tries,
        || sleep(Duration::from_secs(2)),
    );
    let kept = match said {
        Ok(said) => keys(&said, mycelium),
        Err(why) => {
            eprintln!("node-keys: nothing is kept, so nobody is let in: {why}");
            return ExitCode::from(1);
        }
    };
    match keep(into, &kept) {
        Ok(true) => {}
        Ok(false) => return kept_earlier(into, mycelium),
        Err(error) => {
            eprintln!("node-keys: keeping in {} failed: {error}", into.display());
            return ExitCode::from(1);
        }
    }
    for (account, line) in [("mycelium", &kept.mycelium), ("worker", &kept.worker)] {
        let by = if line.is_empty() { "no key" } else { "its key" };
        eprintln!("node-keys: {account} is let in by {by}");
    }
    ExitCode::SUCCESS
}

/// What a run finding `into` already kept says: it stays as it is, but
/// for mycelium's line, made to run `mycelium` ([`follow`]). A line that
/// can't be made so still lets mycelium in, running what it ran, so that
/// is said and the run ends well.
fn kept_earlier(into: &Path, mycelium: &str) -> ExitCode {
    match follow(into, mycelium) {
        Ok(Some(before)) => {
            eprintln!("node-keys: mycelium's line ran {before}, and now runs {mycelium}");
        }
        Ok(None) => {}
        Err(error) => eprintln!(
            "node-keys: mycelium's line could not be made to run {mycelium}, so it runs what it ran: {error}"
        ),
    }
    if let Err(error) = synced_above(into) {
        eprintln!(
            "node-keys: {} was kept earlier, but the folder above isn't synced: {error}",
            into.display()
        );
        return ExitCode::from(1);
    }
    eprintln!("node-keys: {} was kept earlier, and stays", into.display());
    ExitCode::SUCCESS
}
