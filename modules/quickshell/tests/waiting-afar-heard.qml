pragma ComponentBehavior: Bound

// A to-do a session on another machine says waits on Joel as one of this
// machine's does, through Quickshell itself, with WaitingOnYou.qml as the
// shell has it, and the node, the to-do daemon and notify-send stood in:
// it is one of what he can do now, it is said once as a notice, and his
// word on it is written at his side before its row goes and asked of the
// to-do daemon with the record's own ask, again whenever the daemon tells
// it as waiting still. One he answered waits again only once its ask
// reads otherwise, silent, or its owner raised it anew, which rings once
// a raising, across a restart. A put-off he takes back leaves what the
// shell keeps at that press, the folder's and a far one's alike, its row
// where it was at once and ringing nothing, and the daemon is asked to
// drop its own. One he clears leaves at once and is listed as cleared,
// the daemon asked by the record's own ask; taken back it waits again,
// ringing nothing, and a clear the daemon refuses is said, its row
// standing again. The `for-you-holds-to-dos-said-on-other-machines`
// check runs it twice over one state folder, `RUN` saying which: first,
// where the daemon's to-dos are heard for the first time ever, and again,
// as a shell and a daemon started again find what the first left. It
// runs it three times more, each over a state folder of its own, for
// when a notice is given (DM2UB0, 2026-12-18: as a row rises on his
// list, once): left, resaid and renamed, as `risesStages` says each.
// And twice more over one state folder, for one he never answered
// whose ask changes: changed, and restarted, a shell begun after it
// changed again while none ran.
// Long because its cases are the stages of seven runs over the one
// stand-in node and to-do daemon, which each of them needs whole.
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import "Expect.js" as Expect
import "far-record.js" as FarRecord

ShellRoot {
    id: root

    readonly property string run: Quickshell.env("RUN")
    readonly property bool again: run === "again"
    // What it waits on now, and whether it's judging it, so a change made
    // while judging isn't judged inside itself.
    property string waiting: "the node and the daemon to be heard"
    property bool judging: false

    // The titles notify-send was run with, in the order it wrote them.
    property var notices: []
    // Each act the daemon was asked, as asked, without its id.
    property var acts: []
    // Each to-do the daemon was told is drawn, as told, without its id.
    property var drawn: []
    // What the daemon answers the acts to come, the first first; one it
    // has no answer for is kept, as the real one keeps it.
    property var answers: []
    // Each word of his the shell said it couldn't keep.
    property var unkept: []
    // Each clear of his the shell said the daemon didn't keep, with its code.
    property var uncleared: []
    // What his word's file held as its row went, read in that very change.
    property string written: ""
    property string probing: ""

    readonly property string quest: "QEST-20261215-KTT752"
    readonly property string listed: "QEST-20261216-ZE2DMZ"

    // One to-do of a session on a cloud machine, as the to-do daemon's
    // record says it (modules/to-do), as far-record.js beside this file
    // gives it: `item` laid over what it says, `more` over its record.
    function far(id, item, more) {
        return FarRecord.record(root.quest, id, item, more);
    }
    function askOf(record, act) {
        return record.acts.find(one => one.ask.act === act).ask;
    }
    // What the daemon is told as one is drawn: its record's own ask, its
    // item, who says it and what it says as given, under the name drawn.
    function drawnOf(record) {
        const given = askOf(record, "done");
        return { ask: "drawn", item: given.item, of: given.of, said: given.said };
    }
    function told(record, state, word) {
        return Object.assign({}, record, { state: state, ready: state !== "done" },
            word ? { joel: word } : {});
    }

    // A record as the daemon tells one his put-off stands on, with the
    // ask that takes it back (modules/to-do's acts/back.rs).
    function putOff(record) {
        const given = askOf(record, "notNow");
        return Object.assign(told(record, "later", { said: "not now", at: 1, current: true }),
            { back: { ask: { ask: "act", act: "notNowBack", item: given.item, of: given.of,
                said: given.said } } });
    }

    // A record as the daemon tells one he can clear, with the ask that
    // clears it, and as it tells one his clear stands on, with the ask
    // that takes it back (modules/to-do's acts/clear.rs and back.rs).
    function clearable(record) {
        return Object.assign({}, record,
            { clear: { ask: Object.assign({}, askOf(record, "done"), { act: "clear" }) } });
    }
    function clearedBy(record) {
        const stands = told(record, "cleared", { said: "cleared", at: Date.now() + 60000,
            current: true });
        delete stands.clear;
        return Object.assign(stands,
            { back: { ask: Object.assign({}, askOf(record, "done"), { act: "clearBack" }) } });
    }

    readonly property var sign: far("sign", {})
    readonly property var review: far("review", { minutes: 2 })
    readonly property var wait: far("wait", { ready: false }, { state: "later", ready: false })
    readonly property var third: far("third", { quest: listed, ready: false,
        owner: { session: "s-ze2", address: "ZE2DMZ" } }, { state: "later", ready: false })
    readonly property var fresh: far("fresh", { minutes: 3 })
    // The to-do its session raised as it ended with its work unfinished,
    // which that session asks him itself too while its want is served.
    readonly property var ends: far("ends-unfinished-KTT752", { minutes: 4 })
    // Another session's, whose own ask never had its bell here: one that
    // stood before this shell began, say.
    readonly property var unrung: far("ends-unfinished-REEF22", { minutes: 6,
        owner: { session: "s-reef", address: "REEF22" } })
    // The first end hold as its session raises it anew, under the same
    // id, set as it is told.
    property var endsAnew: null
    // And as it raises it once more after his done on it, while that
    // session asks him itself again.
    property var endsThird: null
    // The last to ring, after that one rose, which he then clears.
    readonly property var last: clearable(far("last", { minutes: 8 }))
    // One he puts off, as its session then says it in other words, and
    // as it then asks something else of him.
    readonly property var edit: far("edit", { minutes: 6 })
    readonly property var editReworded: far("edit", { minutes: 9, said: 4,
        why: "Said another way." })
    readonly property var editAsksMore: far("edit", { minutes: 9, said: 5,
        why: "Said another way.", steps: ["Open it", "Sign it"] })
    // The same once he has said it done and its session has turned that
    // done back, at a time past any this test's clock reads.
    readonly property var editTurned: Object.assign({}, editAsksMore, { turnedBack: {
        at: "2099-01-01T00:00:00.000Z", last: "2099-01-01T00:00:00.000Z",
        why: "nothing here waits for it", times: 1 } })
    // How many acts the daemon had been asked as that record was told.
    property int asked: 0
    // The first far one as its session says it again while its row
    // stands, raised after its notice was given, set as it is told.
    property var signAgain: null
    // The folder's own as its session takes it back and says it under
    // another key, asking the same, and what then takes that one's place
    // asking otherwise.
    readonly property var house: ({ key: "waiting:slack:house", kind: "waiting", heard: 2,
            id: "house", title: "Home", ready: true, minutes: 1 })
    readonly property var garden: ({ key: "waiting:slack:garden", kind: "waiting", heard: 3,
            id: "garden", title: "Garden", ready: true, minutes: 1 })
    // The folder's own as its session gives it steps, as it then sets it
    // a deadline, and as the restarted run finds it, retitled since.
    readonly property var homeSteps: ({ key: "waiting:slack:home", kind: "waiting", heard: 2,
            id: "home", title: "Home", ready: true, minutes: 1, steps: ["Lock up"] })
    readonly property var homeDue: Object.assign({}, homeSteps, { heard: 3,
        deadline: "2099-01-01T00:00:00.000Z" })
    readonly property var homeRetitled: Object.assign({}, homeDue, { heard: 4,
        title: "Home by the gate" })
    // One he says done, and as its session raises it anew after.
    readonly property var anew: far("anew", { minutes: 7 })
    readonly property var anewRaised: far("anew", { minutes: 7, said: 4,
        raisedAt: "2026-12-16T09:00:00.000Z" })

    // What the node serves: one to-do of the folder's own, of no quest,
    // and the one quest of the two its index holds.
    property var waitingRecords: run === "restarted" ? [homeRetitled]
        : [{ key: "waiting:slack:home", kind: "waiting", heard: 1,
            id: "home", title: "Home", ready: true, minutes: 1 }]
    readonly property var questRecords: [{ key: `quest:${listed}`, kind: "quest", heard: 1,
        id: listed, title: "Agents Place", status: "active" }]
    // What the to-do daemon serves as each run begins: the folder's own
    // record among them, which For You never reads from it.
    readonly property var toDoRecords: [{ key: "to-do:slack:home", kind: "to-do", state: "now",
        order: 0, ready: true, item: { id: "home", quest: "slack", title: "Home" } }]
        .concat(again ? [sign, review, fresh, anewRaised, last]
            : run === "first" ? [sign, wait, third, ends, unrung] : [])

    property var nodeWatches: ({})
    property var toDoWatch: null

    function tell(watch, changed, gone) {
        watch.socket.write(`${JSON.stringify({ id: watch.id, changed: changed,
            gone: gone ?? [] })}\n`);
        watch.socket.flush();
    }

    function ids(list) {
        return list.map(one => one.id);
    }
    function item(id) {
        return WaitingOnYou.items.concat(WaitingOnYou.afar).find(one => one.id === id);
    }
    function served(id) {
        return WaitingOnYou.afar.find(one => one.id === id);
    }
    // The to-dos History lists as cleared by him.
    function clearedIds() {
        return ids(WaitingOnYou.cleared.map(one => one.item));
    }
    // What the file of his words holds now, read from the disk by a
    // reader made for the asking: one kept and read again gives what it
    // read the time before.
    function onDisk() {
        const reader = probe.createObject(root);
        const text = reader.text();
        reader.destroy();
        try {
            return JSON.parse(text);
        } catch (error) {
            return {};
        }
    }

    // Judged at each change of what the cases read, each stage by what
    // it waits for, so nothing here is timed.
    function judge() {
        if (judging)
            return;
        judging = true;
        try {
            let stage = stages[waiting];
            while (stage !== undefined && stage())
                stage = stages[waiting];
        } catch (error) {
            Expect.fail(`${waiting}: ${error.message}`);
        }
        judging = false;
    }
    function heard() {
        Qt.callLater(root.judge);
    }
    onNoticesChanged: heard()
    onActsChanged: heard()
    onDrawnChanged: heard()
    onUnkeptChanged: heard()
    onUnclearedChanged: heard()

    // What is told moves several times a moment while the left run's
    // to-do waits to be forgotten, as sessions on other machines say
    // theirs again: it is forgotten all the same.
    property int stirs: 4
    Timer {
        running: root.waiting === "the folder's own to leave and be forgotten"
        repeat: true
        interval: 300
        onTriggered: {
            root.stirs += 1;
            root.tell(root.toDoWatch, [root.far("wait", { ready: false, said: root.stirs },
                { state: "later", ready: false })]);
        }
    }

    // Each withdrawal, by which notices it lets stand, and how many
    // there had been as the renamed run's row was renamed.
    property int settlings: 0
    Connections {
        target: Notices
        function onSettlingsChanged() {
            root.heard();
        }
    }

    Connections {
        target: WaitingOnYou
        function onNowChanged() {
            // As its row goes, in that very change, his word is on disk.
            if (root.probing !== "" && !root.ids(WaitingOnYou.now).includes(root.probing)) {
                root.written = JSON.stringify(
                    root.onDisk().words?.[`${root.quest}:${root.probing}`]?.how ?? null);
                root.probing = "";
            }
            root.heard();
        }
        function onLaterChanged() {
            root.heard();
        }
        function onAfarChanged() {
            root.heard();
        }
        function onAfarHeardChanged() {
            root.heard();
        }
        function onAfarWordsChanged() {
            root.heard();
        }
        function onNoticedChanged() {
            root.heard();
        }
        function onUnkept(each, how) {
            root.unkept = root.unkept.concat([[each.id, how]]);
        }
        function onClearedChanged() {
            root.heard();
        }
        function onUncleared(each, how, code) {
            root.uncleared = root.uncleared.concat([[each.id, how, code]]);
        }
    }

    // Each stage gives whether it was met, moving `waiting` on when it was.
    readonly property var stages: again ? againStages : risesStages[run] ?? firstStages
    // Every case held, so the run ends well.
    function held() {
        root.waiting = "";
        console.info("every case holds");
        Qt.callLater(() => Qt.exit(0));
        return false;
    }

    readonly property var firstStages: ({
        "the node and the daemon to be heard": () => {
            if (WaitingOnYou.afarHeard === null || notices.length < 1)
                return false;
            Expect.same("what he can do now holds the folder's own and the far one, quickest first,"
                + " and not the end hold its session asks him itself",
                ids(WaitingOnYou.now), ["home", "sign"]);

            Expect.same("those not ready wait under Later, though the index holds no such quest",
                ids(WaitingOnYou.later), ["wait", "third"]);
            Expect.same("only the folder's own rang: those standing as the daemon's were first"
                + " heard are remembered as said, and the end hold held back with them, its"
                + " session's ask being its notice, but not the one whose session's ask had no"
                + " bell here",
                [notices, Object.keys(WaitingOnYou.noticed).sort()],
                [["Home"], [`${quest}:${ends.item.id}`, `${quest}:sign`, "slack:home"]]);
            Expect.same("and that first hearing is written down", typeof onDisk().heard, "number");
            Expect.same("one is from its quest by the index's title, else its session's",
                [WaitingOnYou.questOf(item("third")), WaitingOnYou.questOf(item("sign")),
                    WaitingOnYou.questOf(item("wait"))],
                ["Agents Place", "Skiff Ready", "Skiff Ready"]);
            Expect.same("a far one's quest makes no session stand as wanting him",
                Object.keys(WaitingOnYou.standing).sort(), ["SLACK", "slack"]);
            root.waiting = "the daemon to be told each one drawn";
            return true;
        },
        "the daemon to be told each one drawn": () => {
            if (drawn.length < 3)
                return false;
            Expect.same("the daemon is told each one drawn, those standing at the first hearing"
                + " too, by its record's own ask, and never the one held back",
                drawn, [drawnOf(sign), drawnOf(wait), drawnOf(third)]);
            root.waiting = "one raised after to ring";
            tell(toDoWatch, [review]);
            return true;
        },
        "one raised after to ring": () => {
            if (notices.length < 2 || drawn.length < 4)
                return false;
            Expect.same("one raised after the first hearing is said as a notice, once",
                [notices, ids(WaitingOnYou.now)], [["Home", "Do review"], ["home", "review", "sign"]]);
            Expect.same("and said as drawn as its row joins", drawn[3], drawnOf(review));
            root.waiting = "his done to be asked of the daemon";
            root.probing = "sign";
            root.answers = [{ done: true, tells: [told(sign, "done")] }];
            WaitingOnYou.settle(item("sign"), "done");
            Expect.same("its row goes at once", ids(WaitingOnYou.now), ["home", "review"]);
            return true;
        },
        "his done to be asked of the daemon": () => {
            if (acts.length < 1 || served("sign")?.far.done !== true)
                return false;
            Expect.same("his word was on disk as its row went", written, "\"done\"");
            Expect.same("the daemon is asked by the record's own ask, its of and said as given",
                acts, [askOf(sign, "done")]);
            root.waiting = "a daemon that forgot to be asked again";
            root.answers = [{ done: true, tells: [told(sign, "done")] }];
            tell(toDoWatch, [told(sign, "now")]);
            return true;
        },
        "a daemon that forgot to be asked again": () => {
            if (acts.length < 2 || served("sign")?.far.done !== true)
                return false;
            Expect.same("told as waiting again, his done is asked again, by itself",
                acts[1], askOf(sign, "done"));
            Expect.same("and its row never came back, nor rang",
                [ids(WaitingOnYou.now), notices.length], [["home", "review"], 2]);
            root.waiting = "a refusal no press mends to be said";
            root.answers = [{ error: { code: "bad-act", message: "no such act" } }];
            WaitingOnYou.settle(item("review"), "notNow");
            Expect.same("a put-off row leaves for Later at once",
                [ids(WaitingOnYou.now), ids(WaitingOnYou.later)], [["home"], ["review", "wait", "third"]]);
            return true;
        },
        "a refusal no press mends to be said": () => {
            if (unkept.length < 1)
                return false;
            Expect.same("a word the daemon can't keep is said as unkept, its row standing again",
                [unkept, ids(WaitingOnYou.now), Object.keys(WaitingOnYou.afarWords)],
                [[["review", "notNow"]], ["home", "review"], [`${quest}:sign`]]);
            Expect.same("and is on disk no longer", Object.keys(onDisk().words), [`${quest}:sign`]);
            root.waiting = "a record changed under the ask to be asked as it reads";
            const said = far("review", { minutes: 2, said: 4 });
            root.answers = [{ error: { code: "changed", message: "another saying" }, tells: [said] },
                { done: true, tells: [told(said, "later", { said: "not now", at: 1,
                    current: true })] }];
            WaitingOnYou.settle(item("review"), "notNow");
            return true;
        },
        "a record changed under the ask to be asked as it reads": () => {
            if (acts.length < 5 || served("review")?.far.putOff !== true)
                return false;
            Expect.same("refused as changed, it is asked again by the record as it then reads",
                [acts[3].said === askOf(review, "notNow").said, acts[4].said.startsWith("4 "),
                    acts[4].act], [true, true, "notNow"]);
            Expect.same("and stayed put off throughout, nothing said as unkept",
                [ids(WaitingOnYou.later), unkept.length], [["review", "wait", "third"], 1]);
            root.waiting = "a key the folder holds to be the folder's";
            root.waitingRecords = waitingRecords.concat([{ key: `waiting:${listed}:third`,
                kind: "waiting", heard: 2, id: "third", title: "The Folder's", ready: false }]);
            tell(nodeWatches.waiting, waitingRecords);
            return true;
        },
        "a key the folder holds to be the folder's": () => {
            if (WaitingOnYou.asked.length < 2)
                return false;
            Expect.same("one key is one row, the folder's",
                WaitingOnYou.later.filter(one => one.id === "third").map(one => one.title),
                ["The Folder's"]);
            root.waiting = "one told no longer to go";
            tell(toDoWatch, [], [wait.key]);
            return true;
        },
        "one told no longer to go": () => {
            if (served("wait") !== undefined)
                return false;
            Expect.same("one the daemon tells no longer leaves", ids(WaitingOnYou.later),
                ["review", "third"]);
            Expect.same("each was said as drawn once a saying, one said anew again, and neither the"
                + " one his done hid, told as waiting again, nor the one the daemon refused",
                drawn.map(one => [one.item.split(":")[1], one.said.split(" ")[0]]),
                [["sign", "3"], ["wait", "3"], ["third", "3"], ["review", "3"], ["review", "4"]]);
            root.waiting = "an end hold to stand once its session asks him no more";
            Sessions.wants = {};
            return true;
        },
        "an end hold to stand once its session asks him no more": () => {
            if (drawn.length < 7)
                return false;
            Expect.same("with no want of its session served, each stands as any other, drawn,"
                + " counted and said as drawn",
                [ids(WaitingOnYou.now), drawn.slice(5)],
                [["home", ends.item.id, unrung.item.id], [drawnOf(ends), drawnOf(unrung)]]);
            root.waiting = "the same end hold raised anew to be drawn again";
            root.endsAnew = far(ends.item.id, { minutes: 4, said: 4,
                raisedAt: new Date(Date.now() + 60000).toISOString() });
            tell(toDoWatch, [endsAnew]);
            return true;
        },
        "the same end hold raised anew to be drawn again": () => {
            if (drawn.length < 8)
                return false;
            Expect.same("raised anew under the same id, it is said as drawn again",
                drawn[7], drawnOf(endsAnew));
            root.waiting = "one more to ring and be put off";
            tell(toDoWatch, [edit]);
            return true;
        },
        "one more to ring and be put off": () => {
            if (!notices.includes("Do edit"))
                return false;
            Expect.same("the end hold whose session's ask had no bell here rang once as it rose;"
                + " the one whose ask had rang nothing then, that ask being its one notice, nor"
                + " as its session raised it anew while its row stood; then the next to-do rang",
                notices.slice(2), [`Do ${unrung.item.id}`, "Do edit"]);
            root.waiting = "his put-off on it to be kept";
            root.answers = [{ done: true, tells: [putOff(edit)] }];
            WaitingOnYou.settle(item("edit"), "notNow");
            return true;
        },
        "his put-off on it to be kept": () => {
            if (acts.length < 6 || served("edit")?.far.putOff !== true)
                return false;
            root.waiting = "his put-off taken back to be asked of the daemon";
            root.answers = [{ done: true, tells: [edit] }];
            WaitingOnYou.takeBack(item("edit"));
            Expect.same("a put-off he takes back leaves his words at the press, on disk too, a"
                + " word that he took it back in its place, and its row waits on him at once"
                + " though the daemon tells it put off still",
                [ids(WaitingOnYou.now).includes("edit"), ids(WaitingOnYou.later).includes("edit"),
                    WaitingOnYou.afarWords[`${quest}:edit`]?.how,
                    onDisk().words?.[`${quest}:edit`]?.how, served("edit")?.far.putOff],
                [true, false, "back", "back", true]);
            return true;
        },
        "his put-off taken back to be asked of the daemon": () => {
            if (acts.length < 7 || served("edit")?.far.putOff !== false
                    || WaitingOnYou.afarWords[`${quest}:edit`] !== undefined)
                return false;
            Expect.same("the daemon is asked by the ask its record gave for that, and once its"
                + " record says no put-off the word goes, its row standing and nothing rung",
                [acts[6], ids(WaitingOnYou.now).includes("edit"),
                    Object.keys(onDisk().words).includes(`${quest}:edit`), notices.length],
                [putOff(edit).back.ask, true, false, 4]);
            root.waiting = "his put-off on it to be kept again";
            root.answers = [{ done: true, tells: [putOff(edit)] }];
            WaitingOnYou.settle(item("edit"), "notNow");
            return true;
        },
        "his put-off on it to be kept again": () => {
            if (acts.length < 8 || served("edit")?.far.putOff !== true)
                return false;
            root.waiting = "his put-off to stand through other words";
            root.answers = [{ done: true, tells: [told(editReworded, "later",
                { said: "not now", at: 1, current: true })] }];
            // A daemon that held his word to every word would tell it as
            // waiting again, so the shell is held to its own judgement.
            tell(toDoWatch, [editReworded]);
            return true;
        },
        "his put-off to stand through other words": () => {
            if (acts.length < 9 || served("edit")?.far.putOff !== true)
                return false;
            Expect.same("said in other words, asking the same, it stays put off, and his word is"
                + " asked of the daemon again by the record as it then reads",
                [ids(WaitingOnYou.later).includes("edit"), ids(WaitingOnYou.now).includes("edit"),
                    acts[8].act, acts[8].said.startsWith("4 ")], [true, false, "notNow", true]);
            root.waiting = "one that asks otherwise to come back";
            tell(toDoWatch, [editAsksMore]);
            return true;
        },
        "one that asks otherwise to come back": () => {
            if (!ids(WaitingOnYou.now).includes("edit"))
                return false;
            const back = item("edit").back;
            Expect.same("asking otherwise than he put it off on, it waits again and says what of"
                + " its ask changed", [back?.how, back?.anew, back?.changed],
                ["notNow", false, ["steps"]]);
            root.waiting = "his done on it to be kept";
            root.answers = [{ done: true, tells: [told(editAsksMore, "done")] }];
            WaitingOnYou.settle(item("edit"), "done");
            return true;
        },
        "his done on it to be kept": () => {
            if (served("edit")?.far.done !== true)
                return false;
            root.waiting = "a done its session turned back to wait again";
            root.asked = acts.length;
            tell(toDoWatch, [editTurned]);
            return true;
        },
        "a done its session turned back to wait again": () => {
            if (acts.length === asked && !ids(WaitingOnYou.now).includes("edit"))
                return false;
            const back = item("edit")?.back;
            Expect.same("turned back by its session, it waits again under his done and says so,"
                + " and the daemon is asked for nothing", [back?.how, back?.turned, acts.length],
                ["done", { at: Date.parse("2099-01-01T00:00:00.000Z"),
                    why: "nothing here waits for it", times: 1 }, asked]);
            root.waiting = "another to ring and be said done";
            tell(toDoWatch, [anew]);
            return true;
        },
        "another to ring and be said done": () => {
            if (notices.length < 6)
                return false;
            Expect.same("the one back for a changed ask rang nothing, and rang once as its session"
                + " turned his done back: then the next bell is the next to-do's",
                notices.slice(3), ["Do edit", "Do edit", "Do anew"]);
            root.waiting = "his done on that one to be kept";
            root.answers = [{ done: true, tells: [told(anew, "done")] }];
            WaitingOnYou.settle(item("anew"), "done");
            return true;
        },
        "his done on that one to be kept": () => {
            if (served("anew")?.far.done !== true)
                return false;
            root.waiting = "one raised anew after his done to ring";
            tell(toDoWatch, [anewRaised]);
            return true;
        },
        "one raised anew after his done to ring": () => {
            if (notices.length < 7)
                return false;
            const back = item("anew").back;
            Expect.same("raised anew since his done, it waits again, says so, and rings once more",
                [ids(WaitingOnYou.now).includes("anew"), back?.how, back?.anew, notices[6]],
                [true, "done", true, "Do anew"]);
            WaitingOnYou.settle(item("home"), "notNow");
            const offHome = [ids(WaitingOnYou.now).includes("home"),
                ids(WaitingOnYou.later).includes("home")];
            // One put off that no notice was remembered for is remembered
            // as said when he takes it back, so it rings for nothing then.
            const home = WaitingOnYou.identity(item("home"));
            const unsaid = Object.assign({}, WaitingOnYou.noticed);
            delete unsaid[home];
            WaitingOnYou.noticed = unsaid;
            WaitingOnYou.takeBack(item("home"));
            Expect.same("the folder's own he put off and took back is where it was at once, the"
                + " shell keeping his put-off no longer, and is remembered as said",
                [offHome, ids(WaitingOnYou.now).includes("home"),
                    Object.keys(WaitingOnYou.settled.notNow ?? {}),
                    typeof WaitingOnYou.noticed[home]], [[false, true], true, [], "number"]);
            root.waiting = "the folder's own raised anew after his done to ring";
            WaitingOnYou.settle(item("home"), "done");
            Expect.same("the folder's own goes at his done", ids(WaitingOnYou.now).includes("home"),
                false);
            tell(nodeWatches.waiting, [{ key: "waiting:slack:home", kind: "waiting", heard: 3,
                raisedAt: "2099-01-01T00:00:00.000Z" }]);
            return true;
        },
        "the folder's own raised anew after his done to ring": () => {
            if (notices.length < 8 || acts.length < 14)
                return false;
            Expect.same("the daemon was asked to drop the folder's put-off too, by the ask made"
                + " here where its record gives none, and taking it back rang nothing",
                [acts.slice(11).map(one => [one.act, one.item, one.of]), notices.slice(0, 7)],
                [[["notNow", "slack:home", undefined], ["notNowBack", "slack:home", undefined],
                    ["done", "slack:home", undefined]],
                    ["Home", "Do review", `Do ${unrung.item.id}`, "Do edit", "Do edit", "Do anew",
                        "Do anew"]]);
            const back = item("home").back;
            Expect.same("the folder's own, raised anew since his done, waits again, says so, and"
                + " rings once more, though it was said as a notice before",
                [ids(WaitingOnYou.now).includes("home"), back?.how, back?.anew, notices[7]],
                [true, "done", true, "Home"]);
            root.waiting = "his done on the end hold to be kept";
            root.answers = [{ done: true, tells: [told(endsAnew, "done")] }];
            WaitingOnYou.settle(item(ends.item.id), "done");
            return true;
        },
        "his done on the end hold to be kept": () => {
            if (served(ends.item.id)?.far.done !== true)
                return false;
            root.waiting = "the end hold raised once more to be held back";
            Sessions.wants = { KTT752: { kind: "want", address: "KTT752" } };
            root.endsThird = far(ends.item.id, { minutes: 4, said: 5,
                raisedAt: new Date(Date.now() + 120000).toISOString() });
            tell(toDoWatch, [endsThird]);
            return true;
        },
        "the end hold raised once more to be held back": () => {
            // That raising was seen held back for an ask he has had.
            if (ids(WaitingOnYou.now).includes(ends.item.id)
                || WaitingOnYou.hushedRaised[`${quest}:${ends.item.id}`]
                    !== endsThird.item.raisedAt)
                return false;
            root.waiting = "the end hold back under his done to rise";
            Sessions.wants = {};
            return true;
        },
        "the end hold back under his done to rise": () => {
            if (!ids(WaitingOnYou.now).includes(ends.item.id))
                return false;
            const back = item(ends.item.id).back;
            Expect.same("raised once more since his done and held back for an ask he has had,"
                + " it waits again under that done", [back?.how, back?.anew], ["done", true]);
            root.waiting = "the last one to ring";
            tell(toDoWatch, [last]);
            return true;
        },
        "the last one to ring": () => {
            if (!notices.includes("Do last"))
                return false;
            Expect.same("the end hold back under his done rang nothing as it rose, its session's"
                + " ask being that raising's one notice: the next bell is the next to-do's",
                notices.slice(8), ["Do last"]);
            root.waiting = "his clear to be asked of the daemon";
            root.asked = acts.length;
            root.answers = [{ done: true, tells: [clearedBy(last)] }];
            WaitingOnYou.clear(item("last"), "clear");
            Expect.same("one he clears leaves what waits on him at once and is listed as cleared,"
                + " before the daemon has answered",
                [ids(WaitingOnYou.now).includes("last"), clearedIds()], [false, ["last"]]);
            return true;
        },
        "his clear to be asked of the daemon": () => {
            if (acts.length < asked + 1 || served("last")?.far.cleared?.stands !== true)
                return false;
            Expect.same("the daemon is asked to clear it by the record's own ask, whole",
                acts[asked], last.clear.ask);
            Expect.same("told cleared, it stays out and listed as cleared",
                [ids(WaitingOnYou.now).includes("last"), clearedIds()], [false, ["last"]]);
            root.waiting = "his clear taken back to be asked of the daemon";
            root.answers = [{ done: true, tells: [last] }];
            WaitingOnYou.clear(item("last"), "back");
            Expect.same("taken back, it waits on him again at once",
                [ids(WaitingOnYou.now).includes("last"), clearedIds()], [true, []]);
            return true;
        },
        "his clear taken back to be asked of the daemon": () => {
            if (acts.length < asked + 2 || served("last")?.far.cleared !== null)
                return false;
            Expect.same("the daemon is asked to take it back by the ask its cleared record gave,"
                + " and a to-do back from his clear rings nothing",
                [acts[asked + 1], ids(WaitingOnYou.now).includes("last"), notices.length],
                [clearedBy(last).back.ask, true, 9]);
            root.waiting = "a clear the daemon refuses to be said";
            root.answers = [{ error: { code: "changed", message: "another saying" } }];
            WaitingOnYou.clear(item("last"), "clear");
            return true;
        },
        "a clear the daemon refuses to be said": () => {
            if (uncleared.length < 1)
                return false;
            Expect.same("a clear the daemon refused is said with its code, and its row stands"
                + " again, cleared no longer",
                [uncleared, ids(WaitingOnYou.now).includes("last"), clearedIds()],
                [[["last", "clear", "changed"]], true, []]);
            return held();
        }
    })

    // A shell and a daemon started again: the daemon has forgotten his
    // words and tells both to-dos as waiting, beside one new, the one
    // raised anew after his done, which rang in the run before, and the
    // last to ring in it, which stood unanswered as it ended.
    readonly property var againStages: ({
        "the node and the daemon to be heard": () => {
            if (acts.length < 2 || notices.length < 1 || drawn.length < 4)
                return false;
            Expect.same("a daemon heard anew is told each one that stands drawn, and not the one"
                + " his done hides", drawn,
                [drawnOf(fresh), drawnOf(anewRaised), drawnOf(last), drawnOf(review)]);
            Expect.same("each word of his is asked of the daemon again, by the record's own ask",
                acts, [askOf(review, "notNow"), askOf(sign, "done")]);
            Expect.same("neither row came back", [ids(WaitingOnYou.now), ids(WaitingOnYou.later)],
                [["home", "fresh", "anew", "last"], ["review"]]);
            Expect.same("and only the new one rang: a start of the shell and of the daemon is"
                + " no rising, for the folder's own or the far one that stood unanswered, and"
                + " the one raised anew after his done rang in the run before",
                notices, ["Do fresh"]);
            root.waiting = "the new one to leave and be forgotten";
            WaitingOnYou.settle(item("home"), "done");
            tell(toDoWatch, [], [fresh.key]);
            return true;
        },
        // What is told no longer is forgotten as its notice is
        // withdrawn, and at that weighing what is told still is
        // remembered, drawn or not: the far one from the run before,
        // the one his done hides and the folder's own, which he says
        // done here, stay so, and ring nothing.
        "the new one to leave and be forgotten": () => {
            if (WaitingOnYou.noticed[`${quest}:fresh`] !== undefined)
                return false;
            Expect.same("what the daemon tells still is remembered as the one it tells no"
                + " longer is forgotten, so nothing more rang",
                [`${quest}:last`, `${quest}:sign`, "slack:home"]
                    .map(one => WaitingOnYou.noticed[one] !== undefined)
                    .concat([ids(WaitingOnYou.now), notices]),
                [true, true, true, ["anew", "last"], ["Do fresh"]]);
            return held();
        }
    })

    // When a notice is given: as a row rises on his list, once, and at
    // no other time (DM2UB0, 2026-12-18). Each run begins with the
    // folder's own alone, which rings as it rises.
    readonly property var risesStages: ({
        // One told gone and back at once, as where the node serves its
        // folder short for one read, is the row it was. One that leaves
        // his list until it is forgotten, as its notice is withdrawn,
        // and rises again is a new row.
        left: {
            "the node and the daemon to be heard": () => {
                if (WaitingOnYou.afarHeard === null || notices.length < 1)
                    return false;
                root.waiting = "the folder's own to go for an instant";
                tell(nodeWatches.waiting, [], ["waiting:slack:home"]);
                return true;
            },
            "the folder's own to go for an instant": () => {
                if (ids(WaitingOnYou.items).includes("home"))
                    return false;
                root.waiting = "the folder's own to be back";
                tell(nodeWatches.waiting, waitingRecords);
                return true;
            },
            "the folder's own to be back": () => {
                if (!ids(WaitingOnYou.now).includes("home"))
                    return false;
                root.waiting = "the folder's own to leave and be forgotten";
                tell(nodeWatches.waiting, [], ["waiting:slack:home"]);
                return true;
            },
            "the folder's own to leave and be forgotten": () => {
                if (ids(WaitingOnYou.items).includes("home")
                    || WaitingOnYou.noticed["slack:home"] !== undefined)
                    return false;
                Expect.same("one told gone and back at once rang nothing", notices, ["Home"]);
                root.waiting = "the one that left to rise again and ring";
                tell(nodeWatches.waiting, waitingRecords);
                return true;
            },
            "the one that left to rise again and ring": () => {
                if (notices.length < 2)
                    return false;
                Expect.same("one told gone and back at once rang nothing, and one that left"
                    + " his list, was forgotten and rises again is a new row, and rings once"
                    + " more", notices, ["Home", "Home"]);
                return held();
            }
        },
        // One said again while its row stands rings nothing, a far one
        // too, whenever its session says it raised it.
        resaid: {
            "the node and the daemon to be heard": () => {
                if (WaitingOnYou.afarHeard === null || notices.length < 1)
                    return false;
                root.waiting = "a far one to ring";
                tell(toDoWatch, [sign]);
                return true;
            },
            "a far one to ring": () => {
                if (notices.length < 2 || drawn.length < 1)
                    return false;
                root.waiting = "the same one said again to be drawn";
                root.signAgain = far("sign", { said: 4,
                    raisedAt: new Date(Date.now() + 60000).toISOString() });
                tell(toDoWatch, [signAgain]);
                return true;
            },
            "the same one said again to be drawn": () => {
                if (drawn.length < 2)
                    return false;
                root.waiting = "the next to-do to ring";
                tell(toDoWatch, [review]);
                return true;
            },
            "the next to-do to ring": () => {
                if (!notices.includes("Do review") || drawn.length < 3)
                    return false;
                Expect.same("one said again while its row stands rings nothing, though its"
                    + " session says it raised it since its notice: the next bell is the next"
                    + " to-do's", notices, ["Home", "Do sign", "Do review"]);
                return held();
            }
        },
        // One its session takes back and says under another key in the
        // same telling, asking the same, is one row renamed, and rings
        // nothing; asking otherwise it is new.
        renamed: {
            "the node and the daemon to be heard": () => {
                if (WaitingOnYou.afarHeard === null || notices.length < 1)
                    return false;
                root.waiting = "the folder's own renamed to stand";
                tell(nodeWatches.waiting, [house], ["waiting:slack:home"]);
                return true;
            },
            "the folder's own renamed to stand": () => {
                if (!ids(WaitingOnYou.now).includes("house"))
                    return false;
                Expect.same("taken back and said under another key, it is one row",
                    ids(WaitingOnYou.now), ["house"]);
                root.settlings = Notices.settlings;
                root.waiting = "a withdrawal to pass over the row renamed";
                return true;
            },
            // The one notice it had was sent under the key it had then,
            // which any notice keeps through the first withdrawal to
            // find its row gone, so a second is stirred.
            "a withdrawal to pass over the row renamed": () => {
                if (Notices.settlings < root.settlings + 1)
                    return false;
                root.waiting = "a second withdrawal to pass over the row renamed";
                tell(toDoWatch, [wait]);
                return true;
            },
            "a second withdrawal to pass over the row renamed": () => {
                if (Notices.settlings < root.settlings + 2)
                    return false;
                Expect.same("the notice it had under the key it had stands while it does",
                    [Notices.settled["slack:house"], Notices.settled["slack:home"]],
                    [true, true]);
                root.waiting = "one that takes its place asking otherwise to ring";
                tell(nodeWatches.waiting, [garden], ["waiting:slack:house"]);
                return true;
            },
            "one that takes its place asking otherwise to ring": () => {
                if (!notices.includes("Garden"))
                    return false;
                Expect.same("the one renamed, asking the same, rang nothing, and the one that"
                    + " took its place asking otherwise is new, and rang",
                    notices, ["Home", "Garden"]);
                return held();
            }
        },
        // One he never answered whose steps change as its row stands
        // rings once for that, and its row is told what changed; its
        // deadline alone moving rings nothing.
        changed: {
            "the node and the daemon to be heard": () => {
                if (WaitingOnYou.afarHeard === null || notices.length < 1)
                    return false;
                root.waiting = "the folder's own given steps to ring";
                tell(nodeWatches.waiting, [homeSteps]);
                return true;
            },
            "the folder's own given steps to ring": () => {
                if (notices.length < 2)
                    return false;
                Expect.same("one never answered whose steps change rings once more, and its row"
                    + " is told what changed",
                    [notices, WaitingOnYou.changedOf(item("home"))?.names],
                    [["Home", "Home"], ["steps"]]);
                root.waiting = "its deadline set to be drawn";
                tell(nodeWatches.waiting, [homeDue]);
                return true;
            },
            "its deadline set to be drawn": () => {
                if (item("home")?.deadline !== homeDue.deadline)
                    return false;
                root.waiting = "the next to-do to ring";
                tell(toDoWatch, [review]);
                return true;
            },
            "the next to-do to ring": () => {
                if (!notices.includes("Do review"))
                    return false;
                Expect.same("its deadline alone moving rang nothing: the next bell is the next"
                    + " to-do's", notices, ["Home", "Home", "Do review"]);
                return held();
            }
        },
        // What it asked is kept across a start of the shell: retitled
        // while none ran, it rings as the next begins, and its row says
        // all that changed since it first asked.
        restarted: {
            "the node and the daemon to be heard": () => {
                if (WaitingOnYou.afarHeard === null || notices.length < 1)
                    return false;
                Expect.same("one that changed while no shell ran rings as the next begins, and"
                    + " what changed adds up for its row",
                    [notices, WaitingOnYou.changedOf(item("home"))?.names],
                    [["Home by the gate"], ["steps", "title"]]);
                return held();
            }
        }
    })

    // The agents daemon serves a want of the session whose end hold the
    // first run holds back.
    Component.onCompleted: {
        Sessions.wants = run === "first" ? { KTT752: { kind: "want", address: "KTT752" },
            REEF22: { kind: "want", address: "REEF22" } } : {};
        Sessions.wantsNoticed = "KTT752";
        Sessions.running = [{ address: "KTT752", title: "Skiff Ready",
            presence: { session: "s-ktt", addresses: ["KTT752"] } }];
    }

    // What notify-send was run with, a title a line, heard as it's written.
    FileView {
        path: Quickshell.env("NOTICED")
        watchChanges: true
        onFileChanged: reload()
        onLoaded: root.notices = text().split("\n").filter(line => line !== "")
    }

    // The file his words are kept in, read whole as a case asks.
    Component {
        id: probe

        FileView {
            path: Quickshell.statePath("waiting-afar.json")
            blockLoading: true
            printErrors: false
        }
    }

    // A stand-in for the machine's node, speaking the daemon interface:
    // hello, and a watch of each kind For You reads, answered whole.
    SocketServer {
        active: true
        path: Sessions.nodePath
        handler: Socket {
            id: node
            parser: SplitParser {
                onRead: line => {
                    const ask = JSON.parse(line);
                    const records = { waiting: root.waitingRecords, verdict: [],
                        quest: root.questRecords };
                    let answer;
                    if (ask.ask === "hello") {
                        answer = { id: ask.id, version: 1, domain: "node", state: "running" };
                    } else if (ask.ask === "watch" && ask.kind in records) {
                        root.nodeWatches[ask.kind] = { socket: node, id: ask.id };
                        answer = { id: ask.id, records: records[ask.kind] };
                    } else {
                        Expect.fail(`an ask For You has no need of the node for: ${line}`);
                        answer = { id: ask.id, error: { code: "unknown-ask", message: line } };
                    }
                    node.write(`${JSON.stringify(answer)}\n`);
                    node.flush();
                }
            }
        }
    }

    // A stand-in for the to-do daemon: hello, the watch of its to-dos
    // answered whole, and each act answered as the case says, with what
    // the daemon then tells of its records after the answer.
    SocketServer {
        active: true
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/to-do.sock`
        handler: Socket {
            id: toDo
            parser: SplitParser {
                onRead: line => {
                    const ask = JSON.parse(line);
                    let answer;
                    let tells = [];
                    if (ask.ask === "hello") {
                        answer = { id: ask.id, version: 1, domain: "to-do", state: "running" };
                    } else if (ask.ask === "watch" && ask.kind === "to-do") {
                        root.toDoWatch = { socket: toDo, id: ask.id };
                        answer = { id: ask.id, records: root.toDoRecords };
                    } else if (ask.ask === "act") {
                        const said = root.answers[0] ?? { done: true };
                        root.answers = root.answers.slice(1);
                        tells = said.tells ?? [];
                        answer = Object.assign({ id: ask.id }, said.error
                            ? { error: said.error } : { done: true });
                        const asked = Object.assign({}, ask);
                        delete asked.id;
                        root.acts = root.acts.concat([asked]);
                    } else if (ask.ask === "drawn") {
                        // One it refuses, as a daemon from before it took
                        // the word refuses every one.
                        answer = Object.assign({ id: ask.id }, ask.item.endsWith(":third")
                            ? { error: { code: "unknown-ask", message: line } } : { drawn: true });
                        const told = Object.assign({}, ask);
                        delete told.id;
                        root.drawn = root.drawn.concat([told]);
                    } else {
                        Expect.fail(`an ask For You has no need of the to-do daemon for: ${line}`);
                        answer = { id: ask.id, error: { code: "unknown-ask", message: line } };
                    }
                    toDo.write(`${JSON.stringify(answer)}\n`);
                    toDo.flush();
                    if (tells.length > 0)
                        root.tell(root.toDoWatch, tells);
                }
            }
        }
    }

    // Nothing here waits forever: a case that never comes fails, by name.
    Timer {
        running: true
        interval: 30000
        onTriggered: Expect.fail(`never came: ${root.waiting}`)
    }
}
