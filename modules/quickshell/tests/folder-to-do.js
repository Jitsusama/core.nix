// One to-do of this machine's folder, as mesh_wait writes it. Shared by
// waiting-word.qml, waiting-rises.qml and waiting-cleared.qml, which
// hold WaitingWord.js, WaitingRises.js and WaitingCleared.js to it in
// Qt's own engine, so each weighs one to-do and it is held to what
// mesh_wait writes in one place.
.pragma library

// The folder's to-do: `more` laid over what it says.
function said(more) {
    return Object.assign({ v: 2, id: "cable", quest: "QEST-20261101-AAAAAA",
        title: "Swap the cable", why: "Only he can.", minutes: 2, ready: true,
        steps: ["Unplug it", "Plug the new one in"], raisedAt: "2026-12-16T18:00:00.000Z",
        doneWhen: { by: "person" } }, more);
}
