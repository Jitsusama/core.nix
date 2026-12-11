//! Who owns each root no kind names, by its link's shape: the owners,
//! what each keeps with all its roots, and what is kept of them.

use disk_guard::store_holders::{
    self, Declared, Dump, Held, Holder, Kind, Owner, Root, Shape, Store, gone, owner,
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
            quest("QEST-20261115-S99IA2"),
        ),
        // A quest's short id names it only straight under the
        // workspaces' folder: six capitals elsewhere are any folder's.
        (format!("{workspaces}/S99IA2/roots/built"), quest("S99IA2")),
        (
            "/home/u/src/README/result".to_owned(),
            folder("/home/u/src/README"),
        ),
        // A quest's tree is the quest's.
        (
            format!("{workspaces}/QEST-20261025-16V6F4/trees/core/result"),
            quest("QEST-20261025-16V6F4"),
        ),
        (
            "/home/u/roots/QEST-20261025-16V6F4".to_owned(),
            quest("QEST-20261025-16V6F4"),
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
            "/home/u/world/trees/root/src/scm/delta/.dev/shell-envs/linux".to_owned(),
            tree("/home/u/world/trees/root"),
        ),
        // A link straight under the trees' folder lies in no tree.
        (
            "/home/u/world/trees/result".to_owned(),
            folder("/home/u/world/trees"),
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

/// Three builds an updater keeps, which share all but a little, a
/// tool a demo keeps, a library both reach, and the system.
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
            (Shape::Folder, "/var/lib/updater/evaluated", 3, 43, 2),
            (Shape::Folder, "/home/u/demo/gcroots", 1, 5, 2),
        ],
        "each owner by all its roots, the one keeping most alone first"
    );
    // Root by root, the same three keep a byte each alone.
    let lone: Vec<(u64, u64)> = held
        .others
        .iter()
        .map(|root| (root.alone, root.shared))
        .collect();
    assert_eq!(
        lone,
        [(5, 2), (1, 42), (1, 42), (1, 42)],
        "{:?}",
        held.others
    );
    // What a kind keeps too is no owner's alone.
    roots.push(root("/run/current-system", "system-with-it"));
    assert_eq!(
        said(&held_by(&roots).owners),
        [
            (Shape::Folder, "/home/u/demo/gcroots", 1, 5, 2),
            (Shape::Folder, "/var/lib/updater/evaluated", 3, 3, 42),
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
    // What an earlier guard kept names no owner and no link gone.
    let mut earlier: serde_json::Value = serde_json::from_str(&text).unwrap();
    let fields = earlier.as_object_mut().unwrap();
    assert!(
        fields.remove("owners").is_some() && fields.remove("gone_links").is_some(),
        "neither is kept: {text}"
    );
    let earlier: Kept = serde_json::from_value(earlier).expect("an earlier guard's is read");
    assert_eq!((earlier.owners.len(), earlier.gone_links), (0, 0));
}

#[test]
fn a_link_of_nixs_that_names_a_link_gone_is_counted_and_no_other() {
    let dir = tempfile::tempdir().unwrap();
    let auto = dir.path().join("gcroots/auto");
    std::fs::create_dir_all(&auto).unwrap();
    assert_eq!(gone(&auto), 0, "a folder of no links");
    let result = dir.path().join("result");
    std::os::unix::fs::symlink("/nix/store/shell", &result).unwrap();
    let link = |name: &str, to: &Path| std::os::unix::fs::symlink(to, auto.join(name)).unwrap();
    // A link that is there, whatever it names itself.
    link("0a", &result);
    link("0b", &dir.path().join("gone/result"));
    link("0c", &dir.path().join("result-gone"));
    // Under a file nothing lies.
    std::fs::write(dir.path().join("file"), "").unwrap();
    link("0d", &dir.path().join("file/result"));
    // In a folder shut to this account a link may be there.
    let shut = dir.path().join("shut");
    std::fs::create_dir(&shut).unwrap();
    link("0e", &shut.join("result"));
    let mode = |mode: u32| {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    mode(0o000);
    std::fs::write(auto.join("no-link"), "").unwrap();
    let counted = gone(&auto);
    mode(0o700);
    assert_eq!(counted, 3, "the three whose ends are gone, and no other");
    assert_eq!(gone(&dir.path().join("none")), 0, "no folder of links");
}

#[cfg(target_os = "linux")]
mod said {
    use crate::cli::{Machine, write_file};
    use crate::written::said::account;
    use disk_guard::store_holders::Shape;
    use disk_guard::store_kept::{FILE, Kept, Owned};
    use serde_json::Value;
    use std::fmt::Write as _;

    const GIB: u64 = 1 << 30;

    /// What a machine's guard kept of a store whose roots no kind
    /// names have these owners, each a GiB alone, and 133 links gone.
    fn kept(owners: &[(Shape, &str)]) -> Kept {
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
            gone_links: 133,
            ..Kept::default()
        }
    }

    /// A machine whose guard kept `kept`, in an account whose guard
    /// reads quests: one concluded and one retired, each listing a tree
    /// of its own and both one more, and one at work that lists the
    /// retired one's tree too.
    fn keeping(kept: &Kept) -> Machine {
        let machine = Machine::new();
        let text = serde_json::to_string(kept).unwrap();
        write_file(&machine.env.system_state.join(FILE), &text);
        let quests = machine.root.join("quests");
        let config = format!(
            r#"{{ "version": 1, "scope": "user", "sources": {{ "workspaces": {{
                 "kind": "workspaces", "path": "{}", "quests": "{}" }} }} }}"#,
            machine.root.join("workspaces").display(),
            quests.display()
        );
        write_file(&machine.env.config, &config);
        let quest = |id: &str, status: &str, trees: &[&str]| {
            let trees = trees.iter().fold(String::new(), |mut listed, tree| {
                writeln!(listed, "  - path: /home/u/trees/{tree}").unwrap();
                listed
            });
            let readme = format!("---\nstatus: {status}\ntrees:\n{trees}---\n# A quest\n");
            write_file(&quests.join(id).join("README.md"), &readme);
        };
        // A quest may list a folder under its tree.
        quest(
            "QEST-20261115-AAAAAA",
            "concluded",
            &["done/src/app", "both-over"],
        );
        quest("QEST-20261120-BBBBBB", "active", &["going", "one-over"]);
        quest(
            "QEST-20261121-DDDDDD",
            "retired",
            &["both-over", "one-over"],
        );
        machine
    }

    /// The owners a kept store names, with whether each has ended as
    /// the account's quests say.
    const OWNERS: [(Shape, &str, &str); 9] = [
        (Shape::Quest, "QEST-20261115-AAAAAA", "yes"),
        // A quest named by the end of its id alone.
        (Shape::Quest, "DDDDDD", "yes"),
        (Shape::Quest, "BBBBBB", "no"),
        (Shape::Quest, "QEST-20261001-CCCCCC", "not said"),
        (Shape::Tree, "/home/u/trees/done", "yes"),
        (Shape::Tree, "/home/u/trees/both-over", "yes"),
        // A tree a quest at work lists hasn't ended, whoever else did.
        (Shape::Tree, "/home/u/trees/one-over", "no"),
        (Shape::Tree, "/home/u/trees/stray", "not said"),
        (Shape::Folder, "/var/lib/updater/evaluated", "not said"),
    ];

    #[test]
    fn an_account_says_each_owner_of_other_roots_and_whether_its_quests_say_it_ended() {
        let owners: Vec<(Shape, &str)> = OWNERS.iter().map(|owner| (owner.0, owner.1)).collect();
        let machine = keeping(&kept(&owners));
        let said = account(&machine);
        let shape = |shape: Shape| match shape {
            Shape::Quest => "quest",
            Shape::Tree => "tree",
            Shape::Folder => "folder",
        };
        let rows: Vec<String> = OWNERS
            .iter()
            .map(|(by, name, ended)| format!("{name} {} 3 1.0 GiB 0 B {ended}", shape(*by)))
            .collect();
        let table = format!(
            "OWNER OF OTHER ROOTS BY ITS ROOTS ALONE WITH OTHERS ENDED {} 133 of Nix's links \
             to roots made anywhere name a link that is gone: they keep nothing, and a \
             collection takes them. The store's sizes",
            rows.join(" ")
        );
        assert!(said.contains(&table), "{table:?} isn't in: {said}");
        let (_, out, _) = machine.run(&format!("account --json {}", machine.root.display()));
        let answer: Value = serde_json::from_str(&out).unwrap();
        let store = &answer["store"];
        assert_eq!(store["gone_links"], 133, "{store}");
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
    }

    #[test]
    fn an_account_whose_guard_reads_no_quests_says_no_owner_has_ended_or_not() {
        let owners: Vec<(Shape, &str)> = OWNERS.iter().map(|owner| (owner.0, owner.1)).collect();
        let machine = keeping(&kept(&owners));
        std::fs::remove_file(&machine.env.config).unwrap();
        let said = account(&machine);
        let row = "QEST-20261115-AAAAAA quest 3 1.0 GiB 0 B not said DDDDDD quest 3 1.0 GiB 0 B \
                   not said";
        assert!(said.contains(row), "{row:?} isn't in: {said}");
        assert!(
            !said.contains("0 B yes") && !said.contains("0 B no "),
            "{said}"
        );
    }
}
