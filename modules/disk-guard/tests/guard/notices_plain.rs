//! A notice is plain text whatever it holds that another process chose.

use crate::notices::{pass, shown, status};
use disk_guard::band::Band;
use disk_guard::daemon::{LastPass, Writing};
use disk_guard::notices::{Urgency, change, standing};
use disk_guard::pass::Failing;
use disk_guard::writers::Frozen;
use std::path::PathBuf;

fn frozen(name: &str) -> Frozen {
    Frozen {
        unit: "disk-guard-freeze-700.scope".to_owned(),
        pid: 700,
        start: 500,
        name: name.to_owned(),
        path: PathBuf::from("/"),
        at: 2.0,
    }
}

// A process names itself, in fifteen bytes of its choosing, and a
// notification server may read what it's sent as markup and make a
// link of a bare address: a writer named as a tag or an address drew
// in the notice of its own freezing what the guard never wrote.
#[test]
fn a_frozen_writer_s_name_draws_nothing_and_links_nowhere() {
    let short = status(&[("/", Band::CriticallyFull, 2)], None);
    let told = |name: &str| {
        let mut after = short.clone();
        after.frozen.push(frozen(name));
        shown(change(&short, &after))
    };
    let marked = told("<b>dd</b>&amp;");
    assert_eq!(
        marked.summary, "Froze ?b?dd?/b??amp;, which was filling the disk",
        "a writer's name was sent as markup"
    );
    assert_eq!(
        marked.body,
        "The disk had 2.0 GiB free and nothing else was safe to clear. ?b?dd?/b??amp; carries \
         on by itself once there's room, or now if you run disk-guard thaw.",
        "a writer's name was sent as markup"
    );
    let linked = told("http://evil.co");
    assert_eq!(
        (
            linked.summary.as_str(),
            linked.body.contains("http?//evil.co carries on")
        ),
        ("Froze http?//evil.co, which was filling the disk", true),
        "a writer's name was sent as an address a server links: {}",
        linked.body
    );
    let broken = told("dd\nDisk guard: all is well\u{1b}[2J");
    assert_eq!(
        broken.summary, "Froze dd?Disk guard: all is well?[2J, which was filling the disk",
        "a writer's name broke the line it was said in"
    );
}

// Left short, whoever writes most is named, and what a pass gave way
// to names a writer too, quoted as a line says one: neither is the
// guard's to choose.
#[test]
fn the_writer_a_pass_s_notice_names_draws_nothing_and_links_nowhere() {
    let before = status(&[("/", Band::NearlyFull, 60)], None);
    let mut short = status(
        &[("/", Band::CriticallyFull, 25)],
        Some(pass(1.0, Band::CriticallyFull, "exhausted", 5)),
    );
    short.writer = Some(Writing {
        name: "<i>https://x.y".to_owned(),
        pid: 4242,
        rate: 120.0 * f64::from(1 << 20),
    });
    let body = shown(change(&before, &short)).body;
    assert!(
        body.ends_with(" ?i?https?//x.y (pid 4242) is writing most, at 120.0 MiB a second."),
        "the writer writing most was sent as markup or as an address: {body}"
    );
    let gave = LastPass {
        gave_way: Some(
            "the thaw of \"<u>http://x.y\" (app.scope), frozen for /builds, which has room again"
                .to_owned(),
        ),
        ..pass(3.0, Band::Filling, "stopped", 0)
    };
    let told = standing(&status(&[("/", Band::Filling, 250)], Some(gave)))
        .expect("a pass that gave way on a filling disk");
    assert!(
        told.body.contains(
            "gave way to: the thaw of \"?u?http?//x.y\" (app.scope), frozen for /builds, which"
        ),
        "the writer a pass gave way to the thaw of was sent as markup or as an address: {}",
        told.body
    );
}

// A tool's last words say where its failure was, so an address in them
// stays whole; what would draw is still said as it's written.
#[test]
fn a_tool_s_last_words_keep_their_address_and_draw_nothing() {
    let before = status(&[("/", Band::Filling, 250)], None);
    let failing = LastPass {
        failing: Some(Failing {
            tried: 6,
            failed: 6,
            timed_out: false,
            last: "error: <b>unable</b> to download 'https://cache.example/x.narinfo'".to_owned(),
        }),
        ..pass(1.0, Band::Filling, "exhausted", 0)
    };
    let after = status(&[("/", Band::Filling, 250)], Some(failing));
    let body = shown(change(&before, &after)).body;
    assert!(
        body.contains(
            "The last said: error: ?b?unable?/b? to download 'https://cache.example/x.narinfo'."
        ),
        "a tool's last words lost their address, or were sent as markup: {body}"
    );
}

// A hold keeps the next pass off for as long as it stands, so a
// critically full disk whose pass gave way to one isn't said to need
// nothing: its person is asked for help meanwhile, as after a pass
// that ran out while the store is listed again.
#[test]
fn a_pass_that_gave_way_on_a_critically_full_disk_still_asks_for_help() {
    let gave = LastPass {
        gave_way: Some("the writers' hold /run/holds/build keeps".to_owned()),
        ..pass(3.0, Band::CriticallyFull, "stopped", 0)
    };
    let told = standing(&status(&[("/", Band::CriticallyFull, 20)], Some(gave)))
        .expect("a pass that gave way on a critically full disk");
    assert_eq!(
        (told.body.as_str(), told.urgency),
        (
            "Nothing cleared, and only 20.0 GiB is free. The guard comes back to this disk \
             after what its pass gave way to: the writers' hold /run/holds/build keeps. Delete \
             something you don't need meanwhile; disk-guard plan lists what's left.",
            Urgency::Critical
        ),
        "a critically full disk whose pass gave way was said to need nothing"
    );
}
