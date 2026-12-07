//! The tests of how a node reads a machine that holds it off for a
//! while. Such a machine says so in its way in's output at every dial,
//! and read out of reach all the same, as one lost does, so a person's
//! health read bad through every proof read that held a home off: its
//! word is kept as why its link was refused, and while the time it
//! names stands the machine reads stopped on that word.

use super::*;

/// When it is `minutes` from now.
fn minutes_on(minutes: i64) -> jiff::Timestamp {
    jiff::Timestamp::now() + jiff::SignedDuration::from_mins(minutes)
}

/// The words wren refuses skiff's hello by while it holds it off until
/// `until`.
fn held_until(until: jiff::Timestamp) -> String {
    format!("skiff is held off until {until} by a word said on wren (mycelium hold-off)")
}

/// What a way in to wren said as it ended, where wren's end said it
/// holds skiff off until `until`.
fn said_held(until: jiff::Timestamp) -> refused::Said {
    refused::Said::HeldOff(format!("mycelium: {}", held_until(until)))
}

/// A way in to wren that says `said` each time, whose link named its
/// machine this run where `named`.
fn way_saying(said: refused::Said, named: bool) -> (Saying, Dials) {
    let (dialled, dials) = mpsc::unbounded_channel();
    let way = Saying {
        said,
        named,
        ..Saying::gone(dialled, false)
    };
    (way, dials)
}

/// What tells each time a way in is dialled.
type Dials = mpsc::UnboundedReceiver<tokio::time::Instant>;

/// How wren reads on the node at `socket`, asked as `id`: its state as
/// a source of the node's health with the why, and its state among the
/// machines with the words it is stopped by.
async fn wren_reads(client: &mut Speaking, socket: &Path, id: u64) -> [Value; 4] {
    client.ask(json!({"id": id, "ask": "health"})).await;
    let health = client.next().await;
    let source = (health["sources"].as_array().expect("its sources").iter())
        .find(|source| source["name"] == "wren")
        .cloned()
        .expect("wren is a source");
    let Ok(Response::Machines(machines)) = ask(socket.to_owned(), Request::Machines).await else {
        panic!("the node says its machines");
    };
    let wren = (machines.into_iter())
        .find(|one| one.name == "wren")
        .expect("wren is listed");
    let state = serde_json::to_value(wren.state).expect("a state is said");
    let by = wren.stopped.map(|stopped| stopped.by);
    [
        source["state"].clone(),
        source["why"].clone(),
        state,
        json!(by),
    ]
}

// A proof read on 2026-12-07 held a home off a room for ten minutes,
// and the home's health read bad for all of them: one machine out of
// reach and one link down, for a room that said at each dial that it
// held the home off, and until when.
#[tokio::test]
async fn a_machine_that_holds_this_one_off_reads_stopped_on_its_word_while_the_hold_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    let mut wren = fenced("wren", &["remote"]);
    wren.state = Readiness::Unreachable;
    store.put_machine(&wren).expect("wren is kept");
    let (_stop, _node) = alone(&store, "skiff", &socket);
    let (mut client, _) = Speaking::hello(&socket).await;
    let until = minutes_on(10);
    let (way, _dials) = way_saying(said_held(until), true);

    hold_kept(&way, &store, "skiff", Some(&said_held(until)));
    let held = held_until(until);
    assert_eq!(
        wren_reads(&mut client, &socket, 2).await,
        [json!("stopped"), json!(held), json!("stopped"), json!(held)],
        "held off, it is stopped on the far end's word, to health and among the machines"
    );

    let refuse = |said: String| {
        let kept = store.refuse_link("wren", &said);
        kept.expect("why its link was refused is kept");
        said
    };
    let past = refuse(held_until(minutes_on(-1)));
    assert_eq!(
        wren_reads(&mut client, &socket, 3).await,
        [
            json!("refused"),
            json!(past),
            json!("unreachable"),
            Value::Null
        ],
        "a hold whose time has passed holds nothing: it is out of reach, and health says why \
         its link was last refused"
    );
    refuse(held_until(minutes_on(31)));
    assert_eq!(
        wren_reads(&mut client, &socket, 4).await[2],
        json!("unreachable"),
        "nor does a time further off than a hold can be set"
    );
    refuse(held_until(until).replacen("skiff", "tern", 1));
    assert_eq!(
        wren_reads(&mut client, &socket, 5).await[2],
        json!("unreachable"),
        "nor a hold of another machine than this one"
    );
}

// Time stands still but for what the test waits on, so the redial is
// shown without waiting it out.
#[tokio::test(start_paused = true)]
async fn a_way_in_whose_far_end_holds_this_machine_off_has_its_word_kept_and_is_dialled_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let store = Memory::default();
    let until = minutes_on(10);
    let (way, mut dials) = way_saying(said_held(until), true);
    let (_naming, named) = link::discovery::naming(1);
    let keeping = tokio::spawn(keep_linked(
        Arc::new(way),
        store.clone(),
        membership,
        (None, starting_in(dir.path()), Refusals::default()),
        Whose::Given(named),
        || false,
    ));

    dials.recv().await.expect("the link is dialled");
    tokio::time::timeout(PATIENCE, dials.recv())
        .await
        .expect("a machine that holds this one off is dialled again, as after any refusal")
        .expect("the link is kept");
    keeping.abort();
    assert_eq!(
        store.link_refused("wren"),
        Some(held_until(until)),
        "the far end's word is kept as why its link was refused, without the mark of whose \
         line it was"
    );
}

#[test]
fn a_hold_is_kept_by_the_name_its_way_kept_and_only_where_it_stands_for_this_machine() {
    let store = Memory::default();
    let until = minutes_on(10);
    let (way, _dials) = way_saying(said_held(until), false);
    hold_kept(&way, &store, "skiff", Some(&said_held(until)));
    assert_eq!(
        store.link_refused("wren"),
        None,
        "no link over the way ever named its machine, so nothing says whose hold it is"
    );

    let kept = store.keep_named_over(&way.describe(), "wren");
    kept.expect("the way keeps the name a link said over it");
    hold_kept(&way, &store, "skiff", Some(&said_held(until)));
    assert_eq!(
        store.link_refused("wren"),
        Some(held_until(until)),
        "a way no link has named this run goes by the name it kept"
    );

    let other = "wren speaks another version";
    store.refuse_link("wren", other).expect("a refusal is kept");
    hold_kept(&way, &store, "skiff", Some(&said_held(minutes_on(-1))));
    hold_kept(&way, &store, "tern", Some(&said_held(until)));
    let stopped = refused::Said::Stopped("mycelium-stopped: wren is TERMINATED".to_owned());
    hold_kept(&way, &store, "skiff", Some(&stopped));
    hold_kept(&way, &store, "skiff", None);
    assert_eq!(
        store.link_refused("wren").as_deref(),
        Some(other),
        "a hold that stands no more, one of another machine and any other word leave what \
         was kept"
    );
}
