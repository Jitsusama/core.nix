//! How a harness change to the pi hosts' program is judged: which files
//! the program loads, when the version carrying it was installed, and the
//! hosts and conversations that must have started since.

use super::*;

#[test]
fn a_harness_change_to_the_hosts_program_waits_on_them() {
    // The judge itself, not the one beside these tests that never reads the program.
    use super::super::judge;
    let all = |_: &str, _: &str| Some(true);
    let loads = |_: &str| Some(BTreeSet::from(["host/service/program.ts".to_owned()]));
    let program_only = Reaches {
        program: true,
        ..Reaches::default()
    };
    let lack = |_: &str, reaches: Reaches| {
        Some(if reaches == program_only {
            "program"
        } else {
            "misread"
        })
    };
    let at = Some("a1b2c3d");
    let to_program = |_: &str| Some("host/service/program.ts\ndocs/host.md".to_owned());
    assert_eq!(
        judge("harness", at, Some("f00d"), all, to_program, loads, lack),
        Some("program"),
        "installed, but a change to the hosts' program didn't wait on them alone"
    );
    let to_extension = |_: &str| Some("extensions/quest/index.ts".to_owned());
    assert_eq!(
        judge("harness", at, Some("f00d"), all, to_extension, loads, lack),
        None,
        "a change no host's program loads waited on the hosts"
    );
    assert_eq!(
        judge(
            "harness",
            at,
            Some("f00d"),
            all,
            to_extension,
            |_| None,
            lack
        ),
        Some("program"),
        "a program cadence couldn't follow counted as loading nothing, or held a change \
         without waiting on the hosts, which would hold it for good"
    );
    assert_eq!(
        judge("harness", at, Some("f00d"), all, |_| None, loads, lack),
        Some("cadence can't read what it changed"),
        "an unread diff skipped the hosts"
    );
}

#[test]
fn every_host_must_have_started_since_its_program_was_installed() {
    let program = Reaches {
        program: true,
        ..Reaches::default()
    };
    let lack = |hosts: &[Host], at| hosts_lack(Some(hosts), &program, at, |_| Some(true));
    assert_eq!(lack(&[host(None, Some(200))], Some(100)), None);
    assert_eq!(
        lack(&[host(None, Some(200)), host(None, Some(50))], Some(100)),
        Some("a pi host or conversation runs the harness from before it"),
        "a host started before the install counted as running the new program"
    );
    let stopped = Host {
        standing: Standing::Stopped,
        ..host(None, Some(50))
    };
    assert_eq!(
        lack(&[host(None, Some(200)), stopped], Some(100)),
        None,
        "a stopped host, which loads what current names when it starts, held it"
    );
    assert_eq!(
        lack(&[host(None, None)], None),
        Some("cadence can't tell when the harness carrying it was installed"),
        "an unread install was reported as an unread host"
    );
    assert_eq!(
        lack(&[host(None, Some(200))], None),
        Some("cadence can't tell when the harness carrying it was installed"),
        "no install found carrying it, yet the hosts counted as started since"
    );
    assert_eq!(
        lack(&[host(None, None)], Some(100)),
        Some("cadence can't tell when a pi host or conversation started")
    );
    assert_eq!(
        lack(&[], Some(100)),
        None,
        "with no pi host running, a program change waited on one, though the next to start \
         loads the harness installed"
    );
}

#[test]
fn a_program_change_counts_from_the_first_install_seen_carrying_it() {
    let key = "harness #1900";
    let stayed = |_| false;
    let mut first = BTreeMap::new();
    let mut kept = BTreeMap::new();
    assert_eq!(
        first_installed(&first, &mut kept, key, stayed, || Some(100)),
        Some(100)
    );
    first = std::mem::take(&mut kept);
    assert_eq!(
        first_installed(&first, &mut kept, key, stayed, || Some(300)),
        Some(100),
        "a later install moved the time a conversation on an earlier one carrying it is \
         judged by"
    );
    first = std::mem::take(&mut kept);
    assert_eq!(
        first_installed(&first, &mut kept, key, |at| at == 100, || Some(500)),
        Some(500),
        "a step back and forward between two hours kept the first time, so a conversation \
         started on the version lacking it read as running it"
    );
    assert_eq!(
        kept.get(key),
        Some(&500),
        "the time after a step back wasn't kept"
    );
    let mut none = BTreeMap::new();
    assert_eq!(
        first_installed(&BTreeMap::new(), &mut none, key, stayed, || None),
        None
    );
    assert!(none.is_empty(), "an unread install was kept as one");
}

#[test]
fn a_version_lacking_the_change_left_since_is_a_step_back() {
    let carrying = |rev: &str| rev.starts_with("cafe");
    let left = |revs: &[&str]| Some(revs.iter().map(|rev| (*rev).to_owned()).collect());
    assert!(
        stepped_back(left(&["cafe001", "dead002"]), carrying),
        "a version lacking the change, left since, wasn't a step back, so a conversation \
         started on it would read as running the change"
    );
    assert!(
        !stepped_back(left(&["cafe001", "cafe002"]), carrying),
        "a later install carrying it counted as a step back, moving the time kept"
    );
    assert!(
        !stepped_back(left(&[]), carrying),
        "no version left since counted as a step back"
    );
    assert!(
        stepped_back(None, carrying),
        "marks that couldn't be read kept the time"
    );
    assert!(
        stepped_back(left(&["cafe-HEAD"]), |_| true),
        "a mark not named as a commit reached git, where a ref could read as carrying it"
    );
}

#[test]
fn an_hour_that_cant_see_keeps_the_first_install_and_one_seeing_it_lacked_drops_it() {
    let key = "harness #1900";
    let first = BTreeMap::from([(key.to_owned(), 100)]);
    let kept_after = |why: Option<&str>| {
        let mut kept = BTreeMap::new();
        keep_unseen(&first, &mut kept, key, why);
        kept.get(key).copied()
    };
    assert_eq!(
        kept_after(Some("cadence can't find its merge")),
        Some(100),
        "an hour that couldn't read git forgot the first install, so a later one would hold \
         a conversation started on it"
    );
    assert_eq!(
        kept_after(Some("the harness installed doesn't carry it")),
        None,
        "an hour seeing it not carried kept the time, so a step back wouldn't count afresh"
    );
    assert_eq!(
        kept_after(None),
        None,
        "a change that ran kept its time for good"
    );
    let mut kept = BTreeMap::from([(key.to_owned(), 500)]);
    keep_unseen(
        &first,
        &mut kept,
        key,
        Some("a pi host failed and waits on a reset"),
    );
    assert_eq!(
        kept.get(key),
        Some(&500),
        "the hour's own reading was replaced by last hour's"
    );
}

#[test]
fn a_conversation_holds_a_change_to_the_program_unit_or_runtime_it_started_on() {
    let program = Reaches {
        program: true,
        ..Reaches::default()
    };
    let unit = Reaches {
        unit: true,
        ..Reaches::default()
    };
    let patches = Reaches {
        patches: vec!["x.patch".to_owned()],
        ..Reaches::default()
    };
    let hosts = [host(Some("new"), Some(200))];
    let old_talk = [host(Some("old"), Some(50))];
    let lack = |hosts: Option<&[Host]>, talks: Option<&[Host]>, reaches: &Reaches| {
        lacking(hosts, talks, reaches, Some(100), |applied| {
            Some(applied.values().all(|kept| kept == "new"))
        })
    };
    assert_eq!(
        lack(Some(&hosts), Some(&old_talk), &program),
        Some("a pi host or conversation runs the harness from before it"),
        "a conversation started before the install didn't hold its program change"
    );
    assert_eq!(
        lack(Some(&hosts), Some(&old_talk), &unit),
        Some("a pi host or conversation keeps its unit from before it"),
        "a conversation started before the switch, on the unit the hosts' file gives it, \
         didn't hold a change to it"
    );
    assert_eq!(
        lack(Some(&hosts), Some(&old_talk), &patches),
        Some("the pi hosts don't load it yet"),
        "a conversation on a runtime without the patch didn't hold it"
    );
    assert_eq!(
        lack(
            Some(&hosts),
            Some(&[host(Some("new"), Some(150))]),
            &patches
        ),
        None,
        "a conversation on the runtime with the patch held it"
    );
    assert_eq!(
        lack(Some(&hosts), None, &program),
        Some("cadence can't list the pi conversations"),
        "conversations that couldn't be listed counted as none, or as the hosts unlisted"
    );
    assert_eq!(
        lack(Some(&old_talk), None, &program),
        Some("a pi host or conversation runs the harness from before it"),
        "an old host was outranked by conversations that couldn't be listed"
    );
    assert_eq!(
        lack(None, Some(&[]), &program),
        Some("cadence can't list the pi hosts"),
        "hosts that couldn't be listed counted as the conversations alone"
    );
}

#[test]
fn the_program_is_followed_through_the_harness_as_git_holds_it() {
    let (_scratch, repo) = scratch("program");
    let write = |file: &str, text: &str| {
        let at = repo.join(file);
        std::fs::create_dir_all(at.parent().expect("a folder")).expect("a folder made");
        std::fs::write(at, text).expect("written");
    };
    write(
        "scripts/pi-host.ts",
        "import { a } from \"../host/a.ts\";\n",
    );
    write(
        "host/a.ts",
        "export {\n  b,\n} from './b.mjs';\nawait import(\"./c.ts\");\nimport \"./été.ts\";\n",
    );
    write("host/b.mjs", "export const b = 1;\n");
    write("host/été.ts", "import \"./f.ts\";\n");
    write("host/f.ts", "export {};\n");
    write(
        "host/c.ts",
        concat!(
            "new Worker(fileURLToPath(new URL(\"./d.mjs\", import.meta.url)));\n",
            "const SCHEMA = new URL(\n  \"../data/schema.sql\",\n  import.meta.url,\n);\n",
        ),
    );
    write("host/d.mjs", "export {};\n");
    write("data/schema.sql", "create table t (x);\n");
    write("extensions/x/index.ts", "import \"../../host/e.ts\";\n");
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "a program"]);
    let head =
        command("git", &["-C", &repo.to_string_lossy(), "rev-parse", "HEAD"]).expect("the head");
    let path = repo.to_string_lossy();
    assert_eq!(
        program::files(&path, head.trim()),
        Some(BTreeSet::from(
            [
                "scripts/pi-host.ts",
                "host/a.ts",
                "host/b.mjs",
                "host/c.ts",
                "host/d.mjs",
                "host/été.ts",
                "host/f.ts",
                "data/schema.sql",
                "package.json",
                "pnpm-lock.yaml",
            ]
            .map(str::to_owned)
        )),
        "git's grep didn't follow a split import, either quote, a dynamic import, a script \
         run on a thread, a schema read over two lines or a file named past ASCII, or \
         followed an extension's"
    );
    write("host/c.ts", "await import(\"./gone.ts\");\n");
    git(
        &repo,
        &["commit", "-q", "-am", "a program naming what isn't there"],
    );
    let head = command("git", &["-C", &path, "rev-parse", "HEAD"]).expect("the head");
    assert_eq!(
        program::files(&path, head.trim()),
        None,
        "a program naming a file its commit doesn't hold read as loading nothing past it"
    );
    write("scripts/pi-host.ts", "export {};\n");
    git(
        &repo,
        &["commit", "-q", "-am", "a program importing nothing"],
    );
    let head = command("git", &["-C", &path, "rev-parse", "HEAD"]).expect("the head");
    assert_eq!(
        program::files(&path, head.trim()),
        None,
        "a program cadence can't follow read as loading nothing"
    );
}

#[test]
fn the_program_is_followed_from_the_harnesss_folder_in_core() {
    let (_scratch, repo) = scratch("core");
    let write = |file: &str, text: &str| {
        let at = repo.join(file);
        std::fs::create_dir_all(at.parent().expect("a folder")).expect("a folder made");
        std::fs::write(at, text).expect("written");
    };
    write(
        "harness/scripts/pi-host.mjs",
        "import { a } from \"../host/a.ts\";\n",
    );
    write("harness/host/a.ts", "export const a = 1;\n");
    // Core's own scripts, beside the folder, are no part of the program,
    // though one here is named as the program is.
    write("scripts/pi-host.mjs", "import \"../tools/b.ts\";\n");
    write("tools/b.ts", "export {};\n");
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["add", "."]);
    git(
        &repo,
        &["commit", "-q", "-m", "core, the harness a folder of it"],
    );
    let path = repo.to_string_lossy();
    let head = command("git", &["-C", &path, "rev-parse", "HEAD"]).expect("the head");
    let top = format!("{}:harness", head.trim());
    assert_eq!(
        program::files(&path, &top),
        Some(BTreeSet::from(
            [
                "scripts/pi-host.mjs",
                "host/a.ts",
                "package.json",
                "pnpm-lock.yaml",
            ]
            .map(str::to_owned)
        )),
        "the program wasn't followed from the harness's top in core, each file named from \
         there, or a script of core's own was taken for it"
    );
    // A merge's files are matched a line each, as `judge` matches them.
    let (inside, rest) = in_core::apart("harness/docs/a.md\nharness/host/a.ts\ntools/b.ts");
    let loaded = program::files(&path, &top).expect("a program followed");
    assert_eq!(
        inside
            .lines()
            .filter(|file| loaded.contains(*file))
            .collect::<Vec<_>>(),
        ["host/a.ts"],
        "of a core change's files in the harness, named as the merge names them, those the \
         program loads weren't found among what it loads: {inside}"
    );
    assert_eq!(
        rest, "tools/b.ts",
        "core's own file was taken for the harness's"
    );
}
