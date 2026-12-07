//! How the machine rows of the claims folder read, held by tests.

#[cfg(test)]
thread_local! {
    /// How much later than the clock says this thread's asks are taken
    /// to come, as a test asks.
    static LATER: std::cell::Cell<std::time::Duration> =
        const { std::cell::Cell::new(std::time::Duration::ZERO) };
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::time::{Duration, SystemTime};

    use super::super::{Folders, SAID};
    use super::LATER;
    use crate::facts::Machine;
    use crate::store::Store;

    /// A store over folders of its own, and its claims folder.
    fn store() -> (tempfile::TempDir, Folders, PathBuf) {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mesh, claims) = (dir.path().join("mesh"), dir.path().join("claims"));
        let presence = mesh.join("presence");
        fs::create_dir_all(&presence).expect("the presence folder");
        fs::create_dir_all(&claims).expect("the claims");
        // This account's alone to write in, whatever this run's mask.
        for own in [&presence, &mesh, &claims] {
            fs::set_permissions(own, fs::Permissions::from_mode(0o755)).expect("its own");
        }
        let folders = Folders::open(&mesh, &claims).expect("the folders open");
        (dir, folders, claims)
    }

    /// A machine named `name` that says `memory` gibibytes.
    fn machine(name: &str, memory: u64) -> Machine {
        let mut machine = crate::placement::tests::machine(name, "linux", 32, &[]);
        machine.memory = Some(memory << 30);
        machine
    }

    /// Where the row of `name` lies in `claims`.
    fn row(claims: &Path, name: &str) -> PathBuf {
        claims.join(format!("{name}{SAID}"))
    }

    /// Writes `machine` at `path` in place, as a session's hand may:
    /// whatever file stands there stays the file it was.
    fn write_in_place(path: &Path, machine: &Machine) {
        fs::write(path, serde_json::to_vec(machine).expect("JSON")).expect("written in place");
    }

    /// Has the file or folder at `path` say it was last written an hour
    /// ago, so the next write there moves its times whatever tick of the
    /// clock it lands in.
    fn aged(path: &Path) {
        fs::File::open(path)
            .and_then(|file| file.set_modified(SystemTime::now() - Duration::from_secs(3600)))
            .expect("its time set back");
    }

    /// Has this thread's asks come ten seconds later than the clock
    /// says, so nothing written before now reads as just written.
    fn settled() {
        LATER.set(Duration::from_secs(10));
    }

    /// The names of the machines `store` says, in its order.
    fn names(store: &Folders) -> Vec<String> {
        let machines = store.machines();
        machines.into_iter().map(|machine| machine.name).collect()
    }

    /// The gibibytes `store` says the machine `name` has, if it says one.
    fn memory(store: &Folders, name: &str) -> Option<u64> {
        let machines = store.machines();
        let one = machines.into_iter().find(|machine| machine.name == name)?;
        one.memory.map(|bytes| bytes >> 30)
    }

    #[test]
    fn rows_read_in_the_order_of_their_machines_names() {
        let (_dir, store, claims) = store();
        // A session may write a row under any name.
        write_in_place(&row(&claims, "a"), &machine("wren", 64));
        write_in_place(&row(&claims, "z"), &machine("kestrel", 64));
        store.put_machine(&machine("osprey", 64)).expect("kept");
        settled();
        for _ in 0..3 {
            assert_eq!(names(&store), ["kestrel", "osprey", "wren"]);
        }
    }

    #[test]
    fn a_row_made_or_taken_away_is_read_so_at_the_next_ask() {
        let (_dir, store, claims) = store();
        write_in_place(&row(&claims, "tern"), &machine("tern", 64));
        aged(&claims);
        settled();
        assert_eq!(names(&store), ["tern"]);
        write_in_place(&row(&claims, "wren"), &machine("wren", 64));
        assert_eq!(names(&store), ["tern", "wren"], "one made since");
        aged(&claims);
        assert_eq!(names(&store), ["tern", "wren"]);
        fs::remove_file(row(&claims, "tern")).expect("taken away");
        assert_eq!(names(&store), ["wren"], "one taken away since");
        fs::remove_file(row(&claims, "wren")).expect("taken away");
        assert_eq!(names(&store), [""; 0], "and the last");
    }

    #[test]
    fn a_row_written_in_place_reads_as_it_now_says() {
        let (_dir, store, claims) = store();
        let tern = row(&claims, "tern");
        write_in_place(&tern, &machine("tern", 64));
        aged(&tern);
        settled();
        assert_eq!(memory(&store, "tern"), Some(64));
        // As long as what it was, and the same file under the same name.
        write_in_place(&tern, &machine("tern", 32));
        assert_eq!(memory(&store, "tern"), Some(32), "what it says now");
        assert_eq!(memory(&store, "tern"), Some(32), "and at the ask after");
    }

    #[test]
    fn a_row_put_reads_as_it_was_put() {
        let (_dir, store, _claims) = store();
        store.put_machine(&machine("tern", 64)).expect("kept");
        settled();
        assert_eq!(memory(&store, "tern"), Some(64));
        store.put_machine(&machine("tern", 32)).expect("kept");
        assert_eq!(memory(&store, "tern"), Some(32), "what its link put since");
    }

    // A row's name may be a link, which a read follows, so it reads as
    // the file it reaches says, whatever is said of the link itself.
    #[test]
    fn a_row_that_is_a_link_reads_as_the_file_it_reaches_now_says() {
        let (dir, store, claims) = store();
        let (reached, other) = (dir.path().join("reached"), dir.path().join("other"));
        write_in_place(&reached, &machine("tern", 64));
        write_in_place(&other, &machine("osprey", 64));
        std::os::unix::fs::symlink(&reached, row(&claims, "tern")).expect("a link");
        aged(&reached);
        settled();
        assert_eq!(memory(&store, "tern"), Some(64), "through the link");
        write_in_place(&reached, &machine("tern", 32));
        assert_eq!(memory(&store, "tern"), Some(32), "the link as it was");
        fs::remove_file(row(&claims, "tern")).expect("the link taken away");
        std::os::unix::fs::symlink(&other, row(&claims, "tern")).expect("a link");
        assert_eq!(names(&store), ["osprey"], "and where it now leads");
    }

    #[test]
    fn a_row_that_does_not_parse_is_no_machine_until_it_does() {
        let (_dir, store, claims) = store();
        let tern = row(&claims, "tern");
        fs::write(&tern, "{\"name\": \"tern\"").expect("half a row");
        aged(&tern);
        settled();
        assert_eq!(names(&store), [""; 0]);
        assert_eq!(names(&store), [""; 0], "nor at the ask after");
        write_in_place(&tern, &machine("tern", 64));
        assert_eq!(names(&store), ["tern"], "written whole since");
    }

    #[test]
    fn a_row_that_is_no_plain_file_is_no_machine_until_it_is_one() {
        let (_dir, store, claims) = store();
        fs::create_dir(row(&claims, "tern")).expect("a folder");
        write_in_place(&row(&claims, "wren"), &machine("wren", 64));
        settled();
        assert_eq!(names(&store), ["wren"]);
        assert_eq!(names(&store), ["wren"], "nor at the ask after");
        fs::remove_dir(row(&claims, "tern")).expect("taken away");
        write_in_place(&row(&claims, "tern"), &machine("tern", 64));
        assert_eq!(names(&store), ["tern", "wren"], "a plain file since");
    }

    #[test]
    fn only_a_name_that_ends_as_a_row_does_is_read_as_one() {
        let (_dir, store, claims) = store();
        write_in_place(&row(&claims, "tern"), &machine("tern", 64));
        write_in_place(&claims.join("wren.lock"), &machine("wren", 64));
        write_in_place(
            &claims.join(format!("osprey{SAID}.tmp")),
            &machine("osprey", 64),
        );
        settled();
        assert_eq!(names(&store), ["tern"]);
    }

    #[test]
    fn a_claims_folder_out_of_reach_says_no_machine_and_back_says_its_rows() {
        let (dir, store, claims) = store();
        write_in_place(&row(&claims, "tern"), &machine("tern", 64));
        settled();
        assert_eq!(names(&store), ["tern"]);
        let aside = dir.path().join("aside");
        fs::rename(&claims, &aside).expect("moved aside");
        assert_eq!(names(&store), [""; 0], "none while it is away");
        fs::rename(&aside, &claims).expect("moved back");
        assert_eq!(names(&store), ["tern"], "and its rows once back");
    }

    // The node's word that a machine left is laid on what an ask
    // answers, never on what is held of its row.
    #[test]
    fn a_mark_let_go_is_gone_from_a_row_nothing_wrote_since() {
        let (_dir, store, claims) = store();
        let tern = machine("tern", 64);
        write_in_place(&row(&claims, "tern"), &tern);
        aged(&row(&claims, "tern"));
        settled();
        assert_eq!(store.machines(), std::slice::from_ref(&tern));
        let at: jiff::Timestamp = "2026-10-29T06:00:00Z".parse().expect("a time");
        store.mark_left("tern", at);
        let left = store.machines();
        let leaves = |machine: &Machine| machine.declared.as_ref()?.leaves_at;
        assert_eq!(left.first().and_then(leaves), Some(at), "marked as left");
        store.forget_left("tern");
        assert_eq!(store.machines(), [tern], "as its row says once let go");
    }

    /// How often `store` and its clones listed the claims folder and
    /// opened a row there.
    fn cost(store: &Folders) -> (u64, u64) {
        (store.rows_listed(), store.rows_opened())
    }

    #[test]
    fn a_hundred_asks_list_the_folder_once_and_open_each_row_once() {
        let (_dir, store, claims) = store();
        for name in ["kestrel", "osprey", "tern"] {
            store.put_machine(&machine(name, 64)).expect("kept");
        }
        // What isn't a row is never opened.
        write_in_place(&claims.join("wren.lock"), &machine("wren", 64));
        settled();
        for _ in 0..100 {
            assert_eq!(names(&store), ["kestrel", "osprey", "tern"]);
        }
        assert_eq!(cost(&store), (1, 3));
    }

    #[test]
    fn a_row_put_is_opened_once_more_and_no_other_row_is() {
        let (_dir, store, claims) = store();
        for name in ["kestrel", "osprey", "tern"] {
            store.put_machine(&machine(name, 64)).expect("kept");
        }
        aged(&claims);
        settled();
        assert_eq!(memory(&store, "tern"), Some(64));
        store.put_machine(&machine("tern", 32)).expect("kept");
        for _ in 0..100 {
            assert_eq!(memory(&store, "tern"), Some(32));
        }
        assert_eq!(
            cost(&store),
            (2, 4),
            "the folder listed anew, one row opened"
        );
    }

    #[test]
    fn a_row_written_in_place_is_opened_once_more_and_no_other_row_is() {
        let (_dir, store, claims) = store();
        for name in ["kestrel", "osprey", "tern"] {
            write_in_place(&row(&claims, name), &machine(name, 64));
            aged(&row(&claims, name));
        }
        settled();
        assert_eq!(memory(&store, "tern"), Some(64));
        write_in_place(&row(&claims, "tern"), &machine("tern", 32));
        for _ in 0..100 {
            assert_eq!(memory(&store, "tern"), Some(32));
        }
        assert_eq!(cost(&store), (1, 4), "no name moved, one row opened");
    }

    // Two writes in one tick of the clock leave a file one stamp, so
    // what was read just after a write may not be what it holds.
    #[test]
    fn a_row_just_written_is_opened_at_each_ask_until_it_has_settled() {
        let (_dir, store, _claims) = store();
        store.put_machine(&machine("tern", 64)).expect("kept");
        for _ in 0..3 {
            assert_eq!(names(&store), ["tern"]);
        }
        assert_eq!(store.rows_opened(), 3, "at each ask while just written");
        settled();
        for _ in 0..3 {
            assert_eq!(names(&store), ["tern"]);
        }
        assert_eq!(store.rows_opened(), 4, "and once when it no longer is");
    }

    // A name made in the tick the folder was listed in leaves its stamp
    // as it was, so it is listed once more when that can't be so.
    #[test]
    fn a_folder_just_changed_is_listed_once_more_when_it_has_settled() {
        let (_dir, store, _claims) = store();
        store.put_machine(&machine("tern", 64)).expect("kept");
        for _ in 0..3 {
            assert_eq!(names(&store), ["tern"]);
        }
        assert_eq!(store.rows_listed(), 1, "once while just changed");
        settled();
        for _ in 0..3 {
            assert_eq!(names(&store), ["tern"]);
        }
        assert_eq!(store.rows_listed(), 2, "and once more when it no longer is");
    }

    #[test]
    fn what_does_not_parse_is_kept_so_and_what_cannot_be_read_is_asked_again() {
        let (_dir, store, claims) = store();
        fs::write(row(&claims, "tern"), "{\"name\": \"tern\"").expect("half a row");
        aged(&claims);
        settled();
        for _ in 0..3 {
            assert_eq!(names(&store), [""; 0]);
        }
        assert_eq!(store.rows_opened(), 1, "half a row is read once");
        fs::create_dir(row(&claims, "wren")).expect("a folder");
        let before = store.rows_opened();
        for _ in 0..3 {
            assert_eq!(names(&store), [""; 0]);
        }
        assert_eq!(
            store.rows_opened() - before,
            3,
            "no plain file is tried each time"
        );
    }

    #[test]
    fn a_clone_of_the_store_reads_what_the_store_kept() {
        let (_dir, store, claims) = store();
        write_in_place(&row(&claims, "tern"), &machine("tern", 64));
        aged(&claims);
        settled();
        assert_eq!(names(&store), ["tern"]);
        write_in_place(&row(&claims, "wren"), &machine("wren", 64));
        let clone = store.clone();
        assert_eq!(names(&clone), ["tern", "wren"]);
        assert_eq!(cost(&store), (2, 2), "the clone opened the new row alone");
        assert_eq!(names(&store), ["tern", "wren"]);
        assert_eq!(cost(&store), (2, 2), "and the store none after it");
    }

    impl Folders {
        /// How often this store, or any clone of it, listed the claims
        /// folder for its machine rows.
        fn rows_listed(&self) -> u64 {
            self.counted
                .rows_listed
                .load(std::sync::atomic::Ordering::Relaxed)
        }

        /// How often this store, or any clone of it, opened a machine
        /// row to read it.
        fn rows_opened(&self) -> u64 {
            self.counted
                .rows_opened
                .load(std::sync::atomic::Ordering::Relaxed)
        }
    }
}
