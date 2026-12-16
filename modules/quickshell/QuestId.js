// A quest's id as the harness mints it, and the quest a session works on.
// An id is `QEST-20261023-Y2YBTS`, or the short id alone, as every hypha
// (quest, ramus or sidequest) is minted from 9 Dec 2026 (85PKB2, on Joel's
// ruling of 1 Dec); documents keep their long ids. A session's quest is
// read from what its presence says it has loaded, as the agents daemon's
// Session::quest reads it (modules/agents/src/session.rs), never found by
// shape among its `owns`, which names its folder, repositories and groups
// too: a session started in another quest's scratch folder owns that one.
.pragma library

// A long id opens with QEST, or with HYPH as one is read from 16 Dec 2026.
const SHAPE = /^(?:(?:QEST|HYPH)-[0-9]{8}-)?[A-Z0-9]{6}$/u;

// Whether `id` is shaped as a quest's id, long or short.
function shaped(id) {
    return typeof id === "string" && SHAPE.test(id);
}

// The quest `session` has loaded: its questInfo's id, else the older
// `quest` its presence names, else "". One that isn't a string is passed
// over, as the daemon passes it over.
function of(session) {
    const presence = session?.presence;
    const info = presence?.questInfo?.id;
    if (typeof info === "string") {
        return info;
    }
    return typeof presence?.quest === "string" ? presence.quest : "";
}
