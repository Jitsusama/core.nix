use disk_guard::band::Band;
use disk_guard::config::{CacheProtocol, Config, Scope, Source};
use disk_guard::units::{Size, Span};
use std::path::PathBuf;
use std::time::Duration;

const USER: &str = r#"{
  "version": 1,
  "scope": "user",
  "bands": { "filling": "15%", "nearly_full": "8%", "critically_full": "3%", "target": "20%" },
  "notify": true,
  "status_file": true,
  "sources": {
    "src": { "kind": "cargo", "roots": ["/home/u/src"], "depth": null },
    "trees": { "kind": "cargo", "roots": ["/home/u/trees"], "depth": 3 },
    "go-build": { "kind": "cache", "path": "/home/u/.cache/go-build",
                  "from": "nearly-full", "protocol": "go-build", "rank": 1 },
    "npm": { "kind": "cache", "path": "/home/u/.npm/_cacache" },
    "scratch": { "kind": "scratch", "path": "/home/u/.dev/cargo", "healthy": "30d" },
    "snapshots": { "kind": "snapshots", "path": "/home/u/snapshots",
                   "pattern": "^[a-z]+_\\d+_(?P<pid>\\d+)$", "command": "snapd" },
    "gc": { "kind": "producer", "command": ["/bin/gc", "now"], "path": "/home/u/src",
            "every": "6h", "from": "healthy", "timeout": "5m" },
    "podman": { "kind": "podman", "command": "/bin/podman",
                "path": "/home/u/.local/share/containers/storage" },
    "merged": { "kind": "finished", "remote": "^https://example\\.com/",
                "command": ["/bin/merged"], "timeout": "20s" },
    "envs": { "kind": "store-roots", "roots": ["/home/u/trees"],
              "pattern": "^(?P<place>.*/\\.env)/[^/]+$", "unused": "7d" }
  }
}"#;

fn with(text: &str, from: &str, to: &str) -> String {
    assert!(text.contains(from), "the base config has no {from:?}");
    text.replacen(from, to, 1)
}

/// A producer says whether its command leaves its folder's files alone,
/// which no keep then holds off; one that doesn't say takes what it
/// likes there, and podman's prunes always do.
#[test]
fn a_producer_says_whether_its_command_leaves_its_folders_files() {
    let said = with(USER, r#""from": "healthy""#, r#""leaves_files": true"#);
    let (said, unsaid) = (Config::parse(&said).unwrap(), Config::parse(USER).unwrap());
    assert_eq!(
        (
            said.leaves_files("gc"),
            unsaid.leaves_files("gc"),
            said.leaves_files("podman")
        ),
        (true, false, false),
        "a producer's leaves_files wasn't read as said, or as unsaid when left out"
    );
}

/// podman's second prune goes by its source's name with `:unused` after
/// it, among the names the configuration gives, so a source named that
/// is refused: the two would share when each last ran and what is said
/// of each, and the refusal says which podman source and what to do. A
/// source named so after one that isn't podman's is read, since no
/// prune goes by its name. A podman source whose own name ends so is
/// no such clash,
/// and both its prunes are commands the configuration names: its first
/// was read as the second of a source that isn't there, and what the
/// guard remembered of it was forgotten each minute.
#[test]
fn a_source_named_as_podmans_second_prune_is_refused() {
    let clash = r#""podman:unused": { "kind": "producer", "command": ["/bin/thin"],
        "path": "/home/u", "from": "nearly-full", "timeout": "1m" },
        "podman": {"#;
    let error = Config::parse(&with(USER, r#""podman": {"#, clash)).unwrap_err();
    assert_eq!(
        error,
        "source podman:unused: the second prune of the podman source podman goes by that \
         name, so give this source another"
    );
    // A source of any kind takes the name from the prune, a second
    // podman source as much as a cache.
    for kind in [
        r#""kind": "cache", "path": "/home/u/.npm/_cacache""#,
        r#""kind": "podman", "command": "/bin/podman", "path": "/home/u/old""#,
    ] {
        let other = format!(r#""podman:unused": {{ {kind} }}, "podman": {{"#);
        assert_eq!(
            Config::parse(&with(USER, r#""podman": {"#, &other)).unwrap_err(),
            error,
            "a source that is no producer took the name of podman's second prune: {kind}"
        );
    }
    let beside = with(
        USER,
        r#""podman": {"#,
        &clash.replace("podman:unused", "gc:unused"),
    );
    let beside = Config::parse(&beside).unwrap();
    assert_eq!(
        ["gc:unused", "gc", "podman:unused"].map(|name| beside.names_command(name)),
        [true, true, true],
        "a source named for one that isn't podman's wasn't read as a command of its own"
    );
    let named = with(USER, r#""podman": {"#, r#""old:unused": {"#);
    let named = Config::parse(&named).unwrap();
    let commands = ["old:unused", "old:unused:unused", "old", "podman"];
    assert_eq!(
        commands.map(|name| named.names_command(name)),
        [true, true, false, false],
        "a podman source whose name ends in :unused has prunes by other names"
    );
}

/// A command's candidate is named for its folder and its source, a `#`
/// between, and where its clear took from is read back out of that
/// name: a source's name holding a `/` or a `#` had the clear noted
/// at a path no place lies in, so a command's source so named is
/// refused. A source that runs no command is named as it likes.
#[test]
fn a_commands_source_whose_name_holds_a_slash_or_the_mark_is_refused() {
    for name in ["go/gc", "a#b", "/", "#"] {
        let refused = format!(
            "source {name}: its command's candidate is named for its folder and this name, \
             a `#` between, so the name may hold no `/` or `#`: give this source another"
        );
        for (was, kind) in [(r#""gc": {"#, "producer"), (r#""podman": {"#, "podman")] {
            let named = with(USER, was, &format!(r#""{name}": {{"#));
            assert_eq!(
                Config::parse(&named).unwrap_err(),
                refused,
                "a {kind} source named {name:?} was read"
            );
        }
        let cache = with(USER, r#""npm": {"#, &format!(r#""{name}": {{"#));
        assert!(
            Config::parse(&cache).is_ok(),
            "a cache named {name:?} runs no command, and was refused"
        );
    }
}

/// The store's collection is a command of the guard's own, by the name
/// `garbage`, so a source whose command would go by that name is
/// refused: each would be held off by the other's last run, and a
/// producer's news would be told of the collection. A source that runs
/// no command by its name is read, and so is a podman source whose
/// second prune alone holds the word.
#[test]
fn a_command_named_as_the_stores_collection_is_refused() {
    let refused = "source garbage: the Nix store's collection goes by that name, so give this \
                   source another";
    let producer = with(USER, r#""gc": {"#, r#""garbage": {"#);
    assert_eq!(
        Config::parse(&producer).unwrap_err(),
        refused,
        "a producer named as the store's collection was read"
    );
    let podman = with(USER, r#""podman": {"#, r#""garbage": {"#);
    assert_eq!(
        Config::parse(&podman).unwrap_err(),
        refused,
        "a podman source named as the store's collection was read"
    );
    let cache = with(USER, r#""npm": {"#, r#""garbage": {"#);
    let cache = Config::parse(&cache).unwrap();
    assert!(
        !cache.names_command("garbage"),
        "a cache named garbage was read as a command"
    );
    let second = with(USER, r#""podman": {"#, r#""garbage:used": {"#);
    let second = Config::parse(&second).unwrap();
    assert!(
        second.names_command("garbage:used") && second.names_command("garbage:used:unused"),
        "a podman source whose name only begins with garbage wasn't read"
    );
}

#[test]
fn a_user_config_is_read() {
    let config = Config::parse(USER).unwrap();
    assert_eq!(config.scope, Scope::User);
    assert_eq!(config.bands.filling, Size::Percent(15.0));
    assert_eq!(
        (config.notify, config.status_file),
        (true, true),
        "notify and status_file"
    );
    assert_eq!(
        config.sources["trees"],
        Source::Cargo {
            roots: vec![PathBuf::from("/home/u/trees")],
            depth: Some(3),
            budget: None,
        }
    );
    assert_eq!(
        config.sources["go-build"],
        Source::Cache {
            path: PathBuf::from("/home/u/.cache/go-build"),
            from: Band::NearlyFull,
            protocol: Some(CacheProtocol::GoBuild),
            rank: 1,
        }
    );
    assert_eq!(
        config.sources["npm"],
        Source::Cache {
            path: PathBuf::from("/home/u/.npm/_cacache"),
            from: Band::NearlyFull,
            protocol: None,
            rank: 50,
        }
    );
    match &config.sources["gc"] {
        Source::Producer {
            every,
            timeout,
            path,
            ..
        } => {
            assert_eq!(path, &PathBuf::from("/home/u/src"));
            assert_eq!(*every, Some(Span(Duration::from_hours(6))));
            assert_eq!(*timeout, Span(Duration::from_secs(300)));
        }
        other => panic!("gc read as {other:?}"),
    }
    assert_eq!(
        config.sources["podman"],
        Source::Podman {
            command: PathBuf::from("/bin/podman"),
            path: PathBuf::from("/home/u/.local/share/containers/storage"),
        }
    );
    assert_eq!(
        config.sources["envs"],
        Source::StoreRoots {
            roots: vec![PathBuf::from("/home/u/trees")],
            pattern: r"^(?P<place>.*/\.env)/[^/]+$".to_owned(),
            unused: Span(Duration::from_hours(7 * 24)),
        }
    );
}

#[test]
fn bands_default_to_shares_of_the_filesystem() {
    let config = Config::parse(r#"{"version": 1, "scope": "user", "sources": {}}"#).unwrap();
    assert_eq!(config.bands.filling, Size::Percent(25.0));
    assert_eq!(config.bands.nearly_full, Size::Percent(10.0));
    assert_eq!(config.bands.critically_full, Size::Percent(4.0));
    assert_eq!(config.bands.target, Size::Percent(35.0));
}

#[test]
fn bands_still_read_by_the_words_they_once_had() {
    // Machines' configs outside this repository set the bands by their old
    // keys and name a source's band by its old word, so both still read.
    let config = Config::parse(
        r#"{"version": 1, "scope": "user",
            "bands": {"pressure": "30%", "urgent": "12%", "critical": "5%", "target": "40%"},
            "sources": {
              "brew": {"kind": "producer", "command": ["/bin/brew", "cleanup"],
                       "path": "/home/u/brew", "from": "pressure", "timeout": "10m"},
              "go": {"kind": "cache", "path": "/home/u/go", "from": "urgent"},
              "npm": {"kind": "cache", "path": "/home/u/npm", "from": "critical"}
            }}"#,
    )
    .unwrap();
    assert_eq!(config.bands.filling, Size::Percent(30.0));
    assert_eq!(config.bands.nearly_full, Size::Percent(12.0));
    assert_eq!(config.bands.critically_full, Size::Percent(5.0));
    assert_eq!(config.bands.target, Size::Percent(40.0));
    let from = |name: &str| match &config.sources[name] {
        Source::Producer { from, .. } => *from,
        Source::Cache { from, .. } => Some(*from),
        other => panic!("{name} read as {other:?}"),
    };
    assert_eq!(from("brew"), Some(Band::Filling));
    assert_eq!(from("go"), Some(Band::NearlyFull));
    assert_eq!(from("npm"), Some(Band::CriticallyFull));
}

#[test]
fn pacing_defaults_to_a_rest_past_btrfss_commit_every_two_thousand_files() {
    let config = Config::parse(r#"{"version": 1, "scope": "user", "sources": {}}"#).unwrap();
    assert_eq!(config.pacing.files, 2000);
    assert_eq!(config.pacing.rest, Span(Duration::from_secs(30)));
    let quick = Config::parse(
        r#"{"version": 1, "scope": "user", "pacing": {"rest": "1s"}, "sources": {}}"#,
    )
    .unwrap();
    assert_eq!(quick.pacing.rest, Span(Duration::from_secs(1)));
    assert_eq!(quick.pacing.files, 2000);
}

#[test]
fn pacing_refuses_a_batch_of_no_files() {
    let refused =
        Config::parse(r#"{"version": 1, "scope": "user", "pacing": {"files": 0}, "sources": {}}"#);
    assert_eq!(
        refused.unwrap_err(),
        "pacing needs at least one file a batch"
    );
}

#[test]
fn a_temp_source_with_no_path_is_the_accounts_own() {
    let config =
        Config::parse(r#"{"version": 1, "scope": "user", "sources": {"mine": {"kind": "temp"}}}"#)
            .unwrap();
    assert_eq!(
        config.sources["mine"],
        Source::Temp {
            path: disk_guard::config::account_temp()
        }
    );
}

#[test]
fn a_band_may_be_set_in_bytes() {
    let config = Config::parse(&with(
        USER,
        r#""nearly_full": "8%""#,
        r#""nearly_full": 80000000000"#,
    ));
    assert_eq!(
        config.unwrap().bands.nearly_full,
        Size::Bytes(80_000_000_000)
    );
}

#[test]
fn a_system_config_carries_its_own_sections() {
    let config = Config::parse(
        r#"{"version": 1, "scope": "system",
            "garbage": {"keep": "3d", "budget": "10%"},
            "dedupe": {"every": "7d"},
            "freeze": true,
            "boot": "/boot",
            "sources": {"cores": {"kind": "coredumps", "path": "/var/lib/systemd/coredump"}}}"#,
    )
    .unwrap();
    assert_eq!(config.scope, Scope::System);
    let system = config.system.unwrap();
    assert_eq!(system.garbage.budget, Size::Percent(10.0));
    assert_eq!(system.boot, PathBuf::from("/boot"));
    assert_eq!(
        system.dedupe.systemd_run,
        Some(PathBuf::from("/run/current-system/systemd/bin/systemd-run")),
        "NixOS's own unless told"
    );
    let alone = Config::parse(
        r#"{"version": 1, "scope": "system", "boot": "/var/empty",
            "dedupe": {"systemd_run": null}, "sources": {}}"#,
    );
    assert_eq!(
        alone.unwrap().system.unwrap().dedupe.systemd_run,
        None,
        "nothing to confine a run, as on a Mac"
    );
    let relative = Config::parse(
        r#"{"version": 1, "scope": "system", "boot": "/boot",
            "dedupe": {"systemd_run": "bin/systemd-run"}, "sources": {}}"#,
    );
    let refused = relative.unwrap_err();
    assert!(refused.contains("bin/systemd-run"), "{refused}");
    assert_eq!(
        config.nix.profiles,
        Some(PathBuf::from("/nix/var/nix/profiles")),
        "the machine's profiles unless told"
    );
}

#[test]
fn either_daemon_says_where_nix_is_and_which_generations_stay() {
    let user = Config::parse(&with(
        USER,
        r#""notify": true"#,
        r#""notify": true, "nix": {"bin": "/n/bin/nix",
            "profiles": "/home/u/.local/state/nix/profiles", "generations": {"keep": 3}}"#,
    ))
    .unwrap();
    assert_eq!(user.nix.bin, PathBuf::from("/n/bin/nix"));
    assert_eq!(user.nix.store, PathBuf::from("/nix/store"));
    assert_eq!(
        user.nix.profiles,
        Some(PathBuf::from("/home/u/.local/state/nix/profiles"))
    );
    assert_eq!(user.nix.generations.keep, 3);
    assert_eq!(
        user.nix.generations.young,
        Span(Duration::from_hours(7 * 24))
    );
    let bare = Config::parse(USER).unwrap();
    assert_eq!(
        bare.nix.bin,
        PathBuf::from("/run/current-system/sw/bin/nix"),
        "the system's own nix unless told"
    );
    assert_eq!(
        bare.nix.profiles, None,
        "an account's profiles only when told"
    );
    for (field, path) in [
        ("bin", "bin/nix"),
        ("store", "/nix/../store"),
        ("profiles", "p"),
    ] {
        let text = with(
            USER,
            r#""notify": true"#,
            &format!(r#""notify": true, "nix": {{"{field}": "{path}"}}"#),
        );
        let error = Config::parse(&text).unwrap_err();
        assert!(error.contains(path), "{error:?}");
    }
}

// Every realm's ledgers are read from where they're named, so a second
// realm's named relative would be read from wherever the guard was
// started.
#[test]
fn a_realms_ledgers_named_relative_are_refused() {
    let text = with(
        USER,
        r#""sources": {"#,
        r#""sources": { "ws": { "kind": "workspaces", "path": "/home/u/ws",
            "quests": "/home/u/quests",
            "shared": ["/home/u/mycelium/shared", "mycelium/other/shared"] },"#,
    );
    let error = Config::parse(&text).unwrap_err();
    assert!(
        error.contains("mycelium/other/shared is not an absolute path"),
        "{error:?}"
    );
}

#[test]
fn the_folder_calls_are_heard_in_is_read_and_one_not_plain_is_refused() {
    let heard = |folder: &str| {
        let named = format!(r#""notify": true, "calls_heard": "{folder}""#);
        Config::parse(&with(USER, r#""notify": true"#, &named))
    };
    assert_eq!(
        heard("/run/user").unwrap().calls_heard,
        Some(PathBuf::from("/run/user")),
        "the folder the accounts' runtime folders lie in wasn't read"
    );
    assert_eq!(
        Config::parse(USER).unwrap().calls_heard,
        None,
        "a config naming no folder hears calls"
    );
    let error = heard("run/user").expect_err("a folder under nothing was taken");
    assert!(
        error.contains("run/user is not a plain absolute path"),
        "{error:?}"
    );
}

// The machine's guard opens the lock a count reads under as root: one
// spelled under nothing would be opened wherever the guard started.
#[test]
fn a_lock_a_count_reads_under_is_read_and_one_under_nothing_refused() {
    let locked = |path: &str| {
        let account = format!(r#""notify": true, "account": {{ "reads_lock": "{path}" }}"#);
        Config::parse(&with(USER, r#""notify": true"#, &account))
    };
    assert_eq!(
        locked("/run/user/1000/walk.lock")
            .unwrap()
            .account
            .reads_lock,
        Some(PathBuf::from("/run/user/1000/walk.lock")),
        "the lock a count reads under wasn't read"
    );
    assert_eq!(
        Config::parse(USER).unwrap().account.reads_lock,
        None,
        "a config naming no lock reads under one"
    );
    let error = locked("run/walk.lock").expect_err("a lock under nothing was taken");
    assert!(
        error.contains("run/walk.lock is not a plain absolute path"),
        "{error:?}"
    );
}

#[test]
fn refusals_say_why() {
    let refused = [
        (
            with(USER, r#""notify": true"#, r#""notify": true, "loud": true"#),
            "loud",
        ),
        (
            with(USER, r#""kind": "cargo""#, r#""kind": "everything""#),
            "everything",
        ),
        (with(USER, r#""/home/u/src""#, r#""src""#), "absolute"),
        (
            with(
                USER,
                r#""notify": true"#,
                r#""notify": true, "writer_holds": ["velocity-hold/disk-writers"]"#,
            ),
            "velocity-hold/disk-writers is not a plain absolute path",
        ),
        (
            with(
                USER,
                r#""notify": true"#,
                r#""notify": true, "writer_holds": ["/run/user/../hold"]"#,
            ),
            "/run/user/../hold is not a plain absolute path",
        ),
        (
            with(USER, r#""/home/u/src""#, r#""/home/u/../src""#),
            "absolute",
        ),
        (
            with(USER, r#""version": 1"#, r#""version": 2"#),
            "version 2",
        ),
        (with(USER, r"(?P<pid>\\d+)", r"(\\d+)"), "pid group"),
        (
            with(USER, r"(?P<place>.*/", r"(?P<place>.*/("),
            "doesn't compile",
        ),
        (
            with(USER, r#""timeout": "5m""#, r#""timeout": "5 minutes""#),
            "span",
        ),
        (
            with(USER, r#""from": "nearly-full""#, r#""from": "dire""#),
            "dire",
        ),
        (
            with(
                USER,
                r#""status_file": true"#,
                r#""status_file": true, "dedupe": {}"#,
            ),
            "dedupe belongs to the system",
        ),
        (
            with(USER, r#""command": ["/bin/gc", "now"]"#, r#""command": []"#),
            "empty",
        ),
        (
            with(
                USER,
                r#""command": ["/bin/gc", "now"]"#,
                r#""command": ["gc"]"#,
            ),
            "absolute",
        ),
        (
            with(USER, r#""every": "6h", "from": "healthy", "#, ""),
            "neither",
        ),
        (
            with(USER, r#""target": "20%""#, r#""target": "10%""#),
            "target 10% is under filling 15%",
        ),
        (
            with(
                USER,
                r#""critically_full": "3%""#,
                r#""critically_full": "9%""#,
            ),
            "critically_full 9% is over nearly_full 8%",
        ),
        (
            r#"{"version": 1, "scope": "system", "sources": {}}"#.to_string(),
            "needs boot",
        ),
        (
            r#"{"version": 1, "scope": "system", "boot": "/boot",
                "sources": {"src": {"kind": "cargo", "roots": ["/src"]}}}"#
                .to_string(),
            "doesn't own cargo",
        ),
    ];
    for (text, reason) in refused {
        let error = Config::parse(&text).expect_err(&text);
        assert!(error.contains(reason), "{error:?} doesn't say {reason:?}");
    }
}

#[test]
fn a_machine_declares_the_classes_its_disks_account_is_divided_by() {
    let config = Config::parse(
        r#"{"version": 1, "scope": "system", "boot": "/boot",
            "account": {"classes": {
              "work trees": {"roots": ["/home/u/trees", "/home/u/more"], "each": true,
                             "made_by": "the harness", "for": "one for each session's work"},
              "the store": {"roots": ["/nix"]}}},
            "sources": {"cores": {"kind": "coredumps", "path": "/var/lib/systemd/coredump"}}}"#,
    )
    .unwrap();
    let classes = &config.account.classes;
    let names: Vec<&str> = classes.keys().map(String::as_str).collect();
    assert_eq!(names, ["the store", "work trees"]);
    let trees = &classes["work trees"];
    assert_eq!(
        trees.roots,
        [
            PathBuf::from("/home/u/trees"),
            PathBuf::from("/home/u/more")
        ]
    );
    assert!(trees.each, "each folder in its roots is counted apart");
    assert_eq!(trees.made_by, "the harness");
    assert_eq!(trees.what_for, "one for each session's work");
    assert!(
        !classes["the store"].each,
        "a class is one whole unless told"
    );
    assert_eq!(
        config.account.hours,
        Some(disk_guard::hours::Hours::parse("01:30-07:00").unwrap()),
        "counted by night unless told, as the store's files are linked"
    );
    let any = Config::parse(&with_account(r#"{"hours": null}"#)).unwrap();
    assert_eq!(any.account.hours, None, "null is any hour");
    assert!(
        any.account.classes.is_empty(),
        "and no class is none counted"
    );
}

#[test]
fn a_machine_holds_its_disks_account_to_budgets_said_apart_from_its_classes() {
    use disk_guard::units::Size;
    let held = with_account(
        r#"{"classes": {"trees": {"roots": ["/t"], "each": true}, "store": {"roots": ["/nix"]}},
            "budgets": {"shared_between_classes": "10GiB", "uncounted": "5%",
                        "classes": {"trees": "100GiB", "store": "20%", "in no class": "1GiB",
                                    "swap files": "128GiB"},
                        "each": {"trees": "8GiB"}}}"#,
    );
    let budgets = Config::parse(&held).unwrap().account.budgets;
    assert_eq!(budgets.shared_between_classes, Some(Size::Bytes(10 << 30)));
    assert_eq!(budgets.uncounted, Some(Size::Percent(5.0)));
    let classes: Vec<(&str, Size)> = budgets
        .classes
        .iter()
        .map(|(name, most)| (name.as_str(), *most))
        .collect();
    let all = [
        ("in no class", Size::Bytes(1 << 30)),
        ("store", Size::Percent(20.0)),
        ("swap files", Size::Bytes(128 << 30)),
        ("trees", Size::Bytes(100 << 30)),
    ];
    assert_eq!(classes, all, "the count's own rows are held as classes are");
    assert_eq!(budgets.each["trees"], Size::Bytes(8 << 30));
    let none = Config::parse(&with_account(r#"{"classes": {"a": {"roots": ["/a"]}}}"#));
    assert_eq!(
        none.unwrap().account.budgets,
        disk_guard::config::Budgets::default(),
        "with none said, nothing is held to one"
    );
    for (budgets, why) in [
        (
            r#"{"classes": {"caches": "1GiB"}}"#,
            r#"a budget is on "caches", which is no class of the account"#,
        ),
        (
            r#"{"each": {"store": "1GiB"}}"#,
            r#"on each of "store", which is no class of the account that counts each"#,
        ),
        (
            r#"{"each": {"caches": "1GiB"}}"#,
            r#"on each of "caches", which is no class of the account that counts each"#,
        ),
        (
            r#"{"each": {"in no class": "1GiB"}}"#,
            r#"on each of "in no class", which is no class"#,
        ),
        (r#"{"uncounted": "most"}"#, "most"),
        (r#"{"free": "30%"}"#, "unknown field `free`"),
        (r#"{"used": "70%"}"#, "unknown field `used`"),
    ] {
        let account = format!(
            r#"{{"classes": {{"trees": {{"roots": ["/t"], "each": true}},
                             "store": {{"roots": ["/nix"]}}}}, "budgets": {budgets}}}"#
        );
        let refused = Config::parse(&with_account(&account)).expect_err(why);
        assert!(
            refused.contains(why),
            "{budgets} was refused for another reason: {refused}"
        );
    }
}

/// A machine's config whose account section is `account`.
pub(crate) fn with_account(account: &str) -> String {
    format!(
        r#"{{"version": 1, "scope": "system", "boot": "/boot", "account": {account},
             "sources": {{"cores": {{"kind": "coredumps", "path": "/var/lib/systemd/coredump"}}}}}}"#
    )
}

#[test]
fn a_class_whose_root_isnt_a_plain_whole_path_or_that_says_more_is_refused() {
    for (account, why) in [
        (
            r#"{"classes": {"a": {"roots": ["home/u"]}}}"#,
            "a root from nowhere",
        ),
        (
            r#"{"classes": {"a": {"roots": ["/home/../etc"]}}}"#,
            "a root that climbs",
        ),
        (r#"{"classes": {"a": {}}}"#, "a class with no root"),
        (
            r#"{"classes": {"a": {"roots": ["/a"], "budget": 1}}}"#,
            "a key it doesn't read",
        ),
        (r#"{"hours": "sometime"}"#, "hours that aren't"),
        (r#"{"classes": {"": {"roots": ["/a"]}}}"#, "a class unnamed"),
        (
            r#"{"classes": {"  ": {"roots": ["/a"]}}}"#,
            "a class named in spaces alone",
        ),
        (
            r#"{"classes": {"in no class": {"roots": ["/a"]}}}"#,
            "a class named as what lies in none",
        ),
    ] {
        let refused = Config::parse(&with_account(account));
        assert!(refused.is_err(), "{why} was taken: {account}");
    }
    let taken = Config::parse(&with_account(r#"{"classes": {"a": {"roots": ["/a"]}}}"#));
    assert!(taken.is_ok(), "a plain class is taken: {taken:?}");
}

#[test]
fn a_root_two_classes_declare_is_refused_naming_both_and_the_mend() {
    let both = r#"{"classes": {"a": {"roots": ["/x", "/a"]}, "b": {"roots": ["/a/"]}}}"#;
    let refused = Config::parse(&with_account(both)).expect_err("one root in two classes");
    for part in [
        "/a/ is a root of both \"a\" and \"b\"",
        "set the other class to null",
    ] {
        assert!(refused.contains(part), "{part} isn't in: {refused}");
    }
    // One class naming a root twice, or a root within another class's,
    // is one root in one class each.
    let taken = r#"{"classes": {"a": {"roots": ["/a", "/a"]}, "b": {"roots": ["/a/b"]}}}"#;
    let taken = Config::parse(&with_account(taken));
    assert!(taken.is_ok(), "nested roots are two roots: {taken:?}");
}

#[test]
fn a_kind_of_the_stores_holders_that_names_no_link_is_refused_with_the_config() {
    let empty = r#"{"store": {"holders": {"results": {"links": []}}}}"#;
    let refused = Config::parse(&with_account(empty)).expect_err("a kind naming no link");
    assert!(refused.contains("names no link"), "{refused}");
    let sound = r#"{"store": {"holders": {"results": {"links": ["/result$"], "for": "builds"}}}}"#;
    let taken = Config::parse(&with_account(sound)).expect("a sound kind is taken");
    let kind = &taken.account.store.holders["results"];
    assert_eq!(kind.what_for, "builds", "with what it is for: {kind:?}");
}

// On 10 December the account's guard measured what holds its disk at
// 15:19 and 20:20, 7 GB read each time beside the person at the machine.
#[test]
fn what_holds_the_disks_is_measured_by_night_unless_the_config_says_any_hour() {
    let plain = r#"{"version": 1, "scope": "user", "sources": {}}"#;
    // Off the quarter hour, when timers start what reads the disk, and
    // off 01:30, when the night's count and linking begin.
    let night = disk_guard::hours::Hours::parse("01:37-07:00").unwrap();
    assert_eq!(
        Config::parse(plain).unwrap().holders.hours,
        Some(night),
        "by night unless told, a few minutes after the store's files are linked"
    );
    let roots = r#"{"version": 1, "scope": "user", "sources": {},
                    "holders": {"roots": ["/home/u/.cache"]}}"#;
    assert_eq!(
        Config::parse(roots).unwrap().holders.hours,
        Some(night),
        "by night where the config names roots and no hours"
    );
    let any = r#"{"version": 1, "scope": "user", "sources": {}, "holders": {"hours": null}}"#;
    assert_eq!(
        Config::parse(any).unwrap().holders.hours,
        None,
        "null is any hour"
    );
    let late = r#"{"version": 1, "scope": "user", "sources": {},
                   "holders": {"hours": "23:00-06:00"}}"#;
    assert_eq!(
        Config::parse(late).unwrap().holders.hours,
        Some(disk_guard::hours::Hours::parse("23:00-06:00").unwrap()),
        "or the hours it names"
    );
    let wrong = r#"{"version": 1, "scope": "user", "sources": {}, "holders": {"hours": "night"}}"#;
    let refused = Config::parse(wrong).expect_err("hours that aren't HH:MM-HH:MM");
    assert!(refused.contains("HH:MM-HH:MM"), "{refused}");
}
