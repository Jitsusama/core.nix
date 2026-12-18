// How For You weighs what needs Joel, run in Qt's own JavaScript engine, the
// one the shell runs it in. The `for-you-weighs-what-needs-joel` check copies
// modules/quickshell/launcher/ForYou.js, ForYouAsks.js, ForYouClears.js, ForYouDrawers.js,
// ForYouGone.js, ForYouLater.js, LookForm.js, Looks.js, MeshAddress.js, NotPresenting.js,
// Order.js and Raised.js beside this file and runs
// `qml -platform offscreen for-you.qml`. Each case is one of the design's
// rules (VKCF3Z, 2026-11-08): what blocks a session
// counts most, then what's due, what he can do now, its kind and how long it
// has waited; the heaviest leads and ties keep the order they came in; a
// to-do, or a look or a thing to try that blocks a session, needs him now,
// one of those only due is his to read today with nobody stuck, and the
// rest stand in their kind's row, the oldest first among ties; a
// row's side says its strongest reason; the looks folder's files are read
// into what waits and what's history, a file that can't be read left out,
// only one that changed parsed again, and one waiting three days gone quiet;
// what other sources give For You, as Passwords' one to-do, is gathered into
// what waits and what's done, and weighed beside the rest; one of those he
// took out stays out while it says what it did; what s saves for later
// and what it says where it saves nothing; what d says where it clears
// nothing and once it cleared; History's drawer says how many
// each source keeps; and a session its node says stands not presenting is
// listed only where its record's weight says others wait on it or its
// quest is driven, named by since when it has stood.
// How each stands under its cell is for-you-cells.qml's.
// Long because a look's cases, its
// second form's and its answers' among them, read the same records the
// weighing cases build, in the one run of the files its check copies;
// LookForm.js's own cases are the first to go to a file of their own if
// it grows past this.
import QtQuick
import "ForYou.js" as ForYou
import "ForYouAsks.js" as Asks
import "ForYouClears.js" as Clears
import "ForYouDrawers.js" as Drawers
import "ForYouGone.js" as Gone
import "ForYouLater.js" as Later
import "LookForm.js" as LookForm
import "Looks.js" as Looks
import "NotPresenting.js" as NotPresenting

QtObject {
    // A test that throws ends as a failure, rather than leaving qml running.
    Component.onCompleted: {
        try {
            run();
        } catch (error) {
            console.warn(`the test threw: ${error}`);
            Qt.exit(1);
        }
    }

    // A thing he took out with its row is the same thing while it says
    // what it did: its name ends with a stamp of that, so one rewritten
    // under its id, never absent, is one that wasn't there (Joel,
    // 2026-12-06: a row he takes out stays gone until the thing itself
    // changes in a way that matters). A name kept before names were
    // stamped stands for its thing whatever it says, until a whole read
    // of its source gives it the stamp its thing has then.
    function stampsHold(expect) {
        const look = { id: "a", kind: "page", target: "https://example.com", title: "Read A",
            why: "Because.", ask: "", state: "waiting", at: "2026-12-07T10:00:00Z" };
        const saying = more => Asks.lookNamed(Object.assign({}, look, more));
        const named = saying({});
        expect("a look is named by its id and a stamp of what it says",
            [Asks.unstamped(named), Asks.isStamped(named), Asks.isStamped("look:a"),
                named === saying({}), Asks.unstamped("look:a")],
            ["look:a", true, false, true, "look:a"]);
        expect("a look's words, what it asks back, what follows and what it points at each "
            + "change its name; being opened, answered or pointed at again as it was "
            + "changes nothing",
            [{ title: "Read A Again" }, { why: "Since." }, { ask: "Which?" },
                { choices: [{ value: "Keep It" }] }, { target: "https://example.org" },
                { kind: "pr" }, { happened: "It landed." }, { matters: "It was slow." },
                { act: "Try It" }, { wants: { words: true } }, { ifNothing: "I merge at five." },
                { state: "opened" }, { openedAt: "2026-12-07T11:00:00Z" },
                { at: "2026-12-07T12:00:00Z" }, { session: "s-b" }]
                .map(more => saying(more) === named),
            [false, false, false, false, false, false, false, false, false, false, false, true,
                true, true, true]);
        expect("a session's ask shown as a look is named by its ask alone",
            Asks.lookNamed({ id: "want:A:approval", title: "Approve" }),
            "look:want:A:approval");
        const notice = { id: 4, at: 100, raisedAt: 100, body: "Plug in." };
        expect("a notice raised again is named anew, one said again in place the same",
            [Asks.noticeNamed(Object.assign({}, notice, { raisedAt: 200 })),
                Asks.noticeNamed(Object.assign({}, notice, { body: "Plugged." }))]
                .map(now => now === Asks.noticeNamed(notice))
                .concat([Asks.unstamped(Asks.noticeNamed(notice))]),
            [false, true, "notice:4"]);
        // The stamp is made once a thing, its words asked for no more
        // while whoever holds it gives the same record.
        let worded = 0;
        const words = thing => {
            worded += 1;
            return thing.title;
        };
        const [thing, copy] = [{ title: "Sign In" }, { title: "Sign In" }];
        const stamped = [Asks.named("item:q:1", thing, words),
            Asks.named("item:q:1", thing, words),
            Asks.named("item:q:1", copy, words),
            Asks.named("item:q:1", thing, words),
            Asks.named("item:q:1", copy, words),
            Asks.named("item:q:1", { title: "Sign In Again" }, words)];
        expect("a thing's stamp is made once a record, two records of it named turn about "
            + "each made once, and is the same for the same words",
            [worded, stamped[0] === stamped[1], stamped[0] === stamped[2],
                stamped[0] === stamped[4], stamped[0] === stamped[5]],
            [3, true, true, true, false]);
        // What was there as he took a row out: the thing saying what it
        // did, or any saying of it where its name was kept unstamped.
        const [was, anew] = [named, saying({ title: "Read A Again" })];
        const there = Asks.thereIn([was, "look:b", "want:A:question:1"]);
        expect("a thing is there by what it says, one kept unstamped whatever it says",
            [there(was), there(anew), there(Asks.lookNamed({ id: "b", title: "B" })),
                there("look:b"), there("look:c"), there("want:A:question:1")],
            [true, false, true, true, false, true]);
        // Said anew and cleared again, a thing is kept once, by its new
        // name; a link asks for it whatever it says.
        const toLook = "on:waitingOnYou:kind:look";
        const first = Gone.heldTaken({}, toLook, [was, "look:b"]);
        const second = Gone.heldTaken(first, toLook, [anew, "look:b"]);
        expect("a thing said anew and taken out again takes the place of what was kept "
            + "of it, and a link puts it back whatever it says",
            [Gone.heldThen(second, toLook), Gone.heldThen(Gone.heldBack(second, toLook,
                "look:a"), toLook), Gone.heldOut(first, toLook, [anew, "look:b"]),
                Gone.heldOut(second, toLook, [anew, was])],
            [["look:b", anew], ["look:b"], ["look:b"], [anew]]);
        expect("and u after that d gives back what was kept before it",
            Gone.heldUntaken(second, toLook, first[toLook], second[toLook]), first);
        // A whole read gives each name kept unstamped the stamp its thing
        // is listed with, ending nothing; from then a change to it is one.
        // A name kept with another stamp than its thing has now is kept
        // while its thing is listed, and ends as any once it isn't.
        const old = Gone.heldTaken({}, toLook, ["look:a", "look:b", "look:want:A:approval"]);
        const listing = { "look:": [anew, "look:want:A:approval"] };
        const read = Gone.heldEnded(old, listing, {}, 1000);
        const reread = Gone.heldEnded(read.gone, listing, read.absent, 2000);
        const turned = Gone.heldEnded(first, listing, {}, 1000);
        const ended = Gone.heldEnded(first, { "look:": [] }, { [was]: 0, "look:b": 0 }, 30_000);
        expect("a whole read stamps the names kept unstamped as their things are listed, "
            + "once; a name of another stamp stands while its thing is listed",
            [Gone.heldThen(read.gone, toLook), read.absent, reread.gone === read.gone,
                Gone.heldOut(read.gone, toLook, [was]), turned.gone === first, turned.absent,
                toLook in ended.gone],
            [[anew, "look:b", "look:want:A:approval"], { "look:b": 1000 }, true, [], true,
                { "look:b": 1000 }, false]);
    }

    // A session its node says stands not presenting is listed where its
    // record's own weight says something hangs on it, and only there: a
    // session others wait on, or one whose quest is the one being driven,
    // as mycelium's node counts them (its record/stuck.rs, `bears`). The
    // record is another program's writing, so a word out of shape lists
    // nothing. It's named by its session and since when, so one that
    // presents and stands again is another, which one he put off is back by.
    function standsHold(expect) {
        const stuck = more => Object.assign({ by: "node", why: "not-presenting",
            of: "the hold 7a0c68f0 has run a program 45 s with nothing presenting",
            since: 1797419765907,
            weight: { started: 2, orchestrates: 0, first: ["hw2l3m", "NMKI2S"] } }, more);
        const session = (address, title, said) => Object.assign({ address, title },
            said === undefined ? {} : { stuck: said });
        const listed = sessions => NotPresenting.stood(sessions)
            .map(one => [one.address, one.blocks, one.driving]);
        expect("one standing not presenting that others wait on is listed, counted as its "
            + "record's weight counts them",
            NotPresenting.stood([session("veaswg", "The Lead", stuck({}))]),
            [{ since: 1797419765907, blocks: 2, driving: false, first: ["HW2L3M", "NMKI2S"],
                of: "the hold 7a0c68f0 has run a program 45 s with nothing presenting",
                address: "VEASWG", title: "The Lead", key: "on:waiting:stands:VEASWG" }]);
        expect("those it started and those it orchestrates both wait on it, and a driven "
            + "quest counts with nobody waiting",
            listed([session("A1", "", stuck({ weight: { started: 1, orchestrates: 3 } })),
                session("B2", "", stuck({ weight: { started: 0, orchestrates: 0,
                    quest: "driving" } }))]),
            [["A1", 4, false], ["B2", 0, true]]);
        expect("one nothing hangs on, one stuck another way, one whose word weighs nothing "
            + "or says no moment, one saying none and one with no address are not listed",
            listed([session("C3", "", stuck({ weight: { started: 0, orchestrates: 0,
                quest: "steady" } })),
                session("D4", "", stuck({ why: "gone" })),
                session("E5", "", stuck({ weight: undefined })),
                session("F6", "", stuck({ weight: "2" })),
                session("G7", "", stuck({ since: "11:16" })),
                session("H8", "", stuck({ weight: { started: "2", orchestrates: -1 } })),
                session("I9", ""), session("no address", "", stuck({})),
                { title: "", stuck: stuck({}) }]), []);
        const early = stuck({ since: 1000 });
        expect("the one that has stood longest leads, one listed twice is listed once, and "
            + "one with no title goes by its address",
            NotPresenting.stood([session("late", "Late", stuck({})),
                session("early", "", early), session("LATE", "Late Again", stuck({}))])
                .map(one => [one.address, one.title]),
            [["EARLY", "EARLY"], ["LATE", "Late"]]);
        const [one] = NotPresenting.stood([session("veaswg", "The Lead", stuck({}))]);
        const [again] = NotPresenting.stood([session("veaswg", "The Lead",
            stuck({ since: 1797419999000 }))]);
        expect("it's named by its session and since when, so one standing anew is another",
            [NotPresenting.named(one), NotPresenting.named(again)],
            ["stands:VEASWG:1797419765907", "stands:VEASWG:1797419999000"]);
        const out = Gone.taken({}, NotPresenting.kept(one));
        expect("put off, it stays out while it has stood since the same moment, and is "
            + "back once it stands anew",
            [Gone.isGone(out, NotPresenting.kept(one)),
                Gone.isGone(out, NotPresenting.kept(again)),
                Gone.isGone({}, NotPresenting.kept(one))],
            [true, false, false]);
        expect("a list that says the same is said the same, and one whose title or weight "
            + "moved isn't",
            [NotPresenting.said([one]) === NotPresenting.said(NotPresenting.stood(
                [session("VEASWG", "The Lead", stuck({}))])),
                NotPresenting.said([one]) === NotPresenting.said(NotPresenting.stood(
                    [session("VEASWG", "The Lead, Renamed", stuck({}))])),
                NotPresenting.said([one]) === NotPresenting.said([again])],
            [true, false, false]);
        const words = { name: "Find Out Why It Isn't Answering",
            said: { atHome: "{name} isn't answering", session: "{count} session",
                sessions: "{count} sessions" },
            tells: { why: "Why.", go: "Go.", clears: "Clears." } };
        expect("as a thing to do it says what he's to do, whose it is where it stands "
            + "alone, why, what to press, how many it holds up and its session's address",
            NotPresenting.toDo(one, words),
            { title: "Find Out Why It Isn't Answering", atHome: "The Lead isn't answering",
                why: "Why.", steps: ["Go.", "Clears."], holds: "2 sessions", from: "VEASWG" });
        const [alone] = NotPresenting.stood([session("B2", "Driven", stuck({ weight: {
            started: 0, orchestrates: 0, quest: "driving" } }))]);
        const [single] = NotPresenting.stood([session("A1", "One", stuck({ weight: {
            started: 1, orchestrates: 0 } }))]);
        expect("one nobody waits on says no count, and one session is said as one",
            [NotPresenting.toDo(alone, words).holds, NotPresenting.toDo(single, words).holds],
            [undefined, "1 session"]);
    }

    // What s does on a row of For You (ForYouLater.js): which act saves
    // it, what the foot says where it saves nothing, in that row's own
    // words, what it says once some were saved or brought back, and how
    // an entry kept for later says so at its side (O3RDTN's design,
    // 2026-12-18).
    function laterHolds(expect) {
        const ran = [];
        const run = name => () => ran.push(name);
        const save = { name: "Save It for Later", command: "snooze", run: run("save") };
        const back = { name: "Bring It Back", command: "snooze", saves: "back",
            back: true, tells: "back in Needs You", run: run("back") };
        const go = { name: "Go To", command: "buffer", run: run("go") };
        const named = { saves: () => ({ name: "By Name", run: run("named") }) };
        expect("s does the row's snooze, the row itself where it is one, or what it says saves "
            + "it, and nothing where it has none or one with nothing to run",
            [Later.saveOf({}, [go, save]), Later.saveOf(save, []), Later.saveOf(named, [save]).name,
                Later.saveOf({}, [go]), Later.saveOf({}, [{ command: "snooze" }])],
            [save, save, "By Name", null, null]);
        expect("the foot says a save's own word for s, else its verb",
            [Later.savesSaid(save, "later"), Later.savesSaid(back, "bring")],
            ["later", "back"]);
        const rows = [{ at: 0, row: {} }, { at: 1, row: save }, { at: 2, row: named }];
        expect("over rows taken, each one's save with its place, rows with none left out",
            Later.savesIn(rows, () => [go]).map(one => [one.at, one.action.name]),
            [[1, "Save It for Later"], [2, "By Name"]]);
        const forYou = { key: "on:waitingOnYou", verb: "more" };
        const menu = { key: "on:waitingOnYou:menu:later", verb: "more" };
        const history = { key: "on:waiting:history", verb: "more" };
        const holder = { key: "on:waitingOnYou:kind:look", verb: "more", nested: true,
            forYou: { kind: "look" } };
        const entry = { key: "on:waiting:item:Sign In", verb: "more", forYou: { kind: "todo" } };
        const words = { noSave: "nothing to save for later", unsaved: {
            menu: "not a menu", kept: "done with", act: "from its own line",
            owner: "waits for {waits}", when: "not ready: {waits}",
            unready: "not ready yet" } };
        const saves = row => row === entry;
        const says = (trail, taken) => Later.said(trail, taken, saves, words);
        expect("s on a menu, a row holding entries, a History entry and an act's row each says "
            + "why it saves nothing there, and For You's own row is a menu too",
            [says([forYou], [menu]), says([forYou, menu], [holder]),
                says([forYou, history], [{ key: "on:waiting:done:x" }]),
                says([forYou, menu, entry], [go]), says([], [forYou])],
            ["not a menu", "not a menu", "done with", "from its own line", "not a menu"]);
        expect("an entry its owner keeps says what it waits for, in its owner's words, by a "
            + "sign, or neither",
            [says([forYou, menu], [{ unsaved: "owner", waits: "the dock" }]),
                says([forYou, menu], [{ unsaved: "when", waits: "once the dock is seen" }]),
                says([forYou, menu], [{ unsaved: "unready" }])],
            ["waits for the dock", "not ready: once the dock is seen", "not ready yet"]);
        expect("several rows taken, a row met with no step into For You and an act of an "
            + "entry that saves nothing say only that nothing was saved",
            [says([forYou], [menu, history]), says([], [menu]),
                says([forYou, menu, holder], [go])],
            ["nothing to save for later", "nothing to save for later",
                "nothing to save for later"]);
        expect("what an owner's words for a wait hold is said as they are",
            says([forYou, menu], [{ unsaved: "owner", waits: "$& and {waits}" }]),
            "waits for $& and {waits}");
        const done = { saved: "{count} saved", savedOne: "saved", backMany: "{count} back",
            savedSome: "{count} saved, {passed} not" };
        expect("once saved the foot says one act's own line, else how many, how many were "
            + "passed over where any was, and brought back where every one was",
            [Later.doneSaid([save], 0, done), Later.doneSaid([back], 0, done),
                Later.doneSaid([save, save, save], 0, done), Later.doneSaid([save, back], 1, done),
                Later.doneSaid([back, back], 0, done), Later.doneSaid([back], 2, done)],
            ["saved", "back in Needs You", "3 saved", "2 saved, 1 not", "2 back",
                "1 saved, 2 not"]);
        expect("u says a bring-back's own word for being taken back, alone",
            [Later.undoneSaid([{ undone: "back in Later" }]), Later.undoneSaid([{}]),
                Later.undoneSaid([{ undone: "back in Later" }, { undone: "back in Later" }])],
            ["back in Later", "", ""]);
        const sides = { laterYours: "later \u00b7 by you",
            laterYoursAt: "later \u00b7 by you {when}",
            laterWaits: "later \u00b7 waits for {waits}", laterWhen: "later \u00b7 {when}",
            laterUnready: "later \u00b7 not ready yet" };
        const say = { day: at => at < 1000 ? "Tuesday" : "", time: () => "14:02" };
        const side = kept => Later.side(kept, 5000, say, sides);
        expect("one kept for later says by whom at its side: by him with its time today, its "
            + "day before, or neither; by its owner what it waits for, a sign, or neither",
            [side({ by: "you", at: 2000 }), side({ by: "you", at: 500 }),
                side({ by: "you", at: 0 }),
                side({ by: "owner", waits: "the dock", when: "" }),
                side({ by: "owner", waits: "", when: "once it is seen" }),
                side({ by: "owner", waits: "", when: "" })],
            ["later \u00b7 by you 14:02", "later \u00b7 by you Tuesday", "later \u00b7 by you",
                "later \u00b7 waits for the dock", "later \u00b7 once it is seen",
                "later \u00b7 not ready yet"]);
        expect("and which refusal its owner's keeping gives",
            [Later.ownersRefusal({ waits: "the dock" }), Later.ownersRefusal({ when: "seen" }),
                Later.ownersRefusal({})], ["owner", "when", "unready"]);
        // What he saved by its name is kept by name and when, the last
        // saved last, and read back from its file, anything else none.
        const two = Later.kept(Later.kept({}, "look:a", 1), "look:b", 2);
        expect("saved by name with when, one saved again moved last, and one taken back gone",
            [two, Object.keys(Later.kept(two, "look:a", 3)), Later.without(two, "look:a"),
                Later.without(two, "look:c") === two],
            [{ "look:a": 1, "look:b": 2 }, ["look:b", "look:a"], { "look:b": 2 }, false]);
        expect("its file is read back as kept, and one that is no such record as none",
            [Later.read(JSON.stringify(two)), Later.read("[1]"), Later.read("no"),
                Later.read('{"look:a":"soon","look:b":2}')],
            [two, {}, {}, { "look:b": 2 }]);
        let many = {};
        for (let at = 0; at < 501; at += 1)
            many = Later.kept(many, `look:${at}`, at);
        expect("at most five hundred are remembered, the newest",
            [Object.keys(many).length, many["look:0"], many["look:500"]], [500, undefined, 500]);
    }

    // What d says on a row of For You (ForYouClears.js): where it clears
    // nothing, why, in that row's own words, and once it cleared, that it
    // did and how u brings it back (O3RDTN's design, 2026-12-18).
    function clearsHold(expect) {
        const forYou = { key: "on:waitingOnYou", verb: "more" };
        const menu = { key: "on:waitingOnYou:menu:needs", verb: "more" };
        const history = { key: "on:waiting:history", verb: "more" };
        const entry = { key: "on:waiting:item:Sign In", verb: "more", forYou: { kind: "todo" } };
        const words = { nothing: "nothing to end", unended: { menu: "not a menu",
            kept: "History keeps this", act: "from its own line", saved: "kept for later",
            unclearedSave: "no way to clear this \u00b7 ss saves it",
            unclearedOpen: "no way to clear this \u00b7 open",
            question: "a clear can't close it \u00b7 \u21b5 {verb} \u00b7 ss saves it" } };
        const says = (trail, taken) => Clears.said(trail, taken, row => row === entry, words);
        expect("d on a menu, a History entry and an act's row each says why it clears nothing",
            [says([forYou], [menu]), says([forYou, history], [{ key: "on:waiting:done:x" }]),
                says([forYou, menu, entry], [{ key: "verb:go" }])],
            ["not a menu", "History keeps this", "from its own line"]);
        // The foot at rest tells a menu from an entry as these refusals do, by Return's
        // word: "in" on a menu of For You's, its own row or one inside it, where an
        // entry's Return opens it. A holder met outside For You is none of its menus.
        expect("a menu of For You's is its own row or a holder inside it, never an entry "
            + "there nor a holder met outside it",
            [Clears.menuWithin([], forYou), Clears.menuWithin([forYou], menu),
                Clears.menuWithin([forYou], history), Clears.menuWithin([forYou, menu], entry),
                Clears.menuWithin([], menu),
                Clears.menuWithin([{ key: "now" }], { key: "on:desktop", verb: "more" })],
            [true, true, true, false, false, false]);
        expect("a to-do the to-do daemon gives no way to clear says so, ending on what he can "
            + "press, and an ask he saved that it is kept",
            [says([forYou, menu], [{ unended: "unclearedSave" }]),
                says([forYou, menu], [{ unended: "unclearedOpen" }]),
                says([forYou, menu], [{ unended: "saved" }])],
            ["no way to clear this \u00b7 ss saves it", "no way to clear this \u00b7 open",
                "kept for later"]);
        expect("no row says it waits on its owner or that only Return clears it",
            [says([forYou, menu], [{ unended: "owner", waits: "the dock" }]),
                says([forYou, menu], [{ unended: "returned" }])],
            ["nothing to end", "nothing to end"]);
        // What dd clears of what a session asks him, and which refusal it
        // gives where it clears none (DM2UB0's terms, 2026-12-18).
        expect("dd clears a session's question or blocked run served with no answers and a "
            + "look that only shows; one served with answers, one a panel in its window "
            + "holds and one this machine only hears of each give their own refusal",
            [{ kind: "question" }, { kind: "blocked" }, { kind: "approval", shows: true },
                { kind: "question", answers: true }, { kind: "approval" }, { kind: "secret" },
                { kind: "question", far: true },
                { kind: "approval", far: true, answers: true },
                { kind: "question", panel: true }].map(Clears.askRefusal),
            ["", "", "", "question", "guard", "guard", "stub", "stub", "guard"]);
        // A question is a panel's while its session is mid-run and it
        // began in that run, or the run says no beginning; one that
        // stood before the run is a reply's, and so is any once the
        // run is over. No other kind is weighed so.
        const ran = { busy: true, since: "2026-12-18T10:00:00Z" };
        expect("a question asked in the run its session is on is held by a panel; one that "
            + "stood before that run, or whose session runs nothing, is not, nor a block",
            [Clears.heldByPanel(ran, "question", "2026-12-18T10:00:05Z"),
                Clears.heldByPanel(ran, "question", "2026-12-18T10:00:00Z"),
                Clears.heldByPanel({ busy: true }, "question", "2026-12-18T10:00:05Z"),
                Clears.heldByPanel(ran, "question", undefined),
                Clears.heldByPanel(ran, "question", "2026-12-18T09:59:59Z"),
                Clears.heldByPanel({ busy: false, since: ran.since }, "question",
                    "2026-12-18T10:00:05Z"),
                Clears.heldByPanel(undefined, "question", "2026-12-18T10:00:05Z"),
                Clears.heldByPanel(ran, "blocked", "2026-12-18T10:00:05Z")],
            [true, true, true, true, false, false, false, false]);
        expect("a refusal that names the way on says the word its row's Return goes by, and "
            + "names no Return where its row has none",
            [says([forYou, menu], [{ unended: "question", unendedVerb: "go to" }]),
                says([forYou, menu], [{ unended: "question", unendedVerb: "in" }]),
                says([forYou, menu], [{ unended: "question", unendedVerb: "" }]),
                says([forYou, menu], [{ unended: "question" }])],
            ["a clear can't close it \u00b7 \u21b5 go to \u00b7 ss saves it",
                "a clear can't close it \u00b7 \u21b5 in \u00b7 ss saves it",
                "a clear can't close it \u00b7 ss saves it",
                "a clear can't close it \u00b7 ss saves it"]);
        const done = { cleared: "{count} cleared", clearedOne: "cleared",
            clearedSome: "{count} cleared, {passed} not" };
        const clear = { cleared: true };
        const told = { cleared: true, tells: "cleared, its session told" };
        expect("once cleared the foot says one clear's own line, else that it cleared, how "
            + "many, and how many rows were passed over where any was",
            [Clears.doneSaid([clear], 0, done), Clears.doneSaid([told], 0, done),
                Clears.doneSaid([clear, told, clear], 0, done),
                Clears.doneSaid([clear, told], 1, done)],
            ["cleared", "cleared, its session told", "3 cleared", "2 cleared, 1 not"]);
        expect("an ending that is no clear is the launcher's to say",
            [Clears.doneSaid([clear, { tells: "saved" }], 0, done), Clears.doneSaid([{}], 0, done)],
            [null, null]);
    }

    function run() {
        const failures = [];
        const expect = (what, got, wanted) => {
            if (JSON.stringify(got) !== JSON.stringify(wanted))
                failures.push(`${what}: ${JSON.stringify(got)}, not ${JSON.stringify(wanted)}`);
        };
        const hour = 3600 * 1000;
        const now = Date.parse("2026-11-08T14:00:00Z");
        // Each part's points, by its id, as the weight's parts say them.
        const points = weighed => {
            const by = {};
            for (const part of weighed.parts)
                by[part.id] = part.points;
            return by;
        };
        const part = (thing, id) => points(ForYou.weigh(thing, now))[id];

        // Blocking: a session wanting Joel blocks one, itself, and each
        // more it blocks adds less than the first.
        expect("blocking one session", part({ kind: "todo", blocks: 1 }, "blocks"), 40);
        expect("blocking three sessions", part({ kind: "todo", blocks: 3 }, "blocks"), 70);
        expect("blocking none", part({ kind: "todo", blocks: 0 }, "blocks"), 0);

        // Due: past its deadline, within the hour, within the day, or later.
        const due = at => part({ kind: "todo", due: at }, "due");
        expect("past its deadline", due(now - 60 * 1000), 40);
        expect("due within the hour", due(now + 30 * 60 * 1000), 30);
        expect("due within the day", due(now + 5 * hour), 10);
        expect("due in three days", due(now + 72 * hour), 0);
        expect("due as an ISO time", due("2026-11-08T14:30:00Z"), 30);
        expect("no deadline", due(null), 0);

        // Waited: rising slowly with the hours, never past 20.
        const waited = hours => part({ kind: "look", since: now - hours * hour }, "waited");
        expect("waited no time", waited(0), 0);
        expect("waited an hour", waited(1), 5);
        expect("waited seven hours", waited(7), 15);
        expect("waited a thousand hours, capped", waited(1000), 20);
        expect("no time it began", part({ kind: "look" }, "waited"), 0);

        // Ready, and its kind.
        expect("ready now", part({ kind: "todo", ready: true }, "ready"), 20);
        expect("not ready", part({ kind: "todo", ready: false }, "ready"), 0);
        expect("a thing to do", part({ kind: "todo" }, "kind"), 10);
        expect("a thing to look at", part({ kind: "look" }, "kind"), 5);

        // The parts in their order, and the weight their whole sum.
        const item = { kind: "todo", blocks: 2, ready: true, due: now + 30 * 60 * 1000,
            since: now - hour };
        expect("each part in its order", ForYou.weigh(item, now).parts.map(one => one.id),
            ["blocks", "due", "ready", "kind", "waited"]);
        expect("an item's weight", ForYou.weigh(item, now).weight, 55 + 30 + 20 + 10 + 5);
        expect("a session's weight", ForYou.weigh({ kind: "todo", blocks: 1, since: now },
            now).weight, 50);
        expect("a look's weight", ForYou.weigh({ kind: "look", since: now - 7 * hour },
            now).weight, 20);

        // The heaviest first, those alike in the order they came.
        expect("heaviest first, ties as they came", ForYou.ordered([
            { name: "a", weight: 15 }, { name: "b", weight: 50 },
            { name: "c", weight: 15 }, { name: "d", weight: 50 }, { name: "e", weight: 70 }
        ]).map(one => one.name), ["e", "b", "d", "a", "c"]);

        // The bands: a to-do needs Joel now, and a look or a thing to try
        // only while it blocks a session; one of those only due within the
        // day, or overdue, is his to read today with nobody stuck, so it
        // stands apart and what needs him means one thing (VV0WMB,
        // 2026-12-15); the rest are of interest, one run whichever kind
        // each is, since no row holds a kind's any more (O3RDTN's design,
        // ruled by VV0WMB, 2026-12-18). A band is a menu's: `all` Needs
        // You's, `due` Important's and `interest` Might Interest You's.
        const band = (kind, thing) => {
            const bands = ForYou.banded([{ kind, thing, name: "it" }], now);
            return Object.keys(bands).filter(key => bands[key].length > 0);
        };
        expect("a to-do needs him now", band("do", { kind: "todo" }), ["all"]);
        expect("a look that blocks a session is lifted", band("look",
            { kind: "look", blocks: 1 }), ["all"]);
        expect("a look due within the day is his to read today, and needs him no more for it",
            band("look", { kind: "look", due: now + 5 * hour }), ["due"]);
        expect("a look overdue is too", band("look", { kind: "look", due: now - hour }),
            ["due"]);
        expect("a thing to try due within the day is too", band("try",
            { kind: "look", due: now + 5 * hour }), ["due"]);
        expect("one that blocks a session needs him now, due or not", band("look",
            { kind: "look", blocks: 1, due: now - hour }), ["all"]);
        expect("a to-do due within the day needs him now, as any to-do", band("do",
            { kind: "todo", due: now + 5 * hour }), ["all"]);
        expect("a look that doesn't is of interest", band("look",
            { kind: "look", since: now - 7 * hour }), ["interest"]);
        expect("a look due in three days is of interest", band("look",
            { kind: "look", due: now + 72 * hour }), ["interest"]);
        expect("a thing to try that blocks is lifted", band("try",
            { kind: "look", blocks: 2 }), ["all"]);
        expect("a thing to try that doesn't is of interest", band("try",
            { kind: "look", since: now - hour }), ["interest"]);
        expect("a kind that is none of interest needs him now", band("notice",
            { kind: "look" }), ["all"]);
        // What agents ask stands among what needs him now by its weight,
        // however few ask: no row gathers it (O3RDTN's design, 2026-12-18),
        // and whose each is, is ForYouCells.js's flat to lay out.
        const asks = (...others) => ForYou.banded([
            { kind: "agent", thing: { kind: "todo", blocks: 1, since: now - hour }, name: "a" },
            { kind: "agent", thing: { kind: "todo", blocks: 1, since: now - 9 * hour,
                due: now - hour }, name: "c" }
        ].concat(others), now);
        expect("two asks need him now, even overdue, heaviest first, and nothing else holds them",
            [band("agent", { kind: "todo", blocks: 1 }), asks().all.map(one => one.name),
                Object.keys(asks()).sort()],
            [["all"], ["c", "a"], ["all", "due", "interest"]]);
        // Each stands where it weighs among what needs him now, so a to-do
        // blocking more still leads, as Reopen Them All does after a boot,
        // and a lighter one follows.
        expect("each where it weighs", asks(
            { kind: "do", thing: { kind: "todo", blocks: 9 }, name: "reopen" },
            { kind: "do", thing: { kind: "todo" }, name: "b" }).all.map(one => one.name),
            ["reopen", "c", "a", "b"]);
        // A look that asks nothing is never lifted, since it asks nothing
        // of him however long it's been (VKCF3Z, 2026-11-12).
        expect("a look that asks nothing is of interest", band("read",
            { kind: "look", since: now - hour }), ["interest"]);
        expect("and is never lifted", band("read", { kind: "look", blocks: 1,
            due: now - hour }), ["interest"]);
        // Inside each, the heaviest first, those alike the oldest first,
        // then as they came, and each item keeps what its caller gave it.
        const looked = ForYou.banded([
            { kind: "look", thing: { kind: "look", since: now - hour }, name: "a" },
            { kind: "look", thing: { kind: "look", since: now - 1000 * hour }, name: "b" },
            { kind: "look", thing: { kind: "look", since: now - 1001 * hour }, name: "c" },
            { kind: "look", thing: { kind: "look" }, name: "d" },
            { kind: "look", thing: { kind: "look", since: now - hour }, name: "e" },
            { kind: "do", thing: { kind: "todo" }, name: "f" }
        ], now);
        expect("a band heaviest first, ties the oldest first", looked.interest.map(one =>
            one.name), ["c", "b", "a", "e", "d"]);
        expect("each given its weight", looked.interest.map(one => one.weight),
            [25, 25, 10, 10, 5]);
        expect("the rest in their own band", [looked.all.map(one => one.name),
            looked.due.length], [["f"], 0]);
        expect("no items, every band empty", ForYou.banded(undefined, now),
            { all: [], due: [], interest: [] });
        // What Might Interest You holds, one run (O3RDTN's design, ruled by
        // VV0WMB, 2026-12-18): what was left to look at, to try and to read
        // together, the heaviest first and those alike the oldest first,
        // whichever of the three each is, and nothing lifted among them.
        const mixed = ForYou.banded([
            { kind: "try", thing: { kind: "look", since: now - hour }, name: "tried" },
            { kind: "look", thing: { kind: "look", since: now - 1000 * hour }, name: "old" },
            { kind: "read", thing: { kind: "look", since: now - 1001 * hour }, name: "oldest" },
            { kind: "look", thing: { kind: "look" }, name: "undated" },
            { kind: "read", thing: { kind: "look", since: now - hour }, name: "read" },
            { kind: "look", thing: { kind: "look", blocks: 1 }, name: "lifted" },
            { kind: "try", thing: { kind: "look", due: now + hour }, name: "due" },
            { kind: "do", thing: { kind: "todo" }, name: "to do" }
        ], now);
        expect("what was left to look at, to try and to read, one run, heaviest first",
            mixed.interest.map(one => one.name),
            ["oldest", "old", "tried", "read", "undated"]);
        expect("each with its weight, as its kind gives it",
            mixed.interest.map(one => one.weight), [25, 25, 10, 10, 5]);
        expect("none of it in two menus", [mixed.all.map(one => one.name),
            mixed.due.map(one => one.name)], [["lifted", "to do"], ["due"]]);
        expect("nothing left to see, nothing of interest", ForYou.banded([], now).interest, []);
        // What needs him now and what agents ask, whoever is behind each, in
        // one order for For You to lay out by whose it is (ForYouCells.js).
        expect("what needs him now and what agents ask, together, heaviest first",
            asks({ kind: "do", thing: { kind: "todo" }, name: "b" }).all.map(one => one.name),
            ["c", "a", "b"]);
        // The next moment time alone lifts a row into what needs him now, as
        // its due comes within the day, so For You bands again then: banded
        // only as its items changed, a look due tomorrow stayed among what
        // might interest him past the hour it was due within the day
        // (2026-11-14).
        const lifting = (kind, thing) => ({ kind, thing, name: "it" });
        const dueIn = hours => lifting("look", { kind: "look", due: now + hours * hour });
        expect("a look due in three days lifts a day before", ForYou.liftsAt([dueIn(72)], now),
            now + 48 * hour);
        const bandAt = (item, at) => {
            const bands = ForYou.banded([item], at);
            return Object.keys(bands).filter(key => bands[key].length > 0);
        };
        expect("banded a moment before, it still waits", bandAt(dueIn(72), now + 48 * hour - 1),
            ["interest"]);
        expect("banded then, it is his to read today", bandAt(dueIn(72), now + 48 * hour),
            ["due"]);
        expect("the soonest of several", ForYou.liftsAt([dueIn(72), lifting("try",
            { kind: "look", due: now + 30 * hour })], now), now + 6 * hour);
        expect("its due given as a time", ForYou.liftsAt([lifting("look", { kind: "look",
            due: new Date(now + 72 * hour).toISOString() })], now), now + 48 * hour);
        expect("one due within the day is lifted already", ForYou.liftsAt([dueIn(5)], now),
            null);
        expect("nothing due lifts nothing", ForYou.liftsAt([lifting("look",
            { kind: "look", since: now - hour })], now), null);
        expect("a to-do needs him now already", ForYou.liftsAt([lifting("do",
            { kind: "todo", due: now + 72 * hour })], now), null);
        expect("a look that asks nothing never lifts", ForYou.liftsAt([lifting("read",
            { kind: "look", due: now + 72 * hour })], now), null);
        expect("one that blocks a session is lifted already", ForYou.liftsAt([lifting("look",
            { kind: "look", blocks: 1, due: now + 72 * hour })], now), null);
        expect("no items, no lift", ForYou.liftsAt(undefined, now), null);
        // Each thing's times are read once in banding it, whatever its sort
        // weighs: read in the comparator, each ISO time was parsed again
        // for every pair, seconds of each opening on the laptop.
        const reads = { due: 0, since: 0 };
        const counted = at => {
            const thing = { kind: "look" };
            Object.defineProperty(thing, "since", { get: () => {
                reads.since += 1;
                return new Date(now - (at % 7) * hour).toISOString();
            } });
            Object.defineProperty(thing, "due", { get: () => {
                reads.due += 1;
                return null;
            } });
            return { kind: "look", thing, name: `${at}` };
        };
        const many = ForYou.banded(Array.from({ length: 50 }, (_, at) => counted(at)), now);
        expect("fifty things' times read once each", [reads.since, reads.due], [50, 50]);
        expect("read once, still the oldest first", many.interest.slice(0, 3).map(one =>
            one.name), ["6", "13", "20"]);

        // A look blocks the session that left it while that session wants
        // Joel, named by its session or its address, as the session's own
        // address, its presence's session or an address it answers to.
        const left = { session: "S1", address: "", since: now - hour };
        const wanting = presence => [{ address: "A9", presence: presence }];
        const lookBand = (one, sessions) => band("look", ForYou.lookThing(one, sessions));
        expect("a look whose session wants Joel is lifted",
            lookBand(left, wanting({ session: "S1" })), ["all"]);
        expect("as is one naming its session by an address it answers to",
            lookBand({ session: "", address: "A2" }, wanting({ addresses: ["A2"] })), ["all"]);
        expect("or by the session's own address",
            lookBand({ address: "A9" }, wanting({})), ["all"]);
        expect("a look whose session doesn't want Joel is of interest",
            lookBand(left, wanting({ session: "S2", addresses: ["A2"] })), ["interest"]);
        expect("as is one with no session named", lookBand({ session: "" },
            wanting({ session: "" })), ["interest"]);
        expect("its thing counts each session it blocks, and keeps its times",
            ForYou.lookThing({ session: "S1", due: now + hour, since: now - hour },
                wanting({ session: "S1" }).concat(wanting({ session: "S1" }))),
            { kind: "look", blocks: 2, due: now + hour, since: now - hour });

        // What blocks a session: one whose want is an action its quest or
        // its file's address holds.
        const sessions = [
            { presence: { wants: { kind: "action" }, owns: ["QEST-1"], addresses: ["AAA"] } },
            { presence: { wants: { kind: "action" }, owns: [], addresses: ["BBB"] } },
            { presence: { wants: { kind: "question" }, owns: ["QEST-1"], addresses: ["CCC"] } },
            { presence: { wants: { kind: "action" }, owns: ["QEST-2"], addresses: ["DDD"] } }
        ];
        expect("the sessions an item blocks",
            ForYou.blocked({ quest: "QEST-1", from: "BBB" }, sessions), 2);
        expect("an item blocking none", ForYou.blocked({ quest: "QEST-9", from: "ZZZ" },
            sessions), 0);

        // The words the side and the weight are said in, as words.json
        // keeps them, and the clock read in UTC so the case holds anywhere.
        const say = {
            blocks: "blocks {count} session",
            blocksMany: "blocks {count} sessions",
            due: "due {time}",
            overdue: "overdue since {time}",
            waitedFor: "waiting {span}",
            spanMinutes: "{count} min",
            spanHours: "{count} h",
            spanDays: "{count} d",
            todo: "to do",
            look: "to look at",
            history: "{how} {time}",
            opened: "opened",
            cleared: "cleared",
            resolved: "resolved",
            quiet: "went quiet",
            expired: "expired",
            clock: at => new Date(at).toISOString().slice(11, 16),
            ago: at => `${Math.round((now - at) / 60000)} min ago`,
            day: at => (now - at >= 24 * hour ? "yesterday" : "")
        };
        const reason = thing => ForYou.reason(thing, now, say);
        expect("blocking beats due", reason({ blocks: 2, due: now + hour, since: now - hour }),
            "blocks 2 sessions");
        expect("blocking one", reason({ blocks: 1 }), "blocks 1 session");
        expect("due beats when", reason({ due: now + hour, since: now - hour }), "due 15:00");
        expect("overdue", reason({ due: now - hour, since: now - 2 * hour }),
            "overdue since 13:00");
        expect("when, with nothing stronger", reason({ since: now - 12 * 60 * 1000 }),
            "12 min ago");
        expect("and before today its day, never a count of days",
            reason({ since: now - 30 * hour }), "yesterday");
        expect("nothing to say", reason({}), "");

        // The weight in words: the total, then each part that counts.
        expect("the weight said", ForYou.weightSaid(item, now, say),
            "120 \u00b7 blocks 2 sessions \u00b7 due 14:30 \u00b7 waiting 1 h");
        expect("a look's weight said, its kind left to its eyebrow", ForYou.weightSaid({
            kind: "look", since: now - 12 * 60 * 1000 }, now, say), "6 \u00b7 waiting 12 min");

        // The looks folder's files, each read whole or left out.
        const lookOf = fields => JSON.stringify(Object.assign({
            v: 1, id: "L1", at: "2026-11-08T10:00:00Z", session: "S1", kind: "pr",
            target: "https://github.com/o/r/pull/1", title: "Review the change",
            why: "it touches the launcher", state: "waiting"
        }, fields));
        const files = [
            { file: "a.json", text: lookOf({ id: "A", at: "2026-11-08T10:00:00Z" }) },
            { file: "bad.json", text: "{ not json" },
            { file: "b.json", text: lookOf({ id: "B", at: "2026-11-08T09:00:00Z" }) },
            { file: "v2.json", text: lookOf({ id: "V2", v: 2 }) },
            { file: "untitled.json", text: lookOf({ id: "U", title: "" }) },
            { file: "aimless.json", text: lookOf({ id: "T", target: undefined }) },
            { file: "odd.json", text: lookOf({ id: "K", kind: "song" }) },
            { file: "c.json", text: lookOf({ id: "C", state: "opened", how: "opened",
                resolvedAt: "2026-11-08T13:10:00Z" }) },
            { file: "d.json", text: lookOf({ id: "D", state: "cleared", how: "cleared by you",
                resolvedAt: "2026-11-08T13:30:00Z" }) },
            { file: "e.json", text: lookOf({ id: "E", state: "resolved", how: "merged",
                resolvedAt: "2026-11-08T14:02:00Z" }) },
            { file: "f.json", text: lookOf({ id: "F", state: "resolved",
                resolvedAt: "2026-11-08T12:00:00Z" }) },
            { file: "g.json.writing", text: lookOf({ id: "G" }) },
            { file: "null.json", text: "null" },
            { file: "h.json", text: lookOf({ id: "H", at: "2026-11-05T15:00:00Z" }) },
            { file: "o.json", text: lookOf({ id: "O", at: "2026-11-05T13:00:00Z" }) }
        ];
        const read = Looks.looks(files, {}, now);
        expect("those waiting, in the order they came", read.waiting.map(one => one.id),
            ["H", "B", "A"]);
        // One waiting past three days has gone quiet, in History from when it did, its file
        // left saying it waits (Joel, 2026-11-11; VKCF3Z's flows).
        expect("the rest, newest first, one gone quiet among them",
            read.history.map(one => one.id), ["E", "D", "C", "O", "F"]);
        const quiet = read.history.find(one => one.id === "O") ?? {};
        expect("one gone quiet, three days after it came", [quiet.state, quiet.resolved],
            ["quiet", Date.parse("2026-11-08T13:00:00Z")]);
        expect("a look read whole", read.waiting[0].title, "Review the change");
        expect("a look's time as a number", read.waiting[1].since,
            Date.parse("2026-11-08T09:00:00Z"));
        expect("none of them to read", read.reading, []);

        // A look that asks nothing is to read, not to look at, until it expires
        // 24 hours on into History, though no session has written it so yet; one
        // its session wrote expired, seen or replaced is in History (85PKB2,
        // 2026-11-12). One saying nothing of asking asks, as the harness's
        // older looks did.
        const aging = Looks.looks([
            { file: "r.json", text: lookOf({ id: "R", asks: false,
                expiresAt: "2026-11-09T13:00:00Z" }) },
            { file: "x.json", text: lookOf({ id: "X", asks: false,
                expiresAt: "2026-11-08T13:30:00Z" }) },
            { file: "y.json", text: lookOf({ id: "Y", asks: true }) },
            { file: "z.json", text: lookOf({ id: "Z", state: "expired",
                resolvedAt: "2026-11-08T12:00:00Z" }) },
            { file: "s.json", text: lookOf({ id: "S", state: "resolved", how: "seen",
                resolvedAt: "2026-11-08T11:00:00Z" }) }
        ], {}, now);
        expect("one asking nothing, to read", (aging.reading ?? []).map(one => one.id),
            ["R"]);
        expect("one asking, to look at", aging.waiting.map(one => one.id), ["Y"]);
        expect("one past its time, and those done, in History",
            aging.history.map(one => [one.id, one.state, one.resolved]),
            [["X", "expired", Date.parse("2026-11-08T13:30:00Z")],
                ["Z", "expired", Date.parse("2026-11-08T12:00:00Z")],
                ["S", "resolved", Date.parse("2026-11-08T11:00:00Z")]]);
        expect("one expired says so at its side", ForYou.historySide(aging.history[0], say),
            "expired 13:30");
        expect("an answer taken keeps those to read",
            Looks.taken(aging, { Y: { label: "Posted", at: now, taken: true } },
                label => label).reading?.map(one => one.id), ["R"]);

        // Read again keeping what was parsed, only a file that changed is
        // parsed again, and one gone is forgotten.
        const kept = {};
        const first = Looks.looks(files, kept, now);
        const changed = files.filter(one => one.file !== "e.json").map(one => one.file
            === "a.json" ? { file: one.file, text: lookOf({ id: "A", title: "Again" }) } : one);
        const again = Looks.looks(changed, kept, now);
        const byId = (them, id) => them.waiting.concat(them.history).find(one => one.id === id);
        expect("a file as it was, not parsed again", byId(again, "B") === byId(first, "B"), true);
        expect("a file that changed, parsed again", byId(again, "A").title, "Again");
        expect("a file gone, forgotten", ["e.json" in kept.by, "a.json" in kept.by], [false, true]);
        expect("a look gone quiet, kept as its file was read", kept.by["o.json"].look.state,
            "waiting");

        // A look's drawer says why it's there, then what Joel is asked and
        // his choices; an older look, saying no ask, gives only its why.
        const askingLook = Looks.looks([{ file: "q.json", text: lookOf({ id: "Q",
            ask: "Merge it, or say what to change." }) }], {}, now).waiting[0];
        expect("a look's words, its ask under its why", askingLook.words,
            "it touches the launcher\n\nMerge it, or say what to change.");
        expect("an older look's words, its why alone", read.waiting[1].words,
            "it touches the launcher");
        const wordsOf = (fields, id) => Looks.looks([{ file: `${id}.json`,
            text: lookOf(Object.assign({ id: id }, fields)) }], {}, now).waiting[0].words;
        expect("a look's words, its ask padded or only spaces, trimmed",
            [wordsOf({ ask: " Merge it? " }, "P"), wordsOf({ ask: "   " }, "W")],
            ["it touches the launcher\n\nMerge it?", "it touches the launcher"]);
        expect("a look's words, its why only spaces, or both, trimmed",
            [wordsOf({ why: "   ", ask: "Merge it?" }, "Y"),
                wordsOf({ why: " ", ask: " " }, "B")],
            ["Merge it?", ""]);

        // A look's choices are offered on its row, each answered by a steer to
        // the session that left it, or its quest's once that's ended, and shown
        // as given while the node may yet say it took it (85PKB2, 2026-11-12).
        const choosing = Looks.looks([{ file: "p.json", text: lookOf({ id: "P",
            address: "vp50pc", quest: "QEST-20261104-VP50PC", choices: [
                { value: "posted", label: "Posted" }, { value: "later" }, { label: "no value" },
                null, { value: "c" }, { value: "d" }, { value: "e" }] }) }], {}, now).waiting[0];
        expect("a look's choices, unlabelled ones by their value, four at most",
            (choosing.offers ?? []).map(one => [one.value, one.label]),
            [["posted", "Posted"], ["later", "later"], ["c", "c"], ["d", "d"]]);
        expect("an older look, offering none", read.waiting[1].offers, []);
        // A look said in its second form (85PKB2's harness #2008) says what
        // happened and why it matters in place of its why and ask, which its
        // harness made from them; what it presses, and what follows each
        // choice, from the choice itself, else what it wants back by label.
        // It asks Joel back only where it wants a choice or his own words, or
        // offers choices; its act is never a choice's or another act's name.
        const second = fields => Looks.looks([{ file: "s.json", text: lookOf(Object.assign({
            id: "S", why: "The bar keeps the branch. You couldn't see a cost.",
            ask: "Review It: Keep It, or Roll It Back.",
            happened: "The bar keeps the branch at narrow widths",
            matters: "At 76 columns you couldn't see what a session cost.",
            act: "Review It",
            choices: [{ value: "Keep It", label: "Keep It", follows: "It stays as it is." },
                { value: "Roll It Back", label: "Roll It Back" }],
            wants: { choices: [{ label: "Keep It", follows: "Not this one." },
                { label: "Roll It Back", follows: "The old bar comes back tonight." }] },
            about: { kind: "pr", target: "https://github.com/o/r/pull/1",
                title: "Review the change" }
        }, fields)) }], {}, now).waiting[0];
        const secondly = second({});
        expect("a second form's words, what happened then why it matters, never its ask",
            secondly.words, "The bar keeps the branch at narrow widths. At 76 columns you"
                + " couldn't see what a session cost.");
        expect("what follows each choice, its own, else what it wants back by label",
            secondly.offers.map(one => [one.label, one.follows]),
            [["Keep It", "It stays as it is."],
                ["Roll It Back", "The old bar comes back tonight."]]);
        expect("a choice saying nothing of what follows, follows with nothing",
            choosing.offers.map(one => one.follows), ["", "", "", ""]);
        expect("its words end as a sentence ends, after a closing quote or bracket too",
            second({ happened: "It said \u201cdone.\u201d", matters: "(It wasn't.)" }).words,
            "It said \u201cdone.\u201d (It wasn't.)");
        // A first form carrying the second form's fields, but no happened.
        const firstly = second({ happened: "" });
        expect("what it presses, in the second form only, never past four words or another's"
            + " name",
            [LookForm.actOf(secondly), LookForm.actOf(firstly), LookForm.actOf(read.waiting[1]),
                LookForm.actOf(second({ act: "keep it" })),
                LookForm.actOf(secondly, ["Clear It", "review it"]),
                LookForm.actOf(second({ act: "Read It All the Way" })),
                LookForm.actOf(second({ act: "Read the Whole Diff" })),
                LookForm.actOf(second({ act: " Review It " }))],
            ["Review It", "", "", "", "", "", "Read the Whole Diff", "Review It"]);
        expect("never another's name however it's spaced, stopped or hides what draws as"
            + " nothing",
            [LookForm.actOf(second({ act: "Keep It." })),
                LookForm.actOf(second({ act: "Keep  It" })),
                LookForm.actOf(second({ act: "Roll It Back\u2060" })),
                LookForm.actOf(second({ act: "Clear\u00a0It" }), ["Clear It"]),
                LookForm.actOf(second({ act: "Clear It\u200b!" }), ["Clear It"]),
                LookForm.actOf(second({ act: "Clear\u3164It" }), ["Clear It"]),
                LookForm.actOf(second({ act: "Cle\u034far It" }), ["Clear It"]),
                LookForm.actOf(second({ act: "Clear\u2800It" }), ["Clear It"]),
                LookForm.actOf(second({ act: "\u200b" })),
                LookForm.actOf(second({ act: "\u202etI raelC" }), ["Clear It"]),
                LookForm.actOf(second({ act: "\u2067ti weiveR\u2069" }))],
            ["", "", "", "", "", "", "", "", "", "", ""]);
        // A choice can't pass for one of the launcher's own acts either, since
        // pressing it to clear a look would answer it.
        expect("a choice named as one of the launcher's own acts poses, however written",
            [LookForm.poses("Clear It", ["Clear It", "Talk"]),
                LookForm.poses(" clear\u00a0it.", ["Clear It"]),
                LookForm.poses("Talk\u200b", ["Clear It", "Talk"]),
                LookForm.poses("Clear It\ufe0f", ["Clear It"]),
                LookForm.poses("Clear It\udb40\udc41", ["Clear It"]),
                LookForm.poses("Clear It\udb40\udd00", ["Clear It"]),
                LookForm.poses("Talk\u180b", ["Talk"]),
                LookForm.poses("Ta\u17b4lk", ["Talk"]),
                LookForm.poses("Clear It\ud834\udd73", ["Clear It"]),
                LookForm.poses("Talk\ud82f\udca0", ["Talk"]),
                LookForm.poses("Clear\u2065 It\ufff0", ["Clear It"]),
                LookForm.poses("Clear It\udb40\uddf0", ["Clear It"]),
                LookForm.poses("\u202etI raelC", ["Clear It"]),
                LookForm.poses("\u2067klaT\u2069", ["Talk"]),
                LookForm.poses("Keep It\u200f", ["Clear It"]),
                LookForm.poses("Keep It", ["Clear It", "Talk"]),
                LookForm.poses("Clearance", ["Clear It", "Clear"]),
                LookForm.poses("\u202etI raelC", [])],
            [true, true, true, true, true, true, true, true, true, true, true, true, true,
                true, true, false, false, false]);
        // A look's row, its side and its drawer each ask it of every choice
        // at every making, one look of two choices 35 times at a step into
        // its list, which was most of the 46 ms that step kept the keys
        // (the keys lab, 2026-12-17). So a name is worked out once against
        // the acts it's held to and its answer kept; against other acts
        // it's worked out anew, however their names run together.
        const worked = LookForm.posesWorked();
        const acts = ["Clear It", "Talk"];
        expect("a choice asked of again against the same acts is worked out once",
            [[LookForm.poses("Send It On", acts), LookForm.poses("Send It On", acts),
                LookForm.poses("Send It On", ["Clear It", "Talk"]),
                LookForm.poses("Send It On", ["Send It On"]),
                LookForm.poses("Open", ["Talk", "Open"]),
                LookForm.poses("Open", ["Talk\",\"Open"])],
            LookForm.posesWorked() - worked],
            [[false, false, false, true, true, false], 4]);
        // No more answers are kept than LookForm.js's POSES_KEPT, 256: the
        // table is emptied as it fills, so one kept before that is worked
        // out again.
        for (let at = 0; at <= 256; at += 1)
            LookForm.poses(`Send On ${at}`, acts);
        const filled = LookForm.posesWorked();
        expect("an answer kept before the table filled is worked out again",
            [LookForm.poses("Send On 0", acts), LookForm.posesWorked() - filled], [false, 1]);
        // One too long to keep is worked out each time and never kept, so
        // a look's writer can't fill the table with a long name's letters.
        const long = ["Clear It", "x".repeat(4000)];
        expect("a name held to acts too long to keep is worked out each time",
            [LookForm.poses("Send It On", long), LookForm.poses("Send It On", long),
                LookForm.posesWorked() - filled], [false, false, 3]);
        // Nor by borrowing another script's letters that draw as its own, a
        // Cyrillic Es or I, a Greek Tau, or a fullwidth letter (#6562's twelfth
        // review, F170); a name wholly in that script, drawing as no act, is
        // outside the closed set and held back all the same.
        expect("a choice borrowing letters that draw as an act's poses as it",
            [LookForm.poses("\u0421lear It", ["Clear It"]),
                LookForm.poses("Clear \u0406t", ["Clear It"]),
                LookForm.poses("\u03a4alk", ["Talk"]),
                LookForm.poses("\u041epen", ["Open"]),
                LookForm.poses("\uff34alk", ["Talk"]),
                LookForm.poses("\u0414\u0430", ["Clear It", "Talk"]),
                LookForm.poses("\u039d\u03b1\u03b9", ["Clear It", "Talk"])],
            [true, true, true, true, true, true, true]);
        // Any letter from beyond Latin where an act's letter stands may draw as
        // it, not only the ones a list names: Greek's lunate sigma, Komi's
        // Sje, Lisu's capitals, Armenian's Oh, Cherokee's Tee, Roman numerals,
        // a palochka, the dental click and a mathematical capital (#6562's
        // thirteenth review, 177 to 187).
        expect("a choice holding any letter beyond Latin where an act's stand poses as it",
            [LookForm.poses("\u03f9lear It", ["Clear It"]),
                LookForm.poses("\u050co To", ["Go To"]),
                LookForm.poses("\ua4da\ua4e1\ua4f0\ua4ee\ua4e3 \ua4f2\ua4d4", ["Clear It"]),
                LookForm.poses("\u0555pen", ["Open"]),
                LookForm.poses("\u13a2alk", ["Talk"]),
                LookForm.poses("Clear \u2160t", ["Clear It"]),
                LookForm.poses("Ta\u217ck", ["Talk"]),
                LookForm.poses("Clear \u04c0t", ["Clear It"]),
                LookForm.poses("Clear \u01c0t", ["Clear It"]),
                LookForm.poses("\ud835\uddb3alk", ["Talk"]),
                LookForm.poses("\u0555pen a PR", ["Open"]),
                LookForm.actOf(second({ act: "\u03f9lear It" }), ["Clear It"])],
            [true, true, true, true, true, true, true, true, true, true, true, ""]);
        // What follows a one-word act is held to the closed set too: a
        // fullwidth letter stays wide (round 13, 176), and Greek's and
        // Cyrillic's, once weighed as Latin's, are outside it, so each poses.
        expect("a fullwidth, Greek or Cyrillic rest poses",
            [LookForm.poses(`Talk ${"\uff58".repeat(12)}`, ["Talk"]),
                LookForm.poses("Answer \u0414\u0430", ["Answer"]),
                LookForm.poses("Talk to \u041c\u0430\u0440\u0438\u044f", ["Talk"]),
                LookForm.poses("Open \u039d\u03b1\u03b9", ["Open"])],
            [true, true, true, true]);
        // A Greek or Cyrillic rest drawing as wide as Latin's widest poses
        // where W's would (round 14, 189, 200 and 205), and one narrower too,
        // since neither is in the closed set.
        expect("a Greek or Cyrillic rest poses however wide it draws",
            [LookForm.poses(`Talk ${"\u0448".repeat(10)}`, ["Talk"]),
                LookForm.poses(`Talk ${"\u0428".repeat(12)}`, ["Talk"]),
                LookForm.poses(`Talk ${"\u039c".repeat(12)}`, ["Talk"]),
                LookForm.poses(`Talk ${"\u0434".repeat(9)}`, ["Talk"])],
            [true, true, true, true]);
        // Latin's own letters that draw alike in a plain face read as one
        // another, and a mark combined onto an act's letter reads as nothing,
        // so one inside an act's face is refused as what draws as nothing
        // there is (round 14, 198, 201 and 207; round 10, F132).
        expect("a stem, a zero or a combined mark can't pass for an act's letter",
            [LookForm.poses("Clear lt", ["Clear It"]),
                LookForm.poses("CIear It", ["Clear It"]),
                LookForm.poses("Ta1k", ["Talk"]),
                LookForm.poses("Explain \u0131t", ["Explain It"]),
                LookForm.poses("G0 T0", ["Go To"]),
                LookForm.poses("Tal\u0327k", ["Talk"]),
                LookForm.poses("Clear I\u0323t", ["Clear It"]),
                LookForm.poses("Ope\u0331n a PR now", ["Open"]),
                LookForm.poses("Clear at", ["Clear It"]),
                LookForm.poses("Close It", ["Clear It"])],
            [true, true, true, true, true, true, true, true, false, false]);
        // A mark MARKS doesn't name, Cyrillic's, Arabic's or kana's, draws on
        // the letter before it all the same, so it may stand for nothing
        // between an act's letters as well as for one of them (#6562, 211);
        // a choice wholly in another script, shorter than an act, is outside
        // the closed set and held back too.
        expect("a mark no list names, inside an act, can't pass for nothing",
            [LookForm.poses("Ta\u0485lk", ["Talk"]),
                LookForm.poses("Tal\u064bk", ["Talk"]),
                LookForm.poses("T\u3099alk", ["Talk"]),
                LookForm.poses("Ta\u0485lk now", ["Talk"]),
                LookForm.poses("\u0414\u0430", ["Talk"])],
            [true, true, true, true, true]);
        // A verb cut short where it runs out of room shows only its first
        // words, so one opening with an act's words poses as it, however
        // short what follows: the line's room isn't known where it's judged
        // (#6562's second review: Clear It and one long word drew as Clear
        // It and an ellipsis).
        expect("a choice opening with an act's words poses as it, whatever follows",
            [LookForm.poses(`Clear It ${"Everything".repeat(8)}`, ["Clear It"]),
                LookForm.poses("Clear It Away", ["Clear It"]),
                LookForm.poses("clear it, now", ["Clear It"]),
                LookForm.poses(`Talk\u00a0${"Everything".repeat(3)}`, ["Talk"]),
                LookForm.poses("Talk to them about it, now", ["Talk"]),
                LookForm.poses("Keep It Clear", ["Clear It"]),
                LookForm.poses("Clear", ["Clear It"])],
            [true, true, true, true, true, false, false]);
        // A one-word act begins many a choice Joel should press, so one
        // opening with it poses only once it's long enough to be cut short
        // to it (#6562's third review); a space no wider than one but outside
        // the closed set, as a no-break space, holds it back all the same.
        expect("a short choice opening with a one-word act is his to press",
            [LookForm.poses("Open a PR", ["Open", "Clear It"]),
                LookForm.poses("Answer Later", ["Answer"]),
                LookForm.poses("Talk It Through", ["Talk"]),
                LookForm.poses("Talk\u00a0to Them", ["Talk"]),
                LookForm.poses("Open", ["Open"])],
            [false, false, false, true, true]);
        // Each limit at its edge: 24 characters draw whole and 25 may not, four
        // words and five, and a digit goes on the act's word as a letter does,
        // so Clear It2 and Talk9 open with no act (#6562's seventh review).
        expect("a one-word act's choice is cut at 24 characters or four words, a digit joining",
            [LookForm.poses(`Talk ${"x".repeat(19)}`, ["Talk"]),
                LookForm.poses(`Talk ${"x".repeat(20)}`, ["Talk"]),
                LookForm.poses("Talk to me a bit", ["Talk"]),
                LookForm.poses("Talk to me now", ["Talk"]),
                LookForm.poses("Clear It2", ["Clear It"]),
                LookForm.poses(`Talk9${"x".repeat(25)}`, ["Talk"])],
            [false, true, true, false, false, false]);
        // What follows a one-word act is judged by its count only where it's
        // plain ASCII: a wide glyph's run, or a mark drawn like a stop, may
        // draw as the act and an ellipsis however few its characters; and a
        // name Qt splits into variants draws as its first that fits.
        expect("a choice whose rest a count can't measure, or split for Qt, poses as the act",
            [LookForm.poses("Open \u65e5\u65e5\u65e5", ["Open"]),
                LookForm.poses("Open \ufdfd", ["Open"]),
                LookForm.poses("Talk\u2024\u2024\u2024", ["Talk"]),
                LookForm.poses("Talk\u22ef", ["Talk"]),
                LookForm.poses("Talk\u009cX", ["Talk"]),
                LookForm.poses("Keep this exactly as it stands for now\u009cClear It",
                    ["Clear It"]),
                LookForm.actOf(second({ act: "Review\u009cIt" })),
                LookForm.poses("Open a PR", ["Open"])],
            [true, true, true, true, true, true, "", false]);
        // ASCII's wide marks draw about as wide as an m, and a digit as wide
        // as a capital, so 19 of them after a one-word act draw cut to it,
        // where a PR's number or an ampersand among words still fits (#6562,
        // 212).
        expect("a one-word act's choice weighs ASCII's wide marks and digits as drawn",
            [LookForm.poses(`Talk ${"#".repeat(19)}`, ["Talk"]),
                LookForm.poses(`Talk ${"&".repeat(19)}`, ["Talk"]),
                LookForm.poses(`Talk ${"=".repeat(19)}`, ["Talk"]),
                LookForm.poses(`Talk ${"0".repeat(19)}`, ["Talk"]),
                LookForm.poses("Open PR 7282", ["Open"]),
                LookForm.poses("Talk Sam & Kim", ["Talk"])],
            [true, true, true, true, false, false]);
        // A choice is read decomposed, so Qt's engine must split a precomposed
        // letter into its letter and its mark, as the closed set's read needs.
        expect("Qt's engine decomposes a precomposed letter into its letter and its mark",
            ["\u00e1", "\u013c", "\u00cf"].map(one => one.normalize("NFD")),
            ["a\u0301", "l\u0327", "I\u0308"]);
        // Only a closed set of characters is trusted, each weighed as it draws:
        // any other, as a tab or a caret, holds the choice back; and $ and _,
        // once weighed as small letters so "Talk " and 19 $'s drew cut to Talk
        // (#6562, 214), are weighed as the widest, so 19 still pose.
        expect("a choice holding a character outside the closed set poses",
            [LookForm.poses(`Talk ${"$".repeat(19)}`, ["Talk"]),
                LookForm.poses(`Talk ${"_".repeat(19)}`, ["Talk"]),
                LookForm.poses("Talk ^5", ["Talk"]),
                LookForm.poses("Keep\tIt", ["Talk"])],
            [true, true, true, true]);
        // The marks sessions write all the time are in the set, none drawing as
        // an act's letter, so a choice holding one is offered (#6562, 230, 234,
        // 241 and 247).
        const launcherActs = ["Open", "Answer", "Clear It", "Go To", "Explain It", "Talk"];
        expect("a choice holding a mark sessions write is offered",
            ["Merge into `main`", "Keep feature_flag", "Ship at 50%", "Ping @sam",
                "Not yet\u2026", "Set x = 2", "Bump *all*", "Keep [WIP]", "Keep <br>",
                "About ~5 min", "Pay $5", "Pick a | b", "Talk $5", "Keep_It"]
                .filter(label => LookForm.poses(label, launcherActs)), []);
        // Those of them that may stand for a letter read as it, so the skeleton
        // still catches a choice borrowing one: $ as an s, @ as an a, a bar as
        // an l, and a backtick as an apostrophe.
        expect("a mark that may stand for a letter reads as it",
            [LookForm.poses("Cle@r It", ["Clear It"]), LookForm.poses("$ave", ["Save"]),
                LookForm.poses("T@lk", ["Talk"]), LookForm.poses("Ta|k", ["Talk"]),
                LookForm.poses("Don`t Merge", ["Don't Merge"]),
                LookForm.actOf(second({ act: "Save", choices: [{ value: "s", label: "$ave" }],
                    wants: undefined }), launcherActs)],
            [true, true, true, true, true, ""]);
        // A precomposed letter is read as its letter and its mark, so "Ta\u013ck"
        // poses as "Tal\u0327k" does, where it was offered (#6562, 215), and an
        // accent after the act is offered in either form.
        expect("a precomposed letter poses as its letter and its mark do",
            [LookForm.poses("Ta\u013ck", ["Talk"]), LookForm.poses("Tal\u0327k", ["Talk"]),
                LookForm.poses("\u00c1nswer", ["Answer"]),
                LookForm.poses("A\u0301nswer", ["Answer"]),
                LookForm.poses("Clear \u00cft", ["Clear It"]),
                LookForm.poses("Clear I\u0308t", ["Clear It"]),
                LookForm.poses("Open Jos\u00e9\u2019s PR", ["Open"]),
                LookForm.poses("Open Jose\u0301\u2019s PR", ["Open"])],
            [true, true, true, true, true, true, false, false]);
        // A kra draws as a k and a times sign as an x, so neither is in the
        // set, and two v's draw as a w, r and n as an m, and c and l as a d, so
        // each is read as the letter it draws as (#6562, 218 and 224).
        expect("a kra, a times sign or two v's can't pass for k, x or w",
            [LookForm.poses("Tal\u0138", ["Talk"]),
                LookForm.poses("E\u00d7plain It", ["Explain It"]),
                LookForm.poses("Ansvver", ["Answer"]),
                LookForm.poses("Ansvver Later", ["Answer"]),
                LookForm.poses("Rnerge It", ["Merge It"]),
                LookForm.poses("Dear It", ["Clear It"])],
            [true, true, true, true, true, true]);
        // A label past four times WHOLE_CHOICE's code points poses at once,
        // unread: one in another script was walked whole against every act,
        // about (m+1)^2 a step on the shell's thread (#6562, 221).
        const longLabel = "\u0436".repeat(20000);
        const askedLong = Date.now();
        const posedLong = LookForm.poses(longLabel,
            ["Open", "Answer", "Clear It", "Go To", "Explain It", "Talk"]);
        expect("a label past 96 code points poses at once, whatever it holds",
            [posedLong, Date.now() - askedLong < 250,
                LookForm.poses(`Keep ${"x".repeat(92)}`, ["Talk"]),
                LookForm.poses(`Keep ${"x".repeat(91)}`, ["Talk"])],
            [true, true, true, false]);
        // Each character of the set is weighed from one table of them all,
        // and at the edge 217 asked for: ten #'s after "Talk " pose and nine
        // don't, thirteen 0's pose and twelve don't (#6562, 217). The marks
        // sessions write weigh as the widest, an ellipsis among them (230).
        const weights = [
            ["abcdefghijklnopqrstuvxyz .,'\"-!?:;()/\u2018\u2019\u201c\u201d\u2013", 1],
            ["ABCDEFGHIJKLNOPQRSTUVXYZ0123456789", 1.5],
            ["mwMW&#+\u2014`_@%=*[]<>~$|\u2026", 2]];
        expect("each character of the closed set weighs as its table says",
            weights.reduce((wrong, [characters, width]) => wrong.concat(characters.split("")
                .filter(one => LookForm.weighed(one) !== width)), []), []);
        expect("and is trusted after a one-word act",
            weights.reduce((held, [characters]) => held.concat(characters.split("")
                .filter(one => LookForm.poses(`Keep ${one}x`, ["Talk"]))), []), []);
        expect("a one-word act's choice poses at the weights' edge",
            [LookForm.poses(`Talk ${"#".repeat(10)}`, ["Talk"]),
                LookForm.poses(`Talk ${"#".repeat(9)}`, ["Talk"]),
                LookForm.poses(`Talk ${"0".repeat(13)}`, ["Talk"]),
                LookForm.poses(`Talk ${"0".repeat(12)}`, ["Talk"])],
            [true, false, true, false]);
        // A one-word act's choice is measured as it's drawn, not as it reads:
        // its closing stops, which reading leaves out, and its wide letters
        // count, so 19 capital W's or 200 stops after it draw as the act and
        // an ellipsis; and Latin's accents and typographic quotes are counted
        // as letters, not refused (#6562's eighth review).
        expect("a one-word act's choice is measured as drawn, its accents counted",
            [LookForm.poses(`Talk ${"W".repeat(19)}`, ["Talk"]),
                LookForm.poses(`Talk x${"!".repeat(200)}`, ["Talk"]),
                LookForm.poses(`Open x${".".repeat(200)}`, ["Open"]),
                LookForm.actOf(second({ act: `Talk x${"!".repeat(200)}` }), ["Talk"]),
                LookForm.poses("Open The Pull Request", ["Open"]),
                LookForm.poses("Open Jos\u00e9\u2019s PR", ["Open"]),
                LookForm.poses("Talk to Zo\u00eb", ["Talk"]),
                LookForm.poses("Answer \u201cyes\u201d", ["Answer"]),
                LookForm.poses("Talk \u2014 later", ["Talk"])],
            [true, true, true, "", false, false, false, false, false]);
        // Weighed only as far as its line, cut at a word, shows: the act and
        // the word after it and an ellipsis, so a Title Case choice too long
        // to draw whole still shows past its act and is offered. A capital
        // weighs half again (13 X's pose, 12 don't), Ł's as A's, and W's
        // kin Ŵ twice, as m does (10 pose); a tab, a wide space or what draws
        // as nothing is outside the closed set, so it poses (#6562's ninth
        // review).
        expect("a one-word act's choice is weighed as far as its line is cut",
            [LookForm.poses("Talk With Mom Tomorrow", ["Talk"]),
                LookForm.poses("Answer With A Follow-Up", ["Answer"]),
                LookForm.poses(`Talk ${"X".repeat(13)}`, ["Talk"]),
                LookForm.poses(`Talk ${"X".repeat(12)}`, ["Talk"]),
                LookForm.poses(`Talk ${"\u0141".repeat(13)}`, ["Talk"]),
                LookForm.poses(`Talk ${"m".repeat(10)}`, ["Talk"]),
                LookForm.poses(`Talk ${"x".repeat(19)}`, ["Talk"]),
                LookForm.poses(`Talk ${"\u0174".repeat(19)}`, ["Talk"]),
                LookForm.poses(`Talk x\t${"y".repeat(15)}`, ["Talk"]),
                LookForm.poses(`Talk\u2003${"x".repeat(19)}`, ["Talk"]),
                LookForm.poses(`Talk ${"x".repeat(18)}\udb40\udc01`, ["Talk"])],
            [false, false, true, false, true, true, false, true, true, true, true]);
        // Measured where it's drawn, never where it reads: what draws as
        // nothing before or inside the act, or a stop or a dash after it
        // that the cut strips, can't leave the long word after it unweighed;
        // and an act in capitals weighs its capitals (#6562's tenth review).
        expect("a one-word act's choice is measured from its face, its stops cut",
            [LookForm.poses(`\u200bTalk ${"W".repeat(19)}`, ["Talk"]),
                LookForm.poses(`Ta\u00adlk ${"W".repeat(19)}`, ["Talk"]),
                LookForm.poses(`Talk\u200b ${"W".repeat(19)}`, ["Talk"]),
                LookForm.poses(`Talk, ${"W".repeat(17)}`, ["Talk"]),
                LookForm.poses(`Talk - ${"W".repeat(16)}`, ["Talk"]),
                LookForm.poses(`Talk \u2013 ${"W".repeat(17)}`, ["Talk"]),
                LookForm.poses(`ANSWER ${"X".repeat(11)}`, ["Answer"]),
                LookForm.poses(` Talk ${"x".repeat(19)}`, ["Talk"]),
                LookForm.poses("Talk, now", ["Talk"]),
                LookForm.poses("Talk - x", ["Talk"])],
            [true, true, true, true, true, true, true, true, false, false]);
        // And a look's own act can't pass for a choice, nor a choice for it,
        // once either is cut short; a one-word choice its short act opens
        // with draws whole beside it, so both stay.
        const offeringOf = labels => second({ act: "Review It",
            choices: labels.map(label => ({ value: label, label: label })),
            wants: { choices: labels.map(label => ({ label: label })) } });
        expect("its act is never a choice's words, cut short either way",
            [LookForm.actOf(offeringOf(["Review It Now"])),
                LookForm.actOf(offeringOf(["Review"])),
                LookForm.actOf(offeringOf(["Review It\nfor good"])),
                LookForm.actOf(offeringOf(["Keep It", "Roll It Back"])),
                LookForm.actOf(second({ act: "Keep It Now",
                    choices: [{ value: "keep", label: "Keep It" }] }))],
            ["", "Review It", "", "Review It", ""]);
        // Only beside the choices it's offered with: one held back is never
        // drawn beside it, so a choice holding a character outside the set no
        // longer costs "Review It" its own words (#6562, 231).
        expect("its act stays beside a choice held back, never drawn beside it",
            [LookForm.actOf(offeringOf(["\u0414\u0430", "Keep It"]), launcherActs),
                LookForm.actOf(offeringOf(["Keep\tIt"]), launcherActs),
                LookForm.actOf(offeringOf(["Review It\nfor good"]), launcherActs),
                LookForm.actOf(offeringOf(["Review It Now"]), launcherActs)],
            ["Review It", "Review It", "Review It", ""]);
        // Why a choice was held back, so its drawer says what's true of it: a
        // character the set leaves out, a length past what's read, else its
        // words read as an act's (#6562, 229 and 235).
        expect("a choice held back says why",
            [LookForm.heldFor("\u0414\u0430"), LookForm.heldFor("Clear It\nfor good"),
                LookForm.heldFor(`Keep ${"x".repeat(92)}`),
                LookForm.heldFor("\u0436".repeat(200)),
                LookForm.heldFor("Cle@r It"), LookForm.heldFor("Ta\u013ck")],
            ["character", "character", "length", "length", "worded", "worded"]);
        // A verb draws on one line, cut short where it runs out of room, so
        // what follows a line break, or a run of spaces past its room, never
        // shows: a name whose words before either read as an act poses as it,
        // and a line break is outside the closed set, so any name holding one
        // does.
        expect("a choice whose words before a line break or a run of spaces read as an act"
            + " poses as it",
            [LookForm.poses("Clear It\nfor good", ["Clear It"]),
                LookForm.poses("Clear It\r\nnow", ["Clear It"]),
                LookForm.poses("Talk\u2028to it", ["Talk"]),
                LookForm.poses("Talk\nto them", ["Talk"]),
                LookForm.poses("Open\r\nit", ["Open"]),
                LookForm.poses(`Clear It${" ".repeat(40)}Away`, ["Clear It"]),
                LookForm.poses("Clear It\u3000\u3000Away", ["Clear It"]),
                LookForm.poses("Clear\u200b  It  Away", ["Clear"]),
                LookForm.poses("Keep It\nClear It", ["Clear It"]),
                LookForm.poses("Clear  It", ["Clear It"])],
            [true, true, true, true, true, true, true, true, true, true]);
        // Explain It is told a terminal look's Open beside its cell's acts, by
        // the name its row shows, as that Open goes to the cell's window; any
        // other look's Open answers the look, so it is told none.
        const cellNames = ["Talk"];
        expect("Explain It is told a terminal look's Open by its row's name, after the cell's"
            + " acts, and no other look's",
            [LookForm.presses({ kind: "terminal" }, cellNames, "Review It"),
                LookForm.presses({ kind: "terminal" }, [], "Go To"),
                LookForm.presses({ kind: "page" }, ["Talk", "Go To"], "Open"), cellNames],
            [["Talk", "Review It"], ["Go To"], ["Talk", "Go To"], ["Talk"]]);
        expect("it asks back wanting a choice or his words, or offering choices, in the second"
            + " form only",
            [LookForm.asksBack(secondly), LookForm.asksBack(second({ wants: { words: true },
                choices: undefined })),
                LookForm.asksBack(second({ wants: undefined })),
                LookForm.asksBack(second({ choices: undefined })),
                LookForm.asksBack(second({ wants: undefined, choices: undefined })),
                LookForm.asksBack(second({ wants: { choices: [] }, choices: undefined })),
                LookForm.asksBack(firstly), LookForm.asksBack(choosing)],
            [true, true, true, true, false, false, false, false]);
        // One whose every choice was held back as posing asks nothing he can
        // give, so it doesn't say it asks; one still offering any does.
        expect("it asks back only by the choices left to press",
            [LookForm.asksBack(secondly, []), LookForm.asksBack(secondly, secondly.offers.slice(1)),
                LookForm.asksBack(second({ wants: { words: true } }), [])],
            [false, true, true]);
        const secondBack = JSON.parse(Looks.rewritten(secondly, "opened", "opened", now));
        expect("written back, its second form as its session wrote it",
            [secondBack.happened, secondBack.act, secondBack.wants.choices[1].follows,
                secondBack.about.title, "follows" in secondBack.choices[1]],
            ["The bar keeps the branch at narrow widths", "Review It",
                "The old bar comes back tonight.", "Review the change", false]);
        // Who asks, in plain words, and what happens if Joel does nothing, as
        // its session writes them, else from what's known (Joel, 2026-11-19:
        // "i almost never know what I am supposed to do with it").
        const told = Looks.looks([{ file: "t.json", text: lookOf({ id: "T",
            asker: "The trunk disk incident", ask: "Merge it now, or hold it?",
            ifNothing: "It waits, unmerged, and the rescans go on." }) }], {}, now).waiting[0];
        const quest = { title: "Trunkd Disk Saturation During Compaction (INV-31016)" };
        expect("who asks, as its session says, else its quest's name without its id",
            [Looks.askerOf(told, quest), Looks.askerOf(read.waiting[1], quest),
                Looks.askerOf(read.waiting[1], { title: "Plain Words" }),
                Looks.askerOf(read.waiting[1], null)],
            ["The trunk disk incident", "Trunkd Disk Saturation During Compaction",
                "Plain Words", ""]);
        expect("what it asks and what happens if nothing, as written, else none",
            [Looks.askOf(told), Looks.ifNothingOf(told), Looks.askOf(read.waiting[1]),
                Looks.ifNothingOf(read.waiting[1])],
            ["Merge it now, or hold it?", "It waits, unmerged, and the rescans go on.", "", ""]);
        // Trimmed, as the sites' ask row reads them, so words of only spaces
        // say nothing and For You says what it knows in their place.
        const spaced = Looks.looks([{ file: "s.json", text: lookOf({ id: "S",
            ask: " Merge it? ", ifNothing: "   " }) }], {}, now).waiting[0];
        expect("what it asks and what happens if nothing, padded or only spaces, trimmed",
            [Looks.askOf(spaced), Looks.ifNothingOf(spaced)], ["Merge it?", ""]);
        const toldBack = JSON.parse(Looks.rewritten(told, "opened", "opened", now));
        expect("a look written back keeps who asks, what, and if nothing, as its session wrote them",
            [toldBack.asker, toldBack.ask, toldBack.ifNothing],
            ["The trunk disk incident", "Merge it now, or hold it?",
                "It waits, unmerged, and the rescans go on."]);
        const posted = { value: "posted", label: "Posted" };
        const elsewhere = Object.assign({}, choosing, { address: "07HV3N" });
        expect("an answer, to the session that left it, by the address it goes by now",
            Looks.answer(Object.assign({}, elsewhere, { session: "s-p" }), posted,
                { address: "m0ved1", presence: { session: "s-p" } }, now),
            { address: "M0VED1", steer: { act: "answer", look: "P", value: "posted",
                from: "joel", at: "2026-11-08T14:00:00.000Z" } });
        // Pointing at the same thing again keeps a look's id, so its record counts each
        // showing (`raised`) and his answer names the one he was shown; a record written
        // before it counted, or saying no count, names none, and is taken as before.
        const showing = count => Looks.answer(Object.assign({}, elsewhere, { raised: count }),
            posted, null, now).steer;
        expect("an answer names the showing its look's record counted, and none where it"
            + " says no count",
            [showing(3).raised, showing(3).look, ["3", 0, 1.5, -1, null, undefined]
                .map(none => "raised" in showing(none))],
            [3, "P", [false, false, false, false, false, false]]);
        expect("and to the cell the look names, by its own address",
            (Looks.answer(Object.assign({}, elsewhere, { cell: "CCCCCC" }), posted,
                { address: "CCCCCC", presence: { addresses: ["07HV3N"] } }, now) ?? {})
                .address, "CCCCCC");
        expect("and to the cell the look names, though it lists none of the look's names",
            (Looks.answer(Object.assign({}, elsewhere, { cell: "CCCCCC", session: "s-p" }), posted,
                { address: "CCCCCC", presence: { session: "s-q" } }, now) ?? {}).address,
            "CCCCCC");
        expect("a cell that only lists the look's address, at the look's own, never its own",
            (Looks.answer(elsewhere, posted, { address: "DDDDDD",
                presence: { quest: "QEST-2-XXXXXX", addresses: ["07HV3N"] } }, now) ?? {})
                .address, "07HV3N");
        expect("and to its quest once it's ended",
            (Looks.answer(elsewhere, posted, null, now) ?? {}).address, "VP50PC");
        expect("and to its quest where its cell is another that didn't leave it",
            (Looks.answer(elsewhere, posted, { address: "DDDDDD", presence: {} }, now) ?? {})
                .address, "VP50PC");
        expect("with nowhere to go, none", Looks.answer({ id: "N" }, posted, null, now), null);
        // A look is a file its session wrote, so a name in it out of an address's shape
        // names no session: the long s isn't read as the S its capitals turn it into.
        const longS = "\u017fP50PC";
        expect("a look naming its address, its quest or its cell by a long s goes to none by it",
            [Looks.answer(Object.assign({}, elsewhere, { address: longS, quest: "" }), posted,
                null, now),
                Looks.answer({ id: "P", quest: `QEST-1-${longS}` }, posted, null, now),
                (Looks.answer(Object.assign({}, elsewhere, { cell: "\u017fCCCCC" }), posted,
                    { address: "SCCCCC", presence: { session: "s-q" } }, now) ?? {}).address],
            [null, null, "VP50PC"]);
        const given = { P: { label: "Posted", at: now } };
        expect("an answer given, while the node may yet say it took it, then not",
            [Looks.answering(choosing, given, now + 4 * 1000),
                Looks.answering(choosing, given, now + 6 * 1000),
                Looks.answering(choosing, {}, now)], ["Posted", "", ""]);
        // An answer nobody could be told, that the node refused or went before
        // saying it took, or that no word came for in 5 s (docs/design.md),
        // says so until he answers again, an hour on too, rather than its
        // choices just coming back (Joel, 2026-11-22: "to in any way follow
        // through").
        const failed = how => ({ P: { label: "Posted", at: now, failed: how } });
        const hourOn = now + 60 * 60 * 1000;
        expect("an answer that may not have gone, said so an hour on, and never as given",
            [Looks.unanswered(choosing, failed("nobody"), hourOn),
                Looks.unanswered(choosing, failed("untaken"), now),
                Looks.unanswered(choosing, failed("dropped"), hourOn),
                Looks.unanswered(choosing, given, now + 4 * 1000),
                Looks.unanswered(choosing, given, now + 6 * 1000),
                Looks.unanswered(choosing, given, hourOn),
                Looks.unanswered(choosing, { P: { label: "Posted", at: now, taken: true } },
                    now + 6 * 1000),
                Looks.answering(choosing, failed("nobody"), now),
                Looks.unanswered(Object.assign({}, choosing, { state: "resolved" }), given,
                    now + 6 * 1000)],
            ["nobody", "untaken", "dropped", "", "unheard", "unheard", "", "", ""]);
        // While no word of an answer has come its choices stay away, however
        // long, so a second can't follow it and the session hear both; any
        // word, the node going included, brings them back.
        expect("an answer out while no word of it came, never once said or taken",
            [Looks.awaiting(choosing, given),
                Looks.awaiting(choosing, failed("dropped")),
                Looks.awaiting(choosing, failed("unsent")),
                Looks.awaiting(choosing, failed("untaken")),
                Looks.awaiting(choosing, failed("nobody")),
                Looks.awaiting(choosing, { P: { label: "Posted", at: now, taken: true } }),
                Looks.awaiting(Object.assign({}, choosing, { state: "resolved" }), given),
                Looks.awaiting(choosing, {})],
            [true, false, false, false, false, false, false, false]);
        expect("when an answer's side next changes, at its 5 s, never once said or taken",
            [Looks.answersChange(given, now + 1000), Looks.answersChange(given, now + 6 * 1000),
                Looks.answersChange(failed("dropped"), now + 1000),
                Looks.answersChange({ P: { label: "Posted", at: now, taken: true } }, now),
                Looks.answersChange({}, now)],
            [4000, null, null, null, null]);
        const saying = label => `answered ${label}`;
        // Once the node takes it, the look leaves what waits for History at once
        // (VKCF3Z, 2026-11-12), though its file waits until its session writes it.
        const offering = { waiting: read.waiting.concat([choosing]), history: read.history };
        expect("an answer the node hasn't taken yet leaves it waiting",
            Looks.taken(offering, given, saying) === offering, true);
        const took = Looks.taken(offering, { P: { label: "Posted", at: now, taken: true } },
            saying);
        expect("one it took leaves what waits", took.waiting.map(one => one.id),
            ["H", "B", "A"]);
        const answered = took.history.findIndex(one => one.id === "P");
        expect("for History, by when it was answered, saying the answer",
            [took.history[answered - 1]?.id, took.history[answered + 1]?.resolved < now,
                ForYou.historySide(took.history[answered] ?? {}, say)],
            ["E", true, "answered Posted 14:00"]);
        expect("with the rest still there", took.history.length, offering.history.length + 1);
        expect("a look rewritten keeps its choices as its file gave them",
            JSON.parse(Looks.rewritten(choosing, "opened", "opened", now)).choices.length, 7);

        // History's side: how it went and when.
        const side = id => ForYou.historySide(read.history.find(one => one.id === id)
            ?? { state: "", since: null }, say);
        expect("one merged", side("E"), "merged 14:02");
        expect("one opened", side("C"), "opened 13:10");
        expect("one cleared by Joel", side("D"), "cleared by you 13:30");
        expect("one saying no how, by its state", side("F"), "resolved 12:00");
        expect("one gone quiet", side("O"), "went quiet 13:00");

        // A look written again as it's done with, whole, with what it was.
        const opened = JSON.parse(Looks.rewritten(read.waiting[1], "opened", "opened", now));
        expect("a look opened, written whole", [opened.v, opened.id, opened.state, opened.how,
            opened.resolvedAt, opened.title, opened.target, opened.since, opened.file,
            opened.words],
            [1, "B", "opened", "opened", "2026-11-08T14:00:00.000Z", "Review the change",
                "https://github.com/o/r/pull/1", undefined, undefined, undefined]);
        // The to-do daemon writes it the same, in its own key order and
        // at its own moment, which says nothing new of the look.
        const shown = Looks.rewritten(read.waiting[1], "cleared", "cleared", now);
        const written = (changes) => {
            const one = JSON.parse(shown);
            const told = {};
            for (const key of Object.keys(one).reverse())
                told[key] = one[key];
            return JSON.stringify(Object.assign(told, { resolvedAt: "2026-11-08T14:00:00.012Z" },
                changes));
        };
        expect("a look the daemon settled as shown is alike, written its own way",
            Looks.settledAlike(shown, written({})), true);
        expect("one it settled another way is not",
            Looks.settledAlike(shown, written({ how: "opened" })), false);
        expect("nor one whose session wrote it anew",
            Looks.settledAlike(shown, written({ title: "Review it again" })), false);
        expect("nor one with a word more", Looks.settledAlike(shown, written({ ask: "Why?" })),
            false);
        expect("nor what can't be read", Looks.settledAlike(shown, "{"), false);
        // The cell a look naming none is led by (Looks.js's cellNamed) is
        // never written as its own, as the daemon writes none.
        const unnamed = Object.assign({}, read.waiting[1], { cell: undefined,
            session: "01a1dd5c-1372-7422-ab6f-f984e1921aab" });
        expect("a look naming no cell is written naming none",
            "cell" in JSON.parse(Looks.rewritten(unnamed, "cleared", "cleared", now)), false);
        expect("a cell the look names is written as its own",
            JSON.parse(Looks.rewritten(Object.assign({}, unnamed, { cell: "BBBBBB" }),
                "cleared", "cleared", now)).cell, "BBBBBB");
        const offered = Looks.rewritten(choosing, "cleared", "cleared", now);
        const reordered = JSON.parse(offered);
        // Qt's engine has no Object.fromEntries, so each is turned by hand.
        const turned = choice => {
            const back = {};
            for (const key of Object.keys(choice).reverse())
                back[key] = choice[key];
            return back;
        };
        reordered.choices = reordered.choices.map(choice =>
            choice === null || typeof choice !== "object" ? choice : turned(choice));
        expect("its choices' keys ordered otherwise, it's alike all the way down",
            Looks.settledAlike(offered, JSON.stringify(reordered)), true);

        // The to-dos Joel said were done, newest first, and none
        // he put off or that still waits.
        const identity = each => `${each.quest}:${each.id}`;
        const asked = [{ quest: "Q", id: "1" }, { quest: "Q", id: "2" }, { quest: "Q", id: "3" },
            { quest: "Q", id: "4" }];
        expect("the items done, newest first", ForYou.settledItems(asked,
            { done: { "Q:1": now - hour, "Q:2": now - 30 * 60 * 1000 },
                notNow: { "Q:3": { said: "", at: now } } }, identity)
            .map(one => [one.item.id, one.resolved]),
        [["2", now - 30 * 60 * 1000], ["1", now - hour]]);

        // What an item's owner said of it, as its drawer's facts say it:
        // a fact for each, "" where nothing says it (VKCF3Z, 2026-11-08).
        const ownSay = {
            moment: "{day} {time}",
            // When.js's day, its date where it isn't today's, in UTC here.
            day: (at, today) => new Date(at).toISOString().slice(0, 10)
                === new Date(today).toISOString().slice(0, 10) ? ""
                : `${new Date(at).getUTCDate()} Nov`,
            time: at => new Date(at).toISOString().slice(11, 16)
        };
        const owned = { quest: "QEST-1", deadline: "2026-11-08T15:00:00Z",
            at: "2026-11-09T09:30:00Z", where: { machine: "harbour" },
            owner: { address: "8IDU4E" },
            doneWhen: { check: "test -e /run/booted-system/sw/bin/ok" } };
        const figures = (item, told) => ForYou.figures(item,
            Object.assign({ now, window: "" }, told ?? {}), ownSay);
        const later = Object.assign({}, owned, { deadline: "2026-11-12T15:00:00Z" });
        // Later's rows aren't weighed, so their side says what they wait
        // for, never the deadline, even blocking nothing (Y2YBTS).
        expect("due for one under Later, days off, blocking nothing",
            figures(later).due, "12 Nov 15:00");
        expect("no due while the side says the deadline",
            figures(later, { sideSaysDue: true }).due, "");
        expect("no due while the weight says it, within the day", figures(owned).due, "");
        expect("set for another day, by its day", figures(owned).setFor, "9 Nov 09:30");
        expect("no deadline, no due", figures({}).due, "");
        expect("a moment as For You says each, today's its time alone", [
            ForYou.moment("2026-11-08T15:00:00Z", now, ownSay),
            ForYou.moment("2026-11-09T09:30:00Z", now, ownSay),
            ForYou.moment(null, now, ownSay)
        ], ["15:00", "9 Nov 09:30", ""]);
        expect("the machine as its owner names it", figures(owned).machine, "harbour");
        expect("where, the window it's done in", figures(owned, { window: "pi \u00b7 core" })
            .where, "pi \u00b7 core");
        expect("where, nowhere with no window open", figures(owned).where, "");
        expect("its owner's address, as written", figures(owned).address, "8IDU4E");
        expect("its check's command, as written", figures(owned).check,
            "test -e /run/booted-system/sw/bin/ok");
        expect("a session, how its quest stands said only where it isn't active",
            [ForYou.sessionSaid("pi \u00b7 core", "active"),
                ForYou.sessionSaid("pi \u00b7 core", "paused"),
                ForYou.sessionSaid("pi \u00b7 core", undefined), ForYou.sessionSaid("", "paused")],
            ["pi \u00b7 core", "pi \u00b7 core \u00b7 paused", "pi \u00b7 core", ""]);
        // What a look points at, short enough for one line, its whole
        // address in the drawer's nerdy bits (Y2YBTS, 2026-11-12: "i hate
        // gross line wraps").
        const pointing = { review: "{at} review", diff: "{at} diff" };
        expect("a change reads as its repository and number",
            [ForYou.pointsAt("pr", "https://github.com/quay/wharf/pull/2396409", pointing),
                ForYou.pointsAt("pr", "https://github.com/quay/wharf/pull/2396409/files",
                    pointing),
                ForYou.pointsAt("diff", "https://github.com/quay/wharf/pull/12/files", pointing)],
            ["wharf#2396409 review", "wharf#2396409 review", "wharf#12 diff"]);
        expect("a page reads as its site and its last step",
            [ForYou.pointsAt("page", "http://sites.localhost:8484/web/", pointing),
                ForYou.pointsAt("page", "https://example.org/a/b/report.html?x=1#top", pointing),
                ForYou.pointsAt("page", "https://example.org", pointing)],
            ["sites.localhost:8484/web", "example.org/report.html", "example.org"]);
        expect("a file reads as its name, and nothing as nothing",
            [ForYou.pointsAt("diff", "/home/skiff/notes/plan.md", pointing),
                ForYou.pointsAt("page", "", pointing)],
            ["plan.md diff", ""]);
        expect("one a person says is done has no check",
            figures({ doneWhen: { by: "person" } }).check, "");

        // Its mark: For You's own tray, never the person with a clock its
        // to-dos wear, emptied only when it holds nothing now or later
        // (VKCF3Z, 2026-11-08).
        expect("its mark holding one now", ForYou.markOf(1, 0), "forYou");
        expect("its mark holding only later", ForYou.markOf(0, 2), "forYou");
        expect("its mark holding nothing", ForYou.markOf(0, 0), "forYouEmpty");
        expect("never its to-dos' mark", [ForYou.markOf(0, 0), ForYou.markOf(3, 1)]
            .includes("waitsOnJoel"), false);

        // What other sources give For You (ForYou.js's given), as
        // Passwords gives its one to-do for what its last check found: each
        // to do weighed beside the rest, each done kept for History, and a
        // source giving nothing, or something neither, left out.
        const todo = { row: { name: "Change the Passwords the Check Found" },
            thing: { kind: "todo", since: now - 7 * hour, takes: 45, ready: true } };
        const clear = { row: { name: "Change the Passwords the Check Found" },
            done: { how: "checked clear", at: now - hour } };
        const sources = [{ forYou: [todo] }, {}, { forYou: null },
            { forYou: [clear, { row: { name: "neither" } }, null] }, null];
        const gathered = ForYou.given(sources);
        expect("those to do, gathered from every source", gathered.waiting.map(one =>
            one.row.name), ["Change the Passwords the Check Found"]);
        expect("those done, with how and when", gathered.done.map(one => [one.row.name,
            one.done.how, one.done.at]), [["Change the Passwords the Check Found",
            "checked clear", now - hour]]);
        expect("a done one's time, read from an ISO time", ForYou.given([{ forYou: [{
            row: {}, done: { how: "", at: "2026-11-08T13:00:00Z" } }] }]).done[0].done.at,
        now - hour);
        expect("no sources give nothing", ForYou.given(undefined), { waiting: [], done: [] });
        // A thing to try waits a day from when it landed, then
        // goes to History as not tried (VKCF3Z, 2026-11-12: 265 waited,
        // every one a day or older, stepped into 3 times in a week).
        const tries = [{ forYou: [
            { row: { name: "stale" }, thing: { kind: "try", since: now - 25 * hour } },
            { row: { name: "fresh" }, thing: { kind: "try", since: now - hour } },
            { row: { name: "to do" }, thing: { kind: "todo", since: now - 25 * hour } }
        ] }];
        const tried = ForYou.given(tries, now, "not tried");
        expect("a try past a day waits no more, a to-do stays", tried.waiting.map(one =>
            one.row.name), ["fresh", "to do"]);
        expect("and is in History as not tried, a day after it landed", tried.done.map(one =>
            [one.row.name, one.done.how, one.done.at]), [["stale", "not tried", now - hour]]);
        expect("with no time given, every try waits", ForYou.given(tries).waiting.length, 3);
        // Ready to do and waiting seven hours, the to-do weighs less than a
        // session waiting on Joel, which blocks, and more than a look.
        const passwords = ForYou.weigh(todo.thing, now).weight;
        expect("the passwords to-do's weight", passwords, 20 + 10 + 15);
        expect("weighed beside the rest", ForYou.ordered([
            { name: "look", weight: ForYou.weigh({ kind: "look", since: now - 7 * hour },
                now).weight },
            { name: "passwords", weight: passwords },
            { name: "session", weight: ForYou.weigh({ kind: "todo", blocks: 1, since: now },
                now).weight }
        ]).map(one => one.name), ["session", "passwords", "look"]);

        // How many each menu holds, as For You's own row on Now says it, in
        // the menus' order, Later and History never (O3RDTN's design, ruled
        // by VV0WMB, 2026-12-18): its first figure is the one number the
        // bar, the tray and the portal say, so it never gives way; short of
        // room of interest goes first, then important.
        const menuWords = { needYou: "{count} need you", needsYou: "{count} needs you",
            important: "{count} important", ofInterest: "{count} of interest" };
        const menus = counts => ForYou.menusRun(counts, menuWords);
        expect("every menu that holds something, the first never giving way",
            menus({ needs: 3, important: 2, interest: 14 })
                .map(item => [item.said, item.keep, item.stays === true]),
            [["3 need you", 3, true], ["2 important", 2, false], ["14 of interest", 1, false]]);
        expect("one alone needs him",
            menus({ needs: 1, important: 1, interest: 1 }).map(item => item.said),
            ["1 needs you", "1 important", "1 of interest"]);
        expect("a menu holding none is left out with its break, never said as 0",
            menus({ needs: 3, important: 0, interest: 14 }).map(item => item.said),
            ["3 need you", "14 of interest"]);
        expect("nothing needing him, the same run less its first figure",
            menus({ needs: 0, important: 2, interest: 14 }).map(item => [item.said, item.keep]),
            [["2 important", 2], ["14 of interest", 1]]);
        expect("a menu not given counts none", menus({ interest: 2 }).map(item => item.said),
            ["2 of interest"]);
        expect("Later and History are never said",
            menus({ needs: 2, later: 4, history: 9 }).map(item => item.said), ["2 need you"]);
        expect("nothing in the three, nothing said",
            menus({ needs: 0, important: 0, interest: 0, later: 2 }), []);

        // What For You's drawer names as its heaviest.
        const lead = [{ said: "Answer the ask", keep: 1 }, { said: "2 min", keep: 2 },
            { said: "2 more", keep: 3 }];
        expect("what needs Joel by its title and minutes, never how many more",
            ForYou.heaviest(lead, "Read the plan"), "Answer the ask \u00b7 2 min");
        expect("one with no minutes by its title", ForYou.heaviest(lead.slice(0, 1), ""),
            "Answer the ask");
        expect("nothing to do, the heaviest of what might interest him",
            ForYou.heaviest([], "Read the plan"), "Read the plan");
        expect("nothing of either, none", ForYou.heaviest([], undefined), "");

        // History's drawer, a place's, saying what its row can't: how many
        // it keeps of each source, since its side counts them all
        // (docs/design.md, Every Row Says a Little More; seen with none on
        // 27 Nov).
        const keptOf = [{ name: "To-Dos", count: 3 }, { name: "Looks", count: 0 },
            { name: "Mail", count: 12 }, { name: "Desktop", count: 862 }];
        expect("History's drawer: how many of each source, one keeping none left out",
            Drawers.historyDrawer("History", keptOf, "place"), { eyebrow: "place",
                title: "History", facts: [{ label: "To-Dos", value: "3" },
                    { label: "Mail", value: "12" }, { label: "Desktop", value: "862" }] });
        expect("History keeping none, none", Drawers.historyDrawer("History",
            [{ name: "Mail", count: 0 }, { name: "Slack", count: NaN }], "place"), null);
        // Two sources one word names, as Slack's own and its notices, are
        // one fact where the first stands, and one named nothing says
        // nothing.
        expect("History's sources of one name, one fact; one named nothing, left out",
            Drawers.historyDrawer("History", [{ name: "Slack", count: 2 },
                { name: "Mail", count: 1 }, { name: "", count: 4 }, { name: "Slack", count: 5 }],
            "place"), { eyebrow: "place", title: "History",
                facts: [{ label: "Slack", value: "7" }, { label: "Mail", value: "1" }] });

        // A row another source gives that Joel took out stays out while it
        // says what it did then, and is back once it says something new:
        // rows he couldn't remove stood at For You's top (Joel, 2026-12-06).
        const breached = { key: "passwords:todo", name: "Change Passwords", side: "3 breached" };
        const worse = Object.assign({}, breached, { side: "4 breached" });
        const secret = { key: "ask:7", name: "Release a Secret", forYou: { says: "ask:7" } };
        const out = Gone.taken(Gone.taken({}, breached), secret);
        expect("a row taken out is out", [Gone.isGone(out, breached), Gone.isGone(out, secret)],
            [true, true]);
        expect("one saying something new at its side is not", Gone.isGone(out, worse), false);
        expect("one saying what it is itself stays out though its name is hidden",
            Gone.isGone(out, Object.assign({}, secret, { name: "Hidden" })), true);
        expect("nor is one never taken out, or one with no key",
            [Gone.isGone(out, { key: "sound:offer", name: "Choose by Ear" }),
                Gone.isGone(Gone.taken(out, { name: "Keyless" }), { name: "Keyless" })],
            [false, false]);
        expect("what the sources give is without those taken out, the done as they were",
            Gone.without({ waiting: [{ row: breached }, { row: worse }, { row: secret }],
                done: [{ row: breached }] }, out),
            { waiting: [{ row: worse }], done: [{ row: breached }] });
        expect("one whose row says something else now is let go; one not given is kept",
            Object.keys(Gone.standing(out, [worse])), ["ask:7"]);
        expect("and one given as it was stands", Gone.standing(out, [breached, secret]), out);
        expect("u puts one back", Object.keys(Gone.putBack(out, breached)), ["ask:7"]);
        expect("the file is read back as it was written", Gone.read(JSON.stringify(out)), out);
        expect("and a file that isn't one, or holds other than words, gives none",
            [Gone.read("{"), Gone.read("[1]"), Gone.read("null"), Gone.read("{\"a\":7}")],
            [{}, {}, {}, {}]);
        expect("a row with an ending of its own is told from one with none",
            [Gone.endsItself({ act: "ending" }, []), Gone.endsItself({}, [{ act: "ending" }]),
                Gone.endsItself({}, [{ act: "copy" }]), Gone.endsItself({}, undefined)],
            [true, true, false, false]);
        // A row that holds rows is taken out by the names of what it held:
        // out while it holds nothing that wasn't there. A kind's is back
        // holding only what arrives that wasn't, what he took out staying
        // out; one that is a single thing is back whole and let go then,
        // so it can't go out again as that one leaves.
        const agents = "on:waitingOnYou:kind:agent";
        const toRead = "on:waitingOnYou:kind:read";
        const folded = Gone.heldTaken(out, agents, ["want:A:question:1", "item:Sign In"]);
        expect("a row holding rows is out while it holds what it did, or less of it",
            [Gone.holdsOnly(folded, agents, ["item:Sign In", "want:A:question:1"]),
                Gone.holdsOnly(folded, agents, ["item:Sign In"])], [true, true]);
        expect("not once it holds one that wasn't there",
            Gone.holdsOnly(folded, agents, ["item:Sign In", "look:x"]), false);
        // A row that holds rows keeps each thing by its own name: a
        // session's ask is kept out by the record of asks he cleared
        // (WantsCleared.js), never by a row's, so one named here stands
        // for itself alone and neither his being at its session nor the
        // clock changes what a row holds.
        const stays = (gone, names) => names.map(name =>
            Gone.hiddenBy(gone, { [agents]: [name] })[name] === true);
        expect("a name a row kept stands for itself alone, and for no other ask of its "
            + "session",
            stays(folded, ["want:A:question:1", "want:A:question:2", "want:B:question:1"]),
            [true, false, false]);
        // A since is a time, with colons of its own.
        expect("a name says its session in capitals, the kind and since when",
            [Asks.wantNamed("a", "blocked", "2026-12-07T14:34:00.000Z"), Asks.wantNamed("a")],
            ["want:A:blocked:2026-12-07T14:34:00.000Z", "want:A::"]);
        // A question or an approval its session asks again says when it was first
        // asked: it has waited since then, where that is a time before this
        // asking's start.
        const askedAgain = first => ({ since: "2026-12-07T14:34:00.000Z", firstSince: first });
        expect("a question asked again has waited since it was first asked",
            Asks.waitedSince("question", askedAgain("2026-12-07T13:40:00.000Z")),
            "2026-12-07T13:40:00.000Z");
        expect("an approval said again has waited since it was first asked",
            Asks.waitedSince("approval", askedAgain("2026-12-07T13:40:00.000Z")),
            "2026-12-07T13:40:00.000Z");
        expect("a first asking that is no earlier time, or on another kind, is its start's",
            [["question", "2026-12-07T14:34:00.000Z"], ["question", "2026-12-07T15:00:00.000Z"],
                ["question", "an hour ago"], ["question", 1796650800000], ["question", null],
                ["question", undefined], ["blocked", "2026-12-07T13:40:00.000Z"]]
                .map(([kind, first]) => Asks.waitedSince(kind, askedAgain(first))),
            Array(7).fill("2026-12-07T14:34:00.000Z"));
        expect("an ask that says no start has waited since none",
            [Asks.waitedSince("question", { since: "" }), Asks.waitedSince("question", undefined),
                Asks.waitedSince("question", { firstSince: "2026-12-07T13:40:00.000Z" })],
            [null, null, null]);
        // A choice whose pick bids of a post in his name says its change and whether it
        // posts: read as the daemon reads it, and unread, which the daemon refuses, where
        // either is out of shape.
        const change = "https://example.test/pull/7";
        const bids = (said, mode) => ({ value: "v", label: "Looks Fine to Me",
            description: "nothing is posted", bid: { change: said, mode: mode } });
        expect("a choice bids the change and mode it says, and nothing where it says no bid",
            [Asks.bidOf(bids(change, "post")), Asks.bidOf(bids(change, "decline")),
                Asks.bidOf({ value: "v" }), Asks.bidOf({ value: "v", bid: null }),
                Asks.bidOf(undefined)],
            [{ change: change, mode: "post" }, { change: change, mode: "decline" },
                null, null, null]);
        expect("a bid of a mode a row doesn't take, or of a change that is none, blank at an "
            + "end, too long or holds a control character, is unread",
            [bids(change, "show"), bids(change, undefined), bids("", "post"),
                bids(` ${change}`, "post"), bids("c".repeat(301), "post"),
                bids("a\nb", "post"), bids(7, "post"), { value: "v", bid: "post" },
                { value: "v", bid: false }].map(one => Asks.bidOf(one)),
            Array(9).fill(false));
        expect("a change of three hundred letters is bid whole",
            Asks.bidOf(bids("c".repeat(300), "post")).change.length, 300);
        // A bid may name the showing its row shows by that showing's mark, sixty-four
        // lower-case hex letters, which his pick says back with it; a showing said any
        // other way leaves the whole bid unread, as the daemon reads one.
        const showingMark = "0123456789abcdef".repeat(4);
        const bidsOn = showing => ({ value: "v",
            bid: { change: change, mode: "post", showing: showing } });
        expect("a bid that names its showing by a mark of sixty-four hex letters is read "
            + "with it",
            Asks.bidOf(bidsOn(showingMark)),
            { change: change, mode: "post", showing: showingMark });
        expect("a bid whose showing is a letter short or long, in capitals, no hex, no text, "
            + "null or a list is unread",
            [showingMark.slice(1), `${showingMark}0`, showingMark.toUpperCase(),
                `g${showingMark.slice(1)}`, 7, null, [showingMark]]
                .map(one => Asks.bidOf(bidsOn(one))),
            Array(7).fill(false));
        // Its row says it in the launcher's words alone: a session writes its label and
        // what follows it, and could word a post as a no.
        const bidSaid = { bidPost: "Post", bidDecline: "Don't", bidPosts: "posts on {change}",
            bidDeclines: "nothing on {change}" };
        const posts = Asks.bidWorded(bids(change, "post"), bidSaid);
        const declines = Asks.bidWorded(bids("$& {change}", "decline"), bidSaid);
        expect("a choice that bids is said in the launcher's words, its change at its side, "
            + "and none of its session's label or of what its session says follows it",
            [posts.label, posts.side, posts.follows, posts.description, posts.value,
                declines.label, declines.side, declines.follows],
            ["Post", change, `posts on ${change}`, `posts on ${change}`, "v",
                "Don't", "$& {change}", "nothing on $& {change}"]);
        const plain = { value: "v", label: "Carry On", description: "it carries on" };
        const unread = bids(change, "show");
        expect("a choice that bids nothing, and one whose bid is unread, are said as they are",
            [Asks.bidWorded(plain, bidSaid) === plain, Asks.bidWorded(unread, bidSaid) === unread],
            [true, true]);
        // An answer is held to the thing its want names: one its session asks beside its
        // first where it names that one's, else its first, as the daemon finds it.
        const firstOf = { answers: { want: "w-first" },
            also: [{ answers: null }, { answers: { want: "w-beside" } }] };
        expect("an answer is held to the thing its want names, beside its first or the first",
            [Asks.answersTo(firstOf, "w-beside") === firstOf.also[1],
                Asks.answersTo(firstOf, "w-first") === firstOf,
                Asks.answersTo(firstOf, "w-gone") === firstOf,
                Asks.answersTo(firstOf, undefined) === firstOf,
                Asks.answersTo({ answers: { want: "w-first" } }, "w-beside")?.answers.want,
                Asks.answersTo(null, "w-first")],
            [true, true, true, true, "w-first", null]);
        // A want's record says the machine its session lives on only where this machine
        // hears of that session through another's node, and nothing else is read as one.
        expect("a want says the machine its session lives on where it is only heard of here",
            [Asks.livesOn({ relayedFrom: "kestrel" }), Asks.livesOn({ relayedFrom: 3 }),
                Asks.livesOn({ answers: null }), Asks.livesOn(null), Asks.livesOn(undefined)],
            ["kestrel", "", "", "", ""]);
        // A look a session raised beside what it leads with is read as its want is: its
        // session as led by that look, saying so, which LookWants.js reads a look from.
        const asksTwo = { address: "A", presence: { wants: { kind: "question", since: "s1" },
            wanting: [{ kind: "question", since: "s1" }, { kind: "approval", since: "s2" }] } };
        const ledNow = Asks.ledByLook(asksTwo);
        expect("a session that raised a look beside what it leads with reads as led by that "
            + "look, and says so; one leading with it, or with none standing, does not",
            [ledNow?.presence.wants.since, ledNow?.besides, ledNow?.address,
                asksTwo.presence.wants.since, Asks.ledByLook({ address: "A", presence: {
                    wants: asksTwo.presence.wanting[1], wanting: asksTwo.presence.wanting } }),
                Asks.ledByLook({ address: "A", presence: { wants: { kind: "question" } } }),
                Asks.ledByLook(null)],
            ["s2", true, "A", "s1", null, null, null]);
        // A thing the daemon still serves that its session's presence, listing everything
        // standing, lists no more is no row: the record trails the presence for a moment.
        const servedYet = [{ beside: true, known: "A approval@2", wants: "approval",
            since: "s2" }];
        expect("a thing beside that its presence lists as standing no more makes no row, one "
            + "it lists does, and so does one of a presence that lists nothing standing",
            [Asks.beside(servedYet, { wants: asksTwo.presence.wants,
                wanting: [asksTwo.presence.wanting[0]] }).length,
                Asks.beside(servedYet, asksTwo.presence).length,
                Asks.beside(servedYet, { wants: asksTwo.presence.wants }).length],
            [0, 1, 1]);
        expect("nor holding nothing, nor one he never took out, nor a given row's words",
            [Gone.holdsOnly(folded, agents, []), Gone.holdsOnly(folded, toRead, ["look:x"]),
                Gone.holdsOnly(out, breached.key, [breached.name, breached.side])],
            [false, false, false]);
        expect("he took one out only once he has", [Gone.anyHeld(out), Gone.anyHeld(folded)],
            [false, true]);
        expect("what it holds is left out, and what another row holds is not",
            Gone.hiddenBy(folded, { [agents]: ["item:Sign In"], [toRead]: ["look:x"] }),
            { "item:Sign In": true });
        expect("holding one that wasn't there, what he took out is left out still",
            Gone.hiddenBy(folded, { [agents]: ["item:Sign In", "look:x", "want:A:question:9"] }),
            { "item:Sign In": true });
        expect("and a kind's row is never let go by what arrives in it",
            Gone.heldStanding(folded, { [agents]: ["item:Sign In", "look:x"] }), folded);
        // Taken out again holding what arrived, it keeps both: only what
        // wasn't there is new to it.
        const widened = Gone.heldTaken(folded, agents, ["item:Sign In", "look:x"]);
        expect("taken out again, the row keeps what it held beside what arrived",
            Gone.heldThen(widened, agents), ["want:A:question:1", "item:Sign In", "look:x"]);
        const lookNames = Array.from({ length: 250 }, (_one, at) => `look:n${at}`);
        const keptRead = Gone.heldTaken({}, toRead, lookNames);
        const fewer = Gone.heldThen(Gone.heldTaken(keptRead, toRead, ["look:z"]), toRead);
        expect("a kind's row keeps all it holds, and of what it holds no more the newest "
            + "two hundred, however much it holds",
            [Gone.heldThen(Gone.heldTaken(keptRead, toRead, lookNames.concat(["look:z"])),
                toRead).length, fewer.length, fewer[0], fewer.pop(),
                Gone.heldThen(Gone.heldTaken(keptRead, toRead, ["look:n0", "look:z"]),
                    toRead)[200]],
            [251, 201, "look:n50", "look:z", "look:n0"]);
        expect("u puts back what that d took: the row as it was kept, or not at all",
            [Gone.heldUntaken(widened, agents, folded[agents], widened[agents]),
                Gone.anyHeld(Gone.heldUntaken(folded, agents, undefined, folded[agents]))],
            [folded, false]);
        // Links put back what a d kept or what it kept before: u gives
        // back nothing he asked for by its link, and leaves no record
        // that keeps nothing.
        const linked = Gone.heldTaken(out, toRead, ["look:a"]);
        const relinked = Gone.heldTaken(linked, toRead, ["look:a", "look:b"]);
        const unlinked = Gone.heldBack(relinked, toRead, "look:a");
        expect("u after links put back what the row kept leaves it kept no more",
            [Gone.heldUntaken(Gone.heldBack(unlinked, toRead, "look:b"), toRead,
                linked[toRead], relinked[toRead]),
                Gone.heldUntaken(unlinked, toRead, linked[toRead], relinked[toRead])],
            [out, out]);
        // A thing that ended is kept no more, so the same id listed again
        // is one that wasn't there: a to-do or a look its source lists no
        // more, whole read after whole read for half a minute. A session's
        // ask, one shown as a look too, a look its presence says stands
        // (LookStands.js) and the names of a source that says nothing of
        // its read are never let go so.
        const endedOut = Gone.heldTaken(Gone.heldTaken(out, toRead,
            ["look:a", "look:b", "look:want:A:question", "look:stood:A:x"]),
            agents, ["item:Sign In", "want:A:question:1", "given:try:7", "notice:4"]);
        const sourceLists = { "look:": ["look:b"], "item:": ["item:Other"] };
        const unlistedAt = Gone.heldEnded(endedOut, sourceLists, {}, 1000);
        const notYet = Gone.heldEnded(endedOut, sourceLists, unlistedAt.absent, 30999);
        const endedBy = Gone.heldEnded(endedOut, sourceLists, notYet.absent, 31000);
        expect("a name its source lists no more for half a minute of whole reads is kept no "
            + "more, the rest kept",
            [unlistedAt.gone === endedOut, unlistedAt.absent, notYet.gone === endedOut,
                Gone.heldThen(endedBy.gone, toRead), Gone.heldThen(endedBy.gone, agents),
                endedBy.absent],
            [true, { "look:a": 1000, "item:Sign In": 1000 }, true,
                ["look:b", "look:want:A:question", "look:stood:A:x"],
                ["want:A:question:1", "given:try:7", "notice:4"], {}]);
        // Listed again meanwhile, the wait begins anew; a source not
        // listed, its read not whole, ends nothing; one listed as holding
        // nothing ends each name of its, the rest of the record kept.
        const relisted = Gone.heldEnded(endedOut, { "look:": ["look:a", "look:b"],
            "item:": ["item:Sign In"] }, unlistedAt.absent, 31000);
        const nothingListed = Gone.heldEnded(endedOut, { "look:": [] },
            unlistedAt.absent, 99000);
        expect("listed again, or its source not listed, a name is kept; a source listed as "
            + "holding nothing ends its names alone; a row left keeping nothing is kept no "
            + "more",
            [relisted.gone === endedOut, relisted.absent,
                Gone.heldEnded(endedOut, {}, unlistedAt.absent, 99000).gone === endedOut,
                Gone.heldThen(nothingListed.gone, toRead),
                Gone.heldThen(nothingListed.gone, agents).length, nothingListed.absent,
                toRead in Gone.heldEnded(Gone.heldTaken(out, toRead, ["look:a"]),
                    { "look:": [] }, { "look:a": 0 }, 30000).gone],
            [true, {}, true, ["look:b", "look:want:A:question", "look:stood:A:x"], 4,
                { "look:b": 99000 }, false]);
        // What u gives back goes ahead of what stands, the older as it is.
        const dropped = Gone.heldTaken(keptRead, toRead, ["look:z"]);
        expect("u gives back what its d dropped past two hundred where it was, the oldest",
            Gone.heldUntaken(dropped, toRead, keptRead[toRead], dropped[toRead]), keptRead);
        expect("one thing asked for by its link is put back, the rest staying out",
            [Gone.heldThen(Gone.heldBack(widened, agents, "look:x"), agents),
                Gone.heldBack(Gone.heldTaken(out, toRead, ["look:x"]), toRead, "look:x"),
                Gone.heldBack(folded, agents, "look:zz"), Gone.heldBack(folded, toRead, "look:x")],
            [["want:A:question:1", "item:Sign In"], out, folded, folded]);
        expect("and stands while it holds what it did, or nothing now",
            [Gone.heldStanding(folded, { [agents]: ["item:Sign In"] }),
                Gone.heldStanding(folded, { [agents]: [] }), Gone.heldStanding(folded, {})],
            [folded, folded, folded]);
        expect("the rows given, taken out, are never let go by what a row holds",
            Gone.heldStanding(out, { [agents]: ["look:x"] }), out);
        expect("u puts the row back", Gone.anyHeld(Gone.putBack(folded, { key: agents })), false);
        expect("it's read back from its file as it was written, so it's out after a restart",
            Gone.holdsOnly(Gone.read(JSON.stringify(folded)), agents, ["item:Sign In"]), true);
        // One of Lately's rows is out of For You by its source's critical
        // notices the same way: while none is there that wasn't, and let go
        // once one is.
        const desk = Gone.latelyKey("desktop");
        const latelyOut = Gone.heldTaken({}, desk, ["1"]);
        expect("one of Lately's rows is out while it holds no critical notice that wasn't there",
            [Gone.anyLately(latelyOut), Gone.anyLately(folded), Gone.anyHeld(latelyOut),
                Gone.holdsOnly(latelyOut, desk, ["1"]), Gone.holdsOnly(latelyOut, desk, ["1", "2"]),
                Gone.holdsOnly(latelyOut, Gone.latelyKey("mail"), ["1"])],
            [true, false, false, true, false, false]);
        expect("and is let go once it holds one that wasn't, kept while it holds none",
            [Gone.heldStanding(latelyOut, { [desk]: ["1", "2"] }),
                Gone.heldStanding(latelyOut, { [desk]: [] })], [{}, latelyOut]);
        // Sessions to Reopen is out by the sessions it held, as the one
        // item it is, and let go the same way.
        const reopening = Gone.reopenKey();
        const reopenOut = Gone.heldTaken({}, reopening, ["s-boot", "s-carried"]);
        expect("Sessions to Reopen is out while it holds no session that wasn't there, as one item",
            [Gone.anyHeld(reopenOut), Gone.holdsOnly(reopenOut, reopening, ["s-carried"]),
                Gone.holdsOnly(reopenOut, reopening, ["s-carried", "s-new"]),
                Gone.hiddenBy(reopenOut, { [reopening]: ["s-carried"] }),
                Gone.hiddenBy(reopenOut, { [reopening]: ["s-new"] }),
                Gone.hiddenBy(reopenOut, { [reopening]: ["s-carried", "s-new"] }),
                Gone.heldStanding(reopenOut, { [reopening]: ["s-carried", "s-new"] }),
                Gone.heldThen(Gone.heldTaken(reopenOut, reopening, ["s-new"]), reopening)],
            [true, true, false, { [Gone.reopenItem()]: true }, {}, {}, {}, ["s-new"]]);
        const ferry = at => ({ id: "s-a", carried: { from: "far", at: at } });
        expect("a session to reopen is named by its id and the offer it came in: the boot "
            + "that left it, or when it was carried here, given back, or cut from its window",
            [Gone.reopenNamed({ id: "s-a" }, "b1"), Gone.reopenNamed({ id: "s-a" }, "b2"),
                Gone.reopenNamed(ferry("1"), "b1"), Gone.reopenNamed(ferry("2"), "b1"),
                Gone.reopenNamed({ id: "s-a", released: { from: "host", at: "3" } }, "b1"),
                Gone.reopenNamed({ id: "s-a", shut: { from: "room", at: "4" } }, "b1"),
                Gone.reopenNamed({ id: "s-a", shut: { from: "room", at: "5" } }, "b1")],
            ["s-a boot b1", "s-a boot b2", "s-a apart 1", "s-a apart 2", "s-a apart 3",
                "s-a apart 4", "s-a apart 5"]);
        // A critical notice is kept by its id, when it came and when it was
        // last raised, so one said again in place is itself, and one raised
        // again, another id, or one a store begun afresh gives its id again,
        // is one that wasn't there. Its words are never kept.
        const battery = { id: 7, at: "2026-12-07T10:00:00Z", summary: "Battery at 10%", body: "" };
        const batteryOut = Gone.heldTaken({}, desk, [Gone.noticeNamed(battery)]);
        const stillOut = said => Gone.holdsOnly(batteryOut, desk,
            [Gone.noticeNamed(Object.assign({}, battery, said))]);
        expect("a critical notice is itself read or said again in place, and one that wasn't "
            + "there raised again, under another id or come at another time; its name holds "
            + "none of its words",
            [stillOut({ read: false }), stillOut({ summary: "Battery at 2%", body: "Plug in." }),
                stillOut({ raisedAt: "2026-12-07T10:05:00Z" }), stillOut({ id: 8 }),
                stillOut({ at: "2026-12-09T08:00:00Z" }),
                /Battery|Plug/.test(Gone.noticeNamed(Object.assign({}, battery,
                    { body: "Plug in." })))],
            [true, true, false, false, false, false]);
        const heldItem = (is, weight) => ({ is: is, weight: weight });
        const heldBands = { all: [heldItem("item:Sign In", 5), heldItem("want:A:question:1", 3),
                heldItem("item:Say Yes", 1)],
            due: [heldItem("look:d", 2), heldItem("look:e", 2)],
            interest: [heldItem("look:x", 0), heldItem("look:y", 0)] };
        const bandsNamed = shown => [Object.keys(shown).sort().join(" ")].concat(
            ["all", "due", "interest"].map(band =>
                `${band}: ${(shown[band] ?? []).map(one => one.is).join(" ")}`));
        expect("the bands are the same ones while nothing is left out",
            Gone.shown(heldBands, {}) === heldBands, true);
        expect("and without what is, each menu's in its order, and no band but the menus'",
            bandsNamed(Gone.shown(heldBands,
                { "item:Sign In": true, "look:y": true, "look:e": true })),
            ["all due interest", "all: want:A:question:1 item:Say Yes", "due: look:d",
                "interest: look:x"]);
        // What an older record keeps of rows For You holds no more crosses
        // the change with him (Y2YBTS, 2026-12-18: nothing he took out
        // comes back to him by an update). What a dd on Agents, To Look At,
        // To Try or To Read took out is his to find in Later, saved, and
        // each critical notice a dd on Desktop's or Slack's row hid stands
        // cleared from For You by the name its own entry is cleared by,
        // nothing read. Sessions to Reopen and the rows other sources give
        // are kept as they were.
        const raised = { id: 9, at: 1765101600000, raisedAt: 1765101900000 };
        const older = Object.assign({}, batteryOut, {
            [Gone.agentsKey()]: JSON.stringify(["item:Left"]),
            "on:waitingOnYou:kind:look": JSON.stringify(["look:x", "look:y"]),
            "on:waitingOnYou:kind:try": JSON.stringify(["given:agent:try:Portal"]),
            "on:waitingOnYou:kind:read": JSON.stringify(["look:z"]),
            [Gone.latelyKey("slack")]: JSON.stringify([Gone.noticeNamed(raised)]),
            [Gone.reopenKey()]: JSON.stringify(["s-1 boot 4"]),
            "passwords:todo": "[\"Change Passwords\",\"3 breached\"]" });
        const crossed = Gone.carried(older);
        expect("an older record's rows that hold rows no more are carried: what a kind's row "
            + "held into Later, each critical notice as cleared, the rest kept as it was",
            [crossed?.later, crossed?.cleared, Object.keys(crossed?.gone ?? {})],
            [["item:Left", "look:x", "look:y", "given:agent:try:Portal", "look:z"],
                [Asks.noticeNamed(battery), Asks.noticeNamed(raised)],
                [Gone.reopenKey(), "passwords:todo"]]);
        const justReopen = { [Gone.reopenKey()]: JSON.stringify(["s-1 boot 4"]) };
        expect("a record holding none of those is the same record, nothing carried",
            [Gone.carried(justReopen)?.gone === justReopen, Gone.carried(justReopen)?.later,
                Gone.carried(justReopen)?.cleared, Gone.carried(undefined)?.later],
            [true, [], [], []]);
        expect("a record out of shape under one of those keys carries nothing and is let go",
            [Gone.carried({ "on:waitingOnYou:kind:look": "not names" })?.later,
                Object.keys(Gone.carried({ "on:waitingOnYou:kind:look": "not names" })?.gone
                    ?? { kept: true })],
            [[], []]);
        // A look he read that waits only on its session left his list at
        // that press, kept under the row that held it: it stays out under
        // the looks' own key and is never Later's, since he read it and
        // saved nothing. A record keeping those alone is left as it is.
        const readLooks = ["look:want:AAAAAA:question:1", "look:stood:s-1:9 ~0123456789ab"];
        const withRead = Gone.carried({
            "on:waitingOnYou:kind:read": JSON.stringify([readLooks[1], "look:z"]),
            "on:waitingOnYou:kind:look": JSON.stringify(["look:x", readLooks[0]]) });
        expect("the looks he read stay out under their own key, and the rest is Later's",
            [withRead.later, Object.keys(withRead.gone),
                Gone.heldThen(withRead.gone, Gone.looksReadKey()),
                Gone.readOut(withRead.gone,
                    ["look:x", readLooks[0], "look:stood:s-1:9 ~ffffffffffff"])],
            [["look:z", "look:x"], [Gone.looksReadKey()], [readLooks[1], readLooks[0]],
                [readLooks[0]]]);
        const onlyRead = { [Gone.looksReadKey()]: JSON.stringify(readLooks) };
        expect("a record keeping only looks he read is the same record",
            Gone.carried(onlyRead).gone === onlyRead, true);
        expect("a look read is kept last and once, whichever stamp it was kept with",
            Gone.heldThen(Gone.lookRead(onlyRead, "look:stood:s-1:9 ~ffffffffffff"),
                Gone.looksReadKey()),
            [readLooks[0], "look:stood:s-1:9 ~ffffffffffff"]);
        expect("none read, none is out", Gone.readOut({}, ["look:x"]), []);
        stampsHold(expect);
        standsHold(expect);
        laterHolds(expect);
        clearsHold(expect);

        if (failures.length > 0) {
            for (const failure of failures)
                console.warn(failure);
            // Qt.exit only asks the engine to stop once this returns.
            Qt.exit(1);
            return;
        }
        console.info("For You weighs what needs Joel");
        Qt.exit(0);
    }
}
