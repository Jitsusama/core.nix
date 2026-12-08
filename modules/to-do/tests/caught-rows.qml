// What the launcher's rows of what the receptors caught work out of the to-do
// daemon's `caught` records (Caught.js): each change once however many
// sources caught it, however it's spelt, the longest waiting first, a
// call and anything that isn't a change left out, the page Return opens,
// the words a row is named by and what it says at its side, run in Qt's
// own JavaScript engine, the one the shell runs it in. The
// `what-the-receptors-caught-shows-each-change-once` check copies Caught.js and tests/lib's Expect.js beside this file and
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
            one, [{ key: "jsama/tern#12", repo: "jsama/tern", number: 12, reasons: ["review"],
                since: Date.parse("2026-12-06T20:00:00Z"), cell: null, at: null }]);
        expect("its row names it, opens its page and says it waits on no cell",
            [Caught.named(one[0]), Caught.link(one[0]), Caught.side(one[0], said)],
            ["jsama/tern#12", "https://github.com/jsama/tern/pull/12",
                "asked of you \u00b7 no cell has this"]);

        // Caught by GitHub and by a Slack message linking it, it's one
        // change, its reasons in one order whichever came first, and its
        // time the first catch's, in whichever order they're told.
        const linked = record({ source: "slack", item: "slack-link",
            since: "2026-12-06T21:00:00Z" });
        const both = [[linked, record({})], [record({}), linked]].map(Caught.changes);
        expect("a change caught twice is one, said both ways, at its first",
            both.map(each => [each.length, each[0].reasons, each[0].since,
                Caught.side(each[0], said), Caught.asked(each[0])]),
            [0, 1].map(() => [1, ["review", "slack-link"], Date.parse("2026-12-06T20:00:00Z"),
                "asked of you, linked in Slack \u00b7 no cell has this", "review"]));
        expect("and caught the same way twice, it's said once",
            Caught.changes([linked, linked])[0].reasons, ["slack-link"]);
        expect("a change only linked is named as linked, not as asked",
            Caught.asked(Caught.changes([linked])[0]), "slack-link");

        // GitHub reads a repository whatever its case, so one change spelt
        // two ways is one, spelt as it was first caught.
        const spelt = Caught.changes([record({ repo: "Jsama/Tern" }),
            record({ source: "slack", item: "slack-link", repo: "jsama/tern" })]);
        expect("one change spelt two ways is one, spelt as first caught",
            [spelt.length, spelt[0].key, Caught.named(spelt[0]), spelt[0].reasons],
            [1, "jsama/tern#12", "Jsama/Tern#12", ["review", "slack-link"]]);

        // They're ordered by how long each has waited; alike in time,
        // they keep one order however they're told.
        expect("the longest waiting first, and those alike by name",
            [[record({ repo: "a/new", since: "2026-12-06T00:00:00Z" }),
                record({ repo: "a/old", since: "2026-12-01T00:00:00Z" }),
                record({ repo: "b/mid", since: "2026-12-03T00:00:00Z" }),
                record({ repo: "a/mid", since: "2026-12-03T00:00:00Z" })],
            [record({ repo: "a/mid", since: "2026-12-03T00:00:00Z" }),
                record({ repo: "b/mid", since: "2026-12-03T00:00:00Z" }),
                record({ repo: "a/old", since: "2026-12-01T00:00:00Z" }),
                record({ repo: "a/new", since: "2026-12-06T00:00:00Z" })]]
                .map(told => Caught.changes(told).map(change => change.repo)),
            [0, 1].map(() => ["a/old", "a/mid", "b/mid", "a/new"]));

        expect("a time to the nanosecond, as the GitHub receptor writes one, is a time",
            Caught.changes([record({ since: "2026-12-05T06:12:09.039353343Z" })])[0].since,
            Date.parse("2026-12-05T06:12:09.039Z"));
        expect("a time in milliseconds is a time, as the daemon's others are",
            Caught.changes([record({ since: 1700000000000 })])[0].since, 1700000000000);
        expect("and an owner or a name the receptors take is a change",
            ["a_b/c", "a.b/c.d", "A-1/_x", "a/.github"].map(repo =>
                Caught.changes([record({ repo })]).length), [1, 1, 1, 1]);

        expect("a cell named says it has it",
            Caught.side(Caught.changes([record({ cell: "ABC123" })])[0], said),
            "asked of you \u00b7 ABC123 has this");
        expect("named after a catch that names none, it says so",
            Caught.changes([record({}),
                record({ source: "slack", item: "slack-link", cell: "ABC123" })])[0].cell,
            "ABC123");
        expect("and two cells named, it says the first",
            Caught.changes([record({ cell: "ABC123" }),
                record({ source: "slack", item: "slack-link", cell: "DEF456" })])[0].cell,
            "ABC123");
        expect("and a cell that's no cell's name is none",
            ["A B", "A\nB", "A \u00b7 B", "x".repeat(65), 7, {}].map(cell =>
                Caught.changes([record({ cell })])[0].cell), [null, null, null, null, null, null]);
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
            record({ since: "" }), record({ since: "soon" }), record({ since: "Dec 6 2026" }),
            record({ since: Number.NaN }), record({ since: Infinity }),
            record({ repo: "a/." }), record({ repo: "a/.." }), record({ repo: "./b" }),
            record({ repo: "a/-b" }), record({ repo: `a/${"b".repeat(101)}` }),
            record({ number: 1e21 }), record({ number: 9007199254740993 })];
        expect("what isn't a change GitHub names is left out",
            unsound.map(each => Caught.changes([each]).length), unsound.map(() => 0));
        // A review asked on the host the reviews receptor reads opens at
        // the place its record says, and is another change than GitHub's
        // of the same name, each its own row.
        const elsewhere = record({ source: "reviews", item: "review-elsewhere",
            at: "https://changes.example" });
        const two = Caught.changes([record({}), elsewhere]);
        expect("a review asked elsewhere is a row of its own beside GitHub's of its name",
            two.map(each => [each.key, Caught.named(each), Caught.link(each),
                Caught.asked(each), Caught.side(each, said)]),
            [["https://changes.example/jsama/tern#12", "jsama/tern#12",
                "https://changes.example/jsama/tern/pull/12", "review",
                "asked of you \u00b7 no cell has this"],
            ["jsama/tern#12", "jsama/tern#12", "https://github.com/jsama/tern/pull/12",
                "review", "asked of you \u00b7 no cell has this"]]);
        expect("and told twice, however it's spelt, it's one",
            Caught.changes([elsewhere, Object.assign({}, elsewhere, { repo: "Jsama/Tern" })])
                .map(each => [each.key, each.repo]),
            [["https://changes.example/jsama/tern#12", "jsama/tern"]]);
        expect("and at two places, it's two",
            Caught.changes([elsewhere,
                Object.assign({}, elsewhere, { at: "https://other.example" })]).length, 2);
        // Only the reviews receptor's record is asked where, so no other
        // source's sends a row anywhere but GitHub.
        expect("a place said by another source's record is never where it opens",
            Caught.changes([record({ at: "https://changes.example" }),
                record({ source: "slack", item: "slack-link", at: "https://changes.example" })])
                .map(each => [each.key, Caught.link(each)]),
            [["jsama/tern#12", "https://github.com/jsama/tern/pull/12"]]);
        // One with no place, or what is no place, has no page to open,
        // so it's left out rather than opened at GitHub's of its name.
        const placeless = [undefined, null, "", 7, {}, "http://changes.example",
            "https://changes.example/", "https://changes.example/x",
            "https://someone@changes.example", "https://changes.example:8443",
            "https://changes.example?x=1", "https://changes.example#x",
            "https://Changes.example", "https://-changes.example", "https://changes.example.",
            "https://changes.example\n", "https://", "//changes.example",
            "javascript:alert(1)", `https://${"a".repeat(254)}`];
        expect("a review asked elsewhere with no place to open at is left out",
            placeless.map(at => Caught.changes([Object.assign({}, elsewhere, { at })]).length),
            placeless.map(() => 0));
        expect("and a host's name as long as one may be is a place",
            Caught.changes([Object.assign({}, elsewhere, { at: `https://${"a".repeat(253)}` })])
                .length, 1);
        // A record is its source's only in that source's own word, so a
        // reader from before the reviews receptor's takes its record for
        // nothing, and a source not known here opens nothing.
        const place = "https://changes.example";
        const misworded = [record({ source: "reviews", at: place }),
            record({ item: "review-elsewhere", at: place }),
            record({ source: "slack", item: "review-elsewhere", at: place }),
            record({ source: "slack" }), record({ item: "slack-link" }),
            record({ source: "reviews", item: "slack-link", at: place }),
            record({ source: "elsewhere" }), record({ source: "elsewhere", at: place }),
            record({ source: undefined }), record({ source: null }), record({ source: 7 }),
            record({ source: "toString" }), record({ source: "constructor" })];
        expect("a record in another source's word, or of a source not known, is left out",
            misworded.map(each => Caught.changes([each]).length), misworded.map(() => 0));

        expect("and none at all is none",
            [Caught.changes(null), Caught.changes({}), Caught.changes([])], [[], [], []]);

        expect("a phrase is filled where it names a part, and left where not",
            [Caught.filled("Review {change}", { change: "a/b#1" }),
                Caught.filled("{cell} has {it}", { cell: "C1" }),
                Caught.filled(undefined, { change: "x" })],
            ["Review a/b#1", "C1 has {it}", ""]);
    }
}
