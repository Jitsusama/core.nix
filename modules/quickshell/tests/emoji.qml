pragma ComponentBehavior: Bound
// Drives the launcher's Emoji (modules/quickshell/launcher/Emoji.qml)
// through Quickshell itself with nothing at the clipboard history's socket,
// so every search it asks goes unanswered at once, as a history gone
// answers it. Its rows are drawn only while the launcher is open: shut, a
// search and a search typed inside a group that went unanswered are let go;
// open, each is kept to be asked again once the history says hello; and
// the launcher closing lets both go. So Emoji's rows follow the launcher's
// open, which the history's lost searches are kept by, rather than standing
// undrawn as a place that never sets them. Lost again and the history back
// a while on, each is asked again at its hello, and the answer to what was
// typed in the group isn't taken as its key's own (foundMore's fresh), so
// the launcher takes it as an answer come late. An emoji's row is keyed by its
// thing, kept under `row:` where that claims the launcher's own kind, and
// by its key where it has none. It exits 0 once every case holds, and
// otherwise 1, saying which didn't.
import Quickshell
import QtQuick
import "Expect.js" as Expect
import "Hearing.js" as Hearing
import "launcher" as Launcher

ShellRoot {
    id: root

    // A group's row, whose emoji what's typed inside it is searched among.
    readonly property string group: "row:emoji:group:smileys"

    // The launcher as Emoji reads it: shut at first, opened and shut by
    // the cases.
    QtObject {
        id: theLauncher

        property bool open: false
        property string typed: ""
        property var held: []
        function wants(source) {
            return true;
        }
        function afterFrame(then) {
            then();
        }
    }

    Launcher.Emoji {
        id: theEmoji

        launcher: theLauncher
        settings: ({ name: "emoji" })
    }

    // How the searches stand, for a failure to say.
    function said() {
        return JSON.stringify({ drawn: theEmoji.served.drawn, state: theEmoji.searchState() });
    }

    // Whether each answer Emoji told the launcher of was taken as its key's own.
    property var fresh: []
    Connections {
        target: theEmoji
        function onFoundMore(itsOwn) {
            root.fresh = root.fresh.concat([itsOwn]);
            root.ended = root.ended.concat(["found"]);
        }
        function onAnswerDropped(came) {
            root.dropped = root.dropped.concat([came]);
        }
        function onLeftUnanswered() {
            root.ended = root.ended.concat(["left"]);
        }
    }
    // How each ask Emoji told the launcher of ended, in order: found more, or left unanswered.
    property var ended: []
    // Each answer Emoji told the launcher it dropped, by whether the history gave one.
    property var dropped: []

    // The cases run once ReadyRows' daemon is loaded, which its LazyLoader may do after the
    // shell starts, and nothing here waits forever: a daemon that never loads, or a hello
    // stage never reached, fails, by name.
    property bool begun: false
    property bool welcomed: false
    Component.onCompleted: begin()
    Timer {
        running: !root.welcomed
        interval: 30000
        onTriggered: Expect.fail(root.begun ? "never came: the history's hello"
            : "never came: ReadyRows' daemon loaded")
    }
    Connections {
        target: theEmoji.served
        function onLinkChanged() {
            root.begin();
        }
    }

    function begin() {
        if (begun || !theEmoji.served.link)
            return;
        begun = true;
        Qt.callLater(root.cases);
    }

    // The cases before the history comes back, which go on to those after it (helloCases)
    // rather than exiting, as Expect.run would once they return.
    function cases() {
        try {
            const served = theEmoji.served;
            Expect.expect("shut, its rows aren't drawn", served.drawn === false, root.said());
            theEmoji.search("tu");
            theEmoji.typedInGroup(root.group, "sm");
            Expect.expect("shut, a search gone unanswered isn't kept, as its rows aren't drawn",
                served.lost === null && served.typedLost === null, root.said());

            theLauncher.open = true;
            Expect.expect("open, its rows are drawn", served.drawn === true, root.said());
            root.ended = [];
            theEmoji.search("tur");
            Expect.expect("open, a search gone unanswered is kept to ask once the history's back",
                served.lost?.words === "tur", root.said());
            // The history down, the link refuses the ask at once: it was never out, so no
            // key waits on it and nothing is said left, or it was said from inside the
            // launcher's weighing of every key typed while the history was down.
            Expect.expect("and refused at once, is said as left unanswered by nothing",
                root.ended.length === 0, JSON.stringify(root.ended));
            root.ended = [];
            theEmoji.typedInGroup(root.group, "smi");
            Expect.expect("and so is one typed inside a group",
                served.typedLost?.within === root.group && served.typedLost?.words === "smi",
                root.said());
            // Inside a group the rows are said changed, the letters listed as refused.
            Expect.expect("whose rows are said changed, and nothing left",
                JSON.stringify(root.ended) === '["found"]', JSON.stringify(root.ended));

            theLauncher.open = false;
            Expect.expect("the launcher shut, its rows aren't drawn, and both are let go",
                served.drawn === false && served.lost === null && served.typedLost === null,
                root.said());

            // Typed inside the group first, then searched at the top, as a step out does.
            theLauncher.open = true;
            theEmoji.typedInGroup(root.group, "smil");
            theEmoji.search("turt");
            Expect.expect("open again, both lost are kept, the typed one past a step out",
                served.lost?.words === "turt" && served.typedLost?.words === "smil", root.said());
        } catch (error) {
            Expect.fail(Expect.thrown(error));
            return;
        }
        backAgain.start();
    }

    // The history back a while after the keys, as a restart takes, past the 50 ms Emoji takes
    // an answer as its key's own in (freshFor).
    Timer {
        id: backAgain
        interval: 100
        onTriggered: root.helloCases()
    }

    function helloCases() {
        welcomed = true;
        Expect.run(() => {
            const served = theEmoji.served;
            const link = served.link;
            // Searched again with the history still gone, as a refresh searches what's typed:
            // the link answers that ask at once, with nothing, and the words are lost again.
            // Stamped there, the hello's answers below were timed from this search, not from
            // their key a tenth of a second ago, and read as their key's own. What's typed in
            // the group, listed again, asks nothing: unanswered, it stands as answered with
            // nothing till its hello.
            const refreshed = link.asked;
            const keyedAt = served.askedAt;
            theEmoji.search("turt");
            Expect.expect("the history gone, words searched again are lost again, their time kept",
                link.asked === refreshed + 1 && served.lost?.words === "turt"
                    && served.asking === "" && served.askedAt === keyedAt,
                JSON.stringify([link.asked - refreshed, served.lost, served.asking,
                    served.askedAt - keyedAt]));
            const unasked = link.asked;
            theEmoji.typedInGroup(root.group, "smil");
            Expect.expect("the history still gone, what's typed in a group isn't asked again",
                link.asked === unasked && served.typedLost?.words === "smil", root.said());
            link.wire = { write: line => {}, flush: () => {} };
            const before = link.asked;
            link.said(JSON.stringify({ id: "hello" }));
            Expect.expect("the history back, each is asked again at its hello",
                link.asked === before + 2 && served.asking === "turt"
                    && served.typedAsking === `${root.group}\nsmil`, root.said());
            // What's typed in the group is asked again first (ReadyRows' onTold).
            root.fresh = [];
            link.said(JSON.stringify({ id: `find-${before + 1}`, keys: [], rows: {} }));
            Expect.expect("and what's typed in the group is what's answered",
                served.typing.within === root.group && served.typing.words === "smil"
                    && served.typedAsking === "" && served.asking === "turt", root.said());
            Expect.expect("and isn't taken as its key's own",
                root.fresh.length === 1 && root.fresh[0] === false, JSON.stringify(root.fresh));

            // An ask is timed once, as it's made. The launcher searches again once an answer
            // lands, the one to the letters before among them, and Emoji timed the words still
            // asked afresh at each such search: their answer, however late, then read as its
            // key's own, and the cursor left a row moved to for the first.
            root.fresh = [];
            theEmoji.search("turt");
            link.said(JSON.stringify({ id: `find-${before + 2}`, keys: [], rows: {} }));
            Expect.expect("words searched again while asked still take their answer as come late",
                served.asking === "" && root.fresh.length === 1 && root.fresh[0] === false,
                JSON.stringify(root.fresh));
            // Weighed for a hold first, as the launcher asks a key's words, then searched.
            root.fresh = [];
            const weighed = link.asked;
            const waits = theEmoji.awaits("turtl");
            theEmoji.search("turtl");
            link.said(JSON.stringify({ id: `find-${weighed + 1}`, keys: [], rows: {} }));
            Expect.expect("and words answered at once are timed from their ask, their key's own",
                waits === true && link.asked === weighed + 1 && root.fresh.length === 1
                    && root.fresh[0] === true, JSON.stringify(root.fresh));
            // The same of words a key asked, with no hello between: the case above them is of
            // words asked again at a hello, which keep their time by that alone. The ask is
            // set a second back rather than waited out.
            root.fresh = [];
            const keyed = link.asked;
            theEmoji.search("turtle");
            served.askedAt = Date.now() - 1000;
            theEmoji.search("turtle");
            link.said(JSON.stringify({ id: `find-${keyed + 1}`, keys: [], rows: {} }));
            Expect.expect("a key's words searched again while asked keep the time of their ask",
                link.asked === keyed + 1 && root.fresh.length === 1 && root.fresh[0] === false,
                JSON.stringify([link.asked - keyed, root.fresh]));

            // A key is held only for an answer that's coming. An ask made again past its
            // bound that goes unanswered too is left a minute (documents.qml holds when),
            // and no answer to it is on its way: read as asked still, every key typed back
            // to its words was held for one (a council, 2026-12-09). Both asks are
            // answered after, so no later case finds one out.
            const heldFrom = link.asked;
            const bound = served.onTheirWayFor;
            const asksHeld = [theEmoji.awaits("turtles")];
            served.onTheirWay.get("turtles").at -= bound;
            asksHeld.push(theEmoji.awaits("turtles"));
            served.onTheirWay.get("turtles").at -= bound;
            asksHeld.push(theEmoji.awaits("turtles"));
            Expect.expect("a key is held for words asked, and asked again past their bound, "
                + "and for none once that ask is left",
                JSON.stringify(asksHeld) === "[true,true,false]" && link.asked === heldFrom + 2,
                JSON.stringify([asksHeld, link.asked - heldFrom]));
            link.said(JSON.stringify({ id: `find-${heldFrom + 1}`, keys: [], rows: {} }));
            link.said(JSON.stringify({ id: `find-${heldFrom + 2}`, keys: [], rows: {} }));
            root.fresh = [];

            // An emoji's row is keyed by its thing where it has one, kept under `row:` where
            // that claims the launcher's own kind, and by its key where it has none.
            const claiming = theEmoji.made({ thing: "place:Harbour", kind: "emoji", acts: [] },
                "emoji:x");
            Expect.expect("an emoji whose thing claims a place is kept under row:",
                claiming?.key === "row:place:Harbour", String(claiming?.key));
            const thingless = theEmoji.made({ kind: "emoji", acts: [] }, "emoji:x");
            Expect.expect("and one with no thing is keyed by its key",
                thingless?.key === "emoji:x", String(thingless?.key));

            // Joel's Super+N stalled 61 to 161 ms hearing a line from the
            // notices (2026-12-05), and nothing under it said whether a
            // place's rows were being placed or their readers told.
            Hearing.listen(true);
            link.said(JSON.stringify({ changed: [{ key: "row:emoji:noted", kind: "row",
                        row: { order: 1 } }] }));
            const by = "a line from clipboard-history for emoji";
            const noted = Hearing.listen(false).map(span => span.name).join(", ");
            Expect.expect("a line's rows placed and its readers told are noted in its hearing",
                noted === `parsing ${by}, comparing ${by}, placing ${by}, telling ${by},`
                    + ` hearing ${by}`, noted);

            // A group's row says whether what's typed in it waits on the
            // history, so the launcher holds a key there for its answer.
            // Blank letters list the group's own rows and ask nothing; the
            // history gone, nothing waits and nothing is asked.
            const row = theEmoji.made({ kind: "emoji-group", acts: [] }, root.group);
            const asked = link.asked;
            Expect.expect("blank letters typed in a group wait on nothing and ask nothing",
                row.awaits("") === false && row.awaits("  ") === false && link.asked === asked,
                link.asked - asked);
            Expect.expect("letters typed in a group wait on the history, asked as they're weighed",
                row.awaits("gr") === true && link.asked === asked + 1
                    && served.typedAsking === `${root.group}\ngr`, root.said());
            // Typed back to letters answered, the ask typed over is let go and its answer
            // dropped as it comes, which Emoji says: no foundMore would end a mark the
            // launcher kept for a key listed without it, which the next answer, whenever it
            // came, was then said late by. Said as the answer comes, not as the ask is let
            // go, so the mark says how late the history truly was.
            link.said(JSON.stringify({ id: `find-${asked + 1}`, keys: [], rows: {} }));
            root.dropped = [];
            const typedOn = row.awaits("gra");
            Expect.expect("letters typed on are asked, nothing dropped",
                typedOn === true && link.asked === asked + 2 && root.dropped.length === 0,
                JSON.stringify([typedOn, link.asked - asked, root.dropped]));
            const typedBack = row.awaits("gr");
            Expect.expect("typed back to letters answered, the ask is let go, nothing said yet",
                typedBack === false && root.dropped.length === 0 && served.typedAsking === "",
                JSON.stringify([typedBack, root.dropped, served.typedAsking]));
            root.fresh = [];
            link.said(JSON.stringify({ id: `find-${asked + 2}`, keys: [], rows: {} }));
            Expect.expect("its answer come, Emoji says an answer dropped and none found",
                root.dropped.length === 1 && root.dropped[0] === true && root.fresh.length === 0
                    && served.typing.words === "gr",
                JSON.stringify([root.dropped, root.fresh, served.typing.words]));
            // One let go that the history went from, never answering, is said as not come,
            // which ends a key's mark as an ask left unanswered (Awaited.js's droppedTakes).
            // Said as come, the history's going was journalled as an answer come late.
            root.dropped = [];
            root.ended = [];
            row.awaits("grb");
            row.awaits("gr");
            const wentFrom = `find-${asked + 3}`;
            const unanswered = link.awaited[wentFrom];
            delete link.awaited[wentFrom];
            unanswered(null);
            Expect.expect("an ask let go that the history went from is said dropped, as not come",
                JSON.stringify(root.dropped) === "[false]" && root.ended.length === 0
                    && link.asked === asked + 3,
                JSON.stringify([root.dropped, root.ended, link.asked - asked]));
            // One the history refused is no answer come either, and Emoji passes that on as
            // ReadyRows says it. The case above answers with nothing, which read as not come
            // before a refusal did, so it stood with a refusal said as an answer come late.
            root.dropped = [];
            row.awaits("grc");
            row.awaits("gr");
            const refusedAsk = `find-${asked + 4}`;
            const refuses = link.awaited[refusedAsk];
            delete link.awaited[refusedAsk];
            refuses({ id: refusedAsk, error: { code: "unknown-ask", message: "no" } });
            Expect.expect("an ask let go that the history refused is said dropped, as not come",
                JSON.stringify(root.dropped) === "[false]" && root.ended.length === 0
                    && link.asked === asked + 4,
                JSON.stringify([root.dropped, root.ended, link.asked - asked]));
            // The history going from asks that are out is passed on as left unanswered,
            // nothing else telling the launcher those asks ended: a key held for one ran
            // out its bound, and the mark that left stood till the history next answered.
            // Inside a group it's said before the rows are said changed, which lists the
            // letters as refused: said after, the launcher took that as an answer come
            // and journalled the history's going as one come late.
            root.ended = [];
            const leftIn = row.awaits("grab");
            theEmoji.search("grabs");
            link.gone();
            Expect.expect("the history going from asks out is passed on as left, its rows after",
                leftIn === true && link.asked === asked + 6
                    && JSON.stringify(root.ended) === '["left","found","left"]',
                JSON.stringify([leftIn, link.asked - asked, root.ended]));
            link.wire = null;
            Expect.expect("the history gone, letters typed in a group wait on nothing, unasked",
                row.awaits("gri") === false && link.asked === asked + 6, root.said());
        });
    }
}
