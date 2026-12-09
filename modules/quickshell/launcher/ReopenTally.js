.pragma library
// What Reopen Them All found gone, as Agents says it once the launcher
// opens next: "2 folders gone", then how many reopened. Sessions counts
// each walk (Reopening.js's tallyOf), and this says its reading, apart from
// Agents.qml so tests/session-row.qml holds it in Qt's own engine.

// How a walk's reading is said, in `said`'s words: how many folders were
// found gone, one or many, then how many reopened.
function told(now, said) {
    return [
        [String(now.gone), String(said[now.gone === 1 ? "folderGone" : "foldersGone"] ?? "")],
        [String(now.reopened), String(said.reopened ?? "")]
    ];
}

// The moment a row says its window was lost (`lost`, the agents daemon's
// reopen.rs), in milliseconds, or null where it says none a clock reads.
function lostAt(row) {
    const at = Date.parse(String(row?.lost ?? ""));
    return Number.isNaN(at) ? null : at;
}

// A row's side as its items: what it worked on, where its record kept its
// quest's title apart from its name, then when its window was lost (`when`,
// the shell's words for `lost`), then where it reopens or runs, kept least
// as the row narrows, since a room's whole name tells him least (Joel,
// 2026-12-09: "i don't remember what they were"). One saying nothing is
// left out, so a row from the last boot says its folder alone, as it did.
function sided(row, when) {
    return [
        { said: String(row?.quest ?? ""), keep: 3 },
        { said: String(when ?? ""), keep: 2 },
        { said: String(row?.side ?? ""), keep: 1 }
    ].filter(one => one.said !== "");
}

// Those items as one line, joined by a dot as every side is.
function sideSaid(items) {
    return items.map(one => one.said).join(" \u00b7 ");
}
