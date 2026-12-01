// How the launcher keys a row a daemon serves, from the key the daemon wrote and the socket it
// came over: the one door every served key comes in by, so that Presented.js's keyShown can trust
// what a key claims to be. Kept apart from Presented.js, which says keys in the journal, since
// each changes for its own reasons and Presented.js is at biome's length.
.pragma library
.import "KeysSaid.js" as KeysSaid
.import "Presented.js" as Presented

// The key a row a daemon serves is made with, from the key it wrote. Kept as written, unless it
// claims a kind of the launcher's own, as `place:`, which is kept under `row:` as a daemon's
// record is, since keyShown says a key of those kinds whole as the launcher's id, and a daemon's
// may hold a name; so is a `program:` key from any daemon but the programs daemon, since keyShown
// says a program's id whole as that daemon's alone. `daemon` is the socket it came over as
// servedBy names it, left out for a daemon read another way, as Timers' is. Timers', Runs' and
// OnSelection's rows are made with it; the daemon is still asked by its own key.
function keyServed(key, daemon) {
    const text = String(key);
    const programs = daemon === KeysSaid.programsSocket;
    const claims = Presented.ownKind(text) !== undefined
        || (!programs && text.startsWith("program:"));
    return claims ? `row:${text}` : key;
}

// The key a served row is made with (ReadyRows.qml): its thing, else its key, as its daemon
// wrote them, made as keyServed makes one.
function keyMade(row, key, daemon) {
    return keyServed(row.thing ?? key, daemon);
}

// The socket a place's rows come over, as keyServed reads it: its path below the runtime folder,
// as `daemons/programs.sock`, or "" for one elsewhere, as wifid's `/run/wifid/rows`, or with no
// runtime folder, so a socket that only ends as the programs daemon's isn't taken for it.
function servedBy(socket, runtime) {
    const path = String(socket ?? "");
    const folder = String(runtime ?? "");
    return folder !== "" && path.startsWith(`${folder}/`) ? path.slice(folder.length + 1) : "";
}
