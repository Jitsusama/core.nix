//! Any way a node dials, as one kind: over SSH or through a
//! provider's program, each asked as the way it is.

use std::io;

use super::{Connection, Dial, Program, Ssh};

pub mod bulk;

/// Any way a node dials, so one node links over SSH and programs at once.
#[derive(Debug, Clone)]
pub enum Way {
    /// Over SSH.
    Ssh(Ssh),
    /// Through a provider's program.
    Program(Program),
}

impl Way {
    /// How a links file knows the way, so a line that names it again
    /// is dialled no second time: a provider's by its program's file
    /// name and its place, as its line reads with no folder
    /// (`moorage-link:tern`), whatever the rest of the program's path,
    /// and one over SSH as it is described. A line is cut at its
    /// first colon ([`Program::parse`]), so its program holds none,
    /// and no two that differ in either half are known alike.
    pub(in crate::link) fn known(&self) -> String {
        match self {
            Self::Ssh(_) => self.describe(),
            Self::Program(way) => way.known(),
        }
    }
}

impl Dial for Way {
    fn describe(&self) -> String {
        match self {
            Self::Ssh(ssh) => ssh.describe(),
            Self::Program(program) => program.describe(),
        }
    }

    async fn dial(&self, realm: &str) -> io::Result<Connection> {
        match self {
            Self::Ssh(ssh) => ssh.dial(realm).await,
            Self::Program(program) => program.dial(realm).await,
        }
    }

    fn there(&self, words: &[String]) -> Vec<String> {
        match self {
            Self::Ssh(ssh) => ssh.there(words),
            Self::Program(program) => program.there(words),
        }
    }

    fn joins(&self, machine: &str, joins: &[String]) -> Vec<String> {
        match self {
            Self::Ssh(ssh) => ssh.joins(machine, joins),
            Self::Program(program) => program.joins(machine, joins),
        }
    }

    async fn release(&self) -> Option<io::Result<()>> {
        match self {
            Self::Ssh(ssh) => ssh.release().await,
            Self::Program(program) => program.release().await,
        }
    }

    fn machine(&self) -> Option<String> {
        match self {
            Self::Ssh(ssh) => ssh.machine(),
            Self::Program(program) => program.machine(),
        }
    }

    fn lasting(&self) -> Option<String> {
        match self {
            Self::Ssh(ssh) => ssh.lasting(),
            Self::Program(program) => program.lasting(),
        }
    }

    fn names(&self) -> bool {
        match self {
            Self::Ssh(ssh) => ssh.names(),
            Self::Program(program) => program.names(),
        }
    }

    fn ends_by_age(&self) -> bool {
        match self {
            Self::Ssh(ssh) => ssh.ends_by_age(),
            Self::Program(program) => program.ends_by_age(),
        }
    }
}
