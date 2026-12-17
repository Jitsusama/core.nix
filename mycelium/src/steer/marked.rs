//! A steer's file written into an inbox in two steps, so that whoever
//! writes it can have its node mark it between them: its bytes are
//! written under a name no session reads, their sum is known, and
//! only then is the file named in. A session that reads a steer asks
//! its node of the file's name and the sum of its bytes
//! ([`crate::wire::marked::WasSteered`]), so the mark has to stand
//! before the file can be read, and both writers of an inbox, the
//! node and a link's end, sum a file by the one function here. A
//! link's end asks its mark of another process, its node, so it
//! names and sums the file before it writes any of it.

use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{Steer, named_now};

/// The sum a steer's mark is named by: the SHA-256 of `bytes`, the
/// inbox file's bytes whole, in 64 lowercase hex digits. The one
/// function both writers of an inbox and the cases of each say it
/// by, so they can't come to differ.
#[must_use]
pub fn sum(bytes: &[u8]) -> String {
    use sha2::Digest as _;
    let mut said = String::with_capacity(64);
    for byte in sha2::Sha256::digest(bytes) {
        let _ = write!(said, "{byte:02x}");
    }
    said
}

/// A steer's file named and summed and not yet written: what a
/// writer that asks another process for its mark says the mark by,
/// so that nothing of the steer lies in its inbox while it waits.
#[derive(Debug)]
pub struct Named {
    /// The address the inbox is named by.
    address: String,
    /// The name the file is given as it is named in.
    name: String,
    /// The file's bytes.
    bytes: String,
    /// The sum of its bytes.
    sum: String,
}

impl Named {
    /// The name the file is given as it is named in.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The sum of the file's bytes ([`sum`]).
    #[must_use]
    pub fn sum(&self) -> &str {
        &self.sum
    }

    /// Writes its bytes into its address's folder in `inboxes`, made
    /// if it isn't there yet, under a name no session reads.
    ///
    /// # Errors
    ///
    /// When the inbox refuses the file.
    pub fn written(self, inboxes: &Path) -> io::Result<Written> {
        let folder = inboxes.join(&self.address);
        fs::create_dir_all(&folder)?;
        let written = Written {
            folder,
            name: self.name,
            sum: self.sum,
        };
        fs::write(written.writing(), self.bytes)?;
        Ok(written)
    }
}

/// A steer's file written and not yet named in: no session reads it
/// under the name it is written by.
#[derive(Debug)]
pub struct Written {
    /// The inbox's folder.
    folder: PathBuf,
    /// The name the file is given as it is named in.
    name: String,
    /// The sum of its bytes.
    sum: String,
}

impl Written {
    /// The name the file is given as it is named in.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The sum of the file's bytes ([`sum`]).
    #[must_use]
    pub fn sum(&self) -> &str {
        &self.sum
    }

    /// Where the file is written until it is named in.
    fn writing(&self) -> PathBuf {
        self.folder.join(format!("{}.tmp", self.name))
    }

    /// Names the file in, so its session reads it, and answers its
    /// name.
    ///
    /// # Errors
    ///
    /// When the inbox refuses the name.
    pub fn named_in(self) -> io::Result<String> {
        fs::rename(self.writing(), self.folder.join(&self.name))?;
        Ok(self.name)
    }
}

impl Steer {
    /// Writes it into `inboxes`, making its address's folder if it isn't
    /// there yet, and answers the name it was given.
    ///
    /// # Errors
    ///
    /// When the inbox refuses the file.
    pub fn deliver(&self, inboxes: &Path) -> io::Result<String> {
        self.written(inboxes)?.named_in()
    }

    /// Writes its bytes into its address's folder in `inboxes`, made
    /// if it isn't there yet, under a name no session reads: the
    /// first step of [`Self::deliver`], which [`Written::named_in`]
    /// ends.
    ///
    /// # Errors
    ///
    /// When the inbox refuses the file.
    pub fn written(&self, inboxes: &Path) -> io::Result<Written> {
        self.named().written(inboxes)
    }

    /// The name its file is given and the sum of its bytes, with
    /// nothing written yet ([`Named::written`]).
    #[must_use]
    pub fn named(&self) -> Named {
        let bytes = Value::Object(self.body.clone()).to_string();
        Named {
            address: self.address.clone(),
            name: format!("{}.json", named_now()),
            sum: sum(bytes.as_bytes()),
            bytes,
        }
    }
}
