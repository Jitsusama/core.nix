//! What holds the asking of the groups under the user's service as a
//! whole: what the service and each group over it holds above its own
//! floors, as read before each write, and what follows where that
//! leaves nothing or can't be read, with each line the reviver says
//! held word for word. What takes one group out of the asking is in
//! `stops.rs` beside this.

use super::cache::{ASKED, MIB, denied, short};
use super::held::short_by;
use super::stops::of_agents;
use super::wide::{Answer, Heard, asking, cache, floors, group, loose, meets, plain, service};
use super::*;
use crate::tests::{OwnDir, own_dir};

/// What the group at `folder` says it holds, in bytes.
fn held(folder: &Path) -> u64 {
    let held = fs::read_to_string(folder.join("memory.current")).unwrap();
    held.trim().parse().unwrap()
}

/// A kernel that meets every ask and takes what a group gives of idle
/// cache off what each of the groups `over` it holds, as the kernel's
/// own counts do.
pub(super) fn gives(over: Vec<PathBuf>) -> Answer {
    Box::new(move |_, words| {
        if let Some(bytes) = words.strip_suffix(" swappiness=0") {
            let bytes: u64 = bytes.parse().unwrap();
            for group in &over {
                let left = held(group) - bytes;
                fs::write(group.join("memory.current"), format!("{left}\n")).unwrap();
            }
        }
        Ok(())
    })
}

/// What the kernel is told and what the reviver says at a give-up
/// 285 MiB short, where the user's service holds 300 MiB above its own
/// floor, `agents.slice` 400 MiB of idle cache and `background.slice`
/// 250, and the kernel answers each ask of `agents.slice`, at the
/// folder given, with what `answer` makes.
fn with_300_above(
    name: &str,
    answer: fn(&Path) -> io::Result<()>,
) -> (Vec<(String, String)>, Vec<String>) {
    let own = service(name);
    floors(&own.0, WHOLE, "0", &(WHOLE - 300 * MIB).to_string());
    loose(&own.0.join("agents.slice"), 400 * MIB);
    loose(&own.0.join("background.slice"), 250 * MIB);
    let (mut reviver, heard) = asking(&own.0, &[], of_agents(answer));
    assert!(
        reviver.step(&laptop(23_044, 1), Instant::now()),
        "asked at once"
    );
    let heard = heard.lock().unwrap().clone();
    (heard, reviver.said)
}

/// What the kernel is told and what the reviver says at a give-up
/// 90 MiB short under the user's service at `service`, where
/// `agents.slice` holds `idle` bytes of idle cache above no floor and
/// the jobs slice counts 100 MiB as idle, all of it under its own
/// floor, so no ask by what it holds above its floors is of it.
pub(super) fn with_nothing_above(
    service: &Path,
    idle: u64,
) -> (Vec<(String, String)>, Vec<String>) {
    let (reviver, heard, _) = nothing_above(service, idle);
    let heard = heard.lock().unwrap().clone();
    (heard, reviver.said)
}

/// The reviver of that give-up after its first ask, with what the
/// kernel is told and when the give-up began.
fn nothing_above(service: &Path, idle: u64) -> (Reviver, Heard, Instant) {
    loose(&service.join("agents.slice"), idle);
    let jobs = service.join("jobs.slice");
    group(&jobs, 100 * MIB, 100 * MIB, 100 * MIB);
    let (mut reviver, heard) = asking(service, &[], meets());
    let began = Instant::now();
    assert!(reviver.step(&short_by(90), began), "asked at once");
    (reviver, heard, began)
}

/// A folder of the test's own with a group in it, `user-7.slice`,
/// that holds a tebibyte above no floor, and the user's service in
/// that, which holds as much above none: the folder, the group and
/// the service.
pub(super) fn under_a_slice(name: &str) -> (OwnDir, PathBuf, PathBuf) {
    let own = own_dir(&format!("revive-stops-{name}"));
    let over = own.0.join("user-7.slice");
    let service = over.join("user@7.service");
    group(&service, 0, 1 << 40, 0);
    group(&over, 0, 1 << 40, 0);
    (own, over, service)
}

#[test]
fn what_the_users_service_holds_above_its_own_floors_holds_the_sum_of_the_asks() {
    let own = service("service");
    // The user's service holds 250 MiB above its own soft floor.
    floors(&own.0, WHOLE, "0", &(WHOLE - 250 * MIB).to_string());
    loose(&own.0.join("agents.slice"), 200 * MIB);
    loose(&own.0.join("background.slice"), 150 * MIB);
    let (mut reviver, heard) = asking(&own.0, &[], gives(vec![own.0.clone()]));
    assert!(
        reviver.step(&laptop(23_044, 1), Instant::now()),
        "asked at once"
    );
    assert_eq!(
        *heard.lock().unwrap(),
        [
            cache("agents.slice", 200 * MIB),
            cache("background.slice", 50 * MIB),
            plain(ASKED - 250 * MIB),
        ],
        "the second group is asked for the 50 MiB the first left the user's service above \
         its own floor, not the 150 MiB it has: an ask made inside the service doesn't see \
         the service's floor, so the asks are held to it between them"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and the asking was \
             held to what the user's service holds above its own floors, so agents.slice \
             gave back 200 MiB and background.slice 50 MiB of idle cache above their floors \
             and the jobs slice 320 MiB more off cache and programs alike to bring it back."
        ],
        "the line says what held the asking"
    );
}

#[test]
fn a_users_service_that_holds_nothing_above_its_own_floors_has_no_group_asked() {
    let own = service("under-its-own");
    // The user's service holds a gibibyte under a soft floor of two.
    floors(&own.0, WHOLE, "0", &(2 * WHOLE).to_string());
    let (heard, said) = with_nothing_above(&own.0, 8 * WHOLE);
    assert_eq!(
        heard,
        [cache("jobs.slice", 100 * MIB), plain(80 * MIB)],
        "no group is asked for idle cache above its floors, though one holds 8 GiB of it \
         above its own: all of it is under the floor of the user's service, which an ask \
         made inside the service doesn't see. The jobs slice is asked for the 100 MiB its \
         own memory.stat counts as idle first, as it was before any group was asked, and \
         only for the rest the plain way, which is made inside the service too"
    );
    assert_eq!(
        said,
        [
            "kswapd gave up reclaiming, 90 MiB short of its high marks, and the asking was \
             held to what the user's service holds above its own floors, which leaves idle \
             cache to be asked of the jobs slice by its own count, so the jobs slice gave \
             back 100 MiB of idle cache and 80 MiB more off cache and programs alike to \
             bring it back."
        ],
        "the line says what held the asking to nothing, and whose cache was asked for instead"
    );
}

#[test]
fn a_group_over_the_users_service_that_holds_nothing_above_its_floors_has_no_group_asked() {
    // The user's service holds a tebibyte above no floor, and the
    // group over it a gibibyte under a hard floor of two.
    let (_own, over, service) = under_a_slice("over-nothing");
    floors(&over, WHOLE, &(2 * WHOLE).to_string(), "0");
    let (heard, said) = with_nothing_above(&service, 8 * WHOLE);
    assert_eq!(
        heard,
        [cache("jobs.slice", 100 * MIB), plain(80 * MIB)],
        "no group is asked for idle cache above its floors where a group over the user's \
         service holds nothing above its own, and the jobs slice is asked for its own idle \
         cache first, then for the rest the plain way"
    );
    assert_eq!(
        said,
        [
            "kswapd gave up reclaiming, 90 MiB short of its high marks, and the asking was \
             held to what user-7.slice, over the user's service, holds above its own floors, \
             which leaves idle cache to be asked of the jobs slice by its own count, so the \
             jobs slice gave back 100 MiB of idle cache and 80 MiB more off cache and \
             programs alike to bring it back."
        ],
        "the line names the group whose floors held the asking to nothing"
    );
}

#[test]
fn floors_over_groups_with_under_a_mebibyte_each_leave_the_jobs_slices_own_cache_asked() {
    let own = service("under-its-own-little");
    floors(&own.0, WHOLE, "0", &(2 * WHOLE).to_string());
    let (heard, said) = with_nothing_above(&own.0, MIB / 2);
    assert_eq!(
        heard,
        [cache("jobs.slice", 100 * MIB), plain(80 * MIB)],
        "where no group has a mebibyte above its own floors under a user's service that \
         holds nothing above its own, the whole ask went the plain way beside the 100 MiB \
         the jobs slice's own memory.stat counts as idle: its own cache is asked for \
         first there too, as it is wherever bytes are still wanted of idle cache"
    );
    assert_eq!(
        said,
        [
            "kswapd gave up reclaiming, 90 MiB short of its high marks, and the asking was \
             held to what the user's service holds above its own floors, which leaves idle \
             cache to be asked of the jobs slice by its own count, so the jobs slice gave \
             back 100 MiB of idle cache and 80 MiB more off cache and programs alike to \
             bring it back."
        ],
        "the line says whose floors held every ask of a group to nothing, whatever the \
         groups hold: none is looked at under them"
    );
}

#[test]
fn a_group_over_the_users_service_that_holds_less_above_its_floors_holds_the_asks_to_that() {
    // The user's service holds a tebibyte above no floor, and the
    // group over it 100 MiB above a hard one.
    let (_own, over, service) = under_a_slice("over");
    floors(&over, WHOLE, &(WHOLE - 100 * MIB).to_string(), "0");
    loose(&service.join("jobs.slice"), 0);
    loose(&service.join("agents.slice"), 200 * MIB);
    loose(&service.join("background.slice"), 150 * MIB);
    let (mut reviver, heard) = asking(&service, &[], gives(vec![service.clone(), over]));
    assert!(
        reviver.step(&laptop(23_044, 1), Instant::now()),
        "asked at once"
    );
    assert_eq!(
        *heard.lock().unwrap(),
        [cache("agents.slice", 100 * MIB), plain(ASKED - 100 * MIB)],
        "the first group is asked for the 100 MiB the group over the user's service holds \
         above its floor, and the second for none, that being spent"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and the asking was \
             held to what user-7.slice, over the user's service, holds above its own floors, \
             so agents.slice gave back 100 MiB of idle cache above its floors and the jobs \
             slice 470 MiB more off cache and programs alike to bring it back."
        ],
        "the line names the group whose floors held the asking"
    );
}

#[test]
fn a_group_out_of_the_asking_takes_nothing_off_what_the_next_may_be_asked() {
    let (heard, said) = with_300_above("spared", |_| short());
    assert_eq!(
        heard,
        [
            cache("agents.slice", 300 * MIB),
            cache("background.slice", 250 * MIB),
            plain(ASKED - 250 * MIB),
        ],
        "the group with the most is asked for all the user's service holds above its floor \
         and gives less; the next is asked for all it has, by what the service holds as \
         that ask is made, not by what the first left of a share"
    );
    assert_eq!(
        said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and agents.slice gave \
             back less than 300 MiB of idle cache in 0.0 s, and the asking was held to what \
             the user's service holds above its own floors, so background.slice gave back \
             250 MiB of idle cache above its floors and the jobs slice 320 MiB more off cache \
             and programs alike to bring it back."
        ],
        "the line says which group gave less, and what held the asking"
    );
}

#[test]
fn what_a_short_answer_took_of_its_ask_comes_off_what_the_next_group_may_be_asked() {
    // The kernel takes 250 MiB of the 300 asked of agents.slice,
    // which the user's service holds that much less for, and
    // answers that it gave less, not saying how much.
    let (heard, said) = with_300_above("short-in-part", |agents| {
        let service = agents.parent().unwrap();
        let left = held(service) - 250 * MIB;
        fs::write(service.join("memory.current"), format!("{left}\n")).unwrap();
        short()
    });
    assert_eq!(
        heard,
        [
            cache("agents.slice", 300 * MIB),
            cache("background.slice", 50 * MIB),
            plain(ASKED - 50 * MIB),
        ],
        "the next group is asked for the 50 MiB the user's service holds above its floor \
         once the short answer has taken its part, as read anew before that write: not \
         for the 250 MiB it has, which what was read before the first write, less what \
         was counted as given, would still allow"
    );
    assert_eq!(
        said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, and agents.slice gave \
             back less than 300 MiB of idle cache in 0.0 s, and the asking was held to what \
             the user's service holds above its own floors, so background.slice gave back \
             50 MiB of idle cache above its floors and the jobs slice 520 MiB more off cache \
             and programs alike to bring it back."
        ],
        "the line says which group gave less, and what held the asking"
    );
}

#[test]
fn a_hold_on_an_ask_the_kernel_took_none_of_is_not_said_of_the_asks_after_it() {
    let (heard, said) = with_300_above("held-refused", |_| denied());
    assert_eq!(
        heard,
        [
            cache("agents.slice", 300 * MIB),
            cache("background.slice", 250 * MIB),
            plain(ASKED - 250 * MIB),
        ],
        "the group with the most is asked for what the user's service holds above its \
         floor and refuses; the next is asked for all it has, which is under that"
    );
    let error = io::Error::from_raw_os_error(13);
    assert_eq!(
        said,
        [
            format!(
                "agents.slice took no ask for 300 MiB of idle cache ({error}), so it is \
                 asked for none until the sorter starts again."
            )
            .as_str(),
            format!(
                "kswapd gave up reclaiming, 285 MiB short of its high marks, and agents.slice \
                 took no ask for 300 MiB of idle cache ({error}), so background.slice gave \
                 back 250 MiB of idle cache above its floors and the jobs slice 320 MiB more \
                 off cache and programs alike to bring it back."
            )
            .as_str(),
        ],
        "the ask's line says which group took no ask, and nothing held the asking: the \
         one ask that was held was taken by no group, and the one that was made was whole"
    );
}

#[test]
fn floors_over_the_groups_that_cannot_be_read_hold_the_group_asks_to_nothing_said_once() {
    // A file under the group over the user's service, and what it
    // says in place of a count of bytes, or none where it is gone;
    // then whose floors can't be read for that, and why.
    for (name, file, says, whose, why) in [
        (
            "unread-service",
            "user@7.service/memory.low",
            Some("soft"),
            "the user's service",
            "its memory.low says \"soft\", no count of bytes",
        ),
        (
            "unread-over",
            "memory.min",
            Some("hard"),
            "user-7.slice, over the user's service,",
            "its memory.min says \"hard\", no count of bytes",
        ),
        (
            "uncounted-service",
            "user@7.service/memory.current",
            None,
            "the user's service",
            "it counts no memory of its own",
        ),
    ] {
        let (_own, over, service) = under_a_slice(name);
        match says {
            Some(says) => fs::write(over.join(file), format!("{says}\n")).unwrap(),
            None => fs::remove_file(over.join(file)).unwrap(),
        }
        let (mut reviver, heard, began) = nothing_above(&service, 8 * WHOLE);
        assert!(
            reviver.step(&short_by(90), began + Duration::from_secs(1)),
            "still standing at the next look: asked for the rest"
        );
        let own = [cache("jobs.slice", 100 * MIB), plain(80 * MIB)];
        assert_eq!(
            *heard.lock().unwrap(),
            [own.clone(), own].concat(),
            "a group was asked for idle cache under floors over it that can't be read \
             ({file}): what the asks may take without reaching under those floors isn't \
             known, so no group is asked, as none is whose own floors can't be read, and \
             the jobs slice is asked for its own idle cache first"
        );
        assert_eq!(
            reviver.said[..2],
            [
                format!(
                    "What {whose} holds above its own floors can't be read ({why}), so no \
                     group under it is asked for idle cache while that is so, which is \
                     said once."
                ),
                format!(
                    "kswapd gave up reclaiming, 90 MiB short of its high marks, and what \
                     {whose} holds above its own floors can't be read, which leaves idle \
                     cache to be asked of the jobs slice by its own count, so the jobs slice \
                     gave back 100 MiB of idle cache and 80 MiB more off cache and programs \
                     alike to bring it back."
                ),
            ],
            "whose floors can't be read is said in a line of its own, and in the ask's"
        );
        assert_eq!(
            reviver.said.len(),
            3,
            "that is said once, not again at the second ask: {:?}",
            reviver.said
        );
    }
}
