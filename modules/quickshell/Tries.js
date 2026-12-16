// When a daemon's link whose try reached nothing is tried again by the
// clock (Daemon.qml), apart from the shell so the rule and its why are
// read in one place.
.pragma library

// QLocalSocket's ServerNotFoundError: nothing at the socket's path.
const SERVER_NOT_FOUND = 2;

// How many times a socket that isn't there is tried again before only
// its appearing is waited for: two, four and eight seconds after, so a
// daemon starting again is heard though its socket was made after the
// watch on its file last fired. A file watch follows the file, and a
// socket taken away and made anew is another file, so the watch alone
// missed the machine daemon coming back after a case stood in for it
// (Y2YBTS, 2026-11-12), and its places said nothing until the shell
// started again.
const MISSING_TRIES = 3;

// Whether a try that `failed`, the link having backed off `refusals`
// times since it last connected, is tried again by the clock: always
// where something was there, and only so many times where nothing was.
function again(failed, refusals) {
    return failed !== SERVER_NOT_FOUND || refusals < MISSING_TRIES;
}
