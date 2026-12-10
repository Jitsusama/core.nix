// What the launcher keeps to say as it next opens, run in Qt's own
// JavaScript engine, the one the shell runs it in. The
// `a-word-told-shut-waits-beside-the-others` check copies
// modules/quickshell/launcher/ToldShut.js and tests/lib/Expect.js beside
// this file and runs `qml -platform offscreen told-shut.qml`. Each case is
// a press told while the launcher was shut, and what its next opening says.
import QtQuick
import "ToldShut.js" as ToldShut
import "Expect.js" as Expect

QtObject {
    // What waits once each of `tells` (told, at, loose, and what it's
    // about where its teller says) was told in turn, as tellOnOpen keeps it.
    function kept(tells) {
        let waiting = [];
        for (const one of tells)
            waiting = ToldShut.waiting(waiting,
                ToldShut.tell(one.told, one.loose, one.about, one.at));
        return waiting;
    }
    // The words `said` as the foot draws them, each its mark and word, in
    // order from its left end to Return's.
    function shown(said) {
        return ToldShut.drawn(said).map(one => one.slice(0, 2).join(" "));
    }
    // What an opening at `now` says after `tells`, as the foot draws its
    // words, in one line.
    function opened(tells, now) {
        const due = ToldShut.due(kept(tells), now);
        return { words: shown(due.said).join(" | "),
            loose: due.loose, lapsed: due.lapsed };
    }

    readonly property real minute: 60 * 1000
    readonly property var coming: [["Quest A", "may yet come", "alert"]]
    readonly property var asleep: [["Quest B", "is asleep", "alert"]]
    readonly property var came: [["Quest A", "came after all", "text"]]

    Component.onCompleted: Expect.run(() => {
        Expect.same("a word told shut is said as it opens",
            opened([{ told: asleep, at: 0 }], minute).words, "Quest B is asleep");
        Expect.same("a late word about one press leaves a newer press's about another",
            opened([{ told: asleep, at: 0 }, { told: came, at: minute }], 2 * minute).words,
            "Quest B is asleep | Quest A came after all");
        Expect.same("a newer word about the same session takes the older's place",
            opened([{ told: coming, at: 0 }, { told: came, at: minute }], 2 * minute).words,
            "Quest A came after all");
        Expect.same("a word told more than a quarter hour before it opens lapses",
            opened([{ told: asleep, at: 0 }], 15 * minute + 1),
            { words: "", loose: false, lapsed: 1 });
        Expect.same("one told a quarter hour before is said still",
            opened([{ told: asleep, at: 0 }], 15 * minute).words, "Quest B is asleep");
        // What waited for an opening of his own joins what waits for any as
        // his chord opens the launcher: each where its time puts it, the
        // later told of two about the same staying, to lapse as any does.
        const own = kept([{ told: came, at: minute }]);
        const joinedTo = (tells, at) => shown(ToldShut.due(ToldShut.joined(kept(tells), own),
            at).said).join(" | ");
        Expect.same("what waited for his own opening is said beside what waited for any",
            joinedTo([{ told: asleep, at: 0 }], 2 * minute),
            "Quest B is asleep | Quest A came after all");
        Expect.same("and takes the place of an older word about the same",
            joinedTo([{ told: coming, at: 0 }], 2 * minute), "Quest A came after all");
        Expect.same("one that waited for his own past a quarter hour lapses as any",
            joinedTo([{ told: asleep, at: 10 * minute }], 16 * minute + 1), "Quest B is asleep");
        Expect.same("an older word of his gives way to a newer about the same",
            joinedTo([{ told: coming, at: 2 * minute }], 3 * minute), "Quest A may yet come");
        Expect.same("and stands before a newer word about another, Return's end the newer's",
            joinedTo([{ told: asleep, at: 2 * minute }], 3 * minute),
            "Quest A came after all | Quest B is asleep");
        const alone = kept([{ told: asleep, at: 0 }]);
        Expect.same("with none waiting for his own, what waits is as it was",
            ToldShut.joined(alone, []), alone);
        Expect.same("only the lapsed word goes",
            opened([{ told: asleep, at: 0 }, { told: came, at: 10 * minute }], 20 * minute),
            { words: "Quest A came after all", loose: false, lapsed: 1 });
        Expect.same("words are loose only where each is",
            [opened([{ told: asleep, at: 0, loose: true }], minute).loose,
                opened([{ told: asleep, at: 0, loose: true }, { told: came, at: 0 }],
                    minute).loose],
            [true, false]);
        const started = [["Start New Work", "asked", "text"], ["Start New Work", "up", "text"]];
        Expect.same("a start's words under one mark are each kept",
            opened([{ told: started, at: 0 }], minute).words,
            "Start New Work up | Start New Work asked");
        const both = kept([{ told: asleep, at: 0 }, { told: started, at: 0 }]);
        Expect.same("taking a start's words back leaves another's",
            ToldShut.said(ToldShut.without(both, started)).map(one => one[0]), ["Quest B"]);
        Expect.same("and so does taking them back from what an opening said",
            ToldShut.said(ToldShut.without(ToldShut.due(both, minute).tells, started))
                .map(one => one[0]),
            ["Quest B"]);
        // An act refused says its why, then the failed mark every refusal
        // shares (Becoming.js's told), and is about the act it answers.
        const refused = (why, what) => [[why, "", "muted"], ["x", what, "alert"]];
        Expect.same("a second act refused while shut leaves the first's whole",
            opened([{ told: refused("timed out", "VPN not connected"), at: 0,
                about: "VPN not connected" },
            { told: refused("no answer", "Home not disconnected"), at: minute,
                about: "Home not disconnected" }], 2 * minute).words,
            "x VPN not connected | timed out  | x Home not disconnected | no answer ");
        Expect.same("a refusal beside a session's word is drawn whole beside it",
            opened([{ told: refused("timed out", "VPN not connected"), at: 0,
                about: "VPN not connected" }, { told: came, at: 0 }], minute).words,
            "x VPN not connected | timed out  | Quest A came after all");
        Expect.same("and the same act refused again takes its place whole",
            opened([{ told: refused("no answer", "VPN not connected"), at: 0,
                about: "VPN not connected" },
            { told: refused("timed out", "VPN not connected"), at: minute,
                about: "VPN not connected" }], 2 * minute).words,
            "x VPN not connected | timed out ");
        // A walk's tallies mark each count by the count, and are about the
        // walk (Agents.qml's tellAll), so only its newest is said.
        const tally = (gone, reopened) => [[String(gone), "gone", "alert"],
            [String(reopened), "reopened"]];
        Expect.same("a walk's newest tally alone is said",
            opened([{ told: tally(1, 3), at: 0, about: "reopen them all" },
                { told: tally(2, 2), at: 0, about: "reopen them all" },
                { told: tally(3, 1), at: 0, about: "reopen them all" }], minute).words,
            "1 reopened | 3 gone");
        // Taking one back from what an opening said, as a start takes back
        // its words (Launcher.qml's untell), with the foot showing them still
        // or not.
        const two = ToldShut.due(both, minute);
        const openedTwo = { tells: two.tells, said: two.said };
        const shownStill = ToldShut.untold(openedTwo, two.said, started, true);
        Expect.same("one taken back while the foot shows them says the rest",
            [shownStill.foot.map(one => one[0]), shownStill.state.said === shownStill.foot],
            [["Quest B"], true]);
        Expect.same("one taken back after a key let them go says nothing again",
            ToldShut.untold(openedTwo, two.said, started, false),
            { state: { tells: [], said: null }, foot: [] });
        Expect.same("one taken back from a foot saying something else leaves it",
            ToldShut.untold(openedTwo, [["q", "does nothing"]], started, true).foot, null);
        Expect.same("words said alone are cleared when taken back",
            ToldShut.untold(openedTwo, started, started, true).foot, []);
        Expect.same("words no tell holds leave the foot",
            ToldShut.untold(openedTwo, two.said, coming, true).foot, null);
        // An offer's foot said beside the tells that waited with it.
        const offer = [["link", "from Quest C", "text"]];
        const withOffer = ToldShut.due(kept([{ told: asleep, at: 0 },
            { told: offer, at: 0, about: "from Quest C" }]), minute);
        const offered = { tells: withOffer.tells, said: withOffer.said };
        Expect.same("an offer said among other tells is said",
            [ToldShut.among(offered, withOffer.said, offer),
                ToldShut.among(offered, [["q", "does nothing"]], offer),
                ToldShut.among(offered, withOffer.said, came)],
            [true, false, false]);
        // Fitted into a foot with room for `words` words, as the foot
        // weighs them (Launcher.qml's keysFittedIn).
        const roomFor = words => keys => keys.length <= words;
        const refusals = ToldShut.due(kept([
            { told: refused("timed out", "VPN not connected"), at: 0,
                about: "VPN not connected" },
            { told: refused("no answer", "Home not disconnected"), at: 0,
                about: "Home not disconnected" }]), minute).tells;
        const newestWhole = ["no answer", "x"];
        Expect.same("a narrow foot gives the oldest refusal way whole",
            ToldShut.fitting(refusals, roomFor(3)).map(one => one[0]), newestWhole);
        // A look link's word told after the refusals answers the act just
        // made, and its first word is the one Return's place is sized from
        // (Launcher.qml's foot.returnPlace).
        const linked = ToldShut.due(kept([
            { told: refused("timed out", "VPN not connected"), at: 0,
                about: "VPN not connected" },
            { told: refused("no answer", "Home not disconnected"), at: 0,
                about: "Home not disconnected" },
            { told: offer, at: 0, about: "from Quest C" }]), minute).tells;
        Expect.same("a narrow foot keeps the first word Return was sized from",
            ToldShut.fitting(linked, roomFor(3))[0], ToldShut.said(linked)[0]);
        Expect.same("and keeps the newest tell, giving the oldest way whole",
            shown(ToldShut.fitting(linked, roomFor(3))),
            ["x Home not disconnected", "no answer ", "link from Quest C"]);
        Expect.same("and a foot with room for one word keeps the newest",
            ToldShut.fitting(linked, roomFor(1)), offer);
        Expect.same("and says both where both fit, each why beside its own what",
            shown(ToldShut.fitting(refusals, roomFor(4))),
            ["x VPN not connected", "timed out ", "x Home not disconnected", "no answer "]);
        // The foot's words handed through a Binding may come back a copy.
        const said = ToldShut.said(refusals);
        Expect.same("the foot's words are the opening's whether the same list or a copy",
            [ToldShut.sameWords(said, said),
                ToldShut.sameWords(JSON.parse(JSON.stringify(said)), said),
                ToldShut.sameWords(said.slice(0, 2), said), ToldShut.sameWords(said, null)],
            [true, true, false, false]);
        Expect.same("the one tell left is left for the foot to cut",
            ToldShut.fitting(refusals, roomFor(1)).map(one => one[0]), newestWhole);
        // A kept card says what waits as it's drawn, and fills in after
        // (Launcher.qml's beginOpening and sayTold).
        const whyGone = [["Quest A", "its session isn't here", "alert"]];
        const drawnKept = ToldShut.due(kept([{ told: whyGone, at: 0, about: "Quest A" }]),
            minute);
        const drawnState = { tells: drawnKept.tells, said: drawnKept.said };
        const cameSince = kept([{ told: asleep, at: minute }]);
        Expect.same("a word come before a kept card fills in is said beside its why",
            shown(ToldShut.said(ToldShut.besides(drawnState, drawnKept.said, true, cameSince))),
            ["Quest A its session isn't here", "Quest B is asleep"]);
        Expect.same("and alone once a key let the why go",
            shown(ToldShut.said(ToldShut.besides(drawnState, drawnKept.said, false, cameSince))),
            ["Quest B is asleep"]);
        Expect.same("and alone where the foot says something else",
            ToldShut.besides(drawnState, [["q", "does nothing"]], true, cameSince), cameSince);
        Expect.same("a newer word about the same takes the why's place as it fills in",
            shown(ToldShut.said(ToldShut.besides(drawnState, drawnKept.said, true,
                kept([{ told: came, at: minute, about: "Quest A" }])))),
            ["Quest A came after all"]);
        // Shut while the foot still says a tell said outright (Launcher.qml's
        // closing): an act that shut the launcher a frame on told it, unread.
        const outright = ToldShut.tell(whyGone, true, "Quest A", 0);
        const noneSaid = { tells: [], said: null };
        const stood = { outright, state: noneSaid, offered: null };
        const shutOn = ToldShut.shutSaid(stood, whyGone, true, cameSince);
        Expect.same("a tell the launcher shut on waits before what came since, as it was told",
            [shutOn.map(one => one.about),
                shutOn.slice(0, 1).map(one => [one.told === whyGone, one.at, one.loose])],
            [["Quest A", "Quest B"], [[true, 0, true]]]);
        Expect.same("and gives way to a newer one about the same, come since",
            ToldShut.shutSaid(stood, whyGone, true,
                kept([{ told: coming, at: minute }])).map(one => one.told), [coming]);
        Expect.same("and, kept as it was told, lapses a quarter hour after that",
            ToldShut.due(shutOn, 15 * minute + 1).tells.map(one => one.about), ["Quest B"]);
        // Shut with no key while the foot still says what the opening said, or
        // what a kept card said as it was drawn, shut before it filled in
        // (Launcher.qml's unopened).
        const openingSaid = { outright: null, state: drawnState, offered: null };
        const shutEarly = ToldShut.shutSaid(openingSaid, drawnKept.said, true, cameSince);
        Expect.same("the tells an opening said, shut on with no key, wait again, older first",
            shutEarly.map(one => one.about), ["Quest A", "Quest B"]);
        Expect.same("and so each lapses a quarter hour after it was told",
            [ToldShut.due(shutEarly, 15 * minute + 1).tells.map(one => one.about),
                ToldShut.due(shutEarly, 16 * minute + 1).tells.length],
            [["Quest B"], 0]);
        const twoKept = ToldShut.due(kept([{ told: whyGone, at: 0, about: "Quest A" },
            { told: asleep, at: minute }]), 2 * minute);
        Expect.same("two an opening said wait again in the order told, each stamped as it was",
            ToldShut.shutSaid({ outright: null, offered: null,
                state: { tells: twoKept.tells, said: twoKept.said } }, twoKept.said, true,
                kept([{ told: offer, at: 3 * minute, about: "from Quest C" }]))
                .map(one => [one.about, one.at]),
            [["Quest A", 0], ["Quest B", minute], ["from Quest C", 3 * minute]]);
        // A page's offer says where its words came from as a tell (Launcher.qml's
        // toldWhence), which shut, the line holds no words of.
        const offerTold = ToldShut.tell(offer, true, "from Quest C", 0);
        Expect.same("but for where a page's words came from, said among them or alone",
            [ToldShut.shutSaid({ outright: null, state: offered, offered: offer },
                withOffer.said, true, []).map(one => one.told),
                ToldShut.shutSaid({ outright: offerTold, state: noneSaid, offered: offer },
                    offer, true, cameSince) === cameSince],
            [[asleep], true]);
        Expect.same("one a key let go, or another word took the place of, isn't kept",
            [ToldShut.shutSaid(stood, whyGone, false, cameSince),
                ToldShut.shutSaid(stood, [["q", "does nothing"]], true, cameSince),
                ToldShut.shutSaid({ outright: null, state: noneSaid, offered: null },
                    whyGone, true, cameSince),
                ToldShut.shutSaid({ state: noneSaid, offered: null }, [], true, cameSince),
                ToldShut.shutSaid(openingSaid, drawnKept.said, false, cameSince),
                ToldShut.shutSaid(openingSaid, [["q", "does nothing"]], true, cameSince)]
                .map(one => one === cameSince), [true, true, true, true, true, true]);
        // Said while the launcher is shut (Launcher.qml's say), as an answer heard
        // after its Return shut it: no key comes to a shut launcher to let it go.
        const heard = [["answered", ""]];
        const shut = { up: false, walked: false };
        const saidLate = ToldShut.saidShut(cameSince, shut, { keys: heard, loose: true },
            2 * minute);
        Expect.same("a word said while the launcher is shut waits as a tell, after what waits",
            [saidLate.map(one => [one.about, one.at, one.loose]),
                saidLate.map(one => one.told === asleep), saidLate.map(one => one.told === heard)],
            [[["Quest B", minute, false], ["answered", 2 * minute, true]],
                [true, false], [false, true]]);
        Expect.same("and lapses a quarter hour after it was said, not after the one before it",
            [ToldShut.due(saidLate, 16 * minute + 1).tells.map(one => one.about),
                ToldShut.due(saidLate, 17 * minute + 1).tells.length],
            [["answered"], 0]);
        const heardAgain = [["answered", "twice"]];
        Expect.same("and one said after it about the same takes its place, words and all",
            ToldShut.saidShut(saidLate, shut, { keys: heardAgain }, 3 * minute)
                .map(one => [one.about, one.at, one.loose, one.told === heardAgain]),
            [["Quest B", minute, false, false], ["answered", 3 * minute, false, true]]);
        Expect.same("where one about another waits beside it",
            ToldShut.saidShut(saidLate, shut, { keys: [["not opened", "its node is away"]] },
                3 * minute).map(one => [one.about, one.at]),
            [["Quest B", minute], ["answered", 2 * minute], ["not opened", 3 * minute]]);
        Expect.same("but the foot takes a word said open or opening, and no words at all",
            [ToldShut.saidShut(cameSince, { up: true, walked: false },
                { keys: heard, loose: true }, 2 * minute),
                ToldShut.saidShut(cameSince, shut, { keys: [] }, 2 * minute)],
            [null, null]);
        // Said while a walk from outside runs an act (Launcher.qml's walkedRun):
        // a notice would let any program put one on his screen.
        const walk = { keys: heard, loose: true };
        Expect.same("and one said shut as a walk from outside runs an act waits for no opening",
            [ToldShut.saidShut(cameSince, { up: false, walked: true }, walk, 2 * minute)
                === cameSince,
                ToldShut.saidShut(cameSince, { up: true, walked: true }, walk, 2 * minute),
                ToldShut.saidShut(cameSince, { up: false, walked: true }, { keys: [] },
                    2 * minute)],
            [true, null, null]);
        // Told as a walked act runs (Launcher.qml's tellOnOpen), its refusal the
        // commoner road.
        const refusal = ToldShut.tell([["Ebb Tide", "not reopened"]], true, "Ebb Tide",
            2 * minute);
        Expect.same("one told shut as a walked act runs waits for none, where his own waits",
            [ToldShut.toldShut(cameSince, refusal, true) === cameSince,
                ToldShut.toldShut(cameSince, refusal, false).map(one => [one.about, one.at])],
            [true, [["Quest B", minute], ["Ebb Tide", 2 * minute]]]);
        Expect.same("and one a walked act told on an open launcher isn't kept as said outright",
            [ToldShut.outrightOf(refusal, true), ToldShut.outrightOf(refusal, false) === refusal],
            [null, true]);
        // A walker that opens the launcher, walks an act refused there and
        // shuts it again, no key of his between.
        const shutOnWalked = walked => ToldShut.shutSaid({ state: noneSaid, offered: null,
            outright: ToldShut.outrightOf(refusal, walked) }, refusal.told, true, cameSince);
        Expect.same("so the launcher shut on it leaves nothing, where his own waits again",
            [shutOnWalked(true) === cameSince, shutOnWalked(false).map(one => one.about)],
            [true, ["Ebb Tide", "Quest B"]]);
        Expect.same("a lapsed tell counts its words",
            opened([{ told: tally(1, 3), at: 0, about: "reopen them all" }],
                15 * minute + 1).lapsed,
            2);
    })
}
