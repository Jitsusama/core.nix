//! eero asked what Tab offers, as the kit's script asks it, where a name
//! goes: the kit asks eero for the names it knows, and eero reads them
//! from the record the daemon keeps. Run as the binary over the record
//! the golden pages are drawn from, since the record is found through
//! the environment, which only a process of its own can be given.

use std::fs;
use std::path::Path;
use std::process::Command;

/// The words eero offers after `line`, over the golden record, each
/// without what it means.
fn tabbed(test: &str, line: &str) -> Vec<String> {
    let home = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("eero-tab-{test}"));
    if home.exists() {
        fs::remove_dir_all(&home).expect("a stand-in left by an earlier run can be removed");
    }
    let record = home.join("run/eero");
    fs::create_dir_all(&record).expect("the stand-in's folders can be made");
    fs::copy(
        concat!(env!("CARGO_MANIFEST_DIR"), "/home-network.json"),
        record.join("home-network.json"),
    )
    .expect("the record can be copied in");
    let ran = Command::new(env!("CARGO_BIN_EXE_eero"))
        .args(["__complete", "--"])
        .args(line.split(' '))
        .env_clear()
        .env("HOME", &home)
        .env("XDG_RUNTIME_DIR", home.join("run"))
        .output()
        .expect("eero runs");
    fs::remove_dir_all(&home).expect("the stand-in can be removed");
    assert!(
        ran.status.success(),
        "eero failed asked about {line:?}: {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    let said = String::from_utf8(ran.stdout).expect("eero writes UTF-8");
    let word = |line: &str| line.split('\t').next().unwrap_or_default().to_owned();
    said.lines().map(word).collect()
}

#[test]
fn where_a_name_goes_tab_offers_the_names_the_record_holds() {
    assert_eq!(tabbed("nodes", "nodes "), ["Hall", "Study", "Den"]);
    assert_eq!(
        tabbed("node", "node "),
        ["Hall", "Study", "Den"],
        "by its singular"
    );
    for (line, name) in [("devices ", "tablet 1"), ("profiles ", "profile 1")] {
        let names = tabbed("held", line);
        assert!(
            names.iter().any(|held| held == name),
            "eero {line}offered no {name}: {names:?}"
        );
    }
}

#[test]
fn the_old_watch_is_offered_a_view_and_then_its_names() {
    let views = tabbed("views", "watch ");
    for view in ["status", "nodes", "devices", "profiles"] {
        assert!(
            views.iter().any(|word| word == view),
            "eero watch offered no {view}: {views:?}"
        );
    }
    assert_eq!(tabbed("watched", "watch nodes "), ["Hall", "Study", "Den"]);
}

#[test]
fn past_a_name_tab_offers_the_tree_s_words_and_no_name() {
    // The names are held where one goes, or their absence past it would
    // say nothing: it would pass with none ever asked for.
    let names = tabbed("before", "nodes ");
    assert!(
        names.iter().any(|name| name == "Study"),
        "eero nodes offered no Study where a name goes: {names:?}"
    );
    assert_eq!(tabbed("past", "nodes Study "), ["devices", "radios"]);
}
