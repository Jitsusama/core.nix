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
//!
//! It takes the shape every command of ours does (docs/commands.md): its
//! help, and a failure that says what failed and why. What it says as it
//! goes stays a line under its own name, since the journal of the unit
//! that runs it is where those are read.

use node_keys::{follow, keep, keys, quotable, read, synced_above};
use std::collections::HashSet;
use std::path::Path;
use std::process::{Command, ExitCode};
use std::thread::sleep;
use std::time::Duration;
use terminal_kit::{Exit, Failure, Help};

/// A line a unit may run it with, as its help shows it, short enough that
/// help sets it whole in the narrowest terminal.
const ASKED: &str = "node-keys /run/attribute /var/lib/keys /bin/mycelium 60";

/// What a wrong ask is told to try: its help, which explains the line,
/// rather than a line that would keep keys where it was pasted.
const EXPLAINED: &str = "node-keys --help";

/// What it says of itself, set as help and read by the check.
fn help() -> Help {
    Help::new(
        "node-keys",
        "keeps, once on the first boot, the keys sshd lets in on a machine a provider made",
    )
    .argument(
        "<attribute>",
        "the program printing the metadata attribute it's given",
    )
    .argument("<into>", "the folder the keys are kept in")
    .argument("<mycelium>", "the program mycelium's key runs")
    .argument(
        "<tries>",
        "how many times it asks the metadata, two seconds apart",
    )
    .example(ASKED, "what the machine's unit runs before sshd, as root")
    .exit(
        Exit::Failed,
        "it kept nothing, so nobody is let in, or the folder above the keys won't sync",
    )
}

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
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), |context| {
        keeps(&context.args)
    })
}

/// The whole run over the words it was asked with, the shared flags taken.
fn keeps(asked: &[String]) -> Result<(), Failure> {
    let [program, into, mycelium, tries] = asked else {
        return Err(Failure::new(
            Exit::Usage,
            "it takes the attribute's program, the folder, mycelium and the tries",
        )
        .because(format!("it was given {} words, not four", asked.len()))
        .try_this(EXPLAINED));
    };
    let Ok(tries @ 1..) = tries.parse::<u32>() else {
        return Err(
            Failure::new(Exit::Usage, "the tries are a count of one or more")
                .because(format!("it was given {tries}"))
                .try_this(EXPLAINED),
        );
    };
    if !quotable(mycelium) {
        return Err(Failure::new(
            Exit::Usage,
            "mycelium is a whole path sshd can quote in a key's line",
        )
        .because(format!("it was given {mycelium}"))
        .try_this(EXPLAINED));
    }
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
            return Err(
                Failure::new(Exit::Failed, "nothing is kept, so nobody is let in").because(why),
            );
        }
    };
    match keep(into, &kept) {
        Ok(true) => {}
        Ok(false) => return kept_earlier(into, mycelium),
        Err(error) => {
            return Err(Failure::new(
                Exit::Failed,
                format!("keeping in {} failed", into.display()),
            )
            .because(error.to_string()));
        }
    }
    for (account, line) in [("mycelium", &kept.mycelium), ("worker", &kept.worker)] {
        let by = if line.is_empty() { "no key" } else { "its key" };
        eprintln!("node-keys: {account} is let in by {by}");
    }
    Ok(())
}

/// What a run finding `into` already kept says: it stays as it is, but
/// for mycelium's line, made to run `mycelium` ([`follow`]). A line that
/// can't be made so still lets mycelium in, running what it ran, so that
/// is said and the run ends well.
fn kept_earlier(into: &Path, mycelium: &str) -> Result<(), Failure> {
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
        return Err(Failure::new(
            Exit::Failed,
            format!(
                "{} was kept earlier, but the folder above isn't synced",
                into.display()
            ),
        )
        .because(error.to_string()));
    }
    eprintln!("node-keys: {} was kept earlier, and stays", into.display());
    Ok(())
}
