//! The bulk stream a way carries: which way carries one, and the
//! words SSH is run with to ask its machine for it.
//!
//! A bulk stream is no link. It is asked of the far machine's pinned
//! key as a link is, by the very words a link is dialled with but
//! for the one that names the ask (`mycelium bulk --realm REALM`),
//! so whatever proves a link's far end proves a stream's, and a
//! machine that takes the one way in takes the other. Only a line
//! of a file of SSH links carries one: the node pins the name its
//! machine first said over it, so a stream sent to a machine by name
//! goes to the machine a key proved under that name. What dials it,
//! reads it and ends it is the bulk road's own ([`crate::bulk`]).

use super::Way;
use crate::link::dial::Dial as _;

/// A bulk stream to ask of a way's machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    /// The words SSH is run with, whole and in the order SSH reads
    /// them, its own name apart.
    pub words: Vec<String>,
    /// Where SSH connects, as the log names the stream.
    pub destination: String,
}

/// Why a way carries no bulk stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unborne {
    /// It is the way the node's own start names, which pins no name
    /// its machine said, or a line whose machine has said none yet:
    /// no key proves which machine a stream over it would reach by
    /// name.
    Unproved,
    /// It is a provider's program, which has no word for one.
    ByProgram,
    /// It is the dial of the machine that keeps copies of the quests
    /// this machine shares, which runs no session and so takes no
    /// part of one.
    KeepsCopies,
}

impl Way {
    /// The bulk stream into `realm` to ask over this way, or why it
    /// carries none.
    ///
    /// # Errors
    ///
    /// When the way is no line of a file of SSH links whose machine
    /// has said its name, or is the dial of the machine that keeps
    /// copies ([`Unborne`]).
    pub fn bulk(&self, realm: &str) -> Result<Asked, Unborne> {
        let ssh = match self {
            Self::Program(_) => return Err(Unborne::ByProgram),
            Self::Ssh(ssh) if ssh.held.is_some() => return Err(Unborne::KeepsCopies),
            Self::Ssh(ssh) if ssh.machine().is_none() => return Err(Unborne::Unproved),
            Self::Ssh(ssh) => ssh,
        };
        // A link's own words, so the options that prove its far end
        // and find a dead connection are a stream's too, with the
        // one word that names the ask said otherwise: it is the
        // third from the end, before `--realm` and the realm.
        let mut words = ssh.dialled(realm);
        if let Some(ask) = words.iter_mut().rev().nth(2) {
            "bulk".clone_into(ask);
        }
        Ok(Asked {
            words,
            destination: ssh.destination.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Arc;

    use super::super::super::{Held, Program, Ssh};
    use super::{Asked, Unborne, Way};

    /// A line of a file of SSH links to tern, as discovery makes one,
    /// over which tern has said its name.
    fn line() -> Ssh {
        Ssh {
            destination: "worker@tern.example".to_owned(),
            options: vec!["IdentityFile=/keys/kestrel".to_owned()],
            command: "/run/current-system/sw/bin/mycelium".to_owned(),
            named: Some(Arc::new("tern".to_owned().into())),
            held: None,
            lined: None,
        }
    }

    #[test]
    fn a_line_of_an_ssh_file_asks_a_bulk_stream_by_its_links_own_words_but_for_the_ask() {
        let tern = line();
        let mut words = tern.dialled("work");
        let ask = words.len() - 3;
        assert_eq!(words[ask], "link", "the word a link is asked by");

        let asked = Way::Ssh(tern).bulk("work").expect("a line carries one");

        "bulk".clone_into(&mut words[ask]);
        assert_eq!(
            asked,
            Asked {
                words,
                destination: "worker@tern.example".to_owned(),
            },
            "every word a link is dialled with, and `bulk` where it says `link`"
        );
        assert_eq!(
            asked.words[ask - 1..],
            [
                "/run/current-system/sw/bin/mycelium",
                "bulk",
                "--realm",
                "work"
            ],
            "the ask a pinned key reads"
        );
    }

    #[test]
    fn no_other_way_carries_a_bulk_stream() {
        let unnamed = Ssh {
            named: None,
            ..line()
        };
        // A line its machine has said no name over yet pins none.
        let unsaid = Ssh {
            named: Some(Arc::default()),
            ..line()
        };
        let keeps_copies = Ssh {
            held: Some(Held {
                keys: PathBuf::from("/keys/known"),
                name: "skiff".to_owned(),
            }),
            ..line()
        };
        let program = Program::parse("moorage-link:tern").expect("a provider's way");

        assert_eq!(Way::Ssh(unnamed).bulk("work"), Err(Unborne::Unproved));
        assert_eq!(Way::Ssh(unsaid).bulk("work"), Err(Unborne::Unproved));
        assert_eq!(
            Way::Ssh(keeps_copies).bulk("work"),
            Err(Unborne::KeepsCopies)
        );
        assert_eq!(Way::Program(program).bulk("work"), Err(Unborne::ByProgram));
    }
}
