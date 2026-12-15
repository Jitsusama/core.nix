//! A machine's places for taking builds, in a folder of a test's own:
//! its store and the builds in it, its links and what it kept, and
//! stand-ins for nix that say what they were asked.

use super::*;

/// A store path's hash, as nix spells one: each letter it is written
/// in, once.
pub(super) const HASH: &str = "0123456789abcdfghijklmnpqrsvwxyz";

/// The name of a store's entry called `name`, behind a hash.
pub(super) fn entry(name: &str) -> String {
    format!("{HASH}-{name}")
}

/// Told already that its node takes clients, as a node that has read its
/// store is, so a build's health is timed from the start of its proof.
fn taking_already() -> Arc<tokio::sync::Notify> {
    let taking = Arc::new(tokio::sync::Notify::new());
    taking.notify_one();
    taking
}

/// A machine's places for taking builds, in a folder of the test's own,
/// with how many times its node was asked to restart.
pub(super) struct Stood {
    pub(super) dir: tempfile::TempDir,
    pub(super) given: Given,
    pub(super) restarts: Arc<AtomicUsize>,
}

impl Stood {
    /// What its stand-ins for nix were asked, a line each.
    pub(super) fn asked_of_nix(&self) -> Vec<String> {
        std::fs::read_to_string(self.dir.path().join("asked"))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    /// The path of its store's entry called `name`, behind a hash.
    pub(super) fn path(&self, name: &str) -> PathBuf {
        self.given.store.join(entry(name))
    }

    /// A build in its store named `name`, holding a mycelium to run
    /// where `runs`, which says it knows a take, at revision 1000.
    pub(super) fn build(&self, name: &str, runs: bool) -> PathBuf {
        self.build_at(name, runs, Some("1000\n"))
    }

    /// A build in its store named `name`, as [`Self::build`] makes one,
    /// whose revision file says `revision`, or which holds none.
    pub(super) fn build_at(&self, name: &str, runs: bool, revision: Option<&str>) -> PathBuf {
        let path = self.path(name);
        std::fs::create_dir_all(path.join("bin")).expect("the build is made");
        if let Some(revision) = revision {
            let file = path.join("share/mycelium/revision");
            std::fs::create_dir_all(file.parent().expect("its folder")).expect("its folder");
            std::fs::write(&file, revision).expect("its revision is written");
        }
        if runs {
            crate::stand_in::program(
                &path.join("bin/mycelium"),
                "#!/bin/sh\necho 'ask Hello'\necho 'frame Take'\n",
            );
        }
        path
    }

    /// The folder of its links, made.
    pub(super) fn links(&self) -> &Path {
        std::fs::create_dir_all(&self.given.links).expect("its links");
        &self.given.links
    }

    /// What its link names.
    pub(super) fn linked(&self) -> Option<PathBuf> {
        std::fs::read_link(self.given.links.join(pointed::LINK)).ok()
    }

    /// Its `taken` fact.
    pub(super) fn fact(&self) -> Option<Value> {
        last(&self.given.kept)
    }
}

/// A machine's places, with stand-ins for nix that say what they were
/// asked: its `nix-store` fetches any path but one naming `unfetched`,
/// making the root it is asked to hold one by, and its `nix` finds any
/// signed but one naming `unsigned`, each refusing in words of its
/// own. Its `nix-store` fetches a path naming `slow`, held apart for
/// its check, only once its fifo `held` has been written and let go,
/// and roots it after without a wait; one naming `tardy` it holds as
/// the build taken only once that fifo has; and it refuses to hold a
/// path naming `unheld` as the build before another, and one naming
/// `unrooted` as the build taken. Its
/// `nix` finds a path naming `stranger` signed by a key it trusts, and
/// not by the one key it is asked of alone, the node's own. It
/// describes a path naming `added` as content-addressed, as an older
/// nix writes it, and any other as signed, as a newer one does, its
/// hash `sha256-AAAA`; but the hash of a path naming `unhashed` it
/// spells as an older nix does, and one naming `unspelled` as no word.
///
/// Asked what a path needs, its `nix-store` says the lines of its file
/// `needs`, or the path alone where there is none; asked what the
/// running system needs, the lines of its file `system`, and refuses
/// where there is none. Its `nix`, asked of a path and all it needs,
/// finds unsigned whichever of `needs` names `unsigned`, and asked of
/// paths alone, whichever of them does.
///
/// Its node runs a build of its own store that says revision 999, as a
/// node must say one to take any: older than each build a case takes.
pub(super) fn stood() -> Stood {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let at = |name: &str| dir.path().join(name);
    let asked = at("asked").display().to_string();
    let held = at("held").display().to_string();
    let needs = at("needs").display().to_string();
    let system = at("system").display().to_string();
    crate::stand_in::program(
        &at("nix-store"),
        &format!(
            "#!/bin/sh\necho \"nix-store $*\" >> '{asked}'\nfor last; do :; done\n\
             case \"$*\" in *unfetched*) \
             echo 'warning: trying the cache' >&2; \
             echo \"error: path '$last' is required, but there is no substituter that can \
             build it\" >&2; exit 1;; \
             *mycelium.before*unheld*|*mycelium.taken*unrooted*) \
             echo \"error: path '$last' can't be held\" >&2; exit 1;; \
             *mycelium.fetched*slow*|*mycelium.taken*tardy*) cat '{held}' > /dev/null;; esac\n\
             case \"$1\" in --add-root) ln -sfn \"$last\" \"$2\";; esac\n\
             case \"$1 $last\" in '--query /run/current-system') \
             cat '{system}' 2> /dev/null || {{ \
             echo \"error: path '$last' is not in the Nix store\" >&2; exit 1; }};; \
             --query*) cat '{needs}' 2> /dev/null || echo \"$last\";; esac\n"
        ),
    );
    crate::stand_in::program(
        &at("nix"),
        &format!(
            "#!/bin/sh\necho \"nix $*\" >> '{asked}'\ncase \"$*\" in \
             *trusted-public-keys*stranger*) \
             echo \"error: path '${{11}}' is untrusted\" >&2; exit 1;; \
             *trusted-public-keys*) ;; \
             *--recursive*unsigned*) \
             echo \"error: path '$6' is untrusted\" >&2; exit 1;; \
             *--recursive*) for need in $(cat '{needs}' 2> /dev/null); do \
             case \"$need\" in *unsigned*) \
             echo \"error: path '$need' is untrusted\" >&2; exit 1;; esac; done;; \
             store\\ verify*unsigned*) for one; do case \"$one\" in *unsigned*) \
             echo \"error: path '$one' is untrusted\" >&2;; esac; done; exit 1;; \
             path-info*unhashed*) printf '{{\"%s\":{{\"narHash\":\"sha256:1bbb\",\
             \"ca\":null}}}}\\n' \"$3\";; \
             path-info*unspelled*) printf '{{\"%s\":{{\"narHash\":{{\"algorithm\":\
             \"sha256\"}},\"ca\":null}}}}\\n' \"$3\";; \
             path-info*added*) printf '[{{\"path\":\"%s\",\"narHash\":\"sha256-AAAA\",\
             \"ca\":\"fixed:r:sha256:1b\"}}]\\n' \"$3\";; \
             path-info*) printf '{{\"%s\":{{\"narHash\":\"sha256-AAAA\",\"ca\":null,\
             \"signatures\":[\"cache.example:c2ln\"]}}}}\\n' \"$3\";; esac\n"
        ),
    );
    for folder in ["store", "asks", "profiles"] {
        std::fs::create_dir(at(folder)).expect("a folder is made");
    }
    let ran = at("store").join(entry("ran-mycelium"));
    std::fs::create_dir_all(ran.join("bin")).expect("the build its node runs");
    std::fs::create_dir_all(ran.join("share/mycelium")).expect("its revision's folder");
    std::fs::write(ran.join("share/mycelium/revision"), "999\n").expect("its revision");
    std::fs::write(ran.join("bin/mycelium"), "").expect("the program its node is");
    let restarts = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&restarts);
    let given = Given {
        machine: "tern".to_owned(),
        store: at("store"),
        realise: at("nix-store"),
        verify: at("nix"),
        links: at("links"),
        kept: at("taken.json"),
        runs: ran.join("bin/mycelium"),
        keys: vec![signing::KEY.to_owned()],
        realm: Some("work".to_owned()),
        linked: Arc::new(|_| false),
        own: None,
        starts_under: None,
        counted: false,
        harness: harness::Places {
            profile: &harness::HARNESS,
            asks: at("asks"),
            profiles: at("profiles"),
            // Made by a test whose unit says how an ask ended.
            said: at("said"),
        },
        restart: Arc::new(move || {
            counted.fetch_add(1, Ordering::SeqCst);
        }),
        busy: Arc::default(),
        taking: taking_already(),
        proved: passed::Proved::default(),
        sessions: None,
    };
    Stood {
        dir,
        given,
        restarts,
    }
}
