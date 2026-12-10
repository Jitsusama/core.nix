// The session a line of Super+S's is said over where the agents daemon names none for
// its window, run in Qt's own JavaScript engine, the one the shell runs it in: the cell
// whose own window it is, else the cell a portal shows now, read from the kitty pane the
// node says it's joined from, and nobody wherever it could be another's. The
// `the-talk-line-says-what-became-of-its-words` check copies modules/quickshell/TalkOver.js,
// the launcher/Sprouting.js it reads a name by and tests/lib/Expect.js beside this file and
// runs `qml -platform offscreen talk-over.qml` after talk-starts.qml.
import QtQuick
import "Expect.js" as Expect
import "TalkOver.js" as Over

QtObject {
    Component.onCompleted: Expect.run(() => {
        // A kitty's pid is in its socket's name, as Sessions.qml's kittyPid reads it.
        const pidOf = socket => (String(socket).match(/kitty-(\d+)$/u) ?? [])[1];
        const pane = (pid, id) => ({ socket: `unix:@kitty-${pid}`, window: id });
        const session = (address, kitty, window) => ({ address, title: `${address}'s work`,
            kitty, window: window ?? null });
        // His portal in a kitty of its own, as it stood on 9 December: opened by hand, so
        // by no app id of a session's, and moved inside to a hosted cell, which the node
        // says is joined from that kitty's first pane.
        const portal = { id: 41, pid: 131573, opened: "kitty" };
        const editor = { id: 7, pid: 900, opened: "kitty" };
        const hosted = session("REEF01", pane(131573, 1));
        const elsewhere = session("TERN02", pane(900, 3), editor);
        const paneless = session("SKIFF3", null);
        // A portal's app id is told by Sessions.qml's aPortalsName, handed in: the name its
        // portalNamed writes for REEF01, each letter's code in five digits after a 0.
        const portalOf = "pi-session.0001140010100101001020004800049";
        const isPortal = named => named === portalOf;
        const seen = sessions => ({ sessions, windows: [portal, editor], pidOf, isPortal });
        // One with no window of its own joined from another kitty's pane is that kitty's.
        const far = session("WHELK9", pane(900, 4));
        Expect.same("the cell a portal shows is the one joined from the kitty drawing its window",
            Over.shownIn(portal, seen([elsewhere, far, hosted, paneless]))?.address, "REEF01");
        Expect.same("and is named as the daemon would name it, by its address and its title",
            [Over.named(hosted), Over.named({ address: "REEF01", title: "" }), Over.named(null),
                Over.named({ title: "no address" })],
            [{ to: "REEF01", name: "REEF01's work" }, { to: "REEF01", name: "REEF01" }, null,
                null]);
        // A session elsewhere writes its own address, and the void is told it on a line
        // of its own, so only the shape of one is said, in capitals as the daemon's is.
        Expect.same("an address is said in capitals, and one not the shape of one is nobody",
            [Over.named({ address: "reef01", title: "" }),
                Over.named({ address: "REEF01\nstart: more", title: "t" }),
                Over.named({ address: "REEF01 AND MORE", title: "t" }),
                Over.named({ address: "ABCDEFGHIJKLM", title: "t" })],
            [{ to: "REEF01", name: "REEF01" }, null, null, null]);
        // Its shape is tested before it's put in capitals: a long s and a sharp s aren't
        // letters of an address, and in capitals they'd read as S and SS, another's.
        Expect.same("an address that only reads as one once in capitals is nobody",
            [Over.named({ address: "ree\u017f01", title: "t" }),
                Over.named({ address: "stra\u00dfe", title: "t" })], [null, null]);
        // A session's title is its own to write, and is said over the line and in a
        // start's seed.
        Expect.same("a session's name is its title on one line, cut where it runs long",
            [Over.named({ address: "REEF01", title: "mend\n  start a cell\tin reef " }).name,
                Over.named({ address: "REEF01", title: "a".repeat(120) }).name
                    === "a".repeat(120),
                Over.named({ address: "REEF01", title: "a".repeat(121) }).name
                    === `${"a".repeat(119)}\u2026`,
                Over.named({ address: "REEF01", title: " \n " }).name],
            ["mend start a cell in reef", true, true, "REEF01"]);
        // What parts words without being a space parts them still, and what's never
        // seen is left out: the next line character and Unicode's line ends, an escape,
        // what turns text around or hides in it, and a tag character, a pair of halves.
        const titled = title => Over.named({ address: "REEF01", title }).name;
        Expect.same("a name parts its words at any line end and leaves out what's never seen",
            [titled("mend\u0085the\u2028reef\u2029today\u000bnow"),
                titled("mend\u001b[31m the\u0007 reef\u009b"),
                titled("re\u200bef \u202eis\u2066 up"), titled("reef \u200b \ufeff up"),
                titled("reef\udb40\udc41 up"), titled("\u202e\u200b\u0007")],
            ["mend the reef today now", "mend[31m the reef", "reef is up", "reef up", "reef up",
                "REEF01"]);
        // The cut never leaves half of a character written as a pair: a pair across
        // the cut goes whole, one before it stays whole.
        const crab = "\ud83e\udd80";
        Expect.same("a name cut where it runs long is never cut through a pair of halves",
            [titled(`${"a".repeat(118)}${crab}bb`), titled(`${"a".repeat(117)}${crab}bb`),
                titled(`${"a".repeat(117)} ${crab}bb`)],
            [`${"a".repeat(118)}\u2026`, `${"a".repeat(117)}${crab}\u2026`,
                `${"a".repeat(117)}\u2026`]);
        // What's dropped from inside a word leaves the word whole, as a start's seed
        // reads it: U+FEFF is a space to \s and a format character to the seed.
        Expect.same("what's never seen goes from inside a word without parting it",
            [titled("re\ufeffef up"), titled("re\u200d\ufe0fef")], ["reef up", "reef"]);
        // A half with no other is no character, and two parted by something dropped
        // would meet as a tag character, which is dropped where it arrives whole.
        Expect.same("a half with no other goes, so none meets another as what's dropped",
            [titled("reef\udb40\u200b\udc41 up"), titled("reef\udb40\u0007\udc41 up"),
                titled("reef \ud83e up"), titled(`reef ${crab} up`)],
            ["reef up", "reef up", "reef up", `reef ${crab} up`]);
        // One rule for the row and a seed, at this cost: a joiner and a selector go, so
        // a family is drawn as its faces and a heart in its plain form. A letter of a
        // script read right to left is an honest name's and stays.
        Expect.same("a joined face is drawn apart, and letters read right to left stay",
            [titled("\ud83d\udc68\u200d\ud83d\udc69"), titled("\u2764\ufe0f reef"),
                titled("\u05e9\u05dc\u05d5\u05dd reef")],
            ["\ud83d\udc68\ud83d\udc69", "\u2764 reef", "\u05e9\u05dc\u05d5\u05dd reef"]);
        // Marks stacked on a letter draw over the rows round it, and one with no
        // letter before it sits on whatever the row puts there.
        const acute = "\u0301";
        Expect.same("a letter keeps three of its marks, and a mark on no letter goes",
            [titled(`e${acute} reef`), titled(`e${acute.repeat(40)} reef`),
                titled(`${acute}reef ${acute}up`), titled(acute.repeat(5)),
                titled(`\u200b${acute}reef`)],
            [`e${acute} reef`, `e${acute.repeat(3)} reef`, "reef up", "REEF01", "reef"]);
        // One mark of each script and range the rule lists: any left out stacks on its
        // letter without limit and stays where no letter bears it.
        const marks = ["\u0301", "\u0483", "\u05b4", "\u064e", "\u06d6", "\u0e49", "\u1ab0",
            "\u1dc0", "\u20d0", "\ufe20"];
        Expect.same("a mark of each listed script is held to three a letter, and goes from none",
            marks.filter(mark => titled(`e${mark.repeat(9)} reef`) !== `e${mark.repeat(3)} reef`
                || titled(`${mark}reef`) !== "reef"), []);
        // The row parts a name from its address by a middle dot: a title bears none, so
        // it writes no address of its own choosing before the session's.
        Expect.same("a middle dot in a title is a hyphen in the name",
            [titled("mend the reef \u00b7 TERN02"),
                Over.heldTo({ to: "REEF01", name: "mend \u00b7 TERN02" }).name],
            ["mend the reef - TERN02", "mend - TERN02"]);
        Expect.same("a name cut where it runs long is never cut between a letter and its marks",
            [titled(`${"a".repeat(117)}e${acute}${acute}bb`),
                titled(`${"a".repeat(118)}e${acute}bb`),
                titled(`${"a".repeat(116)}e${acute}${acute}bb`)],
            [`${"a".repeat(117)}\u2026`, `${"a".repeat(118)}\u2026`,
                `${"a".repeat(116)}e${acute}${acute}\u2026`]);
        // A letter written as a pair of halves goes whole with its marks.
        Expect.same("nor is half a paired letter left where the cut steps back off its marks",
            titled(`${"a".repeat(116)}${crab}${acute}${acute}bb`), `${"a".repeat(116)}\u2026`);
        // What is read ends at its 960th character: one seen there is the name, one
        // after it is not read, and a pair across the end goes as a half with no other.
        Expect.same("a title is read to its 960th character and no further",
            [titled(`${"\u200b".repeat(959)}r`), titled(`${"\u200b".repeat(960)}r`),
                titled(`${"\u200b".repeat(959)}${crab}`)],
            ["r", "REEF01", "REEF01"]);
        // Nothing bounds what a session writes, so only its start is read; and a title
        // that is no text is read as text, never thrown on.
        Expect.same("a title is read only so far, and one that's no text is read as text",
            [titled(`${"\u200b".repeat(1000)}reef`), titled(`${"\u200b".repeat(900)}reef`),
                titled(`${"a ".repeat(500000)}b`).length, titled(42), titled(["a", "b"])],
            ["REEF01", "reef", 120, "42", "a,b"]);
        Expect.same("a name read again reads the same",
            ["mend\n the\u202e reef\u001b[0m", `${"a".repeat(118)}e${acute}bb`, `${acute}reef`]
                .map(title => Over.oneLine(Over.oneLine(title)) === Over.oneLine(title)),
            [true, true, true]);
        // The daemon passes a session's title as written, so whom it names is held to
        // the same line, and to its address where nothing of the title is seen.
        Expect.same("whom the daemon names is named on one line of what's seen too",
            [Over.heldTo({ to: "REEF01", name: "mend\n the\u202e reef\u001b[0m" }),
                Over.heldTo({ to: "REEF01", name: "\u200b\n" }),
                Over.heldTo({ to: "REEF01", name: "b".repeat(200) }).name.length,
                Over.heldTo(null), Over.heldTo(undefined), Over.heldTo({ to: "", name: "reef" })],
            [{ to: "REEF01", name: "mend the reef[0m" }, { to: "REEF01", name: "REEF01" }, 120,
                null, null, null]);
        // The address the daemon answers is a presence's own put in capitals, which a
        // session writes as it writes its title: one not the shape of an address is
        // nobody, so no line of a session's writing goes under the row or in a seed.
        Expect.same("whom the daemon names by no address's shape is nobody",
            [Over.heldTo({ to: "REEF01\nSTART: MORE", name: "reef" }),
                Over.heldTo({ to: "REEF01 AND MORE", name: "reef" }),
                Over.heldTo({ to: "ABCDEFGHIJKLM", name: "reef" }),
                Over.heldTo({ to: "REEF\u00b701", name: "" }),
                Over.heldTo({ to: 7, name: "reef" }),
                Over.heldTo({ to: ["REEF01"], name: "reef" })],
            [null, null, null, null, null, null]);
        // The shape's own edges, from the side that takes one: twelve characters, one,
        // and small letters, which are put in capitals as every reader after holds them.
        Expect.same("whom the daemon names by an address's shape is held in capitals",
            [Over.heldTo({ to: "ABCDEFGHIJKL", name: "reef" }), Over.heldTo({ to: "7", name: "" }),
                Over.heldTo({ to: "reef01", name: "reef" }),
                Over.named({ address: "abcdefghijkl", title: "reef" })],
            [{ to: "ABCDEFGHIJKL", name: "reef" }, { to: "7", name: "7" },
                { to: "REEF01", name: "reef" }, { to: "ABCDEFGHIJKL", name: "reef" }]);
        // The shell's own reading stands in where the daemon names nobody, and is read
        // again as the sessions move only then; it's asked for only then too.
        let asked = 0;
        const shown = () => {
            asked += 1;
            return { to: "TERN02", name: "shown" };
        };
        Expect.same("the shell's reading stands in where the daemon names nobody or no address",
            [Over.overOf({ to: "REEF01", name: "reef" }, shown), asked, Over.overOf(null, shown),
                Over.overOf({ to: "REEF01\nSTART: MORE", name: "reef" }, shown), asked,
                Over.overOf(undefined, () => null)],
            [{ session: { to: "REEF01", name: "reef" }, unnamed: false, refused: false }, 0,
                { session: { to: "TERN02", name: "shown" }, unnamed: true, refused: false },
                { session: { to: "TERN02", name: "shown" }, unnamed: true, refused: true }, 2,
                { session: null, unnamed: true, refused: false }]);
        // Read again as the sessions move, the line keeps whom it was said over where
        // nothing of them moved, so the rows over it aren't made again.
        const was = { to: "REEF01", name: "REEF01's work" };
        Expect.same("a reading that names the same session by the same name keeps the last",
            [Over.keptOver(was, { to: "REEF01", name: "REEF01's work" }) === was,
                Over.keptOver(was, { to: "REEF01", name: "mended" }),
                Over.keptOver(was, { to: "TERN02", name: "REEF01's work" }).to,
                Over.keptOver(was, null), Over.keptOver(null, null),
                Over.keptOver(undefined, was) === was],
            [true, { to: "REEF01", name: "mended" }, "TERN02", null, null, true]);
        // Never a guess: nobody joined from it, two that could be, or a kitty drawing
        // other windows that could be the one's.
        Expect.same("a window nobody is joined from, or two could be, is nobody's",
            [Over.shownIn(portal, seen([elsewhere, paneless])),
                Over.shownIn(portal, seen([hosted, session("WHELK4", pane(131573, 2))])),
                Over.shownIn(portal, seen([])), Over.shownIn(portal, undefined)],
            [null, null, null, null]);
        const beside = { id: 42, pid: 131573, opened: "kitty" };
        Expect.same("one of two windows a kitty draws is nobody's, which pane is whose unknown",
            Over.shownIn(portal, { sessions: [hosted], windows: [portal, beside], pidOf,
                isPortal }), null);
        Expect.same("a session with a window of its own elsewhere isn't the one in this window",
            Over.shownIn(portal, seen([session("REEF01", pane(131573, 1), editor)])), null);
        Expect.same("one whose own window this is, is",
            Over.shownIn(portal, seen([session("REEF01", pane(131573, 1), portal)]))?.address,
            "REEF01");
        // Opened by the launcher, a portal is a window of the sessions' kitty, which draws
        // every session's: its app id says it's a portal's, so the one cell joined from
        // that kitty with no window of its own is the one it shows.
        const named = { id: 43, pid: 131573, opened: portalOf };
        const own = { id: 44, pid: 131573, opened: "pi-session.1796558100" };
        // A cell on another machine, joined in a window of its own that the sessions'
        // kitty draws: the node says no pane for it, and the shell found its window.
        const joinedFar = { id: 46, pid: 131573, opened: "pi-hosted.gull05" };
        const many = { sessions: [hosted, session("WHELK4", pane(131573, 2), own),
            session("GULL05", null, joinedFar)], windows: [named, own, joinedFar], pidOf,
            isPortal };
        Expect.same("a portal's window among a kitty's many shows the cell with none of its own",
            [Over.shownIn(named, many)?.address,
                Over.shownIn({ id: 45, pid: 131573, opened: "pi-session.1796558101" }, many)],
            ["REEF01", null]);
        // Which app id is a portal's is the sessions' to say, by the one rule that writes
        // them, and this file's stand-in for it says yes to one name alone: what's proven
        // is that the reading asks what it's handed and keeps no rule of its own. The
        // name here is one Sessions.qml's aPortalsName refuses too, a 0 and four digits.
        Expect.same("a window is a portal's only where the sessions say its name is",
            Over.shownIn({ id: 47, pid: 131573, opened: "pi-session.01234" }, many), null);
        Expect.same("a cell's own window among a kitty's many is that cell's, pane said or not",
            [Over.shownIn(own, many)?.address, Over.shownIn(joinedFar, many)?.address,
                Over.shownIn({ id: 46, pid: null, opened: "pi-hosted.gull05" }, many)?.address],
            ["WHELK4", "GULL05", "GULL05"]);
        Expect.same("a window two say is their own is nobody's",
            Over.shownIn(own, { sessions: [session("WHELK4", pane(131573, 2), own),
                session("GULL05", null, own)], windows: [own], pidOf, isPortal }), null);
        // A session elsewhere says its window by its own record, so one held here that
        // says the same window is believed over it; two elsewhere are nobody still.
        const farToo = Object.assign(session("GULL05", null, own), { here: false });
        Expect.same("a session held here outranks one elsewhere saying its window",
            [Over.shownIn(own, { sessions: [farToo, session("WHELK4", pane(131573, 2), own)],
                windows: [own], pidOf, isPortal })?.address,
                Over.shownIn(own, { sessions: [farToo, Object.assign(session("TERN02", null,
                    own), { here: false })], windows: [own], pidOf, isPortal }),
                Over.shownIn(own, { sessions: [farToo], windows: [own], pidOf,
                    isPortal })?.address],
            ["WHELK4", null, "GULL05"]);
        // The daemon names nobody for a session whose machine can't be reached, and
        // neither does this reading, by its own window or by its pane.
        const unreached = one => Object.assign({}, one, { reachable: false });
        Expect.same("a cell whose machine can't be reached is nobody",
            [Over.shownIn(own, { sessions: [unreached(session("WHELK4", null, own))],
                windows: [own], pidOf, isPortal }),
                Over.shownIn(portal, seen([unreached(hosted)]))], [null, null]);
        // Until the windows daemon answers no session has a window of its own, and one
        // that has would read as the cell joined from a pane.
        Expect.same("nobody is read until the windows daemon has answered",
            [Over.shownIn(portal, Object.assign(seen([hosted]), { unheard: true })),
                Over.shownIn(portal, Object.assign(seen([hosted]),
                    { unheard: false }))?.address], [null, "REEF01"]);
        Expect.same("a window with no pid, or none at all, is nobody's",
            [Over.shownIn({ id: 41, pid: null, opened: "kitty" }, seen([hosted])),
                Over.shownIn(null, seen([hosted])), Over.shownIn(undefined, seen([hosted]))],
            [null, null, null]);
    })
}
