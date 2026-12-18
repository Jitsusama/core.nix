// What Joel put off and what the bell rings for, run in Qt's own
// JavaScript engine, the one the shell runs it in. The `needs-you-is-true`
// check copies WantsLeft.js beside this file and runs
// `qml -platform offscreen wants-left.qml`. Each ask is a session's want
// as the agents daemon serves it, cut to what's read.
import QtQuick
import "WantsLeft.js" as WantsLeft

QtObject {
    // A case that throws ends the run as a failure, where qml would
    // otherwise stay up until the check's time ran out.
    Component.onCompleted: {
        try {
            run();
        } catch (error) {
            console.warn(`the cases threw: ${error}`);
            Qt.exit(1);
        }
    }

    // An ask Joel put off stays put off while its session stands on it,
    // however it writes its address and however often it raises it anew:
    // pi stamps a new beginning each time a session ends a turn wanting
    // him again, and what he took out of what needs him "stays gone"
    // (Joel, 2026-12-06). Neither the clock nor his having been to its
    // session brings it back: only what it asks being new does
    // (putOffIsShownByTheDaemonsSum).
    function putOffHolds(expect) {
        const ask = (known, wants, since) => ({ known: known, wants: wants, since: since });
        const first = ask("SKIFF approval 2026-12-06T21:00:00Z", "approval",
            "2026-12-06T21:00:00Z");
        const again = ask("SKIFF approval 2026-12-06T21:40:00Z", "approval",
            "2026-12-06T21:40:00Z");
        const other = ask("SKIFF question 2026-12-06T22:00:00Z", "question",
            "2026-12-06T22:00:00Z");
        const unnamed = ask("", "approval", "");
        const putAt = Date.parse("2026-12-06T21:10:00Z");
        const leftOff = WantsLeft.left({}, "skiff", first, putAt);
        expect("an ask put off is held by its session's address in capitals, with its kind "
            + "and when he put it off",
            leftOff,
            { SKIFF: { known: first.known, kind: "approval", at: putAt, mark: "", whole: "" } });
        const raisedAt = since => ask(`SKIFF approval ${since}`, "approval", since);
        expect("the same ask stays put off, and one of its kind raised anew, however often "
            + "and however long after he put it off, as one saying no time does: no clock "
            + "brings it back",
            [WantsLeft.isLeft(leftOff, "Skiff", first), WantsLeft.isLeft(leftOff, "SKIFF", again),
                WantsLeft.isLeft(leftOff, "SKIFF", raisedAt("2026-12-07T09:09:59Z")),
                WantsLeft.isLeft(leftOff, "SKIFF", raisedAt("2026-12-07T09:10:00Z")),
                WantsLeft.isLeft(leftOff, "SKIFF", raisedAt("")),
                WantsLeft.standing(leftOff, { SKIFF: raisedAt("2026-12-07T09:10:00Z") })],
            [true, true, true, true, true, leftOff]);
        // Which ask he put off one is held to be, by that ask's name:
        // the bell's line for an ask put off is counted by it, a few
        // names an ask (WantRaisings.js's wantHushed).
        expect("an ask held to be one he put off says which, by that one's name, and one "
            + "held to be none says none",
            [WantsLeft.leftAs(leftOff, "Skiff", first), WantsLeft.leftAs(leftOff, "SKIFF", again),
                WantsLeft.leftAs(leftOff, "SKIFF", other),
                WantsLeft.leftAs({}, "SKIFF", first), WantsLeft.leftAs(undefined, "SKIFF", first)],
            [first.known, first.known, "", "", ""]);
        const kindless = WantsLeft.left({}, "REEF", ask("REEF 1", "", first.since), putAt);
        expect("an ask of no kind is held to its name alone",
            [WantsLeft.isLeft(kindless, "REEF", ask("REEF 1", "", first.since)),
                WantsLeft.isLeft(kindless, "REEF", ask("REEF 2", "", first.since))],
            [true, false]);
        expect("an ask of another kind there is not, nor another session's, nor an unnamed one",
            [WantsLeft.isLeft(leftOff, "SKIFF", other), WantsLeft.isLeft(leftOff, "BUOY", first),
                WantsLeft.isLeft(leftOff, "SKIFF", unnamed),
                WantsLeft.isLeft(WantsLeft.left(leftOff, "BUOY", unnamed), "BUOY", unnamed)],
            [false, false, false, false]);
        expect("it stands while its session says the same ask, one of its kind, or none",
            [WantsLeft.standing(leftOff, { SKIFF: first }),
                WantsLeft.standing(leftOff, { SKIFF: again }), WantsLeft.standing(leftOff, {})],
            [leftOff, leftOff, leftOff]);
        expect("and is let go once the session asks something of another kind",
            WantsLeft.standing(leftOff, { SKIFF: other }), {});
        // One kept while being at its session counted says whether he
        // had been there, which nothing reads: been to, it was kept by
        // a name alone, with no mark, and is held to that name still.
        const been = { SKIFF: { known: again.known, kind: "approval", visited: true,
            at: putAt } };
        expect("one kept as been to, by its name with no mark, is held to that name alone "
            + "and read without what it said of his being there",
            [WantsLeft.isLeft(been, "SKIFF", again), WantsLeft.isLeft(been, "SKIFF", first),
                WantsLeft.read(JSON.stringify(been)),
                WantsLeft.read(JSON.stringify({ SKIFF: Object.assign({ visited: false },
                    leftOff.SKIFF) }))],
            [true, false, { SKIFF: { known: again.known, kind: "approval", at: putAt } },
                leftOff]);
        const twice = WantsLeft.left(WantsLeft.left(leftOff, "BUOY", ask("b", "x", ""), putAt),
            "SKIFF", again, putAt);
        expect("another put off of its session's takes the last place beside it",
            [Object.keys(twice), twice.SKIFF.map(one => one.known)],
            [["BUOY", "SKIFF"], [first.known, again.known]]);
        // One kept before kinds were: a name alone.
        const bare = { SKIFF: first.known };
        expect("one kept as a name alone is held to that name, as it was",
            [WantsLeft.isLeft(bare, "SKIFF", first), WantsLeft.isLeft(bare, "SKIFF", again),
                WantsLeft.standing(bare, { SKIFF: again })],
            [true, false, {}]);
        expect("its file is read back as it was written, in either shape",
            [leftOff, bare].map(kept => WantsLeft.read(JSON.stringify(kept))),
            [leftOff, bare]);
        expect("and a file that isn't one, or holds other than asks, gives none",
            [WantsLeft.read("{"), WantsLeft.read("[1]"), WantsLeft.read("null"),
                WantsLeft.read("{\"SKIFF\":7,\"BUOY\":\"\",\"REEF\":{\"kind\":\"x\"}}")],
            [{}, {}, {}, {}]);
        // What the file holds is anyone's to write: one saying neither
        // a mark nor a sum says nothing it could be weighed by, and is
        // held to its name alone.
        const loose = WantsLeft.read(JSON.stringify({ SKIFF: { known: "x", kind: "approval" },
            BUOY: { known: "y", kind: "approval", at: "soon" } }));
        expect("an entry saying less than a whole one is read the way that hides least",
            [loose, WantsLeft.isLeft(loose, "SKIFF", first), WantsLeft.isLeft(loose, "BUOY", first),
                WantsLeft.isLeft(loose, "BUOY", ask("y", "approval", ""))],
            [{ SKIFF: { known: "x", kind: "approval", at: 0 },
                BUOY: { known: "y", kind: "approval", at: 0 } },
            false, false, true]);
    }

    // An ask that offers him answers is one its session raised on purpose,
    // a look it points at, a call it holds or a question with choices, and
    // is said again letter for letter, where what a session says as its
    // turn ends is new words each time. So one of the kind he put off
    // that says or offers other things is a new ask and needs him: he put
    // off a session's look, and the look with three answers it raised four
    // minutes on rang for nothing and was listed nowhere (Joel's desktop,
    // 2026-12-11, 23:03 to 23:12 UTC). The asks are those two as the
    // agents daemon serves a look said as a want, under other words.
    function putOffKnowsANewAsk(expect) {
        const offering = (kind, since, said, labels) => ({
            known: `SKIFF ${kind}@${since}`, wants: kind, since: since, said: said,
            answers: { want: `${kind}@${since}`, own: false, choices: labels.map(label => ({
                value: label.toLowerCase(), label: label, description: "",
                recommended: false })) } });
        const look = (since, said, labels) => offering("approval", since, said, labels);
        const first = look("2026-12-11T23:00:10.000Z",
            "Look: The tide table, started again as one page", ["Seen"]);
        const again = look("2026-12-11T23:05:00.000Z", first.said, ["Seen"]);
        const next = look("2026-12-11T23:07:26.304Z",
            "Look: The tide table at three depths, with your six changes",
            ["Keep It", "Shorten It", "Start Again"]);
        const putAt = Date.parse("2026-12-11T23:03:34.623Z");
        const leftOff = WantsLeft.left({}, "SKIFF", first, putAt);
        const left = (was, ask) => WantsLeft.isLeft(was, "SKIFF", ask);
        expect("an ask that offers answers is kept with a mark of what it said and offered, "
            + "a sum and none of its words",
            [Object.keys(leftOff.SKIFF), /^[0-9a-f]{16}$/u.test(leftOff.SKIFF.mark),
                JSON.stringify(leftOff).includes("tide")],
            [["known", "kind", "at", "mark", "whole"], true, false]);
        expect("the same ask raised anew stays put off, and one of its kind that says other "
            + "things, offers other answers under the same words, or says other words over "
            + "the same answers, is a new ask and is let go",
            [left(leftOff, again), left(leftOff, next),
                left(leftOff, look(next.since, first.said, ["Seen", "Start Again"])),
                left(leftOff, look(next.since, next.said, ["Seen"])),
                WantsLeft.standing(leftOff, { SKIFF: again }),
                WantsLeft.standing(leftOff, { SKIFF: next })],
            [true, false, false, false, leftOff, {}]);
        // What a session says as its turn ends offers nothing, so no mark
        // is made of it: served with no sum, one of its kind is the same
        // ask whatever it says, under an ask put off that offered answers
        // too. The daemon's sum tells such asks apart
        // (putOffIsShownByTheDaemonsSum).
        const line = (kind, since, said) => ({ known: `SKIFF ${kind} ${since}`, wants: kind,
            since: since, said: said });
        const lineOff = WantsLeft.left({}, "SKIFF",
            line("question", first.since, "Which tide?"), putAt);
        expect("an ask that offers none is kept with an empty mark; one of its kind in other "
            + "words is the same ask, and one that offers answers is a new one",
            [lineOff.SKIFF.mark, left(lineOff, line("question", again.since, "High or low?")),
                left(lineOff, offering("question", next.since, "Which tide?", ["High", "Low"])),
                left(leftOff, line("approval", next.since, "Allow it?"))],
            ["", true, false, true]);
        // One kept before marks were says none, and one whose mark is no
        // mark, as anyone may write the file, is read as saying none.
        const before = { SKIFF: { known: first.known, kind: "approval", at: putAt } };
        const marked = mark => ({ SKIFF: Object.assign({}, before.SKIFF, { mark: mark }) });
        expect("one kept before marks were is held to its name alone, saying nothing an "
            + "ask of its kind could be weighed by",
            [left(before, first), left(before, again), left(before, next),
                WantsLeft.read(JSON.stringify(before))],
            [true, false, false, before]);
        expect("its file is read back with its mark, and a mark that is none is left out",
            [WantsLeft.read(JSON.stringify(leftOff)), WantsLeft.read(JSON.stringify(lineOff)),
                WantsLeft.read(JSON.stringify(marked("Look: the words"))),
                WantsLeft.read(JSON.stringify(marked(7)))],
            [leftOff, lineOff, before, before]);
    }

    // The bell rings for each thing a session asks him, never once for
    // the session: the daemon serves what stands beside the want a session
    // leads with, and a look laid twenty minutes into a standing question
    // made no sound and left no line (his desktop, 2026-12-12). Each is
    // its own to put off: the question put off, a look of another kind
    // beside it still rings, and what he put off is said as hushed.
    function eachThingAskedRings(expect) {
        const thing = (kind, since, rings) => ({ known: `SKIFF ${kind}@${since}`, wants: kind,
            since: since, rings: rings, said: `a ${kind}` });
        const question = thing("question", "2026-12-12T01:06:10.000Z", true);
        const look = thing("approval", "2026-12-12T01:26:11.000Z", true);
        const stuck = thing("blocked", "2026-12-12T01:30:00.000Z", false);
        const record = Object.assign({ key: "want:agents:SKIFF", kind: "want",
            address: "SKIFF", also: [look, stuck] }, question);
        const knowns = things => things.map(one => one.known);
        const off = WantsLeft.left({}, "SKIFF", question, Date.parse("2026-12-12T01:10:00Z"));
        expect("each thing a session asks that the daemon says rings is rung for, the first "
            + "it asks and what stands beside it, the oldest first, and none that only waits",
            [knowns(WantsLeft.ringing(record, {})), knowns(WantsLeft.hushed(record, {}))],
            [[question.known, look.known], []]);
        expect("each says whose it is, and one from beside the first says so",
            WantsLeft.ringing(record, {}).map(one => [one.address, one.beside === true]),
            [["SKIFF", false], ["SKIFF", true]]);
        expect("the first put off, what stands beside it of another kind still rings, and "
            + "the one put off is said as hushed",
            [knowns(WantsLeft.ringing(record, off)), knowns(WantsLeft.hushed(record, off))],
            [[look.known], [question.known]]);
        const lookOff = WantsLeft.left({}, "SKIFF", look, Date.parse("2026-12-12T01:27:00Z"));
        expect("what stands beside the first put off, the first still rings",
            [knowns(WantsLeft.ringing(record, lookOff)),
                knowns(WantsLeft.hushed(record, lookOff))],
            [[question.known], [look.known]]);
        const alone = Object.assign({}, record, { also: undefined });
        expect("a record that says nothing stands beside its first, as a daemon before this "
            + "serves one, rings for the first alone, and one whose first only waits for "
            + "what stands beside it",
            [knowns(WantsLeft.ringing(alone, {})),
                knowns(WantsLeft.ringing(Object.assign({}, record, { rings: false }), {})),
                knowns(WantsLeft.ringing(Object.assign({}, record, { also: "look" }), {}))],
            [[question.known], [look.known], [question.known]]);
    }

    // Each thing a session asks is put off by itself. Held one to a
    // session, putting off a look laid beside a question let the question
    // go, and a second ask of the kind put off read as the one put off
    // while that one still stood there under its own name, so it rang for
    // nothing. A kind stands for the ask put off only while nothing its
    // session asks bears the name he put off.
    function eachThingIsPutOffByItself(expect) {
        const thing = (kind, since) => ({ known: `SKIFF ${kind}@${since}`, wants: kind,
            since: since, rings: true, said: `a ${kind}` });
        const question = thing("question", "2026-12-12T01:06:10.000Z");
        const look = thing("approval", "2026-12-12T01:26:11.000Z");
        const second = thing("question", "2026-12-12T01:40:00.000Z");
        const record = (first, also) => Object.assign({ key: "want:agents:SKIFF",
            kind: "want", address: "SKIFF", also: also }, first);
        const knowns = things => [].concat(things).map(one => one.known);
        const putAt = Date.parse("2026-12-12T01:30:00Z");
        const one = WantsLeft.left({}, "SKIFF", question, putAt);
        const both = WantsLeft.left(one, "SKIFF", look, putAt + 1000);
        expect("a second thing put off of one session is kept beside the first, the last put "
            + "off last; one alone is kept as it always was, and one put off twice once",
            [knowns(both.SKIFF), Array.isArray(one.SKIFF),
                knowns(WantsLeft.left(both, "SKIFF", question, putAt + 2000).SKIFF)],
            [[question.known, look.known], false, [look.known, question.known]]);
        const pair = record(question, [look]);
        expect("so both ring for nothing, and neither lets the other go",
            [knowns(WantsLeft.ringing(pair, both)), knowns(WantsLeft.hushed(pair, both))],
            [[], [question.known, look.known]]);
        expect("with the one he put off standing under its own name, another of its kind "
            + "beside it is a new ask and rings; once that one is gone, one of its kind "
            + "is it raised anew, as ever",
            [knowns(WantsLeft.ringing(record(question, [second]), one)),
                knowns(WantsLeft.hushed(record(question, [second]), one)),
                knowns(WantsLeft.ringing(record(second, []), one))],
            [[second.known], [question.known], []]);
        expect("each stands while its session asks it, or says nothing, and is let go by "
            + "itself once it doesn't",
            [WantsLeft.standing(both, { SKIFF: pair }),
                WantsLeft.standing(both, { SKIFF: record(question, []) }),
                WantsLeft.standing(both, { SKIFF: record(look, []) }),
                WantsLeft.standing(both, {}),
                WantsLeft.standing(both, { SKIFF: record(thing("blocked", look.since), []) })],
            [both, one, { SKIFF: both.SKIFF[1] }, both, {}]);
        let many = {};
        for (let n = 0; n < 10; n += 1)
            many = WantsLeft.left(many, "SKIFF",
                thing("approval", `2026-12-12T02:0${n}:00.000Z`), putAt);
        expect("of one session's the newest eight are kept",
            [many.SKIFF.length, many.SKIFF[0].known, many.SKIFF[7].known],
            [8, "SKIFF approval@2026-12-12T02:02:00.000Z",
                "SKIFF approval@2026-12-12T02:09:00.000Z"]);
        expect("its file is read back as it was written, and of a list anyone wrote only "
            + "what is an ask is kept, one alone as itself",
            [WantsLeft.read(JSON.stringify(both)),
                WantsLeft.read("{\"SKIFF\":[7,{\"known\":\"x\"},\"\"],\"BUOY\":[]}")],
            [both, { SKIFF: { known: "x", kind: "", at: 0 } }]);
    }

    // The daemon names an ask by its raising, so the same call asked anew
    // bears another name, and the daemon knows nothing of the kind that
    // holds it here to be the one he put off: it served the new one as
    // needing him, so Agents' row for it stood in alert with the bell and
    // For You quiet and no key left to quiet it (a council, 2026-12-12).
    // So the daemon is asked to put off whatever stands for the one he
    // put off, by the name it stands under. And what an ask says in whole
    // is weighed beside its line: two calls of one line and the same
    // answers that ran other commands were one ask here, so the second
    // rang for nothing. Each call is served with the daemon's sum of it,
    // which is what shows one to be another raised anew.
    function putOffReachesTheAskRaisedAnew(expect) {
        const call = (raised, whole, putOff) => ({
            known: `SKIFF approval@pile raised:${raised}`, wants: "approval",
            since: "2026-12-12T07:00:00.000Z", said: "Run it", whole: whole,
            sum: Qt.md5(whole).slice(0, 16), rings: !putOff, putOff: putOff,
            answers: { want: "approval@pile", raised: raised, choices: [
                { value: "yes", label: "Yes" }, { value: "no", label: "No" }] } });
        const record = first => Object.assign({ key: "want:agents:SKIFF", kind: "want",
            address: "SKIFF", also: [] }, first);
        const knowns = things => things.map(one => one.known);
        const putAt = Date.parse("2026-12-12T07:05:00Z");
        const eighth = call(8, "git push", false);
        const ninth = call(9, "git push", false);
        const off = WantsLeft.left({}, "SKIFF", eighth, putAt);
        const none = { ask: [], asked: {}, stood: {} };
        const standsIn = { address: "SKIFF", known: ninth.known, standsFor: eighth.known };
        expect("the same call asked anew under a later raising is the one put off, and the "
            + "daemon is asked to put it off by the name it stands under, once; one the "
            + "daemon says is put off is asked of nothing",
            [WantsLeft.isLeft(off, "SKIFF", ninth, record(ninth)),
                WantsLeft.again(off, { SKIFF: record(ninth) }, {}),
                WantsLeft.again(off, { SKIFF: record(ninth) }, { [ninth.known]: "SKIFF" }).ask,
                WantsLeft.again(off, { SKIFF: record(call(9, "git push", true)) }, {})],
            [true, { ask: [standsIn], asked: { [ninth.known]: "SKIFF" },
                stood: { [`SKIFF\n${eighth.known}`]: [ninth.known] } }, [], none]);
        // Two he put off of that call, neither standing now: the one
        // standing is held to be each, and is asked for once.
        const twice = WantsLeft.left(off, "SKIFF", call(7, "git push", false), putAt);
        expect("an ask standing for two he put off is asked for once",
            [twice.SKIFF.length, WantsLeft.again(twice, { SKIFF: record(ninth) }, {}).ask],
            [2, [standsIn]]);
        const forced = call(9, "git push --force", false);
        expect("a call of the same line and answers that asks another thing in whole is a "
            + "new ask: it rings, and the daemon is asked nothing of it",
            [WantsLeft.isLeft(off, "SKIFF", forced, record(forced)),
                knowns(WantsLeft.ringing(record(forced), off)),
                WantsLeft.again(off, { SKIFF: record(forced) }, {})],
            [false, [forced.known], none]);
        // One kept before the whole was weighed says its line's mark
        // alone, and is held by that as it was: no ask he put off comes
        // back as a shell that weighs the whole first reads its file.
        const before = { SKIFF: { known: eighth.known, kind: "approval", at: putAt,
            mark: off.SKIFF.mark } };
        expect("one kept before the whole was weighed is held by its line and answers, "
            + "as it was, and one that says no more than its line is marked the same "
            + "either way",
            [WantsLeft.isLeft(before, "SKIFF", forced, record(forced)),
                WantsLeft.read(JSON.stringify(before)), off.SKIFF.whole === off.SKIFF.mark,
                WantsLeft.left({}, "SKIFF", call(8, "", false), putAt).SKIFF.whole
                    === off.SKIFF.mark, WantsLeft.read(JSON.stringify(off))],
            [true, before, false, true, off]);
    }

    // The daemon is asked to put off an ask under another name only
    // where that ask is shown to be the one he put off, by the daemon's
    // sum of each (putOffIsShownByTheDaemonsSum). Held to be it by its
    // kind alone, as one that offers no answers and says no sum is, or
    // one kept before sums were, it stays quiet on the bell and in For
    // You as it was and Agents' row says it: asked for too, a new
    // question at a turn's end, or a call that would run another
    // command, needed him on no surface at all (a council, 2026-12-12).
    function putOffAsksOnlyOfWhatIsShown(expect) {
        const choices = [{ value: "yes", label: "Yes" }, { value: "no", label: "No" }];
        const SUM = "00000000000000a1";
        const call = (raised, more) => Object.assign({
            known: `SKIFF approval@pile raised:${raised}`, wants: "approval",
            since: "2026-12-12T07:00:00.000Z", said: "Run it", whole: "git push",
            sum: SUM, rings: true, putOff: false,
            answers: { want: "approval@pile", raised: raised, choices: choices } }, more);
        const record = (first, also = []) => Object.assign({ key: "want:agents:SKIFF",
            kind: "want", address: "SKIFF", also: also }, first);
        const knowns = things => things.map(one => one.known);
        const putAt = Date.parse("2026-12-12T07:05:00Z");
        const none = { ask: [], asked: {}, stood: {} };
        const asked = (was, now) => [WantsLeft.isLeft(was, "SKIFF", now, record(now)),
            WantsLeft.again(was, { SKIFF: record(now) }, {})];
        const question = (name, whole) => ({ known: `SKIFF question@${name}`,
            wants: "question", since: "2026-12-12T07:00:00.000Z", said: "Which?",
            whole: whole, rings: true, putOff: false });
        const turn = WantsLeft.left({}, "SKIFF", question("one", "Which tide, of the two?"),
            putAt);
        expect("an ask that offers no answers is kept with no mark whatever it says in "
            + "whole, and one of its kind raised anew in other words is held to be it and "
            + "asked of nothing at the daemon",
            [turn.SKIFF.mark, turn.SKIFF.whole,
                asked(turn, question("two", "Which depth, of the three?"))],
            ["", "", [true, none]]);
        const eighth = call(8, {});
        const ninth = call(9, {});
        const off = WantsLeft.left({}, "SKIFF", eighth, putAt);
        const before = { SKIFF: { known: eighth.known, kind: "approval", at: putAt,
            mark: off.SKIFF.mark } };
        const unmarked = { SKIFF: { known: eighth.known, kind: "approval", at: putAt } };
        expect("one kept before the whole was weighed holds the call asked anew as it did, "
            + "one kept before marks were is held to its name alone, and the daemon is "
            + "asked nothing of either",
            [asked(before, ninth), asked(unmarked, ninth)], [[true, none], [false, none]]);
        // The daemon sums what an ask's session wrote, held back or
        // not, so one held back is shown by its sum as any is. Served
        // by a daemon from before sums it says none, and is only held
        // to be the one put off, by its line and answers.
        const held = more => call(8, Object.assign({ whole: "", withheld: true }, more));
        const long = WantsLeft.left({}, "SKIFF", held({}), putAt);
        const again = held({ known: ninth.known });
        expect("an ask whose whole the daemon held back is kept by its line and answers, "
            + "with no whole, and with the daemon's sum: one asked anew that sums the same "
            + "is shown to be it and asked for, and one that says no sum is only held to "
            + "be it and asked of nothing at the daemon",
            ["whole" in long.SKIFF, long.SKIFF.mark === off.SKIFF.mark, long.SKIFF.sum,
                asked(long, again), asked(long, held({ known: ninth.known, sum: undefined }))],
            [false, true, SUM, [true, { ask: [{ address: "SKIFF", known: again.known,
                standsFor: eighth.known }], asked: { [again.known]: "SKIFF" },
                stood: { [`SKIFF\n${eighth.known}`]: [again.known] } }], [true, none]]);
        // The daemon says `withheld` of a held line too, beside a whole
        // it serves: that whole is then all the shell can weigh of an
        // ask that says no sum, so it is kept with it. Kept without,
        // the next ask of the kind with a held line and the same answers
        // was the one put off whatever it asked in whole (a council,
        // 2026-12-12). Each here is as a daemon from before sums serves.
        const lineHeld = more => call(8, Object.assign({ said: "", withheld: true,
            sum: undefined }, more));
        const lined = WantsLeft.left({}, "SKIFF", lineHeld({}), putAt);
        expect("an ask whose line alone the daemon held back is kept with what it asks in "
            + "whole: one asked anew that asks another thing is a new ask, and one that "
            + "asks the same is held to be it and asked of nothing at the daemon",
            ["whole" in lined.SKIFF, lined.SKIFF.whole !== lined.SKIFF.mark,
                asked(lined, lineHeld({ known: ninth.known, whole: "git push --force" })),
                asked(lined, lineHeld({ known: ninth.known }))],
            [true, true, [false, none], [true, none]]);
        const tenth = call(10, {});
        const two = WantsLeft.again(off, { SKIFF: record(ninth, [tenth]) }, {});
        expect("two asks standing that are each shown to be the one he put off are both "
            + "asked for",
            [two.ask.map(one => [one.known, one.standsFor]), two.stood],
            [[[ninth.known, eighth.known], [tenth.known, eighth.known]],
                { [`SKIFF\n${eighth.known}`]: [ninth.known, tenth.known] }]);
        const beside = record(call(8, { putOff: true, rings: false }), [ninth]);
        expect("with the one he put off standing under its own name, the same call beside "
            + "it is another: it rings, and the daemon is asked nothing of it",
            [knowns(WantsLeft.ringing(beside, off)),
                WantsLeft.again(off, { SKIFF: beside }, {})],
            [[ninth.known], none]);
        // A session naming its ask anew at each making had the daemon
        // asked at each, a line in the journal and its file written
        // whole for every one, with nothing to end it.
        let stood = {};
        const each = [];
        for (let raised = 9; raised <= 17; raised += 1) {
            const due = WantsLeft.again(off, { SKIFF: record(call(raised, {})) }, {}, stood);
            stood = due.stood;
            each.push(due.ask.length);
        }
        expect("the daemon is asked of eight names standing for one he put off and of no "
            + "ninth, and of one of the eight again as its hour ends",
            [each, WantsLeft.again(off, { SKIFF: record(call(17, {})) }, {}, stood).asked,
                knowns(WantsLeft.again(off, { SKIFF: record(ninth) }, {}, stood).ask)],
            [[1, 1, 1, 1, 1, 1, 1, 1, 0], {}, [ninth.known]]);
        const named = { A: { known: "constructor", kind: "question", at: 1 } };
        expect("an ask whose name is one every object bears is asked for as any is",
            WantsLeft.again(named, { A: { known: "constructor", wants: "question" } }, {}).ask,
            [{ address: "A", known: "constructor" }]);
        // The file is anyone's to write: words where a mark is kept are
        // read as none, and a time ahead of the clock as no time, which
        // holds an ask to its name alone.
        const written = at => JSON.stringify({ SKIFF: Object.assign({}, before.SKIFF,
            { at: at, whole: "git push --force" }) });
        expect("of an entry anyone wrote, a whole that is no mark is left out, and a time "
            + "it was put off at that is ahead of the clock is read as none",
            [WantsLeft.read(written(putAt), putAt + 1),
                WantsLeft.read(written(putAt + 2), putAt + 1)],
            [before, { SKIFF: Object.assign({}, before.SKIFF, { at: 0 }) }]);
    }

    // The shell weighed an ask by a mark of its own making, its line,
    // whole and each answer's value and label, which is less than an
    // ask says: a look whose file was revised and raised again, and a
    // call whose answers were described to do another thing, were "the
    // same in whole", quiet on the bell, in For You and in Agents' row
    // (a council, 2026-12-12). The daemon holds all an ask says and
    // serves a sum of it (`sum`), so where both say one that alone
    // tells: the same sum is the ask he put off, shown, and another is
    // a new ask where it offers answers. Where either says none, as an
    // entry kept before sums and an ask a daemon from before them
    // serves, the marks hold it as they did and nothing is shown.
    function putOffIsShownByTheDaemonsSum(expect) {
        const [SUM, OTHER] = ["00000000000000a1", "00000000000000b2"];
        const call = (raised, more) => Object.assign({
            known: `SKIFF approval@pile raised:${raised}`, wants: "approval",
            since: "2026-12-12T07:00:00.000Z", said: "Read the report",
            whole: "It is short.", sum: SUM, rings: true, putOff: false,
            answers: { want: "approval@pile", raised: raised, choices: [
                { value: "seen", label: "Seen" }] } }, more);
        const record = first => Object.assign({ key: "want:agents:SKIFF", kind: "want",
            address: "SKIFF", also: [] }, first);
        const putAt = Date.parse("2026-12-12T07:05:00Z");
        const none = { ask: [], asked: {}, stood: {} };
        const due = (was, now) => ({
            ask: [{ address: "SKIFF", known: now.known, standsFor: was.known }],
            asked: { [now.known]: "SKIFF" },
            stood: { [`SKIFF\n${was.known}`]: [now.known] } });
        const asked = (was, now) => [WantsLeft.isLeft(was, "SKIFF", now, record(now)),
            WantsLeft.again(was, { SKIFF: record(now) }, {})];
        const eighth = call(8, {});
        const ninth = call(9, {});
        const off = WantsLeft.left({}, "SKIFF", eighth, putAt);
        expect("an ask put off is kept with the daemon's sum of it, and read back as it "
            + "was written",
            [off.SKIFF.sum, WantsLeft.read(JSON.stringify(off), putAt + 1)], [SUM, off]);
        expect("an ask raised anew that the daemon sums as the one put off is shown to be "
            + "it and asked for; one alike in line, whole, values and labels that sums "
            + "otherwise is a new ask, and the daemon is asked nothing of it",
            [asked(off, ninth), asked(off, call(9, { sum: OTHER }))],
            [[true, due(eighth, ninth)], [false, none]]);
        const unsummed = WantsLeft.left({}, "SKIFF", call(8, { sum: undefined }), putAt);
        const worded = { SKIFF: Object.assign({}, off.SKIFF, { sum: "its words" }) };
        expect("one kept before sums were holds the ask raised anew by its marks, as it "
            + "did, and so does one kept with a sum where the ask says none or says words "
            + "for one: the daemon is asked nothing of any; and words where a sum is kept "
            + "are never kept nor read",
            ["sum" in unsummed.SKIFF, asked(unsummed, ninth),
                asked(off, call(9, { sum: undefined })), asked(off, call(9, { sum: "words" })),
                "sum" in WantsLeft.left({}, "SKIFF", call(8, { sum: "words" }), putAt).SKIFF,
                WantsLeft.read(JSON.stringify(worded), putAt + 1)],
            [false, [true, none], [true, none], [true, none], false, unsummed]);
        // The edges of that, each unheld until a council found it
        // (2026-12-12). Where the ask says no sum the marks still tell
        // a new ask: held whatever it said, every call of a kind was
        // the one put off once a daemon from before sums came back.
        // Where both say a sum the marks tell nothing: the daemon may
        // hold back a whole it served before, and the ask is the same.
        // And "" is no sum, the one thing the daemon says for none.
        const emptied = { SKIFF: Object.assign({}, off.SKIFF, { sum: "" }) };
        expect("an ask that says no sum and asks another thing in whole than the one kept "
            + "with a sum is a new ask; one that sums the same over another whole is shown "
            + "to be the one put off; and no sum said as nothing is none, kept, read or "
            + "served",
            [asked(off, call(9, { sum: undefined, whole: "It is long." })),
                asked(off, call(9, { whole: "", withheld: true })),
                asked(off, call(9, { sum: "" })), asked(emptied, call(9, { sum: "" })),
                "sum" in WantsLeft.left({}, "SKIFF", call(8, { sum: "" }), putAt).SKIFF],
            [[false, none], [true, due(eighth, ninth)], [true, none], [true, none], false]);
        // One put off before the daemon served sums, or beside one that
        // serves none, is kept with none, so the ask raised anew was
        // only held to be it: quiet on the bell and in For You, and in
        // alert in Agents' row. A call standing under the name he put off, weighing
        // the same by the marks kept, is that very ask, so its sum is
        // taken as it is first served with one. The marks vouch for it,
        // not the sum, and an ask that offers no answers has none.
        const taken = WantsLeft.standing(unsummed, { SKIFF: record(eighth) });
        expect("one kept with no sum takes the sum of the ask standing under its own "
            + "name, so that ask raised anew is shown to be it; it takes none from an ask "
            + "under another name",
            [taken.SKIFF, asked(taken, ninth),
                WantsLeft.standing(unsummed, { SKIFF: record(ninth) })],
            [off.SKIFF, [true, due(eighth, ninth)], unsummed]);
        // The taking for a list of them and for an ask standing beside
        // the first (`also`), each unheld while every case kept one
        // entry and served one ask. And none is taken where the ask
        // under the name weighs otherwise by the marks kept: other
        // words can be said under one counted raising, as here, so a
        // sum taken by the name alone was that other ask's, and
        // quieted it under other names after (a later council, the
        // same day).
        const beside = call(3, { known: "SKIFF approval@look raised:3", sum: OTHER });
        const both = WantsLeft.left(off, "SKIFF",
            Object.assign({}, beside, { sum: undefined }), putAt);
        const pair = { SKIFF: Object.assign(record(eighth), { also: [beside] }) };
        const each = WantsLeft.standing(both, pair);
        expect("of two kept for a session, the one kept with no sum takes its own from "
            + "the ask standing beside the first, in its place, and a pass after changes "
            + "nothing; and one whose name stands over an ask that weighs otherwise by "
            + "the marks kept takes none",
            [each.SKIFF, WantsLeft.standing(each, pair).SKIFF === each.SKIFF,
                WantsLeft.standing(unsummed,
                    { SKIFF: record(call(8, { whole: "It is long." })) })],
            [[off.SKIFF, Object.assign({}, both.SKIFF[1], { sum: OTHER })], true, unsummed]);
        // An ask that offers no answers is weighed by the daemon's sum
        // as any is: its session is told as he saves or clears it to ask
        // anew only if what it asks changes, so one summed otherwise is
        // a new ask and needs him, and one summed the same is shown to
        // be the one put off (DM2UB0's terms, 2026-12-18). Until then
        // such a one was held by its kind whatever it said, and came
        // back only by his having been to its session or by the clock.
        const question = (name, sum) => ({ known: `SKIFF question@${name}`,
            wants: "question", since: "2026-12-12T07:00:00.000Z", said: "Which?",
            whole: "Which tide, of the two?", sum: sum, rings: true, putOff: false });
        const first = question("one", SUM);
        const turn = WantsLeft.left({}, "SKIFF", first, putAt);
        expect("an ask that offers no answers, raised anew, is shown to be the one put off "
            + "where the daemon sums it the same and asked for; summed otherwise it is a "
            + "new ask, which rings and lets the one put off go; and one that says no sum "
            + "is held to be it by its kind, and asked of nothing",
            [asked(turn, question("two", SUM)), asked(turn, question("two", OTHER)),
                WantsLeft.ringing(record(question("two", OTHER)), turn).length,
                WantsLeft.standing(turn, { SKIFF: record(question("two", OTHER)) }),
                asked(turn, question("two", undefined))],
            [[true, due(first, question("two", SUM))], [false, none], 1, {}, [true, none]]);
        // The harness keeps one name through every question raised
        // while another stands, so by the name alone a new question
        // under the name of one he put off was shown to be his: quiet
        // on the bell, in For You and in Agents' row, and asked for at
        // the daemon as each hour ended (a council, 2026-12-12). Where
        // both say a sum, the sum tells, of a question as of a call:
        // another under the name is a new ask. And a sum kept is never
        // changed for that of what stands under its name.
        const under = Object.assign(question("one", OTHER), { said: "Which boat?" });
        const own = { ask: [{ address: "SKIFF", known: first.known }],
            asked: { [first.known]: "SKIFF" }, stood: {} };
        const recalled = call(8, { sum: OTHER });
        expect("under the name of a question he put off, the same question is asked for "
            + "again as his own, and so is one that says no sum; another question, and a "
            + "call under the name of one he put off that sums otherwise, is a new ask, "
            + "which rings and lets the one put off go",
            [asked(turn, first), asked(turn, question("one", undefined)), asked(turn, under),
                WantsLeft.ringing(record(under), turn).length,
                WantsLeft.standing(turn, { SKIFF: record(under) }),
                asked(off, recalled), WantsLeft.ringing(record(recalled), off).length,
                WantsLeft.standing(off, { SKIFF: record(recalled) })],
            [[true, own], [true, own], [false, none], 1, {}, [false, none], 1, {}]);
        // Such an ask keeps its name through every ask its session
        // raises over it, and nothing of it is weighed, so nothing
        // shows the ask under the name is the one he put off. Its sum
        // taken, another question raised over one kept with none was
        // shown to be his at later turns, quiet in Agents' row too (a
        // third council, the same day). And one kept with a mark and
        // no whole, as before wholes were weighed, goes by that mark.
        const quiet = WantsLeft.left({}, "SKIFF", question("one", undefined), putAt);
        const over = Object.assign(question("one", OTHER), { said: "Which boat?" });
        const kept = unsummed.SKIFF;
        const marked = { SKIFF: { known: kept.known, kind: kept.kind, at: kept.at,
            mark: kept.mark } };
        expect("one that offers no answers, kept with no sum, takes none from what stands "
            + "under its name, worded otherwise or the same, and that raised anew is held "
            + "to be it and asked of nothing, before and after another stood under its "
            + "name; one kept with a mark and no whole takes the sum of the ask of that "
            + "mark and none from one of another",
            [WantsLeft.standing(quiet, { SKIFF: record(over) }),
                WantsLeft.standing(quiet, { SKIFF: record(first) }),
                asked(quiet, question("two", OTHER)),
                asked(WantsLeft.standing(quiet, { SKIFF: record(over) }),
                    question("two", OTHER)),
                WantsLeft.standing(marked, { SKIFF: record(eighth) }).SKIFF.sum,
                WantsLeft.standing(marked,
                    { SKIFF: record(call(8, { said: "Read the other report" })) })],
            [quiet, quiet, [true, none], [true, none], SUM, marked]);
    }

    // The daemon stopped summing a look's kind of notice with the rest
    // of what it says (its wants/summed.rs), so a look that says one
    // sums otherwise than what was kept of it before, and is served
    // the sum it had beside the one it has (`sumWas`). An ask he put
    // off under the sum it had is the one put off still, under its own
    // name and raised anew, and from then is kept under the sum it
    // has; one that had another sum is a new ask, as ever.
    function putOffHoldsUnderTheSumAnAskHad(expect) {
        const [WAS, NOW, OTHER] = ["00000000000000a1", "00000000000000c3", "00000000000000b2"];
        const call = (raised, more) => Object.assign({
            known: `SKIFF approval@pile raised:${raised}`, wants: "approval",
            since: "2026-12-16T07:00:00.000Z", said: "Read the report",
            whole: "It is short.", sum: NOW, rings: false, putOff: false,
            answers: { want: "approval@pile", raised: raised, choices: [
                { value: "seen", label: "Seen" }] } }, more);
        const record = first => Object.assign({ key: "want:agents:SKIFF", kind: "want",
            address: "SKIFF", also: [] }, first);
        const putAt = Date.parse("2026-12-16T07:05:00Z");
        const off = WantsLeft.left({}, "SKIFF", call(8, { sum: WAS }), putAt);
        const held = (was, now) => WantsLeft.isLeft(was, "SKIFF", now, record(now));
        expect("an ask put off under the sum it had is the one put off where the daemon "
            + "says it had that sum, under its own name and raised anew; one that had "
            + "another, or says none it had, is a new ask",
            [held(off, call(8, { sumWas: WAS })), held(off, call(9, { sumWas: WAS })),
                held(off, call(8, { sumWas: OTHER })), held(off, call(8, {}))],
            [true, true, false, false]);
        const stands = WantsLeft.standing(off, { SKIFF: record(call(8, { sumWas: WAS })) });
        expect("and it is kept under the sum the ask has now from then, so it holds once "
            + "the daemon says the sum it had no more",
            [stands.SKIFF?.sum, held(stands, call(8, {}))], [NOW, true]);
    }

    // One kept saying neither a mark nor a sum is held to its name
    // alone, so nothing its session asked under that name after could
    // show it had changed, and a thing he must do stood unseen. It
    // takes the daemon's sum of the ask under its own name, and that
    // ask's kind where it says none, as that ask is first heard with
    // a sum, whether or not it offers answers (DM2UB0's terms,
    // 2026-12-18): by that name it is held to be the ask already. From
    // then what it asks changing brings it back, and the same asked
    // under another name is it still.
    function unweighedTakesTheSumFirstHeard(expect) {
        const [SUM, OTHER] = ["00000000000000a1", "00000000000000b2"];
        const question = (name, sum) => ({ known: `SKIFF question@${name}`,
            wants: "question", since: "2026-12-18T07:00:00.000Z", said: "Which?",
            whole: "Which tide, of the two?", sum: sum, rings: true, putOff: false });
        const record = first => Object.assign({ key: "want:agents:SKIFF", kind: "want",
            address: "SKIFF", also: [] }, first);
        const held = (was, now) => WantsLeft.isLeft(was, "SKIFF", now, record(now));
        const first = question("one", SUM);
        const putAt = Date.parse("2026-12-18T07:05:00Z");
        const unweighed = { SKIFF: { known: first.known, kind: "question", at: putAt,
            told: true, cleared: true } };
        const bare = { SKIFF: first.known };
        const heard = WantsLeft.standing(unweighed, { SKIFF: record(first) });
        const named = WantsLeft.standing(bare, { SKIFF: record(first) });
        expect("one kept saying neither a mark nor a sum takes the sum of the ask under its "
            + "own name as that is first heard with one, though it offers no answers, and "
            + "keeps what it says of a clearing; one kept as a name alone takes that ask's "
            + "kind too; a pass after changes nothing; and neither takes anything from an "
            + "ask that says no sum, nor from one under another name",
            [heard.SKIFF, named.SKIFF,
                WantsLeft.standing(heard, { SKIFF: record(first) }).SKIFF === heard.SKIFF,
                WantsLeft.standing(unweighed, { SKIFF: record(question("one", undefined)) }),
                WantsLeft.standing(bare, { SKIFF: record(question("two", SUM)) })],
            [{ known: first.known, kind: "question", at: putAt, told: true, cleared: true,
                sum: SUM }, { known: first.known, kind: "question", at: 0, sum: SUM }, true,
                unweighed, {}]);
        const changed = Object.assign(question("one", OTHER), { said: "Which boat?" });
        expect("from then the ask under its name that sums otherwise is a new ask, which "
            + "rings and lets the one kept go, and the same asked under another name is "
            + "it still; before the sum was taken, the one that sums otherwise was held "
            + "to be it",
            [held(heard, changed), WantsLeft.ringing(record(changed), heard).length,
                WantsLeft.standing(heard, { SKIFF: record(changed) }),
                held(heard, question("two", SUM)), held(named, question("two", SUM)),
                held(named, question("two", OTHER)), held(unweighed, changed)],
            [false, 1, {}, true, true, false, true]);
    }

    function run() {
        const failures = [];
        const expect = (name, got, want) => {
            if (JSON.stringify(got) !== JSON.stringify(want))
                failures.push(`${name}: ${JSON.stringify(got)}, not ${JSON.stringify(want)}`);
        };
        putOffHolds(expect);
        putOffKnowsANewAsk(expect);
        eachThingAskedRings(expect);
        eachThingIsPutOffByItself(expect);
        putOffReachesTheAskRaisedAnew(expect);
        putOffAsksOnlyOfWhatIsShown(expect);
        putOffIsShownByTheDaemonsSum(expect);
        putOffHoldsUnderTheSumAnAskHad(expect);
        unweighedTakesTheSumFirstHeard(expect);
        for (const failure of failures)
            console.warn(`FAIL ${failure}`);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }
}
