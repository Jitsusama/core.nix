// Where a start typed on Super+S's line begins when his words say no place and nothing
// else does, run in Qt's own JavaScript engine, the one the shell runs it in: that Return
// asks him rather than starting, which places he's offered as he types, which one a word
// of his picks, what a start goes by once he has, and what becomes of a Return that
// waited for the places. The
// `the-talk-line-says-what-became-of-its-words` check copies modules/quickshell/TalkWhere.js,
// TalkStarts.js, whose own reading of how the places stand the waiting is held to,
// tests/lib/Expect.js, tests/lib/Beside.js and Agents' own words as words.json beside
// this file and runs `qml -platform offscreen talk-where.qml` after talk-over.qml.
import QtQuick
import "Beside.js" as Beside
import "Expect.js" as Expect
import "TalkStarts.js" as Starts
import "TalkWhere.js" as Where

QtObject {
    Component.onCompleted: Expect.run(() => {
        // In the Cloud's rows as Cloud.js's wheres gives them, a zone among the
        // repositories, and the node's own names for zones never checked out here.
        const wheres = [{ folder: "/src/reef", start: "//system/reef" },
            { folder: "/src/core.nix", start: "core.nix" },
            { folder: "/src/World", start: "World" },
            { folder: "/src/core.nix-2", start: "core.nix" }];
        const zones = ["//areas/shoal", "//system/reef", "//system/reefer"];
        const places = Where.listed(wheres, zones);
        Expect.same("the places are each listed once, repositories ahead of zones",
            [places, Where.listed(null, undefined), Where.listed([{ start: "" }, {}], [])],
            [["core.nix", "World", "//system/reef", "//areas/shoal", "//system/reefer"], [], []]);

        // What the foot goes by, as TalkStarts.js's aheadOf gives it.
        const nowhere = { place: "", over: false, listed: true, coming: false, none: false,
            unlisted: "", named: "", near: "" };
        const but = changed => Object.assign({}, nowhere, changed);
        Expect.same("a start that says no place, the places heard, asks where",
            [Where.asks(nowhere, places), Where.asks(but({ over: true }), places)],
            [true, true]);
        Expect.same("and none that has a place, named one unlisted, or still waits to hear them",
            [Where.asks(but({ place: "core.nix" }), places),
                Where.asks(but({ named: "//areas/nowhere" }), places),
                Where.asks(but({ coming: true }), places),
                Where.asks(but({ listed: false, none: true }), places),
                Where.asks(but({ listed: false, unlisted: "no node" }), places),
                Where.asks(null, places), Where.asks(undefined, places)],
            [false, false, false, false, false, false, false]);
        Expect.same("nor one with a single place to begin at, or none, which leaves nothing to ask",
            [Where.asks(nowhere, ["core.nix"]), Where.asks(nowhere, []),
                Where.asks(nowhere, null)],
            [false, false, false]);

        const values = typed => Where.offered(places, typed).map(one => one.value);
        Expect.same("nothing typed offers every place, as listed",
            [values(""), values("  "), values(undefined)], [places, places, places]);
        Expect.same("what's typed offers those that start so, or whose last step does, first",
            [values("co"), values("reef"), values("//sys"), values("WOR"),
                Where.offered(["coral-reef", "//system/reef"], "reef").map(one => one.value)],
            [["core.nix"], ["//system/reef", "//system/reefer"],
                ["//system/reef", "//system/reefer"], ["World"],
                ["//system/reef", "coral-reef"]]);
        Expect.same("then those that only hold it, and none where nothing does",
            [values("o"), values("nix"), values("tern")],
            [["core.nix", "World", "//areas/shoal"], ["core.nix"], []]);
        const many = Array.from({ length: 2000 }, (_one, at) => `//zones/z${at}`);
        Expect.same("as many as a screen holds are offered of a long list, each a line to write",
            [Where.offered(many, "").length, Where.offered(many, "z199").length,
                Where.offered(many, "z1999")],
            [Where.MOST, 11, [{ value: "//zones/z1999", note: "" }]]);

        Expect.same("a place written whole is picked, a repository's capitals his to leave out",
            [Where.picked(places, "core.nix"), Where.picked(places, " world "),
                Where.picked(places, "//system/reef"), Where.picked(places, "//areas/shoal"),
                Where.picked(["World", "World-tools"], "world")],
            ["core.nix", "World", "//system/reef", "//areas/shoal", "World"]);
        Expect.same("a few letters pick the only place that goes by them, held inside it too",
            [Where.picked(places, "co"), Where.picked(places, "shoal"),
                Where.picked(places, "reefer"), Where.picked(places, "nix")],
            ["core.nix", "//areas/shoal", "//system/reefer", "core.nix"]);
        Expect.same("a zone's own name picks it though another's starts the same",
            [Where.picked(places, "reef"), Where.picked(places, "REEF"),
                Where.picked(["//system/reef", "//areas/reef", "//system/reefer"], "reef")],
            ["//system/reef", "//system/reef", ""]);
        Expect.same("and never one of several, nor one for nothing said or a word none holds",
            [Where.picked(places, "ree"), Where.picked(places, "o"), Where.picked(places, ""),
                Where.picked(places, "tern"), Where.picked(null, "core.nix"),
                Where.picked(["core.nix"], " ")],
            ["", "", "", "", "", ""]);

        // What the foot goes by as TalkStarts.js's aheadOf itself says it of how the
        // places stand, so a change to what it gives is met here: copied out by hand,
        // its shape could move and the wait end unseen (a council, 2026-12-10).
        const stood = (place, how) => Starts.aheadOf(place, false, Object.assign({ places: 0,
                asking: false, asked: true, unlisted: "", named: "", near: "" }, how));
        const coming = stood("", { asking: true });
        const unasked = stood("", { asked: false });
        const heard = stood("", { places: 5 });
        const failed = stood("", { unlisted: "no node" });
        const empty = stood("", {});
        const unlisted = stood("", { places: 5, named: "//areas/nowhere" });
        const found = stood("core.nix", { places: 5 });
        Expect.same("a Return waits while the places are asked for or never were, and nothing"
            + " says one", [Where.waits(coming), Where.waits(unasked),
                Where.waits({ coming: true })], [true, true, true]);
        Expect.same("and never once they're heard or not to be, nor with a place held or named",
            [Where.waits(heard), Where.waits(failed), Where.waits(empty),
                Where.waits(stood("core.nix", { asking: true })),
                Where.waits(stood("", { asking: true, named: "reef" })),
                Where.waits({ coming: undefined }), Where.waits(null), Where.waits(undefined)],
            [false, false, false, false, false, false, false, false]);

        // What becomes of a Return that waited: the line as he pressed, and as it
        // stands when the places are heard or its patience is out.
        const kept = { sent: "start a cell to mend the reef", to: "void", at: "s-1",
            own: "[]" };
        const line = more => Object.assign({ up: true, commanding: false, ahead: coming,
            places, sent: kept.sent, to: kept.to, at: kept.at, own: kept.own }, more);
        const becomes = (more, late) => Where.becomes(kept, line(more), late);
        Expect.same("with no Return waiting nothing becomes of one",
            [Where.becomes(null, line({}), false), Where.becomes(undefined, line({}), true)],
            [Where.NONE, Where.NONE]);
        Expect.same("one that waits waits on while the places are coming, and its patience out"
            + " begins nothing", [becomes({}, false), becomes({ ahead: unasked }, false),
                becomes({}, true), becomes({ ahead: unasked }, true)],
            [Where.WAIT, Where.WAIT, Where.LATE, Where.LATE]);
        Expect.same("heard, it asks him where among several or starts at the place found,"
            + " late or not", [becomes({ ahead: heard }, false), becomes({ ahead: heard }, true),
                becomes({ ahead: found }, false), becomes({ ahead: found }, true)],
            [Where.ASK, Where.ASK, Where.START, Where.START]);
        Expect.same("and with no place to begin at and none to ask about, nothing is begun",
            [becomes({ ahead: failed }, false), becomes({ ahead: empty }, false),
                becomes({ ahead: unlisted }, false), becomes({ ahead: heard, places: [] }, true)],
            [Where.NOWHERE, Where.NOWHERE, Where.NOWHERE, Where.NOWHERE]);
        // Each over places heard, which would ask him, and over a patience run out.
        const attached = "[{\"name\":\"+\"}]";
        const himself = [{ up: false }, { commanding: true }, { ahead: null },
            { own: attached },
            { own: attached, sent: `${kept.sent}\n\nAttached:\n- clipboard: x` },
            { ahead: null, sent: "start a cell to mend the reef\n\nIn thread: t" },
            { up: false, at: "s-2" }, { commanding: true, to: "other" }];
        Expect.same("it's let go by what he did himself where the line isn't as he pressed"
            + " it: put away, his : open, no start typed as a thread opens, or a register"
            + " attached, whatever else moved with it",
            [himself.map(more => becomes(Object.assign({ ahead: heard }, more), false)),
                himself.map(more => becomes(more, true))],
            [himself.map(() => Where.DROP), himself.map(() => Where.DROP)]);
        const moved = [{ sent: `${kept.sent}s` }, { to: "other" }, { at: "s-2" }, { at: "" },
            { sent: "other", at: "s-2" }];
        Expect.same("and by what he didn't do where only what goes with his words changed:"
            + " other rows, hearer or session",
            [moved.map(more => becomes(Object.assign({ ahead: heard }, more), false)),
                moved.map(more => becomes(more, true))],
            [moved.map(() => Where.MOVED), moved.map(() => Where.MOVED)]);
        Expect.same("a Return kept with no word of his registers reads as one with none",
            [Where.becomes({ sent: kept.sent, to: kept.to, at: kept.at },
                line({ ahead: found, own: undefined }), false),
                Where.becomes({ sent: kept.sent, to: kept.to, at: kept.at },
                    line({ ahead: found, own: "" }), false),
                Where.becomes({ sent: kept.sent, to: kept.to, at: kept.at },
                    line({ ahead: found, own: attached }), false)],
            [Where.START, Where.START, Where.DROP]);
        Expect.same("and a line said over no session is as he pressed it while none comes under",
            Where.becomes(Object.assign({}, kept, { at: "" }), line({ ahead: found, at: "" }),
                false), Where.START);
        Expect.same("and one pressed over no session is let go as one comes under the line",
            [Where.becomes(Object.assign({}, kept, { at: "" }), line({ ahead: found }), false),
                Where.becomes(Object.assign({}, kept, { at: "" }), line({}), false)],
            [Where.MOVED, Where.MOVED]);
        Expect.same("a line changed under a wait still coming and not late lets it go too",
            [himself.map(more => becomes(more, false)),
                moved.map(more => becomes(more, false))],
            [himself.map(() => Where.DROP), moved.map(() => Where.MOVED)]);
        const became = { startWhereLate: "not heard in time", startWhereMoved: "changed" };
        Expect.same("the foot says a Return began nothing for places unheard in time, and"
            + " for what changed with his words with nothing he did",
            [Where.saidBecame(Where.LATE, became), Where.saidBecame(Where.MOVED, became)],
            ["not heard in time", "changed"]);
        Expect.same("and nothing of one he let go himself, nor of one that began, asked,"
            + " waits on or says why as before any Return, nor in no words",
            [Where.saidBecame(Where.DROP, became), Where.saidBecame(Where.START, became),
                Where.saidBecame(Where.ASK, became), Where.saidBecame(Where.WAIT, became),
                Where.saidBecame(Where.NOWHERE, became), Where.saidBecame(Where.NONE, became),
                Where.saidBecame(Where.MOVED, null), Where.saidBecame(Where.LATE, {})],
            ["", "", "", "", "", "", "", ""]);
        // The two ends of the line as it wires them: what becomes of a Return goes
        // straight to what the foot says of it, so each change of his own is silent
        // and each he didn't make is said, whichever else moved with it.
        Expect.same("over his own change the foot says nothing, over another's it says so",
            [himself.map(more => Where.saidBecame(becomes(Object.assign({ ahead: heard },
                more), false), became)), moved.map(more => Where.saidBecame(becomes(
                Object.assign({ ahead: heard }, more), false), became))],
            [himself.map(() => ""), moved.map(() => "changed")]);
        Expect.same("an ask is let go in the mode his Return opened it from, his : in normal",
            [Where.resumed(true, "insert"), Where.resumed(true, "normal"),
                Where.resumed(false, "insert"), Where.resumed(false, "normal"),
                Where.resumed(true, "visual"), Where.resumed(true, undefined)],
            ["insert", "normal", "normal", "normal", "normal", "normal"]);

        const none = { place: "", named: "", near: "" };
        const at = place => ({ place, named: "", near: "" });
        const his = (picked, last) => ({ picked, last });
        Expect.same("a start goes by where his words or his session put it, as it was given",
            [Where.placed(at("World"), his("", "core.nix"), places),
                Where.placed({ place: "//system/reef", named: "//system/reef", near: "" },
                    his("", "core.nix"), places)],
            [at("World"), { place: "//system/reef", named: "//system/reef", near: "" }]);
        const strange = { place: "", named: "//areas/nowhere", near: "//areas/shoal" };
        Expect.same("and by none where his words name one unlisted, never the one he last picked",
            Where.placed(strange, his("", "core.nix"), places), strange);
        Expect.same("with nothing to say one, it goes by the one he last picked, while listed",
            [Where.placed(none, his("", "core.nix"), places),
                Where.placed(none, his("", "gone.nix"), places),
                Where.placed(none, his("", ""), places)],
            [at("core.nix"), none, none]);
        Expect.same("his pick for the words typed stands over them all, while listed",
            [Where.placed(none, his("World", "core.nix"), places),
                Where.placed(at("core.nix"), his("World", ""), places),
                Where.placed(strange, his("World", ""), places),
                Where.placed(at("core.nix"), his("gone.nix", ""), places)],
            [at("World"), at("World"), at("World"), at("core.nix")]);
        Expect.same("the only place listed is the one, and none of none",
            [Where.placed(none, his("", ""), ["core.nix"]), Where.placed(none, his("", ""), []),
                Where.placed(none, his("", ""), null), Where.placed(null, his("", ""), null)],
            [at("core.nix"), none, none, none]);

        const words = { startWhereNone: "{place} names no one place",
            startWhereUnsaid: "none picked", startWhereUnheard: "not heard yet" };
        Expect.same("an in run while the places are still coming says they aren't heard yet",
            [Where.unpicked("reef", words, true), Where.unpicked("", words, true),
                Where.unpicked("reef", null, true), Where.unpicked("reef", words, false),
                Where.unpicked("reef", words, undefined)],
            ["not heard yet", "not heard yet", "", "reef names no one place",
                "reef names no one place"]);
        const asking = stood("", { places: 5, asking: true });
        Expect.same("the places are unheard by an in only while coming with none held",
            [Where.unheard(coming, []), Where.unheard(unasked, null),
                Where.unheard(coming, undefined), Where.unheard(asking, places),
                Where.unheard(heard, []), Where.unheard(failed, []), Where.unheard(null, [])],
            [true, true, true, false, false, false, false]);
        const tells = { startWhereUnheard: "not heard yet", startWhereLate: "not in time" };
        Expect.same("what the foot says of places unheard goes once they're no longer coming",
            [Where.heardSince("not heard yet", tells, heard),
                Where.heardSince("not in time", tells, failed),
                Where.heardSince("not in time", tells, empty)], [true, true, true]);
        Expect.same("and stays while they are, with no start typed, and where it says"
            + " something else or nothing",
            [Where.heardSince("not heard yet", tells, coming),
                Where.heardSince("not in time", tells, asking),
                Where.heardSince("not heard yet", tells, null),
                Where.heardSince("not heard yet", tells, undefined),
                Where.heardSince("one start at a time", tells, heard),
                Where.heardSince("", tells, heard), Where.heardSince(undefined, {}, heard),
                Where.heardSince("", { startWhereUnheard: "", startWhereLate: "" }, heard),
                Where.heardSince("x", null, heard)],
            [false, false, false, false, false, false, false, false, false]);
        // What the line says of where a start begins, as Agents' own words, which the
        // check copies beside this file as words.json, hold it: held to a made-up table
        // alone, a key mistyped in the words shipped said nothing on the foot and passed
        // (a council, 2026-12-10).
        const shipped = Beside.json(Qt.resolvedUrl("words.json")).things
            .find(one => one.id === "agents:line")?.said ?? {};
        const whereSaid = [Where.saidBecame(Where.LATE, shipped),
            Where.saidBecame(Where.MOVED, shipped), Where.unpicked("reef", shipped, true),
            Where.unpicked("reef", shipped, false), Where.unpicked("", shipped, false),
            String(shipped.startWhereWaits ?? ""), String(shipped.startWhereAsked ?? "")];
        Expect.same("the words shipped say each end of a Return that asked or waited, each"
            + " apart, and the place an in named that picked none",
            [whereSaid.map(one => one !== ""), new Set(whereSaid).size,
                whereSaid[3].includes("reef")],
            [whereSaid.map(() => true), whereSaid.length, true]);
        Expect.same("an in that picked nothing says what it was given, as he typed it",
            [Where.unpicked(" reef ", words), Where.unpicked("$&", words),
                Where.unpicked("", words), Where.unpicked(undefined, words),
                Where.unpicked("reef", null)],
            ["reef names no one place", "$& names no one place", "none picked", "none picked", ""]);
    })
}
