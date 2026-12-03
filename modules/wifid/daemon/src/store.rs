//! Where saved networks are kept. Nix declares some, in networkd's own
//! directory under /etc, which wifid only reads. The launcher saves the rest
//! in wifid's state directory, each one only what's its own, and wifid
//! writes networkd's file for each in /run, laid over the Wi-Fi defaults, so
//! a change to the defaults reaches every saved network.
//!
//! Long because its cases, over half of it, stay beside the private
//! files they prove, as every module in wifid keeps them.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use crate::network::Network;
use crate::syntax::Document;

pub struct Store {
    /// Where Nix declares networks: /etc/systemd/network.
    pub declared: PathBuf,
    /// Where the launcher's networks are kept: /var/lib/wifid/networks.
    pub saved: PathBuf,
    /// Where networkd reads what wifid writes: /run/systemd/network.
    pub runtime: PathBuf,
    /// The file every Wi-Fi network starts from: 90-wifi.network.
    pub defaults: PathBuf,
}

/// A saved network, and where it's kept.
#[derive(Debug, PartialEq)]
pub struct Saved {
    pub network: Network,
    pub file: PathBuf,
    /// Whether Nix declares it, so that only a rebuild changes it.
    pub declared: bool,
}

#[derive(Debug)]
pub enum Failure {
    /// Nix declares the network, so only a rebuild changes it.
    Declared,
    NotSaved,
    /// The network's value of this key is one its file can't keep
    /// (`Network::unwritable`).
    Unwritable(&'static str),
    Io(io::Error),
}

impl From<io::Error> for Failure {
    fn from(error: io::Error) -> Failure {
        Failure::Io(error)
    }
}

/// How every file wifid gives networkd starts, which is how it knows its
/// own from anyone else's in /run.
const WRITTEN: &str = "# Written by wifid from";

/// What the store holds.
#[derive(Debug, Default, PartialEq)]
pub struct Listing {
    pub saved: Vec<Saved>,
    /// Files that claim to be a saved network but can't be joined, and why.
    pub unreadable: Vec<(PathBuf, String)>,
}

impl Store {
    /// Every saved network: Nix's, then the launcher's, each in the order
    /// of their files.
    pub fn networks(&self) -> io::Result<Listing> {
        let mut listing = Listing::default();
        for (directory, declared) in [(&self.declared, true), (&self.saved, false)] {
            for file in network_files(directory)? {
                let network = fs::read_to_string(&file)
                    .map_err(|error| error.to_string())
                    .and_then(|text| Document::parse(&text).map_err(|m| m.to_string()))
                    .and_then(|document| Network::read(&document).map_err(|u| u.0));
                match network {
                    Ok(Some(network)) => listing.saved.push(Saved {
                        network,
                        file,
                        declared,
                    }),
                    Ok(None) => {}
                    Err(why) => listing.unreadable.push((file, why)),
                }
            }
        }
        Ok(listing)
    }

    /// Keeps the network, or what's changed about it, and gives networkd
    /// its file.
    pub fn save(&self, network: &Network) -> Result<(), Failure> {
        if let Some(key) = network.unwritable() {
            return Err(Failure::Unwritable(key));
        }
        let (file, mut own) = match self.find(&network.name)? {
            Some(saved) if saved.declared => return Err(Failure::Declared),
            Some(saved) => {
                let own = read(&saved.file)?;
                (saved.file, own)
            }
            None => (self.new_file(&network.name), Document::default()),
        };
        network.write_into(&mut own);
        replace(&file, &own.render())?;
        Ok(self.give_networkd(&file, &own)?)
    }

    /// Gives networkd the file for every launcher network as it stands,
    /// as wifid does when it starts, so the defaults changing or a file
    /// edited by hand reach networkd, and takes away the files it wrote
    /// for networks that have gone since.
    pub fn give_networkd_all(&self) -> io::Result<()> {
        let launchers: Vec<PathBuf> = self
            .networks()?
            .saved
            .into_iter()
            .filter(|saved| !saved.declared)
            .map(|saved| saved.file)
            .collect();
        let given: Vec<PathBuf> = launchers
            .iter()
            .map(|f| self.given_to_networkd(f))
            .collect();
        for file in network_files(&self.runtime)? {
            // A file that isn't text isn't one wifid wrote.
            let ours = fs::read_to_string(&file).is_ok_and(|text| text.starts_with(WRITTEN));
            if ours && !given.contains(&file) {
                fs::remove_file(file)?;
            }
        }
        for file in launchers {
            self.give_networkd(&file, &read(&file)?)?;
        }
        Ok(())
    }

    /// Takes away a network the launcher saved, with the password the
    /// launcher sealed beside it, and hands it back.
    pub fn forget(&self, name: &str) -> Result<Network, Failure> {
        let saved = self.launchers(name)?;
        fs::remove_file(&saved.file)?;
        // A file networkd was never given is as forgotten as can be.
        match fs::remove_file(self.given_to_networkd(&saved.file)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error.into()),
            _ => {}
        }
        if let Some(secret) = &saved.network.secret {
            self.let_go_of_password(secret)?;
        }
        Ok(saved.network)
    }

    /// Trusts the network, or stops trusting it, and gives networkd its file.
    pub fn trust(&self, name: &str, trusted: bool) -> Result<(), Failure> {
        let mut network = self.launchers(name)?.network;
        network.trusted = trusted;
        self.save(&network)
    }

    /// Where the launcher keeps a network's sealed password: beside its
    /// file and named for it, since the vault opens the password only under
    /// the name it was sealed with. Refuses a network Nix declares, and one
    /// `save` would refuse as unwritable once it names this file, so no
    /// password is sealed for a file that will never be written: a file
    /// named by hand can make a password's path one its network's file
    /// can't keep, as its old one could be.
    pub fn password_file(&self, network: &Network) -> Result<PathBuf, Failure> {
        let sealed = self.file_for(network)?.with_extension("sealed");
        let named = Network {
            secret: Some(sealed.clone()),
            ..network.clone()
        };
        if let Some(key) = named.unwritable() {
            return Err(Failure::Unwritable(key));
        }
        Ok(sealed)
    }

    /// The file `save` keeps the network in: the one saved under its name,
    /// or a new one named for it. Refuses a network Nix declares.
    pub fn file_for(&self, network: &Network) -> Result<PathBuf, Failure> {
        match self.find(&network.name)? {
            Some(saved) if saved.declared => Err(Failure::Declared),
            Some(saved) => Ok(saved.file),
            None => Ok(self.new_file(&network.name)),
        }
    }

    /// Keeps a sealed password, readable by wifid alone, whole or not at
    /// all, and on the disk by the time this returns.
    pub fn keep_password(file: &Path, sealed: &str) -> io::Result<()> {
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        let partial = file.with_file_name(format!(".{name}.partial"));
        let mut written = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&partial)?;
        written.write_all(sealed.as_bytes())?;
        // A partial file left by a wifid that stopped part-way keeps the
        // mode it was made with, which mode() above doesn't change.
        fs::set_permissions(&partial, fs::Permissions::from_mode(0o600))?;
        written.sync_all()?;
        fs::rename(&partial, file)?;
        sync_folder(file)
    }

    /// Takes away a password the launcher kept, once no network names it.
    /// One anywhere else is Nix's, or its secrets manager's, and stays.
    pub fn let_go_of_password(&self, file: &Path) -> io::Result<()> {
        if file.parent() != Some(&self.saved) {
            return Ok(());
        }
        // Two files copied by hand can name one password, and moving or
        // forgetting one network mustn't leave the other naming nothing.
        let mut named = self.networks()?.saved.into_iter();
        if named.any(|one| one.network.secret.as_deref() == Some(file)) {
            return Ok(());
        }
        match fs::remove_file(file) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    /// The network of that name the launcher saved, refusing one Nix
    /// declares.
    fn launchers(&self, name: &str) -> Result<Saved, Failure> {
        let saved = self.find(name)?.ok_or(Failure::NotSaved)?;
        if saved.declared {
            return Err(Failure::Declared);
        }
        Ok(saved)
    }

    /// The network of that name. Nix's comes first, so when both have one,
    /// Nix's is the one joined and the launcher can't change it.
    fn find(&self, name: &str) -> io::Result<Option<Saved>> {
        let listing = self.networks()?;
        Ok(listing
            .saved
            .into_iter()
            .find(|saved| saved.network.name == name))
    }

    /// A file for a network not saved before, named for it, and numbered
    /// when another network's name makes the same file name. Its file for
    /// networkd mustn't share a name with one of Nix's either, since
    /// networkd would read Nix's in its place.
    fn new_file(&self, name: &str) -> PathBuf {
        let slug = slug(name);
        let mut file = self.saved.join(format!("{slug}.network"));
        for n in 2.. {
            let given = self.given_to_networkd(&file);
            let nix = self.declared.join(given.file_name().unwrap_or_default());
            if !file.exists() && !nix.exists() {
                break;
            }
            file = self.saved.join(format!("{slug}-{n}.network"));
        }
        file
    }

    /// The file networkd reads for a network the launcher saved.
    fn given_to_networkd(&self, file: &Path) -> PathBuf {
        let stem = file.file_stem().unwrap_or_default().to_string_lossy();
        self.runtime.join(format!("50-wifi-{stem}.network"))
    }

    fn give_networkd(&self, file: &Path, own: &Document) -> io::Result<()> {
        let header = format!(
            "{WRITTEN} {}, laid over {}.\n\
             # Change that file, not this one: wifid writes this one again.\n",
            file.display(),
            self.defaults.display(),
        );
        let laid = own.laid_over(&read(&self.defaults)?);
        replace(&self.given_to_networkd(file), &(header + &laid.render()))
    }
}

fn network_files(directory: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files: Vec<PathBuf> = fs::read_dir(directory)?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<io::Result<_>>()?;
    files.retain(|file| file.extension().is_some_and(|e| e == "network"));
    files.sort();
    Ok(files)
}

fn read(file: &Path) -> io::Result<Document> {
    Document::parse(&fs::read_to_string(file)?).map_err(|malformed| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{}, {malformed}", file.display()),
        )
    })
}

/// Writes the file whole or not at all, so networkd never reads half of one.
/// networkd doesn't run as root, so the file is made readable by everyone
/// whatever wifid's umask, which keeps everything else it writes to itself.
/// A file that already says this, readable, is left as it is, so networkd
/// doesn't take an unchanged file for a new one.
fn replace(file: &Path, text: &str) -> io::Result<()> {
    let readable = |file| fs::metadata(file).is_ok_and(|m| m.permissions().mode() & 0o777 == 0o644);
    if readable(file) && fs::read(file).is_ok_and(|held| held == text.as_bytes()) {
        return Ok(());
    }
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    let partial = file.with_file_name(format!(".{name}.partial"));
    fs::write(&partial, text)?;
    fs::set_permissions(&partial, fs::Permissions::from_mode(0o644))?;
    // On the disk before it takes the old one's place, so a power cut
    // leaves one or the other whole.
    fs::File::open(&partial)?.sync_all()?;
    fs::rename(&partial, file)?;
    sync_folder(file)
}

/// Puts what's been renamed into the file's folder on the disk.
fn sync_folder(file: &Path) -> io::Result<()> {
    let folder = file
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty());
    fs::File::open(folder.unwrap_or(Path::new(".")))?.sync_all()
}

/// A file name for a network: its name in lower case, with a dash for
/// anything that isn't a letter or a digit.
fn slug(name: &str) -> String {
    let mut slug = String::new();
    for c in name.chars().flat_map(char::to_lowercase) {
        if c.is_alphanumeric() {
            slug.push(c);
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    slug.truncate(slug.trim_end_matches('-').len());
    if slug.is_empty() {
        slug.push_str("network");
    }
    slug
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::MetadataExt;

    use tempfile::TempDir;

    use super::*;
    use crate::network::{Address, Security};

    const DEFAULTS: &str = "[Match]\nType=wlan\n\n[Network]\nDHCP=yes\nMulticastDNS=no\n";

    /// A store in a directory of its own, with the defaults in place.
    fn store() -> (TempDir, Store) {
        let root = TempDir::new().unwrap();
        let store = Store {
            declared: root.path().join("etc"),
            saved: root.path().join("var"),
            runtime: root.path().join("run"),
            defaults: root.path().join("etc/90-wifi.network"),
        };
        for directory in [&store.declared, &store.saved, &store.runtime] {
            fs::create_dir(directory).unwrap();
        }
        fs::write(&store.defaults, DEFAULTS).unwrap();
        (root, store)
    }

    fn lantern() -> Network {
        Network {
            name: "Lantern".to_string(),
            security: Security::Personal,
            secret: Some(PathBuf::from("/var/lib/wifid/secrets/lantern")),
            priority: 0,
            hidden: false,
            address: Address::Network,
            trusted: true,
            account: None,
        }
    }

    #[test]
    fn a_network_saved_from_the_launcher_is_kept_and_listed() {
        let (_root, store) = store();

        store.save(&lantern()).unwrap();

        assert_eq!(
            store.networks().unwrap().saved,
            vec![Saved {
                network: lantern(),
                file: store.saved.join("lantern.network"),
                declared: false,
            }]
        );
    }

    #[test]
    fn a_network_whose_name_holds_a_line_break_gives_networkd_no_file() {
        let (_root, store) = store();
        let forging = Network {
            name: "Lantern\n[Network]\nDNS=192.0.2.1".to_string(),
            ..lantern()
        };

        let refused = store.save(&forging);

        assert!(
            matches!(refused, Err(Failure::Unwritable("SSID"))),
            "{refused:?}"
        );
        for directory in [&store.saved, &store.runtime] {
            let written: Vec<_> = fs::read_dir(directory).unwrap().collect();
            assert!(written.is_empty(), "{directory:?} holds {written:?}");
        }
    }

    #[test]
    fn a_network_whose_name_holds_a_line_break_is_given_no_password_file() {
        let (_root, store) = store();
        let forging = Network {
            name: "Lantern\n[Network]\nDNS=192.0.2.1".to_string(),
            ..lantern()
        };

        let refused = store.password_file(&forging);

        assert!(
            matches!(refused, Err(Failure::Unwritable("SSID"))),
            "{refused:?}"
        );
    }

    // A file named by hand can hold a control character the network's
    // own values don't, and the password kept beside it would be named
    // in the network's file by that path, which the file can't keep.
    #[test]
    fn a_network_in_a_file_its_password_s_path_can_t_be_kept_in_is_given_none() {
        let (_root, store) = store();
        let mut file = Document::default();
        lantern().write_into(&mut file);
        fs::write(store.saved.join("lan\u{7}tern.network"), file.render()).unwrap();

        let refused = store.password_file(&lantern());

        assert!(
            matches!(refused, Err(Failure::Unwritable("Secret"))),
            "{refused:?}"
        );
    }

    #[test]
    fn a_new_network_s_password_is_kept_beside_where_its_file_will_be() {
        let (_root, store) = store();

        let file = store.password_file(&lantern()).unwrap();
        Store::keep_password(&file, "sealed").unwrap();
        store
            .save(&Network {
                secret: Some(file.clone()),
                ..lantern()
            })
            .unwrap();

        assert_eq!(file, store.saved.join("lantern.sealed"));
        assert_eq!(fs::read_to_string(&file).unwrap(), "sealed");
        assert_eq!(
            fs::metadata(&file).unwrap().permissions().mode() & 0o777,
            0o600
        );
        let network = store.saved.join("lantern.network");
        assert!(network.exists(), "the network's file wasn't saved");
    }

    #[test]
    fn a_saved_network_s_password_is_kept_where_its_file_is() {
        let (_root, store) = store();
        let taken = Network {
            name: "lantern!".into(),
            ..lantern()
        };
        store.save(&taken).unwrap();
        store.save(&lantern()).unwrap();

        let file = store.password_file(&lantern()).unwrap();

        assert_eq!(file, store.saved.join("lantern-2.sealed"));
    }

    #[test]
    fn a_password_no_network_names_is_let_go_of() {
        let (_root, store) = store();
        let file = store.password_file(&lantern()).unwrap();
        Store::keep_password(&file, "sealed").unwrap();

        store.let_go_of_password(&file).unwrap();

        assert!(!file.exists(), "a password no network names stayed");
    }

    #[test]
    fn a_password_kept_anywhere_else_is_left_alone() {
        let (root, store) = store();
        let elsewhere = root.path().join("lantern");
        fs::write(&elsewhere, "glowing in the dark").unwrap();

        store.let_go_of_password(&elsewhere).unwrap();

        assert!(elsewhere.exists(), "a password kept elsewhere went");
    }

    #[test]
    fn a_password_already_gone_is_let_go_of_quietly() {
        let (_root, store) = store();

        let let_go = store.let_go_of_password(&store.saved.join("lantern.cred"));

        assert!(let_go.is_ok(), "{let_go:?}");
    }

    #[test]
    fn a_password_kept_again_replaces_the_one_before() {
        let (_root, store) = store();
        let file = store.password_file(&lantern()).unwrap();
        Store::keep_password(&file, "before").unwrap();

        Store::keep_password(&file, "after").unwrap();

        assert_eq!(fs::read_to_string(&file).unwrap(), "after");
    }

    #[test]
    fn a_network_nix_declares_keeps_no_password_from_here() {
        let (_root, store) = store();
        fs::write(
            store.declared.join("50-wifi-lantern.network"),
            "[Match]\nSSID=Lantern\n\n[X-WiFi]\nSecurity=personal\n",
        )
        .unwrap();

        let file = store.password_file(&lantern());

        assert!(matches!(file, Err(Failure::Declared)), "{file:?}");
    }

    #[test]
    fn a_network_nix_declares_is_listed_as_declared() {
        let (_root, store) = store();
        let inn = store.declared.join("50-wifi-roadside-inn.network");
        fs::write(
            &inn,
            "[Match]\nSSID=\"Roadside Inn\"\n\n[X-WiFi]\nSecurity=open\n",
        )
        .unwrap();
        fs::write(
            store.declared.join("40-eth0.network"),
            "[Match]\nName=eth0\n",
        )
        .unwrap();

        let networks = store.networks().unwrap().saved;

        assert_eq!(networks.len(), 1);
        assert_eq!(networks[0].network.name, "Roadside Inn");
        assert_eq!(networks[0].file, inn);
        assert!(networks[0].declared, "nix's network wasn't declared");
    }

    #[test]
    fn saving_a_network_again_keeps_what_a_person_added_to_its_file() {
        let (_root, store) = store();
        let home = store.saved.join("home.network");
        fs::write(
            &home,
            "# Mine.\n[Match]\nSSID=Lantern\n\n[Network]\nDNS=10.42.0.53\n\n[X-WiFi]\n",
        )
        .unwrap();

        store.save(&lantern()).unwrap();

        let kept = fs::read_to_string(&home).unwrap();
        assert!(kept.starts_with("# Mine.\n"), "{kept}");
        assert!(
            kept.contains("DNS=10.42.0.53\nMulticastDNS=yes\n"),
            "{kept}"
        );
        let second = store.saved.join("lantern.network");
        assert!(!second.exists(), "saving again wrote a second file");
    }

    #[test]
    fn networks_whose_names_make_the_same_file_name_each_get_their_own() {
        let (_root, store) = store();
        let mut cafe = lantern();
        cafe.name = "Café Wi-Fi".to_string();
        let mut other = lantern();
        other.name = "café wi fi".to_string();

        store.save(&cafe).unwrap();
        store.save(&other).unwrap();

        let files: Vec<PathBuf> = store
            .networks()
            .unwrap()
            .saved
            .into_iter()
            .map(|s| s.file)
            .collect();
        assert_eq!(
            files,
            vec![
                store.saved.join("café-wi-fi-2.network"),
                store.saved.join("café-wi-fi.network")
            ]
        );
        let given = store.runtime.join("50-wifi-café-wi-fi-2.network");
        assert!(given.exists(), "networkd wasn't given the second file");
    }

    #[test]
    fn a_network_nix_declares_cant_be_saved_over() {
        let (_root, store) = store();
        let declared = store.declared.join("50-wifi-lantern.network");
        fs::write(&declared, "[Match]\nSSID=Lantern\n\n[X-WiFi]\n").unwrap();

        let refused = store.save(&lantern());

        assert!(matches!(refused, Err(Failure::Declared)), "{refused:?}");
        let saved = store.saved.join("lantern.network");
        assert!(!saved.exists(), "nix's network was saved over");
    }

    #[test]
    fn starting_up_gives_networkd_every_saved_network_as_its_file_stands() {
        let (_root, store) = store();
        fs::write(
            store.saved.join("home.network"),
            "[Match]\nSSID=Home\n\n[X-WiFi]\n",
        )
        .unwrap();
        store.save(&lantern()).unwrap();
        fs::remove_file(store.saved.join("lantern.network")).unwrap();
        fs::write(
            store.runtime.join("50-wifi-vpn.network"),
            "[Match]\nName=tun0\n",
        )
        .unwrap();

        store.give_networkd_all().unwrap();

        let mut given: Vec<String> = fs::read_dir(&store.runtime)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        given.sort();
        assert_eq!(given, vec!["50-wifi-home.network", "50-wifi-vpn.network"]);
    }

    #[test]
    fn a_file_networkd_already_has_as_written_is_left_as_it_is() {
        let (_root, store) = store();
        store.save(&lantern()).unwrap();
        let given = store.runtime.join("50-wifi-lantern.network");
        let before = fs::metadata(&given).unwrap().ino();

        store.give_networkd_all().unwrap();

        assert_eq!(fs::metadata(&given).unwrap().ino(), before);
    }

    #[test]
    fn a_file_in_networkd_s_directory_that_isnt_text_is_left_alone() {
        let (_root, store) = store();
        store.save(&lantern()).unwrap();
        let foreign = store.runtime.join("60-other.network");
        fs::write(&foreign, [0xff, 0xfe]).unwrap();

        store.give_networkd_all().unwrap();

        assert!(foreign.exists(), "a file that isn't text was taken away");
        let given = store.runtime.join("50-wifi-lantern.network");
        assert!(given.exists(), "networkd's copy of the network went");
    }

    #[test]
    fn a_network_forgotten_is_gone_from_both_places() {
        let (_root, store) = store();
        store.save(&lantern()).unwrap();

        let forgotten = store.forget("Lantern").unwrap();

        assert_eq!(forgotten, lantern());
        assert_eq!(store.networks().unwrap().saved, vec![]);
        let given = store.runtime.join("50-wifi-lantern.network");
        assert!(!given.exists(), "networkd kept the network's file");
    }

    #[test]
    fn a_network_nix_declares_cant_be_forgotten() {
        let (_root, store) = store();
        let inn = store.declared.join("50-wifi-roadside-inn.network");
        fs::write(&inn, "[Match]\nSSID=\"Roadside Inn\"\n\n[X-WiFi]\n").unwrap();

        let refused = store.forget("Roadside Inn");

        assert!(matches!(refused, Err(Failure::Declared)), "{refused:?}");
        assert!(inn.exists(), "forgetting took nix's file away");
    }

    #[test]
    fn a_network_never_saved_cant_be_forgotten() {
        let (_root, store) = store();

        let refused = store.forget("Lantern");
        assert!(matches!(refused, Err(Failure::NotSaved)), "{refused:?}");
    }

    #[test]
    fn forgetting_a_network_takes_away_the_password_sealed_beside_it() {
        let (_root, store) = store();
        let sealed = store.saved.join("lantern.cred");
        fs::write(&sealed, "sealed").unwrap();
        let mut network = lantern();
        network.secret = Some(sealed.clone());
        store.save(&network).unwrap();

        store.forget("Lantern").unwrap();

        assert!(!sealed.exists(), "the sealed password outlived its network");
    }

    #[test]
    fn forgetting_a_network_leaves_a_password_another_network_names() {
        let (_root, store) = store();
        let sealed = store.saved.join("lantern.cred");
        fs::write(&sealed, "sealed").unwrap();
        for name in ["Lantern", "Ember"] {
            let mut network = lantern();
            network.name = name.to_string();
            network.secret = Some(sealed.clone());
            store.save(&network).unwrap();
        }

        store.forget("Lantern").unwrap();

        assert!(sealed.exists(), "Ember's password went with Lantern");
    }

    #[test]
    fn forgetting_a_network_leaves_a_password_kept_elsewhere() {
        let (root, store) = store();
        let elsewhere = root.path().join("lantern-password");
        fs::write(&elsewhere, "hunter2").unwrap();
        let mut network = lantern();
        network.secret = Some(elsewhere.clone());
        store.save(&network).unwrap();

        store.forget("Lantern").unwrap();

        assert!(elsewhere.exists(), "a password kept elsewhere went");
    }

    #[test]
    fn a_network_networkd_was_never_given_is_still_forgotten() {
        let (_root, store) = store();
        store.save(&lantern()).unwrap();
        fs::remove_file(store.runtime.join("50-wifi-lantern.network")).unwrap();

        store.forget("Lantern").unwrap();

        assert_eq!(store.networks().unwrap().saved, vec![]);
    }

    #[test]
    fn trusting_a_network_gives_networkd_its_file_with_multicast_dns() {
        let (_root, store) = store();
        let mut network = lantern();
        network.trusted = false;
        store.save(&network).unwrap();

        store.trust("Lantern", true).unwrap();

        let trusted = store.networks().unwrap().saved[0].network.trusted;
        assert!(trusted, "the network read back untrusted");
        let given = fs::read_to_string(store.runtime.join("50-wifi-lantern.network")).unwrap();
        assert!(given.contains("MulticastDNS=yes"), "{given}");
    }

    #[test]
    fn a_network_no_longer_trusted_is_left_to_the_defaults() {
        let (_root, store) = store();
        store.save(&lantern()).unwrap();

        store.trust("Lantern", false).unwrap();

        let trusted = store.networks().unwrap().saved[0].network.trusted;
        assert!(!trusted, "the network read back trusted");
        let given = fs::read_to_string(store.runtime.join("50-wifi-lantern.network")).unwrap();
        assert!(given.contains("MulticastDNS=no"), "{given}");
    }

    #[test]
    fn a_network_nix_declares_cant_be_trusted_from_here() {
        let (_root, store) = store();
        let inn = store.declared.join("50-wifi-roadside-inn.network");
        fs::write(&inn, "[Match]\nSSID=\"Roadside Inn\"\n\n[X-WiFi]\n").unwrap();

        let refused = store.trust("Roadside Inn", true);

        assert!(matches!(refused, Err(Failure::Declared)), "{refused:?}");
    }

    #[test]
    fn a_network_never_saved_cant_be_trusted() {
        let (_root, store) = store();

        let refused = store.trust("Lantern", true);
        assert!(matches!(refused, Err(Failure::NotSaved)), "{refused:?}");
    }

    #[test]
    fn a_file_that_cant_be_read_is_named_with_the_reason() {
        let (_root, store) = store();
        let hilton = store.saved.join("hilton.network");
        fs::write(&hilton, "[Match]\nSSID=Hilton*\n\n[X-WiFi]\n").unwrap();
        let broken = store.saved.join("broken.network");
        fs::write(&broken, "[Match]\nSSID\n").unwrap();

        let listing = store.networks().unwrap();

        assert_eq!(listing.saved, vec![]);
        assert_eq!(
            listing.unreadable,
            vec![
                (broken, "line 2: a line with no =".to_string()),
                (
                    hilton,
                    "SSID=Hilton* is a pattern, not one network's name".to_string()
                ),
            ]
        );
    }

    #[test]
    fn a_file_that_isnt_text_is_named_and_the_rest_still_listed() {
        let (_root, store) = store();
        let garbled = store.saved.join("garbled.network");
        fs::write(&garbled, [b'[', 0xff, b']']).unwrap();
        store.save(&lantern()).unwrap();

        let listing = store.networks().unwrap();

        let names: Vec<&str> = listing
            .saved
            .iter()
            .map(|s| s.network.name.as_str())
            .collect();
        assert_eq!(names, vec!["Lantern"]);
        assert_eq!(
            listing.unreadable,
            vec![(garbled, "stream did not contain valid UTF-8".to_string())]
        );
    }

    #[test]
    fn networkd_is_given_a_saved_network_laid_over_the_defaults() {
        let (_root, store) = store();

        store.save(&lantern()).unwrap();

        let written = fs::read_to_string(store.runtime.join("50-wifi-lantern.network")).unwrap();
        assert_eq!(
            written,
            format!(
                concat!(
                    "# Written by wifid from {saved}, laid over {defaults}.\n",
                    "# Change that file, not this one: wifid writes this one again.\n",
                    "[Match]\nType=wlan\nSSID=\"Lantern\"\n\n",
                    "[Network]\nDHCP=yes\nMulticastDNS=yes\n\n",
                    "[X-WiFi]\nSecurity=personal\nSecret=/var/lib/wifid/secrets/lantern\n",
                    "Priority=0\nHidden=no\nAddress=network\n",
                ),
                saved = store.saved.join("lantern.network").display(),
                defaults = store.defaults.display(),
            )
        );
    }
}
