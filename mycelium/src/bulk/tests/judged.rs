//! What the landing end judges before it takes a byte: how full its
//! disk would be, and that the folder a part is to lie in is a real
//! folder, reached through no link and owned as it expects.

use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};

use super::super::ground::Owned;
use super::super::lines::Answered;
use super::{QUEST, Tern, bytes, refused, stream};

// A session's scratch stands on the disk once whole and a part over
// while it is laid, so the first part is judged by all of them and
// the largest again; nothing is staged for a session that is refused.
#[tokio::test]
async fn the_disk_is_read_before_a_sessions_first_part_for_all_its_parts_and_one_more() {
    let tern = Tern::new();
    let (first, second) = (bytes(10), bytes(15));
    let parts = tern.done("kestrel", &[&first, &second]);
    // 600 used and 25 of parts and 15 more: 640 of 1000, past 63%.
    tern.disk_says(600, 1000);

    let why = stream(&tern, "kestrel", async |mut end| {
        refused(end.part(&parts[0]).await)
    })
    .await;

    assert_eq!(
        why,
        "tern's disk is 60% used, and 25 bytes of parts and one part more would take it past \
         63%; free 10 bytes there or carry to another machine",
        "naming the figure that refused it and what would let it through"
    );
    let staged: Vec<_> = fs::read_dir(tern.bulk("kestrel"))
        .expect("the folder is listed")
        .collect();
    assert!(staged.is_empty(), "no byte is staged: {staged:?}");
    // With ten bytes freed it is let through.
    tern.disk_says(590, 1000);
    let landed = stream(&tern, "kestrel", async |mut end| {
        end.whole(&parts[0], &first, 10).await
    })
    .await;
    assert!(matches!(landed, Answered::Landed(_)), "{landed:?}");
}

// A disk that filled since the first part was judged still takes no
// part past the line its keeper never lets a machine cross.
#[tokio::test]
async fn the_disk_is_read_again_at_each_part_for_what_is_left_of_it() {
    let tern = Tern::new();
    let (first, second) = (bytes(10), bytes(15));
    let parts = tern.done("kestrel", &[&first, &second]);
    tern.disk_says(500, 1000);
    stream(&tern, "kestrel", async |mut end| {
        end.whole(&parts[0], &first, 10).await;
        // Five bytes of the second are staged, and the stream ends.
        end.whole(&parts[1], &second[..5], 5).await
    })
    .await;
    // Something else filled it: 695 used and ten to come pass 70%.
    tern.disk_says(695, 1000);

    let why = stream(&tern, "kestrel", async |mut end| {
        refused(end.part(&parts[1]).await)
    })
    .await;

    assert_eq!(
        why,
        format!(
            "tern's disk would pass 70% used by laying {}: it is 69% used with 10 bytes to \
             come; free space there and send again from what is staged",
            parts[1].file
        )
    );
    // What is staged stays, and is gone on from once there is space;
    // a session that holds parts already isn't judged whole again,
    // though all its parts and one more would pass 63% here.
    tern.disk_says(620, 1000);
    let landed = stream(&tern, "kestrel", async |mut end| {
        assert_eq!(end.part(&parts[1]).await, Answered::Staged(5));
        end.whole(&parts[1], &second, 10).await
    })
    .await;
    assert!(matches!(landed, Answered::Landed(_)), "{landed:?}");
}

// The scratch of a quest is its sessions' to write, so a session
// there could set a link where a part is to lie; none is followed.
#[tokio::test]
async fn a_link_where_a_part_is_to_lie_is_refused_and_written_through_never() {
    let held = bytes(1000);
    let elsewhere = tempfile::tempdir().expect("a folder elsewhere");
    let links: [fn(&Tern, &std::path::Path); 3] = [
        |tern, elsewhere| {
            symlink(elsewhere, tern.scratch.join(QUEST).join("bulk")).expect("bulk is a link");
        },
        |tern, elsewhere| {
            fs::create_dir_all(tern.scratch.join(QUEST).join("bulk")).expect("bulk is made");
            symlink(elsewhere, tern.bulk("kestrel")).expect("its folder is a link");
        },
        |tern, elsewhere| {
            fs::create_dir_all(tern.bulk("kestrel")).expect("its folder is made");
            let staged = tern.bulk("kestrel").join("0193-ab.scratch.1.tar.partial");
            symlink(elsewhere.join("staged"), staged).expect("the staged file is a link");
        },
    ];

    for link in links {
        let tern = Tern::new();
        let part = tern.done("kestrel", &[&held]).remove(0);
        link(&tern, elsewhere.path());

        let why = stream(&tern, "kestrel", async |mut end| {
            refused(end.part(&part).await)
        })
        .await;

        assert_eq!(
            why,
            format!(
                "tern lays no part of {QUEST}: a piece of its bulk folder there is a link; \
                 take the link away on tern and send again"
            )
        );
    }
    let written: Vec<_> = fs::read_dir(elsewhere.path())
        .expect("the folder elsewhere is listed")
        .collect();
    assert!(
        written.is_empty(),
        "nothing is written through one: {written:?}"
    );
}

// A session may write no file of its machine's node, yet may give
// one another name where a part is to be staged; a part is added to
// no file that bears two.
#[tokio::test]
async fn a_staged_file_that_bears_another_name_too_is_never_added_to() {
    let tern = Tern::new();
    let held = bytes(1000);
    let part = tern.done("kestrel", &[&held]).remove(0);
    fs::create_dir_all(&tern.state).expect("the node's folder is made");
    let kept = tern.state.join("kept");
    fs::write(&kept, b"kept").expect("a file of the node's own");
    fs::create_dir_all(tern.bulk("kestrel")).expect("its folder is made");
    let staged = tern.bulk("kestrel").join("0193-ab.scratch.1.tar.partial");
    fs::hard_link(&kept, staged).expect("it is named where a part is staged");

    let why = stream(&tern, "kestrel", async |mut end| {
        refused(end.part(&part).await)
    })
    .await;

    assert_eq!(
        why,
        "tern couldn't write 0193-ab.scratch.1.tar (what is staged of it is no plain file of \
         one name); see its bulk folder and send again, which goes on from what is staged"
    );
    assert_eq!(fs::read(&kept).expect("the node's file is read"), b"kept");
}

#[tokio::test]
async fn a_folder_anyone_may_write_is_no_folder_parts_are_laid_in() {
    let tern = Tern::new();
    let held = bytes(1000);
    let part = tern.done("kestrel", &[&held]).remove(0);
    fs::create_dir_all(tern.bulk("kestrel")).expect("its folder is made");
    fs::set_permissions(tern.bulk("kestrel"), fs::Permissions::from_mode(0o777))
        .expect("and opened to all");

    let why = stream(&tern, "kestrel", async |mut end| {
        refused(end.part(&part).await)
    })
    .await;

    assert_eq!(
        why,
        format!(
            "tern lays no part of {QUEST}: its bulk folder there is no folder of the account \
             and group it expects; see its owner, group and mode on tern and send again"
        )
    );
}

// What no case can make without another account: whose the folder
// is. It is the landing end's own or the quest's owner's, in the
// quest's group, and nobody else's to write.
#[test]
fn a_folder_is_as_expected_only_as_the_landing_ends_or_the_quests_in_the_quests_group() {
    let quest = Owned {
        account: 1000,
        group: 990,
        mode: 0o2770,
    };
    let owned = |account, group, mode| Owned {
        account,
        group,
        mode,
    };
    assert!(
        owned(993, 990, 0o2770).as_expected(993, &quest),
        "the landing end's own, in the quest's group"
    );
    assert!(
        owned(1000, 990, 0o2770).as_expected(993, &quest),
        "one the quest's owner made"
    );
    assert!(
        !owned(1001, 990, 0o2770).as_expected(993, &quest),
        "another account's"
    );
    assert!(
        !owned(993, 100, 0o2770).as_expected(993, &quest),
        "one in another group"
    );
    assert!(
        !owned(993, 990, 0o2777).as_expected(993, &quest),
        "one anyone may write"
    );
}
