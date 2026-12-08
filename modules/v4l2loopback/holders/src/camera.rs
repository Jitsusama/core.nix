//! What sysfs says of a camera: which node a loopback is, whether a USB
//! camera streams, and what it's called.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::holders::text;

/// A node's folder in sysfs.
fn video_folder(sysfs: &Path, node: &Path) -> PathBuf {
    sysfs
        .join("class/video4linux")
        .join(node.file_name().unwrap_or_default())
}

/// The node the source is, or names, once there is one, and of the card
/// when one is asked for, so a node number another camera has since been
/// given isn't taken for this one.
pub fn node_of(sysfs: &Path, source: &Path, card: Option<&str>) -> Option<PathBuf> {
    let node = if source.exists() && !source.is_file() {
        fs::canonicalize(source).ok()?
    } else {
        PathBuf::from(fs::read_to_string(source).ok()?.trim())
    };
    if node.as_os_str().is_empty() || !node.exists() {
        return None;
    }
    if let Some(card) = card {
        let name = fs::read(video_folder(sysfs, &node).join("name")).ok()?;
        if String::from_utf8_lossy(&name).trim() != card {
            return None;
        }
    }
    Some(node)
}

fn attribute(folder: &Path, name: &str) -> Option<String> {
    Some(
        fs::read_to_string(folder.join(name))
            .ok()?
            .trim()
            .to_owned(),
    )
}

/// Whether the node is a loopback's now: sysfs names it, as a virtual
/// device with no hardware `device` under it, as a USB camera has.
pub fn loopback_at(sysfs: &Path, node: &Path) -> bool {
    let folder = video_folder(sysfs, node);
    folder.join("name").exists() && !folder.join("device").exists()
}

/// Whether a USB camera is streaming: one of its video streaming
/// interfaces (class 0e, subclass 02) has an alternate setting other than
/// zero, which uvcvideo picks to start a stream and puts back to stop it.
/// Its interfaces sit beside the one its node's device is. A camera that
/// streams over bulk endpoints stays at zero, so it never counts.
pub fn streams(sysfs: &Path, node: &Path) -> bool {
    let Ok(device) = fs::canonicalize(video_folder(sysfs, node).join("device")) else {
        return false;
    };
    let Some(Ok(interfaces)) = device.parent().map(fs::read_dir) else {
        return false;
    };
    interfaces.flatten().any(|interface| {
        let folder = interface.path();
        folder.is_dir()
            && attribute(&folder, "bInterfaceClass").as_deref() == Some("0e")
            && attribute(&folder, "bInterfaceSubClass").as_deref() == Some("02")
            && attribute(&folder, "bAlternateSetting")
                .and_then(|setting| setting.parse::<u32>().ok())
                .is_some_and(|setting| setting != 0)
    })
}

/// Where the loopback module marks, at boot, each holders file's name its
/// loopbacks write in the folder: a folder every reader of the cameras'
/// files passes over, as its name begins with a dot.
pub const CLAIMED: &str = ".claimed";

/// Whether a loopback claims the name in the folder. A mark that can't be
/// read for any reason but its absence counts as a claim, since writing
/// over a loopback's file would empty it and read its camera as off.
fn claimed(folder: &Path, name: &OsString) -> bool {
    !matches!(
        fs::symlink_metadata(folder.join(CLAIMED).join(name)),
        Err(error) if error.kind() == io::ErrorKind::NotFound
    )
}

/// A USB camera's file, and the name it gave way to, if it gave way.
#[derive(Debug, PartialEq, Eq)]
pub struct CameraFile {
    pub path: PathBuf,
    pub gave_way_to: Option<OsString>,
}

/// FOLDER/<the camera's name>, as its driver gives it, made a single plain
/// file name. Where a loopback claims that name, as a second camera of the
/// model a relay shares would, or one whose product is called as a
/// loopback's file is, it's FOLDER/<the name> (<its node>) instead, so
/// the two never write one file; a camera whose name nothing claims keeps
/// the file it always had. A camera that gives no name is called by its
/// node, which a loopback's file may be called too, so it gives way the
/// same. Refused, if a loopback claims both.
pub fn camera_file(sysfs: &Path, node: &Path, folder: &Path) -> io::Result<CameraFile> {
    let name = fs::read(video_folder(sysfs, node).join("name"))?;
    let called = text(&name).replace('/', "-");
    let called = called.trim_start_matches('.');
    let node_name = node.file_name().unwrap_or_default();
    let called = if called.is_empty() {
        node_name.to_owned()
    } else {
        OsString::from(called)
    };
    if !claimed(folder, &called) {
        return Ok(CameraFile {
            path: folder.join(&called),
            gave_way_to: None,
        });
    }
    let mut apart = called.clone();
    apart.push(" (");
    apart.push(node_name);
    apart.push(")");
    if claimed(folder, &apart) {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            // Quoted, since a USB camera names itself.
            format!(
                "a loopback claims both {:?} and {:?}",
                called.to_string_lossy(),
                apart.to_string_lossy()
            ),
        ));
    }
    Ok(CameraFile {
        path: folder.join(apart),
        gave_way_to: Some(called),
    })
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};

    /// A folder of the test's own, gone when it is.
    pub struct Scratch(PathBuf);

    impl std::ops::Deref for Scratch {
        type Target = Path;
        fn deref(&self) -> &Path {
            &self.0
        }
    }

    impl AsRef<Path> for Scratch {
        fn as_ref(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// A new, empty folder under the temporary one, named for `name`,
    /// that no other asker holds: the first of its numbered names that
    /// nothing has yet. It is only ever made, never cleared first, so
    /// two cases that ask by one name, as a camera's and a process's
    /// both did by `nameless`, each get their own, and neither takes
    /// the other's files away while it reads them. A number freed is
    /// given out again, so a folder is removed once, by its `Scratch`.
    fn own_folder(name: &str) -> PathBuf {
        let temp = std::env::temp_dir();
        fs::create_dir_all(&temp).unwrap();
        let own = std::process::id();
        (0_u32..)
            .find_map(|turn| {
                let root = temp.join(format!("holders-{name}-{own}-{turn}"));
                match fs::create_dir(&root) {
                    Ok(()) => Some(root),
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => None,
                    Err(error) => panic!("{} couldn't be made: {error}", root.display()),
                }
            })
            .expect("a numbered name no folder holds")
    }

    pub fn scratch(name: &str) -> Scratch {
        Scratch(own_folder(name))
    }

    #[test]
    fn two_folders_asked_by_one_name_are_each_their_own() {
        let first = scratch("one-name");
        fs::write(first.join("kept"), "").unwrap();
        let second = scratch("one-name");
        assert_ne!(&*first, &*second, "two askers were given one folder");
        assert!(
            first.join("kept").exists(),
            "making the second folder cleared the first"
        );
        let ended = second.to_path_buf();
        drop(second);
        assert!(!ended.exists(), "a folder outlived its asker");
        assert!(
            first.join("kept").exists(),
            "the second folder's end took the first away"
        );
    }

    #[test]
    fn folders_asked_at_once_by_one_name_are_each_their_own() {
        let asked: Vec<_> = (0..16)
            .map(|_| std::thread::spawn(|| scratch("at-once")))
            .collect();
        let held: Vec<Scratch> = asked
            .into_iter()
            .map(|asker| asker.join().unwrap())
            .collect();
        let own: std::collections::HashSet<&Path> = held.iter().map(|folder| &**folder).collect();
        assert_eq!(own.len(), held.len(), "two askers were given one folder");
        assert!(
            held.iter().all(|folder| folder.is_dir()),
            "a folder given out isn't there"
        );
    }

    /// A USB camera as sysfs shows one, with its control interface (which
    /// the node's device is), a streaming interface, and an audio interface
    /// that has an alternate setting of its own.
    pub struct Camera {
        pub root: Scratch,
        pub sysfs: PathBuf,
        pub node: PathBuf,
        usb: PathBuf,
    }

    impl Camera {
        /// The camera, in a scratch folder named for the test.
        pub fn new(test: &str, name: &str) -> Self {
            let root = scratch(test);
            let sysfs = root.join("sys");
            let usb = sysfs.join("devices/usb2/2-1");
            // Its bus and its number on it, as uvcvideo names its counts.
            fs::create_dir_all(&usb).unwrap();
            fs::write(usb.join("busnum"), "2\n").unwrap();
            fs::write(usb.join("devnum"), "7\n").unwrap();
            for (interface, class, sub, number) in [
                ("2-1:1.0", "0e", "01", "00"),
                // In hex, as sysfs gives it, so a reading in decimal fails.
                ("2-1:1.1", "0e", "02", "0a"),
                ("2-1:1.4", "01", "02", "04"),
            ] {
                let folder = usb.join(interface);
                fs::create_dir_all(&folder).unwrap();
                fs::write(folder.join("bInterfaceNumber"), format!("{number}\n")).unwrap();
                fs::write(folder.join("bInterfaceClass"), format!("{class}\n")).unwrap();
                fs::write(folder.join("bInterfaceSubClass"), format!("{sub}\n")).unwrap();
                fs::write(folder.join("bAlternateSetting"), " 0\n").unwrap();
            }
            let video = sysfs.join("class/video4linux/video0");
            fs::create_dir_all(&video).unwrap();
            symlink(usb.join("2-1:1.0"), video.join("device")).unwrap();
            fs::write(video.join("name"), format!("{name}\n")).unwrap();
            // The node stands in as a folder: it exists and isn't a file,
            // which is all that's asked of it before it's watched.
            let node = root.join("dev/video0");
            fs::create_dir_all(&node).unwrap();
            Self {
                root,
                sysfs,
                node,
                usb,
            }
        }

        pub fn alternate(&self, interface: &str, setting: u32) {
            let path = self.usb.join(interface).join("bAlternateSetting");
            fs::write(path, format!("{setting:2}\n")).unwrap();
        }
    }

    #[test]
    fn an_idle_camera_isnt_streaming() {
        let camera = Camera::new("idle", "MX Brio 705 for Business");
        assert!(
            !streams(&camera.sysfs, &camera.node),
            "a camera with every interface at setting 0 was said to stream"
        );
    }

    #[test]
    fn a_streaming_interface_with_an_alternate_setting_streams() {
        let camera = Camera::new("streaming", "MX Brio 705 for Business");
        camera.alternate("2-1:1.1", 9);
        assert!(
            streams(&camera.sysfs, &camera.node),
            "its video streaming interface at setting 9 wasn't said to stream"
        );
        camera.alternate("2-1:1.1", 0);
        assert!(
            !streams(&camera.sysfs, &camera.node),
            "it was still said to stream once its interface went back to setting 0"
        );
    }

    #[test]
    fn only_a_video_streaming_interface_counts() {
        let camera = Camera::new("audio", "MX Brio 705 for Business");
        camera.alternate("2-1:1.4", 1);
        assert!(
            !streams(&camera.sysfs, &camera.node),
            "an audio interface's alternate setting was taken as the camera streaming"
        );
    }

    #[test]
    fn a_camera_gone_from_sysfs_isnt_streaming() {
        let camera = Camera::new("gone", "MX Brio 705 for Business");
        assert!(
            !streams(&camera.sysfs, &camera.root.join("dev/video9")),
            "a node sysfs doesn't hold was said to stream"
        );
    }

    #[test]
    fn the_file_is_named_for_the_camera() {
        let camera = Camera::new("named", "MX Brio 705 for Business");
        assert_eq!(
            camera_file(
                &camera.sysfs,
                &camera.node,
                Path::new("/run/camera-holders")
            )
            .unwrap(),
            CameraFile {
                path: PathBuf::from("/run/camera-holders/MX Brio 705 for Business"),
                gave_way_to: None,
            }
        );
    }

    /// A holders folder in the camera's scratch, with these names claimed.
    fn claiming(camera: &Camera, names: &[&str]) -> PathBuf {
        let folder = camera.root.join("camera-holders");
        fs::create_dir_all(folder.join(CLAIMED)).unwrap();
        for name in names {
            fs::write(folder.join(CLAIMED).join(name), "").unwrap();
        }
        folder
    }

    #[test]
    fn a_name_a_loopback_claims_is_given_way_to() {
        let camera = Camera::new("claimed", "MX Brio 705 for Business");
        let folder = claiming(&camera, &["MX Brio 705 for Business", "camera"]);
        let node = camera.node.file_name().unwrap().to_string_lossy();
        assert_eq!(
            camera_file(&camera.sysfs, &camera.node, &folder).unwrap(),
            CameraFile {
                path: folder.join(format!("MX Brio 705 for Business ({node})")),
                gave_way_to: Some("MX Brio 705 for Business".into()),
            }
        );
    }

    #[test]
    fn a_name_only_another_loopback_claims_is_kept() {
        let camera = Camera::new("unclaimed", "Webcam 2.0");
        let folder = claiming(&camera, &["MX Brio 705 for Business", "camera"]);
        assert_eq!(
            camera_file(&camera.sysfs, &camera.node, &folder).unwrap(),
            CameraFile {
                path: folder.join("Webcam 2.0"),
                gave_way_to: None,
            }
        );
    }

    #[test]
    fn a_claim_mark_that_cant_be_read_is_a_claim() {
        // A folder of marks that can't be searched, and a file where the
        // folder would be, each fail the look for a reason but absence.
        let camera = Camera::new("unreadable-claim", "MX Brio 705 for Business");
        let barred = claiming(&camera, &[]);
        fs::set_permissions(barred.join(CLAIMED), fs::Permissions::from_mode(0o000)).unwrap();
        let given = camera_file(&camera.sysfs, &camera.node, &barred);
        fs::set_permissions(barred.join(CLAIMED), fs::Permissions::from_mode(0o755)).unwrap();
        let refused = given.expect_err("marks that can't be read weren't taken as claims");
        assert_eq!(
            refused.kind(),
            io::ErrorKind::AlreadyExists,
            "marks that can't be read were taken as something else"
        );
        let folder = camera.root.join("not-a-folder");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join(CLAIMED), "").unwrap();
        let refused = camera_file(&camera.sysfs, &camera.node, &folder)
            .expect_err("a file where the marks would be wasn't taken as a claim");
        assert_eq!(
            refused.kind(),
            io::ErrorKind::AlreadyExists,
            "a file where the marks would be was taken as something else"
        );
    }

    #[test]
    fn a_nameless_camera_gives_way_to_a_loopback_called_as_its_node() {
        let camera = Camera::new("nameless", " ");
        let node = camera
            .node
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let folder = claiming(&camera, &[&node]);
        assert_eq!(
            camera_file(&camera.sysfs, &camera.node, &folder).unwrap(),
            CameraFile {
                path: folder.join(format!("{node} ({node})")),
                gave_way_to: Some(node.clone().into()),
            }
        );
    }

    #[test]
    fn a_camera_whose_both_names_are_claimed_is_refused() {
        let camera = Camera::new("both", "camera");
        let node = camera.node.file_name().unwrap().to_string_lossy();
        let folder = claiming(&camera, &["camera", &format!("camera ({node})")]);
        let refused = camera_file(&camera.sysfs, &camera.node, &folder).unwrap_err();
        assert_eq!(refused.kind(), io::ErrorKind::AlreadyExists);
    }

    #[test]
    fn a_name_is_made_a_plain_file_name() {
        let camera = Camera::new("plain", "../Cam/Era\x07");
        assert_eq!(
            camera_file(
                &camera.sysfs,
                &camera.node,
                Path::new("/run/camera-holders")
            )
            .unwrap()
            .path,
            Path::new("/run/camera-holders/-Cam-Era?")
        );
    }

    #[test]
    fn a_loopback_counts_only_under_its_cards_name() {
        let camera = Camera::new("card", "Stand-in");
        let named = camera.root.join("device");
        fs::write(&named, format!("{}\n", camera.node.display())).unwrap();
        assert_eq!(
            node_of(&camera.sysfs, &named, None),
            Some(camera.node.clone())
        );
        assert_eq!(
            node_of(&camera.sysfs, &named, Some("Stand-in")),
            Some(camera.node.clone())
        );
        assert_eq!(node_of(&camera.sysfs, &named, Some("Other")), None);
        fs::write(&named, "/dev/video-not-yet\n").unwrap();
        assert_eq!(node_of(&camera.sysfs, &named, None), None);
        assert_eq!(
            node_of(&camera.sysfs, &camera.root.join("nothing"), None),
            None
        );
    }
}
