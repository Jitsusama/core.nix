//! net's commands as one tree of resources, as eero's and kubectl's are:
//! each is a collection, a name after it shows one, and an act sits on
//! what it acts on (docs/commands.md). The kit answers each one's help for
//! `net <command> --help`, `-h` and `net help <command>`. What is done to
//! a device in the house is Home's (home/commands.rs), which `net home`
//! leads to.

use terminal_kit::{Exit, Help};

pub fn help() -> Help {
    let root = Help::new(
        "net",
        "the home network: every device, what it does, and how they link",
    )
    .example(
        "net",
        "whether each source answers, what the devices do, and what's worth a look",
    )
    .example(
        "net devices",
        "every device, what it does and where it's reached",
    )
    .example(
        "net devices Study",
        "one device in full, from each of its sources",
    )
    .example("net --json", "the whole record, as net.network/1")
    .example(
        "net uplink",
        "who filled this machine's uplink over the last 5 s",
    );
    [
        devices(),
        crate::home::help(),
        uplink(),
        daemon(),
        switch_reader(),
    ]
    .into_iter()
    .fold(root, Help::subcommand)
    .exit(Exit::Failed, "the daemon stopped")
    .exit(
        Exit::Unavailable,
        "there's no record of the home network yet",
    )
    .exit(Exit::Config, "XDG_RUNTIME_DIR isn't set")
}

/// Every device, and one by its name: a collection answering to its
/// singular too, as eero's are.
fn devices() -> Help {
    let listed = Help::new("devices", "every device, or one in full")
        .alias("device")
        .argument(
            "<name>",
            "a device's name, in any case, one of its addresses, or its id",
        )
        .example(
            "net devices",
            "each device as a line: its roles, address and model",
        )
        .example(
            "net devices Study",
            "the study's eero: its ports, radios and links",
        )
        .example("net devices 10.0.0.40", "the device at that address")
        .example("net devices Modem --json", "the same as net.device/1")
        .exit(Exit::NotFound, "no device goes by that name or address")
        .exit(
            Exit::Unavailable,
            "there's no record of the home network yet, or the device is off it",
        )
        .exit(Exit::Config, "XDG_RUNTIME_DIR isn't set");
    MOVED.into_iter().map(moved).fold(listed, Help::subcommand)
}

/// The acts once typed after `net devices NAME`, now Home's.
const MOVED: [&str; 6] = ["thermostat", "press", "apps", "wake", "pair", "forget"];

/// An act moved to Home, kept unlisted so a line typed before is told
/// where it went rather than that its word is one too many.
fn moved(act: &str) -> Help {
    Help::new(
        act,
        "moved to home devices NAME, where the house's acts are",
    )
    .argument("[words...]", "read by nothing, since the act is Home's now")
    .exit(Exit::Usage, "always, naming the line to type to home")
    .unlisted()
    .never_done()
}

/// Who fills this machine's uplink: its own sockets, not the network's.
fn uplink() -> Help {
    Help::new(
        "uplink",
        "who filled this machine's uplink over the last 5 s, and what for",
    )
    .example(
        "net uplink",
        "the rate, your share and the agents', what it was for, who and where to",
    )
    .example("net uplink --json", "the same as net.uplink/1")
    .exit(Exit::Failed, "the kernel's socket list can't be read")
}

/// The switch's reader: what the switch's system service runs, holding
/// the password the daemon never sees.
fn switch_reader() -> Help {
    Help::new(
        "switch-reader",
        "read the switch's status pages and report them for the daemon",
    )
    .argument("<address>", "where the switch answers, as 10.0.0.30")
    .example(
        "net switch-reader 10.0.0.30",
        "what net-switch.service runs",
    )
    .exit(Exit::Failed, "the report can't be written")
}

/// The collector: what `net.service` runs.
fn daemon() -> Help {
    Help::new(
        "daemon",
        "read every source in turn, keep the record the views draw and serve it",
    )
    .example("net daemon", "what net.service runs")
    .exit(Exit::Failed, "the record can't be written")
    .exit(Exit::Config, "XDG_RUNTIME_DIR isn't set")
}

#[cfg(test)]
mod tests {
    use terminal_kit::{Help, tree};

    /// Every example a level of `help` prints, and each below it.
    fn examples(help: &Help) -> Vec<String> {
        let mut all: Vec<String> = help
            .examples
            .iter()
            .map(|entry| entry.name.clone())
            .collect();
        for sub in &help.subs {
            all.extend(examples(sub));
        }
        all
    }

    /// Each example is walked down the tree of the command it's typed to:
    /// Home's as `home`, the name it's installed under, and the rest as
    /// `net`.
    #[test]
    fn every_example_the_help_prints_is_a_line_the_kit_takes() {
        let net = super::help();
        let home = crate::home::help();
        let lines = examples(&net);
        assert!(
            lines.iter().any(|line| line == "home devices Hall heat 21"),
            "Home's examples weren't among those walked"
        );
        for line in lines {
            let mut words = line.split(' ');
            let help = match words.next() {
                Some("home") => &home,
                _ => &net,
            };
            let args: Vec<String> = words.map(str::to_owned).collect();
            let walked = tree::walk(help, &args);
            assert!(walked.is_ok(), "{line} is refused: {:?}", walked.err());
        }
    }

    /// A line typed to `net devices NAME` before its act moved is walked
    /// to net's body, which names the line to type to Home instead.
    #[test]
    fn an_act_typed_to_net_before_it_moved_says_where_it_went() {
        let net = super::help();
        for act in super::MOVED {
            let args: Vec<String> = ["devices", "Living Room", act, "power"]
                .into_iter()
                .map(str::to_owned)
                .collect();
            let walked = tree::walk(&net, &args);
            assert!(
                walked.is_ok(),
                "net devices NAME {act} is refused: {:?}",
                walked.err()
            );
        }
        let said = crate::moved("Living Room", "thermostat");
        assert_eq!(
            (said.what.as_str(), said.then.as_deref()),
            (
                "net devices NAME thermostat moved to home",
                Some("home devices 'Living Room' read")
            ),
            "the old thermostat line wasn't sent to Home's read"
        );
    }
}
