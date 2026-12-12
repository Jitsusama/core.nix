//! The sessions a Have names as living, held to a most as every
//! line is by the ruling on one: which of them it names where their
//! ids are long, which it leaves, and what follows of those left.

use super::*;

// The same ruling, for the rest of a Have: the sessions it names
// as living had no most, so its line grew with all its machine
// ran. The most is 8 MiB of their ids, counted as a message's
// are and held here to the byte from both sides: eight ids counted
// a MiB each are all named, in the order of their ids however
// they started, and of nine as long the first eight are, as a
// worker telling few tells the first by their ids. The one left
// unnamed, which the other end takes as ended, is the first it
// is told lives.
#[tokio::test]
async fn a_have_names_the_living_that_fit_its_most_and_of_ids_as_long_the_first() {
    let mut ids: Vec<String> = (1..=8).map(|n| long_id(n, "s", MIB - 3)).collect();
    assert_eq!(
        ids.iter().map(|id| counted(id.len())).sum::<usize>(),
        8 * MIB
    );
    let started: Vec<String> = ids.iter().rev().cloned().collect();
    let (named, said) = living_in_a_have(&started).await;
    assert!(
        named == ids,
        "sessions that fit the most are all named, by their ids: {} of {}",
        named.len(),
        ids.len()
    );
    assert_eq!(said, Vec::<String>::new(), "and nothing is said of it");

    ids.push(long_id(9, "s", MIB - 3));
    let started: Vec<String> = ids.iter().rev().cloned().collect();
    let opened = opens_with(skiff_running(&started), 1).await;
    assert!(
        opened.living == ids[..8],
        "of nine as long the first eight by their ids are named: {} named",
        opened.living.len()
    );
    let said = opened.said;
    assert_eq!(said.len(), 1, "which the log says once: {said:?}");
    assert!(
        said[0].contains("8 sessions living here") && said[0].contains("left unnamed: 1,"),
        "with how many it named and how many it left: {} bytes",
        said[0].len()
    );
    assert!(
        opened.told == ids[8..],
        "the one left unnamed is the first whose presence follows the Have"
    );
}

// Which are left is a matter of how long their ids are, never of
// where they sort: taken in the order of their ids until one
// didn't fit, one long id left out every session after it, and
// taken from the last back, every one before it. With seven ids
// counted a MiB each, one a byte longer that sorts before them
// and one two bytes longer that sorts after, the seven are named
// and the two longest left, and their presences are the first
// two sent. The log says how many and the longest id among them,
// cut, so an id of a MiB, which no mesh writes, is seen for what
// it is.
#[tokio::test]
async fn a_have_leaves_the_longest_ids_unnamed_and_tells_of_them_first() {
    let fitting: Vec<String> = (1..=7).map(|n| long_id(n, "s", MIB - 3)).collect();
    let longer = long_id(0, "s", MIB - 2);
    let longest = long_id(9, "s", MIB - 1);
    let mut started = fitting.clone();
    started.extend([longest.clone(), longer.clone()]);
    let opened = opens_with(skiff_running(&started), 2).await;
    assert!(
        opened.living == fitting,
        "the seven that fit are named, by their ids: {} named",
        opened.living.len()
    );
    assert!(
        opened.told == [longer.clone(), longest.clone()],
        "the two left are the first told, by their ids: {} told",
        opened.told.len()
    );
    let said = opened.said;
    assert_eq!(
        said.len(),
        1,
        "which the log says once: {} lines",
        said.len()
    );
    assert!(
        said[0].contains("7 sessions living here") && said[0].contains("left unnamed: 2,"),
        "with how many it named and how many it left: {} bytes",
        said[0].len()
    );
    let cut = |id: &str| format!("{} (cut from {} bytes)", &id[..40], id.len());
    assert!(
        said[0].contains(&cut(&longest)) && said[0].len() < 1024,
        "and the longest id among them, cut, in a line of no MiB: {} bytes",
        said[0].len()
    );
    assert!(
        said[0].contains(&cut(&longer)),
        "and the first of them, from which on every one was left: {} bytes",
        said[0].len()
    );
}

// An id is whatever a presence's file says, so one can be too
// long to fit a Have at all: here 2 MiB of quotes, each counted
// the six bytes it could be written as. It leaves out only
// itself, is told first, and the log says how long it is.
#[tokio::test]
async fn a_session_too_long_for_a_have_leaves_out_only_itself() {
    let ids = [
        "a-s".to_owned(),
        format!("m-{}", "\"".repeat(2 * MIB)),
        "z-s".to_owned(),
    ];
    let opened = opens_with(skiff_running(&ids), 1).await;
    assert_eq!(
        opened.living,
        [ids[0].clone(), ids[2].clone()],
        "those either side of it by their ids are named"
    );
    assert!(
        opened.told == ids[1..2],
        "and its presence is the first to follow the Have"
    );
    let said = opened.said;
    let long = format!("(cut from {} bytes)", ids[1].len());
    assert!(
        said.len() == 1 && said[0].contains("left unnamed: 1,") && said[0].contains(&long),
        "and the log says the one left and how long its id is: {} lines",
        said.len()
    );
}

// Shortest is by what an id could take in the line, which is what
// the most is counted in, and not by its bytes: an id of a quarter
// MiB of quotes is counted a MiB and a half. Beside eight plain
// ids counted a MiB each it is the one left, though it is the
// shortest in bytes; taken first for its bytes, it had left two
// of them out. The log names it as the longest of those left,
// and as where they begin.
#[tokio::test]
async fn a_have_takes_the_shortest_ids_by_what_each_could_take_in_its_line() {
    let plain: Vec<String> = (1..=8).map(|n| long_id(n, "s", MIB - 3)).collect();
    let quoted = format!("0-{}", "\"".repeat(MIB / 4));
    let mut started = plain.clone();
    started.push(quoted.clone());
    let opened = opens_with(skiff_running(&started), 1).await;
    assert!(
        opened.living == plain,
        "the eight counted a MiB each are named: {} named",
        opened.living.len()
    );
    assert!(
        opened.told == [quoted.clone()],
        "and the one counted longer is left, and told first"
    );
    let said = opened.said;
    let cut = format!("(cut from {} bytes)", quoted.len());
    assert!(
        said.len() == 1 && said[0].matches(&cut).count() == 2,
        "which the log names as the first left and the longest of them: {} lines",
        said.len()
    );
}

// A worker tells an end it has yet to hear no more than 64 of its
// sessions, the first by their ids, so those its Have left
// unnamed may not be among them: here 66 short ids come before
// nine counted a MiB each, of which the last two don't fit. They
// keep their place until this end tells of them: as the other end
// says it is a lasting machine, which is told every session,
// their presences are the first to follow, ahead of the two short
// ones and the seven long ones that were named. The opening pass
// spent the place of every one left whether or not it told of it,
// so those the other end had ended were the last it heard of.
#[tokio::test]
async fn a_worker_tells_those_its_have_left_unnamed_first_when_it_tells_of_them() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let most = stubs::MOST_FROM;
    let short: Vec<String> = (0..most + 2).map(|n| format!("0-t{n:03}")).collect();
    let long: Vec<String> = (1..=9).map(|n| long_id(n, "s", MIB - 3)).collect();
    let skiff = skiff_running(&[short.clone(), long.clone()].concat());
    let (near, far) = tokio::io::duplex(1 << 16);
    let _skiff_end = declaring_end(
        (&skiff, "skiff"),
        near,
        (dir.path(), true),
        places_in(dir.path()),
    );
    let (far_reading, mut far_writing) = tokio::io::split(far);
    says(&mut far_writing, &[Frame::Hello(realm("tern").hello())]).await;
    let mut lines = BufReader::new(far_reading).lines();
    let (_, living, _) = have_heard(&mut lines).await;
    assert!(
        living == [short.clone(), long[..7].to_vec()].concat(),
        "the Have names all but the last two of the long ids: {} named",
        living.len()
    );
    assert!(
        presences_heard(&mut lines, most).await == short[..most],
        "an end yet to be heard is told the first {most} by their ids"
    );
    let tern = facts::measure("tern", &facts::Sources::nowhere());
    says(&mut far_writing, &[Frame::Machine(Box::new(tern))]).await;
    assert!(
        presences_heard(&mut lines, 2).await == long[7..],
        "heard a lasting machine, it tells first of the two its Have left unnamed"
    );
}

// The two mosts and what wraps them are the length PROTOCOL.md
// states of a Have's line: with a MiB more than the most of each
// to name, it is under 57 MiB.
#[tokio::test]
async fn a_have_at_both_its_mosts_is_a_line_under_57_mib() {
    let at = now() - 60_000;
    let sessions: Vec<String> = (1..=9).map(|n| long_id(n, "s", MIB - 3)).collect();
    let skiff = skiff_running(&sessions);
    for n in 0..49 {
        skiff.send_here(&long_id(at + n, "m", MIB - 3), json!({"text": "said"}));
    }
    skiff
        .mark_linked("kestrel", now() - 60 * 60_000)
        .expect("a memory store marks");
    let opened = opens_with(skiff, 0).await;
    assert_eq!(
        (opened.messages.len(), opened.living.len()),
        (48, 8),
        "each is named to its most"
    );
    assert!(
        opened.long < 57 * MIB && opened.long > 56 * MIB,
        "and the line is the 56 MiB of them and what wraps them: {}",
        opened.long
    );
}
