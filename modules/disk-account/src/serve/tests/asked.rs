//! Which words it serves a disk by: a mount as the kernel lists it, and
//! the socket it must be given.

use super::*;

/// The kernel's list of mounts on a machine with a disk at `/srv`, a
/// subvolume of it at `/home`, a folder of it bound at `/srv/bound`,
/// another disk at a mount with a space in its name, and one at a
/// mount with a colon in its.
const MOUNTS: &str = "\
36 25 0:32 / /srv rw,relatime shared:1 - btrfs /dev/sda1 rw
37 25 0:32 /@home /home rw,relatime shared:2 - btrfs /dev/sda1 rw
38 25 0:34 / /mnt/with\\040space rw,relatime - ext4 /dev/sdb1 rw
39 36 0:32 /kept /srv/bound rw,relatime shared:3 - btrfs /dev/sda1 rw
40 25 0:35 / /mnt/a:b rw,relatime - ext4 /dev/sdc1 rw
";

fn words(line: &[&str]) -> Vec<String> {
    line.iter().map(|&word| word.to_owned()).collect()
}

/// The socket and the disks `line` has it serve where the kernel lists
/// `MOUNTS`.
fn asked_of(line: &[&str]) -> Result<(PathBuf, Vec<PathBuf>), Failure> {
    let words = words(line);
    let (socket, named) = asked(&words)?;
    let disks = mounts::served(named, &|| Ok(MOUNTS.as_bytes().to_vec()))?;
    Ok((socket, disks))
}

#[test]
fn a_mount_is_what_the_kernel_lists_and_is_keyed_as_the_kernel_spells_it() {
    let found = |word: &str| mounts::mounted(MOUNTS.as_bytes(), word);
    let named = [
        ("/", "/"),
        ("/srv", "/srv"),
        ("/srv/", "/srv"),
        ("/home", "/home"),
        ("/srv/bound", "/srv/bound"),
        ("/mnt/with space", "/mnt/with space"),
    ];
    for (word, mount) in named {
        assert_eq!(
            found(word).map(|mount| mount.display().to_string()),
            Some(mount.to_owned()),
            "{word} names a mount the kernel lists"
        );
    }
    for word in [
        "/srv/folder",
        "/srv/../srv",
        "srv",
        "/mnt",
        "/mnt/with\\040space",
        "",
    ] {
        assert_eq!(found(word), None, "{word:?} names no mount");
    }
    assert_eq!(
        (mounts::mounted(b"", "/"), mounts::mounted(b"", "/srv")),
        (Some(PathBuf::from("/")), None),
        "with no mounts listed only the root is one"
    );
}

#[test]
fn it_serves_a_disk_by_where_it_is_mounted_and_no_folder_within_one() {
    let socket = PathBuf::from("/run/x.sock");
    let serves = |line: &[&str]| asked_of(line).ok();
    assert_eq!(
        serves(&["--socket", "/run/x.sock"]),
        Some((socket.clone(), vec![PathBuf::from("/")])),
        "with no disk named it should serve the root's"
    );
    assert_eq!(
        serves(&["--socket", "/run/x.sock", "/srv/", "/home", "/srv"]),
        Some((socket, vec![PathBuf::from("/srv"), PathBuf::from("/home")])),
        "a mount named twice, however it's spelled, should be served once"
    );
    let refused = [
        vec!["--socket", "/run/x.sock", "/srv/folder"],
        vec!["--socket", "/run/x.sock", "/", "/no/such/mount"],
        vec!["--socket", "/run/x.sock", "relative"],
        vec!["--socket"],
    ];
    for line in refused {
        let exit = asked_of(&line).err().map(|failure| failure.exit);
        assert_eq!(
            exit,
            Some(Exit::Usage),
            "{line:?} should be refused as usage"
        );
    }
    // A mount the kernel lists, and one no watch by place is told of:
    // whoever reads keys ends a key's place at its second colon. The
    // refusal is of the whole line, a mount that would serve included,
    // so it says what to do about the one.
    let colon = asked_of(&["--socket", "/run/x.sock", "/srv", "/mnt/a:b"]).err();
    let said = colon.map(|failure| (failure.exit, failure.what));
    let (names, does) = (
        "/mnt/a:b holds a `:`",
        "mounted at a path with none or left unnamed",
    );
    let told = |what: &String| what.starts_with(names) && what.ends_with(does);
    assert!(
        matches!(&said, Some((Exit::Usage, what)) if told(what)),
        "a mount with a colon in its name should be refused as one, with what to do: {said:?}"
    );
    let unknown = asked_of(&["--socket", "/run/x.sock", "--every"]).err();
    assert_eq!(
        unknown.map(|failure| (failure.exit, failure.what)),
        Some((Exit::Usage, "no option called --every".to_owned())),
        "an option it doesn't take should be refused as one, not as a mount"
    );
}

// Started by hand beside its unit with no socket named, it would put
// one of its own in the place of the socket systemd holds, and every
// page would ask a daemon that goes with the terminal.
#[test]
fn it_takes_no_socket_as_meant() {
    for line in [
        vec![],
        vec!["/srv"],
        vec!["/srv", "--socket", "/run/x.sock"],
    ] {
        let failure = asked_of(&line).err();
        let said = failure.map(|failure| (failure.exit, failure.what));
        assert!(
            matches!(&said, Some((Exit::Usage, what)) if what.contains("needs --socket SOCKET")),
            "{line:?} should be refused for the socket it doesn't name first: {said:?}"
        );
    }
}
