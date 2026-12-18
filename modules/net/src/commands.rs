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
        "net status",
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
    .example("net status --json", "the whole record, as net.network/1")
    .example(
        "net uplink",
        "who filled this machine's uplink over the last 5 s",
    );
    [
        status(),
        devices(),
        crate::home::help(),
        uplink(),
        daemon(),
        switch_reader(),
    ]
    .into_iter()
    .fold(root, Help::subcommand)
    // Only a leaf acts: typed bare, net answers this help.
    .group()
    .exit(Exit::Failed, "the daemon stopped")
    .exit(
        Exit::Unavailable,
        "there's no record of the home network yet",
    )
    .exit(Exit::Config, "XDG_RUNTIME_DIR isn't set")
}

/// The network at a glance.
fn status() -> Help {
    Help::new(
        "status",
        "whether each source answers, and what's worth a look",
    )
    .example(
        "net status",
        "each source, the devices counted, what's worth a look and the line's day",
    )
    .example("net status --json", "the whole record, as net.network/1")
}

/// Every device, and one by its name: a collection answering to its
/// singular too, as eero's are.
fn devices() -> Help {
    Help::new("devices", "every device, or one in full")
        .alias("device")
        .argument(
            "<name>",
            "a device's name, in any case, one of its addresses, or its id",
        )
        .argument(
            "[act...]",
            "an act once typed here, done by home as typed: home devices --help",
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
        .exit(Exit::Config, "XDG_RUNTIME_DIR isn't set")
}

/// The acts once typed after `net devices NAME`, now Home's, which net
/// still hands Home as typed, so no line typed before stops working.
pub const MOVED: [&str; 6] = ["thermostat", "press", "apps", "wake", "pair", "forget"];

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
    .option(
        "--words FILE",
        "the launcher's words, without which it makes no Home rows",
    )
    .example("net daemon", "the record and the network's records alone")
    .example(
        "net daemon --words FILE",
        "what net.service runs: Home's rows too",
    )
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

    /// How the kit ends net started with `said`, before any record is
    /// read: only a refusal can end there.
    fn ended(said: &[&str]) -> (terminal_kit::Exit, String) {
        let ending = terminal_kit::run(
            &super::help(),
            "0",
            &terminal_kit::Environment::of([false; 3], &[]),
            said.iter().map(|word| (*word).to_owned()).collect(),
            crate::run,
        );
        (ending.exit, ending.stderr)
    }

    /// Only a leaf acts (docs/commands.md): `net` typed bare answers its
    /// help and reads no record, where until 18 December 2026 it drew the
    /// network as `net status` does. Asked for a record it is refused,
    /// since help ending done would pass for one.
    #[test]
    fn net_typed_bare_answers_its_help_and_reads_no_record() {
        let ending = terminal_kit::run(
            &super::help(),
            "0",
            &terminal_kit::Environment::of([false; 3], &[]),
            Vec::new(),
            |_| panic!("net typed bare started its body"),
        );
        assert_eq!(ending.exit, terminal_kit::Exit::Done, "{}", ending.stderr);
        assert!(
            ending.stdout.starts_with("Usage:  net ") && ending.stdout.contains("\nCommands:\n"),
            "bare net didn't answer its help: {}",
            ending.stdout
        );
        let (exit, said) = ended(&["--json"]);
        assert_eq!(exit, terminal_kit::Exit::Usage, "{said}");
        assert!(
            said.contains("net answers nothing typed bare") && said.contains("net --help"),
            "a record asked of bare net wasn't refused in net's words: {said}"
        );
    }

    /// `net status` is the leaf that draws the network, so the kit takes
    /// the word and its body is what answers.
    #[test]
    fn status_is_the_leaf_that_draws_the_network() {
        let (exit, said) = ended(&["status"]);
        assert_ne!(exit, terminal_kit::Exit::Usage, "status is refused: {said}");
    }

    /// A line typed to `net devices NAME` before its act moved is handed
    /// to Home as typed, so it does what it did; any other word after a
    /// name is one too many, as it was.
    #[test]
    fn an_act_typed_to_net_before_it_moved_is_done_by_home_as_typed() {
        for (act, rest, handed) in [
            ("thermostat", &[][..], &["read"][..]),
            ("thermostat", &["heat", "21"], &["heat", "21"]),
            ("press", &["power"], &["press", "power"]),
            ("apps", &["open", "Netflix"], &["apps", "open", "Netflix"]),
            ("wake", &[], &["wake"]),
            ("pair", &[], &["pair"]),
            ("forget", &["here"], &["forget", "here"]),
        ] {
            let mut typed = vec!["devices", "Living Room"];
            typed.extend_from_slice(handed);
            assert_eq!(
                crate::moved("Living Room", act, rest),
                typed,
                "net devices NAME {act} wasn't handed to Home as typed"
            );
        }
        let (exit, said) = ended(&["devices", "Hall", "thermostat", "heat"]);
        assert!(
            exit == terminal_kit::Exit::Usage
                && said.contains("heat needs a value")
                && said.contains("home devices Hall heat 21"),
            "an old thermostat line wasn't handed through net's body to Home: {said}"
        );
        let (exit, said) = ended(&["devices", "Study", "ports"]);
        assert!(
            exit == terminal_kit::Exit::Usage
                && said.contains("net devices takes no more words")
                && said.contains("ports is one too many"),
            "a word after a name that no act is wasn't said as one too many: {said}"
        );
    }

    /// A lock is answered before the devices are, so a lock's set or read
    /// of its history reaching them names a device that isn't one.
    #[test]
    fn a_locks_act_of_a_device_that_isnt_one_says_so() {
        let refused = crate::not_a_lock("Living Room", "living room", "set");
        assert_eq!(refused.exit, terminal_kit::Exit::Usage, "{}", refused.what);
        assert!(
            refused.what.contains("Living Room isn't a lock")
                && refused
                    .then
                    .iter()
                    .any(|then| then.contains("'living room' --help")),
            "a device that isn't a lock wasn't said so: {refused:?}"
        );
    }

    #[test]
    fn an_option_among_a_reads_or_a_sets_words_is_refused_as_one() {
        let refused = crate::act_option("Front", "set", &["--words", "x"]);
        assert_eq!(refused.exit, terminal_kit::Exit::Usage, "{}", refused.what);
        assert!(
            refused.what.contains("--words")
                && refused
                    .then
                    .iter()
                    .any(|then| then.contains("home devices Front set --help")),
            "an option wasn't refused as one: {refused:?}"
        );
    }
}
