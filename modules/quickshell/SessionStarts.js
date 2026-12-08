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

// What starts the session `id` again with `pi`, the word above: where
// it left off, or under its own id where it was never saved (`fresh`),
// on `model` where its record says one.
function resuming(pi, id, fresh, model) {
    const which = fresh ? "--session-id" : "--session";
    return `${pi} ${which} ${id}${model === "" ? "" : ` --model ${model}`}`;
}
