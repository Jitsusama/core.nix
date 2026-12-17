//! What a link says and keeps of the carries a worker swears to:
//! the key the machine that made a worker says it, the line a
//! worker swears to the worker beside it of a carry it made there,
//! and the lines that worker tells the machine that made it.
//!
//! A worker gone before the machine that made it answers again
//! tells that machine nothing, so its word of a carry outlives it
//! only in what the worker it carried to keeps, and that worker's
//! bare word is no word of the one that left.
//!
//! Each frame is said here as its line is written and read back so,
//! and each file is laid and read where an end keeps it, so the
//! cases hold the words on the wire, the hash and the places on the
//! disk to what a machine running other code than this writes.

use std::os::unix::fs::PermissionsExt as _;

use super::*;

/// The secret of the machine that made skiff and those beside it.
const SECRET: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

/// What a key is derived under, of a machine's secret.
const CONTEXT: &str =
    "mycelium 2026-12-17 the key a made worker swears its carries by, of its name and its way";

/// The way a connection [`booked_by_a_make`] is dialled over.
const WAY: &str = "a provider's";

/// The way to another place, as a later make of a name is dialled
/// over.
const ANOTHER_WAY: &str = "a provider's other";

/// When each carry here was made.
const AT: &str = "2026-11-16T08:05:00Z";

/// Sand-box-1, a worker skiff's node dialled, as one it made is.
const MADE: Far = Far {
    machine: "sand-box-1",
    reached_as_a_worker: true,
    ..SIBLING
};

/// Wren, a worker beside skiff that a pinned key proved, as one
/// whose carry skiff lets arrive is.
const WREN: Far = Far {
    proved: true,
    ..SIBLING
};

/// Gull, a worker beside skiff that a pinned key proved, as wren is.
const GULL: Far = Far {
    machine: "gull",
    ..WREN
};

/// Heron, a worker beside skiff by its hello's word alone.
const HERON: Far = Far {
    machine: "heron",
    ..SIBLING
};

/// The key a machine whose secret is `secret` says `worker`, one a
/// make of its booked over `way`, as it is written: the worker's
/// name and the way, each after its length in eight bytes, least
/// first, hashed under what the secret derives.
fn key_over(secret: &str, worker: &str, way: &str) -> String {
    let secret = blake3::Hash::from_hex(secret).expect("a secret is 64 hex digits");
    let under = blake3::derive_key(CONTEXT, secret.as_bytes());
    let mut hasher = blake3::Hasher::new_keyed(&under);
    for word in [worker, way] {
        hasher.update(&(word.len() as u64).to_le_bytes());
        hasher.update(word.as_bytes());
    }
    hasher.finalize().to_hex().to_string()
}

/// The key a machine whose secret is `secret` says `worker`, one
/// it dialled over [`WAY`].
fn key_of(secret: &str, worker: &str) -> String {
    key_over(secret, worker, WAY)
}

/// A connection as [`booked_by_a_make`] makes one, over the way to
/// another place.
fn booked_at_another_place(connection: Connection) -> Connection {
    Connection {
        way: Some(ANOTHER_WAY.to_owned()),
        ..booked_by_a_make(connection)
    }
}

/// A connection as [`booked_by_a_make`] makes one, whose dial names
/// no way past its node.
fn booked_over_no_way(connection: Connection) -> Connection {
    Connection {
        way: None,
        ..booked_by_a_make(connection)
    }
}

/// The line `from` swears, under the key the holder of [`SECRET`]
/// said it, of its session `session` on `quest` carried to `to`.
fn sworn(from: &str, to: &str, quest: &str, session: &str) -> Value {
    let key = blake3::Hash::from_hex(key_of(SECRET, from)).expect("a key is 64 hex digits");
    let words = [from, to, quest, session, AT];
    let mut hasher = blake3::Hasher::new_keyed(key.as_bytes());
    for word in words {
        hasher.update(&(word.len() as u64).to_le_bytes());
        hasher.update(word.as_bytes());
    }
    json!({
        "from": from, "to": to, "quest": quest, "session": session, "at": AT,
        "sworn": hasher.finalize().to_hex().as_str(),
    })
}

/// A quest's id, the `n`th of those a case names.
fn quest(n: usize) -> String {
    format!("QEST-20261124-Q{n:05}")
}

/// Says `frame` over `writing` as its line is written.
async fn says_written(writing: &mut WriteHalf<DuplexStream>, frame: &Value) {
    let mut line = frame.to_string();
    line.push('\n');
    (writing.write_all(line.as_bytes()).await).expect("the far end speaks");
}

/// What `frame` says under `kind`, where it is of that kind.
fn of_kind(frame: &Frame, kind: &str) -> Option<Value> {
    let written = serde_json::to_value(frame).expect("a frame is written");
    written.get(kind).cloned()
}

/// The sworn lines skiff said last among `heard`.
fn lines_sworn(heard: &[Frame]) -> Option<Value> {
    let said = |frame: &Frame| of_kind(frame, "Sworn");
    Some(heard.iter().rev().find_map(said)?["carries"].take())
}

/// What skiff says over `lines` until it says sworn lines, and
/// those lines.
async fn until_sworn(lines: &mut tokio::io::Lines<BufReader<ReadHalf<DuplexStream>>>) -> Value {
    let heard = heard_until(lines, |frame| of_kind(frame, "Sworn").is_some()).await;
    lines_sworn(&heard).expect("the last heard says sworn lines")
}

/// Links skiff with `far` as [`skiff_linking`] does, over a
/// connection as `shaped` makes it, `far` saying the word `swears`
/// in its hello only where `swears`.
async fn skiff_linking_as(
    skiff: &Memory,
    (kept, costs): (&std::path::Path, bool),
    far: Far,
    (shaped, swears): (Shaped, bool),
) -> SkiffsLink {
    static LINKS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let (end, lines, mut writing) = skiffs_end(skiff, (kept, costs), far, (1 << 18, shaped));
    let mark = format!("sworn-{}", LINKS.fetch_add(1, Ordering::Relaxed));
    let opening = far.opening(&["lane-9"], &mark);
    let mut hello = serde_json::to_value(&opening[0]).expect("a hello is written");
    hello["Hello"]["swears"] = json!(swears);
    says_written(&mut writing, &hello).await;
    says(&mut writing, &opening[1..]).await;
    until(skiff, |store| {
        store.presences().iter().any(|one| one.session == mark)
    })
    .await;
    (end, lines, writing)
}

/// The far end of skiff's link `end` has hung up, and skiff's end
/// is done with it, so its hold on the name that end said is let
/// go.
async fn hung_up(end: tokio::task::JoinHandle<io::Result<Ending>>) {
    let ended = tokio::time::timeout(PATIENCE, end).await;
    let ended = ended.expect("skiff's end hears its far end hang up");
    drop(ended.expect("its link's task ends"));
}

/// Whether skiff said a key or sworn lines among `heard`.
fn said_of_sworn(heard: &[Frame]) -> bool {
    let of_sworn =
        |frame: &Frame| of_kind(frame, "SwearBy").is_some() || of_kind(frame, "Sworn").is_some();
    heard.iter().any(of_sworn)
}

/// What a file of skiff's state under `kept` holds, as JSON, and
/// nothing where there is none.
fn kept_in(kept: &std::path::Path, file: &str) -> Option<Value> {
    let text = std::fs::read(places_in(kept).state.join(file)).ok()?;
    Some(serde_json::from_slice(&text).expect("the file reads as JSON"))
}

/// Lays `text` as a file of skiff's state under `kept`.
fn lays(kept: &std::path::Path, file: &str, text: &str) {
    let path = places_in(kept).state.join(file);
    std::fs::create_dir_all(path.parent().expect("a file has a folder")).expect("its folder");
    std::fs::write(path, text).expect("the file is laid");
}

/// The lines among `entries`, as a worker keeps what one beside it
/// swore: each with when it was kept.
fn lines_kept(entries: Option<Value>) -> Vec<Value> {
    let entries = entries.and_then(|kept| kept.as_array().cloned());
    let line = |entry: Value| entry["line"].clone();
    entries.unwrap_or_default().into_iter().map(line).collect()
}

// The machine that made a worker is the one end that can judge a
// word the worker swore once the worker is gone, so it says each
// worker it made a key only the two hold: its one secret hashed
// with the worker's name and the way its make booked it over,
// which keeps it nothing of any worker.
#[tokio::test(start_paused = true)]
async fn a_worker_a_make_booked_is_said_the_key_it_swears_its_carries_by() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let booked = (booked_by_a_make as Shaped, true);
    let (end, mut lines, writing) =
        skiff_linking_as(&skiff, (dir.path(), false), MADE, booked).await;
    let says_a_key = |frame: &Frame| of_kind(frame, "SwearBy").is_some();
    let heard = heard_until(&mut lines, says_a_key).await;
    let said = heard.last().expect("a key was said");
    let key = of_kind(said, "SwearBy").expect("the last heard says a key")["key"].take();
    let key = key.as_str().expect("a key is text").to_owned();
    let secret = places_in(dir.path()).state.join("sworn-secret");
    let kept = std::fs::read_to_string(&secret).expect("skiff keeps a secret");
    assert_eq!(
        key,
        key_of(kept.trim(), "sand-box-1"),
        "the key is skiff's secret hashed with the worker's name and its way"
    );
    let mode = std::fs::metadata(&secret)
        .expect("its secret")
        .permissions();
    assert_eq!(
        mode.mode() & 0o777,
        0o600,
        "its secret is its account's alone to read"
    );
    assert!(
        !format!("{said:?}").contains(&key),
        "a frame shown for a log shows no key: {said:?}"
    );
    // Said once a link: a minute's catch-up says it no second time.
    let heard = through_keeps(&mut lines, 3).await;
    assert!(
        !said_of_sworn(&heard),
        "a key said once is said no more over the link: {heard:?}"
    );
    // The secret stays, so the worker linked again is said the same.
    drop((lines, writing));
    hung_up(end).await;
    let (_end, mut lines, _writing) =
        skiff_linking_as(&skiff, (dir.path(), false), MADE, booked).await;
    let heard = heard_until(&mut lines, says_a_key).await;
    let again = heard.last().and_then(|said| of_kind(said, "SwearBy"));
    assert_eq!(
        again.expect("a key was said")["key"],
        json!(key),
        "the worker linked again is said the key it was"
    );
}

// A machine made again under a name is another machine, and a key
// of the name alone would be the one the machine before it holds:
// so each is said a key of its name and the way its make booked it
// over, which a make at another place doesn't share.
#[tokio::test(start_paused = true)]
async fn a_worker_made_again_under_a_name_is_said_another_key() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut said = Vec::new();
    for shaped in [booked_by_a_make as Shaped, booked_at_another_place] {
        let skiff = Memory::default();
        let (end, mut lines, writing) =
            skiff_linking_as(&skiff, (dir.path(), false), MADE, (shaped, true)).await;
        let says_a_key = |frame: &Frame| of_kind(frame, "SwearBy").is_some();
        let heard = heard_until(&mut lines, says_a_key).await;
        let key = heard.last().and_then(|said| of_kind(said, "SwearBy"));
        let key = key.expect("a key was said")["key"].take();
        said.push(key.as_str().expect("a key is text").to_owned());
        drop((lines, writing));
        hung_up(end).await;
    }
    let secret = places_in(dir.path()).state.join("sworn-secret");
    let secret = std::fs::read_to_string(secret).expect("skiff keeps a secret");
    assert_eq!(
        said,
        [
            key_over(secret.trim(), "sand-box-1", WAY),
            key_over(secret.trim(), "sand-box-1", ANOTHER_WAY),
        ],
        "each make of the name is said a key of the name and its own way"
    );
}

// A key is of the way a make booked its worker over, so a dial
// that booked a name and names no way has nothing to make one of:
// a key of the name alone is the one every make of that name
// would hold. Its worker is said none, and the log says so once.
#[tokio::test(start_paused = true)]
async fn a_worker_whose_dial_names_no_way_is_said_no_key_which_the_log_says_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let wayless = (booked_over_no_way as Shaped, true);
    let (_end, mut lines, _writing) =
        skiff_linking_as(&skiff, (dir.path(), false), MADE, wayless).await;
    let heard = through_keeps(&mut lines, 3).await;
    assert!(
        !said_of_sworn(&heard),
        "a worker whose dial names no way is said no key: {heard:?}"
    );
    assert_eq!(
        crate::lines::said_holding("is said no key to swear its carries by"),
        [
            "sand-box-1 is said no key to swear its carries by, since skiff's dial of it \
          names no way its make booked it over; said once while this link stands"
        ],
        "the log says why once, however many minutes the link stands"
    );
}

// A key is said over this node's own dial of a name a make of its
// own booked, and to no other end: a worker by its hello, by a key,
// or by a way's first name could be any machine, and an end from
// before the word skips the frame.
#[tokio::test(start_paused = true)]
async fn a_key_is_said_to_no_end_but_a_worker_a_make_booked_that_says_the_word() {
    let unbooked: [(Far, Shaped, bool); 4] = [
        (MADE, dialled_by_a_program, true),
        (MADE, dialled_by_a_line, true),
        (MADE, booked_by_a_make, false),
        (SIBLING, as_it_came, true),
    ];
    for (n, (far, shaped, swears)) in unbooked.into_iter().enumerate() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let (_end, mut lines, _writing) =
            skiff_linking_as(&skiff, (dir.path(), false), far, (shaped, swears)).await;
        let heard = through_keeps(&mut lines, 2).await;
        assert!(
            !said_of_sworn(&heard),
            "end {n} is said no key, and nothing of sworn carries: {heard:?}"
        );
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let booked = (booked_by_a_make as Shaped, true);
    let (_end, mut lines, _writing) =
        skiff_linking_as(&skiff, (dir.path(), false), MADE, booked).await;
    heard_until(&mut lines, |frame| of_kind(frame, "SwearBy").is_some()).await;
}

// A key is of the way a make booked its worker over, and a line
// sworn under it is judged by the makes this node's book holds: a
// worker dialled at a place that is its name, which no make booked,
// is said none, and the log says of no key withheld.
#[tokio::test(start_paused = true)]
async fn a_worker_at_a_place_of_its_name_that_no_make_booked_is_said_no_key() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let placed = (placed_by_its_name as Shaped, true);
    let (_end, mut lines, _writing) =
        skiff_linking_as(&skiff, (dir.path(), false), MADE, placed).await;
    let heard = through_keeps(&mut lines, 2).await;
    assert!(
        !said_of_sworn(&heard),
        "a worker no make booked is said a key, or something of sworn carries: {heard:?}"
    );
    let withheld = crate::lines::said_holding("is said no key to swear its carries by");
    assert!(
        withheld.is_empty(),
        "the log says a key was withheld of a dial no make booked: {withheld:?}"
    );
}

// A worker swears by the key the machine that made it says, over a
// link a key a hand pinned proved: a key any other end says would
// have it swear lines that end could forge.
#[tokio::test(start_paused = true)]
async fn a_worker_keeps_the_key_the_machine_that_made_it_says_and_no_other_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let key = dir.path().join("state/sworn-by");
    let unproven = Far {
        machine: "osprey",
        ..BY_NO_KEY
    };
    for (n, far) in [WREN, unproven].into_iter().enumerate() {
        let (_end, _lines, mut writing) =
            skiff_linking_as(&skiff, (dir.path(), true), far, (as_it_came, true)).await;
        let forged = json!({"SwearBy": {"key": key_of(SECRET, "wren")}});
        says_written(&mut writing, &forged).await;
        heard_saying(&skiff, &mut writing, &format!("forged-{n}")).await;
        assert!(
            !key.exists(),
            "a key {} says is kept by no worker it didn't make",
            far.machine
        );
    }
    let (_end, _lines, mut writing) = skiff_linking(&skiff, (dir.path(), true), HOME).await;
    let kept = || std::fs::read_to_string(&key).ok();
    let said = key_of(SECRET, "skiff");
    says_written(&mut writing, &json!({"SwearBy": {"key": said}})).await;
    heard_saying(&skiff, &mut writing, "keyed").await;
    assert_eq!(
        kept(),
        Some(format!("{said}\n")),
        "the key the machine that made skiff says is kept"
    );
    let mode = std::fs::metadata(&key).expect("its key").permissions();
    assert_eq!(
        mode.mode() & 0o777,
        0o600,
        "its key is its account's alone to read"
    );
    // A machine that lost its secret says another key, which takes
    // the place of the one kept.
    let next = key_of(SECRET, "another");
    says_written(&mut writing, &json!({"SwearBy": {"key": next}})).await;
    says_written(&mut writing, &json!({"SwearBy": {"key": "no key"}})).await;
    heard_saying(&skiff, &mut writing, "keyed-again").await;
    assert_eq!(
        kept(),
        Some(format!("{next}\n")),
        "the next key it says is kept in its place, and one that is no key is not"
    );
}

// The worker a session leaves is the one whose word of the carry
// the machine that made it takes, and it may be stopped before that
// machine hears it: so it swears the line to the worker it carried
// to, which is there to tell.
#[tokio::test(start_paused = true)]
async fn a_worker_swears_the_worker_beside_it_a_line_of_each_carry_that_left_for_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let asked = json!({
        "at": AT, "by": "WCJQSG", "quest": CARRIED,
        "from": "wren", "to": "skiff", "why": "it needs the camera", "left": false,
    });
    let mut refused = left_for("skiff", "wren", "s3");
    refused["refused"] = json!("wren has no fence for it");
    let told = [
        asked,
        left_for("skiff", "wren", "s1"),
        left_for("skiff", "gull", "s2"),
        refused,
        left_for("skiff", "heron", "s5"),
    ];
    let (_end, mut gulls, _gull) =
        skiff_linking_as(&skiff, (dir.path(), true), GULL, (as_it_came, false)).await;
    let (_end, mut herons, _heron) = skiff_linking(&skiff, (dir.path(), true), HERON).await;
    let (_end, mut lines, _writing) = skiff_linking(&skiff, (dir.path(), true), WREN).await;
    // A worker said no key swears nothing.
    skiff
        .put_told_carries("skiff", &told)
        .expect("the carries are kept");
    let heard = through_keeps(&mut lines, 1).await;
    assert!(
        !said_of_sworn(&heard),
        "a worker that keeps no key swears no line: {heard:?}"
    );
    lays(
        dir.path(),
        "sworn-by",
        &format!("{}\n", key_of(SECRET, "skiff")),
    );
    tokio::time::advance(KEEP_EVERY).await;
    assert_eq!(
        until_sworn(&mut lines).await,
        json!([sworn("skiff", "wren", CARRIED, "s1")]),
        "wren is sworn the one carry that left skiff for it, its five words and their hash"
    );
    // Said again only as what left for wren changes.
    let heard = through_keeps(&mut lines, 3).await;
    assert!(
        !said_of_sworn(&heard),
        "what stands as it was sworn is sworn no second time: {heard:?}"
    );
    let next = quest(1);
    let mut another = left_for("skiff", "wren", "s4");
    another["quest"] = json!(next);
    skiff
        .put_told_carries("skiff", &[told[1].clone(), another])
        .expect("the carries are kept");
    assert_eq!(
        until_sworn(&mut lines).await,
        json!([
            sworn("skiff", "wren", CARRIED, "s1"),
            sworn("skiff", "wren", &next, "s4")
        ]),
        "another leaves for wren, and wren is sworn both at once"
    );
    // Gull and heron heard all skiff said them through those minutes.
    let heard = through_keeps(&mut gulls, 5).await;
    assert!(
        !said_of_sworn(&heard),
        "gull, an end from before the word, is sworn nothing: {heard:?}"
    );
    let heard = through_keeps(&mut herons, 5).await;
    assert!(
        !said_of_sworn(&heard),
        "heron, which no key proved, is sworn nothing: {heard:?}"
    );
}

// The worker a session went to keeps the line the one it left swore
// and tells the machine that made it, over its own link: that
// machine hears of the carry though the worker that made it is
// gone.
#[tokio::test(start_paused = true)]
async fn a_worker_keeps_the_lines_sworn_to_it_and_tells_the_machine_that_made_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (end, mut homes, mut home) = skiff_linking(&skiff, (dir.path(), true), HOME).await;
    assert_eq!(
        until_sworn(&mut homes).await,
        json!([]),
        "as its link opens the machine that made skiff hears of none, which lets go of \
         what an earlier link told"
    );
    // An end no key proved fills nothing skiff keeps of the name it
    // says.
    let (_end, _lines, mut heron) = skiff_linking(&skiff, (dir.path(), true), HERON).await;
    let herons = sworn("heron", "skiff", CARRIED, "s1");
    says_written(&mut heron, &json!({"Sworn": {"carries": [herons]}})).await;
    heard_saying(&skiff, &mut heron, "unproved").await;
    assert_eq!(
        kept_in(dir.path(), "sworn/heron"),
        None,
        "a line a worker no key proved swore is not kept"
    );
    let (_end, _lines, mut wren) = skiff_linking(&skiff, (dir.path(), true), WREN).await;
    let line = sworn("wren", "skiff", CARRIED, "s1");
    // Lines no worker beside skiff swore of a carry to it, each
    // refused whole with the true line said beside it.
    let anothers = sworn("gull", "skiff", CARRIED, "s1");
    let elsewhere = sworn("wren", "gull", CARRIED, "s1");
    let mut unhashed = line.clone();
    unhashed["sworn"] = json!("unhashed");
    for (n, bad) in [anothers, elsewhere, unhashed].into_iter().enumerate() {
        let said = json!({"Sworn": {"carries": [line.clone(), bad]}});
        says_written(&mut wren, &said).await;
        heard_saying(&skiff, &mut wren, &format!("refused-{n}")).await;
        assert_eq!(
            kept_in(dir.path(), "sworn/wren"),
            None,
            "a telling that holds line {n}, which wren swore of no carry to skiff, is kept \
             in no part"
        );
    }
    // The machine that made skiff swears no line a worker beside it
    // does, nor is a line it says kept as one's.
    says_written(&mut home, &json!({"Sworn": {"carries": [line.clone()]}})).await;
    heard_saying(&skiff, &mut home, "homes").await;
    assert_eq!(
        (
            kept_in(dir.path(), "sworn/wren"),
            kept_in(dir.path(), "sworn/tern")
        ),
        (None, None),
        "a line the machine that made skiff says is kept as no worker's"
    );
    says_written(&mut wren, &json!({"Sworn": {"carries": [line.clone()]}})).await;
    heard_saying(&skiff, &mut wren, "sworn").await;
    assert_eq!(
        lines_kept(kept_in(dir.path(), "sworn/wren")),
        std::slice::from_ref(&line),
        "the line wren swore is kept under wren's name"
    );
    tokio::time::advance(KEEP_EVERY).await;
    assert_eq!(
        until_sworn(&mut homes).await,
        json!([line]),
        "and the machine that made skiff is told it at the next catch-up"
    );
    // A link with that machine opened after hears of it at once.
    drop((homes, home));
    hung_up(end).await;
    let (_end, mut homes, _home) = skiff_linking(&skiff, (dir.path(), true), HOME).await;
    assert_eq!(
        until_sworn(&mut homes).await,
        json!([sworn("wren", "skiff", CARRIED, "s1")]),
        "a link that opens later is told what stands kept"
    );
}

// What a worker keeps on the word of one beside it is bounded, as
// the quests it holds on such a word are: 32 lines of one worker
// and 64 in all, and a line of a quest it holds none of stands six
// hours, as long as an arrival may take to cross.
#[tokio::test(start_paused = true)]
async fn a_worker_keeps_no_more_sworn_lines_than_its_bound_and_lets_old_ones_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let now = || {
        let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        since.expect("a clock past 1970").as_nanos()
    };
    let of = |from: &str, quests: std::ops::Range<usize>, kept: u128| -> Vec<Value> {
        let line = |n| sworn(from, "skiff", &quest(n), "s1");
        let entry = |n| json!({"kept": kept.to_string(), "line": line(n)});
        quests.map(entry).collect()
    };
    // Gull swore 32, a minute ago, and one seven hours ago, of a
    // quest skiff holds none of.
    let seven_hours = Duration::from_secs(7 * 60 * 60).as_nanos();
    let mut gulls = of("gull", 100..132, now());
    gulls.extend(of("gull", 900..901, now() - seven_hours));
    lays(dir.path(), "sworn/gull", &Value::from(gulls).to_string());
    let (_end, _lines, mut wren) = skiff_linking(&skiff, (dir.path(), true), WREN).await;
    let lines = |quests: std::ops::Range<usize>| -> Vec<Value> {
        let line = |n| sworn("wren", "skiff", &quest(n), "s1");
        quests.map(line).collect()
    };
    says_written(&mut wren, &json!({"Sworn": {"carries": lines(0..33)}})).await;
    heard_saying(&skiff, &mut wren, "past-one").await;
    assert_eq!(
        kept_in(dir.path(), "sworn/wren"),
        None,
        "33 lines of one worker are past what skiff keeps of one, and none is kept"
    );
    says_written(&mut wren, &json!({"Sworn": {"carries": lines(0..32)}})).await;
    heard_saying(&skiff, &mut wren, "of-one").await;
    assert_eq!(
        lines_kept(kept_in(dir.path(), "sworn/wren")).len(),
        32,
        "32 lines of one worker are kept"
    );
    let (_end, _lines, mut heron) = {
        let heron = Far {
            machine: "heron",
            ..WREN
        };
        skiff_linking(&skiff, (dir.path(), true), heron).await
    };
    let one = sworn("heron", "skiff", &quest(500), "s1");
    says_written(&mut heron, &json!({"Sworn": {"carries": [one]}})).await;
    heard_saying(&skiff, &mut heron, "past-all").await;
    assert_eq!(
        kept_in(dir.path(), "sworn/heron"),
        None,
        "a line past the 64 skiff keeps in all is not kept"
    );
    let (_end, mut homes, _home) = skiff_linking(&skiff, (dir.path(), true), HOME).await;
    let told = until_sworn(&mut homes).await;
    let told = told.as_array().expect("sworn lines are a list");
    let old = quest(900);
    assert!(
        told.len() == 64 && !told.iter().any(|line| line["quest"] == json!(old)),
        "the machine that made skiff is told the 64 that stand, and not the one kept seven \
         hours of a quest skiff holds none of: {told:?}"
    );
}

// What a worker tells of the lines sworn to it is kept under its
// name by the machine that made it, where a make of its own booked
// that name, and only lines of carries to that worker: it tells of
// what came to it.
#[tokio::test(start_paused = true)]
async fn the_machine_that_made_a_worker_keeps_the_sworn_lines_it_tells_of_carries_to_it() {
    let line = sworn("tern", "sand-box-1", CARRIED, "s1");
    let said = json!({"Sworn": {"carries": [line.clone()]}});
    let unbooked: [(Far, Shaped); 3] = [
        (MADE, dialled_by_a_program),
        (MADE, dialled_by_a_line),
        (SIBLING, as_it_came),
    ];
    for (n, (far, shaped)) in unbooked.into_iter().enumerate() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = Memory::default();
        let (_end, _lines, mut writing) =
            skiff_linking_as(&skiff, (dir.path(), false), far, (shaped, true)).await;
        says_written(&mut writing, &said).await;
        heard_saying(&skiff, &mut writing, "untold").await;
        assert_eq!(
            kept_in(dir.path(), &format!("sworn-told/{}", far.machine)),
            None,
            "what end {n} tells of sworn lines is kept of no worker"
        );
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    // What an earlier link told under the name is let go as this
    // one opens.
    let earlier = json!([sworn("tern", "sand-box-1", &quest(7), "s1")]);
    lays(dir.path(), "sworn-told/sand-box-1", &earlier.to_string());
    let booked = (booked_by_a_make as Shaped, true);
    let (_end, _lines, mut writing) =
        skiff_linking_as(&skiff, (dir.path(), false), MADE, booked).await;
    assert_eq!(
        kept_in(dir.path(), "sworn-told/sand-box-1"),
        None,
        "a worker's link opens with nothing told under its name"
    );
    // One of a carry to another machine, told beside a true line.
    let elsewhere = sworn("tern", "gull", CARRIED, "s1");
    let both = json!({"Sworn": {"carries": [line.clone(), elsewhere]}});
    says_written(&mut writing, &both).await;
    heard_saying(&skiff, &mut writing, "elsewhere").await;
    assert_eq!(
        kept_in(dir.path(), "sworn-told/sand-box-1"),
        None,
        "a telling that names a carry to another machine is kept in no part"
    );
    says_written(&mut writing, &said).await;
    heard_saying(&skiff, &mut writing, "told").await;
    assert_eq!(
        kept_in(dir.path(), "sworn-told/sand-box-1"),
        Some(json!([line])),
        "what a worker a make booked tells of a carry to it is kept under its name"
    );
    says_written(&mut writing, &json!({"Sworn": {"carries": []}})).await;
    heard_saying(&skiff, &mut writing, "none").await;
    assert_eq!(
        kept_in(dir.path(), "sworn-told/sand-box-1"),
        None,
        "once it tells of none, none stands kept"
    );
}
