//! What a node keeps of how a take went, in `links/mycelium.stood`,
//! where no take is what leaves it: a build pointed back from by what
//! starts the node, a link let go, and a record that can't be
//! written.

use super::started::Started;
use super::*;

/// What `tern` keeps of how a take went, as it is written.
fn kept_of_its_take(tern: &Stood) -> Option<Value> {
    let said = std::fs::read(tern.given.links.join("mycelium.stood")).ok()?;
    Some(serde_json::from_slice(&said).expect("what it keeps is JSON"))
}

// Z3U3FS 53ade50b, 7 December 2026: `proved` must never move onto a
// main some room went back from. A build that crashes as it starts
// is pointed back from by the unit's script, before any node runs,
// so the node started next keeps that it was.
#[test]
fn a_build_its_unit_pointed_back_from_is_kept_as_one_gone_back_from() {
    let tern = stood();
    let trial = tern.build("rrr-mycelium", true);
    std::fs::create_dir_all(trial.join("share/mycelium")).expect("its share");
    std::fs::write(trial.join("share/mycelium/commit"), "3".repeat(40)).expect("its commit");
    std::os::unix::fs::symlink(&trial, tern.links().join("mycelium.pointed-back"))
        .expect("what its unit left");
    assert_eq!(started::started(&tern.given), Started::Standing);
    let kept = kept_of_its_take(&tern).expect("it keeps that it went back");
    assert_eq!(
        (&kept["path"], &kept["commit"], &kept["back"]["why"]),
        (
            &json!(trial),
            &json!("3".repeat(40)),
            &json!(
                "it was started a second time before its health passed, so it crashed or was \
                 stopped first"
            ),
        ),
        "the build gone back from, the commit it says, and why: {kept}"
    );
    assert_eq!(
        (&kept["took"], &kept["proved"], &kept["kept"]),
        (&Value::Null, &Value::Null, &Value::Null),
        "and nothing of a take no node kept: {kept}"
    );
    let at = kept["back"]["at"].as_str().expect("when it went back");
    assert!(at.parse::<jiff::Timestamp>().is_ok(), "a time: {at}");
}

#[test]
fn a_link_let_go_takes_what_was_kept_of_its_take_with_it() {
    let mut tern = stood();
    let path = tern.build_at("mmm-mycelium", true, Some("1000\n"));
    std::os::unix::fs::symlink(&path, tern.links().join(pointed::LINK)).expect("its link");
    tern.given.runs = path.join("bin/mycelium");
    tern.given.own = Some(tern.build_at("nnn-mycelium", true, Some("2000\n")));
    let kept = json!({"path": path, "commit": null, "took": "2026-12-07T05:00:00Z",
        "passed_on": false, "before": [], "starts": 1, "proved": "2026-12-07T05:00:09Z",
        "kept": true, "back": null});
    std::fs::write(tern.links().join("mycelium.stood"), kept.to_string()).expect("kept");
    let Started::LetGo(_) = started::started(&tern.given) else {
        panic!("it lets its link go");
    };
    assert_eq!(
        kept_of_its_take(&tern),
        None,
        "the unit's own build is one no take brought, so nothing kept of a take stays to be \
         said of it"
    );
}

#[tokio::test]
async fn a_take_whose_going_cant_be_kept_is_taken_all_the_same_and_the_log_says_so() {
    let tern = stood();
    let before = tern.build("aaa-mycelium", true);
    let links = tern.links().to_owned();
    std::os::unix::fs::symlink(&before, links.join(pointed::LINK)).expect("its link");
    // What it writes the record as, before moving it into place.
    std::fs::create_dir_all(links.join(".mycelium.stood.new/full")).expect("a folder there");
    let path = tern.build("bbb-mycelium", true);
    let logged = crate::lines::said().len();
    let said = here(&tern.given, &mycelium_at(&path))
        .await
        .expect("it is taken");
    assert_eq!(said["ended"], "restarting", "the take is as it was: {said}");
    assert_eq!(
        tern.linked(),
        Some(path.clone()),
        "and its link names the build"
    );
    assert_eq!(
        kept_of_its_take(&tern),
        None,
        "though nothing is kept of how it goes"
    );
    let since = crate::lines::said().into_iter().skip(logged);
    let unkept: Vec<_> = since
        .filter(|line| line.contains("isn't kept in"))
        .collect();
    let opens = format!(
        "mycelium: how the take of {} goes isn't kept in {}, so this room says less of it when \
         asked: ",
        path.display(),
        links.join("mycelium.stood").display()
    );
    assert!(
        unkept.len() == 1 && unkept[0].starts_with(&opens),
        "its log says once what isn't kept, where, and why: {unkept:?}"
    );
}
