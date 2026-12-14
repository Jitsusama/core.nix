//! net's commands as one tree of resources, as eero's and kubectl's are:
//! each is a collection, a name after it shows one, and an act sits on
//! what it acts on (docs/commands.md). The kit answers each one's help for
//! `net <command> --help`, `-h` and `net help <command>`.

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
    [devices(), uplink(), daemon(), switch_reader()]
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
    Help::new("devices", "every device, or one in full")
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
        .exit(Exit::Config, "XDG_RUNTIME_DIR isn't set")
        .subcommand(press())
        .subcommand(apps())
        .subcommand(wake())
        .subcommand(pair())
        .subcommand(forget())
        .subcommand(thermostat())
}

/// Pair a `HomeKit` accessory with this machine, by the code on its screen.
fn pair() -> Help {
    Help::new(
        "pair",
        "pair a HomeKit accessory that's in no Apple home with this machine",
    )
    .argument(
        "[code]",
        "the eight digits on its screen or label, as 123-45-678; asked for, or read \
         from stdin, when left out",
    )
    .example(
        "net devices Hall pair 123-45-678",
        "the thermostat pairs, and net keeps the pairing sealed",
    )
    .example(
        "net devices Hall pair",
        "the same, the code typed when asked, so it stays out of the shell's history",
    )
    .exit(
        Exit::Usage,
        "the code isn't eight digits, or it's already paired here",
    )
    .exit(Exit::NotFound, "no device goes by that name or address")
    .exit(
        Exit::Refused,
        "the code isn't its own, it's paired or out of tries, or its advert won't say",
    )
    .exit(
        Exit::Unavailable,
        "it didn't answer as a HomeKit accessory, there's no record yet, or it's a console off",
    )
    .exit(
        Exit::TryAgain,
        "it broke off, put the ask off, or its advert came short",
    )
    .exit(Exit::Failed, "the pairing couldn't be kept")
    .exit(Exit::Config, "XDG_RUNTIME_DIR isn't set")
}

/// Forget a `HomeKit` pairing, on the accessory and here.
fn forget() -> Help {
    Help::new(
        "forget",
        "unpair a HomeKit accessory, each side forgetting the other",
    )
    .argument(
        "[here]",
        "forget it here alone, where it can't be reached or keeps on missing",
    )
    .example(
        "net devices Hall forget",
        "the thermostat forgets this machine and takes a new pairing",
    )
    .example(
        "net devices Hall forget --json",
        "the same, said as net.forgotten/1",
    )
    .exit(Exit::Usage, "it isn't paired here")
    .exit(Exit::NotFound, "no device goes by that name or address")
    .exit(
        Exit::Failed,
        "net's key failed, or the pairing couldn't be opened or removed here",
    )
    .exit(
        Exit::Unavailable,
        "it can't be reached (its pairing is kept), there's no record yet, or it's a console off",
    )
    .exit(
        Exit::TryAgain,
        "it broke off or put the ask off, so its pairing is kept",
    )
    .exit(
        Exit::Refused,
        "it refused, takes no more tries, or isn't it; its pairing is kept",
    )
    .exit(Exit::Config, "XDG_RUNTIME_DIR isn't set")
}

/// Read a paired thermostat, or set its mode or a set point.
fn thermostat() -> Help {
    Help::new(
        "thermostat",
        "read a paired thermostat, or set its mode or a set point",
    )
    .argument("[change]", "mode, heat or cool; nothing reads it")
    .argument(
        "[to]",
        "off, heat, cool or auto for its mode, or °C for heat or cool",
    )
    .example(
        "net devices Hall thermostat",
        "its temperature, humidity and set points",
    )
    .example(
        "net devices Hall thermostat heat 21",
        "it heats to 21°C, or below 21°C in auto",
    )
    .example(
        "net devices Hall thermostat mode auto",
        "it heats and cools as needed",
    )
    .example(
        "net devices Hall thermostat --json",
        "the same, said as net.thermostat/1",
    )
    .exit(
        Exit::Usage,
        "it isn't paired here, isn't a thermostat, or no such change",
    )
    .exit(Exit::NotFound, "no device goes by that name or address")
    .exit(
        Exit::Refused,
        "it refused, takes no more tries, or no longer knows this machine",
    )
    .exit(
        Exit::Unavailable,
        "it didn't answer, there's no record yet, or it's a console off",
    )
    .exit(Exit::TryAgain, "it broke off, or put the ask off")
    .exit(Exit::Failed, "the pairing couldn't be opened")
    .exit(Exit::Config, "XDG_RUNTIME_DIR isn't set")
}

/// Press a key on a TV's remote, from this machine.
fn press() -> Help {
    Help::new(
        "press",
        "press a key on a TV's remote, which the TV asks to allow once",
    )
    .argument(
        "<key>",
        "power, volume-up, volume-down, mute, home, source, back, ok, up, down, left, \
         right, play or pause",
    )
    .example(
        "net devices Living press volume-up",
        "the TV turns its volume up a step",
    )
    .example(
        "net devices Living press power --json",
        "the same for its power key, said as net.pressed/1",
    )
    .exit(Exit::Usage, "it isn't a TV, or it has no such key")
    .exit(Exit::NotFound, "no device goes by that name or address")
    .exit(
        Exit::Refused,
        "the TV refused or nobody pressed Allow, or what answered isn't the TV that allowed it",
    )
    .exit(
        Exit::Unavailable,
        "the TV is asleep or off, there's no record of the home network yet, or it's a console off",
    )
    .exit(Exit::TryAgain, "the TV broke off")
    .exit(
        Exit::Failed,
        "what the TV allowed can't be opened, or what answered doesn't speak as a TV",
    )
    .exit(Exit::Config, "XDG_RUNTIME_DIR isn't set")
}

/// List a TV's apps, saying which is on screen and which are running, or
/// open or close one.
fn apps() -> Help {
    Help::new(
        "apps",
        "the apps a TV has, which is on screen and which run, or open or close one",
    )
    .argument(
        "[act]",
        "open or close the app named next; nothing lists them",
    )
    .argument(
        "[app...]",
        "one of its apps, by its name in any case or its id",
    )
    .example(
        "net devices Living apps",
        "each app by name, the one on screen first",
    )
    .example(
        "net devices Living apps --json",
        "the same, said as net.apps/1",
    )
    .example(
        "net devices Living apps open Netflix",
        "Netflix comes on screen; net.opened/1 with --json",
    )
    .example(
        "net devices Living apps close netflix",
        "Netflix stops; net.closed/1 with --json",
    )
    .example(
        "net devices Living apps open prime video",
        "an app of two words, named unquoted",
    )
    .exit(
        Exit::Usage,
        "it isn't a TV, no such act, no app named, or two apps go by the name",
    )
    .exit(
        Exit::NotFound,
        "no device goes by that name or address, or the TV has no such app",
    )
    .exit(Exit::Refused, "the TV refused to open or close it")
    .exit(
        Exit::Unavailable,
        "the TV is asleep, off or not saying it's on, isn't what answers, there's no record of \
         the home network yet, or it's a console off",
    )
    .exit(
        Exit::TryAgain,
        "the app didn't stand as asked within 10 s, or net didn't learn either way of an id it \
         may be",
    )
    .exit(Exit::Failed, "net couldn't write its answer")
    .exit(Exit::Config, "XDG_RUNTIME_DIR isn't set")
}

/// Wake a TV from standby with Wake-on-LAN.
fn wake() -> Help {
    Help::new(
        "wake",
        "wake a TV from standby, waiting about 15 s for it to answer as on",
    )
    .example("net devices Living wake", "the TV comes on from standby")
    .example(
        "net devices Living wake --json",
        "the same, said as net.woken/1",
    )
    .exit(Exit::Usage, "it isn't a TV")
    .exit(Exit::NotFound, "no device goes by that name or address")
    .exit(
        Exit::Unavailable,
        "the TV didn't wake (Wi-Fi: Power On with Mobile), it's a console off, or no record yet",
    )
    .exit(Exit::Failed, "the wake couldn't be sent")
    .exit(Exit::Config, "XDG_RUNTIME_DIR isn't set")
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

    #[test]
    fn every_example_the_help_prints_is_a_line_the_kit_takes() {
        let help = super::help();
        let lines = examples(&help);
        assert!(
            lines
                .iter()
                .any(|line| line.ends_with("thermostat heat 21")),
            "the thermostat's examples weren't walked"
        );
        for line in lines {
            let args: Vec<String> = line.split(' ').skip(1).map(str::to_owned).collect();
            let walked = tree::walk(&help, &args);
            assert!(walked.is_ok(), "{line} is refused: {:?}", walked.err());
        }
    }
}
