// What For You's :filter narrows to, run in Qt's own JavaScript engine, the
// one the shell runs it in. The `for-you-narrows-by-kind-and-source` check
// copies modules/quickshell/launcher/ForYouFilter.js and what it imports,
// ForYouKinds.js and Order.js, beside this file and runs `qml -platform offscreen
// for-you-filter.qml`. Each case is a promise VKCF3Z ruled (2026-11-08):
// a kind and a source, by their words, narrow to both; the head joins
// their names; and Tab offers only what's there, with how many.
import QtQuick
import "ForYouFilter.js" as Filter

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

    // The vocabulary's names, by id, as words.json names its for-you:kind
    // and for-you:source entries, beside one of another place's.
    readonly property var names: ({
            "for-you:kind:ask": "Asks",
            "for-you:kind:to-do": "To-Dos",
            "for-you:kind:look": "Looks",
            "for-you:kind:notice": "Notices",
            "for-you:source:mail": "Mail",
            "for-you:source:slack": "Slack",
            "for-you:source:calendar": "Calendar",
            "mail": "Mail"
        })
    // The words a filter's head says, as Now.qml reads them.
    readonly property var said: Filter.saidFrom(Object.keys(names), id => names[id])

    // For You's rows, "key:kind:source" each, in the order it lists them,
    // each saying both under its forYou as Now.qml's do, its kind one of
    // the four an entry is (ForYouKinds.js); then Later, which is no item
    // of For You's, and says neither. Each row's own kind is the
    // launcher's, never the filter's.
    readonly property var items: [
        "a:to-do:needs-you", "b:look:mail", "c:look:slack", "d:look:sessions", "e:look:mail",
        "f:notice:slack", "g:notice:mail", "h:notice:desktop", "i:notice:home-network",
        "j:look:looks", "k:ask:sessions"
    ].map(one => {
        const [key, kind, source] = one.split(":");
        return { key, kind: "thing", forYou: { kind, source } };
    }).concat([{ key: "later", kind: "thing" }])

    function keys(listed) {
        return listed.map(item => item.key).join(" ");
    }

    function offers(listed) {
        return listed.map(one => `${one.value} ${one.side}`).join(", ");
    }

    function check(failures, what, got, want) {
        if (got !== want)
            failures.push(`${what}: got ${got}, wanted ${want}`);
    }

    function run() {
        const failures = [];
        // [what, what :filter was given, the items kept, what the head says]
        const filters = [
            ["a kind keeps every entry of it, whichever menu each stands in", "look", "b c d e j",
                "Looks"],
            ["a source of one kind alone answers as its kind", "needs-you", "a", "To-Dos"],
            ["as the looks do", "looks", "b c d e j", "Looks"],
            ["and so narrows beside a source", "looks mail", "b e", "Mail \u00b7 Looks"],
            ["the kind said twice is the one kind", "look looks", "b c d e j", "Looks"],
            ["a source keeps every kind it sent", "slack", "c f", "Slack"],
            ["two words narrow to both", "mail look", "b e", "Mail · Looks"],
            ["in either order, the source said first", "look mail", "b e", "Mail · Looks"],
            ["typed in capitals", "Mail LOOK", "b e", "Mail · Looks"],
            ["a source the words don't know, by its id", "sessions", "d k", "Sessions"],
            // The four kinds an entry is (O3RDTN's design, ruled by VV0WMB,
            // 2026-12-18), each by the word he uses for it.
            ["what a session asks is an ask", "ask", "k", "Asks"],
            ["a to-do is a to-do, by its word with its hyphen", "to-do", "a", "To-Dos"],
            ["a notice is a kind to filter by", "notice", "f g h i", "Notices"],
            ["and an id of parts, each begun in capitals", "home-network", "i", "Home Network"],
            ["a source the words know, with nothing now, is an empty step", "calendar", "",
                "Calendar"],
            ["as are two words that keep nothing", "slack to-do", "", "Slack · To-Dos"],
        ];
        for (const [what, arg, kept, head] of filters) {
            const filter = Filter.asked(arg, items, said);
            check(failures, `${what} (error)`, filter.error ?? "", "");
            // A word refused narrows to nothing, so there is nothing kept or
            // headed to read: the refusal is the failure, said once.
            if (filter.error)
                continue;
            check(failures, `${what} (kept)`, keys(Filter.filtered(items, filter)), kept);
            check(failures, `${what} (head)`, Filter.heading(filter, said), head);
        }

        // Inside a filter, :filter narrows it further, so `-` still comes
        // back out to everything in one step.
        const looking = Filter.asked("look", items, said);
        const narrowed = Filter.asked("mail", items, said, looking);
        check(failures, "a filter inside a filter narrows to both",
            `${keys(Filter.filtered(items, narrowed))} / ${Filter.heading(narrowed, said)}`,
            "b e / Mail \u00b7 Looks");
        check(failures, "and its key is the filter's, whichever way it was reached",
            Filter.keyOf(narrowed), Filter.keyOf(Filter.asked("look mail", items, said)));
        check(failures, "a second kind inside a filter is refused",
            Filter.asked("to-do", items, said, looking).error ?? "",
            "E475: Invalid argument: to-do");
        check(failures, "Tab inside a filter offers only what narrows it",
            offers(Filter.offered(items, "", said, looking)), "mail 2, sessions 1, slack 1");

        // [what, what :filter was given, Vim's error]
        const refused = [
            ["a word that's neither", "mial", "E475: Invalid argument: mial"],
            // The words the holders went by name no kind now, since no row
            // holds rows but a menu.
            ["do is no kind", "do", "E475: Invalid argument: do"],
            ["nor agent", "agent", "E475: Invalid argument: agent"],
            ["nor try", "try", "E475: Invalid argument: try"],
            ["nor read", "read", "E475: Invalid argument: read"],
            ["a second kind", "look to-do", "E475: Invalid argument: to-do"],
            ["a second source", "mail slack", "E475: Invalid argument: slack"],
            // A word every object answers to is no kind for that (Y2YBTS,
            // 2026-12-09): it stepped into a place that held nothing.
            ["a word every table has is neither", "constructor",
                "E475: Invalid argument: constructor"],
            ["nor what every table is made from", "__proto__",
                "E475: Invalid argument: __proto__"],
            ["nothing at all, since - goes back to everything", " ", "E471: Argument required"]
        ];
        for (const [what, arg, error] of refused)
            check(failures, what, Filter.asked(arg, items, said).error ?? "", error);

        // Only sources present are offered, so never the calendar here.
        // Nor a source of one kind alone, which its kind already reaches.
        const everything = "ask 1, to-do 1, look 5, notice 4, desktop 1, home-network 1, mail 3, "
            + "sessions 2, slack 2";
        // [what, what's typed after `:filter`, what Tab offers]
        const tabs = [
            ["the four kinds in the design's order, then sources A to Z by name, each counted",
                "", everything],
            ["a word being typed is offered among the rest", "ma", everything],
            ["after a kind, only the sources it keeps", "look ", "mail 2, sessions 1, slack 1"],
            ["after a source, only the kinds it holds", "mail ", "look 2, notice 1"],
            ["after both, nothing", "mail look ", ""],
            ["after a word that's neither, nothing", "mial ", ""]
        ];
        for (const [what, arg, offered] of tabs)
            check(failures, what, offers(Filter.offered(items, arg, said)), offered);
        check(failures, "each offer is named as the head names it, with the field it fills",
            Filter.offered(items, "", said).map(one => `${one.value}:${one.field}:${one.note}`)
                .join(", "), "ask:kind:Asks, to-do:kind:To-Dos, "
                + "look:kind:Looks, notice:kind:Notices, "
                + "desktop:source:Desktop, home-network:source:Home Network, "
                + "mail:source:Mail, sessions:source:Sessions, slack:source:Slack");
        // Every offer wears a mark: a kind its own, a source its own or its
        // program's, and one the table doesn't know For You's tray, never the
        // to-do's.
        check(failures, "each offer wears its kind's, its source's or its program's mark",
            Filter.offered(items, "", said).map(one => {
                const mark = Filter.markOf(one);
                return `${one.value} ${mark.glyph ?? `program:${mark.program}`}`;
            }).join(", "), "ask reply, to-do waitsOnJoel, look look, notice notifications, "
                + "desktop desktop, home-network forYou, mail mail, sessions agent, "
                + "slack program:slack");

        // Two sources alike by name keep the order they came, and A to Z
        // reads numbers as numbers, so a tenth session follows the ninth.
        const sessions = ["s10", "s9"].map(source => ({ key: source,
                forYou: { kind: "to-do", source } }));
        check(failures, "sources by name, numbers as numbers",
            offers(Filter.offered(sessions, "to-do ", said)), "s9 1, s10 1");

        // A source may be named as it likes, by a word every table has
        // too: it's a source like any other, to step into, to offer and
        // to name, and it wears For You's own mark.
        const odd = items.concat([{ key: "n",
                forYou: { kind: "look", source: "constructor" } }]);
        const into = Filter.asked("constructor", odd, said);
        check(failures, "a source named as every table's own word is a source",
            `${into.error ?? ""}/${keys(Filter.filtered(odd, into))}/${Filter.heading(into, said)}`,
            "/n/Constructor");
        check(failures, "and is offered, named and marked as any the table doesn't know",
            Filter.offered(odd, "look ", said).map(one => {
                const mark = Filter.markOf(one);
                return `${one.value} ${one.side} ${one.note} ${mark.glyph ?? "program"}`;
            }).join(", "), "constructor 1 Constructor forYou, mail 2 Mail mail, "
                + "sessions 1 Sessions agent, slack 1 Slack program");
        check(failures, "and a kind's mark is its table's own",
            Filter.markOf({ field: "kind", value: "constructor" }).glyph, "forYou");

        // A row is of one kind alone: with no Agents row to hold a session's
        // to-do, nothing stands under a second kind beside its own.
        const held = items.concat([{ key: "m",
                forYou: { kind: "to-do", source: "needs-you", also: "ask" } }]);
        check(failures, "a to-do behind a session is a to-do and no ask",
            ["ask", "to-do"].map(arg => keys(Filter.filtered(held, Filter.asked(arg, held, said))))
                .join(" / "), "k / a m");

        for (const failure of failures)
            console.warn(failure);
        console.log(`for-you-filter: ${failures.length} of the cases failed`);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }
}
