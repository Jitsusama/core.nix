// What a notice's card offers, its sender's own Read, and the line of a
// notice a search names, run in Qt's own JavaScript engine, the one the
// shell runs it in. Its check copies Notice.js beside this file and runs
// `qml -platform offscreen notice.qml`.
import QtQuick
import "Notice.js" as Notice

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

    // A sender's actions as Quickshell gives them, cut to what's read.
    readonly property var slack: [
        { identifier: "default", text: "View" },
        { identifier: "reply", text: "Reply" }
    ]

    function run() {
        const failures = [];
        const expect = (name, got, want) => {
            if (JSON.stringify(got) !== JSON.stringify(want))
                failures.push(`${name}: ${JSON.stringify(got)}, not ${JSON.stringify(want)}`);
        };
        // Its sender's own opening is Open, never listed as an offer.
        expect("what it's about isn't an offer", Notice.offers(slack),
            [{ identifier: "reply", text: "Reply" }]);

        // Its sender's own Read, where it offers one, by its identifier or
        // its words, which d sends at once on the card.
        const marking = { identifier: "mark-as-read", text: "Mark as Read" };
        expect("a sender's Read, by its identifier",
            Notice.readOffer(slack.concat([marking])), marking);
        expect("or by its words",
            Notice.readOffer([{ identifier: "2", text: "Read" }]), { identifier: "2", text: "Read" });
        expect("and none where it offers none, a word holding read among them",
            Notice.readOffer(slack.concat([{ identifier: "readme", text: "Readme" }])), null);

        // Its row's name and note: its title, then the line of its body
        // that holds what was typed, its first line while nothing typed is
        // only in the body, and with no title its first line alone. A word
        // is held where it starts one of the text's words, as the search
        // finds it.
        const holds = (text, word) => text.toLowerCase().split(/\W+/)
            .some(one => one.startsWith(word));
        const log = "line 1 of the deploy went by\n\nline 7 of the deploy went by\n";
        expect("nothing typed", Notice.named("Deploy log", log, [], holds),
            { name: "Deploy log", note: "line 1 of the deploy went by" });
        expect("typed only in its title",
            Notice.named("Deploy log", log, ["deploy", "log"], holds),
            { name: "Deploy log", note: "line 1 of the deploy went by" });
        expect("typed in its body", Notice.named("Deploy log", log, ["log", "7"], holds),
            { name: "Deploy log", note: "line 7 of the deploy went by" });
        expect("the line holding most of it",
            Notice.named("Build", "it went by\nthe deploy failed", ["deploy", "fail"], holds),
            { name: "Build", note: "the deploy failed" });
        expect("no title", Notice.named("", "  first line\nsecond", ["sec"], holds),
            { name: "first line", note: "" });
        expect("no body", Notice.named("Battery low", "", ["low"], holds),
            { name: "Battery low", note: "" });

        // Lined, each row's note is worked out only once it's read, so a
        // search finding hundreds lines only the one the main search shows.
        let asked = 0;
        const counted = (text, word) => {
            asked += 1;
            return holds(text, word);
        };
        const rows = ["7", "1", "7"].map(line => ({
            key: line, title: "Deploy log", wrote: log, count: "", follows: "program:deploy"
        }));
        const lined = Notice.lined(rows, ["log", "7"], counted);
        expect("lined, no note is worked out", asked, 0);
        expect("until a note is read", lined[0].count, "line 7 of the deploy went by");
        const once = asked;
        void lined[0].count;
        expect("a note read twice is worked out once", asked, once);
        void lined[1].count;
        expect("another's was left till it was read", asked > once, true);
        expect("its row's own note stays its", rows.map(row => row.count), ["", "", ""]);
        expect("the rest is its row's", [lined[1].follows, lined[1].key],
            ["program:deploy", "1"]);
        lined[2].count = "said";
        expect("a note set holds", lined[2].count, "said");

        // A row lined, then given a field more, as History's age gives its
        // rows their side, keeps that field when it's lined again. Qt 6.12
        // names the slot of a getter's setter once per shape, so a field
        // turned into a getter on a shape grown since writes its setter
        // over the new field, or past the copy's end. That wrote over the
        // shell's memory until it crashed in Notice.lined, at 11:09 on
        // 2026-11-11.
        const grown = { key: "notice:grown", count: "", title: "Deploy log", wrote: log,
            atGrown: 1 };
        Notice.lined([grown], ["log"], holds);
        grown.sideGrown = "unread";
        const regrown = Notice.lined([grown], ["log"], holds)[0];
        expect("a field given between linings is kept",
            Object.assign({}, regrown).sideGrown, "unread");

        // A search's one copy of a row says the line for the words its
        // last search typed, worked out once for them, so it's never made
        // again for a key.
        asked = 0;
        const searched = { words: ["log", "7"] };
        const copy = Notice.lining(rows[0], searched, counted);
        expect("a copy lining works out no note", asked, 0);
        expect("its note is for the words typed", copy.count, "line 7 of the deploy went by");
        const linedOnce = asked;
        void copy.count;
        expect("read again for the same words, it's worked out once", asked, linedOnce);
        searched.words = ["log", "1"];
        expect("and again once the words change", copy.count, "line 1 of the deploy went by");
        expect("the rest is its row's too", [copy.follows, copy.key], ["program:deploy", "7"]);
        copy.count = "said";
        expect("a note set holds for its words", copy.count, "said");

        // A row's copy with nothing typed is kept by its key while its row
        // is the same, so a place listed again holds the rows it held, and
        // a row made again, as one read is, is copied again.
        const kept = Object.create(null);
        const copied = Notice.linedOnce(kept, rows.slice(0, 2), holds, true);
        const again = Notice.linedOnce(kept, rows.slice(0, 2), holds, true);
        expect("a row listed again is the copy it was",
            [again[0] === copied[0], again[1] === copied[1]], [true, true]);
        expect("its note its body's first line", copied[0].count, "line 1 of the deploy went by");
        const after = Notice.linedOnce(kept, [Object.assign({}, rows[0]), rows[1]], holds, true);
        expect("a row made again is copied again, the rest kept",
            [after[0] === copied[0], after[1] === copied[1], after[0].key], [false, true, "7"]);
        // Listed while the launcher is shut, nothing new is kept, so no
        // row is held for a listing nobody saw; what's held is handed back.
        const loose = Object.create(null);
        const unkept = Notice.linedOnce(loose, rows.slice(0, 2), holds, false);
        expect("a row listed while none is kept is copied and not held",
            [unkept[0].key, Object.keys(loose).length], ["7", 0]);
        expect("and one held is still the copy it was",
            Notice.linedOnce(kept, rows.slice(1, 2), holds, false)[0] === copied[1], true);

        // Two notices alike in their acts and in what their rows say
        // besides share a word, whatever each said, so the foot weighs one
        // of them; one unlike in any of those has a word of its own.
        const acts = id => [
            { key: "verb:notice:open", ask: { ask: "invoke", notice: id }, token: true },
            { key: "verb:notice:read", name: "Mark It Read", costly: false,
                ask: { ask: "mark", notices: [id] } },
            { key: "verb:notice:copy", copy: `said ${id}`, also: { ask: "mark" } }];
        const served = (id, more) => Object.assign({ name: `Notice ${id}`, acts: acts(id),
            drawer: { title: `Notice ${id}` } }, more);
        const given = (at, more) => served(1, { acts: acts(1).map((act, place) => place === at
            ? Object.assign({}, act, more) : act) });
        const noticed = more => Object.assign({ id: 1, read: false, entry: "", said: "one" }, more);
        const inHistory = source => served(1, { forYou: { kind: "notice", source } });
        // The foot at rest says what Return on a notice does and what comes of it, so
        // none is read by a key whose foot didn't say so: unread, the act Return does
        // reads it, said with the act's word; read, the act's own verb says enough.
        // With nothing to open or go to its first act is its details, and Return steps
        // in among its acts, which reads nothing: it says nothing more than the one
        // word stepping in has, whatever words its act may carry, as the real foot
        // was read to say (O3RDTN's ruling of 2026-12-18).
        const opens = { key: "verb:notice:open" };
        const details = { key: "verb:details", step: "drawer" };
        expect("the foot says what a notice's Return ends: read by its act where unread, "
            + "and nothing where Return only steps in among its acts",
            [Notice.returnSaid(false, opens, { reads: "open, read" }),
                Notice.returnSaid(true, opens, { reads: "open, read" }),
                Notice.returnSaid(false, details, { reads: "read, read" }),
                Notice.returnSaid(true, details, {}),
                Notice.returnSaid(false, { key: "verb:notice:copy" }, {}),
                Notice.returnSaid(false, undefined, {})],
            ["open, read", "", "", "", "", ""]);
        const word = Notice.alike(served(1), noticed(), false);
        expect("alike but for what they said, and For You's outside History, they share a word",
            [Notice.alike(served(2), noticed({ id: 2, said: "two" }), false),
                Notice.alike(inHistory("desktop"), noticed(), false)], [word, word]);
        const unlike = [
            ["an act more", served(1, { acts: acts(1).concat([{ key: "verb:notice:forget" }]) })],
            ["an act's key", given(0, { key: "verb:notice:goTo" })],
            ["the name its sender gave an act", given(1, { name: "Mark It Unread" })],
            ["how an act is asked", given(1, { ask: { ask: "invoke" } })],
            ["an act stepping in", given(0, { step: "drawer" })],
            ["where an act steps", given(0, { step: "rows" })],
            ["a field an act holds", given(2, { go: "program" })],
            ["an act with nowhere to go", given(2, { go: "" })],
            ["an act that closes the launcher", given(1, { closes: true })],
            ["an act that says it doesn't", given(1, { closes: false })],
            ["an act opening in a program", given(2, { open: "a", in: "slack" })],
            ["an act opening in another", given(2, { open: "a", in: "mail" })],
            ["an act with nothing to open", given(2, { open: "", in: "slack" })],
            ["an act asking for what it copies", given(2, { copy: { ask: { ask: "copy" } } })],
            ["whether an act costs", given(1, { costly: true })],
            ["whether an act takes a token", given(0, { token: false })],
            ["one read", served(1), noticed({ read: true })],
            ["one that follows to a program", served(1), noticed({ entry: "slack" })],
            ["one asking to be sure", served(1, { sure: true })],
            ["one gone", served(1, { gone: true })],
            ["one with no drawer", served(1, { drawer: undefined })],
            ["one holding its acts alone", served(1, { actsOnly: true })],
            ["one in History", inHistory("desktop"), noticed(), true],
            ["one in History from another source", inHistory("slack"), noticed(), true],
            ["one in History of another kind", served(1, { forYou: { kind: "do",
                source: "desktop" } }), noticed(), true]
        ].map(([what, row, held, history]) => [what,
            Notice.alike(row, held ?? noticed(), history === true)]);
        expect("unlike in an act or in what its row says, each has a word of its own",
            [unlike.filter(([, its]) => its === word).map(([what]) => what),
                new Set(unlike.map(([, its]) => its)).size], [[], unlike.length]);
        // The foot weighs the first row of each word in a list, whatever
        // source its rows are from, so a notice's word names the notices:
        // a bare number could be another source's word for other keys.
        expect("each word is the notices' own, so no other source's row shares it",
            unlike.concat([["", word]]).filter(([, its]) => !/^notice:\d+$/u.test(its)), []);
        expect("alike but for where an act goes and what it opens, they share a word",
            Notice.alike(given(2, { open: "a", go: "here" }), noticed(), false)
                === Notice.alike(given(2, { open: "b", go: "there" }), noticed(), false), true);

        // A sender words its own acts, and a shape met is kept while the
        // shell runs, so a shape too long to keep, or one met once as many
        // are kept as may be, says no word and is weighed itself. These
        // fill the shapes kept, so they come last.
        expect("a notice whose acts run too long says no word",
            Notice.alike(given(1, { name: "x".repeat(3000) }), noticed(), false), "");
        const many = Array.from({ length: 300 }, (_, at) =>
            Notice.alike(given(1, { name: `Offer ${at}` }), noticed(), false));
        expect("past as many shapes as are kept, a new one says no word, and one met keeps its own",
            [Math.max(...many.filter(its => its !== "").map(its => Number(its.slice(7)))),
                many[299], Notice.alike(served(1), noticed(), false) === word,
                Notice.alike(given(1, { name: "Offer 0" }), noticed(), false) === many[0]],
            [256, "", true, true]);

        for (const failure of failures)
            console.warn(failure);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }
}
