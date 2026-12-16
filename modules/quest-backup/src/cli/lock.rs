//! The lock every run of a repository takes, so one backup runs at a time
//! and a restore never lands while a backup is reading the stores.

use std::fs::{File, TryLockError};
use std::path::Path;
use std::time::Duration;

use super::{ANOTHER_ENDS_WITHIN, ANOTHER_LOOKED_AT_EVERY, Backend};
use crate::error::{Doing, Result};

/// The lock every run of this repository takes, held while the file
/// returned lives, or None when another run holds it and this one wasn't
/// to wait. It keeps a restore from landing while a backup is reading the
/// stores.
pub(super) fn locked(repo: &Path, wait: bool) -> Result<Option<File>> {
    let parent = repo.parent().unwrap_or(Path::new(""));
    std::fs::create_dir_all(parent).doing(|| format!("making {}", parent.display()))?;
    let name = repo.file_name().unwrap_or_default().to_string_lossy();
    let path = repo.with_file_name(format!("{name}.lock"));
    let locking = || format!("locking {}", path.display());
    let lock = File::create(&path).doing(locking)?;
    if wait {
        lock.lock().doing(locking)?;
        return Ok(Some(lock));
    }
    match lock.try_lock() {
        Ok(()) => Ok(Some(lock)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(error).doing(locking),
    }
}

/// The lock, once the backup holding it ends, or None when it still holds
/// it after `ANOTHER_ENDS_WITHIN`.
pub(super) fn locked_once_free(repo: &Path, backend: &mut impl Backend) -> Result<Option<File>> {
    let mut waited = Duration::ZERO;
    while waited < ANOTHER_ENDS_WITHIN {
        backend.sleep(ANOTHER_LOOKED_AT_EVERY);
        waited += ANOTHER_LOOKED_AT_EVERY;
        if let Some(lock) = locked(repo, false)? {
            return Ok(Some(lock));
        }
    }
    Ok(None)
}
