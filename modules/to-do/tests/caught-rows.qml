// What For You's rows of what the receptors caught work out of the to-do
// daemon's `caught` records (Caught.js): each change once however many
// sources caught it, newest first, a call and anything that isn't a
// change left out, the page Return opens, the name a row says and what
// it says at its side, run in Qt's own JavaScript engine, the one the
// shell runs it in. The `what-the-receptors-caught-shows-each-change-once`
// check copies Caught.js and tests/lib's Expect.js beside this file and
// runs `qml -platform offscreen caught-rows.qml`.
import QtQuick
import "Caught.js" as Caught
import "Expect.js" as Expect

QtObject {
    Component.onCompleted: Expect.run(() => run())

    function expect(name, got, wanted) {
        Expect.same(name, got, wanted);
    }

    // A record as the to-do daemon serves one, with what's given laid over.
    function record(given) {
        return Object.assign({ kind: "caught", source: "github", item: "review",
            repo: "jsama/tern", number: 12, reason: "review-asked",
            since: "2026-12-06T20:00:00Z", order: 0, cell: null }, given);
    }

    // The launcher's words for the side, as on.json says them.
    readonly property var said: ({ review: "asked of you", "slack-link": "linked in Slack",
        noCell: "no cell has this", cell: "{cell} has this" })

    function run() {
        // The stand-in's two items, a review asked and a call's summary.
        const standIn = [record({}), { key: "caught:calls:evt-7f3a", kind: "caught",
            source: "calls", item: "call", event: "evt-7f3a", reason: "summary-written",
            since: "2026-12-06T19:30:00Z", order: 1, cell: null }];
        const one = Caught.changes(standIn);
        expect("a review asked is a change, and a call is none",
            one, [{ repo: "jsama/tern", number: 12, reasons: ["review"],
                since: Date.parse("2026-12-06T20:00:00Z"), cell: null }]);
        expect("its row names it, opens its page and says it waits on no cell",
            [Caught.named(one[0]), Caught.link(one[0]), Caught.side(one[0], said)],
            ["jsama/tern#12", "https://github.com/jsama/tern/pull/12",
                "asked of you \u00b7 no cell has this"]);

        // Caught by GitHub and by a Slack message linking it, it's one
        // change, its reasons in one order whichever came first, and its
        // time the newest catch's.
        const both = Caught.changes([
            record({ source: "slack", item: "slack-link", since: "2026-12-06T21:00:00Z" }),
            record({ since: "2026-12-06T20:00:00Z" })
        ]);
        expect("a change caught twice is one, said both ways, at its newest",
            [both.length, both[0].reasons, both[0].since, Caught.side(both[0], said)],
            [1, ["review", "slack-link"], Date.parse("2026-12-06T21:00:00Z"),
                "asked of you, linked in Slack \u00b7 no cell has this"]);

        expect("newest first, across repositories",
            Caught.changes([
                record({ repo: "a/old", since: "2026-12-01T00:00:00Z" }),
                record({ repo: "a/new", since: "2026-12-06T00:00:00Z" }),
                record({ repo: "a/mid", since: "2026-12-03T00:00:00Z" })
            ]).map(change => change.repo), ["a/new", "a/mid", "a/old"]);

        expect("a cell named says it has it",
            Caught.side(Caught.changes([record({ cell: "ABC123" })])[0], said),
            "asked of you \u00b7 ABC123 has this");
        expect("and a catch naming none after it keeps it",
            Caught.changes([record({ cell: "ABC123" }),
                record({ source: "slack", item: "slack-link", cell: null }),
                record({ source: "slack", item: "slack-link", cell: "" })])[0].cell,
            "ABC123");

        // Only a change GitHub could name opens: anything else is left out
        // rather than drawn or opened, so no link goes anywhere but a
        // change's own page.
        const unsound = [null, "caught", 7, [], record({ item: "call" }),
            record({ item: "Review" }), record({ repo: "../x" }), record({ repo: "a/b/c" }),
            record({ repo: "a" }), record({ repo: "/b" }), record({ repo: "-a/b" }),
            record({ repo: "a/b?x=1" }), record({ repo: "a/b#1" }), record({ repo: 7 }),
            record({ repo: "a/b\nc" }), record({ number: 0 }), record({ number: -1 }),
            record({ number: 1.5 }), record({ number: "12" }), record({ number: null }),
            record({ since: "" }), record({ since: "soon" }), record({ since: 1700000000000 })];
        expect("what isn't a change GitHub names is left out",
            unsound.map(each => Caught.changes([each]).length), unsound.map(() => 0));
        expect("and none at all is none",
            [Caught.changes(null), Caught.changes({}), Caught.changes([])], [[], [], []]);

        expect("a phrase is filled where it names a part, and left where not",
            [Caught.filled("Review {change}", { change: "a/b#1" }),
                Caught.filled("{cell} has {it}", { cell: "C1" }),
                Caught.filled(undefined, { change: "x" })],
            ["Review a/b#1", "C1 has {it}", ""]);
    }
}
