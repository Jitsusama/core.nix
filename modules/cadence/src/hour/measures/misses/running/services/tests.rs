use super::*;

// Every store path here is made up: a real one, such as the coreutils a
// git fetch of core builds with, would be read in that fetch's output as a
// reference, which Nix refuses in a fixed-output (WCJQSG, 1 December).
const NODE: &str = "/nix/store/44444444444444444444444444444444-mycelium-0.1.0";
const PINNED: &str = "/nix/store/20lhvy6h000000000000000000000000-mycelium-0.1.0";
const COREUTILS: &str = "/nix/store/55555555555555555555555555555555-coreutils-9.12";
const BASH: &str = "/nix/store/22222222222222222222222222222222-bash-5.3";
const STARTS: &str = "/nix/store/33333333333333333333333333333333-starts-its-link";
/// A build a node took, and the one a lock bump past the take names.
const TOOK: &str = "/nix/store/66666666666666666666666666666666-mycelium-0.1.0";
const BUMPED: &str = "/nix/store/77777777777777777777777777777777-mycelium-0.1.0";
/// A key a unit gives its starter, as nix writes one it trusts.
const KEY: &str = "cache-1:key=";

#[test]
fn each_scope_reads_its_own_state_folder() {
    let set = |name: &str| match name {
        "XDG_STATE_HOME" => Some("/home/j/state".to_owned()),
        "HOME" => Some("/home/j".to_owned()),
        _ => None,
    };
    let unset = |name: &str| (name == "HOME").then(|| "/home/j".to_owned());
    assert_eq!(
        state_folders(set),
        [
            ("--system", Some("/var/lib".to_owned())),
            ("--user", Some("/home/j/state".to_owned()))
        ],
        "a scope's %S was read from the other scope's state folder, or past XDG_STATE_HOME"
    );
    assert_eq!(
        state_folders(unset)[1],
        ("--user", Some("/home/j/.local/state".to_owned())),
        "the account's %S wasn't ~/.local/state with XDG_STATE_HOME unset"
    );
}

fn service(unit: &str, runs: Runs) -> Service {
    Service {
        unit: unit.to_owned(),
        runs,
        taken: None,
    }
}

fn owned(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|path| (*path).to_owned()).collect()
}

/// A block of `systemctl show` for `unit`, as `read` asks for it.
fn shown(unit: &str, pid: u32, exec: &str, fragment: &str) -> String {
    format!(
        "Id={unit}\nMainPID={pid}\nExecStart={{ path={exec} ; argv[]={exec} node ; \
         ignore_errors=no }}\nFragmentPath={fragment}"
    )
}

#[test]
fn a_unit_names_its_path_or_what_a_starter_runs() {
    let direct = format!(
        "{{ path={NODE}/bin/mycelium ; argv[]={NODE}/bin/mycelium --realm work node ; \
         ignore_errors=no ; start_time=[n/a] ; pid=0 ; code=(null) ; status=0/0 }}"
    );
    assert_eq!(
        named(&direct),
        Some(format!("{NODE}/bin/mycelium")),
        "a unit's own path wasn't read as what it names"
    );
    let started = format!(
        "{{ path={COREUTILS}/bin/env ; argv[]={COREUTILS}/bin/env -u INVOCATION_ID \
         {NODE}/bin/mycelium node ; ignore_errors=no }}"
    );
    assert_eq!(
        named(&started),
        Some(format!("{NODE}/bin/mycelium")),
        "env, which only starts the program, was read as what the unit names"
    );
    let set = format!(
        "{{ path={COREUTILS}/bin/env ; argv[]={COREUTILS}/bin/env \
         WORDS=/nix/store/66666666666666666666666666666666-words.json \
         {NODE}/bin/mycelium ; ignore_errors=no }}"
    );
    assert_eq!(
        named(&set),
        Some(format!("{NODE}/bin/mycelium")),
        "a setting naming a file in the store was read as the program env starts"
    );
    let linked = format!(
        "{{ path={STARTS}/bin/starts-its-link ; argv[]={STARTS}/bin/starts-its-link \
         /home/a/.local/state/mycelium {NODE} cache-1:key= -- --realm work node ; \
         ignore_errors=no }}"
    );
    assert_eq!(
        named(&linked),
        Some(NODE.to_owned()),
        "the build starts-its-link is given wasn't read as what the unit names"
    );
    assert_eq!(
        named("{ argv[]=x ; ignore_errors=no }"),
        None,
        "a unit naming no path was read as naming one"
    );
}

#[test]
fn a_unit_file_names_its_first_exec_start_s_program() {
    let unit = format!(
        "[Unit]\nDescription=x\n\n[Service]\nExecStartPre=/bin/true\n\
         ExecStart=-\"{NODE}/bin/mycelium\" --realm work node\nExecStart={PINNED}/bin/mycelium\n"
    );
    assert_eq!(
        fragment_named(&unit),
        Some(format!("{NODE}/bin/mycelium")),
        "a unit file's first ExecStart, past its prefix and quotes, wasn't what it names"
    );
    let started = format!("[Service]\nExecStart={COREUTILS}/bin/env A=1 {NODE}/bin/mycelium\n");
    assert_eq!(
        fragment_named(&started),
        Some(format!("{NODE}/bin/mycelium")),
        "env in a unit file was read as what it names"
    );
    let linked = format!(
        "[Service]\nExecStart={STARTS}/bin/starts-its-link %S/mycelium {NODE} '' -- node\n"
    );
    assert_eq!(
        fragment_named(&linked),
        Some(NODE.to_owned()),
        "starts-its-link in a unit file wasn't read as naming the build it's given"
    );
    assert_eq!(
        fragment_named("[Service]\nType=oneshot\n"),
        None,
        "a unit file with no ExecStart was read as naming a program"
    );
}

#[test]
fn a_process_may_run_its_stored_first_two_arguments_or_its_executable() {
    let python = "/nix/store/00000000000000000000000000000000-python3-3.12";
    let words = "/nix/store/66666666666666666666666666666666-words.json";
    assert_eq!(
        programs(
            &owned(&[&format!("{PINNED}/bin/mycelium"), "node", "--words", words]),
            None,
        ),
        owned(&[PINNED]),
        "the program a process was started as wasn't read, or a data file was"
    );
    assert_eq!(
        programs(
            &owned(&[
                &format!("{python}/bin/python3.12"),
                &format!("{NODE}/bin/script")
            ]),
            Some(&format!("{python}/bin/python3.12")),
        ),
        owned(&[NODE]),
        "an interpreter, which a new script's closure holds too, was read beside its script"
    );
    assert_eq!(
        programs(
            &owned(&["kitty"]),
            Some(&format!("{NODE}/bin/.kitty-wrapped"))
        ),
        owned(&[NODE]),
        "a process started by a bare name wasn't read by its executable"
    );
    assert!(
        programs(
            &owned(&["/run/current-system/sw/bin/mycelium", "node"]),
            None
        )
        .is_empty(),
        "a link the process was started through was read as today's build"
    );
    assert!(
        programs(&owned(&["nix-daemon", "--daemon"]), None).is_empty(),
        "root's process, read neither way, was given a build"
    );
    assert!(
        programs(
            &owned(&[&format!("{BASH}/bin/bash"), "-c", "a; b"]),
            Some(&format!("{BASH}/bin/bash")),
        )
        .is_empty(),
        "a shell running a command line was given its interpreter's build"
    );
}

#[test]
fn a_service_runs_its_unit_s_build_or_one_in_its_closure() {
    let never = |_: &str| -> Option<BTreeSet<String>> { panic!("the closure was read") };
    assert_eq!(
        runs(&owned(&[NODE]), &format!("{NODE}/bin/mycelium"), never),
        Some(Runs::Named),
        "a service running its unit's own build was read as stale"
    );
    let wrapped = "/nix/store/11111111111111111111111111111111-mycelium-unwrapped";
    let held = |_: &str| Some(BTreeSet::from([NODE.to_owned(), wrapped.to_owned()]));
    assert_eq!(
        runs(&owned(&[wrapped]), NODE, held),
        Some(Runs::Named),
        "a wrapper's target, in the closure its unit names, was read as stale"
    );
    assert_eq!(
        runs(&owned(&[PINNED]), NODE, held),
        Some(Runs::Another),
        "the node a drop-in pinned to 23 November's build read as running its unit's"
    );
    assert_eq!(
        runs(&owned(&[PINNED]), NODE, |_| None),
        Some(Runs::Unread),
        "a closure that couldn't be read let the service go unjudged"
    );
    assert_eq!(
        runs(&[], NODE, never),
        None,
        "a process whose build couldn't be read was judged"
    );
}

#[test]
fn a_drop_in_s_pinned_build_reads_against_the_unit_file_the_switch_wrote() {
    // As on 23 November: the drop-in's ExecStart, which `systemctl show`
    // gives, names the pinned build the process runs; the unit file names
    // the switch's.
    let blocks = [
        shown(
            "mycelium.service",
            41,
            &format!("{PINNED}/bin/mycelium"),
            "/u/mycelium.service",
        ),
        shown("x.service", 42, &format!("{NODE}/bin/x"), "/u/x.service"),
        "Id=gone.service\nMainPID=0\nExecStart=\nFragmentPath=".to_owned(),
    ]
    .join("\n\n");
    let fragment = |path: &str| match path {
        "/u/mycelium.service" => Some(format!("[Service]\nExecStart={NODE}/bin/mycelium node\n")),
        _ => None,
    };
    let process = |pid: u32| match pid {
        41 => owned(&[PINNED]),
        42 => owned(&[NODE]),
        _ => Vec::new(),
    };
    let closure = |root: &str| Some(BTreeSet::from([root.to_owned()]));
    assert_eq!(
        judged(&blocks, fragment, process, closure, |_| None),
        vec![
            service("mycelium.service", Runs::Another),
            service("x.service", Runs::Named),
        ],
        "a drop-in that copied ExecStart hid the pinned build, or a unit file that \
         couldn't be read didn't fall back to what systemd shows"
    );
}

#[test]
fn a_node_running_the_build_its_link_names_reads_as_taken() {
    // A lock bump past the take: the unit names BUMPED, whose closure holds
    // no TOOK, while the node runs TOOK, which its state folder's link
    // names. That's a take, not a stale unit, and not the bump running.
    // A third node's link names TOOK too, but its program there leads on to
    // NODE, which the starter runs in its place, so a node running NODE is
    // that take. Each unit gives its starter a key, as one that takes does.
    let starter = |pid: u32, unit: &str, folder: &str| {
        format!(
            "Id={unit}\nMainPID={pid}\nExecStart={{ path={STARTS}/bin/starts-its-link ; \
             argv[]={STARTS}/bin/starts-its-link {folder} {BUMPED} {KEY} -- node ; \
             ignore_errors=no }}\nFragmentPath=/u/{unit}"
        )
    };
    let blocks = [
        starter(41, "mycelium.service", "%S/mycelium"),
        starter(42, "mycelium-other.service", "%S/mycelium"),
        starter(44, "mycelium-leads.service", "%S/mycelium-leads"),
        shown("x.service", 43, &format!("{PINNED}/bin/x"), ""),
    ]
    .join("\n\n");
    let fragment = |path: &str| {
        let folder = if path == "/u/mycelium-leads.service" {
            "%S/mycelium-leads"
        } else {
            "%S/mycelium"
        };
        path.starts_with("/u/mycelium").then(|| {
            format!(
                "[Service]\nExecStart={STARTS}/bin/starts-its-link {folder} {BUMPED} {KEY} \
                 -- node\n"
            )
        })
    };
    // The first node runs the build its link names; the second a build its
    // link doesn't name; the third the build its link's program ends in;
    // x runs that build too but names no starter, so its link is never
    // asked.
    let process = |pid: u32| match pid {
        41 => owned(&[TOOK]),
        43 | 44 => owned(&[NODE]),
        _ => owned(&[PINNED]),
    };
    let closure = |root: &str| Some(BTreeSet::from([root.to_owned()]));
    let asked = std::cell::RefCell::new(Vec::new());
    let link = |state: &str| {
        asked.borrow_mut().push(state.to_owned());
        let runs = if state == "%S/mycelium-leads" {
            NODE
        } else {
            TOOK
        };
        Some(Take {
            build: TOOK.to_owned(),
            runs: runs.to_owned(),
        })
    };
    let read = judged(&blocks, fragment, process, closure, link);
    assert_eq!(
        read,
        vec![
            took("mycelium.service"),
            service("mycelium-other.service", Runs::Another),
            took("mycelium-leads.service"),
            service("x.service", Runs::Another),
        ],
        "a node running its link's build, or the build its program ends in, past a \
         lock bump wasn't read as a take, or one running another build was"
    );
    assert_eq!(
        *asked.borrow(),
        vec![
            "%S/mycelium".to_owned(),
            "%S/mycelium".to_owned(),
            "%S/mycelium-leads".to_owned()
        ],
        "the link was read of another folder than the starter's, or of a unit with no starter"
    );
}

#[test]
fn a_node_given_no_key_running_its_links_build_isnt_a_take() {
    // To go back from a take a unit gives its starter no key, which then
    // starts the unit's own build whatever its link names. A node still
    // running the link's build is one a restart mends, so it runs another
    // build and its link is never asked. The first unit's file gives no
    // key, and nor do the next two with no file, as `''` and as systemd
    // shows an empty word, nothing between two spaces. The last two are
    // given one, by a drop-in over a file that gives none, which is what
    // systemd starts, and by systemd's words alone: each is a take.
    let shows = |unit: &str, keys: &str| {
        format!(
            "Id={unit}\nMainPID=41\nExecStart={{ path={STARTS}/bin/starts-its-link ; \
             argv[]={STARTS}/bin/starts-its-link %S/mycelium-{unit} {BUMPED} {keys} -- node ; \
             ignore_errors=no }}\nFragmentPath=/u/{unit}"
        )
    };
    let blocks = [
        shows("mycelium.service", ""),
        shows("mycelium-quoted.service", "''"),
        shows("mycelium-shown.service", ""),
        shows("mycelium-dropped.service", KEY),
        shows("mycelium-keyed.service", KEY),
    ]
    .join("\n\n");
    let fragment = |path: &str| {
        let unit = path.strip_prefix("/u/")?;
        ["mycelium.service", "mycelium-dropped.service"]
            .contains(&unit)
            .then(|| {
                format!(
                    "[Service]\nExecStart={STARTS}/bin/starts-its-link %S/mycelium-{unit} \
                     {BUMPED} '' -- node\n"
                )
            })
    };
    let closure = |root: &str| Some(BTreeSet::from([root.to_owned()]));
    let asked = std::cell::RefCell::new(Vec::new());
    let link = |state: &str| {
        asked.borrow_mut().push(state.to_owned());
        Some(Take {
            build: TOOK.to_owned(),
            runs: TOOK.to_owned(),
        })
    };
    let read = judged(&blocks, fragment, |_| owned(&[TOOK]), closure, link);
    assert_eq!(
        read,
        vec![
            service("mycelium.service", Runs::Another),
            service("mycelium-quoted.service", Runs::Another),
            service("mycelium-shown.service", Runs::Another),
            took("mycelium-dropped.service"),
            took("mycelium-keyed.service"),
        ],
        "a node given no key that still runs its link's build was read as a take, which \
         a restart ends, or one given a key wasn't"
    );
    assert_eq!(
        *asked.borrow(),
        vec![
            "%S/mycelium-mycelium-dropped.service".to_owned(),
            "%S/mycelium-mycelium-keyed.service".to_owned()
        ],
        "the link of a starter given no key was read, or a keyed one's wasn't"
    );
}

/// The service `unit` running the build it took, `TOOK`.
fn took(unit: &str) -> Service {
    Service {
        unit: unit.to_owned(),
        runs: Runs::Taken,
        taken: Some(TOOK.to_owned()),
    }
}

#[test]
fn a_take_is_told_once_as_it_starts_and_again_once_it_ended() {
    let standing = [took("mycelium.service"), service("x.service", Runs::Named)];
    let (told, kept) = takes_told("", &standing);
    assert_eq!(
        told,
        vec![format!(
            "cadence: mycelium.service's node took {TOOK} in place of its unit's build"
        )],
        "a take starting wasn't told, or a service that took nothing was"
    );
    assert_eq!(
        kept,
        format!("mycelium.service {TOOK}\n"),
        "a take told wasn't kept, or a service that took nothing was"
    );
    let (told, again) = takes_told(&kept, &standing);
    assert!(
        told.is_empty(),
        "a take was told again in an hour it still stood: {told:?}"
    );
    assert_eq!(again, kept, "a take standing wasn't kept");
    let (_, ended) = takes_told(&kept, &[service("mycelium.service", Runs::Named)]);
    assert_eq!(
        ended, "",
        "a take that ended was kept, so its next start would go untold"
    );
    let (told, _) = takes_told(&ended, &standing);
    assert_eq!(told.len(), 1, "a take starting again wasn't told");
}

#[test]
fn the_takes_told_are_kept_in_their_file_and_one_that_cant_be_read_tells_none() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let at = root.path().join(TAKES);
    assert_eq!(
        tell_takes(&at, &[took("mycelium.service")]),
        1,
        "a take not told before wasn't told"
    );
    assert_eq!(
        std::fs::read_to_string(&at).expect("the takes told"),
        format!("mycelium.service {TOOK}\n"),
        "the takes told weren't kept"
    );
    // A folder where the file should be can't be read as one, so the
    // hour tells nothing and leaves it, rather than telling every take.
    let folder = root.path().join("a folder");
    std::fs::create_dir(&folder).expect("a folder in the file's place");
    assert_eq!(
        tell_takes(&folder, &[took("mycelium.service")]),
        0,
        "a takes file that couldn't be read still told a take"
    );
    assert!(
        folder.is_dir(),
        "a takes file that couldn't be read was written over"
    );
}

#[test]
fn a_starter_running_its_units_own_build_stays_named_though_its_link_names_it() {
    // A take of the build the unit already names runs as the unit says,
    // so nothing waits on it.
    let block = format!(
        "Id=mycelium.service\nMainPID=41\nExecStart={{ path={STARTS}/bin/starts-its-link ; \
         argv[]={STARTS}/bin/starts-its-link %S/mycelium {BUMPED} '' -- node ; \
         ignore_errors=no }}\nFragmentPath="
    );
    let closure = |root: &str| Some(BTreeSet::from([root.to_owned()]));
    assert_eq!(
        judged(
            &block,
            |_| None,
            |_| owned(&[BUMPED]),
            closure,
            |_| Some(Take {
                build: BUMPED.to_owned(),
                runs: BUMPED.to_owned(),
            })
        ),
        vec![service("mycelium.service", Runs::Named)],
        "a node running its unit's own build was read as a take"
    );
}

#[test]
fn a_take_is_read_from_the_state_folder_its_unit_gives_as_a_store_root_alone() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let state = root
        .path()
        .to_str()
        .expect("a scratch folder named in UTF-8");
    let links = root.path().join("mycelium/links");
    std::fs::create_dir_all(&links).expect("the links folder");
    let link = links.join("mycelium");
    std::os::unix::fs::symlink(TOOK, &link).expect("the link");
    let point = |at: &str| {
        std::fs::remove_file(&link).expect("the link before");
        std::os::unix::fs::symlink(at, &link).expect("the link");
    };
    assert_eq!(
        taken_link("%S/mycelium", Some(state)),
        Some(TOOK.to_owned()),
        "%S wasn't read as the state folder, or a store root wasn't taken"
    );
    // TOOK is made up, so its program leads nowhere: `runs` falls back to
    // TOOK itself, though the starter would start its unit's own build.
    assert_eq!(
        take("%S/mycelium", Some(state)),
        Some(Take {
            build: TOOK.to_owned(),
            runs: TOOK.to_owned(),
        }),
        "a take whose program leads nowhere wasn't read as running its own build"
    );
    std::fs::create_dir_all(root.path().join("bin")).expect("a bin folder");
    std::fs::write(root.path().join("bin/mycelium"), "").expect("a program");
    assert_eq!(
        program_ends(state),
        None,
        "a program outside the store was read as ending in it"
    );
    assert_eq!(
        taken_link(&format!("{state}/mycelium"), None),
        Some(TOOK.to_owned()),
        "a folder given whole wasn't read"
    );
    assert_eq!(
        taken_link("%S/mycelium", None),
        None,
        "%S was read with no state folder to stand for"
    );
    for not_a_root in [
        format!("{TOOK}/bin/mycelium"),
        "/home/someone/mycelium".to_owned(),
        "mycelium-0.1.0".to_owned(),
    ] {
        point(&not_a_root);
        assert_eq!(
            taken_link("%S/mycelium", Some(state)),
            None,
            "{not_a_root} was read as a take"
        );
    }
    std::fs::remove_file(&link).expect("the link gone");
    assert_eq!(
        taken_link("%S/mycelium", Some(state)),
        None,
        "no link was read as a take"
    );
}

#[test]
fn a_starters_folder_reads_the_same_from_its_unit_file_as_from_systemd() {
    let exec = format!(
        "{{ path={STARTS}/bin/starts-its-link ; argv[]={STARTS}/bin/starts-its-link \
         %S/mycelium {BUMPED} {KEY} -- node ; ignore_errors=no ; start_time=[n/a] }}"
    );
    let file = format!(
        "[Service]\nExecStart=\"{STARTS}/bin/starts-its-link\" \"%S/mycelium\" {BUMPED} \
         '{KEY} cache-2:key=' -- node\n"
    );
    assert_eq!(
        named_state(&exec),
        Some("%S/mycelium".to_owned()),
        "systemd's words didn't give the starter its folder"
    );
    assert_eq!(
        fragment_state(&file),
        named_state(&exec),
        "a quoted unit file and systemd's words gave the starter different folders"
    );
    // One given no key goes by no link, so it is given no folder to read
    // one in: `''` in a unit file, nothing between two spaces as systemd
    // shows it, and no keys at all, which the starter refuses.
    for keys in ["'' -- node", " -- node", ""] {
        assert_eq!(
            fragment_state(&format!(
                "[Service]\nExecStart={STARTS}/bin/starts-its-link %S/mycelium {BUMPED} {keys}\n"
            )),
            None,
            "a unit file's starter given `{keys}` for its keys was given a folder"
        );
        assert_eq!(
            named_state(&format!(
                "{{ path={STARTS}/bin/starts-its-link ; argv[]={STARTS}/bin/starts-its-link \
                 %S/mycelium {BUMPED} {keys} ; ignore_errors=no }}"
            )),
            None,
            "systemd's words for a starter given `{keys}` for its keys gave it a folder"
        );
    }
    assert_eq!(
        named_state(&format!(
            "{{ path={NODE}/bin/mycelium ; argv[]={NODE}/bin/mycelium %S/mycelium ; x=y }}"
        )),
        None,
        "a program that starts no build was given a folder"
    );
}

#[test]
fn a_service_running_another_program_by_design_is_left_out() {
    let blocks = [
        shown("merge-net.service", 7, &format!("{NODE}/bin/merge-net"), ""),
        shown(
            "sessions-kitty.service",
            8,
            &format!("{COREUTILS}/bin/sleep"),
            "",
        ),
    ]
    .join("\n\n");
    assert!(
        judged(
            &blocks,
            |_| None,
            |_| owned(&[PINNED]),
            |_| Some(BTreeSet::new()),
            |_| None
        )
        .is_empty(),
        "a service that runs another build by design was judged"
    );
    assert!(
        RUN_ANOTHER
            .iter()
            .all(|(unit, why)| unit.ends_with(".service") && !why.is_empty()),
        "a service left out of the read doesn't say why"
    );
}

#[test]
fn systemd_s_listing_gives_each_service_s_name() {
    let listed = "mycelium.service loaded active running Mycelium\n\
                  a.socket loaded active running A\n\
                  pi-a@1.service loaded active running Pi\n";
    assert_eq!(
        listed_units(listed),
        vec!["mycelium.service", "pi-a@1.service"],
        "a listed service was missed, or a socket was read as one"
    );
}

#[test]
fn a_change_reaches_the_services_its_folders_name() {
    assert_eq!(
        reached("mycelium", None),
        BTreeSet::from(["mycelium".to_owned()]),
        "a mycelium change didn't reach mycelium's services"
    );
    assert_eq!(
        reached(
            "core",
            Some("modules/model-relay/src/a.rs\nflake.lock\nmodules/x/y.nix")
        ),
        BTreeSet::from(["model-relay".to_owned(), "x".to_owned()]),
        "a core change's folders under modules/ weren't what it reaches"
    );
    assert!(
        reached("world", Some("modules/x/y.nix")).is_empty(),
        "a change to a repository whose services cadence doesn't map reached some"
    );
    assert!(
        reaches("model-relay", "model-relay-agents.service"),
        "a unit named for its folder and a part wasn't reached"
    );
    assert!(
        reaches("mycelium", "mycelium.service"),
        "a unit named for its folder alone wasn't reached"
    );
    assert!(
        reaches("pi", "pi-conversation-a@1.service"),
        "a templated unit named for its folder wasn't reached"
    );
    assert!(
        !reaches("model", "modelling.service"),
        "a unit whose name only begins with the folder's letters was reached"
    );
}

#[test]
fn a_change_waits_on_a_stale_or_unread_service_it_reaches() {
    let mycelium = reached("mycelium", None);
    let pinned = [
        service("mycelium.service", Runs::Another),
        service("x.service", Runs::Named),
    ];
    assert_eq!(
        lack(&mycelium, Some(&pinned)),
        Some(STALE),
        "a mycelium merge read as running while its node ran a pinned older build"
    );
    let unread = [service("mycelium.service", Runs::Unread)];
    assert_eq!(
        lack(&mycelium, Some(&unread)),
        Some(UNREAD),
        "a service whose build couldn't be read let a change reaching it read as running"
    );
    let fine = [
        service("mycelium.service", Runs::Named),
        service("x.service", Runs::Another),
    ];
    assert_eq!(
        lack(&mycelium, Some(&fine)),
        None,
        "another folder's stale service held a change that doesn't reach it"
    );
    assert_eq!(
        lack(&mycelium, None),
        Some(UNLISTED),
        "a blind hour let a change reaching a service read as running"
    );
    assert_eq!(
        lack(&BTreeSet::new(), None),
        None,
        "a change reaching no service waited on the services"
    );
    let taken = [Service {
        unit: "mycelium.service".to_owned(),
        runs: Runs::Taken,
        taken: Some(TOOK.to_owned()),
    }];
    assert_eq!(
        lack(&mycelium, Some(&taken)),
        Some(TAKEN),
        "a change reaching a node that runs a take read as running, or as stale"
    );
    let both = [
        taken[0].clone(),
        service("mycelium-other.service", Runs::Another),
    ];
    assert_eq!(
        lack(&mycelium, Some(&both)),
        Some(STALE),
        "a take hid a stale service beside it"
    );
    let blind = [
        taken[0].clone(),
        service("mycelium-other.service", Runs::Unread),
    ];
    assert_eq!(
        lack(&mycelium, Some(&blind)),
        Some(UNREAD),
        "a take hid cadence's blindness beside it, asking its owner what only the hour can mend"
    );
    assert!(
        UNLISTED.starts_with(super::super::UNSEEN)
            && UNREAD.starts_with(super::super::UNSEEN)
            && !STALE.starts_with(super::super::UNSEEN)
            && !TAKEN.starts_with(super::super::UNSEEN),
        "cadence's own blindness wasn't said as it says it elsewhere"
    );
}

#[test]
fn a_programs_end_is_followed_through_its_links_into_the_store() {
    // A real program of the store, found on the build's own PATH as it
    // runs, since a made-up one can't be followed and one written here
    // would be read as a reference of core's fetch.
    let program = std::env::var("PATH")
        .expect("a PATH")
        .split(':')
        .filter(|dir| dir.starts_with("/nix/store/"))
        .find_map(|dir| std::fs::read_dir(dir).ok()?.flatten().next())
        .expect("a program of the store on PATH")
        .path();
    let real = std::fs::canonicalize(&program).expect("the program's end");
    let end = store_root(real.to_str().expect("a path")).expect("an entry of the store");
    let near = tempfile::tempdir().expect("a scratch folder");
    std::fs::create_dir(near.path().join("bin")).expect("a bin folder");
    std::os::unix::fs::symlink(&program, near.path().join("bin/mycelium")).expect("the link");
    assert_eq!(
        program_ends(near.path().to_str().expect("a path")),
        Some(end),
        "a program leading on into the store wasn't followed to where it ends"
    );
}
