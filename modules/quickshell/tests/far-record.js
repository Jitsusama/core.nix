// One to-do of a session on another machine, as the to-do daemon's record
// says it (modules/to-do's far.rs, stream.rs and acts.rs): its item whole,
// `far`, who says it, and its acts' asks, each with the saying it is asked
// of. Shared by waiting-afar.qml, which holds WaitingAfar.js to it in Qt's
// own engine, and waiting-afar-heard.qml, whose stand-in daemon serves it
// to the real WaitingOnYou.qml, so both weigh one record and it is held to
// what the daemon lays in one place. Beside it, one to-do of this machine's
// folder, which waiting-word.qml and waiting-cleared.qml both weigh.
.pragma library
.import "Waiting.js" as Waiting

// One to-do of the folder's, as mesh_wait writes it: `more` laid over
// what it says.
function folder(more) {
    return Object.assign({ v: 2, id: "cable", quest: "QEST-20261101-AAAAAA",
        title: "Swap the cable", why: "Only he can.", minutes: 2, ready: true,
        steps: ["Unplug it", "Plug the new one in"], raisedAt: "2026-12-16T18:00:00.000Z",
        doneWhen: { by: "person" } }, more);
}

// The record of the to-do `id` of `quest`: `item` laid over what its
// session says of it, `more` over its record.
function record(quest, id, item, more) {
    const said = Object.assign({ v: 2, id, quest, title: `Do ${id}`,
        why: "Only he can.", minutes: 5, ready: true, steps: ["Open it"],
        raisedAt: "2026-12-15T18:00:00.000Z", said: 3, doneWhen: { by: "person" },
        owner: { session: "s-ktt", address: "KTT752", machine: "cloud-1" } }, item);
    const key = `${said.quest}:${said.id}`;
    const of = `${said.owner.address}/${said.owner.session}`;
    const ask = act => ({ key: `verb:on:waiting:${act}`, ask: { ask: "act", act,
        item: key, of, said: `${said.said} ${Waiting.said(said)}` } });
    return Object.assign({ key: `to-do:${key}`, kind: "to-do", state: "now", order: 0,
        ready: true, item: said, far: true, of, acts: [ask("done"), ask("notNow")] },
        more);
}
