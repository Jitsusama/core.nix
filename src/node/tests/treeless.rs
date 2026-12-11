//! The tests of a start that names a zone on a machine whose cut of a
//! tree fails: whose start runs nothing for want of a folder to begin
//! in, and whose begins where it would have.

use super::makers::{BESIDE, Keeps, MAKER, a_room, relayed_as};
use super::*;

// KP0L6A ac362be4 (6 December): an agent's start that names a zone and
// begins at home for want of its folder ran its command there where no
// tree was cut for it, so a lane did its work in no tree and held a
// seat's time. It runs nothing, as a strict one does, and says why
// last. The maker's relay, taken as the person's, begins where it would
// have, as it always has, whatever fence it declares; and an agent's
// whose folder is there begins in it whatever the cut does.
#[tokio::test]
async fn a_room_runs_nothing_of_an_agents_start_at_home_where_no_tree_is_cut() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, fenced) = a_room(dir.path(), Keeps::AsAWorker, false);
    let theirs = dir.path().join("worker");
    fs::create_dir_all(&theirs).expect("the sessions' home is made");
    link.launches_as = Some(rustix::process::geteuid().as_raw());
    link.launches_home = Some(theirs);
    let mut said = crate::declared::read(&link.declared).expect("it declares");
    said.trees = Some(crate::declared::Trees {
        cut: dir.path().join("cut"),
        own: None,
    });
    fs::write(&link.declared, serde_json::to_vec(&said).expect("JSON")).expect("written");
    let lacking = Start {
        zone: Some(PathBuf::from("areas/rows")),
        folder: Some(PathBuf::from("world/trees/w-main/src")),
        ..fenced.clone()
    };
    let given = || fs::read_to_string(dir.path().join("given")).expect("its words");
    let nowhere = || given().contains("so it begins nowhere");

    let agents = relayed_as(&link, dir.path(), (BESIDE, true, false), lacking.clone()).await;
    assert_eq!(agents, Ok("FENCED=fence"), "a room beside's is an agent's");
    assert!(
        nowhere(),
        "an agent's at home runs nothing where no tree is cut: {}",
        given()
    );

    let persons = relayed_as(&link, dir.path(), (MAKER, true, true), lacking.clone()).await;
    assert_eq!(persons, Ok("FENCED=fence"), "its maker's is the person's");
    assert!(
        given().contains("so it begins in") && !nowhere(),
        "the person's begins where it would have: {}",
        given()
    );

    // One an agent asks of this node itself, which places it in a
    // fence, is an agent's too; the person's own, placed in none,
    // isn't.
    for (fence, runs_nothing) in [(Some(crate::declared::Kind::Fence), true), (None, false)] {
        let _ = fs::remove_file(dir.path().join("given"));
        let placed =
            (link.start_on(link.machine.clone(), lacking.clone(), (fence, PATIENCE))).await;
        assert!(matches!(placed, Ok(Response::Started(_))), "{placed:?}");
        assert_eq!(
            nowhere(),
            runs_nothing,
            "one placed here in {fence:?} runs nothing only as an agent's: {}",
            given()
        );
    }

    let there = Start {
        folder: fenced.folder.clone(),
        ..lacking
    };
    let agents = relayed_as(&link, dir.path(), (BESIDE, true, false), there).await;
    assert_eq!(agents, Ok("FENCED=fence"), "a room beside's is an agent's");
    assert!(
        given().contains("so it begins in") && !nowhere(),
        "an agent's whose folder is there begins in it: {}",
        given()
    );
}
