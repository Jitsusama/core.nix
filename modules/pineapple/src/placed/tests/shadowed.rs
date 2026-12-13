//! A stop said where a reader in shadow kept one before: what isn't
//! said live holds nothing, so a stop said live is kept over it,
//! unless it was resumed, and each other record that reads is left.

use super::*;

/// A stop's record under the name every case here keeps one by, in
/// shadow or live, resumed or not, heard at `heard`.
fn stop(shadow: bool, resumed: bool, heard: u64) -> Value {
    let resumed = if resumed {
        json!({"at": 5, "by": "joel"})
    } else {
        Value::Null
    };
    json!({"id": "slack:C1:1.0", "shadow": shadow, "heard_at": heard, "resumed": resumed})
}

/// `stop` with no word of whether it is in shadow.
fn wordless(mut stop: Value) -> Value {
    let fields = stop.as_object_mut().expect("a record");
    fields.remove("shadow");
    stop
}

#[test]
fn a_stop_said_live_is_kept_over_one_in_shadow_nobody_resumed_and_any_over_no_record() {
    let folder = scratch("shadowed");
    let path = folder.join("slack-C1-1.0.json");
    // What is there, what is said, and whether the stop said takes
    // its place.
    let each = [
        (stop(true, false, 1), stop(false, false, 2), true),
        (stop(true, true, 1), stop(false, false, 2), false),
        (stop(false, false, 1), stop(false, false, 2), false),
        (stop(false, true, 1), stop(false, false, 2), false),
        (stop(true, false, 1), stop(true, false, 2), false),
        (stop(false, false, 1), stop(true, false, 2), false),
        (wordless(stop(true, false, 1)), stop(false, false, 2), true),
        (wordless(stop(true, true, 1)), stop(false, false, 2), false),
        (stop(true, false, 1), wordless(stop(false, false, 2)), false),
        (stop(true, false, 1), stop(false, true, 2), true),
        (Value::Null, stop(false, false, 2), true),
        (Value::Null, stop(true, false, 2), true),
        (json!([]), wordless(stop(false, false, 2)), true),
    ];
    for (there, said, placed) in each {
        fs::write(&path, there.to_string()).expect("the record there");
        let (kept, synced) = refusing(None, || crate::record::keep(&folder, "slack:C1:1.0", &said));
        let left = read(&path);
        let expected = if placed { &said } else { &there };
        assert!(
            kept.as_ref().is_ok_and(|kept| *kept == placed)
                && left == *expected
                && synced.is_empty() != placed,
            "a stop said live is kept, synced, over one a reader in shadow kept that \
             nobody resumed, which holds nothing; one resumed, by Joel or by a resume \
             a reader in shadow took for his, is left as it was resumed, \
             and so is a live one, and whatever record is there under a stop said in \
             shadow, with nothing synced; a record that doesn't say whether it is in \
             shadow holds no agent back either, and gives way as one in shadow does; \
             what reads and is no record, as null or a list, stands for no stop, and \
             a stop said is kept over it whether or not it is said live; over one \
             that is a record, a stop that doesn't say it is live is kept over \
             none; and one \
             said live that Joel resumed before it was heard is kept as one that \
             stands is: {there} under {said} gave {kept:?}, {left}, {synced:?}"
        );
    }
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn a_stop_said_live_holds_the_folder_and_reads_again_what_it_is_kept_over() {
    let folder = scratch("shadowed-held");
    let path = folder.join("slack-C1-1.0.json");
    let said = stop(false, false, 2);
    let keep = || crate::record::keep(&folder, "slack:C1:1.0", &said);
    fs::write(&path, stop(true, false, 1).to_string()).expect("the record in shadow");
    let (kept, held) = hold::tests::held(keep);
    assert!(
        kept.as_ref().is_ok_and(|kept| *kept) && held == [true, true] && read(&path) == said,
        "a stop said live is kept over one in shadow with the folder held to each \
         of its syncs, as a resume of that one holds it: {kept:?} {held:?}"
    );
    // Another holds the folder, as a resume does, and lets go once it
    // has marked the record in shadow resumed.
    let resumed = stop(true, true, 1);
    fs::write(&path, stop(true, false, 1).to_string()).expect("the record in shadow");
    let other = alone(&folder).sure();
    let (at, marked) = (path.clone(), resumed.to_string());
    hold::tests::waiting(move || {
        fs::write(&at, marked).expect("the record resumed");
        drop(other);
    });
    let (kept, warned, synced) = placing(None, keep);
    assert!(
        kept.as_ref().is_ok_and(|kept| !kept)
            && read(&path) == resumed
            && warned.is_empty()
            && synced.is_empty(),
        "one that waited while the record in shadow was resumed reads it again and \
         leaves it as Joel left it, so no resume answered as done is brought back \
         standing: {kept:?} {warned:?} {synced:?}"
    );
    for none in ["", "[]", "null"] {
        fs::write(&path, none).expect("what reads as no record");
        let read = crate::record::in_place(&folder, "slack:C1:1.0");
        let (kept, held) = hold::tests::held(keep);
        assert!(
            read.is_ok_and(|read| read.is_none())
                && kept.as_ref().is_ok_and(|kept| *kept)
                && held == [false, false],
            "and where no record reads there, {none:?}, none is read in place and a \
             stop said is kept with no hold taken, waiting on nobody's syncs: \
             {kept:?} {held:?}"
        );
    }
    // Another holds the folder and leaves what is no record there.
    fs::write(&path, stop(true, false, 1).to_string()).expect("the record in shadow");
    let other = alone(&folder).sure();
    let at = path.clone();
    hold::tests::waiting(move || {
        fs::write(&at, "[]").expect("JSON that is no record");
        drop(other);
    });
    // This keeper never stays, so it places either way: weighing
    // once shows its second read gave none, which it does only where
    // the list landed and reads as no record.
    let weighed = std::cell::Cell::new(0);
    let placed = unless(&path, &said, Unsynced::Stands, |_| {
        weighed.set(weighed.get() + 1);
        false
    });
    let weighed = weighed.get();
    assert!(
        placed.as_ref().is_ok_and(|placed| *placed) && weighed == 1 && read(&path) == said,
        "one that waited while what was there became no record places over it, \
         as over none at its first read, having weighed the record it first read \
         and nothing after: {placed:?} {weighed}"
    );
    // Another holds the folder while a stop is said over a live one.
    fs::write(&path, stop(false, false, 1).to_string()).expect("the live record");
    let other = alone(&folder).sure();
    let asked = std::rc::Rc::new(std::cell::Cell::new(false));
    let found = std::rc::Rc::clone(&asked);
    hold::tests::waiting(move || found.set(true));
    let kept = keep();
    drop(other);
    assert!(
        kept.as_ref().is_ok_and(|kept| !kept) && !asked.get(),
        "and a stop said over a record that stays is left with no hold asked for, \
         so one weighed again waits on no resume's or press's syncs: {kept:?}"
    );
    let _ = fs::remove_dir_all(&folder);
}
