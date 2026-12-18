// Lately's sources and what's done, run in Qt's own JavaScript engine, the
// one the shell runs it in. The `lately-follows-each-source` check copies
// modules/quickshell/launcher/Lately.js and Order.js beside this file and
// runs `qml -platform offscreen lately.qml`. Each case is a promise
// Lately makes: what's still unread, from which source, and how what's
// done went, each as its source said it.
import QtQuick
import "Lately.js" as Lately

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

    function check(failures, what, got, want) {
        const said = JSON.stringify(got);
        if (said !== JSON.stringify(want))
            failures.push(`${what}: got ${said}, wanted ${JSON.stringify(want)}`);
    }

    function notice(summary, fields) {
        return Object.assign({ app: "Build", entry: "", summary: summary, read: false,
            at: 1000 }, fields ?? {});
    }

    function message(who, fields) {
        return Object.assign({ channel: "D1", ts: "1.0", who: who, first: "hi" }, fields ?? {});
    }

    readonly property var say: ({
        mail: { readInGmail: "read in Gmail" },
        slack: {}
    })

    function summaries(rows) {
        return rows.map(row => row.summary ?? row.who ?? row.subject);
    }

    function run() {
        const failures = [];

        const slackNotice = notice("from Ada", { app: "Slack", entry: "slack" });
        const asked = notice("Sign in to Slack", { app: "waiting" });
        const wants = notice("core.nix asks", { app: "pi" });
        const build = notice("Build finished");
        const seen = notice("Deploy log", { read: true, at: 2000 });
        const notices = [slackNotice, asked, wants, build, seen];

        const held = Lately.held(notices);
        check(failures, "neither a Needs You item's notice nor a session's want is the desktop's",
            summaries(held.desktop), ["Build finished"]);
        check(failures, "Slack's unread notices are Slack's, for its row while its piece can't",
            summaries(held.slack), ["from Ada"]);
        check(failures, "while Slack's daemon answers, even with nothing unread, they're none",
            summaries(Lately.held(notices, ["slack"]).slack), []);
        check(failures, "Slack's answering takes nothing from the desktop's",
            summaries(Lately.held(notices, ["slack"]).desktop), ["Build finished"]);
        // Where the machine draws no card, a critical notice of pi's from
        // a session gone has nothing else to list it, so the desktop does;
        // one that had its card, or whose session still stands, isn't its.
        const gone = notice("heron ended", { app: "pi", urgency: "critical", held: true });
        const carded = notice("kelp ended", { app: "pi", urgency: "critical" });
        const calm = notice("wren said", { app: "pi", held: true });
        const lone = one => one !== wants;
        check(failures, "a critical notice of pi's with no card and no session is the desktop's",
            [summaries(Lately.held([gone, carded, calm, wants], [], lone).desktop),
                summaries(Lately.held([gone], [], () => false).desktop),
                summaries(Lately.held([gone]).desktop)],
            [["heron ended"], [], []]);
        // The calm letter lies only for what Desktop lists and For You's
        // letter doesn't say: not a to-do's own notice, a critical one,
        // or Slack's while its daemon answers.
        const urgent = notice("Disk failing", { urgency: "critical" });
        check(failures, "a calm letter lies for a notice Desktop lists that isn't critical",
            [Lately.calm([build]), Lately.calm([asked, wants, urgent]), Lately.calm([]),
                Lately.calm([slackNotice]), Lately.calm([slackNotice], ["slack"]),
                Lately.calm([asked, slackNotice, build], ["slack"]),
                Lately.calm([build], [], true)],
            [true, false, false, true, false, true, false]);
        // What Now's rows say of the held is each one's id, when it came
        // and who sent it, by source in their order, and nothing else of
        // one: a notice seen, or put away, says the same, and one come,
        // gone or from another says otherwise.
        const first = notice("First", { id: 7, at: 3000 });
        const second = notice("Second", { id: 8, at: 2000, app: "Mail" });
        const saidOf = desktop => Lately.heldSaid({ slack: [], desktop: desktop });
        check(failures, "what the rows say of the held is each one's id, when and who",
            [saidOf([first, second]), Lately.heldSaid(null)],
            ["\u241e\u241e7 3000 Build\u241f8 2000 Mail", "\u241e\u241e"]);
        check(failures, "a held notice changed in what no row says is said the same",
            saidOf([Object.assign({}, first, { missed: true, summary: "Seen" }), second])
                === saidOf([first, second]), true);
        check(failures, "one come, gone or moved is said otherwise",
            [[first, second, notice("Third", { id: 9 })], [first], [second, first]]
                .map(desktop => saidOf(desktop) === saidOf([first, second])),
            [false, false, false]);
        check(failures, "and so is one that's another, from another sender or of another time",
            [{ id: 9 }, { app: "Build" }, { at: 2500 }]
                .map(other => saidOf([first, Object.assign({}, second, other)])
                    === saidOf([first, second])),
            [false, false, false]);
        check(failures, "a source's notices are said as that source's",
            Lately.heldSaid({ slack: [first], desktop: [] })
                === Lately.heldSaid({ slack: [], desktop: [first] }), false);
        // Every source is read from one pass, whatever is passed in, each
        // source's own in the order they came.
        check(failures, "what's no notice is held by no source",
            Lately.held([null, "a notice", 7, first]).desktop.map(one => one.id), [7]);
        // Neither by id nor by when: the order they were listed in.
        const mixed = Lately.held([notice("A", { id: 3, at: 50 }),
            notice("B", { id: 4, app: "Slack", at: 10 }), notice("C", { id: 1, at: 90 }),
            notice("D", { id: 2, entry: "slack", at: 70 }), notice("E", { id: 5, at: 20 })]);
        check(failures, "each source's notices are held in the order they came",
            [mixed.desktop.map(one => one.id), mixed.slack.map(one => one.id)],
            [[3, 1, 5], [4, 2]]);

        const opened = 5000;
        const readSince = notice("Read just now", { read: true, readAt: 6000 });
        const readBefore = notice("Read before", { read: true, readAt: 4000 });
        const withdrawnSince = notice("Arrived at Home", { read: true, readAt: 6000,
            withdrawn: true });
        const still = [readSince, readBefore, withdrawnSince];
        check(failures, "one read since the launcher opened is unread till it closes",
            summaries(Lately.held(Lately.holdingStill(still, opened)).desktop), ["Read just now"]);
        check(failures, "one withdrawn since it opened goes at once, as Joel never read it",
            Lately.holdingStill(still, opened)[2].read, true);
        check(failures, "with the launcher closed, nothing read is held",
            summaries(Lately.held(Lately.holdingStill(still, Number.POSITIVE_INFINITY))
                .desktop), []);
        // With none read since, it's the list it was given, so an opening
        // that changed no notice moves nothing that reads them; with one,
        // it's a new list and the one given is as it was.
        check(failures, "with none read since, the notices are the list given, not a new one",
            [Lately.holdingStill(still, Number.POSITIVE_INFINITY) === still,
                Lately.holdingStill(still, 7000) === still], [true, true]);
        check(failures, "with one read since, they're a new list and the one given is unchanged",
            [Lately.holdingStill(still, opened) === still, still[0].read], [false, true]);

        const unread = message("Ada");
        const read = message("Grace", { done: { how: "read in Slack", at: 5000 } });
        const mail = [{ id: "m1", subject: "Lunch", at: 3000 }];
        const alike = () => 1;
        check(failures, "a source with nothing is left out, those alike in the sources' order",
            Lately.bands({ mail: mail, slack: [], desktop: [build] }, alike)
                .map(row => [row.source, row.count]), [["mail", 1], ["desktop", 1]]);
        check(failures, "nothing unread is no rows",
            Lately.bands(Object.assign({ mail: [] }, Lately.held([seen, asked])), alike), []);
        const heavy = notice("Disk nearly full", { heavy: true });
        const weigh = thing => thing.heavy === true ? 9 : 1;
        check(failures, "rows stand by the heaviest each holds",
            Lately.bands({ mail: mail, slack: [unread], desktop: [build, heavy] }, weigh)
                .map(row => row.source), ["desktop", "mail", "slack"]);

        check(failures, "a row's members are named newest first, each once",
            Lately.members([message("Ada"), message("Bo"), message("Ada"), message("")],
                one => one.who), ["Ada", "Bo"]);

        const finished = [{ id: "m2", subject: "Invoice",
            done: { how: "readInGmail", at: 6000 } }];
        const history = Lately.done({ messages: [unread, read], finished: finished }, say);
        check(failures, "what's done is newest first across sources, each how its source says",
            history.map(one => [one.source, one.title, one.how, one.at]), [
                ["mail", "Invoice", "read in Gmail", 6000],
                ["slack", "Grace", "read in Slack", 5000]
            ]);

        check(failures, "Slack's read notices are its history only while its daemon is away",
            [Lately.pastSources([]), Lately.pastSources(null)],
            [["desktop"], ["desktop", "slack"]]);
        const kept = { count: 7, sources: { desktop: 5, slack: 2 } };
        check(failures, "History counts what the daemon keeps of each source it holds",
            [Lately.pastCount(kept, ["desktop"]), Lately.pastCount(kept, ["desktop", "slack"]),
                Lately.pastCount(kept, ["slack"])], [5, 7, 2]);
        check(failures, "and none while the daemon hasn't said",
            [Lately.pastCount(null, ["desktop"]), Lately.pastCount({ count: 3 }, ["desktop"])],
            [0, 0]);

        const readThere = notice("from Lin", { app: "Slack", read: true, readAt: 7500,
            readHow: "readInSlack" });
        check(failures, "one read in Slack goes at once, as Joel didn't read it here",
            Lately.holdingStill([readThere], 7000).map(one => one.read), [true]);

        check(failures, "an ISO time reads as one",
            Lately.done({ messages: [message("Kai", { done: { how: "gone",
                at: "1970-01-01T00:00:01.000Z" } })] }, say).map(one => [one.how, one.at]),
            [["gone", 1000]]);

        // Show Them, the margin's act and its chord, ends what waits and reads none
        // of it, which the journal says once a press by how many waited, so it reads
        // beside the markings no key of his made, of which there are to be none. A
        // press with none waiting ended nothing and says nothing.
        check(failures, "Show Them says how many it ended and that it read none, and nothing "
            + "where none waited",
            [Lately.shownSaid(2), Lately.shownSaid(1), Lately.shownSaid(0)],
            ["Now: waiting notices ended by Show Them, none read: 2",
                "Now: waiting notices ended by Show Them, none read: 1", ""]);

        if (failures.length > 0) {
            for (const failure of failures)
                console.warn(failure);
            Qt.exit(1);
        } else {
            console.log(`all held`);
            Qt.exit(0);
        }
    }
}
