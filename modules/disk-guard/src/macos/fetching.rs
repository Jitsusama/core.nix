//! What is kept elsewhere, as a cloud's file or folder not brought down
//! is, is fetched by macOS the moment it is read, and a guard that
//! measures a disk must fetch nothing onto it. The kernel takes that
//! as a policy of one thread, and refuses the thread what it would
//! have fetched.

use std::io;

unsafe extern "C" {
    /// macOS's own calls, which the `libc` crate doesn't declare: one
    /// reads a policy of the kernel's for a process or a thread, and
    /// the other sets it.
    fn getiopolicy_np(kind: libc::c_int, scope: libc::c_int) -> libc::c_int;
    fn setiopolicy_np(kind: libc::c_int, scope: libc::c_int, policy: libc::c_int) -> libc::c_int;
}

/// The policy of whether what is kept elsewhere is fetched when it is
/// read, its scope of one thread, and its setting that fetches nothing.
const FETCHING: libc::c_int = 3;
const THREAD: libc::c_int = 1;
const NEVER: libc::c_int = 1;

/// Why what is kept elsewhere isn't read.
pub const ELSEWHERE: &str = "it is kept elsewhere, and the guard fetches nothing";

fn set(policy: libc::c_int) -> io::Result<()> {
    // SAFETY: it takes three numbers, and changes only what the kernel
    // answers this thread.
    match unsafe { setiopolicy_np(FETCHING, THREAD, policy) } {
        0 => Ok(()),
        _ => Err(untold()),
    }
}

/// What the kernel failed with just now, as its refusal to say or
/// take the policy.
fn untold() -> io::Error {
    let error = io::Error::last_os_error();
    let said = "the kernel wouldn't say or take whether it fetches for this thread";
    io::Error::new(error.kind(), format!("{said}: {error}"))
}

/// Has the kernel fetch nothing for this thread from here on.
///
/// # Errors
///
/// Where the kernel won't take the policy.
pub fn never() -> io::Result<()> {
    set(NEVER)
}

/// Asks `ask` with the kernel fetching nothing for this thread, and
/// leaves the thread as it was.
///
/// # Errors
///
/// Where the kernel won't say or take the policy.
pub fn without<T>(ask: impl FnOnce() -> T) -> io::Result<T> {
    // SAFETY: it takes two numbers and reads this thread's policy.
    let before = unsafe { getiopolicy_np(FETCHING, THREAD) };
    if before < 0 {
        return Err(untold());
    }
    set(NEVER)?;
    let answered = ask();
    set(before)?;
    Ok(answered)
}

/// What an open or a listing failed with, in the words the guard says
/// it in: the kernel refuses a thread that fetches nothing by saying
/// only that a deadlock was avoided.
#[must_use]
pub fn told(error: rustix::io::Errno) -> io::Error {
    if error == rustix::io::Errno::DEADLK {
        io::Error::other(ELSEWHERE)
    } else {
        error.into()
    }
}

#[cfg(test)]
mod tests {
    use super::{FETCHING, NEVER, THREAD, getiopolicy_np, never, without};

    // No cloud's folder can be made for a case, so what is held is the
    // kernel's own word for the thread: 1 while a look asks, and what
    // it was before once the look is done.
    #[test]
    fn a_look_fetches_nothing_while_it_asks_and_leaves_its_thread_as_it_was() {
        // SAFETY: it takes two numbers and reads the calling thread's
        // own policy.
        let policy = || unsafe { getiopolicy_np(FETCHING, THREAD) };
        let looked = move || (policy(), without(policy).unwrap(), policy());
        let fresh = std::thread::spawn(looked).join().unwrap();
        let counting = std::thread::spawn(move || {
            never().unwrap();
            looked()
        });
        assert_eq!(
            (fresh.0 == NEVER, fresh.1, fresh.2 == fresh.0),
            (false, NEVER, true),
            "a fresh thread fetched nothing before its look, the look fetched, or the \
             thread wasn't left as it was"
        );
        assert_eq!(
            counting.join().unwrap(),
            (NEVER, NEVER, NEVER),
            "a thread that fetches nothing was left fetching by a look"
        );
    }
}
