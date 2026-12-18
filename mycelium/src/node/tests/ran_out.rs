//! A way in whose machine says the account this machine logs in by
//! has run out there: dialled again each hour and not each ten
//! minutes, said once for as long as it goes on saying so, and
//! dialled at once where what names its machine names it afresh.

use super::*;

/// What SSH said at each dial of one home's machine, for four days.
const SAID: &str = "Your account has expired; please contact your system administrator.";

/// What a way in's error output that says [`SAID`] is read as.
async fn ran_out() -> refused::Said {
    let lines = format!("{SAID}\nConnection closed by UNKNOWN port 65535\n");
    refused::turned_away(lines.as_bytes(), "link to wren".to_owned())
        .await
        .expect("a line saying the account ran out is read as more than out of reach")
}

/// A way in that says [`SAID`] at each dial, kept linked by a node of
/// skiff's in `dir`, its link up before it says so where `came_up`:
/// what keeps it, what names its machine, and its dials.
async fn kept(
    dir: &Path,
    came_up: bool,
) -> (
    tokio::task::JoinHandle<Linked>,
    link::discovery::Naming,
    mpsc::UnboundedReceiver<tokio::time::Instant>,
) {
    let (dialled, dials) = mpsc::unbounded_channel();
    let way = Saying {
        said: ran_out().await,
        ..Saying::gone(dialled, came_up)
    };
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (naming, named) = link::discovery::naming(1);
    let keeping = tokio::spawn(keep_linked(
        Arc::new(way),
        Memory::default(),
        membership,
        (None, starting_in(dir), Refusals::default()),
        Whose::Given(named),
        || false,
    ));
    (keeping, naming, dials)
}

// Home's journal, 5 to 9 December 2026: seven rooms' ways said the
// account had expired, 3,303 lines of it, each dialled every ten
// and a half minutes for good with six lines a dial. One linked
// again sixteen hours after it last said so; six never did.
#[tokio::test(start_paused = true)]
async fn a_way_whose_login_ran_out_is_dialled_each_hour_and_said_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (keeping, naming, mut dials) = kept(dir.path(), false).await;
    let hour = Duration::from_secs(3600);
    let first = dials.recv().await.expect("the link is dialled");
    let second = dials.recv().await.expect("and again");
    let third = dials.recv().await.expect("and again");
    assert!(
        second.duration_since(first) >= hour && third.duration_since(second) >= hour,
        "an hour stands between two dials: {:?}, {:?}",
        second.duration_since(first),
        third.duration_since(second)
    );
    let line = format!(
        "a way in to a machine gone says the account this machine logs in by has run out \
         there ({SAID}), so it is dialled again each 60 minutes for as long as it says so, \
         or sooner once the note under its line changes, or its file's text where the \
         line has none"
    );
    let said = crate::lines::said();
    assert_eq!(
        said.iter().filter(|one| **one == line).count(),
        1,
        "said once over three dials: {said:?}"
    );
    naming.afresh(2);
    let fourth = tokio::time::timeout(PATIENCE, dials.recv())
        .await
        .expect("named afresh, it is dialled at once")
        .expect("the link is kept");
    assert!(fourth.duration_since(third) < hour, "and waits no hour out");
    keeping.abort();
}

// Once a link came up the words are the far machine's own, which can
// quote anything, so they slow no dial.
#[tokio::test(start_paused = true)]
async fn the_words_of_a_login_run_out_said_over_a_link_that_came_up_slow_no_dial() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (keeping, _naming, mut dials) = kept(dir.path(), true).await;
    let first = dials.recv().await.expect("the link is dialled");
    let second = dials.recv().await.expect("and again");
    assert!(
        second.duration_since(first) < Duration::from_secs(60),
        "it is dialled again as any link that dropped is: {:?}",
        second.duration_since(first)
    );
    let said = crate::lines::said();
    assert!(
        !said.iter().any(|line| line.contains("has run out there")),
        "and nothing says its account ran out: {said:?}"
    );
    keeping.abort();
}
