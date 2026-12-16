// Every repository on the machine in the launcher, once each however many
// checkouts and trees it has, a collection found by its name or owner from
// home, beside Agents (Joel, 2026-11-14: a Code place). Each is the row the
// programs daemon serves ready (modules/programs/src/code_rows.rs), read
// with the repos library under the folders repos reads (modules/repos),
// and the daemon ranks them for what's typed (search.rs), so the shell only
// draws them. Return opens a repository's page where its remote is on
// GitHub or GitLab, else copies its path; inside are its acts, then Open a
// File by Name, which steps into its checkout's files, the one changed last
// first, each opened by Return in its default program. The daemon lists
// them only while that row is ahead (`filesAhead`), and finds among them
// what's typed there (`finds`). After it is Switch Branch, which steps
// into its checkout's branches, listed once that row is selected or
// stepped into (`branchesAhead`). Its drawer says its
// trunk, checkout and branch. Last inside one in which cells work is Cells,
// the door to them in Agents, saying how they stand (Doors.qml); and a
// branch another tree has out holds Its Cell, where one cell works there.
import qs
import Quickshell
import QtQuick
import "../Fuzzy.js" as Fuzzy
import "CodeLinks.js" as Links

Provider {
    id: provider
    searchedThrough: ready

    what: Words.of("code:repository").said?.kind ?? ""
    collection: Words.collection("code")

    // Watched while the launcher's open or its rows are wanted, as
    // Applications' are: each watch begun has the daemon read the disk again
    // behind it, so a repository cloned since comes a moment after the
    // opening, which draws the rows it held without waiting for the read.
    ReadyRows {
        id: ready

        socket: `${Quickshell.env("XDG_RUNTIME_DIR") ?? ""}/daemons/programs.sock`
        place: "code"
        live: provider.wanted || provider.launcherOpen
        maker: provider
        drawn: provider.launcherOpen
        // A repository's own acts lead inside it, and Open a File by Name
        // follows them.
        insideAfterActs: true
        ahead: [provider.filesAhead, provider.branchesAhead].filter(key => key !== "")
        make: (row, key) => provider.doored(ready.thing(row, key, Object.assign({
            what: provider.what,
            hue: row.hue || "program",
            // The key it's served by, so a step into it says which.
            servedKey: key
        }, provider.steppedInto(row, key))), row)
    }

    // The doors into Agents (Doors.qml), which make a repository's Cells.
    readonly property var doors: (provider.launcher?.sources ?? [])
        .find(one => one.settings.name === "doors") ?? null

    // A repository's row holding, after what the daemon serves inside it,
    // the door to the cells at work in it, where any are: asked for as the
    // step is listed, so it says how they stand then. Any other row, and a
    // repository's that holds nothing to step into, is as made.
    function doored(made, row) {
        const key = String(row.held?.key ?? "");
        const own = made?.verbs;
        // A branch another tree has out leads to the cell at work in that
        // tree, where one is: Its Cell, after the switch its Return asks.
        const tree = String(row.held?.tree ?? "");
        if (row.kind === "branch" && tree !== "" && typeof own === "function") {
            const inside = () => provider.doors?.withTreeCell(own(), tree, made.verb) ?? own();
            return Object.assign(made, { verbs: inside, targets: inside });
        }
        if (row.kind !== "repository" || key === "" || typeof own !== "function")
            return made;
        provider.doorKeys[made.servedKey] = key;
        // What the door says is asked once, and the door made of that.
        const inside = () => {
            const says = provider.doors?.repositorySays(key) ?? null;
            provider.doorListed[key] = JSON.stringify(says);
            return provider.doors?.withRepositoryDoor(own(), key, says) ?? own();
        };
        return Object.assign(made, { verbs: inside, targets: inside });
    }

    // What the door of the repository keyed `key` says now, written out,
    // and what each said as its repository was last listed, written in
    // place so that listing one tells nothing.
    function doorSaid(key) {
        return JSON.stringify(provider.doors?.repositorySays(key) ?? null);
    }
    // Neither map inherits anything, each being read by a key another
    // program chose (Doors.qml's networkKept).
    readonly property var doorListed: Object.create(null)
    // The key each repository's door goes by, by the key its row is
    // served by, which a step into it says.
    readonly property var doorKeys: Object.create(null)

    // The repository he's in is listed again as its door comes to say
    // something else than it was listed saying, so it joins once Agents
    // has answered and says how its cells stand now. Another network's
    // movement lists nothing again, nor does his own under a search of the
    // repository's files more than its door's line changes.
    Connections {
        target: provider.doors

        function onRepositoriesMoved() {
            if (provider.filesAhead === "")
                return;
            const key = (provider.launcher.held ?? [])
                .map(step => provider.doorKeys[step.row?.servedKey ?? ""])
                .find(known => known !== undefined);
            if (key !== undefined && provider.doorSaid(key) !== provider.doorListed[key])
                provider.changed();
        }
    }

    // What's typed in Open a File by Name, found among the files inside it
    // by the daemon, by name or folder, as Recent's is. Made here, holding
    // only the key, since a closure keeps all the function it's made in
    // held (ReadyRows' thing).
    function findsIn(key) {
        return letters => ready.typedIn(key, letters) ?? [];
    }

    // What a row that steps into rows the daemon lists only when asked
    // holds beside the rest: Open a File by Name finds among its files,
    // and each says what it holds with none, so it's stepped into before
    // they come and where none is, rather than Return doing nothing.
    function steppedInto(row, key) {
        if (row.depth !== 1 || row.kind !== "act")
            return {};
        if (key.endsWith(provider.files))
            return {
                finds: provider.findsIn(key),
                empty: Words.of("verb:code:find").empty ?? ""
            };
        return key.endsWith(provider.branches)
            ? { empty: Words.of("verb:code:branches").empty ?? "" } : {};
    }

    // How the key of an Open a File by Name row ends (code_rows.rs's FILES).
    readonly property string files: ":files"
    // How the key of a Switch Branch row ends (code_rows.rs's BRANCHES).
    readonly property string branches: ":branches"

    // The repository he's in, by the key its row is served by: the first
    // of Code's rows a step holds, or none, as with the launcher shut. By
    // its place among the steps, never by how a key ends, which a branch
    // named `files` would end as Open a File by Name does.
    readonly property string heldIn: {
        const launcher = provider.launcher;
        if (!(launcher && provider.openHere()))
            return "";
        return (launcher.held ?? []).map(step => String(step.row?.servedKey ?? ""))
            .find(key => key.startsWith("row:code:")) ?? "";
    }

    // The Open a File by Name row whose checkout's files the daemon lists:
    // the one inside the repository stepped into, so its files are there
    // by the time it's stepped into; none with the launcher shut.
    readonly property string filesAhead: provider.heldIn === ""
        ? "" : `${provider.heldIn}${provider.files}`

    // The Switch Branch row whose checkout's branches the daemon lists:
    // the one inside the repository stepped into, once it's the row
    // selected or a step holds it, as Wi-Fi asks a network's parts once
    // it's selected. Asked of no key the daemon lists none, and none was
    // asked: the step held no branch (2026-12-16, pressed in a VM). Not
    // from the step into the repository, as its files are: the daemon
    // lists what's asked in one pass, so a checkout's files would wait on
    // git naming a thousand branches nobody went near (a council,
    // 2026-12-16).
    readonly property string branchesAhead: {
        if (provider.heldIn === "")
            return "";
        const key = `${provider.heldIn}${provider.branches}`;
        const launcher = provider.launcher;
        const held = (launcher.held ?? []).some(step => step.row?.servedKey === key);
        return held || launcher.selected?.servedKey === key ? key : "";
    }
    // Named, so a test can tell it records as the daemon would.
    readonly property alias served: ready

    function everything() {
        return ready.rows();
    }

    // The row a mycelium:repository/ link lands on, by the key its
    // repository's row is served by, or none for a key no row read whole
    // in this watch has (CodeLinks.js's linked).
    function linked(said) {
        const served = ready.rows().map(row => row?.servedKey ?? "");
        return Links.linked(served, said, ready.link?.answeredThisWatch === true);
    }

    // Whether a row is the one that link lands on (CodeLinks.js's lands).
    function lands(row) {
        return Links.lands(row);
    }

    // The row a link landed on before Code's rows were read whole, kept
    // until a moment after the watch answers whole, so a key it lacks is said then
    // (CodeLinks.js's missed); none while no link waits.
    property string linkWaiting: ""

    // Keeps the row a link lands on to judge once the rows are read whole,
    // unless they're read whole already, as linked judged them.
    function awaitLink(row) {
        linkWaiting = ready.link?.answeredThisWatch === true ? "" : (row ?? "");
    }

    // The daemon answers a later watch whole from the rows it held, and
    // reads the disk again behind that, telling only what moved, so a
    // repository cloned since comes a moment after. A miss is judged this
    // long after the whole answer, then, rather than at it; the row coming
    // in between lands the link.
    Timer {
        id: linkSettles

        interval: 3000
        onTriggered: {
            const waiting = provider.linkWaiting;
            provider.linkWaiting = "";
            const served = ready.rows().map(row => row?.servedKey ?? "");
            if (Links.missed(waiting, served, ready.link?.answeredThisWatch === true))
                provider.launcher?.codeLinkMissed();
        }
    }

    Connections {
        target: ready.link

        function onAnsweredThisWatchChanged() {
            if (ready.link?.answeredThisWatch !== true)
                linkSettles.stop();
            else if (provider.linkWaiting !== "")
                linkSettles.restart();
        }
    }

    // A link waits only on the opening it came with.
    Connections {
        target: provider.launcher ?? null

        function onOpenChanged() {
            if (provider.launcher?.open === true)
                return;
            linkSettles.stop();
            provider.linkWaiting = "";
        }
    }

    // Its repositories, as the programs daemon ranks them for what's typed.
    // While its answer is asked, those that hold every letter typed stand:
    // the last answer's, in its order, when what's typed goes on from it,
    // else every repository. The answer, a moment later, is searched again
    // (`foundMore`), ranked as the key's own search where it came within a
    // frame of it, as Tabs' are.
    property real askedAt: 0
    readonly property int freshFor: 50
    function search(typed) {
        const answer = ready.search(typed);
        if (answer !== null)
            return { rows: ready.foundRows(answer), grade: answer.keys.length > 0 ? 0 : 3 };
        if (ready.asking === typed)
            provider.askedAt = Date.now();
        const need = Fuzzy.letters(Fuzzy.words(typed));
        const holds = item => !!item && (item.mask & need) === need;
        const said = Fuzzy.words(typed).join(" ");
        const last = ready.found.words !== null
            && said.startsWith(Fuzzy.words(ready.found.words).join(" "))
            ? ready.foundRows(ready.found) : ready.rows();
        const rows = last.filter(row => holds(row.prepared) || holds(row.keywords));
        return { rows: rows, grade: rows.length > 0 ? 0 : 3 };
    }
    Connections {
        target: ready
        function onSearched(words) {
            provider.foundMore(Date.now() - provider.askedAt < provider.freshFor);
        }
    }
}
