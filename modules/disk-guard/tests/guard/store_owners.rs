//! Who owns each root no kind names, by its link's shape: the owners,
//! what each keeps with all its roots, and what is kept of them.

use disk_guard::store_holders::{
    self, Declared, Dump, Held, Holder, Kind, Owner, Root, Shape, Store, owner,
};
use disk_guard::store_kept::{Kept, LISTED, Owned};
use regex_lite::Regex;
use std::fmt::Write as _;
use std::path::Path;

/// A store of the paths given, each as its name, its size and what it
/// refers to, read as Nix would dump it.
fn store(paths: &[(&str, u64, &[&str])]) -> Store {
    let mut dump = Dump::new(false);
    for (name, size, references) in paths {
        let mut lines = format!("/nix/store/{name}\nff\n{size}\n\n{}\n", references.len());
        for reference in *references {
            writeln!(lines, "/nix/store/{reference}").unwrap();
        }
        dump.take(lines.as_bytes()).unwrap();
    }
    dump.end().unwrap()
}

/// A root at `link` keeping the path named `name`.
fn root(link: &str, name: &str) -> Root {
    Root {
        link: link.to_owned(),
        path: format!("/nix/store/{name}"),
    }
}

/// What keeps `store`, with nothing standing its sums down.
fn held(store: &Store, roots: &[Root], kinds: &[Kind]) -> Held {
    store_holders::held(store, roots, kinds, &|| false).expect("nothing stood it down")
}

/// An owner's shape, its name, its roots, and what they keep alone
/// and with another.
fn said(owners: &[Owner]) -> Vec<(Shape, &str, usize, u64, u64)> {
    fn said(owner: &Owner) -> (Shape, &str, usize, u64, u64) {
        let Holder {
            name,
            roots,
            alone,
            shared,
        } = &owner.held;
        (owner.shape, &**name, *roots, *alone, *shared)
    }
    owners.iter().map(said).collect()
}

#[test]
fn a_roots_owner_is_the_quest_its_link_names_else_its_tree_else_its_folder() {
    let quest = |id: &str| (Shape::Quest, id.to_owned());
    let tree = |folder: &str| (Shape::Tree, folder.to_owned());
    let folder = |folder: &str| (Shape::Folder, folder.to_owned());
    let workspaces = "/home/u/.cache/pi/harness/quest-workspace";
    let cases = [
        (
            format!("{workspaces}/QEST-20261115-S99IA2/ten/roots/main.bundle"),
            quest("S99IA2"),
        ),
        // A quest's short id names it only straight under the
        // workspaces' folder: six capitals elsewhere are any folder's.
        // Either way it is the one owner, said by its id's end.
        (format!("{workspaces}/S99IA2/roots/built"), quest("S99IA2")),
        // Any other folder there is a folder's, shorter than an id,
        // as long as one or longer.
        (
            format!("{workspaces}/tmp/result"),
            folder("/home/u/.cache/pi/harness"),
        ),
        (
            format!("{workspaces}/abcdef/result"),
            folder("/home/u/.cache/pi/harness"),
        ),
        (
            format!("{workspaces}/scratch/result"),
            folder("/home/u/.cache/pi/harness"),
        ),
        (
            "/home/u/src/README/result".to_owned(),
            folder("/home/u/src/README"),
        ),
        // A quest's tree is the quest's.
        (
            format!("{workspaces}/QEST-20261025-16V6F4/trees/core/result"),
            quest("16V6F4"),
        ),
        (
            "/home/u/roots/QEST-20261025-16V6F4".to_owned(),
            quest("16V6F4"),
        ),
        // An id of another shape is a folder's name.
        (
            "/home/u/QEST-2026102-16V6F4/result".to_owned(),
            folder("/home/u/QEST-2026102-16V6F4"),
        ),
        (
            "/home/u/QEST-20261025-16v6f4/result".to_owned(),
            folder("/home/u/QEST-20261025-16v6f4"),
        ),
        (
            "/home/u/work/trees/root/src/scm/delta/.dev/shell-envs/linux".to_owned(),
            tree("/home/u/work/trees/root"),
        ),
        // A tree is named whole however deep it lies: only a folder
        // is cut.
        (
            "/home/u/.local/state/pi/work/trees/core/result".to_owned(),
            tree("/home/u/.local/state/pi/work/trees/core"),
        ),
        // A link straight under the trees' folder lies in no tree.
        (
            "/home/u/work/trees/result".to_owned(),
            folder("/home/u/work/trees"),
        ),
        (
            "/var/lib/update-to-main/evaluated/built-1394".to_owned(),
            folder("/var/lib/update-to-main/evaluated"),
        ),
        // A folder deeper than five parts is cut there.
        (
            "/home/u/.local/state/tec/cache/area/name/sha/0f".to_owned(),
            folder("/home/u/.local/state/tec"),
        ),
        (
            "/home/u/.local/state/nix/profiles/profile-5-link".to_owned(),
            folder("/home/u/.local/state/nix"),
        ),
        ("/result".to_owned(), folder("/")),
    ];
    for (link, owned) in cases {
        assert_eq!(owner(&link), owned, "the owner of {link}");
    }
}

/// Three builds an updater keeps, which share all but a little and
/// the first of which it keeps by two links, a tool a demo keeps, a
/// library both reach, and the system.
fn updaters() -> (Store, Vec<Root>) {
    let store = store(&[
        ("closure", 40, &["libc"]),
        ("built-1", 1, &["closure"]),
        ("built-2", 1, &["closure"]),
        ("built-3", 1, &["closure"]),
        ("tmux", 5, &["libc"]),
        ("libc", 2, &[]),
        ("system", 100, &[]),
        ("system-with-it", 100, &["closure"]),
    ]);
    let roots = vec![
        root("/var/lib/updater/evaluated/built-1", "built-1"),
        root("/var/lib/updater/evaluated/built-2", "built-2"),
        root("/home/u/demo/gcroots/tmux", "tmux"),
        root("/var/lib/updater/evaluated/built-3", "built-3"),
        root("/var/lib/updater/evaluated/built-1-again", "built-1"),
    ];
    (store, roots)
}

#[test]
fn an_owners_roots_are_one_holder_that_keeps_alone_what_they_share_among_themselves() {
    let (store, mut roots) = updaters();
    let held_by = |roots: &[Root]| {
        let system = Kind {
            name: "the system".to_owned(),
            links: vec![Regex::new("^/run/current-system$").unwrap()],
        };
        held(&store, roots, &[system])
    };
    let held = held_by(&roots);
    assert_eq!(
        said(&held.owners),
        [
            (Shape::Folder, "/var/lib/updater/evaluated", 4, 43, 2),
            (Shape::Folder, "/home/u/demo/gcroots", 1, 5, 2),
        ],
        "each owner by all its roots, the one keeping most alone first"
    );
    // Root by root, two of the same four keep a byte each alone, and
    // the two that name one path nothing.
    let lone: Vec<(u64, u64)> = held
        .others
        .iter()
        .map(|root| (root.alone, root.shared))
        .collect();
    assert_eq!(
        lone,
        [(5, 2), (1, 42), (1, 42), (0, 43), (0, 43)],
        "{:?}",
        held.others
    );
    // What a kind keeps too is no owner's alone.
    roots.push(root("/run/current-system", "system-with-it"));
    assert_eq!(
        said(&held_by(&roots).owners),
        [
            (Shape::Folder, "/home/u/demo/gcroots", 1, 5, 2),
            (Shape::Folder, "/var/lib/updater/evaluated", 4, 3, 42),
        ],
        "an owner kept alone what the system keeps too"
    );
}

#[test]
fn every_owner_is_kept_where_only_the_roots_keeping_most_alone_are() {
    let names: Vec<String> = (0..LISTED + 5)
        .map(|at| format!("result-{at:02}"))
        .collect();
    let paths: Vec<(&str, u64, &[&str])> = names.iter().map(|name| (&**name, 7, &[][..])).collect();
    let store = store(&paths);
    let roots: Vec<Root> = names
        .iter()
        .enumerate()
        .map(|(at, name)| root(&format!("/home/u/src/{at:02}/result"), name))
        .collect();
    let held = held(&store, &roots, &[]);
    let kept = Kept::of(&held, &Declared::default(), Path::new("/nix/store"), 9.0);
    assert_eq!(kept.other_roots.len(), LISTED, "{kept:?}");
    assert_eq!(kept.owners.len(), LISTED + 5, "an owner was left out");
    let first = Owned {
        shape: Shape::Folder,
        name: "/home/u/src/00".to_owned(),
        roots: 1,
        alone_bytes: 7,
        shared_bytes: 0,
    };
    assert_eq!(kept.owners[0], first, "{kept:?}");
    // As it is kept, and read again: an owner's shape is a plain word.
    let text = serde_json::to_string(&kept).unwrap();
    assert!(text.contains(r#""shape":"folder""#), "{text}");
    assert_eq!(serde_json::from_str::<Kept>(&text).unwrap(), kept);
    // What an earlier guard kept names no owner.
    let mut earlier: serde_json::Value = serde_json::from_str(&text).unwrap();
    let fields = earlier.as_object_mut().unwrap();
    assert!(fields.remove("owners").is_some(), "none is kept: {text}");
    let earlier: Kept = serde_json::from_value(earlier).expect("an earlier guard's is read");
    assert_eq!(earlier.owners.len(), 0, "{earlier:?}");
}

#[cfg(target_os = "linux")]
pub(crate) mod said {
    use crate::cli::{Machine, write_file};
    use crate::written::said::account;
    use disk_guard::store_holders::Shape;
    use disk_guard::store_kept::{FILE, Kept, Owned};
    use serde_json::{Value, json};
    use std::fmt::Write as _;
    use terminal_kit::layout::Room;

    const GIB: u64 = 1 << 30;

    /// What a machine's guard kept of a store whose roots no kind
    /// names have these owners, each a GiB alone.
    pub(crate) fn kept(owners: &[(Shape, &str)]) -> Kept {
        let owned = |(shape, name): &(Shape, &str)| Owned {
            shape: *shape,
            name: (*name).to_owned(),
            roots: 3,
            alone_bytes: GIB,
            shared_bytes: 0,
        };
        Kept {
            store: "/nix/store".into(),
            owners: owners.iter().map(owned).collect(),
            ..Kept::default()
        }
    }

    /// Writes into `machine`'s folder of quests the README of one with
    /// this `status` that lists these `trees`.
    fn quest(machine: &Machine, id: &str, status: &str, trees: &[&str]) {
        let trees = trees.iter().fold(String::new(), |mut listed, tree| {
            writeln!(listed, "  - path: /home/u/trees/{tree}").unwrap();
            listed
        });
        let readme = format!("---\nstatus: {status}\ntrees:\n{trees}---\n# A quest\n");
        write_file(
            &machine.root.join("quests").join(id).join("README.md"),
            &readme,
        );
    }

    /// Writes `machine`'s account a config whose guard reads quests
    /// from each of these `folders` under its root, a source each,
    /// and the broker's records of its trees, of which there are
    /// none, on a machine whose kernel says when it booted.
    fn reading(machine: &Machine, folders: &[&str]) {
        let plain: Vec<(&str, bool)> = folders.iter().map(|folder| (*folder, false)).collect();
        reading_some_sessions(machine, &plain);
    }

    /// `reading`, each folder's source naming a folder of sessions'
    /// records or not.
    fn reading_some_sessions(machine: &Machine, folders: &[(&str, bool)]) {
        let source = |(nth, (folder, sessions)): (usize, &(&str, bool))| {
            let named = format!(
                r#", "sessions": "{}""#,
                machine.root.join("sessions").display()
            );
            format!(
                r#""source-{nth}": {{ "kind": "workspaces", "path": "{}", "quests": "{}",
                                     "trees": "{}"{} }}"#,
                machine.root.join("workspaces").display(),
                machine.root.join(folder).display(),
                machine.root.join("cut").display(),
                if *sessions { &named } else { "" }
            )
        };
        let stat = "cpu  1 2 3\nbtime 1760000000\n";
        write_file(&machine.env.processes.join("stat"), stat);
        let sources: Vec<String> = folders.iter().enumerate().map(source).collect();
        let config = format!(
            r#"{{ "version": 1, "scope": "user", "sources": {{ {} }} }}"#,
            sources.join(", ")
        );
        write_file(&machine.env.config, &config);
    }

    /// A machine whose guard kept `kept`, in an account whose guard
    /// reads quests: one concluded and one retired, each listing a tree
    /// of its own and both one more, and one at work that lists a tree
    /// of each of them too, so it comes after one that is over and
    /// before the other, and a tree named as the concluded one's begins.
    /// The retired one's folder is its short id, as a quest's is now,
    /// and a file named as one lies beside them, which is no quest.
    pub(crate) fn keeping(kept: &Kept) -> Machine {
        let machine = Machine::new();
        let text = serde_json::to_string(kept).unwrap();
        write_file(&machine.env.system_state.join(FILE), &text);
        reading(&machine, &["quests"]);
        // A quest may list a folder under its tree.
        let over = ["done/src/app", "both-over", "over-first"];
        quest(&machine, "QEST-20261115-AAAAAA", "concluded", &over);
        let going = ["going", "one-over", "over-first", "done-again"];
        quest(&machine, "QEST-20261120-BBBBBB", "active", &going);
        let retired = ["both-over", "one-over"];
        quest(&machine, "DDDDDD", "retired", &retired);
        write_file(&machine.root.join("quests/BACKUP"), "kept by a hand\n");
        machine
    }

    /// What the account's JSON says went unread of the quests.
    pub(crate) fn unread(machine: &Machine) -> Value {
        let (_, out, _) = machine.run(&format!("account --json {}", machine.root.display()));
        let answer: Value = serde_json::from_str(&out).unwrap();
        answer["store"]["quests_unread"].clone()
    }

    /// Whether `sentence` opens with `why` and closes, after a reason,
    /// with a full stop: what a config that won't parse is held to,
    /// whose reason is its parser's.
    fn gives_a_reason(sentence: &Value, why: &str) -> bool {
        let reason = sentence.as_str().and_then(|said| said.strip_prefix(why));
        reason.is_some_and(|reason| reason.len() > 1 && reason.ends_with('.'))
    }

    /// What reading a path through a file, and one that isn't there,
    /// says.
    pub(crate) const NO_FOLDER: &str = "Not a directory (os error 20)";
    pub(crate) const NOT_THERE: &str = "No such file or directory (os error 2)";

    /// The sentence of one quest unread for `why`, and of `many`.
    pub(crate) fn one_unread(why: &str) -> String {
        format!(
            "One of this account's quests couldn't be read, so it isn't said to have \
             ended, nor is any tree: {why}."
        )
    }

    fn many_unread(many: usize, why: &str) -> String {
        format!(
            "{many} of this account's quests couldn't be read, so none of them is said to \
             have ended, nor is any tree: the first, {why}."
        )
    }

    /// A path under `machine`'s root as a sentence says it.
    pub(crate) fn quoted(machine: &Machine, path: &str) -> String {
        format!("\"{}\"", machine.root.join(path).display())
    }

    /// `OWNERS` with whether each has ended where one quest more may
    /// be going and may list any tree: a tree the quests read say is
    /// over may be the unread one's, and one a quest going lists is
    /// going whatever.
    pub(crate) fn with_one_unread() -> Vec<(String, String)> {
        let said = |(by, name, ended): &(Shape, &str, &str)| {
            let ended = match (by, *ended) {
                (Shape::Tree, "yes") => "not said",
                (_, ended) => ended,
            };
            ((*name).to_owned(), ended.to_owned())
        };
        OWNERS.iter().map(said).collect()
    }

    /// The owners a kept store names, with whether each has ended as
    /// the account's quests say.
    pub(crate) const OWNERS: [(Shape, &str, &str); 10] = [
        (Shape::Quest, "AAAAAA", "yes"),
        (Shape::Quest, "DDDDDD", "yes"),
        (Shape::Quest, "BBBBBB", "no"),
        (Shape::Quest, "CCCCCC", "not said"),
        // A tree whose name another's begins is no part of that one.
        (Shape::Tree, "/home/u/trees/done", "yes"),
        (Shape::Tree, "/home/u/trees/both-over", "yes"),
        // A tree a quest at work lists hasn't ended, whoever else did,
        // whether the one at work comes first among them or last.
        (Shape::Tree, "/home/u/trees/one-over", "no"),
        (Shape::Tree, "/home/u/trees/over-first", "no"),
        (Shape::Tree, "/home/u/trees/stray", "not said"),
        (Shape::Folder, "/var/lib/updater/evaluated", "not said"),
    ];

    /// The owners of `OWNERS`, as a kept store names them.
    pub(crate) fn owners() -> Vec<(Shape, &'static str)> {
        OWNERS.iter().map(|owner| (owner.0, owner.1)).collect()
    }

    /// An owner's shape, as the account says it.
    fn shape(shape: Shape) -> &'static str {
        match shape {
            Shape::Quest => "quest",
            Shape::Tree => "tree",
            Shape::Folder => "folder",
        }
    }

    /// Each owner the account's JSON tells, by its name, with whether
    /// it has ended.
    pub(crate) fn told(machine: &Machine) -> Vec<(String, String)> {
        let (_, out, _) = machine.run(&format!("account --json {}", machine.root.display()));
        let answer: Value = serde_json::from_str(&out).unwrap();
        let owners = answer["store"]["owners"].as_array();
        let word = |owner: &Value, field: &str| owner[field].as_str().unwrap_or("").to_owned();
        owners
            .expect("the owners are listed")
            .iter()
            .map(|owner| (word(owner, "name"), word(owner, "ended")))
            .collect()
    }

    #[test]
    fn an_account_says_each_owner_of_other_roots_and_whether_its_quests_say_it_ended() {
        let machine = keeping(&kept(&owners()));
        let said = account(&machine);
        let rows: Vec<String> = OWNERS
            .iter()
            .map(|(by, name, ended)| format!("{name} {} 3 1.0 GiB 0 B {ended}", shape(*by)))
            .collect();
        let table = format!(
            "OWNER OF OTHER ROOTS BY ITS ROOTS ALONE WITH OTHERS ENDED {} The store's sizes",
            rows.join(" ")
        );
        assert!(said.contains(&table), "{table:?} isn't in: {said}");
        let (_, out, _) = machine.run(&format!("account --json {}", machine.root.display()));
        let answer: Value = serde_json::from_str(&out).unwrap();
        let store = &answer["store"];
        let told: Vec<(&str, &str, &str)> = store["owners"]
            .as_array()
            .expect("the owners are listed")
            .iter()
            .map(|owner| {
                let word = |field: &str| owner[field].as_str().unwrap_or("no word");
                (word("shape"), word("name"), word("ended"))
            })
            .collect();
        let owed: Vec<(&str, &str, &str)> = OWNERS
            .iter()
            .map(|(by, name, ended)| (shape(*by), *name, *ended))
            .collect();
        assert_eq!(told, owed, "{store}");
        assert_eq!(store["owners"][0]["roots"], 3, "{store}");
        assert_eq!(store["owners"][0]["alone_bytes"], GIB, "{store}");
        assert_eq!(store["owners"][0]["shared_bytes"], 0, "{store}");
        assert_eq!(store["quests_unread"], Value::Null, "{store}");
        assert_eq!(store["trees_unread"], Value::Null, "{store}");
        assert!(!said.contains("couldn't be"), "{said}");
    }

    #[test]
    fn an_account_whose_guard_reads_no_quests_says_no_owner_has_ended_or_not() {
        let machine = keeping(&kept(&owners()));
        std::fs::remove_file(&machine.env.config).unwrap();
        let said = account(&machine);
        let row = "AAAAAA quest 3 1.0 GiB 0 B not said DDDDDD quest 3 1.0 GiB 0 B not said";
        assert!(said.contains(row), "{row:?} isn't in: {said}");
        assert!(
            !said.contains("0 B yes") && !said.contains("0 B no "),
            "{said}"
        );
        assert!(!said.contains("couldn't be read"), "{said}");
    }

    // A quest still at work whose README was half written dropped out
    // of the quests, and a tree it listed read as ended by the others.
    // Written from its top, such a README keeps its opening fence.
    #[test]
    fn a_quest_whose_readme_wont_read_says_nothing_of_itself_or_of_any_tree_not_going() {
        let unfenced = "status: active\ntrees:\n  - path: /home/u/trees/done\n";
        let cut_short = "---\nstatus: active\ntrees:\n  - path: /home/u/trees/going\n";
        // Each is said with its README and what reading it found.
        let unopened = " opens with no frontmatter";
        let unclosed = " has a frontmatter that never closes";
        let absent = format!(": {NOT_THERE}");
        let torn = [
            (Some(unfenced), unopened),
            (Some(cut_short), unclosed),
            (None, absent.as_str()),
        ];
        for (readme, why) in torn {
            let machine = keeping(&kept(&owners()));
            let torn = machine.root.join("quests/QEST-20261122-CCCCCC");
            match readme {
                Some(readme) => write_file(&torn.join("README.md"), readme),
                None => std::fs::create_dir_all(&torn).unwrap(),
            }
            assert_eq!(told(&machine), with_one_unread(), "with {readme:?}");
            let readme = quoted(&machine, "quests/QEST-20261122-CCCCCC/README.md");
            let one = one_unread(&format!("{readme}{why}"));
            let said = account(&machine);
            assert!(said.contains(&one), "{one:?} isn't in: {said}");
            assert_eq!(unread(&machine), json!([one]), "with {why}");
            // More than one are counted, and the first by its id said.
            write_file(&machine.root.join("quests/CCCCCB/README.md"), unfenced);
            let first = quoted(&machine, "quests/CCCCCB/README.md");
            let two = many_unread(2, &format!("{first}{unopened}"));
            assert_eq!(unread(&machine), json!([two]), "with {why}");
            // The first is neither the first made nor the last, and a
            // quest unread under both spellings is one.
            write_file(&machine.root.join("quests/CCCCCD/README.md"), unfenced);
            let both = machine.root.join("quests/QEST-20261122-CCCCCB/README.md");
            write_file(&both, unfenced);
            let three = many_unread(3, &format!("{first}{unopened}"));
            assert_eq!(unread(&machine), json!([three]), "with {why}");
        }
    }

    // A frontmatter of no lines says nothing of its quest, and what is
    // under it is a body: read as its frontmatter, a rule lower down
    // made the lines above the rule say the quest was over.
    #[test]
    fn a_readme_whose_frontmatter_is_empty_is_unread_and_its_body_says_nothing() {
        let machine = keeping(&kept(&[(Shape::Quest, "AAAAAA")]));
        let readme = quoted(&machine, "quests/AAAAAA/README.md");
        let one = one_unread(&format!("{readme} has a frontmatter of no lines"));
        // The fence that closes it may end the file.
        for body in ["# A quest\n", "status: retired\n---\n", ""] {
            let empty = format!("---\n---\n{body}");
            let empty = if body.is_empty() { "---\n---" } else { &empty };
            write_file(&machine.root.join("quests/AAAAAA/README.md"), empty);
            assert_eq!(told(&machine)[0].1, "not said", "with {body:?} under it");
            assert_eq!(unread(&machine), json!([one]), "with {body:?} under it");
        }
        // Only a fence alone on its line closes it there: a line that
        // goes on is the frontmatter's first.
        let titled = "---\n--- a title\nstatus: retired\n---\n";
        write_file(&machine.root.join("quests/AAAAAA/README.md"), titled);
        assert_eq!(told(&machine)[0].1, "yes", "with a line that opens alike");
    }

    // A quest is one owner under both spellings, so what its folders
    // say together is what one quest's would.
    #[test]
    fn a_quest_whose_folder_is_there_under_both_spellings_is_ended_by_both_or_neither() {
        let machine = keeping(&kept(&[(Shape::Quest, "AAAAAA")]));
        let ended = |machine: &Machine| told(machine)[0].1.clone();
        assert_eq!(ended(&machine), "yes", "with the whole id alone");
        let cut_short = "---\nstatus: concluded\n";
        write_file(&machine.root.join("quests/AAAAAA/README.md"), cut_short);
        assert_eq!(ended(&machine), "not said", "with the short one unread");
        quest(&machine, "AAAAAA", "active", &[]);
        assert_eq!(ended(&machine), "no", "with the short one going");
        quest(&machine, "AAAAAA", "retired", &[]);
        assert_eq!(ended(&machine), "yes", "with both over");
    }

    // With two folders of quests, one that wouldn't list read as
    // holding none, and a tree a going quest in it listed read as
    // ended by the other folder's.
    #[test]
    fn a_folder_of_quests_that_wont_list_ends_no_owner_and_one_not_there_holds_none() {
        let machine = keeping(&kept(&owners()));
        reading(&machine, &["quests", "more"]);
        let owed: Vec<(String, String)> = OWNERS
            .iter()
            .map(|(_, name, ended)| ((*name).to_owned(), (*ended).to_owned()))
            .collect();
        assert_eq!(told(&machine), owed, "with a folder that isn't there");
        assert_eq!(
            unread(&machine),
            Value::Null,
            "a folder not there is unread"
        );
        let more = machine.root.join("more");
        let why = format!(
            "A folder of this account's quests couldn't be listed, so no owner is said to \
             have ended: \"{}\": ",
            more.display()
        );
        // A link to a folder that is gone is there, and what it held
        // may be going.
        std::os::unix::fs::symlink(machine.root.join("gone"), &more).unwrap();
        let gone = format!("{why}{NOT_THERE}.");
        assert_eq!(unread(&machine), json!([gone]), "with a link to nothing");
        std::fs::remove_file(&more).unwrap();
        // A file where the folder should be lists as nothing, for
        // root as for anyone.
        write_file(&more, "no folder\n");
        let unlisted: Vec<(String, String)> = OWNERS
            .iter()
            .map(|(by, name, ended)| {
                let ended = match (by, *ended) {
                    (Shape::Quest | Shape::Tree, "yes") => "not said",
                    (_, ended) => ended,
                };
                ((*name).to_owned(), ended.to_owned())
            })
            .collect();
        assert_eq!(told(&machine), unlisted, "with a folder that won't list");
        let why = format!("{why}{NO_FOLDER}.");
        let said = account(&machine);
        assert!(said.contains(&why), "{why:?} isn't in: {said}");
        assert_eq!(unread(&machine), json!([why]), "with a file for a folder");
        // A folder two sources name is read, and said, once.
        reading(&machine, &["quests", "more", "more"]);
        assert_eq!(unread(&machine), json!([why]), "with two sources naming it");
        // A quest unread in the folder that did list is said after it,
        // each a sentence of its own.
        let torn = "quests/QEST-20261122-CCCCCC/README.md";
        write_file(&machine.root.join(torn), "torn\n");
        let torn = quoted(&machine, torn);
        let one = one_unread(&format!("{torn} opens with no frontmatter"));
        assert_eq!(
            unread(&machine),
            json!([why, one]),
            "with a quest unread too"
        );
        let said = account(&machine);
        assert!(said.contains(&why) && said.contains(&one), "{said}");
    }

    // A folder of quests that isn't there held quests where one was
    // made in it, by a session's record that names a quest, of any
    // source that names the folder, or by its guard's note of having
    // listed it: read as a folder never made, it left the others'
    // quests to end every owner. Records of trees say nothing of a
    // quest, and an account with those and none waited on a hand.
    #[test]
    fn a_folder_of_quests_not_there_is_unread_where_a_quest_was_made_in_it() {
        let machine = keeping(&kept(&owners()));
        let lost = format!(
            "A folder of this account's quests couldn't be listed, so no owner is said to \
             have ended: {}: it isn't there, where a quest was made once: mount what holds \
             it, or make it again, empty, where its quests are gone for good.",
            quoted(&machine, "volume/more")
        );
        let adrift = [
            ("quests", false),
            ("volume/more", false),
            ("volume/more", true),
        ];
        reading_some_sessions(&machine, &adrift);
        std::fs::create_dir_all(machine.root.join("cut")).unwrap();
        std::fs::create_dir_all(machine.root.join("sessions")).unwrap();
        assert_eq!(unread(&machine), Value::Null, "with no quest named");
        let on_a_quest = r#"{"quest":"ABC123","process":{"pid":1,"bootToken":"b","startTicks":1}}"#;
        write_file(&machine.root.join("sessions/a.json"), on_a_quest);
        assert_eq!(unread(&machine), json!([lost]), "with a session on one");
        // Whichever source is read last, either's word that a quest
        // was made there stands.
        let recorded_first = [
            ("quests", false),
            ("volume/more", true),
            ("volume/more", false),
        ];
        reading_some_sessions(&machine, &recorded_first);
        assert_eq!(unread(&machine), json!([lost]), "by a source read first");
        reading_some_sessions(&machine, &[("quests", false), ("volume/more", false)]);
        assert_eq!(unread(&machine), Value::Null, "with no source naming them");
        let memory = machine.env.state.join(disk_guard::state::MEMORY);
        let listed = json!({ "version": 1, "quests_listed": [machine.root.join("volume/more")] });
        write_file(&memory, &listed.to_string());
        assert_eq!(unread(&machine), json!([lost]), "by its guard's note of it");
    }

    // A quest whose folder is a link was read through it, and one
    // taken for no quest would leave its tree to the others.
    #[test]
    fn a_quest_whose_folder_is_a_link_is_read_through_it_and_one_to_nothing_is_unread() {
        let machine = keeping(&kept(&[(Shape::Tree, "/home/u/trees/both-over")]));
        assert_eq!(told(&machine)[0].1, "yes", "with every quest over");
        let going = "---\nstatus: active\ntrees:\n  - path: /home/u/trees/both-over\n---\n";
        write_file(&machine.root.join("linked/README.md"), going);
        let quests = machine.root.join("quests");
        std::os::unix::fs::symlink(machine.root.join("linked"), quests.join("EEEEEE")).unwrap();
        assert_eq!(told(&machine)[0].1, "no", "with one going behind a link");
        assert_eq!(unread(&machine), Value::Null, "the linked one was read");
        // A quest whose README lies through a file is a quest still:
        // taken for no quest by what reading it said, it dropped out.
        let through = quests.join("GGGGGG/README.md");
        std::fs::create_dir_all(quests.join("GGGGGG")).unwrap();
        std::os::unix::fs::symlink(quests.join("BACKUP/README.md"), &through).unwrap();
        let readme = quoted(&machine, "quests/GGGGGG/README.md");
        let one = one_unread(&format!("{readme}: {NO_FOLDER}"));
        assert_eq!(
            unread(&machine),
            json!([one]),
            "with a README through a file"
        );
        assert_eq!(told(&machine)[0].1, "no", "one unread ends no tree going");
        std::os::unix::fs::symlink(machine.root.join("gone"), quests.join("FFFFFF")).unwrap();
        let folder = quoted(&machine, "quests/FFFFFF");
        let two = many_unread(2, &format!("{folder}: {NOT_THERE}"));
        assert_eq!(unread(&machine), json!([two]), "with a link to nothing");
    }

    #[test]
    fn a_config_that_wont_read_is_said_with_why_where_an_owner_could_have_ended() {
        let machine = keeping(&kept(&owners()));
        // One that won't parse, and one that won't read: a folder
        // where the file should be, for root as for anyone.
        for a_folder in [false, true] {
            if a_folder {
                std::fs::remove_file(&machine.env.config).unwrap();
                std::fs::create_dir(&machine.env.config).unwrap();
            } else {
                write_file(&machine.env.config, r#"{ "version": 1, "scope": "#);
            }
            let said = account(&machine);
            let why = format!(
                "This account's quests couldn't be read, so no owner is said to have ended \
                 or not: {}: ",
                machine.env.config.display()
            );
            assert!(said.contains(&why), "{why:?} isn't in: {said}");
            let unread = unread(&machine);
            if a_folder {
                let is_one = format!("{why}Is a directory (os error 21).");
                assert_eq!(unread, json!([is_one]), "with a folder for a config");
            } else {
                assert!(
                    gives_a_reason(&unread[0], &why) && unread[1].is_null(),
                    "{unread}"
                );
            }
            assert!(
                told(&machine).iter().all(|(_, ended)| ended == "not said"),
                "an owner was said ended or not by quests nobody read"
            );
        }
        // A store whose owners are folders asks it of the quests all
        // the same: one unread stops any tree's builds clearing.
        let folders = kept(&[(Shape::Folder, "/var/lib/updater/evaluated")]);
        let text = serde_json::to_string(&folders).unwrap();
        write_file(&machine.env.system_state.join(FILE), &text);
        let said = account(&machine);
        assert!(said.contains("OWNER OF OTHER ROOTS"), "{said}");
        assert!(said.contains("quests couldn't be read"), "{said}");
    }

    // In a terminal a long owner's name took the room, and the last
    // column, whether it has ended, was cut to `not…`.
    #[test]
    fn an_owner_with_a_long_name_is_shortened_and_still_says_whether_it_ended() {
        let long = "/home/u/.local/state/pi/agentic/work/trees/a-tree-with-a-long-name-of-its-own";
        let machine = keeping(&kept(&[(Shape::Tree, long), (Shape::Quest, "AAAAAA")]));
        let line = format!("account {}", machine.root.display());
        let (code, out, err) = machine.run_in(&line, Room::Cells(72));
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        let rows: Vec<&str> = out
            .lines()
            .skip_while(|line| !line.starts_with("OWNER OF OTHER ROOTS"))
            .take_while(|line| !line.is_empty())
            .collect();
        assert_eq!(rows.len(), 3, "the labels and two owners: {out}");
        // What an owner is told by gives way first, being the least
        // of what is said of it.
        assert!(
            rows[0].ends_with("ENDED") && !rows[0].contains("BY ITS"),
            "{out}"
        );
        assert!(
            rows[1].starts_with("/home/") && rows[1].contains('\u{2026}'),
            "the name isn't shortened in its middle: {out}"
        );
        assert!(rows[1].ends_with("  0 B  not said"), "{out}");
        assert!(rows[2].ends_with("  0 B  yes"), "{out}");
        for row in &rows {
            assert!(row.chars().count() <= 72, "a row runs past the room: {row}");
        }
    }
}
