// Where a start typed on Super+S's line begins when his words say no place and nothing
// else does, run in Qt's own JavaScript engine, the one the shell runs it in: that Return
// asks him rather than starting, which places he's offered as he types, which one a word
// of his picks, and what a start goes by once he has. The
// `the-talk-line-says-what-became-of-its-words` check copies modules/quickshell/TalkWhere.js
// and tests/lib/Expect.js beside this file and runs `qml -platform offscreen
// talk-where.qml` after talk-over.qml.
import QtQuick
import "Expect.js" as Expect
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

        const coming = { place: "", named: "", near: "", coming: true, listed: false };
        const still = more => Object.assign({}, coming, more);
        Expect.same("a Return waits while the places are coming and nothing says one",
            [Where.waits(coming), Where.waits(still({ place: undefined, named: undefined }))],
            [true, true]);
        Expect.same("and never once they're heard or not to be, nor with a place held or named",
            [Where.waits(still({ coming: false, listed: true })),
                Where.waits(still({ coming: false })), Where.waits(still({ coming: undefined })),
                Where.waits(still({ place: "core.nix" })), Where.waits(still({ named: "reef" })),
                Where.waits(null), Where.waits(undefined)],
            [false, false, false, false, false, false, false]);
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
            startWhereUnsaid: "none picked" };
        Expect.same("an in that picked nothing says what it was given, as he typed it",
            [Where.unpicked(" reef ", words), Where.unpicked("$&", words),
                Where.unpicked("", words), Where.unpicked(undefined, words),
                Where.unpicked("reef", null)],
            ["reef names no one place", "$& names no one place", "none picked", "none picked", ""]);
    })
}
