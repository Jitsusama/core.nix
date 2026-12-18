pragma Singleton
pragma ComponentBehavior: Bound
// What only Joel can do (For You). Each quest keeps a file of what it
// needs him for, ~/.local/state/mission/waiting/<quest>.json, written by
// the session that needs him through mesh_wait and replaced whole as it
// changes: each item's title, why only he can, how many minutes it takes,
// where and by when, its steps, its quest and session, whether he can do it
// now, and how it knows it's done and ready. The to do daemon alone writes
// what it found of each, mission/verdicts.json: done once its check passed
// or its signal came, or ready. The machine's mycelium node serves both,
// and the harness's index of the quests still open, as records over the
// daemon interface, so the shell reads no file of the agents' and runs
// nothing to: it's told each change as the node hears it. Waiting.js
// decides what of them is true: what Joel can do now and what waits until
// later, nothing of a quest that's ended, as the index says by no longer
// holding it, and nothing found or said done. His
// word on each, done or not now, is kept in mission/settled.json, the
// shell's own beside the agents' files, so it stays across restarts and an
// agent can read what he said; the shell never writes the agents' files.
// The orchestrator's own queue.json is no longer read: it raises its asks
// through mesh_wait under its own quest, as every session does (VKCF3Z,
// 2026-10-30). An item that can be done now
// is said once as a notice, as its row rises on his list
// (WaitingRises.js), and remembered as said across restarts for as long
// as it is told, so the agents never have to wait on a turn to tell him;
// its notice goes, read, once it can't be done now any more, and one
// told no longer is forgotten then. One he never answered is said once
// more for each change of what it asks him to do, and its row says what
// changed (WaitingAsked.js).
// All of it is heard rather than read on a clock, and nothing goes by its
// age. Nothing is said, or withdrawn, until the node has answered for
// every kind, so nothing is said of an ended quest, or of one the to do
// daemon found done, in the moment before the node says so.
//
// A session on another machine writes no file here: what it needs him
// for it says in its presence, which the to-do daemon reads and serves
// as `to-do` records marked `far` (modules/to-do's far.rs). Those are
// heard here from the daemon itself and stand among the folder's own
// (WaitingAfar.js), each a row, one of the count and a notice as the
// folder's is. His word on one is written here, in the shell's own
// waiting-afar.json, before its row goes, and the daemon, which keeps it
// in memory alone, is asked again for it whenever it tells that to-do as
// waiting still. None is said as a notice of those that stood the first
// time the daemon's were ever heard here: they had waited unseen, some
// for days, and would all have rung at once. The daemon is told each one
// drawn, since it tells that session its to-do is laid here only on that
// word; and the to-do a session raised as it ended unfinished is held
// back while that session asks him itself, so one hold shows once, and
// is remembered as said meanwhile, so it rings no second bell after.
//
// His word on a to-do holds to what it asks of him (WaitingWord.js), so
// one he answered waits again only when its owner raised it anew or its
// ask reads otherwise. Each such return is told to the journal once,
// with which of three it is, and once more as it leaves, with how long
// it stood and whether he answered it, so a bell can be counted
// against what came of it; and it is remembered in waiting-back.json, since
// only some ring: one raised anew, one said done that asks otherwise,
// and one put off whose time moved to one that has come, once each; one
// whose ask changed under his put-off is drawn and counted and rings
// nothing. None rings that is found the first time this is ever run, at
// the update that brought it.
//
// His clear on a to-do is the to-do daemon's to keep and to tell its
// owner, the folder's and a far one's alike (WaitingCleared.js): the
// shell sends the ask the daemon's record gives for it, reads the word
// back from settled.json or the record, and until then lays his press
// over what it last read, so the row leaves, or comes back at his u, in
// the frame of the key.
//
// Long because every row of For You is weighed here from the same few
// things: the folder's items, those said on other machines, his word on
// each and what was said as a notice, and each part reads the others'.
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import "Waiting.js" as Waiting
import "WaitingAfar.js" as Afar
import "WaitingAfarBack.js" as Back
import "WaitingCleared.js" as Cleared
import "WaitingRises.js" as Rises
import "WaitingWord.js" as Word

Singleton {
    id: root

    readonly property string home: Quickshell.env("HOME")
    readonly property string state: Quickshell.env("XDG_STATE_HOME") || `${home}/.local/state`
    readonly property string settledAt: `${state}/mission/settled.json`

    // The node's records of each kind For You reads (mycelium's
    // PROTOCOL.md, The Daemon Interface): each quest's items, the to do
    // daemon's verdicts and the quests still open, each watched whole and
    // then told each change as only what differs. What was held stays
    // held while the node isn't answering, as while a switch restarts it,
    // and what went in the gap goes once it answers again.
    readonly property var waitingKind: waitingLink.item
    readonly property var verdictKind: verdictLink.item
    readonly property var questKind: questLink.item
    LazyLoader {
        id: waitingLink
        active: Sessions.nodePath !== ""

        Daemon {
            socket: Sessions.nodePath
            kind: "waiting"
            readBy: "waits"
            changesDiffer: true
            answersWhole: true
        }
    }
    LazyLoader {
        id: verdictLink
        active: Sessions.nodePath !== ""

        Daemon {
            socket: Sessions.nodePath
            kind: "verdict"
            readBy: "verdicts"
            changesDiffer: true
            answersWhole: true
        }
    }
    LazyLoader {
        id: questLink
        active: Sessions.nodePath !== ""

        Daemon {
            socket: Sessions.nodePath
            kind: "quest"
            readBy: "waits' quests"
            // Only a change moving a quest's status or title, which is all
            // Waiting.owners reads, or bringing or taking one: in five
            // minutes on 2026-11-11 the node told the shut shell five
            // quest changes, of their sessions and starts, it never read
            // (KP0L6A). The node holds the rest back.
            watching: ({ when: ["status", "title"] })
            changesDiffer: true
            answersWhole: true
        }
    }
    // Whether the node has answered for every kind, so all of it is known.
    readonly property bool heardAll: waitingKind?.answered === true
        && verdictKind?.answered === true && questKind?.answered === true
    // Whether the items held (asked) are a whole answer of the watch now
    // running, so one they lack has ended rather than not been read.
    // What's held through a gap in the node's answering is the watch
    // before's.
    readonly property bool heardNow: waitingKind?.answeredThisWatch === true

    // What each of the node's kinds last said, kept while it's told again
    // saying the same (Waiting.js's kept), so nothing below is weighed
    // again for it. A plain object, never reassigned.
    readonly property var toldLast: ({})

    // Each item the quests keep, as the node serves them.
    readonly property var asked: {
        void waitingKind?.revision;
        return Waiting.kept(toldLast, "asked", Waiting.served(waitingKind?.held ?? {}));
    }
    // What the to do daemon found, or none while the node hasn't said.
    readonly property var verdicts: {
        void verdictKind?.revision;
        return Waiting.kept(toldLast, "verdicts",
            verdictKind?.answered ? Waiting.verdictsOf(verdictKind.held) : null);
    }
    // Each to-do a session on another machine says, as the to-do daemon
    // serves them (WaitingAfar.js), kept while they're told the same.
    readonly property var afar: {
        void toDo.revision;
        return Waiting.kept(toldLast, "afar", Afar.served(toDo.held));
    }
    // Those of them he said done, for History, by the daemon's records
    // alone, which say where his done stands (WaitingAfar.js's answeredOf).
    readonly property var afarDone: afar.filter(one => one.far.answered !== null)
    // Whether those held are a whole answer of the daemon's watch now
    // running, so one they lack is told no longer rather than not read.
    readonly property bool afarNow: toDo.answeredThisWatch === true
    // The quests the items name, as one string, so the items heard again
    // naming the same leave their owners as they were. One said on
    // another machine names its quest for its title alone: the index may
    // never hold it, and nothing of it is judged by that.
    readonly property string named: Waiting.quests(asked.concat(afar)).join(" ")
    // Each named quest's status and title as the index says, by its id:
    // null once the index no longer holds it, and absent until the node
    // has answered.
    readonly property var owners: {
        void questKind?.revision;
        return Waiting.kept(toldLast, "owners", Waiting.owners(questKind?.answered
            ? questKind.held : null, named === "" ? [] : named.split(" ")));
    }
    // Each open quest's title, by its id, kept while the titles read the
    // same: a look's row reads it for who asks, so every row needn't follow
    // each change in the index, as ownerOf's drawer does.
    readonly property var titles: {
        void questKind?.revision;
        return Waiting.kept(toldLast, "titles",
            Waiting.titles(questKind?.answered ? questKind.held : null));
    }
    // What Joel has said of each item: { done, notNow, cleared }, by
    // identity, and whether settled.json was read for it, or found missing.
    property var settled: ({})
    property bool settledRead: false
    // His clears and his takings back of one that the daemon's telling
    // doesn't bear out yet, by name (WaitingCleared.js's pressed), and
    // what he settled and the far to-dos with each laid over them, which
    // is what every list below is weighed from.
    property var clearing: ({})
    readonly property var settledLaid: Cleared.laid(settled, clearing,
        (was, item, at) => Waiting.settle(was, item, "clear", at))
    readonly property var afarLaid: Cleared.laidAfar(afar, clearing)

    // What waits on Joel, as Waiting.js weighs it: `now`, what he can do
    // now, and `later`, what he can't yet or has put off, each anything for
    // a time first, then the quickest. The folder's own are weighed first
    // (weighedHome), and those said on other machines stand among them
    // as the daemon and his word say each (WaitingAfar.js).
    readonly property var weighedHome: Waiting.sorted(asked, owners, settledLaid, verdicts)
    readonly property var weighed: Afar.weighed(weighedHome, asked, afarParted.stand, afarWords)
    readonly property var afarParted: Afar.parted(afarLaid,
        wantsHeard ? wantedBy.split(" ") : null)
    // The to-dos his clear stands on, each { item, resolved }, the
    // folder's and those said on other machines, which History lists: a
    // far one whose key the folder holds is the folder's, and one he put
    // off since is Later's.
    readonly property var cleared: Waiting.clearedOf(asked, settledLaid).concat(
        Cleared.clearedAfar(afarParted.stand.filter(one => !asked.some(
            own => Waiting.identity(own) === one.far.key)), one => Afar.stands(
            afarWords[one.far.key], one) ? afarWords[one.far.key] : null))
    // The addresses of the sessions the agents daemon serves a want of, in
    // capitals, as one string, so the wants said again for the same
    // sessions weigh nothing anew; and whether it has said its wants at
    // all. A session that ended unfinished and asks him itself has its
    // to-do for that held back while its want is served, and none of
    // those is weighed until the wants are heard (WaitingAfar.js).
    readonly property string wantedBy: Object.keys(Sessions.wants ?? {}).sort().join(" ")
    readonly property bool wantsHeard: Sessions.wantsKind?.answered === true
    readonly property var now: weighed.now
    readonly property var later: weighed.later
    readonly property var items: now.concat(later)
    // The first Joel can do now, or else the first.
    readonly property var foremost: now[0] ?? later[0] ?? null
    // Who has something Joel can do now, so a session's want to the same
    // end is true (Sessions.qml): by the folder's own alone. A to-do said
    // on another machine names its quest and its owner in its session's
    // own words, and counted by those names a session that said another's
    // quest made every session of that quest read as waiting on him
    // (0AC8C136, 2026-12-14); the agents daemon weighs such a one by pi's
    // id for its sayer (modules/agents' joels.rs), which nothing here has.
    readonly property var standing: Waiting.standing(weighedHome.now)

    // The quest an item is from, by its title in the index, else its id;
    // one said on another machine, whose quest the index may not hold, by
    // its session's title before its id.
    function questOf(item) {
        return owners[item.quest]?.title || (item.far === undefined ? "" : session(item)?.title)
            || item.quest;
    }

    // Any quest's status and title as the index says, by its id, as a look
    // names the quest that pointed at it: null where the index doesn't
    // hold it, and absent until the node has answered. Read as a drawer
    // is shown, so the index needn't be weighed for each look. The index
    // changes in place, so its revision is read first, as owners does, and
    // a drawer held open follows a quest's new title or status.
    function ownerOf(quest) {
        void questKind?.revision;
        return Waiting.owners(questKind?.answered ? questKind.held : null, [quest])[quest];
    }

    // Joel's word on an item, "done" or "notNow", shown at once and kept
    // by the to-do daemon, which writes settled.json from then on (Y2YBTS,
    // 2026-11-10), so the shell writes no file for it. One the daemon
    // can't keep, as while it's down or for an item it doesn't hold, is
    // written here as before, so nothing he said is lost. His word on one
    // a session on another machine says is kept apart (settleAfar): in
    // settled.json, read by key, it would stand for the folder's to-do
    // that later takes the key (modules/to-do's acts.rs).
    function settle(item, how) {
        if (item.far !== undefined) {
            settleAfar(item, how);
            return;
        }
        settled = Waiting.settle(settled, item, how, Date.now());
        const word = settled;
        toDo.ask({ ask: "act", act: how, item: identity(item) }, said => {
            if (said?.done !== true)
                settledFile.setText(JSON.stringify(word));
        });
    }

    // His put-off on an item taken back, as Bring It Back and u on a
    // save ask (launcher/Now.qml): it leaves what the shell keeps at the
    // press, so its row is where it was at once, and the to-do daemon is
    // asked to drop its own with the ask its record gives for that
    // (`back`, modules/to-do's acts/back.rs), which for the folder's is
    // the one made here where its record isn't heard. One the daemon
    // doesn't drop is written here, as his word is (settle). It was said
    // as a notice before he saved it, and is remembered so where it
    // wasn't, so it rings for nothing as it comes back by his own act.
    function takeBack(item) {
        const id = identity(item);
        if (remembered && !noticed[id]) {
            noticed = Object.assign({}, noticed, { [id]: Rises.stamped(Date.now(), item) });
            memory.setText(JSON.stringify(noticed));
        }
        if (item.far !== undefined) {
            settleAfar(item, "back");
            return;
        }
        const notNow = Object.assign({}, settled?.notNow ?? {});
        delete notNow[id];
        settled = Object.assign({}, settled, { notNow });
        const word = settled;
        const ask = Back.askOf(toDo.held, id) ?? { ask: "act", act: "notNowBack", item: id };
        toDo.ask(ask, said => {
            if (said?.done !== true)
                settledFile.setText(JSON.stringify(word));
        });
    }

    // The ask that clears an item, or takes his clear on it back, as the
    // daemon's record of it gives each (WaitingCleared.js's askOf): a far
    // one's as its record was served, and the folder's from the record
    // the daemon holds of it. Null where the record gives none. The
    // folder's taking back is made here where its record doesn't say the
    // clear yet, as its put-off's is (takeBack).
    function clearAsk(item, how) {
        if (item.far !== undefined)
            return item.far.clears[how];
        const id = identity(item);
        return Cleared.askOf(toDo.held?.[`to-do:${id}`], how)
            ?? (how === "back" ? { ask: "act", act: "clearBack", item: id } : null);
    }

    // His clear on an item, or his taking it back (`how`, "clear" or
    // "back"): laid over what the daemon last told at once, and asked of
    // the daemon, which keeps it and tells the to-do's owner.
    function clear(item, how) {
        const name = Cleared.named(item, identity(item));
        clearing = Cleared.pressed(clearing, name, how, { at: Date.now(), item });
        clearSend(name);
    }
    // The presses whose ask is with the daemon or answered, by name, the
    // moment of each. Plain, so changing it notifies nothing.
    readonly property var clearSent: ({})
    // Asks the daemon for the press under `name`, once: the item as it
    // is told now gives the ask. A far one's taking back waits for the
    // record that says the clear, which alone gives its ask.
    function clearSend(name) {
        const move = clearing[name];
        if (move === undefined || clearSent[name] === move.at)
            return;
        const far = move.item.far;
        const now = far === undefined ? move.item
            : afar.find(one => one.far.key === far.key) ?? null;
        const ask = now === null ? null : clearAsk(now, move.how);
        if (ask === null)
            return;
        clearSent[name] = move.at;
        toDo.ask(ask, said => root.clearAnswered(name, move, said));
    }
    // Said when the daemon didn't keep a clear, or a clear taken back:
    // the row is where the daemon has it, and Now says why by `code`,
    // the refusal's, "" where it gave no answer.
    signal uncleared(var item, string how, string code)
    // What the daemon answered a press. Kept, it stands until the
    // daemon's telling bears it out. Not kept, the press is let go, so
    // the row is as the daemon tells it, and a taking back that waited
    // on that clear goes with it.
    function clearAnswered(name, move, said) {
        if (said?.done === true) {
            clearing = Cleared.kept(clearing, name, move.at);
            Qt.callLater(root.clearTend);
            return;
        }
        const code = String(said?.error?.code ?? "").replace(/[^a-z-]/g, "");
        const waited = clearing[name]?.how === "back" && clearSent[name] !== clearing[name].at;
        clearing = Cleared.answered(clearing, name, waited ? clearing[name].at : move.at);
        const who = move.item.far === undefined ? "this machine's folder" : Afar.sayer(move.item);
        console.warn(`waiting: ${Cleared.refusedLine(move.how,
            Word.named(identity(move.item), who), code)}`);
        uncleared(move.item, move.how, code);
    }
    // Lets go each press the daemon's telling bears out, and asks for
    // those not asked yet.
    function clearTend() {
        const left = Cleared.borne(clearing, settled, afar);
        if (left !== clearing)
            clearing = left;
        for (const name of Object.keys(clearing))
            clearSend(name);
    }
    onSettledChanged: Qt.callLater(clearTend)

    // The to-do daemon, asked to keep Joel's word, and watched for the
    // to-dos sessions on other machines say, which only it serves; the
    // folder's own are heard from the node above as they were, and its
    // records of them here are read by nothing. Its watch is every to-do
    // it tells, so one held that it no longer says went while it wasn't
    // heard. Each whole answer is a daemon heard again, perhaps started
    // again with his word forgotten, so what it refused is asked anew.
    Daemon {
        id: toDo

        socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/to-do.sock`
        kind: "to-do"
        readBy: "to-dos said elsewhere"
        answersWhole: true
        onTold: answer => {
            if (answer.id !== "all" || !Array.isArray(answer.records))
                return;
            for (const key of Object.keys(root.afarRefused))
                delete root.afarRefused[key];
            for (const key of Object.keys(root.afarShown))
                delete root.afarShown[key];
            Qt.callLater(root.afarTend);
        }
    }

    // Joel's word on each to-do a session on another machine says, by its
    // key: { how, raised, steady, done, at }, the saying it was given on
    // and when (WaitingAfar.js), a put-off taken back among them until
    // the daemon's record bears it out (WaitingAfarBack.js), and when
    // the daemon's were first ever heard whole here, null until they
    // are. Both are kept in waiting-afar.json.
    property var afarWords: ({})
    property var afarHeard: null
    property bool afarRemembered: false
    // The keys whose ask is with the daemon now, and those whose ask it
    // refused as its record stood, by the `said` of that ask. Plain, so
    // changing them notifies nothing.
    readonly property var afarAsking: ({})
    readonly property var afarRefused: ({})
    // The saying of each one the daemon was told is drawn, by key, since
    // its watch last answered whole: a daemon heard again may have
    // started again, and is told anew of each that stands.
    readonly property var afarShown: ({})
    // What the journal was last told of how many are served and drawn,
    // who said each of those drawn then, by key, and each end hold held
    // back for its session's own ask, as it was named, with those of
    // them remembered as said while they were (hushed, by key).
    readonly property var afarTold: ({ counted: "", drawn: {}, held: {}, hushed: {} })

    // Said when the daemon refuses his word on one as no press mends:
    // its row stands again, and Now says so.
    signal unkept(var item, string how)

    // His word in the journal's words.
    function afarSaid(how) {
        return how === "done" ? "done" : how === "back" ? "taking back of a put-off" : "put-off";
    }

    // Writes his words down, and only then holds them, so a row goes
    // only once his word on it is on disk.
    function afarKeep(words) {
        afarMemory.setText(JSON.stringify({ heard: afarHeard, words: words }));
        afarWords = words;
    }

    // His word on a to-do a session on another machine says: written
    // here first, shown at once, and then asked of the daemon.
    function settleAfar(item, how) {
        afarKeep(Afar.worded(afarWords, item, how, Date.now()));
        delete afarRefused[item.far.key];
        console.info(`waiting: the person's ${afarSaid(how)} on a to-do of ${Afar.sayer(item)}`
            + " was written at their side");
        afarAsks();
    }

    // Asks the daemon for each word of his its record doesn't say, one
    // ask a key at a time, with the record's own ask for that act, a
    // put-off taken back among them.
    function afarAsks() {
        const owed = Afar.owed(afarWords, afar, afarRefused)
            .concat(Back.owed(afarWords, afar, afarRefused, toDo.held));
        for (const one of owed) {
            if (afarAsking[one.key] === true)
                continue;
            afarAsking[one.key] = true;
            toDo.ask(one.ask, said => root.afarAnswered(one, said));
        }
    }

    // Tells the daemon each one For You draws, once a saying, so it can
    // tell that session its to-do is laid at his side: it says so only
    // on this word. A daemon not there to ask is told once it is heard.
    // One that refuses, as a daemon from before it took the word does,
    // is left be: nothing here hangs on its answer.
    function afarShows() {
        if (!afarNow)
            return;
        for (const one of Afar.shown(weighed, afarShown)) {
            afarShown[one.key] = one.ask.said;
            toDo.ask(one.ask, said => {
                if (said === null && root.afarShown[one.key] === one.ask.said)
                    delete root.afarShown[one.key];
            });
        }
    }

    // What the daemon answered an ask of his word. Kept, it is said with
    // how long that took. Not there to ask, it is asked again once it is
    // heard. A record gone or changed under the ask is judged as it is
    // next heard, and not asked again as it stands, as is a put-off the
    // daemon holds none of or keeps for a to-do it doesn't tell. Any other refusal is
    // one no press mends: his word can't be kept, so it is let go, its
    // row stands again, and both the journal and Now say so.
    function afarAnswered(one, said) {
        delete afarAsking[one.key];
        const who = Afar.sayer(one.item);
        if (said?.done === true) {
            const seconds = ((Date.now() - one.at) / 1000).toFixed(1);
            console.info(`waiting: the person's ${afarSaid(one.how)} on a to-do of ${who} was`
                + ` kept by the to-do daemon ${seconds} s after it was given`);
            return;
        }
        if (said === null)
            return;
        const code = String(said?.error?.code ?? "").replace(/[^a-z-]/g, "");
        if (["unknown-item", "changed", "no-not-now", "not-told"].includes(code)) {
            afarRefused[one.key] = one.ask.said;
            return;
        }
        if (afarWords[one.key]?.at === one.at)
            afarKeep(Afar.unworded(afarWords, one.key));
        console.warn(`waiting: the to-do daemon refused the person's ${afarSaid(one.how)} on a`
            + ` to-do of ${who} as ${code === "" ? "nothing it names" : code}, which no press`
            + " mends, so its row stands again");
        unkept(one.item, one.how);
    }

    // Weighs his words against what the daemon tells now: one told no
    // longer is marked, each word the daemon doesn't say is asked of it,
    // and the journal is told what moved. A word that holds no longer is
    // kept, since its row says what it is back under.
    function afarTend() {
        if (!afarRemembered)
            return;
        const tended = Afar.tended(afarWords, afar, afarNow, Date.now());
        for (const one of tended.left.filter(left => left.how === "done"))
            console.info("waiting: a to-do the person said done left the to-do daemon's list "
                + `${(one.after / 1000).toFixed(1)} s after their word`);
        const words = Back.unbacked(tended.words, afar);
        if (words !== afarWords)
            afarKeep(words);
        afarAsks();
        afarShows();
        afarCount();
    }
    onAfarChanged: {
        Qt.callLater(afarTend);
        Qt.callLater(clearTend);
        stirred();
    }
    onWantedByChanged: Qt.callLater(afarTend)
    onWantsHeardChanged: {
        Qt.callLater(afarTend);
        Qt.callLater(backTend);
    }
    onAfarRememberedChanged: {
        Qt.callLater(afarTend);
        stirred();
    }

    // Tells the journal how many the daemon serves and how many of them
    // are drawn, when that moves, and each one drawn that went with no
    // word of his: taken back by its session, or gone with its session's
    // presence, which the daemon's list can't tell apart (DM2UB0,
    // 2026-12-17: "absence alone never ends an ask"; counted until the
    // daemon keeps one through it). And each end hold held back for its
    // session's own ask, as it is held back and as it is drawn after or
    // goes undrawn, so each can be counted as one hold shown once.
    function afarCount() {
        if (!afarNow)
            return;
        const lists = weighed;
        const counts = Afar.counted(afar, lists);
        const counted = JSON.stringify(counts);
        if (counted !== afarTold.counted) {
            afarTold.counted = counted;
            console.info(`waiting: ${Afar.countedSaid(counts)}`);
        }
        for (const who of Afar.gone(afarTold.drawn, afar, afarWords))
            console.info(`waiting: a to-do ${who} said on another machine left For You with`
                + " no word of the person's on it");
        afarTold.drawn = Afar.drawnBy(lists);
        if (!wantsHeard)
            return;
        const held = Afar.heldTold(afarTold, afarParted.held, lists, afar);
        for (const line of held.lines)
            console.info(`waiting: ${line}`);
        afarTold.held = held.held;
        afarTold.hushed = held.hushed;
    }

    FileView {
        id: afarMemory
        path: Quickshell.statePath("waiting-afar.json")
        printErrors: false
        atomicWrites: true
        // Read before anything is weighed by it, and a word of his is on
        // disk before its row goes.
        blockLoading: true
        blockWrites: true
        onLoaded: {
            let read = null;
            try {
                read = JSON.parse(afarMemory.text());
            } catch (error) {
                read = null;
            }
            const words = read?.words;
            root.afarHeard = typeof read?.heard === "number" ? read.heard : null;
            // A word given before this was read stays over what it held.
            root.afarWords = Object.assign({}, typeof words === "object" && words !== null
                && !Array.isArray(words) ? words : {}, root.afarWords);
            root.afarRemembered = true;
        }
        onLoadFailed: root.afarRemembered = true
    }

    FileView {
        id: settledFile
        path: root.settledAt
        printErrors: false
        atomicWrites: true
        // The orchestrator may clear what Joel said, so a change is read.
        watchChanges: true
        onFileChanged: reload()
        onLoaded: {
            try {
                const read = JSON.parse(settledFile.text());
                root.settled = typeof read === "object" && read !== null ? read : {};
            } catch (error) {
                root.settled = {};
            }
            root.settledRead = true;
        }
        onLoadFailed: root.settledRead = true
    }

    // What is remembered of the to-dos back under his word, and of those
    // his word holds on through other words (WaitingWord.js's tended),
    // kept in waiting-back.json; null until anything was ever remembered.
    property var backKept: null
    property bool backRemembered: false

    // Writes what is remembered down, then holds it.
    function backKeep(kept) {
        backMemory.setText(JSON.stringify(kept));
        backKept = kept;
    }

    // Weighs what waits against what was remembered as back under his
    // word: the journal is told each return once, and once more as it
    // leaves, how long it stood and whether he answered it, by his
    // words as they stand now. Nothing is weighed before his words
    // are read, since every to-do he answered would read as never
    // answered, and so as gone and come back; and the first time ever
    // waits until every source is heard whole, since what stands then
    // rings nothing and what is read after it does.
    function backTend() {
        if (!heardAll || !settledRead || !afarRemembered || !backRemembered)
            return;
        const whole = { home: heardNow, afar: afarNow && wantsHeard };
        if (backKept === null && !(whole.home && whole.afar))
            return;
        const far = item => item.far !== undefined;
        const named = item => Word.named(identity(item),
            far(item) ? Afar.sayer(item) : "this machine's folder");
        const held = Waiting.reworded(asked, settled)
            .concat(Back.rowWords(Afar.reworded(afarParted.stand, afarWords)));
        const tended = Word.tended(backKept, {
            rows: items.map(item => ({ id: identity(item), name: named(item), far: far(item),
                item })),
            held: held.map(one => ({ id: one.id, name: named(one.item), far: far(one.item),
                how: one.how, says: one.says })),
            whole,
            words: { home: Waiting.wordNow(asked, settled),
                afar: Afar.wordNow(afar, afarWords) }
        }, Date.now());
        for (const line of tended.lines)
            console.info(`waiting: ${line}`);
        if (tended.memory !== backKept)
            backKeep(tended.memory);
    }
    onItemsChanged: Qt.callLater(backTend)
    // Weighed again as what is told moves or is heard whole, whether or
    // not what he can do now moved, and the withdrawing moment begins
    // where none runs, at whose second end to find it so what went is
    // withdrawn and forgotten (WaitingRises.js). One running is left to
    // end: begun again at each change, steady change from any source
    // would keep it from ever ending.
    function stirred() {
        Qt.callLater(notice);
        withdrawing.start();
    }
    onAskedChanged: stirred()
    onHeardNowChanged: stirred()
    onSettledReadChanged: stirred()
    onBackRememberedChanged: stirred()

    FileView {
        id: backMemory
        path: Quickshell.statePath("waiting-back.json")
        printErrors: false
        atomicWrites: true
        // Read before any return is weighed by it, and a bell that rang
        // is written down before another is weighed.
        blockLoading: true
        blockWrites: true
        onLoaded: {
            let read = null;
            try {
                read = JSON.parse(backMemory.text());
            } catch (error) {
                read = null;
            }
            root.backKept = typeof read?.since === "number" ? read : null;
            root.backRemembered = true;
        }
        onLoadFailed: root.backRemembered = true
    }

    // An item as one line: its title, and how long it takes when it says.
    function titled(item) {
        const said = (Words.of("on:waiting").said ?? {}).first ?? "{title}";
        return typeof item.minutes === "number"
            ? said.replace("{title}", item.title).replace("{minutes}", item.minutes) : item.title;
    }

    // Who an item is, across every file: its quest and its id.
    function identity(item) {
        return Waiting.identity(item);
    }

    // What an item says to him, which one he took out is back by saying
    // anew (Waiting.js's said).
    function said(item) {
        return Waiting.said(item);
    }

    // The session an item is from, running or parked (Waiting.js), or null.
    function session(item) {
        return Waiting.sessionOf(item, known())?.session ?? null;
    }

    // What the shell knows of where an item can be dealt with: niri's
    // windows, the sessions running and parked, and each presence. Bound
    // once rather than built for each of For You's rows.
    readonly property var knownNow: ({
            windows: Object.values(Niri.windows),
            running: Sessions.running,
            parked: Sessions.parked ?? []
        })
    function known() {
        return knownNow;
    }

    // What one not ready yet waits for (Waiting.js).
    function waitsFor(item) {
        return Waiting.waitsFor(item);
    }

    // How an item will be known done (Waiting.js).
    function doneBy(item) {
        return Waiting.doneBy(item);
    }

    // Whether anything but Joel will see an item done (Waiting.js).
    function watched(item) {
        const live = {};
        for (const one of Sessions.running)
            live[one.address] = true;
        return Waiting.watched(item, live);
    }

    // Where an item is done: the window it names, by its exact title, or
    // the window of the session it's from when it names none; null when
    // neither is open.
    function windowOf(item) {
        const deal = Waiting.dealsIn(item, known());
        return deal.to === "window" ? deal.window
            : deal.to === "session" ? deal.session.window ?? null : null;
    }

    // Takes Joel to where an item is dealt with (Waiting.dealsIn): the
    // window it names, or its session as a cell's Go To does, woken first
    // where it's parked, a window opened on it where it has none, held,
    // hosted or elsewhere (Sessions.goTo, which says what it can't open).
    // Never nothing: one from no session the shell knows is told `unfound`.
    signal unfound(var item)
    function go(item) {
        const deal = Waiting.dealsIn(item, known());
        if (deal.to === "window") {
            Niri.act({ FocusWindow: { id: deal.window.id } });
            return;
        }
        if (deal.to !== "session") {
            unfound(item);
            return;
        }
        Sessions.wakeToGo(deal.wake ? deal.session : null, deal.session);
    }

    // When each to-do told was said as a notice, by identity, kept so a
    // restart says none twice, and forgotten once its to-do is told no
    // longer, as its notice is withdrawn (WaitingRises.js).
    // One said again, or by a machine whose clock runs ahead, is kept
    // as said when it says it was raised, where that is later.
    property var noticed: ({})
    property bool remembered: false
    // What each of those asked him to do as its last notice was given,
    // and which things of it changed since where he hasn't answered it
    // (WaitingAsked.js), kept in waiting-noticed-as.json: a restart
    // would else take a change made meanwhile as what it always asked,
    // and its row would say nothing of one it rang for.
    property var noticedAs: ({})
    property bool asRemembered: false
    onAsRememberedChanged: stirred()
    // Which things a to-do he never answered asks him to do otherwise
    // than when it first asked, and when the last changed, as
    // { names, at }; null where none has, and for one back under his
    // word, whose row says that return in its place.
    function changedOf(item) {
        const kept = (item.back ?? null) === null ? noticedAs[identity(item)] : undefined;
        return Array.isArray(kept?.changed) ? { names: kept.changed, at: kept.at } : null;
    }
    // What the weighing before left of each row drawn, in memory alone
    // (WaitingRises.js's `stood`). Plain, so changing it notifies nothing.
    readonly property var rises: ({ stood: null })

    // A notice is given as a row rises on his list, once, by one rule
    // for the folder's own and one said on another machine, which
    // WaitingRises.js weighs and says in the journal: none for one said
    // again while its row stands, for one renamed, or for one that
    // stood before this shell began. `forget` is true as it is weighed
    // at the withdrawing moment's end (`withdrawing`), the second of
    // which to find a to-do told no longer forgets it.
    // Nothing is said until the node has answered for every kind, so an
    // ended quest's item is never said in the moment before the index is.
    // Of those said on another machine, none rings that stood the first
    // time the daemon's were ever heard whole here (afarHeard): each is
    // remembered as said with no notice, and that first hearing is
    // written down, so every one after it rings. None of them is weighed
    // before waiting-afar.json is read, nor, that hearing not written
    // down yet, while the daemon isn't heard: its records are kept
    // through a gap, and would each ring as new.
    // An end hold held back while its session's ask stands, where he has
    // had that ask (Sessions.qml's wantsNoticed), is remembered as said
    // too: that ask's bell was the hold's one bell, so its to-do rises
    // after with none (VV0WMB, 2026-12-17). One never seen held back so,
    // as where the ask came and went while this shell wasn't running,
    // and one whose session's ask had no bell here, as one that stood
    // before the shell began, rings once as any: where it can't be told
    // whether the ask rang, it rings.
    // One back under his word was said once already, so it rings only
    // where a bell is owed that return (backTend, weighed first).
    function notice(forget) {
        backTend();
        if (!remembered || !asRemembered || !heardAll)
            return;
        hush();
        spend();
        const first = afarRemembered && afarNow && afarHeard === null;
        const owed = {};
        for (const item of now) {
            const id = identity(item);
            if (Word.owes(backKept, id, item))
                owed[id] = backKept.back[id].letter;
        }
        const told = { home: {}, afar: {} };
        for (const item of asked)
            told.home[identity(item)] = true;
        for (const item of afar)
            told.afar[identity(item)] = true;
        const said = Rises.weighed(rises.stood, {
            lists: weighed,
            noticed: noticed,
            noticedAs: noticedAs,
            told: told,
            whole: { home: heardNow, afar: afarNow },
            forget: forget === true,
            owed: owed,
            first: first,
            farRead: afarRemembered && (afarNow || afarHeard !== null),
            wants: wantsHeard,
            hushed: hushedRaised,
            at: Date.now()
        });
        rises.stood = said.stood;
        for (const item of said.give)
            asking.createObject(root, { item: item });
        for (const line of said.lines)
            console.info(`waiting: ${line}`);
        if (said.noticed !== noticed) {
            noticed = said.noticed;
            memory.setText(JSON.stringify(noticed));
        }
        if (said.noticedAs !== noticedAs) {
            noticedAs = said.noticedAs;
            asMemory.setText(JSON.stringify(noticedAs));
        }
        let kept = backKept;
        for (const id of said.rung)
            kept = Word.rung(kept, id);
        if (kept !== backKept)
            backKeep(kept);
        if (!first)
            return;
        afarHeard = Date.now();
        afarMemory.setText(JSON.stringify({ heard: afarHeard, words: afarWords }));
        console.info(`waiting: ${Afar.firstSaid(said.hushedFirst)}`);
    }
    onAfarNowChanged: stirred()
    onAfarPartedChanged: stirred()

    // The sessions an ask of whose he has had, by address in capitals.
    readonly property string wantsNoticed: Sessions.wantsNoticed ?? ""
    onWantsNoticedChanged: stirred()

    // Remembers each end hold held back for an ask of its session's he
    // has had as said, by its identity, once for each raising of it
    // seen held back so, and that this shell saw it so. A to-do's id is
    // its session's to choose, and one that ends unfinished a second
    // time raises its end hold under the id the first had: held back
    // again, that raising's notice is its session's ask once more.
    function hush() {
        if (!afarRemembered || !afarNow || !wantsHeard)
            return;
        const had = wantsNoticed.split(" ");
        const quiet = afarParted.held
            .filter(item => had.includes(String(item.owner.address).toUpperCase()));
        const fresh = quiet.filter(item => noticed[identity(item)] === undefined
            || hushedRaised[identity(item)] !== item.raisedAt);
        for (const item of quiet) {
            afarTold.hushed[item.far.key] = true;
            hushedRaised[identity(item)] = item.raisedAt;
        }
        if (fresh.length === 0)
            return;
        const next = Object.assign({}, noticed);
        for (const item of fresh)
            next[identity(item)] = Rises.stamped(Date.now(), item);
        noticed = next;
        memory.setText(JSON.stringify(noticed));
    }
    // The raising each end hold was remembered as said for while it was
    // held back (hush), by its identity.
    readonly property var hushedRaised: ({})
    // Lets go the bell owed a to-do back under his word as raised anew,
    // where that very raising was remembered as said while it was held
    // back: its session's ask, which he has had, was its one notice, and
    // the return's own bell would be a second for one hold (MJ1XJC,
    // 2026-12-17). Nothing kept says so across a start of the shell,
    // where it rings: unsure, it rings.
    function spend() {
        let kept = backKept;
        for (const item of now) {
            const id = identity(item);
            if (!Word.owes(kept, id, item) || item.back.anew !== true
                || typeof item.raisedAt !== "string" || hushedRaised[id] !== item.raisedAt)
                continue;
            kept = Word.rung(kept, id);
            console.info(`waiting: ${Word.unrungLine(Word.named(id, Afar.sayer(item)))}`);
        }
        if (kept !== backKept)
            backKeep(kept);
    }
    onNowChanged: stirred()
    onHeardAllChanged: stirred()
    onRememberedChanged: stirred()

    // A notice goes, marked read, at the second end of this moment to
    // find its item not one Joel can do now: done, put off, told no
    // longer or of an ended quest (WaitingRises.js's `ending`). So one
    // off his list for an instant, as where the node serves a folder
    // or the index short for one read, keeps its notice, and rings no
    // second. One told no longer is forgotten at that same end. One
    // whose row was renamed keeps its notice while that row can be
    // done, since the row rings none of its own. Nothing is withdrawn
    // before the node has answered, while every item looks gone. The
    // memory so holds only what is told, and what waits on a source
    // not heard whole yet. The moment begins again by itself while a
    // notice waits its second end or anything told no longer is yet
    // to be forgotten.
    Timer {
        id: withdrawing
        interval: 1000
        onTriggered: {
            if (!root.remembered || !root.asRemembered || !root.heardAll)
                return;
            root.notice(true);
            const ends = root.rises.stood?.ends ?? null;
            if (ends === null)
                return;
            if (ends.again)
                withdrawing.start();
            const standing = ends.stands;
            for (const id in Notices.live) {
                const notice = Notices.live[id];
                const said = notice.hints["x-waiting"];
                if (notice.appName === "waiting" && said !== undefined && !standing[said]) {
                    Notices.mark(notice.id, true, "withdrawn");
                    notice.dismiss();
                }
            }
            // And one already gone from the screen unseen, so it isn't
            // counted missed once its item is done.
            Notices.settleWaiting(standing);
        }
    }

    // A notice offering to go where it's done, which notify-send prints
    // when Joel takes it. It's named by what's asked, its minutes and its
    // quest below, and its sender says it waits on him: named "Waiting on
    // you", the notices kept since were a second thing of that name beside
    // Now's row. It's the only notice of an action, since a session's want
    // posts none (Sessions.qml), so the quest it's for is said here, as
    // plain text, since a body is read as markup.
    function told(item) {
        const said = Words.of("on:waiting").said ?? {};
        const minutes = typeof item.minutes === "number"
            ? (said.minutes ?? "{minutes} min").replace("{minutes}", item.minutes) : "";
        return [minutes, questOf(item)].filter(part => part !== "").join(" \u00b7 ")
            .replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
    }

    Component {
        id: asking

        Process {
            id: process

            property var item: null

            running: item !== null
            command: item === null ? [] : ["notify-send", "--app-name=waiting",
                `--action=go=${Words.name("verb:on:waiting:go")}`,
                `--hint=string:x-waiting:${root.identity(item)}`,
                item.title, root.told(item)]
            stdout: SplitParser {
                onRead: line => {
                    if (line.trim() === "go")
                        root.go(process.item);
                }
            }
            onExited: process.destroy()
        }
    }

    FileView {
        id: memory
        path: Quickshell.statePath("waiting-noticed.json")
        printErrors: false
        onLoaded: {
            try {
                const read = JSON.parse(memory.text());
                root.noticed = typeof read === "object" && read !== null ? read : {};
            } catch (error) {
                root.noticed = {};
            }
            root.remembered = true;
        }
        onLoadFailed: root.remembered = true
    }

    FileView {
        id: asMemory
        path: Quickshell.statePath("waiting-noticed-as.json")
        printErrors: false
        onLoaded: {
            try {
                const read = JSON.parse(asMemory.text());
                root.noticedAs = typeof read === "object" && read !== null ? read : {};
            } catch (error) {
                root.noticedAs = {};
            }
            root.asRemembered = true;
        }
        onLoadFailed: root.asRemembered = true
    }
}
