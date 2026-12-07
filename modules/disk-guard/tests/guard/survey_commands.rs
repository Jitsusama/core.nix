//! What a survey offers of the commands configured, a producer's and
//! podman's prunes, and why it says it offers one nothing.

use crate::discover::dir;
use crate::survey::{config, find, now, offers_after, real, surveyed_asking};
use disk_guard::clock::Awake;
use disk_guard::plan::Class;
use disk_guard::replaced::Uses;
use disk_guard::sizes::Sizes;
use disk_guard::survey::Action;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

#[test]
fn producers_are_offered_where_they_free_idle_since_they_last_ran() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let trees = dir(&home.join("trees"));
    let config = config(&format!(
        r#""tec": {{ "kind": "producer", "command": ["/bin/tec", "cache", "gc"],
                    "path": "{0}", "every": "6h", "timeout": "5m" }},
           "fresh": {{ "kind": "producer", "command": ["/bin/fresh"],
                      "path": "{0}", "from": "nearly-full", "timeout": "1m" }}"#,
        trees.display()
    ));
    let ran = [("fresh".to_owned(), now() - 100.0)].into();
    let found = offers_after(&config, &[], &|_| false, &ran);
    assert_eq!(found.len(), 2);
    let tec = find(&found, &PathBuf::from(format!("{}#tec", trees.display())));
    assert_eq!(
        tec.candidate.class,
        Class::Producer {
            every: Some(6.0 * 3600.0),
            from: None
        }
    );
    // It never ran.
    crate::assert_exactly(tec.candidate.idle, f64::INFINITY);
    assert_eq!(tec.candidate.size, 0, "what it frees is measured");
    assert_eq!(
        tec.action,
        Action::Run {
            root: trees.clone(),
            source: "tec".to_owned(),
            argv: vec!["/bin/tec".into(), "cache".into(), "gc".into()],
            timeout: Duration::from_secs(300),
        }
    );
    assert_eq!(tec.device, disk_guard::pool::pool(&trees).unwrap());
    let fresh = find(&found, &PathBuf::from(format!("{}#fresh", trees.display())));
    assert!(
        (fresh.candidate.idle - 100.0).abs() < 5.0,
        "{}",
        fresh.candidate.idle
    );
}

/// The storage is named through a link, and the prunes are offered to
/// run where it lives, under the name it was given: a pass refuses to
/// open a link, so they were offered and then failed at every pass.
#[test]
fn podmans_prunes_are_offered_where_its_storage_lies() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let storage = dir(&home.join("containers/storage"));
    let link = home.join("link");
    std::os::unix::fs::symlink(&storage, &link).unwrap();
    let config = config(&format!(
        r#""podman": {{ "kind": "podman", "command": "/bin/podman", "path": "{}" }}"#,
        link.display()
    ));
    let ran = [("podman".to_owned(), now() - 100.0)].into();
    let found = offers_after(&config, &[], &|_| false, &ran);
    assert_eq!(found.len(), 2);
    let named = |suffix: &str| PathBuf::from(format!("{}#{suffix}", link.display()));
    let dangling = find(&found, &named("podman"));
    assert_eq!(dangling.candidate.class, Class::Podman { unused: false });
    assert!(
        (dangling.candidate.idle - 100.0).abs() < 5.0,
        "{}",
        dangling.candidate.idle
    );
    let argv = |args: &[&str]| -> Vec<String> {
        std::iter::once("/bin/podman")
            .chain(args.iter().copied())
            .map(str::to_owned)
            .collect()
    };
    let run = |source: &str, args: &[&str]| Action::Run {
        root: storage.clone(),
        source: source.to_owned(),
        argv: argv(args),
        timeout: Duration::from_secs(300),
    };
    assert_eq!(
        dangling.action,
        run("podman", &["image", "prune", "--force", "--build-cache"])
    );
    let unused = find(&found, &named("podman:unused"));
    assert_eq!(unused.candidate.class, Class::Podman { unused: true });
    // Its last run is remembered apart from the build cache's, so it never ran.
    crate::assert_exactly(unused.candidate.idle, f64::INFINITY);
    assert_eq!(
        unused.action,
        run("podman:unused", &["image", "prune", "--force", "--all"])
    );
}

/// A survey says why it offers a command nothing as it finds the
/// command's folder, each cause told apart and under the name the offer
/// would go by, podman's under both of its prunes': the log's one line
/// is what a person asking why a cleanup hasn't run has to go on, and
/// read from the folder once the survey was done, it named a folder
/// gone and back as a disk unknown. A link to a folder is read through,
/// so the command there is offered like the one in a plain folder.
#[test]
fn a_survey_says_why_it_offers_a_command_nothing() {
    let home = tempfile::tempdir().unwrap();
    let root = real(home.path());
    dir(&root.join("plain"));
    fs::write(root.join("file"), "").unwrap();
    std::os::unix::fs::symlink(root.join("plain"), root.join("link")).unwrap();
    let producer = |name: &str, folder: &str| {
        format!(
            r#""{name}": {{ "kind": "producer", "command": ["/bin/true"],
                          "path": "{}/{folder}", "every": "6h", "timeout": "1m" }}"#,
            root.display()
        )
    };
    let sources = [
        producer("gone", "gone"),
        producer("file", "file"),
        producer("under", "file/under"),
        producer("link", "link"),
        producer("plain", "plain"),
        format!(
            r#""podman": {{ "kind": "podman", "command": "/bin/podman", "path": "{}/none" }}"#,
            root.display()
        ),
    ];
    let none = BTreeMap::new();
    let (found, .., why) = surveyed_asking(
        &config(&sources.join(", ")),
        &[],
        &|_| false,
        &|_| false,
        &none,
        &Uses::default(),
        (now(), Sizes::default(), &Awake::default(), &|| false, None),
    );
    let mut offered: Vec<&str> = found
        .iter()
        .filter_map(|offer| match &offer.action {
            Action::Run { source, .. } => Some(source.as_str()),
            _ => None,
        })
        .collect();
    offered.sort_unstable();
    assert_eq!(offered, ["link", "plain"]);
    let said = |name: &str| why.get(name).map(String::as_str);
    assert_eq!(
        ["gone", "file", "podman", "podman:unused", "link", "plain"].map(said),
        [
            Some("its folder gone"),
            Some("its path not a folder"),
            Some("its folder gone"),
            Some("its folder gone"),
            None,
            None
        ],
        "a survey didn't say why it offered each command nothing: {why:?}"
    );
    let under = said("under").unwrap_or_default();
    assert!(
        under.starts_with("its folder unreadable: ") && under.len() > 23,
        "a folder under a file was said to be offered nothing for {under:?}"
    );
}
