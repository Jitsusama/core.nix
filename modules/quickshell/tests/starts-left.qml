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
        Expect.same("a parked cell is listed as a running one is, so it stays, and while each "
            + "still stands the list is the same one",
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

        // Started, it's watched until its session is up, by a shell started again too.
        const how = { started: true, machine: "heron", held: "h-7" };
        const coming = StartsLeft.answered(askedOne, began,
            told(how, "started on heron"), began + 4000);
        Expect.same("answered started with a hold, it's kept with where to find its session",
            coming[1], Object.assign({}, given, { held: "h-7", machine: "heron",
                since: began + 4000 }));
        Expect.same("and For You still shows none of it",
            StartsLeft.held(coming).map(each => each.key), ["on:waiting:started:Ab12Cd"]);
        const again = StartsLeft.read(JSON.stringify(coming));
        Expect.same("what's written is read back whole by the next shell", again, coming);
        Expect.same("which watches the one still coming up from then, never taking the keys, "
            + "its Return kept so its end is journalled",
            StartsLeft.watched(again, began + 9 * minute),
            [{ key: given.key, held: "h-7", machine: "heron", since: began + 9 * minute,
                asked: began, keys: -1, words: "count the buoys", on: "" }]);
        Expect.same("a start still asked, or one that failed, is none to watch",
            [StartsLeft.watched(askedOne, began), StartsLeft.watched(StartsLeft.answered(
                coming, began, told({ lost: true }, "lost"), began), began)], [[], []]);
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
            Object.assign({}, given, { held: "h-7", machine: "heron",
                since: began + 2 * minute }));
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
            StartsLeft.read(JSON.stringify(refused)), refused);

        // What's read back is only what's whole.
        Expect.same("a file that holds no list holds none",
            [StartsLeft.read(""), StartsLeft.read("{"), StartsLeft.read("{\"address\":\"A\"}")],
            [[], [], []]);
        Expect.same("and one out of shape in a list is left out of it",
            StartsLeft.read(JSON.stringify([{ address: "QR90ST" }, leftBar, null, 4,
                { asked: began, key: "" }, given])), [leftBar, given]);

        // Each end says itself at the row's side, in words Agents has.
        const things = written();
        const said = things.find(one => one.id === "agents:start-new-work")?.said ?? {};
        Expect.same("each end a start comes to has its words at the row's side",
            [refused[1], unanswered[1], lost[1], { how: "other" }]
                .map(one => said[StartsLeft.sideWord(one)]),
            ["not started", "unanswered", "never came up", "not started"]);
        Expect.same("and Return on its row is named for what it does",
            things.find(one => one.id === "verb:agents:start-new-work:again")?.name,
            "Start Again");
    }
}
