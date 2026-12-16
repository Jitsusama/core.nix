//! What a node keeps of root's list as it starts: each entry as an
//! arrangement made here, told to its links as any made here is; one
//! the list still names left as it is held; one it drops ended; and
//! whatever a press made, or a link brought, left as it stands.

use std::sync::Mutex;

use super::*;

const EARLIER: &str = "2026-12-14T14:00:00Z";
const NOW: &str = "2026-12-14T15:00:00Z";
const LATER: &str = "2026-12-14T16:00:00Z";

/// What root's list declares for wren's `repository`, as the node
/// reads it at `at`.
fn declared(repository: &str, at: Timestamp) -> Arrangement {
    Arrangement {
        by: "declared".to_owned(),
        surface: "root".to_owned(),
        ..arranged(repository, State::Stands, at)
    }
}

/// What `kept` hands for its links to tell, as it is handed first.
fn told_first(kept: Arrangements) -> Vec<Value> {
    let handed = Arc::new(Mutex::new(Vec::new()));
    let into = Arc::clone(&handed);
    drop(kept.telling(move |made: Arc<Vec<Value>>| {
        into.lock().expect("no case panicked").push(made.to_vec());
    }));
    let handed = handed.lock().expect("no case panicked");
    handed.first().cloned().unwrap_or_default()
}

// The person's list of authors reached a worker machine only in that
// machine's own settings, laid as it booted. Kept by the node as an
// arrangement made here, it is written to the file and handed to the
// links, so every machine this one made hears it as it hears a press.
#[test]
fn what_roots_list_declares_is_kept_as_made_here_and_handed_to_the_nodes_links() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at(NOW);
    let kept = arrangements(dir.path()).declaring(vec![declared(TIDE, now)], now);
    assert_eq!(
        all(&kept),
        [declared(TIDE, now)],
        "it is kept, made here at the start that read it"
    );
    assert_eq!(
        all(&arrangements(dir.path())),
        [declared(TIDE, now)],
        "and the file holds it, so a start with no list still reads it"
    );
    let told = told_first(kept);
    let says: Vec<_> = told.iter().map(|one| one["by"].clone()).collect();
    assert_eq!(
        says,
        [json!("declared")],
        "the node's links aren't handed it to tell"
    );
}

// A node restarts at each update. Stamped anew each time, a declared
// arrangement would be told to every machine again and would outlast
// an ending the person pressed between two starts.
#[test]
fn one_the_list_still_names_is_left_as_held_and_one_it_says_anew_is_stamped_later() {
    let dir = tempfile::tempdir().expect("a folder");
    let (first, now, later) = (at(EARLIER), at(NOW), at(LATER));
    drop(arrangements(dir.path()).declaring(vec![declared(TIDE, first)], first));
    let kept = arrangements(dir.path()).declaring(vec![declared(TIDE, now)], now);
    assert_eq!(
        of(&kept, TIDE),
        Some(declared(TIDE, first)),
        "a list that says what is held made it anew"
    );
    let shows = Arrangement {
        mode: Mode::Show,
        ..declared(TIDE, later)
    };
    let kept = arrangements(dir.path()).declaring(vec![shows.clone()], later);
    assert_eq!(
        of(&kept, TIDE),
        Some(shows),
        "a list that says other than what is held isn't kept in its place"
    );
}

// Taking a name out of the list is how the person ends posting for
// that author: it has to end on this node, and reach each machine
// this one made as an ending, with nobody restarting anything there.
#[test]
fn a_name_the_list_drops_is_ended_and_the_ending_is_handed_to_the_nodes_links() {
    let dir = tempfile::tempdir().expect("a folder");
    let (first, now) = (at(EARLIER), at(NOW));
    let pressed = arranged(OARS, State::Stands, first);
    let kept = holding(dir.path(), &[declared(TIDE, first), pressed.clone()]);
    let kept = kept.declaring(Vec::new(), now);
    let ended = Arrangement {
        state: State::Ended,
        ..declared(TIDE, now)
    };
    assert_eq!(
        of(&kept, TIDE),
        Some(ended.clone()),
        "the one the list alone made still stands"
    );
    assert_eq!(
        of(&kept, OARS),
        Some(pressed),
        "a list that names nothing ended what a press made"
    );
    assert_eq!(
        of(&arrangements(dir.path()), TIDE),
        Some(ended),
        "the file doesn't hold the ending"
    );
    let told = told_first(kept);
    let says: Vec<_> = told
        .iter()
        .map(|one| (one["repository"].clone(), one["state"].clone()))
        .collect();
    assert_eq!(
        says,
        [
            (json!(OARS), json!("stands")),
            (json!(TIDE), json!("ended"))
        ],
        "the links aren't handed the ending to tell"
    );
}

// A press is the person's own act for one author, and the list is
// their standing word for many: where both speak of one author's
// repository the press is the later and narrower say, so the list
// writes over neither an ending they pressed nor one a link brought
// from the machine they pressed it at.
#[test]
fn what_a_press_made_or_a_link_brought_stands_over_what_the_list_declares() {
    let dir = tempfile::tempdir().expect("a folder");
    let (first, now) = (at(EARLIER), at(NOW));
    let ended = arranged(TIDE, State::Ended, first);
    let brought = Arrangement {
        from: Some("tern".to_owned()),
        ..declared(OARS, first)
    };
    let kept = holding(dir.path(), &[ended.clone(), brought.clone()]);
    let kept = kept.declaring(vec![declared(TIDE, now)], now);
    assert_eq!(
        of(&kept, TIDE),
        Some(ended),
        "the list stood an arrangement up again that the person ended by a press"
    );
    assert_eq!(
        of(&kept, OARS),
        Some(brought),
        "a list here ended one another machine's list declared"
    );
}
