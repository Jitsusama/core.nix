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

/// What is run to carry a bulk stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Through {
    /// SSH.
    Ssh,
    /// A provider's program, by its path as it is named now.
    Program(String),
}

/// A bulk stream to ask of a way's machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    /// What is run to carry it.
    pub through: Through,
    /// The words that is run with, whole and in the order it reads
    /// them, its own name apart.
    pub words: Vec<String>,
    /// Where it connects, as the log names the stream.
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
    /// It is a provider's program whose way holds no name yet: its
    /// machine has said none over it and its provider booked none,
    /// so nothing holds the place it reaches to a machine.
    Unnamed,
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
            through: Through::Ssh,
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
    use super::{Asked, Through, Unborne, Way};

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
                through: Through::Ssh,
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

    // A provider's program is run for a link as `PROGRAM link --realm
    // REALM PLACE`, and let in there by a key pinned to this machine's
    // name: the same words but for the ask reach the same key.
    #[test]
    fn a_providers_program_asks_a_bulk_stream_by_its_links_own_words_but_for_the_ask() {
        let program = Program::parse("/opt/moorage/bin/moorage-link:tern-1").expect("a way");
        program
            .named
            .set("tern".to_owned())
            .expect("its machine said its name over it");

        let asked = Way::Program(program)
            .bulk("work")
            .expect("a program carries one");

        assert_eq!(
            asked,
            Asked {
                through: Through::Program("/opt/moorage/bin/moorage-link".to_owned()),
                words: ["bulk", "--realm", "work", "tern-1"]
                    .map(str::to_owned)
                    .to_vec(),
                destination: "tern-1".to_owned(),
            },
            "the program itself, by its path, with `bulk` where its link says `link`"
        );
    }

    #[test]
    fn a_way_that_pins_no_name_or_keeps_copies_carries_no_bulk_stream() {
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
        // A stream says no hello, so a place no machine has named
        // itself over yet is held to no machine.
        let unheard = Program::parse("moorage-link:tern-1").expect("a provider's way");

        assert_eq!(Way::Ssh(unnamed).bulk("work"), Err(Unborne::Unproved));
        assert_eq!(Way::Ssh(unsaid).bulk("work"), Err(Unborne::Unproved));
        assert_eq!(
            Way::Ssh(keeps_copies).bulk("work"),
            Err(Unborne::KeepsCopies)
        );
        assert_eq!(Way::Program(unheard).bulk("work"), Err(Unborne::Unnamed));
    }
}
