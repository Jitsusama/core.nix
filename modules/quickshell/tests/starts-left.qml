// The starts Joel gave Start New Work, kept until each is seen through, and
// what For You holds of them, run in Qt's own JavaScript engine, the one the
// shell runs it in. The `a-start-he-gave-is-kept-until-its-seen-through`
// check copies modules/quickshell/launcher/StartsLeft.js, tests/lib/Expect.js
// and Agents' words, as words.json, beside this file and runs it offscreen.
import QtQuick
import "Expect.js" as Expect
import "launcher/StartsLeft.js" as StartsLeft

QtObject {
    // A case that doesn't hold throws, and ends the test as a failure.
    Component.onCompleted: Expect.run(cases)

    // Agents' own words, which the check copies beside this file as words.json.
    function written() {
        const request = new XMLHttpRequest();
        request.open("GET", Qt.resolvedUrl("words.json"), false);
        request.send();
        return JSON.parse(request.responseText).things;
    }

    function cases() {
        const began = new Date(2026, 11, 17, 14, 30, 50).getTime();
        const minute = 60 * 1000;
        const listed = (address, machine, reachable) => ({ address, machine, reachable });
        // How a start ended and what he was told of it, as answered takes them.
        const told = (how, said) => ({ how, said });

        // A cell he started and left is held for For You until he's been to it.
        const leftBar = { address: "Ab12Cd", title: "fix the bar", machine: "laptop", at: began };
        const leftOne = StartsLeft.left([], leftBar);
        Expect.same("a cell he left is held as it was said, its address as its session's",
            leftOne, [leftBar]);
        const leftFar = { address: "EF34GH", title: "", machine: "heron", at: began + minute,
            far: true };
        const leftTwo = StartsLeft.left(leftOne, leftFar);
        Expect.same("a second is held after it, the oldest first, one on another machine "
            + "kept as far", leftTwo, [leftBar, leftFar]);
        Expect.same("one left again at an address is held once, as it was last said",
            StartsLeft.left(leftTwo, { address: "AB12CD", title: "mend the bar",
                machine: "laptop", at: began + minute }).map(one => one.title),
            ["", "mend the bar"]);
        Expect.same("a start that names no cell is none to hold, and the list is the same one",
            StartsLeft.left(leftTwo, { address: "", title: "x", machine: "laptop", at: began })
                === leftTwo, true);
        Expect.same("nor is one with no time it came up",
            StartsLeft.left(leftTwo, { address: "IJ56KL", title: "x", machine: "laptop" })
                === leftTwo, true);
        Expect.same("he's been to one, in either case of its address, and it's held no more",
            StartsLeft.without(leftTwo, "ab12cd").map(one => one.address), ["EF34GH"]);
        Expect.same("been to a cell that isn't held, the list is the same one, so nothing "
            + "bound to it is made again", StartsLeft.without(leftTwo, "ZZ99ZZ") === leftTwo, true);

        // One that has ended is held no more; one that can't be told ended stays.
        const here = listed("ab12cd", "laptop", true);
        Expect.same("a cell here that nothing lists has ended, and is held no more",
            StartsLeft.standing(leftTwo, [listed("EF34GH", "heron", true)])
                .map(one => one.address), ["EF34GH"]);
        Expect.same("a cell listed stays, as one running or parked is, and while each still "
            + "stands the list is the same one",
            StartsLeft.standing(leftTwo, [here, listed("EF34GH", "heron", true)]) === leftTwo,
            true);
        Expect.same("a far cell listed out of reach stays",
            StartsLeft.standing(leftTwo, [here, listed("EF34GH", "heron", false)]) === leftTwo,
            true);
        Expect.same("a far cell whose machine lists nothing, its link down as the launcher "
            + "opens, stays", StartsLeft.standing(leftTwo, [here]) === leftTwo, true);
        Expect.same("and stays while its machine's others are listed out of reach",
            StartsLeft.standing(leftTwo, [here, listed("MN78OP", "heron", false)]) === leftTwo,
            true);
        Expect.same("a far cell is ended only once its machine lists another in reach and "
            + "not it",
            StartsLeft.standing(leftTwo, [here, listed("MN78OP", "heron", true)])
                .map(one => one.address), ["Ab12Cd"]);
        Expect.same("the cells out of reach are those listed so, or far and not listed",
            [StartsLeft.away(leftTwo, [here]),
                StartsLeft.away(leftTwo, [here, listed("ef34gh", "heron", false)]),
                StartsLeft.away(leftTwo, [here, listed("ef34gh", "heron", true)])],
            [["EF34GH"], ["EF34GH"], []]);
        Expect.same("a cell the window with the keys shows is one he reached himself",
            StartsLeft.shown(leftTwo, address => address === "EF34GH"), ["EF34GH"]);
        Expect.same("and none is while it shows none", StartsLeft.shown(leftTwo, () => false), []);

        // Keys that stayed in its window mark nothing read: the cell is held still,
        // and says he was there. A line he typed there is what reads it.
        const stayed = StartsLeft.wentTo(leftTwo, ["ef34gh"], began + 5 * minute);
        Expect.same("a cell whose window had the keys for a stay is held still, and keeps "
            + "when he was there", stayed,
            [leftBar, Object.assign({}, leftFar, { there: began + 5 * minute })]);
        Expect.same("For You holds it still, by the same key",
            StartsLeft.held(stayed).map(each => each.key),
            ["on:waiting:started:Ab12Cd", "on:waiting:started:EF34GH"]);
        Expect.same("there again, it keeps the later time",
            StartsLeft.wentTo(stayed, ["EF34GH"], began + 9 * minute)[1].there,
            began + 9 * minute);
        Expect.same("at a cell that isn't held, or at none, the list is the same one",
            [StartsLeft.wentTo(stayed, ["ZZ99ZZ"], began) === stayed,
                StartsLeft.wentTo(stayed, [], began) === stayed], [true, true]);
        Expect.same("what a file read back holds of it is kept, and his u puts it back with it",
            [StartsLeft.read(JSON.stringify(stayed), null),
                StartsLeft.putBack([leftBar], stayed[1])], [stayed, stayed]);
        Expect.same("left again at its address it is unread anew, with no word of a stay",
            StartsLeft.left(stayed, leftFar)[1].there, undefined);
        const spoke = at => new Date(at).toISOString();
        Expect.same("a session says when he last wrote in it as a time in text, and no "
            + "other shape is one",
            [StartsLeft.spokeAt({ spoken_at: spoke(began + 2 * minute) }),
                StartsLeft.spokeAt({ spoken_at: began }), StartsLeft.spokeAt({ spoken_at: "soon" }),
                StartsLeft.spokeAt({}), StartsLeft.spokeAt(undefined)],
            [began + 2 * minute, null, null, null, null]);
        const wrote = { AB12CD: began + 2 * minute, EF34GH: began + minute };
        Expect.same("a line he typed in its window after it was left reads it, in either "
            + "case of its address; one typed as it was left, or before, doesn't",
            StartsLeft.typedIn(stayed, address => wrote[address.toUpperCase()] ?? null),
            ["Ab12Cd"]);
        Expect.same("and a session that says no time he wrote reads none",
            StartsLeft.typedIn(stayed, () => null), []);
        const starts = written().find(one => one.id === "agents:start-new-work")?.said ?? {};
        Expect.same("a cell he went to and typed nothing in says so at its side, when he "
            + "was there first, since the side gives way from its end",
            StartsLeft.thereSaid(stayed[1], starts, "13:10"),
            "you were there 13:10 \u00b7 still unread");
        Expect.same("one he hasn't been at says none",
            StartsLeft.thereSaid(leftBar, starts, "13:10"), "");
        Expect.same("and its Return says what going there ends",
            starts.leftGoes, "go to it, and it's read");

        // A row that goes with no key of his on it says why in the journal, by its
        // feed and address, as the lines that count For You's rows name it.
        const named = each => `given:${each.key}`;
        const goes = "launcher: the row of a cell he left goes from For You, since ";
        const barGone = StartsLeft.without(leftTwo, "ab12cd");
        Expect.same("a row is named in the journal by For You's feed and its own key",
            StartsLeft.held(leftTwo).map(named),
            ["given:on:waiting:started:Ab12Cd", "given:on:waiting:started:EF34GH"]);
        Expect.same("a key of his that reached its cell elsewhere than the row, as a Talk "
            + "or a Go To from another row, takes the row and the journal says so, once",
            StartsLeft.goneSaid(leftTwo, barGone, "reached"),
            [`${goes}a key of his elsewhere than the row reached its cell: `
                + "given:on:waiting:started:Ab12Cd"]);
        Expect.same("a cell that ended is held no more, and the journal says that of its row",
            StartsLeft.goneSaid(leftTwo, StartsLeft.standing(leftTwo,
                [listed("EF34GH", "heron", true)]), "ended"),
            [`${goes}its session has ended: given:on:waiting:started:Ab12Cd`]);
        Expect.same("each of two that ended at once has its own line, the oldest first",
            StartsLeft.goneSaid(leftTwo, StartsLeft.standing(leftTwo,
                [listed("MN78OP", "heron", true)]), "ended"),
            [`${goes}its session has ended: given:on:waiting:started:Ab12Cd`,
                `${goes}its session has ended: given:on:waiting:started:EF34GH`]);
        Expect.same("his Return on the row and his d there are keys of his on it, and the "
            + "line he typed in its window has a line of its own, so none says this",
            [StartsLeft.goneSaid(leftTwo, barGone, "row"),
                StartsLeft.goneSaid(leftTwo, barGone, "typed")], [[], []]);
        Expect.same("a visit told while his Return on the row goes to its cell is the "
            + "row's own, in either case of its address; any other reached it elsewhere",
            [StartsLeft.roadOf("AB12CD", "Ab12Cd"), StartsLeft.roadOf("AB12CD", ""),
                StartsLeft.roadOf("AB12CD", "EF34GH"), StartsLeft.roadOf("", "")],
            ["row", "reached", "reached", "reached"]);
        Expect.same("a visit to a cell that isn't held, a cell left again at its address "
            + "as another ends, and a stay, which takes no row, say nothing",
            [StartsLeft.goneSaid(leftTwo, StartsLeft.without(leftTwo, "ZZ99ZZ"), "reached"),
                StartsLeft.goneSaid(leftTwo, StartsLeft.left(StartsLeft.standing(leftTwo,
                    [listed("EF34GH", "heron", true)]), Object.assign({}, leftBar,
                    { address: "AB12CD" })), "ended"),
                StartsLeft.goneSaid(leftTwo, StartsLeft.wentTo(leftTwo, ["ab12cd"],
                    began + minute), "reached")], [[], [], []]);
        Expect.same("a start that failed, cleared or started again, is no cell left and "
            + "says none of it",
            StartsLeft.goneSaid([leftBar, { asked: began, token: "t", key: "k", words: "w",
                folder: "", on: "", failed: "no", how: "refused", at: began }], [leftBar],
                "reached"), []);

        // Go To that finds nobody at a cell left says which of three ends it came to.
        const machine = written().find(one => one.id === "agents:machine")?.said ?? {};
        Expect.same("while the sessions aren't heard none is known gone; heard, one that "
            + "can't be told ended is out of reach, and one that can is gone",
            [StartsLeft.unfound(leftBar, [], false), StartsLeft.unfound(leftFar, [here], true),
                StartsLeft.unfound(leftBar, [], true)], ["unheard", "unreached", "gone"]);
        Expect.same("and Agents has words for each it stays at, and for its row's side",
            ["unheard", "unreached", "away"].map(word => typeof machine[word]),
            ["string", "string", "string"]);

        // Cleared, his u puts one back as it was.
        Expect.same("a cell cleared is put back the last, once",
            [StartsLeft.putBack(StartsLeft.without(leftTwo, "Ab12Cd"), leftBar),
                StartsLeft.putBack(leftTwo, leftBar) === leftTwo], [[leftFar, leftBar], true]);

        // A start is kept from his Return until it's seen through.
        const given = { asked: began, token: "t-1", key: "verb:agents:start-new-work:words",
            words: "count the buoys", folder: "", on: "" };
        const askedOne = StartsLeft.asked(leftOne, given);
        Expect.same("a start asked is kept after what's held, by his Return, with the act "
            + "and the words to start it again by", askedOne, [leftBar, given]);
        Expect.same("one with no act, or no Return to name it, is none to keep",
            [StartsLeft.asked(leftOne, Object.assign({}, given, { key: "" })) === leftOne,
                StartsLeft.asked(leftOne, { token: "t-2", key: "k", words: "w" }) === leftOne],
            [true, true]);
        Expect.same("For You shows no start still asked, only the cell he left",
            StartsLeft.held(askedOne).map(each => each.key), ["on:waiting:started:Ab12Cd"]);
        Expect.same("it's found by his Return and by the token the daemon keeps it by, and "
            + "no token finds none",
            [StartsLeft.startAt(askedOne, began), StartsLeft.startBy(askedOne, "t-1"),
                StartsLeft.startBy(askedOne, ""), StartsLeft.startBy(askedOne, "t-9")],
            [given, given, null, null]);
        Expect.same("nor does it find a start kept with none", StartsLeft.startBy(
            StartsLeft.asked([], Object.assign({}, given, { token: "" })), ""), null);
        const many = Array.from({ length: 25 }, (_, at) => at).reduce((kept, at) =>
            StartsLeft.asked(kept, Object.assign({}, given, { asked: began + at })), leftOne);
        Expect.same("past twenty asked and unshown the oldest go, and what For You shows stays",
            [many.length, many[0], many[1].asked, many[20].asked],
            [21, leftBar, began + 5, began + 24]);
        Expect.same("been to a cell that names none, no start is let go",
            StartsLeft.without(askedOne, "") === askedOne, true);
        const beside = "/run/user/1000/quickshell-held";
        Expect.same("a shell started alone watches its starts at once, whatever it serves, "
            + "and one loaded held beside another only once it's released to serve, however "
            + "long the handover takes, so a start is told by one shell",
            [StartsLeft.watches(undefined, false), StartsLeft.watches("", undefined),
                StartsLeft.watches(beside, false), StartsLeft.watches(beside, undefined),
                StartsLeft.watches(beside, true)], [true, true, false, false, true]);

        // One whose shell went before any answer came is ended by the next.
        const patience = 75 * 1000;
        const orphan = Object.assign({}, given, { asked: began + 1000, token: "t-2" });
        const two = StartsLeft.asked(askedOne, orphan);
        Expect.same("a start with no end and no hold, asked by another shell long enough "
            + "ago that its asker would have ended it, is one to ask the daemon of; this "
            + "shell's own is not, and one too new waits out the rest",
            [StartsLeft.unheard(two, ["t-1"], began + 1000 + patience, patience),
                StartsLeft.unheard(two, [], began + patience, patience),
                StartsLeft.unheard(two, ["t-1", "t-2"], began + 2 * patience, patience)],
            [{ ask: [orphan], next: null }, { ask: [given], next: 1000 },
                { ask: [], next: null }]);
        Expect.same("this shell hears the end of those it's asking, checking, served a "
            + "record of or putting to the daemon, and of none it has only named before",
            StartsLeft.endsHeard({ "t-1": "asking", "t-2": "ended", "t-3": "told" },
                { "t-4": true }, ["t-5"], { "t-6": true }), ["t-1", "t-4", "t-5", "t-6"]);
        Expect.same("with two too new, the next look is as the sooner of them is due",
            StartsLeft.unheard(two, [], began + patience - 500, patience),
            { ask: [], next: 500 });
        const hold = { started: true, machine: "heron", held: "h-7" };
        Expect.same("one coming up is watched, and one that failed is shown, so neither "
            + "is asked of",
            [StartsLeft.answered(two, began, told(hold, "started"), began),
                StartsLeft.answered(two, began, told({ started: false, why: "no" }, "no"),
                    began)].map(kept => StartsLeft.unheard(kept, [], began + 2 * patience,
                patience).ask), [[orphan], [orphan]]);
        Expect.same("one the daemon keeps no more has no end to come, so it's ended here; "
            + "one it still keeps ends by its record; with no answer none is ended",
            [StartsLeft.unkept([given, orphan], { kept: ["t-1"] }, two, []),
                StartsLeft.unkept([given, orphan], { kept: [] }, two, []),
                StartsLeft.unkept([given, orphan], null, two, []),
                StartsLeft.unkept([given, orphan], { error: "no" }, two, [])],
            [[orphan], [given, orphan], [], []]);
        Expect.same("nor is one ended, or served to this shell, while the daemon was asked",
            [StartsLeft.unkept([given, orphan], { kept: [] },
                StartsLeft.ended(two, orphan.asked), []),
                StartsLeft.unkept([given, orphan], { kept: [] }, two, ["t-1"])],
            [[given], [orphan]]);

        // Started, it's watched until its session is up, by a shell started again too.
        const how = { started: true, machine: "heron", held: "h-7" };
        const coming = StartsLeft.answered(askedOne, began,
            told(how, "started on heron"), began + 4000);
        Expect.same("answered started with a hold, it's kept with where to find its session",
            coming[1], Object.assign({}, given, { held: "h-7", machine: "heron" }));
        Expect.same("and For You still shows none of it",
            StartsLeft.held(coming).map(each => each.key), ["on:waiting:started:Ab12Cd"]);
        const again = StartsLeft.read(JSON.stringify(coming), []);
        Expect.same("what's written is read back whole by the next shell", again, coming);
        Expect.same("which watches the one still coming up from then, never taking the keys, "
            + "its Return kept so its end is journalled",
            StartsLeft.watched(again, began + 9 * minute, []),
            [{ key: given.key, held: "h-7", machine: "heron", since: began + 9 * minute,
                asked: began, keys: -1, words: "count the buoys", on: "" }]);
        // A start watched again, and the cell left of it, said the provider's name of
        // a machine every row of Agents says as its node calls it.
        const calledHold = { started: true, machine: "provider-heron-17", held: "h-7",
            called: "heron" };
        const calledKept = StartsLeft.answered(askedOne, began, told(calledHold, "started"),
            began);
        Expect.same("a start answered with what its machine is called keeps it beside the whole"
            + " name, and is watched and left saying both",
            [calledKept.filter(StartsLeft.begun).map(one => [one.machine, one.called]),
                StartsLeft.watched(calledKept, began, []).map(one => [one.machine, one.called]),
                StartsLeft.left([], { address: "MN78OP", title: "", machine: "provider-heron-17",
                    at: began, called: "heron" }).map(one => [one.machine, one.called])],
            [[["provider-heron-17", "heron"]], [["provider-heron-17", "heron"]],
                [["provider-heron-17", "heron"]]]);
        Expect.same("a start still asked, one that failed, or one watched by its Return "
            + "already, is none to watch",
            [StartsLeft.watched(askedOne, began, []), StartsLeft.watched(StartsLeft.answered(
                coming, began, told({ lost: true }, "lost"), began), began, []),
                StartsLeft.watched(again, began, [{ asked: began }])], [[], [], []]);
        Expect.same("its cell stood, and it's kept no more",
            StartsLeft.ended(coming, began), leftOne);
        Expect.same("ended where none is kept, the list is the same one",
            StartsLeft.ended(leftOne, began) === leftOne, true);
        Expect.same("started with no hold to find it by, it's kept no more",
            StartsLeft.answered(askedOne, began, told({ started: true, machine: "heron",
                held: "" }, "started on heron"), began), leftOne);
        Expect.same("stepped back to pick where it starts, nothing told, it's kept no more",
            StartsLeft.answered(askedOne, began, told({ started: false, why: "nowhere" }, ""),
                began), leftOne);
        Expect.same("an end of a start that isn't kept changes nothing",
            StartsLeft.answered(askedOne, began + 1, told(how, "x"), began) === askedOne,
            true);

        // Failed, For You holds it saying so until he starts it again or clears it.
        const refused = StartsLeft.answered(askedOne, began, told({ started: false,
            why: "no machine takes it" }, "no machine takes it; say it again"), began + 2000);
        Expect.same("refused, it's kept failed with what he was told and when",
            refused[1], Object.assign({}, given, { failed: "no machine takes it; say it again",
                how: "refused", at: began + 2000 }));
        Expect.same("For You shows it after the cell he left, by a key of its own",
            StartsLeft.held(refused).map(each => [each.key, each.at]),
            [["on:waiting:started:Ab12Cd", began], [`on:waiting:unstarted:${began}`,
                began + 2000]]);
        const unanswered = StartsLeft.answered(askedOne, began, told({ started: false,
            unanswered: true, why: "nothing answered" }, "nothing answered"), began + minute);
        Expect.same("unanswered, it's kept as that, since it may yet start",
            [unanswered[1].how, unanswered[1].failed], ["unanswered", "nothing answered"]);
        Expect.same("answered late as started, it failed no more and is watched",
            StartsLeft.answered(unanswered, began, told(how, ""), began + 2 * minute)[1],
            Object.assign({}, given, { held: "h-7", machine: "heron" }));
        Expect.same("answered late as refused, it says the refusal",
            StartsLeft.answered(unanswered, began, told({ started: false, why: "no" }, "no"),
                began + 2 * minute)[1].how, "refused");
        const lost = StartsLeft.answered(coming, began, told({ lost: true },
            "started on heron, but not up"), began + 15 * minute);
        Expect.same("started, its session never up in the time watched, it's kept as lost "
            + "and finds no session by a hold any more",
            lost[1], Object.assign({}, given, { failed: "started on heron, but not up",
                how: "lost", at: began + 15 * minute }));
        Expect.same("cleared, or started again, it's kept no more",
            StartsLeft.ended(refused, began), leftOne);
        Expect.same("a failed start is read back whole by the next shell",
            StartsLeft.read(JSON.stringify(refused), []), refused);
        Expect.same("a cell that ended takes no start with it, failed or not",
            [StartsLeft.standing(refused, []), StartsLeft.standing(askedOne, [])],
            [[refused[1]], [given]]);
        Expect.same("past twenty asked and unshown, a start that failed stays, as For You "
            + "shows it", Array.from({ length: 25 }, (_, at) => at).reduce((kept, at) =>
                StartsLeft.asked(kept, Object.assign({}, given, { asked: began + 1 + at,
                    words: `count ${at}` })), refused).slice(0, 2), refused);
        Expect.same("asked again alike, by the same act, words and place, the one that "
            + "failed gives way to it, and one for another place stays",
            [StartsLeft.asked(refused, Object.assign({}, given, { asked: began + minute }))
                .map(one => one.asked ?? one.address),
                StartsLeft.asked(refused, Object.assign({}, given, { asked: began + minute,
                    on: "cloud" })).length], [["Ab12Cd", began + minute], 3]);
        Expect.same("cleared, his u puts it back once, and one out of shape never",
            [StartsLeft.putBack(leftOne, refused[1]), StartsLeft.putBack(refused, refused[1])
                === refused, StartsLeft.putBack(leftOne, { asked: began }) === leftOne],
            [refused, true, true]);

        // Start Again asks as the row says, and its Return never does nothing.
        Expect.same("one that went unanswered may have started, so it isn't forgotten as "
            + "made, and his first Return says when it was asked",
            [refused[1], lost[1], unanswered[1]].map(one => StartsLeft.forgets(one)),
            [true, true, false]);
        Expect.same("asked, or heard as one under way, its row leaves and the foot says so; "
            + "told when it was asked, the foot says that and it stays; refused, the "
            + "refusal's own telling is all",
            ["asked", "heard", "again", "busy", "refused", "outside"].map(did =>
                StartsLeft.again(did)), [{ leaves: true, says: true },
                { leaves: true, says: true }, { leaves: false, says: true },
                { leaves: false, says: false }, { leaves: false, says: false },
                { leaves: false, says: false }]);

        // What's read back is only what's whole.
        Expect.same("a file that holds no list holds none, or what the reader says of it",
            [StartsLeft.read("", []), StartsLeft.read("{", []),
                StartsLeft.read("{\"address\":\"A\"}", []), StartsLeft.read("", null)],
            [[], [], [], null]);
        Expect.same("and one out of shape in a list is left out of it, a start with no "
            + "plain place to start in among them",
            StartsLeft.read(JSON.stringify([{ address: "QR90ST" }, leftBar, null, 4,
                { asked: began, key: "" }, Object.assign({}, given, { folder: ["/"] }),
                Object.assign({}, given, { on: 4 }), given]), []), [leftBar, given]);

        // Each end says itself at the row's side, in words Agents has.
        const things = written();
        const said = things.find(one => one.id === "agents:start-new-work")?.said ?? {};
        Expect.same("each end a start comes to has its words at the row's side",
            [refused[1], unanswered[1], lost[1], { how: "other" }]
                .map(one => said[StartsLeft.sideWord(one)]),
            ["not started", "unanswered", "never came up", "not started"]);
        Expect.same("then where Start Again starts it: its folder by its last part, and "
            + "the place where that isn't here",
            [refused[1], Object.assign({}, lost[1], { folder: "/home/joel/src/buoys/",
                on: "cloud" }), Object.assign({}, unanswered[1], { on: "heron" })]
                .map(one => StartsLeft.sideSaid(one, said)),
            ["not started", "never came up \u00b7 buoys \u00b7 cloud", "unanswered \u00b7 heron"]);

        // Two folders of one name are told apart at the side.
        const buoys = "/home/joel/src/buoys";
        const others = [buoys, "/home/joel/work/buoys/", "/home/joel/src/nets", "//sea/buoys"];
        Expect.same("a folder is said by its last part while no other ends on it, and one "
            + "that is the same folder is no other",
            [StartsLeft.folderSaid(buoys, []), StartsLeft.folderSaid(`${buoys}/`, [buoys,
                "/home/joel/src/nets"]), StartsLeft.folderSaid("", [buoys])],
            ["buoys", "buoys", ""]);
        Expect.same("with others of its last part, it's said by as many parts as tell it "
            + "from each, and a zone by its name is told from a folder alike",
            [buoys, "/home/joel/work/buoys", "//sea/buoys"]
                .map(folder => StartsLeft.folderSaid(folder, others)),
            ["src/buoys", "work/buoys", "sea/buoys"]);
        Expect.same("one another ends on all of is said whole",
            [StartsLeft.folderSaid("/src/buoys", ["/home/joel/src/buoys"]),
                StartsLeft.folderSaid("src/buoys", ["/home/joel/src/buoys"])],
            ["/src/buoys", "src/buoys"]);
        Expect.same("told apart only far up, it's cut to the part that tells it and its "
            + "last, and one short enough is said with every part between",
            [StartsLeft.folderSaid("/trees/harbour-master/checkouts/main/buoys",
                ["/trees/harbour-pilot/checkouts/main/buoys"]),
                StartsLeft.folderSaid("/a/x/main/buoys", ["/a/y/main/buoys"])],
            ["harbour-master/\u2026/buoys", "x/main/buoys"]);
        const trees = ["master/checkouts/main", "master/checkouts/next", "pilot/checkouts/main",
            "pilot/checkouts/next"].map(tree => `/trees/harbour-${tree}/buoys`);
        Expect.same("cut, every part that tells it from another stays, so two told apart "
            + "by a part between never read alike again",
            trees.map(folder => StartsLeft.folderSaid(folder, trees)),
            ["harbour-master/\u2026/main/buoys", "harbour-master/\u2026/next/buoys",
                "harbour-pilot/\u2026/main/buoys", "harbour-pilot/\u2026/next/buoys"]);
        const between = (many, under) => `/a/${under ?? "x"}/${"m".repeat(many)}/buoys`;
        Expect.same("it's cut only past thirty-two letters, and never where each of its "
            + "parts tells it apart",
            [StartsLeft.folderSaid(between(24), [between(24, "y")]),
                StartsLeft.folderSaid(between(25), [between(25, "y")]),
                StartsLeft.folderSaid(`/a/${"x".repeat(30)}/buoys`, ["/a/y/buoys"])],
            [`x/${"m".repeat(24)}/buoys`, "x/\u2026/buoys", `${"x".repeat(30)}/buoys`]);
        Expect.same("the folders one could be taken for are those of the starts kept",
            StartsLeft.folders([leftBar, given, Object.assign({}, refused[1],
                { folder: buoys })]), ["", buoys]);
        Expect.same("and the row's side says it so, between its end and its place",
            StartsLeft.sideSaid(Object.assign({}, lost[1], { folder: buoys, on: "cloud" }),
                said, others), "never came up \u00b7 src/buoys \u00b7 cloud");
        Expect.same("and Return on its row is named for what it does",
            things.find(one => one.id === "verb:agents:start-new-work:again")?.name,
            "Start Again");
    }
}
