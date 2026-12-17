//! What a node writes the end of a link another machine dialled as
//! what its machine says of itself moves: a line a link that said
//! `machine_moved` reads, and none to a link that never said it.
//!
//! Such an end runs apart from its node, which wakes nothing there,
//! so it said its machine as it opened and at each keep, a minute
//! apart: a worker machine fed its token was read as lacking it for
//! up to a minute more by every node that had dialled it.

use super::*;

use crate::facts::Here;

/// What a link said it carries whose `Carry` was `line`.
fn said_by(line: Value) -> Carries {
    let line: Request = serde_json::from_value(line).expect("the line reads");
    Carries::asked(&line).expect("a link's line").1
}

/// The next line the node writes `link`, as JSON.
async fn written(link: &mut Link) -> Value {
    let heard = link.heard().await;
    serde_json::from_str(&heard).expect("the node writes a line of JSON")
}

// One case, since a link that never said the word being written no
// such line held before the line was: it is held here beside what
// the word buys, which did not.
#[tokio::test]
async fn a_node_writes_each_move_of_its_machine_to_a_link_that_reads_it_and_to_no_other() {
    let asks = Asks::default();
    let reads = || said_by(json!({"Carry": {"machine": "tern", "machine_moved": true}}));
    let mut link = Link::carrying(&asks, reads()).await;

    asks.machine_moved(Some(Here::Away));
    assert_eq!(
        written(&mut link).await,
        json!({"machine_moved": {"here": "away", "lacks_sum": null}}),
        "the word of whether the person is here, and null where the node read no sum"
    );
    // What the node hands its links to tell wakes them too, and is
    // no move of the machine: the line after it is the next move's.
    asks.biddings_told(Arc::new(Vec::new()));
    asks.lacks_moved(7);
    let last = json!({"machine_moved": {"here": "away", "lacks_sum": 7}});
    assert_eq!(
        written(&mut link).await,
        last,
        "the sum the node read, beside the word it read last"
    );

    let mut later = Link::carrying(&asks, reads()).await;
    assert_eq!(
        written(&mut later).await,
        last,
        "a link that connects after a move is written what moved last as it connects"
    );

    // A link's process from before the line reads it as none of a
    // node's and ends its connection, with every ask it carries.
    let mut older = Link::carried_by(&asks).await;
    asks.machine_moved(Some(Here::Here));
    let asking = tokio::spawn({
        let asks = asks.clone();
        async move { asks.lend("tern", lend()).await }
    });
    let next = older.heard().await;
    assert!(
        next.contains("\"Lend\"") && !next.contains("machine_moved"),
        "a link that never said the word is written no such line: {next}"
    );
    asking.abort();
}

#[test]
fn a_link_of_this_build_says_it_reads_the_line_and_an_older_one_is_read_as_saying_not() {
    let said = serde_json::to_value(carries("tern", false)).expect("a carry is said");
    assert_eq!(
        said["Carry"]["machine_moved"],
        json!(true),
        "a link of this build says the word as it connects: {said}"
    );
    let older = json!({"Carry": {"machine": "tern", "regrows": true}});
    let older: Request = serde_json::from_value(older).expect("an older link's carry reads");
    assert_eq!(
        serde_json::to_value(&older).expect("a carry is said")["Carry"]["machine_moved"],
        json!(false),
        "a link that doesn't say the word reads no such line"
    );
}
