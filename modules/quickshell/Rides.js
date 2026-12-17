// A want's ride through its machine's redial: for how long one whose session's machine is
// marked out of reach keeps its place in what waits on Joel, and what the shell keeps of each
// session elsewhere from while its machine was in reach, which the ride is judged by. The
// agents daemon judges the same for its rows (modules/agents/src/ride.rs), whose cases
// modules/quickshell/tests/waiting-on-you.qml carries too.
.pragma library
.import "Waiting.js" as Waiting

// How long a want keeps its place once its session's machine is marked out of reach. A link
// that ends and is made again marks every session on its machine in that instant, and on
// 2026-12-12 such redials took 7 to 12.5 s, in which a row that waited on Joel left For You
// and came back. A minute rides every redial seen with room; past it the want leaves as
// before, since a row he can't answer mustn't stand (Joel, 2026-12-02 18:53: "we can't have
// things waiting on me that i can't interact with"). The bound is KP0L6A's ruling on his
// lines of that day, not his own word.
const REDIAL_MS = 60000;

// How long before this run of its node first saw a machine gone (`presence.unreachableSeen`)
// its mark may be dated for the ride to count from that sight. A node that starts dates the
// mark of a machine no link carries from when it was last linked, which a link says each
// minute: as his node came back on 2026-12-13 a want kept its row for 10 s of its minute,
// then left For You for 1.5 s. Three minutes, as long as mycelium takes a silent link to
// stand still (SILENT_AFTER); the node's own time down counts against them.
const UNSEEN_MS = 180000;

// A whole number, as the node writes these and the agents daemon reads them (ride.rs).
const whole = (read, other) => (Number.isInteger(read) ? read : other);

// The instant a ride is counted from, in milliseconds: the node's sight of the machine gone
// where that is later than its mark (`presence.unreachableSince`) by less than UNSEEN_MS and
// its machine was gone before that sight for under a minute, so a ride had under one run of
// the node isn't had again at the next; otherwise the mark, NaN where none is said.
//
// How long it was gone before is what earlier runs put away (`unreachableSeenFor`), less
// what of that this shell knew it in reach for itself, `reached` being until when
// (reachedStill). A node that stops dates the mark of a machine whose link stood until then
// from that link's last keep and puts away all the time since, so at his node's restart of
// 2026-12-13 two wants whose links never dropped read as gone for 75 s, and left For You for
// 11 and 14 s. A shell that never knew the session in reach has no `reached` and takes the
// node's figure whole, so one started as a node restarts still lets such a want go.
function riddenFrom(presence, reached) {
    const since = whole(presence?.unreachableSince, Number.NaN);
    const seen = whole(presence?.unreachableSeen, Number.NaN);
    const inReach = Math.max(0, whole(reached, since) - since);
    const unspent = whole(presence?.unreachableSeenFor, 0) - inReach < REDIAL_MS;
    return unspent && seen > since && seen - since < UNSEEN_MS ? seen : since;
}

// For how many seconds a want has ridden its machine's redial, counted from that instant to
// the nearest ten (10 to 60, so a list saying it is made again six times a minute, not
// sixty), or 0 where it rides none: its machine in reach; counted from a minute ago or
// longer, a minute ahead of the clock or more (mycelium lets a mark stand a day ahead), or
// from no instant; or with nothing Joel could act on it by were it in reach (Waiting.js's
// `reachable`). `earlier` is what the shell kept of it from while its machine was in reach:
// `joined`, the words that joined it (joinedStill), since the node says none for a machine
// no link reaches, and `reached`, when it was last heard in reach (reachedStill). `now` is
// the instant it's weighed at.
function ridesOut(session, answers, now, earlier) {
    if (session?.reachable !== false) {
        return 0;
    }
    const since = riddenFrom(session.presence, earlier?.reached);
    const within = Number.isFinite(since) && Math.abs(now - since) < REDIAL_MS;
    if (!(within && hisInReach(session, answers, earlier))) {
        return 0;
    }
    return Math.max(1, Math.round((now - since) / 10000)) * 10;
}

// Whether Joel could act on a session's want were its machine in reach (Waiting.js's
// `reachable`), by the words the shell kept that joined it while it was (`earlier.joined`),
// the node saying none for a machine no link reaches. What a ride is had by, and what an
// ask whose machine stays out of reach past its ride stays on his list by (Sessions.qml's
// `beyondAsking`): one he never could act on from here isn't his for its machine dropping.
function hisInReach(session, answers, earlier) {
    const joined = earlier?.joined ?? null;
    const stood = Object.assign({}, session, { reachable: true, attach: joined });
    return Waiting.reachable(stood, answers);
}

// The words that join each session elsewhere from here, by its address: what its record
// says while its machine is in reach, and what `earlier` kept for it once its machine is
// marked out of reach, when the node says none (mycelium gives words only while a link
// reaches the machine). `records` are PiSource.js's entries; one no longer among them is
// kept no more, so the list is never longer than the sessions heard.
function joinedStill(earlier, records) {
    const still = {};
    for (const record of records) {
        const address = String((record.presence?.addresses ?? [])[0] ?? "");
        const words = record.reachable === false ? earlier[address] : record.attach;
        const joins = Array.isArray(words) ? words.length > 0 : !!words;
        if (record.here === false && address !== "" && joins) {
            still[address] = words;
        }
    }
    return still;
}

// Until when a mark's node put time away as out of reach, in milliseconds: its mark and what
// earlier runs put away together, and no instant where it says no mark.
function putAwayTo(presence) {
    const since = whole(presence?.unreachableSince, Number.POSITIVE_INFINITY);
    return since + whole(presence?.unreachableSeenFor, 0);
}

// Until when each session elsewhere was last known in reach, by its address, in milliseconds.
// For one whose machine is in reach that is `now`, or what `earlier` kept where `now` is no
// whole number: the shell gives none while its node isn't answering, when what it holds is
// as old as the node's last word. For one marked out of reach it is what `earlier` kept, and
// no later than its node put time away to (putAwayTo): only time the node counted as gone
// can be taken back as in reach. A node that was killed puts none away and its next run
// dates the mark from the link's last keep, so what was known after that is in no figure,
// and taken from a later run's it gave a ride already had back. Where two records go by one
// address the marked one is kept. Kept as joinedStill keeps its words, and no longer than
// the sessions heard.
function reachedStill(earlier, records, now) {
    const still = {};
    const marked = {};
    for (const record of records) {
        const address = String((record.presence?.addresses ?? [])[0] ?? "");
        if (record.here === false && address !== "" && record.reachable === false) {
            marked[address] = Math.min(earlier[address], putAwayTo(record.presence));
        } else if (record.here === false && address !== "") {
            still[address] = whole(now, earlier[address]);
        }
    }
    const kept = Object.assign(still, marked);
    for (const address of Object.keys(kept)) {
        if (!Number.isInteger(kept[address])) {
            delete kept[address];
        }
    }
    return kept;
}
