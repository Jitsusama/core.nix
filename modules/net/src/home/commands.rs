//! Home's commands, as net's are (../commands.rs): the devices in the
//! house as a collection, a name after it showing one, and each act on
//! the device it acts on (docs/commands.md). The same tree answers as
//! `home` and as `net home`.

use terminal_kit::{Exit, Help};

/// Home's root, which `home` answers to and `net home` leads to.
pub fn help() -> Help {
    Help::new("home", "the house's devices, each with its own controls")
        .example(
            "home devices",
            "each device in the house: what it is and does",
        )
        .example(
            "home devices Hall",
            "one in full: its controls, then what it says now",
        )
        .example("home devices Hall heat 21", "the thermostat heats to 21°C")
        .example("home devices --json", "every device, as net.home/1")
        .subcommand(devices())
        .exit(
            Exit::Unavailable,
            "there's no record of the home network yet",
        )
        .exit(Exit::Config, "XDG_RUNTIME_DIR isn't set")
}

/// Every device in the house, and one by its name, with its acts.
fn devices() -> Help {
    Help::new(
        "devices",
        "every device in the house, or one in full with its controls",
    )
    .alias("device")
    .argument(
        "<name>",
        "a device's name, in any case, one of its addresses, or its id",
    )
    // Its examples are shed, as docs/commands.md's One screen says, for
    // its commands to fit 24 lines.
    .exit(
        Exit::NotFound,
        "no device goes by that name, or it's on the network but not a device in the house",
    )
    .exit(
        Exit::Unavailable,
        "there's no record of the home network yet, or the device is off it",
    )
    .exit(Exit::Config, "XDG_RUNTIME_DIR isn't set")
    .subcommand(mode())
    .subcommand(point("heat", "heats to", "below"))
    .subcommand(point("cool", "cools to", "above"))
    .subcommand(read())
    .subcommand(pair())
    .subcommand(forget())
    .subcommand(press())
    .subcommand(apps())
    .subcommand(wake())
    .subcommand(power())
    .subcommand(bolt("lock", "throw a door lock's bolt, over Bluetooth"))
    .subcommand(
        bolt(
            "unlock",
            "draw a door lock's bolt, asking first, since it opens the door",
        )
        .option("--yes", "unlock unasked, where it would ask first"),
    )
    .subcommand(set())
    .subcommand(code())
}

/// Set one of a door lock's settings, then read where it stands.
fn set() -> Help {
    bolt_exits(Help::new(
        "set",
        "set a door lock's auto-lock, in seconds or off, or its beeps",
    ))
    .argument("<setting>", "auto-lock or beeps")
    .argument(
        "<value>",
        "auto-lock's seconds, 1 to 65535, or off; beeps on or off",
    )
    .example(
        "home devices Front set auto-lock 30",
        "it locks by itself 30 s after it's unlocked",
    )
    .example("home devices Front set beeps off", "it stops beeping")
}

/// Keep a door lock's owner code, by its Bluetooth address.
fn code() -> Help {
    Help::new(
        "code",
        "keep a door lock's owner code, NAME its Bluetooth address",
    )
    .example(
        "home devices 02:00:00:00:00:0A code",
        "asks for it unshown, then reads the lock",
    )
    .exit(Exit::BadInput, "the code isn't four to eight digits")
    .exit(Exit::Refused, "the lock refused it, so it wasn't kept")
    .exit(Exit::Failed, "the code couldn't be read or sealed here")
}

/// Throw or draw a lock's bolt, then read where it stands.
fn bolt(name: &str, words: &str) -> Help {
    bolt_exits(Help::new(name, words).example(
        &format!("home devices Front {name}"),
        "the bolt moves, then it's read",
    ))
}

/// What a lock's every act may end in.
fn bolt_exits(help: Help) -> Help {
    help.exit(
        Exit::Usage,
        "nobody said yes to unlocking, there's nobody to ask, or no such setting",
    )
    .exit(
        Exit::NotFound,
        "no lock goes by that name, or no code is kept for it",
    )
    .exit(
        Exit::Unavailable,
        "the lock is out of range, asleep or refused the code",
    )
    .exit(
        Exit::Failed,
        "the bolt or setting didn't move, or the lock's code couldn't be opened",
    )
}

/// What a thermostat's every act may end in.
fn thermostat_exits(help: Help) -> Help {
    help.exit(
        Exit::Usage,
        "it isn't paired here, isn't a thermostat, or no such setting",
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

/// Set what a thermostat does.
fn mode() -> Help {
    thermostat_exits(
        Help::new(
            "mode",
            "set what a thermostat does: off, heat, cool or auto",
        )
        .argument("<mode>", "off, heat, cool or auto")
        .example(
            "home devices Hall mode auto",
            "it heats and cools as needed",
        )
        .example(
            "home devices Hall mode off --json",
            "it stops, said as net.thermostat/1",
        ),
    )
}

/// Set one of a thermostat's set points, `name` heat or cool.
fn point(name: &str, holds: &str, auto: &str) -> Help {
    thermostat_exits(
        Help::new(
            name,
            &format!("set what a thermostat {holds}, or {name}s {auto} in auto"),
        )
        .argument("<degrees>", "degrees Celsius, from 5 to 35, as 21 or 21.5")
        .example(
            &format!("home devices Hall {name} 21"),
            &format!("it {holds} 21°C, or {name}s {auto} 21°C in auto"),
        )
        .example(
            &format!("home devices Hall {name} 21.5 --json"),
            "the same to a half degree, said as net.thermostat/1",
        ),
    )
}

/// Ask a thermostat now, rather than the record's minute-old reading.
fn read() -> Help {
    thermostat_exits(
        Help::new(
            "read",
            "ask a paired thermostat, lock or Apple TV now, not its last reading",
        )
        .example(
            "home devices Hall read",
            "its temperature, humidity and set points, this second",
        )
        .argument(
            "[what]",
            "history, a lock's own log of who opened it and how",
        )
        .example(
            "home devices Hall read --json",
            "the same, said as net.thermostat/1",
        )
        .example(
            "home devices Front read history",
            "who locked and unlocked it, and how, newest first",
        ),
    )
}

/// Pair a `HomeKit` accessory with this machine, by the code on its screen.
fn pair() -> Help {
    Help::new(
        "pair",
        "pair an Apple TV, or a HomeKit accessory in no Apple home, here",
    )
    .argument(
        "[code]",
        "the eight digits on its screen or label, as 123-45-678; asked for, or read \
         from stdin, when left out, as an Apple TV's four always are, once it shows them",
    )
    .example(
        "home devices Hall pair 123-45-678",
        "the thermostat pairs, and net keeps the pairing sealed",
    )
    .example(
        "home devices Hall pair",
        "the same, the code typed when asked, so it stays out of the shell's history",
    )
    .example(
        "home devices Lounge pair",
        "the Apple TV shows a code, and pairs once it's typed",
    )
    .exit(
        Exit::Usage,
        "the code is the wrong length, given for an Apple TV, or it's already paired here",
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
        "home devices Hall forget",
        "the thermostat forgets this machine and takes a new pairing",
    )
    .example(
        "home devices Hall forget --json",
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

/// Press a key on a TV's remote, from this machine.
fn press() -> Help {
    Help::new(
        "press",
        "press a key on a TV's remote, or a paired Apple TV's",
    )
    .argument(
        "<key>",
        "power, volume-up, volume-down, mute, home, source, back, ok, up, down, left, \
         right, play or pause; on an Apple TV, sleep and wake in place of power, mute \
         and source",
    )
    .example(
        "home devices Living press volume-up",
        "the TV turns its volume up a step",
    )
    .example(
        "home devices Living press power --json",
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
        "a TV's apps: on screen, running, or one to open or close",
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
        "home devices Living apps",
        "each app by name, the one on screen first",
    )
    .example(
        "home devices Living apps --json",
        "the same, said as net.apps/1",
    )
    .example(
        "home devices Living apps open Netflix",
        "Netflix comes on screen; net.opened/1 with --json",
    )
    .example(
        "home devices Living apps close netflix",
        "Netflix stops; net.closed/1 with --json",
    )
    .example(
        "home devices Living apps open prime video",
        "an app of two words, named unquoted",
    )
    .example(
        "home devices Lounge apps open YouTube",
        "a paired Apple TV is asked to open it; net.launched/1 with --json",
    )
    .exit(
        Exit::Usage,
        "it isn't a TV, no such act, no app named, or two apps go by the name",
    )
    .exit(
        Exit::NotFound,
        "no device goes by that name or address, or the TV has no such app",
    )
    .exit(
        Exit::Refused,
        "the TV refused to open or close it, or to say any app",
    )
    .exit(
        Exit::Unavailable,
        "the TV is asleep, off or not saying it's on, isn't what answers, there's no record of \
         the home network yet, or it's a console off",
    )
    .exit(
        Exit::TryAgain,
        "the app didn't stand as asked within 10 s, net didn't learn either way of an id it may \
         be, or a TV on said none of its apps",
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
    .example("home devices Living wake", "the TV comes on from standby")
    .example(
        "home devices Living wake --json",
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

/// Set a TV's power on or to standby, rather than toggling it.
fn power() -> Help {
    Help::new("power", "set a TV, or a paired Apple TV, on or to standby")
        .argument(
            "<power>",
            "on or standby; a TV's power key is pressed only while it says it's on, and an \
             Apple TV's wake or sleep key always",
        )
        .example(
            "home devices Living power standby",
            "the TV goes to standby, or is left there",
        )
        .example(
            "home devices Living power on --json",
            "the TV comes on, said as net.powered/1",
        )
        .exit(
            Exit::Usage,
            "it isn't a TV, an Apple TV isn't paired here, or the power isn't on or standby",
        )
        .exit(Exit::NotFound, "no device goes by that name or address")
        .exit(
            Exit::Refused,
            "the TV refused or nobody pressed Allow, or what answered isn't the TV that allowed it",
        )
        .exit(
            Exit::Unavailable,
            "the TV didn't wake or take its key, what answers at its address isn't it or says no \
             power, this machine is likely away, it's a console off, or there's no record yet",
        )
        .exit(
            Exit::TryAgain,
            "the TV broke off, or still said it was on after its key went",
        )
        .exit(
            Exit::Failed,
            "the wake couldn't be sent, what the TV allowed can't be opened, or what answered \
         doesn't speak as a TV",
        )
        .exit(Exit::Config, "XDG_RUNTIME_DIR isn't set")
}
