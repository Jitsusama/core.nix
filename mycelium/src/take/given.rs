//! What a node takes builds with: its machine's name, its store and
//! the programs that fetch and check a path, its links and records,
//! its keys, and how it is restarted and says it stands linked.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::{harness, kept_in, links_in, passed};

/// Asks the node to stop as its service manager's stop does, so the
/// service manager starts it again.
pub type Restart = Arc<dyn Fn() + Send + Sync>;

/// Whether a link of the node's with another machine has stood since
/// a time, in milliseconds since the epoch
/// ([`super::started::linked_since`]).
pub type Linked = Arc<dyn Fn(i64) -> bool + Send + Sync>;

/// What a node takes builds with.
#[derive(Clone)]
pub struct Given {
    /// The name the node's machine goes by, which a refusal that is the
    /// node's own to say names it by.
    pub machine: String,
    /// The store a build's path must be an entry of.
    pub store: PathBuf,
    /// The program that fetches a path, `nix-store`.
    pub realise: PathBuf,
    /// The program that checks a path's signatures, `nix`.
    pub verify: PathBuf,
    /// The folder of the node's own links, where `mycelium` names the
    /// build its unit starts.
    pub links: PathBuf,
    /// The file the last take's ending is kept in.
    pub kept: PathBuf,
    /// The program this node is, which is the build a take pointed its
    /// link at only where what starts the node starts what the link
    /// names.
    pub runs: PathBuf,
    /// The keys a build of mycelium must be signed by one of, each as
    /// nix writes a key it trusts ([`super::key`]), or none where the node
    /// was given none and so takes no mycelium.
    pub keys: Vec<String>,
    /// The node's realm, named to a build as it is asked what it knows,
    /// or none where the node said none.
    pub realm: Option<String>,
    /// Whether the node stands linked with another machine, which a
    /// build of mycelium it then takes must do again to prove itself.
    pub linked: Linked,
    /// The build of mycelium the node's unit starts where its link
    /// names none, if the unit said it ([`super::started::OWN_BUILD`]).
    pub own: Option<PathBuf>,
    /// Whether what started this node counted its start on a build on
    /// trial, so the node counts none itself.
    pub counted: bool,
    /// Where the harness's unit is asked, and the profiles it moves.
    pub harness: harness::Places,
    /// The link whose target is the harness this machine's sessions
    /// start under, where the node was told one: what it says they
    /// start under is then read of that link alone, and of the
    /// harness's profile where it was told none.
    pub starts_under: Option<PathBuf>,
    /// How the node is restarted on a build it took.
    pub restart: Restart,
    /// Held by the take under way, so a second waits its turn.
    pub busy: Arc<tokio::sync::Mutex<()>>,
    /// Told once the node takes clients, having read its store, which a
    /// build on trial's health is timed from ([`super::started::prove`]).
    pub taking: Arc<tokio::sync::Notify>,
    /// Told the build this node's own health proved, which the node
    /// then passes on to the machines beside it ([`super::passed`]). A
    /// trial's end tells it only of a build whose take asked for it to
    /// go onward ([`super::passed::proved`]), so no other is passed.
    pub proved: passed::Proved,
    /// The folder the node's sessions are held in, which a take
    /// counts them by ([`super::stood`]), or none where it wasn't told.
    pub sessions: Option<PathBuf>,
}

impl Given {
    /// What the node of `machine` takes builds with, keeping its links
    /// and the last take's ending under `state`, given no key yet, and
    /// counting its own starts. The name is asked here, so no take is
    /// served before its node has one to say.
    #[must_use]
    pub fn here(state: &Path, machine: &str, restart: Restart) -> Self {
        Self {
            machine: machine.to_owned(),
            store: "/nix/store".into(),
            realise: "nix-store".into(),
            verify: "nix".into(),
            links: links_in(state),
            kept: kept_in(state),
            // Unknown, it is no build's, and a take then points back.
            runs: std::env::current_exe().unwrap_or_default(),
            keys: Vec::new(),
            realm: None,
            // Until the node says what its store marks of its links.
            linked: Arc::new(|_| false),
            own: None,
            counted: false,
            harness: harness::Places::here(),
            starts_under: None,
            restart,
            busy: Arc::default(),
            taking: Arc::default(),
            proved: passed::Proved::default(),
            sessions: None,
        }
    }

    /// Why a build of `profile` its unit left `untaken` stays so, as
    /// whoever asked the take is told. One the unit itself refused is
    /// counted first, in the file of the node's realm beside the last
    /// take's ending ([`crate::unlike::kept_in`]): the machine's
    /// sessions go on under what it had, and nothing else a program
    /// reads says the machine is refusing its takes. A node that said
    /// no realm counts none.
    pub(super) fn untaken(&self, profile: &harness::Profiled, untaken: harness::Untaken) -> String {
        let kept = (self.kept.parent().zip(self.realm.as_deref()))
            .map(|(state, realm)| crate::unlike::kept_in(state, realm));
        if let Some(kept) = kept.filter(|_| untaken.refused) {
            crate::unlike::count_in(&kept, profile.counted, None);
        }
        untaken.why
    }
}
