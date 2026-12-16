//! The store's holders read where a night's count of the disks is
//! over, and what `disk-guard account` says of what was kept of them.

#[cfg(target_os = "linux")]
mod by_night {
    use crate::counting_by_night::{
        NIGHT, begins, counting, declaring, found, heard_only, hearing, still, tick, until,
        until_past, until_sensing,
    };
    use crate::counting_held::{pass, tried};
    use crate::counting_kinds::{answering, taken_up_at};
    use crate::daemon::{Home, on_battery, walks};
    use crate::store_kept::{DUMPED, declares, dumps, nix};
    use disk_guard::accounting::{Counted, kept};
    use disk_guard::config::Config;
    use disk_guard::counting::said::{another_kind, under_way};
    use disk_guard::daemon::Counter;
    use disk_guard::store_kept::{Kept, keep, load};
    use std::fs;
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// What a count answers of a root.
    type Answers = fn(&std::path::Path) -> std::io::Result<Option<Counted>>;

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

    /// A reading an earlier guard kept in `home`'s state, as kept.
    fn kept_earlier(home: &Home) -> Kept {
        let (_, state) = places(home);
        let last = Kept {
            at: 3.0,
            paths: 9,
            ..Kept::default()
        };
        fs::create_dir_all(&state).unwrap();
        keep(&state, &last).unwrap();
        last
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
        assert!(!begins(&mut guard, NIGHT), "and no more this night");
        assert_eq!(walks(&home, "store").len(), 1, "read once");
    }

    #[test]
    fn a_machine_that_declares_no_kinds_reads_no_store_and_drops_what_one_that_did_kept() {
        let home = Home::new();
        let (stand_in, state) = places(&home);
        let mut config = declaring_the_system(&home);
        config.account.store = disk_guard::store_holders::Declared::default();
        kept_earlier(&home);
        let mut guard = home.guard(config);
        counting(&mut guard, &Arc::new(AtomicUsize::new(0)), false);
        let heard = hearing(&mut guard);
        until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
        assert!(!begins(&mut guard, NIGHT), "the night is over");
        assert_eq!(walks(&home, "store"), [0u8; 0], "no read is journalled");
        assert_eq!(dumps(&stand_in), 0, "and Nix is asked nothing");
        let left = load(&state);
        assert_eq!(left, None, "nothing renews it, so it is said no more");
        heard_only(&heard, &[]);
    }

    #[test]
    fn a_read_of_the_store_that_fails_is_said_and_keeps_what_the_last_one_kept() {
        let home = Home::new();
        let (stand_in, state) = places(&home);
        let mut guard = home.guard(declaring_the_system(&home));
        counting(&mut guard, &Arc::new(AtomicUsize::new(0)), false);
        let heard = hearing(&mut guard);
        let last = kept_earlier(&home);
        fs::write(stand_in.join("dump-fails"), "error: database is locked\n").unwrap();
        until(&mut guard, NIGHT, &|| !walks(&home, "store").is_empty());
        let walk = &walks(&home, "store")[0];
        assert_eq!(walk["cut_short"], true, "journalled as cut short: {walk}");
        heard_only(
            &heard,
            &[
                "what keeps the store wasn't read, so the account says it as it was last read: \
               nix-store --dump-db failed: error: database is locked",
            ],
        );
        assert_eq!(load(&state), Some(last), "the last reading stands");
        assert!(!begins(&mut guard, NIGHT), "left until tomorrow's count");
        assert_eq!(walks(&home, "store").len(), 1, "and not read again");
    }

    #[test]
    fn the_counts_record_is_kept_before_the_store_is_read_and_a_hold_stands_the_read_down() {
        let home = Home::new();
        let (stand_in, state) = places(&home);
        let mark = home.root.join("hold");
        let mut config = declaring_the_system(&home);
        config.writer_holds = vec![mark.clone()];
        let mut guard = home.guard(config);
        counting(&mut guard, &Arc::new(AtomicUsize::new(0)), false);
        let heard = hearing(&mut guard);
        // The stand-in's dump would go on for ten minutes.
        fs::write(stand_in.join("dump-waits"), "").unwrap();
        until(&mut guard, NIGHT, &|| dumps(&stand_in) == 1);
        assert_eq!(walks(&home, "account").len(), 1, "the count is journalled");
        assert_eq!(
            kept(&state).len(),
            1,
            "and its record kept, the read not over"
        );
        assert_eq!(walks(&home, "store"), [0u8; 0], "which goes on");

        crate::writers_marks::laid_at(&mark, NIGHT);
        until(&mut guard, NIGHT, &|| !walks(&home, "store").is_empty());
        let walk = &walks(&home, "store")[0];
        assert_eq!(walk["cut_short"], true, "journalled as cut short: {walk}");
        let stood_down = "the read of what keeps the store stands down for a writers' hold, to \
                          read it again once it may";
        heard_only(&heard, &[stood_down]);
        assert_eq!(load(&state), None, "nothing is kept of a read stood down");
        assert!(begins(&mut guard, NIGHT), "it is owed still");
        assert!(begins(&mut guard, NIGHT), "and stays so under the hold");
        assert_eq!(dumps(&stand_in), 1, "where it isn't begun again");
        heard_only(&heard, &[stood_down]);

        fs::remove_file(stand_in.join("dump-waits")).unwrap();
        fs::remove_file(&mark).unwrap();
        until(&mut guard, NIGHT, &|| walks(&home, "store").len() == 2);
        let walk = &walks(&home, "store")[1];
        assert_eq!(walk.get("cut_short"), None, "read again, through: {walk}");
        let read = load(&state).expect("what keeps the store is kept");
        assert_eq!(read.paths, 4, "{read:?}");
        assert_eq!(walks(&home, "account").len(), 1, "with no count again");
        heard_only(&heard, &[stood_down]);
    }

    #[test]
    fn a_read_stood_down_until_the_next_count_is_due_is_left_to_that_count() {
        let home = Home::new();
        let (stand_in, _) = places(&home);
        let mark = home.root.join("hold");
        let mut config = declaring_the_system(&home);
        config.writer_holds = vec![mark.clone()];
        let mut guard = home.guard(config);
        counting(&mut guard, &Arc::new(AtomicUsize::new(0)), false);
        fs::write(stand_in.join("dump-waits"), "").unwrap();
        until(&mut guard, NIGHT, &|| dumps(&stand_in) == 1);
        crate::writers_marks::laid_at(&mark, NIGHT);
        until(&mut guard, NIGHT, &|| !walks(&home, "store").is_empty());
        fs::remove_file(stand_in.join("dump-waits")).unwrap();
        fs::remove_file(&mark).unwrap();
        // The hold ends only once the next night's count is due, whose
        // end reads the store: one read then, not one on each side.
        let next = NIGHT + 20.0 * 3600.0;
        until(&mut guard, next, &|| walks(&home, "store").len() == 2);
        let steps: Vec<(String, bool)> = home
            .journal()
            .into_iter()
            .filter(|line| line["event"] == "walk")
            .filter(|line| line["step"] == "account" || line["step"] == "store")
            .map(|line| {
                let step = line["step"].as_str().unwrap_or_default().to_owned();
                (step, line["cut_short"] == true)
            })
            .collect();
        let said = |step: &str, cut: bool| (step.to_owned(), cut);
        assert_eq!(
            steps,
            [
                said("account", false),
                said("store", true),
                said("account", false),
                said("store", false)
            ]
        );
        assert_eq!(
            dumps(&stand_in),
            2,
            "the one stood down and the next night's"
        );
    }

    // The three days' bound lets a count run on a battery, and the
    // store's read that count owes still waits for the charger: begun
    // on the battery, it would be stood down a step later for no
    // power to spare and its listing thrown away.
    #[test]
    fn a_count_the_bound_let_run_leaves_the_stores_read_to_the_charger() {
        let home = Home::new();
        let (stand_in, _) = places(&home);
        let mut guard = home.guard(declaring_the_system(&home));
        counting(&mut guard, &Arc::new(AtomicUsize::new(0)), false);
        still(&mut guard);
        let heard = hearing(&mut guard);
        // The stand-in's dump would go on for ten minutes.
        fs::write(stand_in.join("dump-waits"), "").unwrap();
        guard.step(&tick(NIGHT, 200), &on_battery(100)).unwrap();
        let bound = NIGHT + 3.0 * 86_400.0;
        let counted = || !walks(&home, "account").is_empty();
        let unmet = || "the count the bound let begin journaled as it ends".to_owned();
        until_sensing(&mut guard, bound, 300, &on_battery(51), &counted, &unmet);
        for step in 2000..2004 {
            guard.step(&tick(bound, step), &on_battery(51)).unwrap();
        }
        heard_only(&heard, &[]);
        assert_eq!(
            dumps(&stand_in),
            0,
            "no listing is asked for on the battery"
        );
        fs::remove_file(stand_in.join("dump-waits")).unwrap();
        let read = || !walks(&home, "store").is_empty();
        let unmet = || "the store's read journaled on the charger".to_owned();
        until_past(&mut guard, bound, 3000, &read, &unmet);
        assert_eq!(dumps(&stand_in), 1, "and one on the charger");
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
        until(&mut guard, NIGHT, &|| asked.load(Ordering::Relaxed) == 1);
        crate::writers_marks::laid_at(&mark, NIGHT);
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

    #[test]
    fn a_night_that_counted_no_disk_is_over_all_the_same_and_reads_the_store() {
        // Every disk of another kind than a count reads, and then a
        // count that failed: neither is tried again before tomorrow.
        let other: Answers = |root| Err(another_kind(root));
        let failed: Answers = |_| Err(std::io::Error::other("the tree wouldn't read"));
        for (night, by) in [("other", other), ("failed", failed)] {
            let home = Home::new();
            let (_, state) = places(&home);
            let config = declaring_the_system(&home);
            let (mut guard, _, _) = answering(&home, config, by);
            until(&mut guard, NIGHT, &|| !walks(&home, "store").is_empty());
            assert_eq!(kept(&state), [], "{night}: no disk was counted");
            let read = load(&state).expect("what keeps the store is kept");
            assert_eq!(read.paths, 4, "{night}: {read:?}");
            assert!(!begins(&mut guard, NIGHT), "{night}: the night is over");
            assert_eq!(walks(&home, "store").len(), 1, "{night}: read once");
        }
    }

    #[test]
    fn a_count_its_disk_was_moved_under_reads_no_store_until_the_night_is_counted() {
        let home = Home::new();
        let (stand_in, _) = places(&home);
        let mut guard = home.guard(declaring_the_system(&home));
        let asked = AtomicUsize::new(0);
        let counter: Counter = Arc::new(move |root, _, _, _, _| {
            if asked.fetch_add(1, Ordering::Relaxed) == 0 {
                return Err(disk_guard::moving::moved("balance"));
            }
            found(root)
        });
        guard.count_with(counter);
        still(&mut guard);
        until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
        taken_up_at(&mut guard, NIGHT);
        assert_eq!(dumps(&stand_in), 0, "the night goes on, so none is read");
        let after = NIGHT + 300.0;
        until(&mut guard, after, &|| !walks(&home, "store").is_empty());
        assert_eq!(walks(&home, "account").len(), 2, "after the count that ran");
        assert_eq!(dumps(&stand_in), 1, "once");
    }
}

#[cfg(target_os = "linux")]
mod said {
    use crate::cli::Machine;
    use crate::written::said::account;
    use disk_guard::store_holders::{Declaration, Declared, Dump, Root, held};
    use disk_guard::store_kept::{FILE, Kept};
    use serde_json::Value;
    use std::path::Path;

    const GIB: u64 = 1 << 30;

    /// A kind for the links `links`, with who makes it and what for.
    fn kind(links: &str, made_by: &str, what_for: &str) -> Declaration {
        Declaration {
            links: vec![links.to_owned()],
            made_by: made_by.to_owned(),
            what_for: what_for.to_owned(),
            ..Declaration::default()
        }
    }

    /// What a machine's guard kept of a store on 9 December 2026, read
    /// as the guard reads one: the system by two roots and a quest's
    /// results by twelve, a library `shared` between them or not, a
    /// path no root keeps, and `results` results no kind names. The
    /// first two of those share their tools, and the last two, where
    /// there are more than two, are half the size of the others.
    fn kept(results: usize, shared: bool) -> Kept {
        let mut dump = Dump::new(false);
        let mut path = |name: &str, bytes: u64, references: &[&str]| {
            let mut lines = format!("/nix/store/{name}\nff\n{bytes}\n\n{}\n", references.len());
            for reference in references {
                lines.push_str("/nix/store/");
                lines.push_str(reference);
                lines.push('\n');
            }
            dump.take(lines.as_bytes()).unwrap();
        };
        let library: &[&str] = if shared { &["common"] } else { &[] };
        path("system", 60 * GIB, library);
        path("quest", 20 * GIB, library);
        path("common", 6 * GIB, &[]);
        path("tools", 2 * GIB, &[]);
        path("left", 16 * GIB, &[]);
        let root = |link: String, name: &str| Root {
            link,
            path: format!("/nix/store/{name}"),
        };
        let mut roots = vec![
            root("/run/current-system".to_owned(), "system"),
            root("/run/booted-system".to_owned(), "system"),
        ];
        roots.extend((0..12).map(|at| root(format!("/home/u/scratch/q{at}/result"), "quest")));
        for at in 0..results {
            let name = format!("result-{at:02}");
            let tools: &[&str] = if at < 2 { &["tools"] } else { &[] };
            let bytes = match at {
                0 => 9 * GIB,
                _ if at + 2 >= results && results > 2 => GIB / 2,
                _ => GIB,
            };
            path(&name, bytes, tools);
            roots.push(root(format!("/home/u/src/{at:02}/result"), &name));
        }
        let store = dump.end().unwrap();
        let system = kind(
            "^/run/(current|booted)-system$",
            "a switch",
            "the system that runs",
        );
        let declared = Declared {
            holders: [
                ("the system".to_owned(), system),
                ("quests".to_owned(), kind("^/home/u/scratch/", "", "")),
            ]
            .into(),
        };
        let held = held(&store, &roots, &declared.kinds(), &|| false).expect("never stood down");
        Kept::of(&held, &declared, Path::new("/nix/store"), 1_796_774_400.0)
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
        let machine = keeping(Some(&kept(42, true)));
        let said = account(&machine);
        for words in [
            "The store at /nix/store held 47 paths, 153.0 GiB unpacked, when the machine's \
             guard last read what keeps it, at 2026-12-09T00:00:00Z. No root kept 1 of them, \
             16.0 GiB, which a collection takes.",
            "KEEPS THE STORE ROOTS ALONE WITH OTHERS MADE BY, AND FOR",
            "the system 2 60.0 GiB 6.0 GiB a switch \u{b7} the system that runs",
            "the system that runs other roots 42 51.0 GiB 0 B quests 12 20.0 GiB 6.0 GiB more \
             than one kind 6.0 GiB no root 16.0 GiB Of the other roots, each owner as its \
             links' paths alone tell it: the quest one names, else the tree it lies under, \
             else its folder. Alone is what no kind and no other owner keeps, and an owner \
             has ended where this account's quests say they are over, a tree only where \
             no session holds it, which isn't to say nobody works there: OWNER OF OTHER \
             ROOTS BY ITS ROOTS ALONE WITH OTHERS ENDED \
             /home/u/src/00 folder 1 9.0 GiB 2.0 GiB not said /home/u/src/01 folder 1 \
             1.0 GiB 2.0 GiB not said",
            "/home/u/src/41 folder 1 512.0 MiB 0 B not said Of the other roots, those that \
             keep most alone, each by its link, with what no other root at all keeps and \
             what another root keeps too: OTHER ROOT ALONE WITH ANOTHER ROOT \
             /home/u/src/00/result 9.0 GiB 2.0 GiB /home/u/src/01/result 1.0 GiB 2.0 GiB \
             /home/u/src/02/result 1.0 GiB 0 B",
            "/home/u/src/39/result 1.0 GiB 0 B 2 more such roots 1.0 GiB The store's sizes \
             are Nix's own",
            "which kind to look at, not what letting one go would free",
        ] {
            assert!(said.contains(words), "{words:?} isn't in: {said}");
        }
        let answer = json(&machine);
        let store = &answer["store"];
        assert_eq!(store["kinds"][0]["for"], "the system that runs", "{store}");
        assert_eq!(store["unrooted_bytes"], 16 * GIB, "{store}");
        assert_eq!(store["other_roots"][0]["name"], "/home/u/src/00/result");
        assert_eq!(store["more_roots"], 2, "{store}");
        assert_eq!(
            store["owners"].as_array().map(Vec::len),
            Some(42),
            "{store}"
        );
        assert_eq!(store.get("keeps_outputs"), None, "said only where so");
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
        let said = account(&keeping(Some(&kept(3, false))));
        assert!(said.contains("KEEPS THE STORE"), "{said}");
        let each = "Of the other roots, each by its link, with what no other root at all keeps";
        assert!(said.contains(each), "{said}");
        assert!(!said.contains("more such roots"), "{said}");
        assert!(!said.contains("more than one kind"), "{said}");
        // And no table of roots where every root is a kind's.
        let said = account(&keeping(Some(&kept(0, true))));
        assert!(said.contains("more than one kind 6.0 GiB"), "{said}");
        assert!(!said.contains("OTHER ROOT"), "{said}");
        assert!(!said.contains("OWNER OF OTHER ROOTS"), "{said}");
        assert!(!said.contains("Of the other roots"), "{said}");
    }

    #[test]
    fn an_account_says_what_no_root_keeps_as_the_most_where_nix_keeps_outputs() {
        let read = Kept {
            keeps_outputs: true,
            ..kept(3, true)
        };
        let machine = keeping(Some(&read));
        let said = account(&machine);
        let most = "No root kept 1 of them, 16.0 GiB: the most a collection takes, since this \
                    machine keeps what a kept derivation built, and Nix's listing names one \
                    derivation a path where more may build it.";
        assert!(said.contains(most), "{said}");
        assert!(!said.contains("which a collection takes"), "{said}");
        assert_eq!(json(&machine)["store"]["keeps_outputs"], true);
    }
}
