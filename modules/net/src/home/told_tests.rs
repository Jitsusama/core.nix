//! What Home tells the journal of its acts (told.rs): a daemon's line
//! naming who asked, a typed act's entry, and nothing for a read.

use std::time::Duration;

use serde_json::json;
use terminal_kit::Exit;
use who_asked::Caller;

use super::*;

/// The thermostat of the made-up house, by its id.
const THERMOSTAT: &str = "mac:02:00:00:00:00:0d";

/// Asked by the process `process` running `program`, judged `refused`.
fn asker(process: u32, program: &str, refused: Option<Refused>) -> Asker {
    Asker {
        caller: Some(Caller {
            process,
            program: Some(program.to_owned()),
        }),
        refused,
    }
}

/// A typist of `program` as process 99, a session's command where `mark`.
fn typist(program: &str, mark: Option<&'static str>) -> Typist {
    Typist {
        parent: 99,
        program: Some(program.to_owned()),
        mark,
    }
}

#[test]
fn a_row_s_change_says_the_act_the_device_who_asked_and_that_it_was_done() {
    let ask = json!({"ask": "home", "do": "set", "device": THERMOSTAT,
        "control": "heat", "to": "21"});
    let launcher = asker(4242, "/run/current-system/sw/bin/quickshell", None);
    assert_eq!(
        asked(&ask, &launcher, &json!({"done": true})),
        "net: home: set heat to 21 asked of mac:02:00:00:00:00:0d by \
         /run/current-system/sw/bin/quickshell (process 4242), the person's own: done"
    );
    let open = json!({"ask": "home", "do": "open", "device": "mac:02:00:00:00:00:90",
        "app": "3201907018807"});
    assert!(
        asked(&open, &launcher, &json!({"done": true}))
            .starts_with("net: home: open the app 3201907018807 asked of mac:02:00:00:00:00:90"),
        "an app opened wasn't said as one"
    );
}

#[test]
fn a_session_s_press_is_said_as_one_with_why_it_was_refused() {
    let ask = json!({"ask": "home", "do": "press", "device": "mac:02:00:00:00:00:90",
        "key": "volume-up"});
    let session = Refused::ASessionS {
        asked: 77,
        mark: "PI_BASH_CALL",
        carrier: 70,
    };
    let refused = json!({"error": {"code": "refused",
        "message": "Living Room didn't answer the key"}});
    assert_eq!(
        asked(&ask, &asker(77, "/bin/net", Some(session)), &refused),
        "net: home: press volume-up asked of mac:02:00:00:00:00:90 by /bin/net (process 77), \
         a pi session's command (PI_BASH_CALL on process 70): refused: Living Room didn't \
         answer the key"
    );
}

#[test]
fn an_asker_the_kernel_doesn_t_name_or_can_t_read_is_said_so() {
    let ask = json!({"ask": "home", "do": "set", "device": THERMOSTAT,
        "control": "mode", "to": "cool"});
    let unnamed = Asker {
        caller: None,
        refused: Some(Refused::Unnamed),
    };
    let done = json!({"done": true});
    assert!(
        asked(&ask, &unnamed, &done).contains("by a process the kernel doesn't name: done"),
        "{}",
        asked(&ask, &unnamed, &done)
    );
    let unread = Asker {
        caller: Some(Caller {
            process: 5,
            program: None,
        }),
        refused: Some(Refused::Unread(5)),
    };
    assert!(
        asked(&ask, &unread, &done).contains(
            "by a program that can't be read (process 5), whose starters couldn't be read"
        ),
        "{}",
        asked(&ask, &unread, &done)
    );
}

#[test]
fn what_an_asker_gave_can_t_end_the_line() {
    let ask = json!({"ask": "home", "do": "set", "device": "x\nnet: forged",
        "control": "heat", "to": "21"});
    let said = asked(&ask, &asker(1, "/bin/sh", None), &json!({"done": true}));
    assert!(!said.contains('\n'), "{said}");
    assert!(said.contains("x\\u{a}net: forged"), "{said}");
    let long = "a".repeat(MOST + 40);
    let ask = json!({"ask": "home", "do": "press", "device": long, "key": "play"});
    let said = asked(&ask, &asker(1, "/bin/sh", None), &json!({"done": true}));
    assert!(said.contains(&"a".repeat(MOST)), "{said}");
    assert!(!said.contains(&"a".repeat(MOST + 1)), "{said}");
}

#[test]
fn a_typed_change_is_an_entry_under_home_naming_who_started_it() {
    let words = ["devices", "thermostat 1", "heat", "21"];
    let said = entry(&words, &Ok(()), &typist("/bin/zsh", Some("PI_BASH_CALL")));
    assert_eq!(
        said.as_deref(),
        Some(
            "MESSAGE=home devices 'thermostat 1' heat 21 typed by /bin/zsh (process 99), \
             a pi session's command (PI_BASH_CALL): done\nPRIORITY=5\nSYSLOG_IDENTIFIER=home\n\
             HOME_DEVICE=thermostat 1\nHOME_PROCESS=99\nHOME_SESSION=PI_BASH_CALL\n\
             HOME_ENDED=done\n"
        )
    );
}

#[test]
fn a_typed_act_refused_says_the_refusal_and_his_own_names_no_session() {
    let words = ["devices", "Living Room", "apps", "open", "Netflix"];
    let refused = Err(Failure::new(
        Exit::Unavailable,
        "Living Room isn't answering",
    ));
    let said = entry(&words, &refused, &typist("/bin/zsh", None)).expect("an app's act is told");
    assert!(
        said.starts_with(
            "MESSAGE=home devices 'Living Room' apps open Netflix typed by /bin/zsh \
             (process 99): refused: Living Room isn't answering\n"
        ),
        "{said}"
    );
    assert!(said.contains("\nHOME_SESSION=\n"), "{said}");
    assert!(said.contains("\nHOME_ENDED=refused\n"), "{said}");
}

#[test]
fn a_power_step_s_line_is_told_under_its_device_once_whatever_its_end() {
    let said = "Living Room says it's in standby; nothing was pressed.";
    for line in [said.to_owned(), format!("{said}\n"), format!("{said}\n\n")] {
        assert_eq!(
            came("mac:02:00:00:00:00:90", &line),
            "net: home: mac:02:00:00:00:00:90: Living Room says it's in standby; nothing \
             was pressed.",
            "the step's line wasn't told under its device, without a newline of its own"
        );
    }
}

#[test]
fn a_failure_is_told_whole_each_line_under_its_device_its_try_line_kept() {
    let text = "\n✕ net couldn't open what Living Room allowed\n  because it's unreadable\n\n  \
                try rm FILE && home devices mac:02:00:00:00:00:90 press KEY\n";
    assert_eq!(
        failed("mac:02:00:00:00:00:90", text),
        "net: home: mac:02:00:00:00:00:90: ✕ net couldn't open what Living Room allowed\n\
         net: home: mac:02:00:00:00:00:90:   because it's unreadable\n\
         net: home: mac:02:00:00:00:00:90:   try rm FILE && home devices \
         mac:02:00:00:00:00:90 press KEY\n",
        "a failure's lines weren't each told under its device, blank ones left out"
    );
    assert_eq!(
        failed("mac:02:00:00:00:00:90", "\n  \n"),
        "",
        "a failure that says nothing was told as lines"
    );
}

#[test]
fn a_line_that_only_reads_tells_nothing() {
    let zsh = typist("/bin/zsh", None);
    for words in [
        &[][..],
        &["devices"][..],
        &["devices", "thermostat 1"][..],
        &["devices", "thermostat 1", "read"][..],
        &["devices", "Living Room", "apps"][..],
    ] {
        assert_eq!(entry(words, &Ok(()), &zsh), None, "{words:?}");
    }
    for act in ACTS {
        let words = ["devices", "Hall", act];
        assert!(entry(&words, &Ok(()), &zsh).is_some(), "{act}");
    }
    let standby = ["devices", "Living Room", "power", "standby"];
    assert!(
        entry(&standby, &Ok(()), &zsh).is_some(),
        "a TV's power set wasn't told"
    );
}

#[test]
fn an_entry_reaches_the_journal_it_is_sent_to() {
    let folder = env::temp_dir().join(format!("net-told-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("the folder is made");
    let path = folder.join("journal");
    let heard = UnixDatagram::bind(&path).expect("a socket to hear on");
    // An entry never sent fails the case rather than holding it.
    heard
        .set_read_timeout(Some(Duration::from_secs(10)))
        .expect("a wait is set");
    sent("MESSAGE=heard\n", &path);
    let mut buffer = [0; 64];
    let size = heard.recv(&mut buffer).expect("the entry arrives");
    assert_eq!(&buffer[..size], b"MESSAGE=heard\n");
    let _ = std::fs::remove_dir_all(&folder);
}
