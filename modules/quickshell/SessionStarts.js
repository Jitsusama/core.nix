.pragma library

// The words that start a session on this machine, as the login shell a
// start runs is given them (Sessions.qml's startWindow, tell and
// resumeWords).

// The machine's pi as a shell's one word: the whole path its account
// names (jitsusama.pi.program, which the shell's unit gives it), quoted
// so nothing in it is read as the shell's own, or `pi` by its name
// where the account names none and the login shell's PATH decides.
// A work machine's toolchain puts a pi of its own on the PATH, and a
// session started by name was that one wherever a folder's shell led
// with it (2026-12-07).
function program(named) {
    const path = String(named ?? "");
    return path === "" ? "pi" : `'${path.split("'").join("'\\''")}'`;
}

// What a start's login shell runs: `command` kept by `realm`'s
// mycelium holder, or, on a machine in no realm, run as it is, untold its
// window's app id. The shell unsets that itself: `env -u` read a path
// holding an `=` as a variable to set, and ran what came after it.
function kept(realm, command) {
    return realm === "" ? `unset MYCELIUM_APP_ID; exec ${command}`
        : `exec mycelium --realm ${realm} holds add -- ${command}`;
}

// What the shell's journal says of the pi its sessions start: as it
// starts, which one, and, once the path named was tried (`runs` false),
// that it can't be run, so nothing the shell starts itself will open. It
// never starts pi by name in a named one's place: that pi is whichever
// the folder's PATH leads with, the fault a name mends.
function said(named, runs) {
    const path = String(named ?? "");
    if (path === "") {
        return "sessions: each starts pi by its name, no path being told";
    }
    return runs === false
        ? `sessions: the pi this machine names, ${path}, can't be run, so no session the `
            + "shell starts itself will open"
        : `sessions: each starts ${path}`;
}

// What starts the session `id` again with `pi`, the word above: where
// it left off, or under its own id where it was never saved (`fresh`),
// on `model` where its record says one.
function resuming(pi, id, fresh, model) {
    const which = fresh ? "--session-id" : "--session";
    return `${pi} ${which} ${id}${model === "" ? "" : ` --model ${model}`}`;
}
