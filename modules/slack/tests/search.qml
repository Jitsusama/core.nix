// Search Slack keeps what each search found by the words typed, whatever
// they are, through SlackSearch.qml itself, run in offscreen Quickshell
// beside a stand-in Daemon, Provider, Words and SlackMessage
// (tests/stand-ins/). The `slack-search-keeps-any-words` check lays them
// out as the shell has them. Words naming a member every object has,
// "constructor" or "__proto__", were read from a plain object as a search
// already kept: nothing was asked of Slack, and listing what it "found"
// threw, so stepping in listed nothing (a council on #9032, 2026-12-09).
// They're asked once and listed as any words are, the first ever stepped
// into among them, and what one search holds is never read as another's.
// Each keeping says the list changed, every search kept stays held, and
// words a replacement reads specially ("$&") are said as typed.
import qs
import Quickshell
import QtQuick

ShellRoot {
    SlackSearch {
        id: search
    }

    // Run once the shell is loaded, since Quickshell hears no exit before, and
    // a test that throws ends as a failure, rather than leaving qs running.
    Component.onCompleted: Qt.callLater(started)

    // A throw is what the fault this check is for looks like, so it's said
    // with the case it came in and after the failures gathered before it:
    // said alone, it named no words and threw those away (a council,
    // 2026-12-09).
    function started() {
        const told = { failures: [], during: "nothing yet" };
        try {
            run(told);
        } catch (error) {
            for (const failure of told.failures)
                console.warn(`FAIL ${failure}`);
            console.warn(`FAIL the test threw after "${told.during}": ${error}`);
            Qt.exit(1);
        }
    }

    function run(told) {
        const failures = told.failures;
        let held = 0;
        const check = (what, said, meant) => {
            held += 1;
            told.during = what;
            if (JSON.stringify(said) !== JSON.stringify(meant))
                failures.push(
                    `${what}: said ${JSON.stringify(said)}, meant ${JSON.stringify(meant)}`);
        };
        const keys = rows => rows.map(row => row.key);
        const askedFor = () => SlackSays.asks.map(one => one.request.words);
        // Slack's answer to the newest ask.
        const answers = answer => SlackSays.asks[SlackSays.asks.length - 1].answer(answer);
        const waits = [search.first];

        // The first words ever stepped into name a member every object has,
        // so the table they're kept in is read before anything is in it.
        const members = ["constructor", "toString", "valueOf", "hasOwnProperty", "__proto__"];
        for (const words of members) {
            const before = SlackSays.asks.length;
            const changed = search.changes;
            check(`"${words}" stepped into waits on Slack`, keys(search.found(words)), waits);
            check(`"${words}" asked says the list changed`, search.changes, changed + 1);
            check(`"${words}" is asked of Slack`, askedFor().slice(before), [words]);
            check(`"${words}" still asked isn't asked again`,
                [keys(search.found(words)), SlackSays.asks.length], [waits, before + 1]);
            answers({ records: [{ key: `found by ${words}` }] });
            check(`"${words}" answered says so again`, search.changes, changed + 2);
            check(`"${words}" answered lists what was found`,
                search.found(words).map(one => [one.key, one.steadyAs, one.count]),
                [[`found by ${words}`, search.first, `found by ${words} by ${words}`]]);
            check(`"${words}" stepped into again asks nothing`,
                SlackSays.asks.length, before + 1);
        }

        // What a search holds has members of its own, none another's words.
        for (const member of ["state", "records", "code"]) {
            const earlier = SlackSays.asks.length;
            check(`"${member}" is asked as words of its own`,
                [keys(search.found(member)), askedFor().slice(earlier)], [waits, [member]]);
        }

        // The row ending a search steps into what its words found, as typed.
        const ending = search.last(" Constructor ");
        check("the row ending a search is keyed by its words",
            [ending.key, ending.name], ["verb:slack:search:constructor",
                "verb:slack:search Constructor"]);
        const sofar = SlackSays.asks.length;
        check("and steps into a search of its own, cased as typed",
            [keys(ending.verbs()), askedFor().slice(sofar)], [waits, ["Constructor"]]);
        check("nothing typed ends with no row", search.last("  "), null);

        // Every search is still held, each keeping since having copied them
        // all, and reading them asks nothing.
        const keptSofar = SlackSays.asks.length;
        check("every search kept is still held, unasked",
            [members.map(words => keys(search.found(words))), SlackSays.asks.length],
            [members.map(words => [`found by ${words}`]), keptSofar]);
        // What's said in the first row's place holds its key, so the light
        // stays where the placeholder stood.
        const placed = rows => rows.map(one => [one.key, one.name]);
        const again = "verb:slack:search:again";
        answers({ records: [] });
        check("nothing found is said for the words, in the first row's place",
            placed(search.found("Constructor")),
            [[search.first, "nothing found for Constructor"]]);
        check("a search too busy is said there, over Try Again", (() => {
            search.found("busy");
            answers({ error: { code: "too-many" } });
            return placed(search.found("busy"));
        })(), [[search.first, "busy"], [again, again]]);
        check("a daemon gone is said there, over Try Again", (() => {
            search.found("gone");
            answers(null);
            return placed(search.found("gone"));
        })(), [[search.first, "down"], [again, again]]);
        // Words a replacement reads specially are said as typed.
        const special = "$& $$ $' {words}";
        check("words a replacement reads specially are said as typed", (() => {
            search.found(special);
            answers({ records: [] });
            return placed(search.found(special));
        })(), [[search.first, `nothing found for ${special}`]]);

        if (failures.length > 0) {
            for (const failure of failures)
                console.warn(`FAIL ${failure}`);
            Qt.exit(1);
        } else {
            console.log(`Search Slack kept any words: ${held} held`);
            Qt.exit(0);
        }
    }
}
