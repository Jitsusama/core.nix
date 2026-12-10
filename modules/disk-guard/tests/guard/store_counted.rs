//! The store's holders read where a night's count of the disks is
//! over, and what `disk-guard account` says of what was kept of them.

#[cfg(target_os = "linux")]
mod by_night {
    use crate::counting_by_night::{NIGHT, counting, declaring, heard_only, hearing, until};
    use crate::counting_held::{pass, tried};
    use crate::counting_kinds::{answering, taken_up_at};
    use crate::daemon::{Home, walks};
    use crate::store_kept::{DUMPED, declares, nix};
    use disk_guard::config::Config;
    use disk_guard::counting::said::under_way;
    use disk_guard::store_kept::{Kept, keep, load};
    use std::fs;
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::sync::atomic::AtomicUsize;

    /// The one root the stand-in `nix-store` lists: the system's.
    const ROOTS: &str = "/run/current-system -> /nix/store/system\n";

    /// Where `home`'s stand-in `nix` lies, and its machine's guard keeps.
    fn places(home: &Home) -> (PathBuf, PathBuf) {
        (home.root.join("stand-in"), home.root.join("state"))
    }

    /// A machine's config that counts `home` at any hour over a
    /// stand-in `nix`, and declares the system a kind of holder.
    fn declaring_the_system(home: &Home) -> Config {
        let (stand_in, _) = places(home);
        fs::create_dir(&stand_in).unwrap();
        let mut config = declaring(home);
        config.nix.bin = nix(&stand_in, DUMPED, ROOTS);
        config.nix.store = "/nix/store".into();
        config.account.store = declares();
        config
    }

    #[test]
    fn the_store_is_read_once_a_nights_count_is_over_and_kept_for_every_account() {
        let before = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs_f64();
        let home = Home::new();
        let (_, state) = places(&home);
        let mut guard = home.guard(declaring_the_system(&home));
        counting(&mut guard, &Arc::new(AtomicUsize::new(0)), false);
        let heard = hearing(&mut guard);
        until(&mut guard, NIGHT, &|| !walks(&home, "store").is_empty());
        let steps: Vec<String> = home
            .journal()
            .into_iter()
            .filter(|line| line["event"] == "walk")
            .filter_map(|line| line["step"].as_str().map(str::to_owned))
            .filter(|step| step == "account" || step == "store")
            .collect();
        assert_eq!(steps, ["account", "store"], "after the count, once");
        let walk = &walks(&home, "store")[0];
        assert_eq!(walk.get("cut_short"), None, "it ran through: {walk}");
        let kept = load(&state).expect("what keeps the store is kept");
        assert_eq!(kept.kinds[0].name, "the system", "{kept:?}");
        assert_eq!((kept.paths, kept.unrooted_paths), (4, 2), "{kept:?}");
        assert!(kept.at >= before, "read at the time it was read: {kept:?}");
        heard_only(&heard, &[]);
    }

    #[test]
    fn a_machine_that_declares_no_kinds_reads_no_store() {
        let home = Home::new();
        let (_, state) = places(&home);
        let mut config = declaring_the_system(&home);
        config.account.store = disk_guard::store_holders::Declared::default();
        let mut guard = home.guard(config);
        counting(&mut guard, &Arc::new(AtomicUsize::new(0)), false);
        until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
        assert_eq!(walks(&home, "store"), [0u8; 0], "no read is journalled");
        assert_eq!(load(&state), None, "and nothing is kept");
    }

    #[test]
    fn a_read_of_the_store_that_fails_is_said_and_keeps_what_the_last_one_kept() {
        let home = Home::new();
        let (stand_in, state) = places(&home);
        let mut guard = home.guard(declaring_the_system(&home));
        counting(&mut guard, &Arc::new(AtomicUsize::new(0)), false);
        let heard = hearing(&mut guard);
        let last = Kept {
            at: 3.0,
            paths: 9,
            ..Kept::default()
        };
        fs::create_dir_all(&state).unwrap();
        keep(&state, &last).unwrap();
        fs::write(stand_in.join("dump-fails"), "error: database is locked\n").unwrap();
        until(&mut guard, NIGHT, &|| !walks(&home, "store").is_empty());
        let walk = &walks(&home, "store")[0];
        assert_eq!(walk["cut_short"], true, "journalled as cut short: {walk}");
        heard_only(
            &heard,
            &[
                "what keeps the store wasn't read, so the account says it as it was last read: \
               nix-store failed: error: database is locked",
            ],
        );
        assert_eq!(load(&state), Some(last), "the last reading stands");
    }

    #[test]
    fn a_count_stood_down_reads_no_store_until_the_night_is_counted() {
        let home = Home::new();
        let mark = home.root.join("hold");
        let mut config = declaring_the_system(&home);
        config.writer_holds = vec![mark.clone()];
        let mut guard = home.guard(config);
        let asked = Arc::new(AtomicUsize::new(0));
        counting(&mut guard, &asked, true);
        until(&mut guard, NIGHT, &|| {
            asked.load(std::sync::atomic::Ordering::Relaxed) == 1
        });
        fs::write(&mark, "").unwrap();
        until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
        assert_eq!(
            walks(&home, "store"),
            [0u8; 0],
            "none with a count cut short"
        );
        fs::remove_file(&mark).unwrap();
        until(&mut guard, NIGHT, &|| !walks(&home, "store").is_empty());
        assert_eq!(walks(&home, "account").len(), 2, "after the count that ran");
    }

    #[test]
    fn a_night_that_waits_on_a_held_disk_reads_the_store_only_as_it_leaves_the_disk() {
        let home = Home::new();
        let config = declaring_the_system(&home);
        let (mut guard, _, asked) = answering(&home, config, |_| Err(under_way()));
        for passes in 1..=13 {
            let read = walks(&home, "store").len();
            assert_eq!(read, 0, "none before pass {passes}, the night not over");
            until(&mut guard, pass(passes), &|| {
                tried(&asked) == passes as usize
            });
            taken_up_at(&mut guard, pass(passes));
        }
        assert_eq!(walks(&home, "store").len(), 1, "once, as the night ends");
    }
}

#[cfg(target_os = "linux")]
mod said {
    use crate::cli::Machine;
    use crate::written::said::account;
    use disk_guard::store_kept::{FILE, Kept, Said};
    use serde_json::Value;

    const GIB: u64 = 1 << 30;

    /// What a machine's guard kept of a store on 9 December 2026: the
    /// system and a quest's results, three results no kind names with
    /// one of them told by its link, and what no root keeps.
    fn kept() -> Kept {
        let said = |name: &str, roots, alone: u64, shared: u64| Said {
            name: name.to_owned(),
            roots,
            alone_bytes: alone * GIB,
            shared_bytes: shared * GIB,
            ..Said::default()
        };
        let system = Said {
            made_by: "a switch".to_owned(),
            what_for: "the system that runs".to_owned(),
            ..said("the system", 2, 40, 6)
        };
        Kept {
            at: 1_796_774_400.0,
            store: "/nix/store".into(),
            paths: 90_000,
            bytes: 100 * GIB,
            kinds: vec![system, said("quests", 12, 20, 6)],
            other_roots: vec![said("/home/u/src/result", 1, 9, 2)],
            more_roots: 2,
            more_alone_bytes: 3 * GIB,
            unrooted_paths: 700,
            unrooted_bytes: 16 * GIB,
            shared_bytes: 6 * GIB,
        }
    }

    /// A machine whose guard kept `kept` of its store, where it kept any.
    fn keeping(kept: Option<&Kept>) -> Machine {
        let machine = Machine::new();
        std::fs::create_dir_all(&machine.env.system_state).unwrap();
        if let Some(kept) = kept {
            let text = serde_json::to_string(kept).unwrap();
            std::fs::write(machine.env.system_state.join(FILE), text).unwrap();
        }
        machine
    }

    /// The account of `machine`'s disk as JSON.
    fn json(machine: &Machine) -> Value {
        let (_, out, _) = machine.run(&format!("account --json {}", machine.root.display()));
        serde_json::from_str(&out).unwrap()
    }

    #[test]
    fn an_account_says_what_keeps_the_store_as_the_machines_guard_last_read_it() {
        let machine = keeping(Some(&kept()));
        let said = account(&machine);
        for words in [
            "The store at /nix/store held 90000 paths, 100.0 GiB unpacked, when the machine's \
             guard last read what keeps it, at 2026-12-09T00:00:00Z. No root kept 700 of them, \
             16.0 GiB, which a collection takes.",
            "KEEPS THE STORE ROOTS ALONE WITH OTHERS MADE BY, AND FOR",
            "the system 2 40.0 GiB 6.0 GiB a switch \u{b7} the system that runs",
            "the system that runs quests 12 20.0 GiB 6.0 GiB /home/u/src/result 1 9.0 GiB \
             2.0 GiB 2 more roots no kind names 2 3.0 GiB more than one kind 6.0 GiB no root \
             16.0 GiB The store's sizes are Nix's own",
            "which holder to look at, not what letting one go would free",
        ] {
            assert!(said.contains(words), "{words:?} isn't in: {said}");
        }
        let answer = json(&machine);
        let store = &answer["store"];
        assert_eq!(store["kinds"][0]["for"], "the system that runs", "{store}");
        assert_eq!(store["unrooted_bytes"], 16 * GIB, "{store}");
        assert_eq!(store["other_roots"][0]["name"], "/home/u/src/result");
    }

    #[test]
    fn an_account_says_nothing_of_a_store_no_guard_read() {
        let machine = keeping(None);
        let said = account(&machine);
        assert!(!said.contains("The store at"), "{said}");
        assert!(!said.contains("KEEPS THE STORE"), "{said}");
        let answer = json(&machine);
        let said = answer.as_object().unwrap().get("store");
        assert_eq!(said, Some(&Value::Null), "said, as null: {answer}");
    }

    #[test]
    fn an_account_gives_no_row_to_more_roots_or_to_many_kinds_where_there_are_none() {
        let lone = Kept {
            more_roots: 0,
            more_alone_bytes: 0,
            shared_bytes: 0,
            ..kept()
        };
        let said = account(&keeping(Some(&lone)));
        assert!(said.contains("KEEPS THE STORE"), "{said}");
        assert!(!said.contains("more roots no kind names"), "{said}");
        assert!(!said.contains("more than one kind"), "{said}");
    }
}
